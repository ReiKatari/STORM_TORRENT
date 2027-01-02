#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use storm_torrent_core::{
    discovery, embedded_fonts, engine, flat_storage, models, network_guard, storage, taskbar,
    tasks_snapshot, tray, updater, web, win_features,
};

mod dnd;

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use serde::Deserialize;
use serde_json::{json, Value};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Icon, ResizeDirection, Window, WindowBuilder};
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, LRESULT, POINT, RECT,
    WPARAM,
};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, EndPaint, GetMonitorInfoW, GetStockObject, MonitorFromRect, MonitorFromWindow,
    ScreenToClient, HBRUSH, MONITORINFO, MONITOR_DEFAULTTONEAREST, NULL_BRUSH, PAINTSTRUCT,
};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
    COPYDATASTRUCT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::{
    GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE,
};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT,
};
use windows_sys::Win32::UI::Shell::{SetCurrentProcessExplicitAppUserModelID, ShellExecuteW};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, ChangeWindowMessageFilterEx, CreateWindowExW, DefWindowProcW, DestroyWindow,
    EnumChildWindows, EnumWindows, GetClassNameW, GetClientRect, GetWindowLongPtrW,
    GetWindowLongW, GetWindowPlacement, GetWindowRect, GetWindowTextW, IsIconic, IsWindow,
    IsZoomed, LoadCursorW, MessageBoxW, RegisterClassExW, RegisterWindowMessageW,
    SendMessageTimeoutW, SetCursor, SetForegroundWindow, SetWindowLongPtrW, SetWindowLongW,
    SetWindowPlacement, SetWindowPos, ShowWindow, CS_HREDRAW, CS_VREDRAW, GWL_STYLE, GWLP_WNDPROC,
    HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTLEFT, HTMAXBUTTON, HTRIGHT, HTTOP, HTTOPLEFT,
    HTTOPRIGHT, HWND_TOP, IDC_HAND, MB_ICONERROR, MB_OK, MSGFLT_ALLOW, SMTO_ABORTIFHUNG, SW_HIDE,
    SW_RESTORE, SW_SHOW, SW_SHOWMAXIMIZED, SW_SHOWNORMAL, SWP_FRAMECHANGED, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, WINDOWPLACEMENT, WM_COPYDATA,
    WM_ERASEBKGND, WM_NCDESTROY, WM_NCHITTEST, WM_NCLBUTTONDBLCLK, WM_NCLBUTTONDOWN,
    WM_NCLBUTTONUP, WM_NCMOUSELEAVE, WM_NCMOUSEMOVE, WM_NCPAINT, WM_PAINT, WM_SETCURSOR, WM_SIZE,
    WM_WINDOWPOSCHANGED, WNDCLASSEXW, WS_CHILD, WS_CLIPSIBLINGS, WS_MAXIMIZEBOX, WS_MINIMIZEBOX,
    WS_THICKFRAME, WS_VISIBLE,
};
use wry::http::{header::CONTENT_TYPE, Response};
use wry::{DragDropEvent, WebContext, WebView, WebViewBuilder};

use crate::engine::TorrentEngine;
use crate::models::{
    AddTorrentRequest, AppSettings, CreateTorrentRequest, RssAutoRule, TableColumnConfig,
};
use crate::tray::{TrayAction, TrayHandle};
use crate::web::WebServerHandle;
use crate::win_features::{FloatingWidgetAction, FloatingWidgetHandle};

const ICON_PNG_BYTES: &[u8] = include_bytes!("../assets/icon_128.png");
const GUIDE_MAIN_PNG: &[u8] = include_bytes!("../assets/guide/main.png");
const GUIDE_ADD_PNG: &[u8] = include_bytes!("../assets/guide/add.png");
const GUIDE_STATS_PNG: &[u8] = include_bytes!("../assets/guide/stats.png");
const GUIDE_SETTINGS_PNG: &[u8] = include_bytes!("../assets/guide/settings.png");
const UI_INDEX_HTML: &str = include_str!("../ui/index.html");
const UI_STYLES_CSS: &str = include_str!("../ui/styles.css");
const UI_I18N_JS: &str = include_str!("../ui/i18n.js");
const UI_ONE_G_ONE_R_JS: &str = include_str!("../ui/one-g-one-r.js");
const UI_UNIFORM_ICON_GRID_JS: &str = include_str!("../ui/storm_uniform_icon_grid.js");
const UI_STORM_PRISM_CSS: &str = include_str!("../ui/storm_prism.css");
const UI_STORM_PRISM_RUNTIME_JS: &str = include_str!("../ui/storm_prism_runtime.js");
const UI_APP_JS: &str = include_str!("../ui/app.js");

const STORM_COPYDATA_OPEN_ARG: usize = 0x5354_524D;
const STORM_COPYDATA_MAX_BYTES: usize = 16 * 1024;

mod embedded_guide {
    include!(concat!(env!("OUT_DIR"), "/embedded_guide.rs"));
}

const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
const DWMWA_EXTENDED_FRAME_BOUNDS: u32 = 9;
const SNAP_OVERLAY_CLASS_NAME: &str = "STORM_SNAP_MAX_OVERLAY";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct SnapMaxRect {
    pub visible: bool,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl SnapMaxRect {
    pub fn contains_client_point(&self, x: i32, y: i32) -> bool {
        self.visible
            && self.w > 0
            && self.h > 0
            && x >= self.x
            && x < self.x.saturating_add(self.w)
            && y >= self.y
            && y < self.y.saturating_add(self.h)
    }
}

#[inline]
fn decode_lparam_screen_pt(lparam: LPARAM) -> POINT {
    POINT {
        x: (lparam as u32 & 0xFFFF) as i16 as i32,
        y: ((lparam as u32 >> 16) & 0xFFFF) as i16 as i32,
    }
}

struct SnapSubclassState {
    orig_wndproc: isize,
    proxy: EventLoopProxy<UserEvent>,
    snap_rect: Mutex<SnapMaxRect>,
    snap_overlay_hwnd: AtomicIsize,
    snap_hovered: AtomicBool,
    snap_pressed: AtomicBool,
    is_fullscreen: AtomicBool,
    taskbar_created_msg: u32,
}

static SNAP_SUBCLASS_STATE: OnceLock<SnapSubclassState> = OnceLock::new();
static SNAP_OVERLAY_CLASS_INIT: OnceLock<()> = OnceLock::new();

fn emit_snap_visual_state(sc: &SnapSubclassState, state: &str) {
    let _ = sc.proxy.send_event(UserEvent::EvalJs(format!(
        "window.__stormSnapMaxState && window.__stormSnapMaxState('{state}');"
    )));
}

fn reset_snap_interaction(sc: &SnapSubclassState) {
    let was_h = sc.snap_hovered.swap(false, Ordering::Relaxed);
    let was_p = sc.snap_pressed.swap(false, Ordering::Relaxed);
    if was_h || was_p {
        emit_snap_visual_state(sc, "idle");
    }
}

unsafe fn is_screen_point_in_max_btn(root_hwnd: HWND, lparam: LPARAM) -> bool {
    let Some(sc) = SNAP_SUBCLASS_STATE.get() else {
        return false;
    };
    let rect = sc.snap_rect.lock().map(|g| *g).unwrap_or_default();
    if !rect.visible || rect.w <= 0 || rect.h <= 0 {
        return false;
    }
    let mut pt = decode_lparam_screen_pt(lparam);
    if ScreenToClient(root_hwnd, &mut pt) == 0 {
        return false;
    }
    rect.contains_client_point(pt.x, pt.y)
}

/// Native transparent child overlay HWND positioned strictly at HWND_TOP over `#btnWinMax`.
/// Unlike `app-region: drag` + `HTTRANSPARENT` (which falls through to out-of-process
/// `Chrome_WidgetWin_1` returning `HTCLIENT`), a direct `WS_CHILD` (`dwExStyle = 0`,
/// `NULL_BRUSH`) captures mouse hit-testing directly above `WRY_WEBVIEW`, returns
/// `HTMAXBUTTON` to trigger native Windows 11 Snap Layouts on hover, keeps WebView2 pixels
/// 100% visible, and forwards hover/press/click cleanly (Law 70 / DEF-015).
unsafe extern "system" fn snap_overlay_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let _ = BeginPaint(hwnd, &mut ps);
            let _ = EndPaint(hwnd, &ps);
            return 0;
        }
        WM_NCPAINT => return 0,
        WM_NCHITTEST => return HTMAXBUTTON as LRESULT,
        WM_SETCURSOR => {
            let cur = LoadCursorW(ptr::null_mut(), IDC_HAND);
            if !cur.is_null() {
                SetCursor(cur);
                return 1;
            }
        }
        WM_NCMOUSEMOVE => {
            if let Some(sc) = SNAP_SUBCLASS_STATE.get() {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_NONCLIENT | TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                if !sc.snap_hovered.swap(true, Ordering::Relaxed) {
                    emit_snap_visual_state(sc, "hover");
                }
            }
        }
        WM_NCMOUSELEAVE => {
            if let Some(sc) = SNAP_SUBCLASS_STATE.get() {
                reset_snap_interaction(sc);
            }
            return 0;
        }
        WM_NCLBUTTONDOWN => {
            if wparam == HTMAXBUTTON as usize {
                if let Some(sc) = SNAP_SUBCLASS_STATE.get() {
                    sc.snap_pressed.store(true, Ordering::Relaxed);
                    emit_snap_visual_state(sc, "active");
                }
                return 0;
            }
        }
        WM_NCLBUTTONUP => {
            if wparam == HTMAXBUTTON as usize {
                if let Some(sc) = SNAP_SUBCLASS_STATE.get() {
                    let was_pressed = sc.snap_pressed.swap(false, Ordering::Relaxed);
                    if was_pressed {
                        sc.snap_hovered.store(false, Ordering::Relaxed);
                        emit_snap_visual_state(sc, "idle");
                        let _ = sc.proxy.send_event(UserEvent::ToggleMaximizeWindow);
                    } else {
                        emit_snap_visual_state(sc, "hover");
                    }
                }
                return 0;
            }
        }
        WM_NCLBUTTONDBLCLK => {
            if wparam == HTMAXBUTTON as usize {
                if let Some(sc) = SNAP_SUBCLASS_STATE.get() {
                    reset_snap_interaction(sc);
                    let _ = sc.proxy.send_event(UserEvent::ToggleMaximizeWindow);
                }
                return 0;
            }
        }
        WM_NCDESTROY => {
            if let Some(sc) = SNAP_SUBCLASS_STATE.get() {
                let _ = sc.snap_overlay_hwnd.compare_exchange(
                    hwnd as isize,
                    0,
                    Ordering::Relaxed,
                    Ordering::Relaxed,
                );
            }
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn ensure_snap_overlay_class() {
    SNAP_OVERLAY_CLASS_INIT.get_or_init(|| unsafe {
        let class_w = to_wide(SNAP_OVERLAY_CLASS_NAME);
        let hinst = GetModuleHandleW(ptr::null());
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(snap_overlay_wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: ptr::null_mut(),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_HAND),
            hbrBackground: GetStockObject(NULL_BRUSH) as HBRUSH,
            lpszMenuName: ptr::null(),
            lpszClassName: class_w.as_ptr(),
            hIconSm: ptr::null_mut(),
        };
        let _ = RegisterClassExW(&wc);
    });
}

fn sync_snap_overlay_hwnd(root_hwnd: isize, rect: SnapMaxRect) {
    let Some(sc) = SNAP_SUBCLASS_STATE.get() else {
        return;
    };
    let prev_rect = if let Ok(mut guard) = sc.snap_rect.lock() {
        let prev = *guard;
        *guard = rect;
        prev
    } else {
        SnapMaxRect::default()
    };

    let parent = root_hwnd as HWND;
    if parent.is_null() {
        return;
    }

    unsafe {
        let mut overlay = sc.snap_overlay_hwnd.load(Ordering::Relaxed) as HWND;
        if !overlay.is_null() && IsWindow(overlay) == 0 {
            sc.snap_overlay_hwnd.store(0, Ordering::Relaxed);
            overlay = ptr::null_mut();
        }

        if sc.is_fullscreen.load(Ordering::Relaxed) || !rect.visible || rect.w <= 0 || rect.h <= 0 {
            if !overlay.is_null() {
                ShowWindow(overlay, SW_HIDE);
            }
            reset_snap_interaction(sc);
            return;
        }

        if overlay.is_null() {
            ensure_snap_overlay_class();
            let class_w = to_wide(SNAP_OVERLAY_CLASS_NAME);
            let hinst = GetModuleHandleW(ptr::null());
            overlay = CreateWindowExW(
                0,
                class_w.as_ptr(),
                ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS,
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                parent,
                ptr::null_mut(),
                hinst,
                ptr::null(),
            );
            if overlay.is_null() {
                return;
            }
            sc.snap_overlay_hwnd
                .store(overlay as isize, Ordering::Relaxed);
        }

        if (prev_rect.x - rect.x).abs() > 4 || (prev_rect.y - rect.y).abs() > 4 {
            reset_snap_interaction(sc);
        }

        SetWindowPos(
            overlay,
            HWND_TOP,
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
}

fn raise_snap_overlay_top() {
    let Some(sc) = SNAP_SUBCLASS_STATE.get() else {
        return;
    };
    if sc.is_fullscreen.load(Ordering::Relaxed) {
        return;
    }
    let visible = sc
        .snap_rect
        .lock()
        .map(|g| g.visible && g.w > 0 && g.h > 0)
        .unwrap_or(false);
    if !visible {
        return;
    }
    let overlay = sc.snap_overlay_hwnd.load(Ordering::Relaxed) as HWND;
    if overlay.is_null() {
        return;
    }
    unsafe {
        if IsWindow(overlay) != 0 {
            SetWindowPos(
                overlay,
                HWND_TOP,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }
}

fn destroy_snap_overlay() {
    let Some(sc) = SNAP_SUBCLASS_STATE.get() else {
        return;
    };
    let overlay = sc.snap_overlay_hwnd.swap(0, Ordering::Relaxed) as HWND;
    if !overlay.is_null() {
        unsafe {
            if IsWindow(overlay) != 0 {
                let _ = DestroyWindow(overlay);
            }
        }
    }
}

unsafe extern "system" fn storm_snap_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(sc) = SNAP_SUBCLASS_STATE.get() {
        if sc.taskbar_created_msg != 0 && msg == sc.taskbar_created_msg {
            let _ = sc.proxy.send_event(UserEvent::TaskbarCreated);
        }
        match msg {
            WM_COPYDATA => {
                if lparam != 0 {
                    let cds = &*(lparam as *const COPYDATASTRUCT);
                    if cds.dwData == STORM_COPYDATA_OPEN_ARG {
                        if cds.cbData == 0 {
                            let _ = sc.proxy.send_event(UserEvent::ShowWindow);
                            return 1;
                        }
                        let cb = cds.cbData as usize;
                        if cb <= STORM_COPYDATA_MAX_BYTES && !cds.lpData.is_null() {
                            let slice = std::slice::from_raw_parts(cds.lpData as *const u8, cb);
                            if let Ok(text) = std::str::from_utf8(slice) {
                                let trimmed = text.trim();
                                if !trimmed.contains('\0') {
                                    if trimmed.is_empty() {
                                        let _ = sc.proxy.send_event(UserEvent::ShowWindow);
                                    } else {
                                        let _ = sc
                                            .proxy
                                            .send_event(UserEvent::ExternalArg(trimmed.to_string()));
                                    }
                                    return 1;
                                }
                            }
                        }
                        return 0;
                    }
                }
            }
            WM_NCHITTEST => {
                let pt = decode_lparam_screen_pt(lparam);
                let mut rc = RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                if GetWindowRect(hwnd, &mut rc) != 0 {
                    let dpi = GetDpiForWindow(hwnd).max(96) as f64;
                    let scale = dpi / 96.0;
                    let border = (6.0 * scale).round() as i32;
                    let zoomed = IsZoomed(hwnd) != 0;
                    if !zoomed {
                        let on_left = pt.x >= rc.left && pt.x < rc.left + border;
                        let on_right = pt.x <= rc.right && pt.x > rc.right - border;
                        let on_top = pt.y >= rc.top && pt.y < rc.top + border;
                        let on_bottom = pt.y <= rc.bottom && pt.y > rc.bottom - border;
                        if on_top && on_left {
                            return HTTOPLEFT as LRESULT;
                        }
                        if on_top && on_right {
                            return HTTOPRIGHT as LRESULT;
                        }
                        if on_bottom && on_left {
                            return HTBOTTOMLEFT as LRESULT;
                        }
                        if on_bottom && on_right {
                            return HTBOTTOMRIGHT as LRESULT;
                        }
                        if on_left {
                            return HTLEFT as LRESULT;
                        }
                        if on_right {
                            return HTRIGHT as LRESULT;
                        }
                        if on_top {
                            return HTTOP as LRESULT;
                        }
                        if on_bottom {
                            return HTBOTTOM as LRESULT;
                        }
                    }
                    if is_screen_point_in_max_btn(hwnd, lparam) {
                        return HTMAXBUTTON as LRESULT;
                    }
                }
            }
            WM_NCMOUSEMOVE => {
                if wparam == HTMAXBUTTON as usize {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_NONCLIENT | TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut tme);
                    if !sc.snap_hovered.swap(true, Ordering::Relaxed) {
                        emit_snap_visual_state(sc, "hover");
                    }
                } else if sc.snap_hovered.swap(false, Ordering::Relaxed) {
                    sc.snap_pressed.store(false, Ordering::Relaxed);
                    emit_snap_visual_state(sc, "idle");
                }
            }
            WM_NCMOUSELEAVE => {
                reset_snap_interaction(sc);
            }
            WM_NCLBUTTONDOWN => {
                if wparam == HTMAXBUTTON as usize {
                    sc.snap_pressed.store(true, Ordering::Relaxed);
                    emit_snap_visual_state(sc, "active");
                    return 0;
                }
            }
            WM_NCLBUTTONUP => {
                if wparam == HTMAXBUTTON as usize {
                    let was_pressed = sc.snap_pressed.swap(false, Ordering::Relaxed);
                    if was_pressed {
                        sc.snap_hovered.store(false, Ordering::Relaxed);
                        emit_snap_visual_state(sc, "idle");
                        let _ = sc.proxy.send_event(UserEvent::ToggleMaximizeWindow);
                    } else {
                        emit_snap_visual_state(sc, "hover");
                    }
                    return 0;
                }
            }
            WM_SIZE | WM_WINDOWPOSCHANGED => {
                let proc_fn: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT =
                    std::mem::transmute(sc.orig_wndproc);
                let res = CallWindowProcW(Some(proc_fn), hwnd, msg, wparam, lparam);
                raise_snap_overlay_top();
                return res;
            }
            WM_NCDESTROY => {
                destroy_snap_overlay();
            }
            _ => {}
        }
        let proc_fn: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT =
            std::mem::transmute(sc.orig_wndproc);
        return CallWindowProcW(Some(proc_fn), hwnd, msg, wparam, lparam);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn install_win11_snap_support(hwnd: isize, proxy: EventLoopProxy<UserEvent>) {
    let win_hwnd = hwnd as HWND;
    if win_hwnd.is_null() {
        return;
    }
    unsafe {
        let style = GetWindowLongW(win_hwnd, GWL_STYLE) as u32;
        let desired = style | WS_THICKFRAME | WS_MAXIMIZEBOX | WS_MINIMIZEBOX;
        if desired != style {
            SetWindowLongW(win_hwnd, GWL_STYLE, desired as i32);
        }
        SetWindowPos(
            win_hwnd,
            ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
        let taskbar_created_msg = RegisterWindowMessageW(to_wide("TaskbarCreated").as_ptr());
        let _ = ChangeWindowMessageFilterEx(win_hwnd, WM_COPYDATA, MSGFLT_ALLOW, ptr::null_mut());
        if taskbar_created_msg != 0 {
            let _ = ChangeWindowMessageFilterEx(
                win_hwnd,
                taskbar_created_msg,
                MSGFLT_ALLOW,
                ptr::null_mut(),
            );
        }
        let prev = GetWindowLongPtrW(win_hwnd, GWLP_WNDPROC);
        if prev != 0 && prev != (storm_snap_wnd_proc as *const () as usize as isize) {
            let _ = SNAP_SUBCLASS_STATE.set(SnapSubclassState {
                orig_wndproc: prev,
                proxy,
                snap_rect: Mutex::new(SnapMaxRect::default()),
                snap_overlay_hwnd: AtomicIsize::new(0),
                snap_hovered: AtomicBool::new(false),
                snap_pressed: AtomicBool::new(false),
                is_fullscreen: AtomicBool::new(false),
                taskbar_created_msg,
            });
            let _ = SetWindowLongPtrW(
                win_hwnd,
                GWLP_WNDPROC,
                storm_snap_wnd_proc as *const () as usize as isize,
            );
        }
    }
}

/// Law 70 / DEF-016: pure physical work-area clamp ensuring startup/restored bounds stay 100%
/// inside target monitor `rcWork` (never shifted off-screen or overflowing DPI bounds).
fn clamp_rect_to_work_area(
    x: Option<i32>,
    y: Option<i32>,
    w: i32,
    h: i32,
    work: RECT,
) -> (i32, i32, i32, i32) {
    let work_w = (work.right - work.left).max(420);
    let work_h = (work.bottom - work.top).max(500);
    let cw = w.clamp(420, work_w);
    let ch = h.clamp(500, work_h);
    let max_x = (work.right - cw).max(work.left);
    let max_y = (work.bottom - ch).max(work.top);
    let cx = x
        .map(|vx| vx.clamp(work.left, max_x))
        .unwrap_or_else(|| work.left + ((work_w - cw) / 2).max(0));
    let cy = y
        .map(|vy| vy.clamp(work.top, max_y))
        .unwrap_or_else(|| work.top + ((work_h - ch) / 2).max(0));
    (cx, cy, cw, ch)
}

/// Law 70 / DEF-016 / DEF-019: resize `WRY_WEBVIEW` child HWND strictly to `GetClientRect(root)`
/// via `SetWindowPos` without synchronous `SendMessageW(WM_SIZE)` to avoid cross-thread stalls.
fn sync_webview_to_client_rect(hwnd: isize) {
    let root = hwnd as HWND;
    if root.is_null() {
        return;
    }
    unsafe {
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetClientRect(root, &mut rc) == 0 {
            return;
        }
        let cw = (rc.right - rc.left).max(0);
        let ch = (rc.bottom - rc.top).max(0);
        if cw == 0 || ch == 0 {
            return;
        }
        let mut dims = (cw, ch);
        unsafe extern "system" fn sync_child_cb(child: HWND, lp: LPARAM) -> BOOL {
            let mut buf = [0u16; 64];
            let len = GetClassNameW(child, buf.as_mut_ptr(), buf.len() as i32);
            if len > 0 {
                let cls = String::from_utf16_lossy(&buf[..len as usize]);
                if cls == "WRY_WEBVIEW" {
                    let (w, h) = *(lp as *const (i32, i32));
                    SetWindowPos(
                        child,
                        ptr::null_mut(),
                        0,
                        0,
                        w,
                        h,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
            }
            1
        }
        EnumChildWindows(root, Some(sync_child_cb), &mut dims as *mut (i32, i32) as LPARAM);
        raise_snap_overlay_top();
    }
}

/// Law 70 / DEF-016: guard normal window bounds persistence against transient startup moves/resizes.
const STARTUP_PLACEMENT_GRACE_MS: u64 = 650;

#[cfg(test)]
fn should_persist_normal_bounds(
    elapsed_since_startup_ms: u64,
    is_visible: bool,
    is_compact: bool,
    is_maximized: bool,
    is_minimized: bool,
) -> bool {
    should_persist_bounds_in_mode(
        elapsed_since_startup_ms,
        is_visible,
        is_compact,
        is_maximized,
        is_minimized,
        false,
    )
}

fn should_persist_bounds_in_mode(
    elapsed_since_startup_ms: u64,
    is_visible: bool,
    is_compact: bool,
    is_maximized: bool,
    is_minimized: bool,
    is_fullscreen: bool,
) -> bool {
    elapsed_since_startup_ms >= STARTUP_PLACEMENT_GRACE_MS
        && is_visible
        && !is_compact
        && !is_maximized
        && !is_minimized
        && !is_fullscreen
}

fn clamp_window_rect_to_work_area(
    hwnd: isize,
    desired_x: Option<i32>,
    desired_y: Option<i32>,
    desired_w: i32,
    desired_h: i32,
) -> (i32, i32, i32, i32) {
    unsafe {
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            rcMonitor: RECT { left: 0, top: 0, right: 0, bottom: 0 },
            rcWork: RECT { left: 0, top: 0, right: 0, bottom: 0 },
            dwFlags: 0,
        };
        let hmon = if let (Some(x), Some(y)) = (desired_x, desired_y) {
            let probe = RECT {
                left: x,
                top: y,
                right: x + desired_w.max(420),
                bottom: y + desired_h.max(500),
            };
            MonitorFromRect(&probe, MONITOR_DEFAULTTONEAREST)
        } else {
            MonitorFromWindow(hwnd as HWND, MONITOR_DEFAULTTONEAREST)
        };
        if !hmon.is_null() && GetMonitorInfoW(hmon, &mut mi) != 0 {
            return clamp_rect_to_work_area(
                desired_x,
                desired_y,
                desired_w,
                desired_h,
                mi.rcWork,
            );
        }
    }
    (
        desired_x.unwrap_or(64),
        desired_y.unwrap_or(48),
        desired_w.clamp(420, 3840),
        desired_h.clamp(500, 2160),
    )
}

fn capture_window_placement(hwnd: isize) -> Option<(i32, i32, u32, u32, bool)> {
    let win_hwnd = hwnd as HWND;
    if win_hwnd.is_null() {
        return None;
    }
    unsafe {
        let mut wp: WINDOWPLACEMENT = std::mem::zeroed();
        wp.length = std::mem::size_of::<WINDOWPLACEMENT>() as u32;
        if GetWindowPlacement(win_hwnd, &mut wp) == 0 {
            return None;
        }
        let maximized = wp.showCmd == SW_SHOWMAXIMIZED as u32 || IsZoomed(win_hwnd) != 0;
        let rc = wp.rcNormalPosition;
        let dpi = GetDpiForWindow(win_hwnd).max(96) as f64;
        let scale = dpi / 96.0;
        let w = ((rc.right - rc.left) as f64 / scale).round().clamp(420.0, 3840.0) as u32;
        let h = ((rc.bottom - rc.top) as f64 / scale).round().clamp(500.0, 2160.0) as u32;
        let _ = DWMWA_EXTENDED_FRAME_BOUNDS;
        Some((rc.left, rc.top, w, h, maximized))
    }
}

#[derive(Debug)]
pub(crate) enum UserEvent {
    UiReady,
    ShowWindow,
    HideToTray,
    MinimizeWindow,
    ToggleMaximizeWindow,
    ToggleFullscreen(Option<bool>),
    UpdateSnapOverlay(SnapMaxRect),
    DragWindow,
    DragResizeWindow(ResizeDirection),
    DragOverlay(bool),
    DroppedPaths(Vec<std::path::PathBuf>),
    ApplyWindowMode {
        compact: bool,
        always_on_top: bool,
    },
    ApplyAppearance {
        theme: String,
    },
    SettingsUpdatedFromWeb(Box<AppSettings>),
    StateDirty,
    PushStateNow,
    ForcePushState,
    SetSelectedTorrent(Option<String>),
    EvalJs(String),
    ToastMessage {
        kind: String,
        text: String,
    },
    TaskbarUpdate {
        done: u64,
        total: u64,
        state: u8,
    },
    TaskbarCreated,
    Tray(TrayAction),
    Widget(FloatingWidgetAction),
    ExternalArg(String),
    ExitApp,
}

#[derive(Debug, Deserialize)]
struct IpcMessage {
    cmd: String,
    #[serde(default)]
    payload: Value,
}

#[derive(Clone)]
struct AppController {
    engine: Arc<TorrentEngine>,
    rt: Arc<tokio::runtime::Runtime>,
    proxy: EventLoopProxy<UserEvent>,
    tray: Arc<TrayHandle>,
    widget: Arc<FloatingWidgetHandle>,
    web: Arc<WebServerHandle>,
    ui_ready: Arc<AtomicBool>,
    resize_save_gen: Arc<AtomicU64>,
    detail_req_gen: Arc<AtomicU64>,
    state_push_in_flight: Arc<AtomicBool>,
    detail_drawer_open: Arc<AtomicBool>,
    detail_wants_files: Arc<AtomicBool>,
    icon_sent_to_ui: Arc<AtomicBool>,
}

struct SingleInstanceGuard {
    handle: HANDLE,
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn extract_cli_open_arg() -> (Option<String>, bool) {
    let mut open_arg: Option<String> = None;
    let mut minimized = false;

    for raw in std::env::args().skip(1) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.eq_ignore_ascii_case("--minimized") || trimmed.eq_ignore_ascii_case("-minimized") {
            minimized = true;
            continue;
        }
        if trimmed.starts_with('-') || trimmed.starts_with('/') {
            continue;
        }
        if open_arg.is_none() {
            let candidate = if trimmed.starts_with("magnet:")
                || trimmed.starts_with("http://")
                || trimmed.starts_with("https://")
            {
                trimmed.to_string()
            } else {
                let p = Path::new(trimmed);
                if p.exists() {
                    std::fs::canonicalize(p)
                        .unwrap_or_else(|_| p.to_path_buf())
                        .to_string_lossy()
                        .to_string()
                } else {
                    trimmed.to_string()
                }
            };
            open_arg = Some(candidate);
        }
    }

    (open_arg, minimized)
}

fn is_main_storm_window_title(title: &str) -> bool {
    title == "STORM TORRENT"
}

fn is_auxiliary_storm_window_class(class_name: &str) -> bool {
    matches!(
        class_name,
        "StormTorrentTrayClass"
            | "StormTorrentMenuClass"
            | "STORM_TORRENT_TRAY_WND"
            | "STORM_TORRENT_TRAY_MENU_WND"
            | "STORM_TORRENT_FLOATING_WIDGET"
    )
}

fn find_existing_main_window() -> Option<HWND> {
    let mut found: HWND = ptr::null_mut();
    unsafe extern "system" fn enum_proc(hwnd: HWND, lp: LPARAM) -> BOOL {
        // Do not skip hidden windows so a tray-minimized STORM TORRENT main window wakes cleanly (Law 68)
        let mut class_buf = [0u16; 128];
        let class_len = GetClassNameW(hwnd, class_buf.as_mut_ptr(), class_buf.len() as i32);
        if class_len > 0 {
            let class_name = String::from_utf16_lossy(&class_buf[..class_len as usize]);
            if is_auxiliary_storm_window_class(&class_name) {
                return 1;
            }
        }
        let mut buf = [0u16; 128];
        let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if len > 0 {
            let title = String::from_utf16_lossy(&buf[..len as usize]);
            if is_main_storm_window_title(&title) {
                if lp != 0 {
                    *(lp as *mut HWND) = hwnd;
                }
                return 0;
            }
        }
        1
    }
    unsafe {
        EnumWindows(Some(enum_proc), &mut found as *mut HWND as LPARAM);
    }
    if found.is_null() {
        None
    } else {
        Some(found)
    }
}

fn activate_existing_main_window() -> bool {
    let Some(hwnd) = find_existing_main_window() else {
        return false;
    };
    unsafe {
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        } else {
            ShowWindow(hwnd, SW_SHOW);
        }
        SetForegroundWindow(hwnd);
    }
    true
}

fn try_send_copydata_to_existing(arg: &str) -> bool {
    let Some(hwnd) = find_existing_main_window() else {
        return false;
    };
    let bytes = arg.as_bytes();
    if bytes.len() > STORM_COPYDATA_MAX_BYTES {
        return false;
    }
    let cds = COPYDATASTRUCT {
        dwData: STORM_COPYDATA_OPEN_ARG,
        cbData: bytes.len() as u32,
        lpData: if bytes.is_empty() {
            ptr::null_mut()
        } else {
            bytes.as_ptr() as *mut std::ffi::c_void
        },
    };
    let mut result: usize = 0;
    let ok = unsafe {
        SendMessageTimeoutW(
            hwnd,
            WM_COPYDATA,
            0,
            &cds as *const COPYDATASTRUCT as LPARAM,
            SMTO_ABORTIFHUNG,
            1500,
            &mut result,
        )
    };
    ok != 0 && result != 0
}

fn acquire_single_instance_or_activate(cli_arg: Option<&str>) -> Option<SingleInstanceGuard> {
    unsafe {
        let name = to_wide("Local\\STORM_TORRENT_SINGLE_INSTANCE_V1");
        let handle = CreateMutexW(ptr::null(), 0, name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if !handle.is_null() {
                CloseHandle(handle);
            }
            let arg_str = cli_arg.unwrap_or("");
            let mut arg_delivered = false;
            let mut win_activated = false;

            // Prefer Win32 WM_COPYDATA so forwarding works instantly even when web_enabled == false.
            for attempt in 0..4 {
                if attempt > 0 {
                    std::thread::sleep(Duration::from_millis(150));
                }
                if !arg_delivered {
                    arg_delivered = try_send_copydata_to_existing(arg_str);
                }
                if !win_activated {
                    win_activated = activate_existing_main_window();
                }
                if arg_delivered && win_activated {
                    return None;
                }
            }

            // Fallback to authenticated local HTTP bridge only if WM_COPYDATA failed.
            if !arg_delivered {
                let settings = storage::load_settings();
                if settings.web_enabled {
                    let port = if settings.web_port == 0 {
                        18090
                    } else {
                        settings.web_port
                    };
                    let url = format!("http://127.0.0.1:{port}/api/storm/open-arg");
                    let body = json!({
                        "arg": arg_str,
                        "show": true,
                    });
                    if let (Ok(rt), Ok(client)) = (
                        tokio::runtime::Builder::new_current_thread()
                            .enable_all()
                            .build(),
                        reqwest::Client::builder()
                            .no_proxy()
                            .connect_timeout(Duration::from_millis(350))
                            .timeout(Duration::from_millis(750))
                            .build(),
                    ) {
                        for attempt in 0..3 {
                            if attempt > 0 {
                                std::thread::sleep(Duration::from_millis(200));
                            }
                            let Some(ipc_tok) = web::read_ipc_token() else {
                                continue;
                            };
                            let ok = rt.block_on(async {
                                client
                                    .post(&url)
                                    .header("x-storm-ipc-token", ipc_tok)
                                    .json(&body)
                                    .send()
                                    .await
                                    .map(|r| r.status().is_success())
                                    .unwrap_or(false)
                            });
                            if ok {
                                break;
                            }
                        }
                    }
                }
            }
            if !win_activated {
                let _ = activate_existing_main_window();
            }
            return None;
        }
        Some(SingleInstanceGuard { handle })
    }
}

fn load_window_icon() -> Option<Icon> {
    let img = image::load_from_memory(ICON_PNG_BYTES).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).ok()
}

fn apply_dwm_attributes(hwnd: isize, theme: &str) {
    let win_hwnd = hwnd as HWND;
    if win_hwnd.is_null() {
        return;
    }
    unsafe {
        let dark: i32 = if models::is_light_theme(theme) { 0 } else { 1 };
        let _ = DwmSetWindowAttribute(
            win_hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );
    }
}

fn enable_uipi_drag_and_drop(hwnd: isize) {
    let win_hwnd = hwnd as HWND;
    if win_hwnd.is_null() {
        return;
    }
    unsafe {
        dnd::allow_uipi_drag_drop_messages(win_hwnd);
    }
}

fn dispatch_dropped_paths(ctrl: &AppController, raw_paths: Vec<std::path::PathBuf>) {
    let safe_paths = dnd::normalize_dropped_paths(raw_paths);
    let torrent_paths: Vec<std::path::PathBuf> = safe_paths
        .into_iter()
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("torrent"))
        })
        .collect();
    if torrent_paths.is_empty() {
        return;
    }
    let c = ctrl.clone();
    ctrl.rt.spawn_blocking(move || {
        for (idx, tp) in torrent_paths.iter().enumerate() {
            dispatch_torrent_file_preview(&c, tp);
            if idx + 1 < torrent_paths.len() {
                std::thread::sleep(Duration::from_millis(120));
            }
        }
    });
}

fn apply_window_mode(
    window: &Window,
    compact: bool,
    always_on_top: bool,
    saved_x: Option<i32>,
    saved_y: Option<i32>,
    saved_width: u32,
    saved_height: u32,
    saved_maximized: bool,
) {
    window.set_always_on_top(always_on_top || compact);
    let win_hwnd = window.hwnd();
    if compact {
        let _ = window.set_maximized(false);
        window.set_min_inner_size(Some(LogicalSize::new(380.0, 480.0)));
        window.set_inner_size(LogicalSize::new(430.0, 640.0));
        sync_webview_to_client_rect(win_hwnd);
    } else {
        window.set_min_inner_size(Some(LogicalSize::new(420.0, 500.0)));
        let scale = window.scale_factor().max(1.0);
        let phys_w = (saved_width.clamp(420, 3840) as f64 * scale).round() as i32;
        let phys_h = (saved_height.clamp(500, 2160) as f64 * scale).round() as i32;
        let (cx, cy, cw, ch) =
            clamp_window_rect_to_work_area(win_hwnd, saved_x, saved_y, phys_w, phys_h);
        window.set_inner_size(tao::dpi::PhysicalSize::new(cw as u32, ch as u32));
        window.set_outer_position(tao::dpi::PhysicalPosition::new(cx, cy));
        if saved_maximized {
            window.set_maximized(true);
        }
        sync_webview_to_client_rect(win_hwnd);
    }
}

fn read_text_from_clipboard() -> Option<String> {
    const CF_UNICODETEXT: u32 = 13;
    unsafe {
        if OpenClipboard(ptr::null_mut()) == 0 {
            return None;
        }
        let result = (|| {
            let hdata = GetClipboardData(CF_UNICODETEXT);
            if hdata.is_null() {
                return None;
            }
            let ptr = GlobalLock(hdata) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let size_bytes = GlobalSize(hdata);
            let max_u16 = size_bytes / std::mem::size_of::<u16>();
            let slice = std::slice::from_raw_parts(ptr, max_u16);
            let len = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
            let text = String::from_utf16_lossy(&slice[..len]);
            GlobalUnlock(hdata);
            Some(text)
        })();
        CloseClipboard();
        result
    }
}

fn copy_text_to_clipboard(text: &str) -> Result<(), String> {
    const CF_UNICODETEXT: u32 = 13;
    let wide: Vec<u16> = OsStr::new(text)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let bytes_len = wide.len() * std::mem::size_of::<u16>();

    unsafe {
        if OpenClipboard(ptr::null_mut()) == 0 {
            return Err("OpenClipboard failed".to_string());
        }
        EmptyClipboard();
        let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes_len);
        if hmem.is_null() {
            CloseClipboard();
            return Err("GlobalAlloc failed".to_string());
        }
        let locked = GlobalLock(hmem) as *mut u16;
        if locked.is_null() {
            CloseClipboard();
            return Err("GlobalLock failed".to_string());
        }
        ptr::copy_nonoverlapping(wide.as_ptr(), locked, wide.len());
        GlobalUnlock(hmem);
        SetClipboardData(CF_UNICODETEXT, hmem);
        CloseClipboard();
    }
    Ok(())
}

impl AppController {
    fn lang(&self) -> String {
        let raw = self
            .engine
            .settings
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .language
            .clone();
        storage::resolve_effective_language(&raw)
    }

    fn push_state(&self) {
        let _ = self.proxy.send_event(UserEvent::PushStateNow);
    }

    fn send_toast(&self, kind: &str, text: impl Into<String>) {
        let _ = self.proxy.send_event(UserEvent::ToastMessage {
            kind: kind.to_string(),
            text: text.into(),
        });
    }

    fn eval_js(&self, script: String) {
        let _ = self.proxy.send_event(UserEvent::EvalJs(script));
    }

    fn handle_external_arg(&self, raw_arg: &str) {
        let arg = raw_arg.trim();
        let _ = self.proxy.send_event(UserEvent::ShowWindow);
        self.push_state();
        if arg.is_empty() {
            return;
        }

        let lower = arg.to_ascii_lowercase();
        if lower.starts_with("magnet:")
            || lower.starts_with("http://")
            || lower.starts_with("https://")
        {
            if let Ok(json_url) = serde_json::to_string(arg) {
                self.eval_js(format!(
                    "window.__stormOpenAddUrl && window.__stormOpenAddUrl({json_url});"
                ));
            }
            return;
        }

        let path = Path::new(arg);
        if path.exists() && path.is_file() {
            dispatch_torrent_file_preview(self, path);
        } else {
            if let Ok(json_url) = serde_json::to_string(arg) {
                self.eval_js(format!(
                    "window.__stormOpenAddUrl && window.__stormOpenAddUrl({json_url});"
                ));
            }
        }
    }
}

fn dispatch_torrent_file_preview(ctrl: &AppController, path: &Path) {
    let long_path = storage::to_long_path(path);
    match std::fs::read(&long_path) {
        Ok(bytes) => {
            let file_name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "torrent.torrent".to_string());
            let path_str = path.to_string_lossy().to_string();
            let b64 = B64.encode(&bytes);
            let preview = TorrentEngine::inspect_torrent_bytes(&bytes)
                .ok()
                .map(|mut p| {
                    p.source_uri = file_name.clone();
                    p.source_path = Some(path_str.clone());
                    p
                });
            let payload = json!({
                "base64": b64,
                "file_name": file_name,
                "source_path": path_str,
                "preview": preview,
            });
            ctrl.eval_js(format!(
                "window.__stormOpenAddFile && window.__stormOpenAddFile({payload});"
            ));
        }
        Err(err) => {
            ctrl.send_toast("error", format!("Failed to read torrent file: {err}"));
        }
    }
}

fn parse_resize_direction(dir: &str) -> Option<ResizeDirection> {
    match dir.trim().to_ascii_lowercase().as_str() {
        "n" => Some(ResizeDirection::North),
        "s" => Some(ResizeDirection::South),
        "e" => Some(ResizeDirection::East),
        "w" => Some(ResizeDirection::West),
        "ne" => Some(ResizeDirection::NorthEast),
        "nw" => Some(ResizeDirection::NorthWest),
        "se" => Some(ResizeDirection::SouthEast),
        "sw" => Some(ResizeDirection::SouthWest),
        _ => None,
    }
}

fn apply_settings_update(ctrl: &AppController, new_settings: AppSettings) -> anyhow::Result<()> {
    let (
        prev_web_enabled,
        prev_web_port,
        prev_web_allow_lan,
        prev_theme,
        prev_accent,
        prev_lang,
        prev_compact,
        prev_top,
        prev_alt,
        prev_widget_enabled,
    ) = {
        let s = ctrl.engine.settings.read().unwrap_or_else(|e| e.into_inner());
        (
            s.web_enabled,
            s.web_port,
            s.web_allow_lan,
            s.theme.clone(),
            s.accent.clone(),
            s.language.clone(),
            s.compact_mode,
            s.always_on_top,
            s.alt_speed_enabled,
            s.floating_widget_enabled,
        )
    };

    let web_changed = new_settings.web_enabled != prev_web_enabled
        || new_settings.web_port != prev_web_port
        || new_settings.web_allow_lan != prev_web_allow_lan;
    let appearance_changed =
        new_settings.theme != prev_theme || new_settings.accent != prev_accent;
    let lang_changed = new_settings.language != prev_lang;
    let mode_changed =
        new_settings.compact_mode != prev_compact || new_settings.always_on_top != prev_top;
    let alt_changed = new_settings.alt_speed_enabled != prev_alt;
    let widget_vis_changed = new_settings.floating_widget_enabled != prev_widget_enabled;

    let theme = new_settings.theme.clone();
    let accent = new_settings.accent.clone();
    let lang = new_settings.language.clone();
    let compact = new_settings.compact_mode;
    let top = new_settings.always_on_top;
    let alt_active = new_settings.alt_speed_enabled;
    let widget_enabled = new_settings.floating_widget_enabled;

    ctrl.engine.update_settings(new_settings)?;

    if web_changed {
        ctrl.web.restart();
    }
    if appearance_changed {
        ctrl.tray.update_theme(&theme, &accent);
        let _ = ctrl.proxy.send_event(UserEvent::ApplyAppearance { theme });
    }
    if lang_changed {
        ctrl.tray.update_language(&lang);
    }
    if alt_changed {
        ctrl.tray.update_alt_speed_active(alt_active);
    }
    if mode_changed {
        let _ = ctrl.proxy.send_event(UserEvent::ApplyWindowMode {
            compact,
            always_on_top: top,
        });
    }
    if widget_enabled {
        ctrl.widget.set_visible(true);
        ctrl.engine.set_floating_widget_visible(true);
        ctrl.widget
            .update(ctrl.engine.build_floating_widget_snapshot());
    } else if widget_vis_changed {
        ctrl.widget.set_visible(false);
        ctrl.engine.set_floating_widget_visible(false);
    }
    ctrl.push_state();
    Ok(())
}

fn extract_hashes(payload: &Value) -> Vec<String> {
    let mut hashes: Vec<String> = payload
        .get("hashes")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    if let Some(h) = payload.get("hash").and_then(|v| v.as_str()) {
        let trimmed = h.trim();
        if !trimmed.is_empty() && !hashes.iter().any(|x| x == trimmed) {
            hashes.push(trimmed.to_string());
        }
    }
    hashes
}

fn parse_string_vec(val: Option<&Value>) -> Vec<String> {
    val.and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn parse_add_request(payload: &Value) -> AddTorrentRequest {
    let renamed_files: HashMap<usize, String> = payload
        .get("renamed_files")
        .and_then(|v| v.as_object())
        .map(|obj| {
            obj.iter()
                .filter_map(|(k, v)| {
                    let idx = k.trim().parse::<usize>().ok()?;
                    let name = v.as_str()?.trim().to_string();
                    if name.is_empty() {
                        None
                    } else {
                        Some((idx, name))
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let file_priorities: HashMap<usize, u8> = payload
        .get("file_priorities")
        .and_then(|v| v.as_object())
        .map(|obj| {
            obj.iter()
                .filter_map(|(k, v)| {
                    let idx = k.trim().parse::<usize>().ok()?;
                    let prio = v.as_u64()? as u8;
                    Some((idx, prio))
                })
                .collect()
        })
        .unwrap_or_default();

    AddTorrentRequest {
        urls: parse_string_vec(payload.get("urls")),
        save_path: payload
            .get("save_path")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        paused: payload.get("paused").and_then(|v| v.as_bool()).unwrap_or(false),
        rename: payload
            .get("rename")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        category: payload
            .get("category")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        tags: parse_string_vec(payload.get("tags")),
        only_files: payload.get("only_files").and_then(|v| v.as_array()).map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_u64().map(|n| n as usize))
                .collect()
        }),
        sequential: payload
            .get("sequential")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        first_last_piece: payload
            .get("first_last_piece")
            .and_then(|v| v.as_bool())
            .unwrap_or(true),
        extra_trackers: parse_string_vec(payload.get("extra_trackers")),
        skip_checking: payload
            .get("skip_checking")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        content_layout: payload
            .get("content_layout")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        stop_condition: payload
            .get("stop_condition")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        temp_path: payload
            .get("temp_path")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        add_to_top_of_queue: payload
            .get("add_to_top_of_queue")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        renamed_files,
        file_priorities,
        web_seeds: parse_string_vec(payload.get("web_seeds")),
        flatten_files: payload
            .get("flatten_files")
            .or_else(|| payload.get("flattenFiles"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
    }
}

fn is_blocked_open_extension(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "exe"
            | "bat"
            | "cmd"
            | "ps1"
            | "psm1"
            | "psd1"
            | "vbs"
            | "vbe"
            | "js"
            | "jse"
            | "wsf"
            | "wsh"
            | "msi"
            | "msp"
            | "mst"
            | "scr"
            | "com"
            | "pif"
            | "hta"
            | "cpl"
            | "reg"
            | "lnk"
            | "scf"
            | "url"
            | "dll"
            | "sys"
            | "jar"
    )
}

fn normalize_win_path_for_cmp(path: &Path) -> std::path::PathBuf {
    let raw = path.to_string_lossy();
    let stripped = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    std::path::PathBuf::from(stripped.replace('/', "\\").to_lowercase())
}

fn collect_allowed_open_roots(engine: &TorrentEngine) -> Vec<std::path::PathBuf> {
    let mut candidates: Vec<std::path::PathBuf> = vec![storage::app_data_dir()];
    {
        let s = engine.settings.read().unwrap_or_else(|e| e.into_inner());
        for raw in [
            s.download_dir.as_str(),
            s.temp_dir.as_str(),
            s.watch_dir.as_str(),
            s.last_save_path.as_str(),
            s.auto_task_snapshot_dir.as_str(),
        ] {
            let trimmed = raw.trim();
            if !trimmed.is_empty() && dnd::is_safe_local_drop_path(trimmed) {
                candidates.push(std::path::PathBuf::from(trimmed));
            }
        }
    }
    {
        let meta = engine.meta.read().unwrap_or_else(|e| e.into_inner());
        for cat in meta.categories.values() {
            let trimmed = cat.save_path.trim();
            if !trimmed.is_empty() && dnd::is_safe_local_drop_path(trimmed) {
                candidates.push(std::path::PathBuf::from(trimmed));
            }
        }
        for tm in meta.torrents.values() {
            let trimmed = tm.save_path.trim();
            if !trimmed.is_empty() && dnd::is_safe_local_drop_path(trimmed) {
                candidates.push(std::path::PathBuf::from(trimmed));
            }
        }
    }
    let mut roots = Vec::new();
    for cand in candidates {
        if let Ok(canon) = std::fs::canonicalize(&cand) {
            let canon_str = canon.to_string_lossy();
            let lower = canon_str.to_ascii_lowercase();
            let is_extended_local = lower.starts_with(r"\\?\") && !lower.starts_with(r"\\?\unc\");
            if is_extended_local || !network_guard::is_unc_path(&canon_str) {
                roots.push(normalize_win_path_for_cmp(&canon));
            }
        }
    }
    roots
}

fn validate_safe_open_target(
    engine: &TorrentEngine,
    raw_path: &str,
) -> Result<std::path::PathBuf, String> {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return Err("Path is empty".to_string());
    }
    if network_guard::is_unc_path(trimmed) || !dnd::is_safe_local_drop_path(trimmed) {
        return Err("Blocked unsafe or UNC path".to_string());
    }
    let raw = Path::new(trimmed);
    if !raw.exists() {
        return Err(format!("Path does not exist: {trimmed}"));
    }
    let canon = std::fs::canonicalize(raw)
        .map_err(|err| format!("Failed to resolve path: {err}"))?;
    let canon_str = canon.to_string_lossy();
    if canon_str.to_ascii_lowercase().starts_with(r"\\?\unc\") {
        return Err("Blocked resolved UNC path".to_string());
    }
    if !canon.is_dir() && is_blocked_open_extension(&canon) {
        return Err("Blocked executable or script file".to_string());
    }
    let norm_target = normalize_win_path_for_cmp(&canon);
    let roots = collect_allowed_open_roots(engine);
    if !roots.iter().any(|root| norm_target.starts_with(root)) {
        return Err("Blocked path outside allowed torrent and app directories".to_string());
    }
    Ok(canon)
}

fn open_torrent_folder(engine: &TorrentEngine, hash: &str) -> Result<(), String> {
    let detail = engine
        .get_torrent_detail(hash)
        .ok_or_else(|| "Torrent not found".to_string())?;
    let save_path = detail.torrent.save_path.trim().to_string();
    if save_path.is_empty() {
        return Err("Save path is empty".to_string());
    }
    if network_guard::is_unc_path(&save_path) || !dnd::is_safe_local_drop_path(&save_path) {
        return Err("Blocked unsafe torrent save path".to_string());
    }

    let base = Path::new(&save_path);
    if detail.files.len() == 1 {
        if let Some(safe_rel) =
            crate::flat_storage::sanitize_relative_file_path(&detail.files[0].relative_path)
        {
            let single_file = base.join(safe_rel);
            let single_str = single_file.to_string_lossy();
            if single_file.exists() && dnd::is_safe_local_drop_path(&single_str) {
                let _ = std::process::Command::new("explorer.exe")
                    .arg(format!("/select,{}", single_file.display()))
                    .spawn();
                return Ok(());
            }
        }
    }

    if let Some(safe_name) = crate::flat_storage::sanitize_relative_file_path(&detail.torrent.name)
    {
        let named_subdir = base.join(safe_name);
        if named_subdir.is_dir() {
            let safe_dir = validate_safe_open_target(engine, &named_subdir.to_string_lossy())?;
            open::that(&safe_dir).map_err(|e| format!("{e}"))?;
            return Ok(());
        }
    }

    if base.exists() {
        let safe_base = validate_safe_open_target(engine, &save_path)?;
        open::that(&safe_base).map_err(|e| format!("{e}"))?;
        return Ok(());
    }

    Err(format!("Folder does not exist: {save_path}"))
}

fn handle_ipc(ctrl: &AppController, msg: IpcMessage) {
    match msg.cmd.as_str() {
        "ui_ready" => {
            ctrl.ui_ready.store(true, Ordering::SeqCst);
            let _ = ctrl.proxy.send_event(UserEvent::UiReady);
        }
        "get_state" | "refresh_state" => {
            let _ = ctrl.proxy.send_event(UserEvent::ForcePushState);
        }
        "set_selected_torrent" => {
            let hash = msg
                .payload
                .get("hash")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            if let Some(open) = msg.payload.get("drawer_open").and_then(|v| v.as_bool()) {
                ctrl.detail_drawer_open.store(open, Ordering::Relaxed);
            }
            if let Some(wants) = msg.payload.get("include_files").and_then(|v| v.as_bool()) {
                ctrl.detail_wants_files.store(wants, Ordering::Relaxed);
            }
            let _ = ctrl.proxy.send_event(UserEvent::SetSelectedTorrent(hash));
        }
        "set_detail_view_state" => {
            if let Some(open) = msg.payload.get("open").and_then(|v| v.as_bool()) {
                ctrl.detail_drawer_open.store(open, Ordering::Relaxed);
            }
            let tab = msg
                .payload
                .get("tab")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if !tab.is_empty() {
                ctrl.detail_wants_files
                    .store(tab == "files", Ordering::Relaxed);
            }
            if msg
                .payload
                .get("request_now")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
            {
                if let Some(h) = msg
                    .payload
                    .get("hash")
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                {
                    spawn_async_detail_push(&ctrl, h);
                }
            }
        }
        "queue_action" => {
            let hashes = extract_hashes(&msg.payload);
            let action = msg
                .payload
                .get("action")
                .or_else(|| msg.payload.get("queue_action"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if !hashes.is_empty() && !action.is_empty() {
                ctrl.engine.queue_action(&hashes, action);
                ctrl.push_state();
            }
        }
        "window_drag" => {
            let _ = ctrl.proxy.send_event(UserEvent::DragWindow);
        }
        "window_drag_resize" => {
            if let Some(dir) = msg
                .payload
                .get("direction")
                .and_then(|v| v.as_str())
                .and_then(parse_resize_direction)
            {
                let _ = ctrl.proxy.send_event(UserEvent::DragResizeWindow(dir));
            }
        }
        "window_minimize" => {
            let _ = ctrl.proxy.send_event(UserEvent::MinimizeWindow);
        }
        "window_toggle_maximize" => {
            let _ = ctrl.proxy.send_event(UserEvent::ToggleMaximizeWindow);
        }
        "set_max_btn_rect" => {
            let visible = msg
                .payload
                .get("visible")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let x = msg
                .payload
                .get("x")
                .and_then(|v| v.as_i64())
                .unwrap_or(0)
                .clamp(-32768, 32767) as i32;
            let y = msg
                .payload
                .get("y")
                .and_then(|v| v.as_i64())
                .unwrap_or(0)
                .clamp(-32768, 32767) as i32;
            let w = msg
                .payload
                .get("w")
                .and_then(|v| v.as_i64())
                .unwrap_or(0)
                .clamp(0, 4096) as i32;
            let h = msg
                .payload
                .get("h")
                .and_then(|v| v.as_i64())
                .unwrap_or(0)
                .clamp(0, 4096) as i32;
            let rect = SnapMaxRect {
                visible,
                x,
                y,
                w,
                h,
            };
            let _ = ctrl.proxy.send_event(UserEvent::UpdateSnapOverlay(rect));
        }
        "window_hide_to_tray" => {
            let close_to_tray = ctrl
                .engine
                .settings
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .close_to_tray;
            if close_to_tray {
                let _ = ctrl.proxy.send_event(UserEvent::HideToTray);
            } else {
                let _ = ctrl.proxy.send_event(UserEvent::ExitApp);
            }
        }
        "window_request_close" => {
            let close_to_tray = ctrl
                .engine
                .settings
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .close_to_tray;
            if close_to_tray {
                let _ = ctrl.proxy.send_event(UserEvent::HideToTray);
            } else {
                ctrl.eval_js(
                    "window.__stormOpenExitConfirm && window.__stormOpenExitConfirm();".to_string(),
                );
            }
        }
        "confirm_exit" => {
            let _ = ctrl.proxy.send_event(UserEvent::ExitApp);
        }
        "window_toggle_compact" => {
            let (compact, top) = {
                let s = ctrl.engine.settings.read().unwrap_or_else(|e| e.into_inner());
                (s.compact_mode, s.always_on_top)
            };
            let _ = ctrl.proxy.send_event(UserEvent::ApplyWindowMode {
                compact,
                always_on_top: top,
            });
        }
        "toggle_fullscreen" | "window_toggle_fullscreen" => {
            let target = msg.payload.get("fullscreen").and_then(|v| v.as_bool());
            let _ = ctrl.proxy.send_event(UserEvent::ToggleFullscreen(target));
        }
        "copy_text" => {
            if let Some(txt) = msg.payload.get("text").and_then(|v| v.as_str()) {
                let _ = copy_text_to_clipboard(txt);
            }
        }
        "open_url" => {
            if let Some(u) = msg.payload.get("url").and_then(|v| v.as_str()) {
                let trimmed = u.trim();
                let valid_http = trimmed.starts_with("http://") || trimmed.starts_with("https://");
                let valid_mailto = trimmed.starts_with("mailto:")
                    && trimmed.len() <= 4096
                    && !trimmed.contains('\r')
                    && !trimmed.contains('\n')
                    && !trimmed.contains('\0');
                if valid_http || valid_mailto {
                    let _ = open::that(trimmed);
                }
            }
        }
        "open_folder" | "open_path" => {
            if let Some(path) = msg.payload.get("path").and_then(|v| v.as_str()) {
                let trimmed = path.trim();
                if !trimmed.is_empty() {
                    match validate_safe_open_target(&ctrl.engine, trimmed) {
                        Ok(safe_target) => {
                            if let Err(err) = open::that(&safe_target) {
                                ctrl.send_toast("error", format!("{err}"));
                            }
                        }
                        Err(err) => {
                            ctrl.engine.log("warn", format!("IPC open_path rejected: {err}"));
                            ctrl.send_toast("error", err);
                        }
                    }
                    return;
                }
            }
            if let Some(hash) = msg.payload.get("hash").and_then(|v| v.as_str()) {
                if let Err(err) = open_torrent_folder(&ctrl.engine, hash) {
                    ctrl.send_toast("error", err);
                }
            }
        }
        "open_file_stream" => {
            let url = msg
                .payload
                .get("url")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| {
                    let hash = msg
                        .payload
                        .get("hash")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default();
                    let idx = msg
                        .payload
                        .get("file_index")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0);
                    let port = ctrl
                        .engine
                        .settings
                        .read()
                        .unwrap_or_else(|e| e.into_inner())
                        .web_port;
                    format!("http://127.0.0.1:{port}/api/stream/{hash}/{idx}")
                });
            if url.starts_with("http://") || url.starts_with("https://") {
                if let Err(err) = open::that(&url) {
                    ctrl.send_toast("error", format!("Failed to open stream: {err}"));
                }
            }
        }
        "browse_folder" => {
            let target = msg
                .payload
                .get("target")
                .and_then(|v| v.as_str())
                .unwrap_or("add_save_path")
                .to_string();
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-folder-picker".to_string())
                .spawn(move || {
                    if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                        let path_str = folder.to_string_lossy().to_string();
                        if let (Ok(t_json), Ok(p_json)) =
                            (serde_json::to_string(&target), serde_json::to_string(&path_str))
                        {
                            c.eval_js(format!(
                                "window.__stormBrowseResult && window.__stormBrowseResult({t_json}, {p_json});"
                            ));
                        }
                    }
                })
                .ok();
        }
        "pick_torrent_file" => {
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-torrent-picker".to_string())
                .spawn(move || {
                    if let Some(file) = rfd::FileDialog::new()
                        .add_filter("Torrent", &["torrent"])
                        .pick_file()
                    {
                        dispatch_torrent_file_preview(&c, &file);
                    }
                })
                .ok();
        }
        "delete_source_torrent" => {
            let path = msg
                .payload
                .get("path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if !path.is_empty() {
                let c = ctrl.clone();
                ctrl.rt.spawn_blocking(move || match storage::delete_torrent_file_permanently(&path) {
                    Ok(true) => {
                        let txt = if c.lang() == "ru" {
                            "Исходный файл .torrent удалён"
                        } else {
                            "Source .torrent file deleted"
                        };
                        c.send_toast("success", txt);
                    }
                    Ok(false) => {}
                    Err(err) => {
                        c.send_toast("error", format!("{err:#}"));
                    }
                });
            }
        }
        "get_disk_space" => {
            let path = msg
                .payload
                .get("path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let c = ctrl.clone();
            ctrl.rt.spawn_blocking(move || {
                let (free_bytes, total_bytes) = storage::disk_free_for_target_path(&path);
                let payload = json!({
                    "path": path,
                    "free_bytes": free_bytes,
                    "total_bytes": total_bytes,
                });
                c.eval_js(format!(
                    "window.__stormDiskSpace && window.__stormDiskSpace({payload});"
                ));
            });
        }
        "read_clipboard" => {
            let text = read_text_from_clipboard().unwrap_or_default();
            if let Ok(json_txt) = serde_json::to_string(&text) {
                ctrl.eval_js(format!(
                    "window.__stormClipboardText && window.__stormClipboardText({json_txt});"
                ));
            }
        }
        "save_sidebar_width" => {
            if let Some(w) = msg.payload.get("width").and_then(|v| v.as_u64()) {
                let clamped = (w as u32).clamp(224, 560);
                let updated = {
                    let mut s = ctrl.engine.settings.write().unwrap_or_else(|e| e.into_inner());
                    if s.sidebar_width == clamped {
                        None
                    } else {
                        s.sidebar_width = clamped;
                        Some(s.clone())
                    }
                };
                if let Some(settings_snapshot) = updated {
                    ctrl.rt.spawn_blocking(move || {
                        let _ = storage::save_settings(&settings_snapshot);
                    });
                }
            }
        }
        "save_sidebar_collapsed" => {
            if let Some(collapsed) = msg.payload.get("collapsed").and_then(|v| v.as_bool()) {
                let updated = {
                    let mut s = ctrl.engine.settings.write().unwrap_or_else(|e| e.into_inner());
                    if s.sidebar_collapsed == collapsed {
                        None
                    } else {
                        s.sidebar_collapsed = collapsed;
                        Some(s.clone())
                    }
                };
                if let Some(settings_snapshot) = updated {
                    ctrl.rt.spawn_blocking(move || {
                        let _ = storage::save_settings(&settings_snapshot);
                    });
                }
            }
        }
        "inspect_torrent_bytes" => {
            let b64 = msg
                .payload
                .get("base64")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let file_name = msg
                .payload
                .get("file_name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            match B64.decode(b64.trim()) {
                Ok(bytes) => match TorrentEngine::inspect_torrent_bytes(&bytes) {
                    Ok(mut preview) => {
                        preview.source_uri = file_name;
                        if let Ok(json_preview) = serde_json::to_string(&preview) {
                            ctrl.eval_js(format!(
                                "window.__stormInspectResult && window.__stormInspectResult({json_preview});"
                            ));
                        }
                    }
                    Err(err) => {
                        ctrl.send_toast("error", format!("{err:#}"));
                    }
                },
                Err(err) => {
                    ctrl.send_toast("error", format!("Invalid base64 torrent payload: {err}"));
                }
            }
        }
        "add_torrent_bytes" => {
            let b64 = msg
                .payload
                .get("base64")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let source_path = msg
                .payload
                .get("source_path")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            let delete_source = msg.payload.get("delete_source").and_then(|v| v.as_bool());
            let req = parse_add_request(&msg.payload);
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                match B64.decode(b64.trim()) {
                    Ok(bytes) => match c.engine.add_torrent_bytes(bytes, req).await {
                        Ok(_) => {
                            let should_delete = delete_source.unwrap_or_else(|| {
                                c.engine
                                    .settings
                                    .read()
                                    .unwrap_or_else(|e| e.into_inner())
                                    .delete_source_torrent_on_add
                            });
                            if should_delete {
                                if let Some(src) = source_path {
                                    let eng = Arc::clone(&c.engine);
                                    let _ = tokio::task::spawn_blocking(move || {
                                        if let Err(err) =
                                            storage::delete_torrent_file_permanently(&src)
                                        {
                                            eng.log(
                                                "warn",
                                                format!("Failed to delete source .torrent: {err:#}"),
                                            );
                                        }
                                    })
                                    .await;
                                }
                            }
                            let msg_txt = if c.lang() == "ru" {
                                "Торрент добавлен"
                            } else {
                                "Torrent added"
                            };
                            c.send_toast("success", msg_txt);
                        }
                        Err(err) => c.send_toast("error", format!("{err:#}")),
                    },
                    Err(err) => c.send_toast("error", format!("Invalid torrent data: {err}")),
                }
                c.push_state();
            });
        }
        "add_torrent_url" => {
            let req = parse_add_request(&msg.payload);
            if req.urls.is_empty() {
                return;
            }
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                let mut added = 0usize;
                for url in req.urls.clone() {
                    match c.engine.add_torrent_url(&url, req.clone()).await {
                        Ok(_) => added += 1,
                        Err(err) => c.send_toast("error", format!("{err:#}")),
                    }
                }
                if added > 0 {
                    let msg_txt = if c.lang() == "ru" {
                        format!("Добавлено торрентов: {added}")
                    } else {
                        format!("Added {added} torrent(s)")
                    };
                    c.send_toast("success", msg_txt);
                }
                c.push_state();
            });
        }
        "pause" => {
            let hashes = extract_hashes(&msg.payload);
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                if let Err(err) = c.engine.pause(&hashes).await {
                    c.send_toast("error", format!("{err:#}"));
                }
                c.push_state();
            });
        }
        "resume" => {
            let hashes = extract_hashes(&msg.payload);
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                if let Err(err) = c.engine.resume(&hashes).await {
                    c.send_toast("error", format!("{err:#}"));
                }
                c.push_state();
            });
        }
        "delete" => {
            let hashes = extract_hashes(&msg.payload);
            let delete_files = msg
                .payload
                .get("delete_files")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                if let Err(err) = c.engine.delete(&hashes, delete_files).await {
                    c.send_toast("error", format!("{err:#}"));
                }
                c.push_state();
            });
        }
        "recheck" => {
            let hashes = extract_hashes(&msg.payload);
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                if let Err(err) = c.engine.recheck(&hashes).await {
                    c.send_toast("error", format!("{err:#}"));
                }
                c.push_state();
            });
        }
        "reannounce" => {
            let hashes = extract_hashes(&msg.payload);
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                if let Err(err) = c.engine.reannounce(&hashes).await {
                    c.send_toast("error", format!("{err:#}"));
                }
                c.push_state();
            });
        }
        "reseed_info" => {
            let hash = msg
                .payload
                .get("hash")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let lang = msg
                .payload
                .get("lang")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            match ctrl.engine.get_reseed_info(&hash, &lang) {
                Ok(info) => {
                    if let Ok(json_str) = serde_json::to_string(&info) {
                        ctrl.eval_js(format!(
                            "window.__stormOnReseedInfo && window.__stormOnReseedInfo({json_str});"
                        ));
                    }
                }
                Err(err) => {
                    ctrl.send_toast("error", format!("{err:#}"));
                }
            }
        }
        "request_reseed" => {
            let req: storm_torrent_core::models::ReseedRequest =
                serde_json::from_value(msg.payload.clone()).unwrap_or_default();
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                match c.engine.request_reseed(req).await {
                    Ok(res) => {
                        if let Ok(json_str) = serde_json::to_string(&res) {
                            c.eval_js(format!(
                                "window.__stormOnReseedResult && window.__stormOnReseedResult({json_str});"
                            ));
                        }
                        c.send_toast("success", res.message);
                        c.push_state();
                    }
                    Err(err) => {
                        let payload = serde_json::json!({ "ok": false, "error": format!("{err:#}") });
                        c.eval_js(format!(
                            "window.__stormOnReseedResult && window.__stormOnReseedResult({payload});"
                        ));
                        c.send_toast("error", format!("{err:#}"));
                    }
                }
            });
        }
        "test_smtp" => {
            let req: storm_torrent_core::models::SmtpTestRequest =
                serde_json::from_value(msg.payload.clone()).unwrap_or_default();
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                match c.engine.test_smtp(req).await {
                    Ok(message) => {
                        let payload = serde_json::json!({ "ok": true, "message": message });
                        c.eval_js(format!(
                            "window.__stormOnSmtpTestResult && window.__stormOnSmtpTestResult({payload});"
                        ));
                        c.send_toast("success", message);
                    }
                    Err(err) => {
                        let payload = serde_json::json!({ "ok": false, "error": format!("{err:#}") });
                        c.eval_js(format!(
                            "window.__stormOnSmtpTestResult && window.__stormOnSmtpTestResult({payload});"
                        ));
                        c.send_toast("error", format!("{err:#}"));
                    }
                }
            });
        }
        "boost_trackers" => {
            let hashes = extract_hashes(&msg.payload);
            ctrl.engine.boost_trackers(&hashes);
            ctrl.push_state();
        }
        "add_trackers" => {
            let hash = msg
                .payload
                .get("hash")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let urls = parse_string_vec(msg.payload.get("urls"));
            if !hash.is_empty() && !urls.is_empty() {
                ctrl.engine.add_trackers(&hash, &urls);
                spawn_async_detail_push(ctrl, hash);
                ctrl.push_state();
            }
        }
        "set_force_start" => {
            let hashes = extract_hashes(&msg.payload);
            let value = msg
                .payload
                .get("value")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                c.engine.set_force_start(&hashes, value).await;
                c.push_state();
            });
        }
        "set_sequential" => {
            let hashes = extract_hashes(&msg.payload);
            let value = msg
                .payload
                .get("value")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            ctrl.engine.set_sequential(&hashes, value);
            ctrl.push_state();
        }
        "set_first_last_piece" => {
            let hashes = extract_hashes(&msg.payload);
            let value = msg
                .payload
                .get("value")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            ctrl.engine.set_first_last_piece(&hashes, value);
            ctrl.push_state();
        }
        "set_torrent_limits" => {
            let hashes = extract_hashes(&msg.payload);
            let dl_bps = msg.payload.get("dl_bps").and_then(|v| v.as_u64());
            let up_bps = msg.payload.get("up_bps").and_then(|v| v.as_u64());
            ctrl.engine.set_torrent_limits(&hashes, dl_bps, up_bps);
            ctrl.push_state();
        }
        "set_file_priorities" => {
            let hash = msg
                .payload
                .get("hash")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let ids: Vec<usize> = msg
                .payload
                .get("ids")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_u64().map(|n| n as usize))
                        .collect()
                })
                .unwrap_or_default();
            let priority = msg
                .payload
                .get("priority")
                .and_then(|v| v.as_u64())
                .unwrap_or(1) as u8;
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                if let Err(err) = c.engine.set_file_priorities(&hash, &ids, priority).await {
                    c.send_toast("error", format!("{err:#}"));
                } else {
                    spawn_async_detail_push(&c, hash);
                }
                c.push_state();
            });
        }
        "set_location" => {
            let hashes = extract_hashes(&msg.payload);
            let location = msg
                .payload
                .get("location")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if !hashes.is_empty() && !location.is_empty() {
                let c = ctrl.clone();
                ctrl.rt.spawn(async move {
                    let eng = Arc::clone(&c.engine);
                    let res = tokio::task::spawn_blocking(move || {
                        eng.set_location(&hashes, &location)
                    })
                    .await;
                    match res {
                        Ok(Ok(())) => {}
                        Ok(Err(err)) => c.send_toast("error", format!("{err:#}")),
                        Err(err) => c.send_toast("error", format!("set_location failed: {err}")),
                    }
                    c.push_state();
                });
            }
        }
        "rename_torrent" => {
            let hash = msg
                .payload
                .get("hash")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let name = msg
                .payload
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if !hash.is_empty() && !name.is_empty() {
                if let Err(err) = ctrl.engine.rename_torrent(hash, name) {
                    ctrl.send_toast("error", format!("{err:#}"));
                }
                ctrl.push_state();
            }
        }
        "set_category" => {
            let hashes = extract_hashes(&msg.payload);
            let category = msg
                .payload
                .get("category")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            ctrl.engine.set_category(&hashes, category);
            ctrl.push_state();
        }
        "create_category" => {
            let name = msg
                .payload
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            let save_path = msg
                .payload
                .get("save_path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if !name.is_empty() {
                ctrl.engine.create_category(name, save_path);
                ctrl.push_state();
            }
        }
        "update_category" => {
            let old_name = msg
                .payload
                .get("old_name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            let name = msg
                .payload
                .get("name")
                .or_else(|| msg.payload.get("new_name"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            let save_path = msg
                .payload
                .get("save_path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if !name.is_empty() {
                ctrl.engine.update_category(old_name, name, save_path);
                ctrl.push_state();
            }
        }
        "create_preset_categories" => {
            let presets: Vec<(String, String)> = msg
                .payload
                .get("presets")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|item| {
                            let name = item.get("name").and_then(|v| v.as_str())?.trim().to_string();
                            if name.is_empty() {
                                return None;
                            }
                            let save_path = item
                                .get("save_path")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .trim()
                                .to_string();
                            Some((name, save_path))
                        })
                        .collect()
                })
                .unwrap_or_default();
            if !presets.is_empty() {
                ctrl.engine.create_preset_categories(&presets);
                ctrl.push_state();
            }
        }
        "delete_category" => {
            let name = msg
                .payload
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if !name.is_empty() {
                ctrl.engine.delete_category(name);
                ctrl.push_state();
            }
        }
        "tag_action" => {
            let action = msg
                .payload
                .get("action")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            let mut tags = parse_string_vec(msg.payload.get("tags"));
            if tags.is_empty() {
                if let Some(single) = msg.payload.get("tag").and_then(|v| v.as_str()) {
                    let t = single.trim();
                    if !t.is_empty() {
                        tags.push(t.to_string());
                    }
                }
            }
            if !tags.is_empty() {
                match action.as_str() {
                    "create" => {
                        ctrl.engine.create_tags(&tags);
                        ctrl.push_state();
                    }
                    "delete" => {
                        ctrl.engine.delete_tags(&tags);
                        ctrl.push_state();
                    }
                    _ => {}
                }
            }
        }
        "add_tags" => {
            let hashes = extract_hashes(&msg.payload);
            let tags = parse_string_vec(msg.payload.get("tags"));
            if !hashes.is_empty() {
                ctrl.engine.add_tags(&hashes, &tags);
                ctrl.push_state();
            }
        }
        "remove_tags" => {
            let hashes = extract_hashes(&msg.payload);
            let tags = parse_string_vec(msg.payload.get("tags"));
            if !hashes.is_empty() {
                ctrl.engine.remove_tags(&hashes, &tags);
                ctrl.push_state();
            }
        }
        "toggle_alt_speed" => {
            let active = ctrl.engine.toggle_alt_speed();
            ctrl.tray.update_alt_speed_active(active);
            ctrl.push_state();
        }
        "get_torrent_detail" => {
            if let Some(hash) = msg.payload.get("hash").and_then(|v| v.as_str()) {
                let clean = hash.trim().to_string();
                if !clean.is_empty() {
                    if let Some(inc) = msg.payload.get("include_files").and_then(|v| v.as_bool()) {
                        ctrl.detail_wants_files.store(inc, Ordering::Relaxed);
                    }
                    spawn_async_detail_push(ctrl, clean);
                }
            }
        }
        "pair_generate" => {
            let res = web::build_pair_generate_json(&ctrl.engine);
            ctrl.eval_js(format!(
                "window.__stormPairGenerated && window.__stormPairGenerated({res});"
            ));
        }
        "pair_info" => {
            let res = web::build_lan_info_json(&ctrl.engine, true);
            ctrl.eval_js(format!(
                "window.__stormPairInfo && window.__stormPairInfo({res});"
            ));
        }
        "pair_revoke" => {
            match ctrl.engine.pairing.revoke_all_devices() {
                Ok(revoked) => {
                    let res = json!({ "ok": true, "revoked": revoked });
                    ctrl.eval_js(format!(
                        "window.__stormPairRevoked && window.__stormPairRevoked({res});"
                    ));
                    let info = web::build_lan_info_json(&ctrl.engine, true);
                    ctrl.eval_js(format!(
                        "window.__stormPairInfo && window.__stormPairInfo({info});"
                    ));
                }
                Err(err) => ctrl.send_toast("error", err),
            }
        }
        "clear_logs" | "clear_log" => {
            ctrl.engine.clear_logs();
            ctrl.push_state();
        }
        "update_settings" => {
            let mut payload = msg.payload;
            if let Some(obj) = payload.as_object_mut() {
                let cur = ctrl
                    .engine
                    .settings
                    .read()
                    .unwrap_or_else(|e| e.into_inner())
                    .clone();
                obj.entry("sidebar_collapsed".to_string())
                    .or_insert_with(|| Value::Bool(cur.sidebar_collapsed));
                obj.entry("floating_widget_size".to_string())
                    .or_insert_with(|| Value::String(cur.floating_widget_size));
                obj.entry("floating_widget_always_on_top".to_string())
                    .or_insert_with(|| Value::Bool(cur.floating_widget_always_on_top));
                obj.entry("floating_widget_show_graph".to_string())
                    .or_insert_with(|| Value::Bool(cur.floating_widget_show_graph));
                obj.entry("floating_widget_show_top_torrent".to_string())
                    .or_insert_with(|| Value::Bool(cur.floating_widget_show_top_torrent));
                obj.entry("default_stop_condition".to_string())
                    .or_insert_with(|| Value::String(cur.default_stop_condition));
                obj.entry("default_content_layout".to_string())
                    .or_insert_with(|| Value::String(cur.default_content_layout));
                obj.entry("default_add_to_top_of_queue".to_string())
                    .or_insert_with(|| Value::Bool(cur.default_add_to_top_of_queue));
                obj.entry("default_skip_checking".to_string())
                    .or_insert_with(|| Value::Bool(cur.default_skip_checking));
                obj.entry("default_tags".to_string()).or_insert_with(|| {
                    serde_json::to_value(cur.default_tags).unwrap_or_else(|_| json!([]))
                });
                obj.entry("default_rom_filter_mode".to_string())
                    .or_insert_with(|| Value::String(cur.default_rom_filter_mode));
                obj.entry("default_rom_region_preset".to_string())
                    .or_insert_with(|| Value::String(cur.default_rom_region_preset));
                obj.entry("default_rom_1gar_regions".to_string())
                    .or_insert_with(|| {
                        serde_json::to_value(cur.default_rom_1gar_regions)
                            .unwrap_or_else(|_| json!(["Japan", "USA", "Europe", "World"]))
                    });
                obj.entry("default_rom_exclude_beta".to_string())
                    .or_insert_with(|| Value::Bool(cur.default_rom_exclude_beta));
                obj.entry("default_rom_exclude_proto".to_string())
                    .or_insert_with(|| Value::Bool(cur.default_rom_exclude_proto));
                obj.entry("default_rom_exclude_demo".to_string())
                    .or_insert_with(|| Value::Bool(cur.default_rom_exclude_demo));
                obj.entry("default_rom_exclude_sample".to_string())
                    .or_insert_with(|| Value::Bool(cur.default_rom_exclude_sample));
                obj.entry("default_rom_exclude_unl".to_string())
                    .or_insert_with(|| Value::Bool(cur.default_rom_exclude_unl));
                obj.entry("default_rom_exclude_pirate".to_string())
                    .or_insert_with(|| Value::Bool(cur.default_rom_exclude_pirate));
                obj.entry("default_rom_exclude_bios".to_string())
                    .or_insert_with(|| Value::Bool(cur.default_rom_exclude_bios));
                obj.entry("font_default_v2_migrated".to_string())
                    .or_insert_with(|| Value::Bool(cur.font_default_v2_migrated));
                obj.entry("skipped_update_version".to_string())
                    .or_insert_with(|| serde_json::to_value(cur.skipped_update_version).unwrap_or(Value::Null));
            }
            match serde_json::from_value::<AppSettings>(payload) {
                Ok(mut new_settings) => {
                    new_settings.floating_widget_size =
                        win_features::normalize_widget_size_mode(&new_settings.floating_widget_size)
                            .to_string();
                    crate::engine::normalize_add_default_settings(&mut new_settings);
                    if let Err(err) = apply_settings_update(ctrl, new_settings) {
                        ctrl.send_toast("error", format!("{err:#}"));
                    }
                }
                Err(err) => {
                    ctrl.send_toast("error", format!("Invalid settings: {err}"));
                }
            }
        }
        "open_data_dir" => {
            let _ = open::that(storage::app_data_dir());
        }
        "reset_settings" => {
            let mut defaults = AppSettings::default();
            defaults.download_dir = storage::default_download_dir().to_string_lossy().to_string();
            if let Err(err) = apply_settings_update(ctrl, defaults) {
                ctrl.send_toast("error", format!("{err:#}"));
            }
        }
        "export_settings" => {
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-export-settings".to_string())
                .spawn(move || {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name("storm_torrent_settings.json")
                        .add_filter("JSON", &["json"])
                        .save_file()
                    {
                        let snapshot = c
                            .engine
                            .settings
                            .read()
                            .unwrap_or_else(|e| e.into_inner())
                            .clone();
                        match storage::export_settings_to_file(&path, &snapshot) {
                            Ok(()) => {
                                let txt = if c.lang() == "ru" {
                                    "Настройки экспортированы"
                                } else {
                                    "Settings exported"
                                };
                                c.send_toast("success", txt);
                            }
                            Err(err) => c.send_toast("error", format!("{err:#}")),
                        }
                    }
                })
                .ok();
        }
        "import_settings" => {
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-import-settings".to_string())
                .spawn(move || {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("JSON", &["json"])
                        .pick_file()
                    {
                        match storage::import_settings_from_file(&path)
                            .and_then(|imported| apply_settings_update(&c, imported))
                        {
                            Ok(()) => {
                                let txt = if c.lang() == "ru" {
                                    "Настройки импортированы"
                                } else {
                                    "Settings imported"
                                };
                                c.send_toast("success", txt);
                            }
                            Err(err) => c.send_toast("error", format!("{err:#}")),
                        }
                    }
                })
                .ok();
        }
        "minerva_sync" | "sync_minerva" => {
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                match c.engine.sync_to_minerva().await {
                    Ok(status) => {
                        let mut res_json = TorrentEngine::minerva_status_json(&status);
                        if let Some(obj) = res_json.as_object_mut() {
                            obj.insert("action".to_string(), json!("sync"));
                        }
                        if let Ok(serialized) = serde_json::to_string(&res_json) {
                            c.eval_js(format!(
                                "window.__stormMinervaResult && window.__stormMinervaResult({serialized});"
                            ));
                        }
                        if status.connected {
                            let txt = if c.lang() == "ru" {
                                "Настройки синхронизированы с STORM MINERVA"
                            } else {
                                "Synced with STORM MINERVA"
                            };
                            c.send_toast("success", txt);
                        } else {
                            let err_txt = status
                                .error
                                .unwrap_or_else(|| "STORM MINERVA reachable, waiting for sync".to_string());
                            c.send_toast("error", err_txt);
                        }
                    }
                    Err(err) => {
                        let status = c.engine.build_full_state().minerva;
                        let mut res_json = TorrentEngine::minerva_status_json(&status);
                        if let Some(obj) = res_json.as_object_mut() {
                            obj.insert("action".to_string(), json!("sync"));
                        }
                        if let Ok(serialized) = serde_json::to_string(&res_json) {
                            c.eval_js(format!(
                                "window.__stormMinervaResult && window.__stormMinervaResult({serialized});"
                            ));
                        }
                        c.send_toast("error", format!("{err:#}"));
                    }
                }
                c.push_state();
            });
        }
        "minerva_test" | "check_minerva" => {
            if let Some(url) = msg
                .payload
                .get("url")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
            {
                let mut settings = ctrl
                    .engine
                    .settings
                    .read()
                    .unwrap_or_else(|e| e.into_inner())
                    .clone();
                if settings.minerva_url != url {
                    settings.minerva_url = url;
                    let _ = ctrl.engine.update_settings(settings);
                }
            }
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                let status = c.engine.check_minerva_status().await;
                let mut res_json = TorrentEngine::minerva_status_json(&status);
                if let Some(obj) = res_json.as_object_mut() {
                    obj.insert("action".to_string(), json!("test"));
                }
                if let Ok(serialized) = serde_json::to_string(&res_json) {
                    c.eval_js(format!(
                        "window.__stormMinervaResult && window.__stormMinervaResult({serialized});"
                    ));
                }
                if status.connected {
                    let txt = if c.lang() == "ru" {
                        "STORM MINERVA подключена"
                    } else {
                        "STORM MINERVA connected"
                    };
                    c.send_toast("success", txt);
                } else {
                    let err_txt = status
                        .error
                        .unwrap_or_else(|| "STORM MINERVA unreachable".to_string());
                    c.send_toast("error", err_txt);
                }
                c.push_state();
            });
        }
        "get_update_info" => {
            let info = ctrl.engine.get_update_info();
            if let Ok(serialized) = serde_json::to_string(&info) {
                ctrl.eval_js(format!(
                    "window.__stormOnUpdateChecked && window.__stormOnUpdateChecked({serialized});"
                ));
            }
            ctrl.push_state();
        }
        "check_updates" => {
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                if let Some(info) = c.engine.check_updates().await {
                    c.push_state();
                    if info.update_available {
                        if let Ok(serialized) = serde_json::to_string(&info) {
                            c.eval_js(format!(
                                "window.__stormOnUpdateChecked && window.__stormOnUpdateChecked({serialized});"
                            ));
                        }
                    } else if let Some(err) = info.error {
                        if let Ok(err_json) = serde_json::to_string(&err) {
                            c.eval_js(format!(
                                "window.__stormOnUpdateError && window.__stormOnUpdateError({err_json});"
                            ));
                        }
                        c.send_toast("error", err);
                    }
                } else {
                    c.push_state();
                }
            });
        }
        "download_update" => {
            let stored = ctrl.engine.get_update_info();
            let url = msg
                .payload
                .get("url")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .or(stored.download_url.clone())
                .unwrap_or_default();
            let asset_name = msg
                .payload
                .get("asset_name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .unwrap_or_else(|| stored.asset_name.clone());
            // Security: always use server-fetched release notes for SHA-256 verification (never trust client JS payload).
            let notes = stored.notes.clone().unwrap_or_default();

            if url.is_empty() || !updater::is_allowed_download_url(&url) {
                ctrl.eval_js(
                    "window.__stormUpdateDownload && window.__stormUpdateDownload(0, 0, 0, \"error\");"
                        .to_string(),
                );
                ctrl.send_toast("error", "Untrusted or missing update download URL");
                return;
            }

            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                let http = c.engine.http_client();
                let progress_ctrl = c.clone();
                let res = updater::download_installer(
                    &http,
                    &url,
                    &asset_name,
                    &notes,
                    move |downloaded, total, pct| {
                        progress_ctrl.eval_js(format!(
                            "window.__stormUpdateDownload && window.__stormUpdateDownload({downloaded}, {total}, {pct}, \"downloading\");"
                        ));
                    },
                )
                .await;

                match res {
                    Ok(installer_path) => {
                        c.eval_js(
                            "window.__stormUpdateDownload && window.__stormUpdateDownload(0, 0, 100, \"launching\");"
                                .to_string(),
                        );
                        let install_dir = std::env::current_exe()
                            .ok()
                            .and_then(|p| p.parent().map(|d| d.to_string_lossy().to_string()))
                            .unwrap_or_default();
                        let installer_args =
                            build_update_installer_args(&install_dir, storage::is_portable_mode());
                        let wide_op = to_wide("runas");
                        let wide_file = to_wide(&installer_path.to_string_lossy());
                        let wide_params = to_wide(&installer_args);
                        let code = unsafe {
                            ShellExecuteW(
                                ptr::null_mut(),
                                wide_op.as_ptr(),
                                wide_file.as_ptr(),
                                wide_params.as_ptr(),
                                ptr::null(),
                                SW_SHOWNORMAL,
                            ) as isize
                        };
                        if code > 32 {
                            c.web.shutdown();
                            c.tray.destroy();
                            c.widget.close();
                            c.engine.graceful_shutdown();
                            let _ = c.proxy.send_event(UserEvent::ExitApp);
                        } else {
                            c.eval_js(
                                "window.__stormUpdateDownload && window.__stormUpdateDownload(0, 0, 0, \"error\");"
                                    .to_string(),
                            );
                            c.send_toast(
                                "error",
                                format!("Failed to launch update installer (code {code})"),
                            );
                        }
                    }
                    Err(err) => {
                        c.eval_js(
                            "window.__stormUpdateDownload && window.__stormUpdateDownload(0, 0, 0, \"error\");"
                                .to_string(),
                        );
                        c.send_toast("error", err);
                    }
                }
            });
        }
        "enable_long_paths" => {
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-long-paths".to_string())
                .spawn(move || {
                    match storage::enable_windows_long_paths() {
                        Ok(()) => {
                            storage::invalidate_os_status_cache();
                            let txt = if c.lang() == "ru" {
                                "Поддержка длинных путей Windows включена"
                            } else {
                                "Windows Long Paths enabled"
                            };
                            c.send_toast("success", txt);
                        }
                        Err(err) => c.send_toast("error", format!("{err:#}")),
                    }
                    c.push_state();
                })
                .ok();
        }
        "add_firewall_rules" => {
            let (listen_port, web_port) = {
                let s = ctrl.engine.settings.read().unwrap_or_else(|e| e.into_inner());
                (s.listen_port, s.web_port)
            };
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-firewall".to_string())
                .spawn(move || {
                    match storage::add_firewall_exclusions(listen_port, web_port) {
                        Ok(()) => {
                            storage::invalidate_os_status_cache();
                            let txt = if c.lang() == "ru" {
                                "Правила брандмауэра добавлены"
                            } else {
                                "Firewall rules added"
                            };
                            c.send_toast("success", txt);
                        }
                        Err(err) => c.send_toast("error", format!("{err:#}")),
                    }
                    c.push_state();
                })
                .ok();
        }
        "register_associations" => {
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-assoc".to_string())
                .spawn(move || {
                    match storage::register_file_associations() {
                        Ok(()) => {
                            storage::invalidate_os_status_cache();
                            let txt = if c.lang() == "ru" {
                                "Ассоциации .torrent и magnet зарегистрированы"
                            } else {
                                "Registered .torrent and magnet associations"
                            };
                            c.send_toast("success", txt);
                        }
                        Err(err) => c.send_toast("error", format!("{err:#}")),
                    }
                    c.push_state();
                })
                .ok();
        }
        "scan_missing_roms" => {
            let save_path = msg
                .payload
                .get("save_path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let content_layout = msg
                .payload
                .get("content_layout")
                .and_then(|v| v.as_str())
                .unwrap_or("subfolder")
                .trim()
                .to_string();
            let torrent_name = msg
                .payload
                .get("torrent_name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let files: Vec<(usize, String)> = msg
                .payload
                .get("files")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|item| {
                            let idx = item.get("index").and_then(|v| v.as_u64())? as usize;
                            let name = item
                                .get("name")
                                .or_else(|| item.get("relative_path"))
                                .and_then(|v| v.as_str())?
                                .to_string();
                            Some((idx, name))
                        })
                        .collect()
                })
                .unwrap_or_default();
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-scan-missing-roms".to_string())
                .spawn(move || {
                    let scan_dir = if content_layout == "subfolder" && !torrent_name.is_empty() {
                        let sub = std::path::Path::new(&save_path).join(&torrent_name);
                        if sub.is_dir() {
                            sub.to_string_lossy().to_string()
                        } else {
                            save_path.clone()
                        }
                    } else {
                        save_path.clone()
                    };
                    let (existing_names, existing_stems) =
                        storage::scan_existing_files_in_dir(&scan_dir);
                    let mut missing_indices = Vec::new();
                    let mut existing_indices = Vec::new();
                    for (idx, fname) in &files {
                        let (base, stem) = storage::lowercase_name_and_stem(fname);
                        let found = (!base.is_empty() && existing_names.contains(&base))
                            || (!stem.is_empty() && existing_stems.contains(&stem));
                        if found {
                            existing_indices.push(*idx);
                        } else {
                            missing_indices.push(*idx);
                        }
                    }
                    let result = json!({
                        "save_path": save_path,
                        "missing_indices": missing_indices,
                        "existing_indices": existing_indices,
                        "missing_count": missing_indices.len(),
                        "existing_count": existing_indices.len(),
                        "total_count": files.len(),
                    });
                    if let Ok(json_str) = serde_json::to_string(&result) {
                        c.eval_js(format!(
                            "window.__stormMissingRomsResult && window.__stormMissingRomsResult({json_str});"
                        ));
                    }
                })
                .ok();
        }
        "inspect_magnet_url" => {
            let url = msg
                .payload
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                let payload = if url.is_empty() {
                    json!({ "ok": false, "url": url, "error": "Empty magnet URL" })
                } else {
                    match c.engine.inspect_magnet_url(&url).await {
                        Ok(preview) => json!({ "ok": true, "url": url, "preview": preview }),
                        Err(err) => {
                            let err_str = format!("{err:#}");
                            json!({ "ok": false, "url": url, "error": err_str })
                        }
                    }
                };
                if let Ok(json_str) = serde_json::to_string(&payload) {
                    c.eval_js(format!(
                        "window.__stormMagnetMetadata && window.__stormMagnetMetadata({json_str});"
                    ));
                }
            });
        }
        "save_torrent_copy" => {
            let b64 = msg
                .payload
                .get("base64")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let info_hash = msg
                .payload
                .get("info_hash")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let raw_name = msg
                .payload
                .get("default_name")
                .or_else(|| msg.payload.get("name"))
                .and_then(|v| v.as_str())
                .unwrap_or("torrent.torrent")
                .trim();
            let default_name = if raw_name.is_empty() {
                "torrent.torrent".to_string()
            } else if raw_name.to_ascii_lowercase().ends_with(".torrent") {
                raw_name.to_string()
            } else {
                format!("{raw_name}.torrent")
            };
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-save-torrent-copy".to_string())
                .spawn(move || {
                    let bytes = if !b64.trim().is_empty() {
                        match B64.decode(b64.trim()) {
                            Ok(b) if !b.is_empty() => b,
                            Ok(_) => {
                                c.send_toast("error", "Empty torrent data");
                                return;
                            }
                            Err(err) => {
                                c.send_toast("error", format!("Invalid base64 torrent payload: {err}"));
                                return;
                            }
                        }
                    } else if let Some(b) = c.engine.get_torrent_bytes(&info_hash) {
                        b
                    } else {
                        let txt = if c.lang() == "ru" {
                            "Данные .torrent недоступны для этого элемента"
                        } else {
                            "Torrent file bytes are not available yet"
                        };
                        c.send_toast("error", txt);
                        return;
                    };
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name(&default_name)
                        .add_filter("Torrent", &["torrent"])
                        .save_file()
                    {
                        match std::fs::write(storage::to_long_path(&path), bytes) {
                            Ok(()) => {
                                let txt = if c.lang() == "ru" {
                                    "Торрент-файл сохранён"
                                } else {
                                    "Torrent file saved"
                                };
                                c.send_toast("success", txt);
                            }
                            Err(err) => c.send_toast("error", format!("{err}")),
                        }
                    }
                })
                .ok();
        }
        "export_dat_file" => {
            let collection_name = msg
                .payload
                .get("name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("STORM TORRENT Collection")
                .to_string();
            let files: Vec<(String, u64)> = msg
                .payload
                .get("files")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|item| {
                            let fname = item
                                .get("name")
                                .or_else(|| item.get("relative_path"))
                                .and_then(|v| v.as_str())?
                                .to_string();
                            let size = item
                                .get("size")
                                .or_else(|| item.get("size_bytes"))
                                .and_then(|v| v.as_u64())
                                .unwrap_or(0);
                            Some((fname, size))
                        })
                        .collect()
                })
                .unwrap_or_default();
            let default_dat_name = format!("{collection_name}.dat");
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-export-dat".to_string())
                .spawn(move || {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name(&default_dat_name)
                        .add_filter("Logiqx DAT", &["dat", "xml"])
                        .save_file()
                    {
                        let xml = storage::build_logiqx_dat_xml(&collection_name, &files);
                        match std::fs::write(storage::to_long_path(&path), xml.as_bytes()) {
                            Ok(()) => {
                                let txt = if c.lang() == "ru" {
                                    "DAT-файл экспортирован"
                                } else {
                                    "DAT file exported"
                                };
                                c.send_toast("success", txt);
                            }
                            Err(err) => c.send_toast("error", format!("{err}")),
                        }
                    }
                })
                .ok();
        }
        "import_dat_filter" => {
            let files: Vec<(usize, String)> = msg
                .payload
                .get("files")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|item| {
                            let idx = item.get("index").and_then(|v| v.as_u64())? as usize;
                            let name = item
                                .get("name")
                                .or_else(|| item.get("relative_path"))
                                .and_then(|v| v.as_str())?
                                .to_string();
                            Some((idx, name))
                        })
                        .collect()
                })
                .unwrap_or_default();
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-import-dat".to_string())
                .spawn(move || {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Logiqx DAT / XML", &["dat", "xml"])
                        .pick_file()
                    {
                        match std::fs::read(storage::to_long_path(&path)) {
                            Ok(bytes) => {
                                let xml = String::from_utf8_lossy(&bytes);
                                let dat_names = storage::parse_dat_rom_names(&xml);
                                let mut matched_indices = Vec::new();
                                for (idx, fname) in &files {
                                    let (base, stem) = storage::lowercase_name_and_stem(fname);
                                    let matched = (!base.is_empty() && dat_names.contains(&base))
                                        || (!stem.is_empty() && dat_names.contains(&stem));
                                    if matched {
                                        matched_indices.push(*idx);
                                    }
                                }
                                let result = json!({
                                    "dat_path": path.to_string_lossy().to_string(),
                                    "dat_entries": dat_names.len(),
                                    "matched_indices": matched_indices,
                                    "matched_count": matched_indices.len(),
                                    "total_count": files.len(),
                                });
                                if let Ok(json_str) = serde_json::to_string(&result) {
                                    c.eval_js(format!(
                                        "window.__stormDatFilterResult && window.__stormDatFilterResult({json_str});"
                                    ));
                                }
                            }
                            Err(err) => c.send_toast("error", format!("{err}")),
                        }
                    }
                })
                .ok();
        }
        "pick_incomplete_dir" => {
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-incomplete-dir-picker".to_string())
                .spawn(move || {
                    if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                        let path_str = folder.to_string_lossy().to_string();
                        if let Ok(p_json) = serde_json::to_string(&path_str) {
                            c.eval_js(format!(
                                "window.__stormBrowseResult && window.__stormBrowseResult(\"add_temp_path\", {p_json});"
                            ));
                        }
                    }
                })
                .ok();
        }
        "edit_tracker" => {
            let hash = msg
                .payload
                .get("hash")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let old_url = msg
                .payload
                .get("old_url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let new_url = msg
                .payload
                .get("new_url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if !hash.is_empty() && !old_url.is_empty() && !new_url.is_empty() {
                match ctrl.engine.edit_tracker(hash, old_url, new_url) {
                    Ok(()) => {
                        spawn_async_detail_push(ctrl, hash.to_string());
                        ctrl.push_state();
                    }
                    Err(err) => ctrl.send_toast("error", format!("{err:#}")),
                }
            }
        }
        "remove_tracker" => {
            let hash = msg
                .payload
                .get("hash")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let url = msg
                .payload
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if !hash.is_empty() && !url.is_empty() {
                match ctrl.engine.remove_tracker(hash, url) {
                    Ok(()) => {
                        spawn_async_detail_push(ctrl, hash.to_string());
                        ctrl.push_state();
                    }
                    Err(err) => ctrl.send_toast("error", format!("{err:#}")),
                }
            }
        }
        "add_web_seed" => {
            let hash = msg
                .payload
                .get("hash")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let url = msg
                .payload
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if !hash.is_empty() && !url.is_empty() {
                match ctrl.engine.add_web_seed(hash, url) {
                    Ok(()) => {
                        spawn_async_detail_push(ctrl, hash.to_string());
                        ctrl.push_state();
                    }
                    Err(err) => ctrl.send_toast("error", format!("{err:#}")),
                }
            }
        }
        "remove_web_seed" => {
            let hash = msg
                .payload
                .get("hash")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let url = msg
                .payload
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if !hash.is_empty() && !url.is_empty() {
                match ctrl.engine.remove_web_seed(hash, url) {
                    Ok(()) => {
                        spawn_async_detail_push(ctrl, hash.to_string());
                        ctrl.push_state();
                    }
                    Err(err) => ctrl.send_toast("error", format!("{err:#}")),
                }
            }
        }
        "test_web_seed" => {
            let url = msg
                .payload
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                let res = c.engine.test_web_seed(&url).await;
                c.eval_js(format!(
                    "window.__stormWebSeedTestResult && window.__stormWebSeedTestResult({res});"
                ));
            });
        }
        "refresh_tracker_list" => {
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                let res = c.engine.refresh_tracker_list_subscription().await;
                let ok = res.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
                let msg_txt = res
                    .get("message")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                c.eval_js(format!(
                    "window.__stormTrackerListResult && window.__stormTrackerListResult({res});"
                ));
                if !msg_txt.is_empty() {
                    c.send_toast(if ok { "success" } else { "error" }, msg_txt);
                }
                c.push_state();
            });
        }
        "rename_file" => {
            let hash = msg
                .payload
                .get("hash")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let new_path = msg
                .payload
                .get("new_path")
                .or_else(|| msg.payload.get("name"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let idx_opt = msg
                .payload
                .get("file_idx")
                .or_else(|| msg.payload.get("index"))
                .and_then(|v| v.as_u64())
                .map(|v| v as usize);
            let old_path = msg
                .payload
                .get("old_path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if !hash.is_empty() && !new_path.trim().is_empty() {
                let c = ctrl.clone();
                ctrl.rt.spawn(async move {
                    let eng = Arc::clone(&c.engine);
                    let h = hash.clone();
                    let res = tokio::task::spawn_blocking(move || {
                        if let Some(idx) = idx_opt {
                            eng.rename_file_by_index(&h, idx, &new_path)
                        } else {
                            eng.rename_file(&h, &old_path, &new_path)
                        }
                    })
                    .await;
                    match res {
                        Ok(Ok(())) => {
                            spawn_async_detail_push(&c, hash);
                            c.push_state();
                        }
                        Ok(Err(err)) => c.send_toast("error", format!("{err:#}")),
                        Err(err) => c.send_toast("error", format!("rename_file failed: {err}")),
                    }
                });
            }
        }
        "rename_folder" => {
            let hash = msg
                .payload
                .get("hash")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let old_path = msg
                .payload
                .get("old_path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let new_path = msg
                .payload
                .get("new_path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if !hash.is_empty() && !old_path.trim().is_empty() && !new_path.trim().is_empty() {
                let c = ctrl.clone();
                ctrl.rt.spawn(async move {
                    let eng = Arc::clone(&c.engine);
                    let h = hash.clone();
                    let res = tokio::task::spawn_blocking(move || {
                        eng.rename_folder(&h, &old_path, &new_path)
                    })
                    .await;
                    match res {
                        Ok(Ok(())) => {
                            spawn_async_detail_push(&c, hash);
                            c.push_state();
                        }
                        Ok(Err(err)) => c.send_toast("error", format!("{err:#}")),
                        Err(err) => c.send_toast("error", format!("rename_folder failed: {err}")),
                    }
                });
            }
        }
        "create_torrent" => {
            match serde_json::from_value::<CreateTorrentRequest>(msg.payload) {
                Ok(req) => {
                    ctrl.engine.start_create_torrent(req);
                    ctrl.push_state();
                }
                Err(err) => ctrl.send_toast("error", format!("Invalid create_torrent request: {err}")),
            }
        }
        "cancel_create_torrent" => {
            ctrl.engine.cancel_create_torrent();
            ctrl.push_state();
        }
        "inspect_create_source" => {
            let path_str = msg
                .payload
                .get("path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if !path_str.is_empty() {
                let c = ctrl.clone();
                ctrl.rt.spawn_blocking(move || {
                    match TorrentEngine::inspect_create_source(Path::new(&path_str)) {
                        Ok(info) => {
                            if let Ok(json_info) = serde_json::to_string(&info) {
                                c.eval_js(format!(
                                    "window.__stormCreateSourceInfo && window.__stormCreateSourceInfo({json_info});"
                                ));
                            }
                        }
                        Err(err) => {
                            let payload = json!({
                                "path": path_str,
                                "error": format!("{err:#}"),
                            });
                            c.eval_js(format!(
                                "window.__stormCreateSourceInfo && window.__stormCreateSourceInfo({payload});"
                            ));
                        }
                    }
                });
            }
        }
        "pick_source_file" => {
            let target = msg
                .payload
                .get("target")
                .and_then(|v| v.as_str())
                .unwrap_or("create_source_path")
                .to_string();
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-source-file-picker".to_string())
                .spawn(move || {
                    if let Some(file) = rfd::FileDialog::new().pick_file() {
                        let path_str = file.to_string_lossy().to_string();
                        if let (Ok(t_json), Ok(p_json)) =
                            (serde_json::to_string(&target), serde_json::to_string(&path_str))
                        {
                            c.eval_js(format!(
                                "window.__stormBrowseResult && window.__stormBrowseResult({t_json}, {p_json});"
                            ));
                        }
                    }
                })
                .ok();
        }
        "pick_source_folder" => {
            let target = msg
                .payload
                .get("target")
                .and_then(|v| v.as_str())
                .unwrap_or("create_source_path")
                .to_string();
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-source-folder-picker".to_string())
                .spawn(move || {
                    if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                        let path_str = folder.to_string_lossy().to_string();
                        if let (Ok(t_json), Ok(p_json)) =
                            (serde_json::to_string(&target), serde_json::to_string(&path_str))
                        {
                            c.eval_js(format!(
                                "window.__stormBrowseResult && window.__stormBrowseResult({t_json}, {p_json});"
                            ));
                        }
                    }
                })
                .ok();
        }
        "pick_save_torrent_file" => {
            let default_name = msg
                .payload
                .get("default_name")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .unwrap_or("archive.torrent")
                .to_string();
            let target = msg
                .payload
                .get("target")
                .and_then(|v| v.as_str())
                .unwrap_or("create_output_path")
                .to_string();
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-save-torrent-picker".to_string())
                .spawn(move || {
                    if let Some(file) = rfd::FileDialog::new()
                        .set_file_name(&default_name)
                        .add_filter("Torrent", &["torrent"])
                        .save_file()
                    {
                        let path_str = file.to_string_lossy().to_string();
                        if let (Ok(t_json), Ok(p_json)) =
                            (serde_json::to_string(&target), serde_json::to_string(&path_str))
                        {
                            c.eval_js(format!(
                                "window.__stormBrowseResult && window.__stormBrowseResult({t_json}, {p_json});"
                            ));
                        }
                    }
                })
                .ok();
        }
        "pick_blocklist_file" => {
            let target = msg
                .payload
                .get("target")
                .and_then(|v| v.as_str())
                .unwrap_or("ip_blocklist_url")
                .to_string();
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-blocklist-picker".to_string())
                .spawn(move || {
                    if let Some(file) = rfd::FileDialog::new()
                        .add_filter("IP Blocklist", &["p2p", "txt", "dat", "gz"])
                        .pick_file()
                    {
                        let path_str = file.to_string_lossy().to_string();
                        let count = network_guard::count_local_blocklist_entries(&path_str);
                        if let (Ok(t_json), Ok(p_json)) =
                            (serde_json::to_string(&target), serde_json::to_string(&path_str))
                        {
                            c.eval_js(format!(
                                "window.__stormBrowseResult && window.__stormBrowseResult({t_json}, {p_json});"
                            ));
                        }
                        if let Some(n) = count {
                            let payload = json!({ "path": path_str, "entries": n });
                            c.eval_js(format!(
                                "window.__stormBlocklistInfo && window.__stormBlocklistInfo({payload});"
                            ));
                        }
                    }
                })
                .ok();
        }
        "get_rss" => {
            let store = ctrl.engine.get_rss_store();
            if let Ok(json_rss) = serde_json::to_string(&store) {
                ctrl.eval_js(format!(
                    "window.__stormReceiveRss && window.__stormReceiveRss({json_rss});"
                ));
            }
        }
        "get_rss_recommendations" => {
            let list = TorrentEngine::rss_recommendations();
            if let Ok(json_list) = serde_json::to_string(&list) {
                ctrl.eval_js(format!(
                    "window.__stormRssRecommendations && window.__stormRssRecommendations({json_list});"
                ));
            }
        }
        "add_rss_feed" => {
            let name = msg
                .payload
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let url = msg
                .payload
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let interval = msg
                .payload
                .get("poll_interval_mins")
                .and_then(|v| v.as_u64())
                .unwrap_or(15) as u32;
            match ctrl.engine.add_rss_feed(name, url, interval) {
                Ok(feed) => {
                    let store = ctrl.engine.get_rss_store();
                    if let Ok(json_rss) = serde_json::to_string(&store) {
                        ctrl.eval_js(format!(
                            "window.__stormReceiveRss && window.__stormReceiveRss({json_rss});"
                        ));
                    }
                    let c = ctrl.clone();
                    let fid = feed.id;
                    ctrl.rt.spawn(async move {
                        if let Ok(updated) = c.engine.refresh_rss_feed(Some(&fid)).await {
                            if let Ok(json_rss) = serde_json::to_string(&updated) {
                                c.eval_js(format!(
                                    "window.__stormReceiveRss && window.__stormReceiveRss({json_rss});"
                                ));
                            }
                        }
                        c.push_state();
                    });
                }
                Err(err) => ctrl.send_toast("error", format!("{err:#}")),
            }
        }
        "remove_rss_feed" => {
            let id = msg.payload.get("id").and_then(|v| v.as_str()).unwrap_or("");
            match ctrl.engine.remove_rss_feed(id) {
                Ok(()) => {
                    let store = ctrl.engine.get_rss_store();
                    if let Ok(json_rss) = serde_json::to_string(&store) {
                        ctrl.eval_js(format!(
                            "window.__stormReceiveRss && window.__stormReceiveRss({json_rss});"
                        ));
                    }
                }
                Err(err) => ctrl.send_toast("error", format!("{err:#}")),
            }
        }
        "toggle_rss_feed" => {
            let id = msg.payload.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let enabled = msg
                .payload
                .get("enabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            match ctrl.engine.toggle_rss_feed(id, enabled) {
                Ok(()) => {
                    let store = ctrl.engine.get_rss_store();
                    if let Ok(json_rss) = serde_json::to_string(&store) {
                        ctrl.eval_js(format!(
                            "window.__stormReceiveRss && window.__stormReceiveRss({json_rss});"
                        ));
                    }
                }
                Err(err) => ctrl.send_toast("error", format!("{err:#}")),
            }
        }
        "refresh_rss" => {
            let id = msg
                .payload
                .get("id")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                match c.engine.refresh_rss_feed(id.as_deref()).await {
                    Ok(store) => {
                        if let Ok(json_rss) = serde_json::to_string(&store) {
                            c.eval_js(format!(
                                "window.__stormReceiveRss && window.__stormReceiveRss({json_rss});"
                            ));
                        }
                    }
                    Err(err) => c.send_toast("error", format!("{err:#}")),
                }
                c.push_state();
            });
        }
        "save_rss_rule" => {
            match serde_json::from_value::<RssAutoRule>(msg.payload) {
                Ok(rule) => match ctrl.engine.update_rss_rule(rule) {
                    Ok(_) => {
                        let store = ctrl.engine.get_rss_store();
                        if let Ok(json_rss) = serde_json::to_string(&store) {
                            ctrl.eval_js(format!(
                                "window.__stormReceiveRss && window.__stormReceiveRss({json_rss});"
                            ));
                        }
                    }
                    Err(err) => ctrl.send_toast("error", format!("{err:#}")),
                },
                Err(err) => ctrl.send_toast("error", format!("Invalid RSS rule: {err}")),
            }
        }
        "remove_rss_rule" => {
            let id = msg.payload.get("id").and_then(|v| v.as_str()).unwrap_or("");
            match ctrl.engine.remove_rss_rule(id) {
                Ok(()) => {
                    let store = ctrl.engine.get_rss_store();
                    if let Ok(json_rss) = serde_json::to_string(&store) {
                        ctrl.eval_js(format!(
                            "window.__stormReceiveRss && window.__stormReceiveRss({json_rss});"
                        ));
                    }
                }
                Err(err) => ctrl.send_toast("error", format!("{err:#}")),
            }
        }
        "download_rss_item" => {
            let feed_id = msg
                .payload
                .get("feed_id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let guid = msg
                .payload
                .get("guid")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                match c.engine.download_rss_item(&feed_id, &guid).await {
                    Ok(_) => {
                        let store = c.engine.get_rss_store();
                        if let Ok(json_rss) = serde_json::to_string(&store) {
                            c.eval_js(format!(
                                "window.__stormReceiveRss && window.__stormReceiveRss({json_rss});"
                            ));
                        }
                        let txt = if c.lang() == "ru" {
                            "Торрент из RSS добавлен"
                        } else {
                            "RSS item added"
                        };
                        c.send_toast("success", txt);
                    }
                    Err(err) => c.send_toast("error", format!("{err:#}")),
                }
                c.push_state();
            });
        }
        "list_network_interfaces" => {
            let c = ctrl.clone();
            ctrl.rt.spawn_blocking(move || {
                let ifaces = c.engine.list_network_interfaces();
                if let Ok(json_ifaces) = serde_json::to_string(&ifaces) {
                    c.eval_js(format!(
                        "window.__stormNetworkInterfaces && window.__stormNetworkInterfaces({json_ifaces});"
                    ));
                }
            });
        }
        "diagnose_port" => {
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                let res = c.engine.diagnose_port().await;
                if let Ok(json_res) = serde_json::to_string(&res) {
                    c.eval_js(format!(
                        "window.__stormPortCheckResult && window.__stormPortCheckResult({json_res});"
                    ));
                }
                c.push_state();
            });
        }
        "reset_lifetime_stats" => {
            ctrl.engine.reset_lifetime_stats();
            ctrl.push_state();
        }
        "toggle_floating_widget" => {
            let explicit = msg.payload.get("enabled").and_then(|v| v.as_bool());
            let (next_enabled, updated_settings) = {
                let mut s = ctrl
                    .engine
                    .settings
                    .write()
                    .unwrap_or_else(|e| e.into_inner());
                let next = explicit.unwrap_or(!s.floating_widget_enabled);
                s.floating_widget_enabled = next;
                (next, s.clone())
            };
            ctrl.widget.set_visible(next_enabled);
            ctrl.engine.set_floating_widget_visible(next_enabled);
            if next_enabled {
                ctrl.widget
                    .update(ctrl.engine.build_floating_widget_snapshot());
            }
            ctrl.rt.spawn_blocking(move || {
                let _ = storage::save_settings(&updated_settings);
            });
            ctrl.push_state();
        }
        "export_full_backup" => {
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-export-backup".to_string())
                .spawn(move || {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name("storm_torrent_backup.zip")
                        .add_filter("ZIP Archive", &["zip"])
                        .save_file()
                    {
                        match c.engine.export_full_backup(&path) {
                            Ok(summary) => {
                                let payload = json!({
                                    "ok": true,
                                    "action": "export",
                                    "path": path.to_string_lossy().to_string(),
                                    "summary": summary,
                                });
                                c.eval_js(format!(
                                    "window.__stormBackupResult && window.__stormBackupResult({payload});"
                                ));
                                let txt = if c.lang() == "ru" {
                                    format!(
                                        "Резервная копия создана ({} файлов)",
                                        summary.files_count
                                    )
                                } else {
                                    format!("Backup exported ({} files)", summary.files_count)
                                };
                                c.send_toast("success", txt);
                            }
                            Err(err) => c.send_toast("error", format!("{err:#}")),
                        }
                    }
                })
                .ok();
        }
        "import_full_backup" => {
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-import-backup".to_string())
                .spawn(move || {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("ZIP Archive", &["zip"])
                        .pick_file()
                    {
                        match c.engine.import_full_backup(&path) {
                            Ok(summary) => {
                                let snap = c
                                    .engine
                                    .settings
                                    .read()
                                    .unwrap_or_else(|e| e.into_inner())
                                    .clone();
                                c.tray.update_theme(&snap.theme, &snap.accent);
                                c.tray.update_language(&snap.language);
                                c.tray.update_alt_speed_active(snap.alt_speed_enabled);
                                c.widget.set_visible(snap.floating_widget_enabled);
                                c.engine
                                    .set_floating_widget_visible(snap.floating_widget_enabled);
                                if snap.floating_widget_enabled {
                                    c.widget
                                        .update(c.engine.build_floating_widget_snapshot());
                                }
                                let _ = c.proxy.send_event(UserEvent::ApplyAppearance {
                                    theme: snap.theme.clone(),
                                });
                                let payload = json!({
                                    "ok": true,
                                    "action": "import",
                                    "path": path.to_string_lossy().to_string(),
                                    "summary": summary,
                                });
                                c.eval_js(format!(
                                    "window.__stormBackupResult && window.__stormBackupResult({payload});"
                                ));
                                let txt = if c.lang() == "ru" {
                                    format!(
                                        "Резервная копия восстановлена ({} файлов)",
                                        summary.files_count
                                    )
                                } else {
                                    format!("Backup restored ({} files)", summary.files_count)
                                };
                                c.send_toast("success", txt);
                                c.push_state();
                            }
                            Err(err) => c.send_toast("error", format!("{err:#}")),
                        }
                    }
                })
                .ok();
        }
        "export_tasks_snapshot" => {
            let opts: crate::tasks_snapshot::TaskSnapshotExportOptions =
                serde_json::from_value(msg.payload).unwrap_or_default();
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-export-tasks-snapshot".to_string())
                .spawn(move || {
                    if let Some(dest) = rfd::FileDialog::new()
                        .add_filter("STORM TORRENT Tasks Snapshot", &["stormtasks"])
                        .set_file_name(crate::tasks_snapshot::make_timestamped_snapshot_filename())
                        .save_file()
                    {
                        let payload = match c.engine.export_tasks_snapshot(&dest, &opts) {
                            Ok(res) => {
                                let mut val = serde_json::to_value(&res).unwrap_or_else(|_| json!({}));
                                if let Some(obj) = val.as_object_mut() {
                                    obj.insert("ok".to_string(), json!(true));
                                }
                                val
                            }
                            Err(err) => json!({
                                "ok": false,
                                "error": format!("{err:#}"),
                            }),
                        };
                        if let Ok(json_str) = serde_json::to_string(&payload) {
                            c.eval_js(format!(
                                "window.__stormTaskSnapshotExportResult && window.__stormTaskSnapshotExportResult({json_str});"
                            ));
                        }
                    }
                })
                .ok();
        }
        "pick_inspect_tasks_snapshot" => {
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-inspect-tasks-snapshot".to_string())
                .spawn(move || {
                    if let Some(src) = rfd::FileDialog::new()
                        .add_filter("STORM TORRENT Tasks Snapshot", &["stormtasks", "zip"])
                        .pick_file()
                    {
                        let payload = match c.engine.inspect_tasks_snapshot_file(&src) {
                            Ok(preview) => {
                                let mut val =
                                    serde_json::to_value(&preview).unwrap_or_else(|_| json!({}));
                                if let Some(obj) = val.as_object_mut() {
                                    obj.insert("ok".to_string(), json!(true));
                                }
                                val
                            }
                            Err(err) => json!({
                                "ok": false,
                                "error": format!("{err:#}"),
                            }),
                        };
                        if let Ok(json_str) = serde_json::to_string(&payload) {
                            c.eval_js(format!(
                                "window.__stormTaskSnapshotPreview && window.__stormTaskSnapshotPreview({json_str});"
                            ));
                        }
                    }
                })
                .ok();
        }
        "restore_tasks_snapshot" => {
            let source_path = msg
                .payload
                .get("source_path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let opts: crate::tasks_snapshot::TaskSnapshotRestoreOptions =
                serde_json::from_value(msg.payload).unwrap_or_default();
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-restore-tasks-snapshot".to_string())
                .spawn(move || {
                    let payload = if source_path.is_empty() {
                        json!({
                            "ok": false,
                            "error": "Source snapshot path is empty",
                        })
                    } else {
                        match c
                            .rt
                            .block_on(c.engine.restore_tasks_snapshot_file(Path::new(&source_path), opts))
                        {
                            Ok(res) => {
                                c.push_state();
                                let mut val =
                                    serde_json::to_value(&res).unwrap_or_else(|_| json!({}));
                                if let Some(obj) = val.as_object_mut() {
                                    obj.insert("ok".to_string(), json!(true));
                                }
                                val
                            }
                            Err(err) => json!({
                                "ok": false,
                                "error": format!("{err:#}"),
                            }),
                        }
                    };
                    if let Ok(json_str) = serde_json::to_string(&payload) {
                        c.eval_js(format!(
                            "window.__stormTaskSnapshotRestoreResult && window.__stormTaskSnapshotRestoreResult({json_str});"
                        ));
                    }
                })
                .ok();
        }
        "pick_snapshot_dir" => {
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-snapshot-dir-picker".to_string())
                .spawn(move || {
                    if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                        let path_str = folder.to_string_lossy().to_string();
                        if let Ok(json_str) = serde_json::to_string(&path_str) {
                            c.eval_js(format!(
                                "window.__stormSnapshotDirPicked && window.__stormSnapshotDirPicked({json_str});"
                            ));
                        }
                    }
                })
                .ok();
        }
        "pick_remap_folder" => {
            let index = msg.payload.get("index").cloned().unwrap_or_else(|| json!(0));
            let current = msg
                .payload
                .get("current")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-remap-folder-picker".to_string())
                .spawn(move || {
                    let mut dlg = rfd::FileDialog::new();
                    if let Some(cur) = current {
                        let p = Path::new(&cur);
                        if p.exists() {
                            dlg = dlg.set_directory(p);
                        }
                    }
                    if let Some(folder) = dlg.pick_folder() {
                        let payload = json!({
                            "index": index,
                            "path": folder.to_string_lossy().to_string(),
                        });
                        if let Ok(json_str) = serde_json::to_string(&payload) {
                            c.eval_js(format!(
                                "window.__stormRemapFolderPicked && window.__stormRemapFolderPicked({json_str});"
                            ));
                        }
                    }
                })
                .ok();
        }
        "save_table_columns" => {
            let cols_val = msg
                .payload
                .get("columns")
                .cloned()
                .unwrap_or(msg.payload);
            if let Ok(cols) = serde_json::from_value::<Vec<TableColumnConfig>>(cols_val) {
                if !cols.is_empty() {
                    let snapshot = {
                        let mut s = ctrl
                            .engine
                            .settings
                            .write()
                            .unwrap_or_else(|e| e.into_inner());
                        s.table_columns = cols;
                        s.clone()
                    };
                    ctrl.rt.spawn_blocking(move || {
                        let _ = storage::save_settings(&snapshot);
                    });
                }
            }
        }
        _ => {}
    }
}

fn spawn_async_detail_push(ctrl: &AppController, hash: String) {
    if !ctrl.detail_drawer_open.load(Ordering::Relaxed) {
        return;
    }
    let include_files = ctrl.detail_wants_files.load(Ordering::Relaxed);
    let req_gen = ctrl.detail_req_gen.fetch_add(1, Ordering::SeqCst) + 1;
    let current_gen = Arc::clone(&ctrl.detail_req_gen);
    let engine = Arc::clone(&ctrl.engine);
    let proxy = ctrl.proxy.clone();
    ctrl.rt.spawn(async move {
        let detail_opt = tokio::task::spawn_blocking(move || {
            engine.get_torrent_detail_opts(&hash, include_files)
        })
        .await
        .ok()
        .flatten();
        if req_gen != current_gen.load(Ordering::SeqCst) {
            return;
        }
        if let Some(detail) = detail_opt {
            if let Ok(json_detail) = serde_json::to_string(&detail) {
                if req_gen == current_gen.load(Ordering::SeqCst) {
                    let _ = proxy.send_event(UserEvent::EvalJs(format!(
                        "window.__stormReceiveDetail && window.__stormReceiveDetail({json_detail});"
                    )));
                }
            }
        }
    });
}

fn spawn_async_state_push(ctrl: &AppController, selected_hash: Option<String>) {
    if ctrl
        .state_push_in_flight
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }
    let drawer_open = ctrl.detail_drawer_open.load(Ordering::Relaxed);
    let include_files = ctrl.detail_wants_files.load(Ordering::Relaxed);
    let effective_sel = if drawer_open { selected_hash } else { None };
    let detail_gen = ctrl.detail_req_gen.load(Ordering::SeqCst);
    let current_detail_gen = Arc::clone(&ctrl.detail_req_gen);
    let in_flight = Arc::clone(&ctrl.state_push_in_flight);
    let icon_sent = Arc::clone(&ctrl.icon_sent_to_ui);
    let engine = Arc::clone(&ctrl.engine);
    let proxy = ctrl.proxy.clone();
    ctrl.rt.spawn(async move {
        let res = tokio::task::spawn_blocking(move || {
            engine.build_state_and_detail_opts(effective_sel.as_deref(), include_files)
        })
        .await;
        in_flight.store(false, Ordering::SeqCst);
        let Ok((mut state, detail_opt)) = res else {
            return;
        };
        if icon_sent.swap(true, Ordering::Relaxed) {
            state.app_icon_data_uri.clear();
        }
        if let Ok(json_state) = serde_json::to_string(&state) {
            let mut script = format!(
                "window.__stormReceiveState && window.__stormReceiveState({json_state});"
            );
            if detail_gen == current_detail_gen.load(Ordering::SeqCst) {
                if let Some(detail) = detail_opt {
                    if let Ok(json_detail) = serde_json::to_string(&detail) {
                        script.push_str(&format!(
                            "window.__stormReceiveDetail && window.__stormReceiveDetail({json_detail});"
                        ));
                    }
                }
            }
            let _ = proxy.send_event(UserEvent::EvalJs(script));
        }
    });
}

#[allow(dead_code)]
fn push_state_and_selected_detail(
    webview: &WebView,
    engine: &TorrentEngine,
    selected_hash: Option<&str>,
) {
    let (state, detail_opt) = engine.build_state_and_detail(selected_hash);
    if let Ok(json_state) = serde_json::to_string(&state) {
        let script = if let Some(detail) = detail_opt {
            if let Ok(json_detail) = serde_json::to_string(&detail) {
                format!(
                    "window.__stormReceiveState && window.__stormReceiveState({json_state});window.__stormReceiveDetail && window.__stormReceiveDetail({json_detail});"
                )
            } else {
                format!(
                    "window.__stormReceiveState && window.__stormReceiveState({json_state});"
                )
            }
        } else {
            format!(
                "window.__stormReceiveState && window.__stormReceiveState({json_state});"
            )
        };
        let _ = webview.evaluate_script(&script);
    }
}

fn starts_with_ascii_ci(s: &str, prefix: &str) -> bool {
    let p = prefix.as_bytes();
    s.as_bytes()
        .get(..p.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(p))
}

fn snapshot_selected_hash(cell: &RefCell<Option<String>>) -> Option<String> {
    cell.try_borrow().ok().and_then(|g| g.clone())
}

fn append_crash_log(entry: &str) -> std::path::PathBuf {
    static CRASH_LOG_LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    let _guard = CRASH_LOG_LOCK
        .get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let log_path = storage::app_data_dir().join("crash.log");
    if let Some(parent) = log_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(meta) = std::fs::metadata(&log_path) {
        if meta.len() > 1024 * 1024 {
            let rotated = storage::app_data_dir().join("crash.log.1");
            let _ = std::fs::remove_file(&rotated);
            let _ = std::fs::rename(&log_path, &rotated);
        }
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
    {
        use std::io::Write;
        let _ = file.write_all(entry.as_bytes());
        let _ = file.flush();
    }
    log_path
}

fn log_fatal_and_show_dialog(title: &str, details: &str) {
    let ts = chrono::Utc::now().to_rfc3339();
    let entry = format!(
        "[{ts}] version={} fatal={} details={details}\n---\n",
        env!("CARGO_PKG_VERSION"),
        title
    );
    let log_path = append_crash_log(&entry);
    let message = format!(
        "STORM TORRENT could not start cleanly.\n\n{details}\n\nDiagnostic log saved to:\n{}",
        log_path.display()
    );
    let wide_msg = to_wide(&message);
    let wide_title = to_wide(title);
    unsafe {
        MessageBoxW(
            ptr::null_mut(),
            wide_msg.as_ptr(),
            wide_title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "unknown panic payload".to_string()
        };
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown location".to_string());
        let thread = std::thread::current();
        let thread_name = thread.name().unwrap_or("unnamed");
        let bt = std::backtrace::Backtrace::force_capture();
        let ts = chrono::Utc::now().to_rfc3339();
        let entry = format!(
            "[{ts}] version={} thread={thread_name} location={location} panic={payload}\nbacktrace:\n{bt}\n---\n",
            env!("CARGO_PKG_VERSION")
        );
        let _ = append_crash_log(&entry);
    }));
}

// Keep 'unsafe-inline' until existing inline event/style attributes in ui/app.js are refactored.
const WEBVIEW_CSP: &str = "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self' ws: wss:; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'self'; trusted-types storm-sovereign-safe default;";

fn build_update_installer_args(install_dir: &str, portable: bool) -> String {
    let clean_dir = install_dir.trim().trim_end_matches(['\\', '/']);
    let mut args = String::from("--silent --auto --update");
    if !clean_dir.is_empty() && !clean_dir.contains('"') {
        args.push_str(&format!(" \"/D={clean_dir}\""));
    }
    if portable {
        args.push_str(" --portable");
    }
    args
}

fn shutdown_all_subsystems(
    web: &WebServerHandle,
    widget: &FloatingWidgetHandle,
    tray: &TrayHandle,
    engine: &TorrentEngine,
    shutdown_flushed: &AtomicBool,
) {
    web.shutdown();
    if !shutdown_flushed.swap(true, Ordering::SeqCst) {
        engine.graceful_shutdown();
    }
    widget.close();
    tray.destroy();
}

fn build_webview_with_retry(
    web_context: &mut WebContext,
    window: &Window,
    ctrl: &AppController,
    theme: &str,
) -> Result<WebView, String> {
    let mut last_err = String::new();
    for attempt in 1..=3 {
        let ipc_ctrl = ctrl.clone();
        let dnd_ctrl = ctrl.clone();
        let res = WebViewBuilder::new_with_web_context(web_context)
            .with_background_color(models::theme_bg_rgba(theme))
            .with_custom_protocol("storm".to_string(), move |_id, request| {
                let path = request.uri().path();
                let (mime, body): (&str, Vec<u8>) = match path {
                    "/fonts.css" => (
                        "text/css; charset=utf-8",
                        embedded_fonts::UI_FONTS_CSS.as_bytes().to_vec(),
                    ),
                    p if p.starts_with("/fonts/") => {
                        if let Some(bytes) = embedded_fonts::get_font(p) {
                            ("font/woff2", bytes.to_vec())
                        } else {
                            return Response::builder()
                                .status(404)
                                .header("X-Content-Type-Options", "nosniff")
                                .header("Referrer-Policy", "no-referrer")
                                .header("X-Frame-Options", "SAMEORIGIN")
                                .header("Content-Security-Policy", WEBVIEW_CSP)
                                .body(Vec::new().into())
                                .unwrap_or_else(|_| Response::new(Vec::new().into()));
                        }
                    }
                    "/styles.css" => ("text/css; charset=utf-8", UI_STYLES_CSS.as_bytes().to_vec()),
                    "/storm_prism.css" => (
                        "text/css; charset=utf-8",
                        UI_STORM_PRISM_CSS.as_bytes().to_vec(),
                    ),
                    "/i18n.js" => (
                        "application/javascript; charset=utf-8",
                        UI_I18N_JS.as_bytes().to_vec(),
                    ),
                    "/one-g-one-r.js" => (
                        "application/javascript; charset=utf-8",
                        UI_ONE_G_ONE_R_JS.as_bytes().to_vec(),
                    ),
                    "/guide.js" => (
                        "application/javascript; charset=utf-8",
                        embedded_guide::UI_GUIDE_JS.as_bytes().to_vec(),
                    ),
                    "/storm_uniform_icon_grid.js" => (
                        "application/javascript; charset=utf-8",
                        UI_UNIFORM_ICON_GRID_JS.as_bytes().to_vec(),
                    ),
                    "/storm_prism_runtime.js" => (
                        "application/javascript; charset=utf-8",
                        UI_STORM_PRISM_RUNTIME_JS.as_bytes().to_vec(),
                    ),
                    "/app.js" => (
                        "application/javascript; charset=utf-8",
                        UI_APP_JS.as_bytes().to_vec(),
                    ),
                    "/icon.png" => ("image/png", ICON_PNG_BYTES.to_vec()),
                    "/guide/main.png" => ("image/png", GUIDE_MAIN_PNG.to_vec()),
                    "/guide/add.png" => ("image/png", GUIDE_ADD_PNG.to_vec()),
                    "/guide/stats.png" => ("image/png", GUIDE_STATS_PNG.to_vec()),
                    "/guide/settings.png" => ("image/png", GUIDE_SETTINGS_PNG.to_vec()),
                    _ => ("text/html; charset=utf-8", UI_INDEX_HTML.as_bytes().to_vec()),
                };
                Response::builder()
                    .status(200)
                    .header(CONTENT_TYPE, mime)
                    .header("X-Content-Type-Options", "nosniff")
                    .header("Referrer-Policy", "no-referrer")
                    .header("X-Frame-Options", "SAMEORIGIN")
                    .header("Content-Security-Policy", WEBVIEW_CSP)
                    .body(body.into())
                    .unwrap_or_else(|_| Response::new(Vec::new().into()))
            })
            .with_url("http://storm.localhost/index.html")
            .with_drag_drop_handler(move |event| match event {
                DragDropEvent::Enter { .. } => {
                    let _ = dnd_ctrl.proxy.send_event(UserEvent::DragOverlay(true));
                    true
                }
                DragDropEvent::Over { .. } => true,
                DragDropEvent::Leave => {
                    let _ = dnd_ctrl.proxy.send_event(UserEvent::DragOverlay(false));
                    true
                }
                DragDropEvent::Drop { paths, .. } => {
                    let _ = dnd_ctrl.proxy.send_event(UserEvent::DragOverlay(false));
                    dispatch_dropped_paths(&dnd_ctrl, paths);
                    true
                }
                _ => true,
            })
            .with_ipc_handler(move |req| {
                let body = req.body();
                let Ok(msg) = serde_json::from_str::<IpcMessage>(body) else {
                    return;
                };
                handle_ipc(&ipc_ctrl, msg);
            })
            .build(window);

        match res {
            Ok(wv) => return Ok(wv),
            Err(err) => {
                last_err = err.to_string();
                ctrl.engine.log(
                    "warn",
                    format!(
                        "WebView2 initialization attempt {attempt}/3 failed: {last_err}"
                    ),
                );
                if attempt < 3 {
                    std::thread::sleep(Duration::from_millis(600));
                }
            }
        }
    }
    Err(last_err)
}

fn main() {
    install_panic_hook();
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let app_id = to_wide("STORM.TORRENT");
        let _ = SetCurrentProcessExplicitAppUserModelID(app_id.as_ptr());
    }

    let (initial_cli_arg, cli_minimized) = extract_cli_open_arg();
    let _single_instance = match acquire_single_instance_or_activate(initial_cli_arg.as_deref()) {
        Some(guard) => guard,
        None => return,
    };
    let _ = web::init_ipc_token();

    let settings = storage::load_settings();
    let meta = storage::load_meta_store();
    let start_hidden_to_tray =
        (settings.start_minimized || cli_minimized) && initial_cli_arg.is_none();

    let worker_threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(8)
        .clamp(6, 16);
    let rt = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(worker_threads)
        .max_blocking_threads(64)
        .enable_all()
        .build()
    {
        Ok(rt) => Arc::new(rt),
        Err(err) => {
            log_fatal_and_show_dialog(
                "STORM TORRENT - Startup Error",
                &format!("Failed to start async runtime: {err}"),
            );
            return;
        }
    };

    let engine = match rt.block_on(TorrentEngine::new(settings.clone(), meta)) {
        Ok(engine) => engine,
        Err(err) => {
            log_fatal_and_show_dialog(
                "STORM TORRENT - Startup Error",
                &format!("Failed to initialize BitTorrent engine: {err:#}"),
            );
            return;
        }
    };

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let ext_proxy = proxy.clone();
    let on_external_arg: Arc<dyn Fn(String) + Send + Sync> = Arc::new(move |arg: String| {
        if arg.trim().is_empty() {
            let _ = ext_proxy.send_event(UserEvent::ShowWindow);
        } else {
            let _ = ext_proxy.send_event(UserEvent::ExternalArg(arg));
        }
    });
    let settings_proxy = proxy.clone();
    let on_settings_updated: Arc<dyn Fn(&AppSettings) + Send + Sync> =
        Arc::new(move |s: &AppSettings| {
            let _ =
                settings_proxy.send_event(UserEvent::SettingsUpdatedFromWeb(Box::new(s.clone())));
        });
    let web = Arc::new(WebServerHandle::spawn_with_callbacks(
        Arc::clone(&engine),
        Some(on_external_arg),
        Some(on_settings_updated),
    ));
    discovery::spawn_lan_discovery_responder(Arc::clone(&engine));

    let shutdown_flushed = Arc::new(AtomicBool::new(false));
    let tray_proxy = proxy.clone();
    let tray_shutdown_engine = Arc::clone(&engine);
    let tray_shutdown_flushed = Arc::clone(&shutdown_flushed);
    let tray = Arc::new(tray::spawn_tray(
        &storage::resolve_effective_language(&settings.language),
        &settings.theme,
        &settings.accent,
        move |action| {
            if action == TrayAction::SystemShutdown
                && !tray_shutdown_flushed.swap(true, Ordering::SeqCst)
            {
                // Cap synchronous WM_ENDSESSION flush at 2.5s so Windows does not force-kill the process.
                let (tx, rx) = std::sync::mpsc::sync_channel::<()>(1);
                let eng = Arc::clone(&tray_shutdown_engine);
                if std::thread::Builder::new()
                    .name("storm-endsession-flush".to_string())
                    .spawn(move || {
                        eng.graceful_shutdown();
                        let _ = tx.send(());
                    })
                    .is_ok()
                {
                    let _ = rx.recv_timeout(Duration::from_millis(2500));
                }
            }
            let _ = tray_proxy.send_event(UserEvent::Tray(action));
        },
    ));
    tray.update_alt_speed_active(settings.alt_speed_enabled);

    let widget_proxy = proxy.clone();
    let initial_widget_snapshot = engine.build_floating_widget_snapshot();
    let widget = Arc::new(FloatingWidgetHandle::spawn_with_snapshot(
        settings.floating_widget_x,
        settings.floating_widget_y,
        settings.floating_widget_enabled,
        initial_widget_snapshot,
        Arc::new(move |action| {
            let _ = widget_proxy.send_event(UserEvent::Widget(action));
        }),
    ));
    engine.set_floating_widget_visible(widget.is_visible());
    if widget.is_visible() {
        widget.update(engine.build_floating_widget_snapshot());
    }

    let tb_proxy = proxy.clone();
    engine.set_taskbar_callback(Arc::new(move |done, total, state, _tip| {
        let _ = tb_proxy.send_event(UserEvent::TaskbarUpdate { done, total, state });
    }));

    let (init_w, init_h, min_w, min_h) = if settings.compact_mode {
        (430.0, 640.0, 380.0, 480.0)
    } else {
        (
            settings.window_width.clamp(420, 3840) as f64,
            settings.window_height.clamp(500, 2160) as f64,
            420.0,
            500.0,
        )
    };

    let mut wb = WindowBuilder::new()
        .with_title("STORM TORRENT")
        .with_decorations(false)
        .with_resizable(true)
        .with_transparent(false)
        .with_visible(false)
        .with_inner_size(LogicalSize::new(init_w, init_h))
        .with_min_inner_size(LogicalSize::new(min_w, min_h))
        .with_always_on_top(settings.always_on_top || settings.compact_mode);
    if let Some(icon) = load_window_icon() {
        wb = wb.with_window_icon(Some(icon));
    }
    let window = match wb.build(&event_loop) {
        Ok(w) => w,
        Err(err) => {
            shutdown_all_subsystems(&web, &widget, &tray, &engine, &shutdown_flushed);
            log_fatal_and_show_dialog(
                "STORM TORRENT - Startup Error",
                &format!("Failed to create main window: {err}"),
            );
            return;
        }
    };
    let win_hwnd = window.hwnd();

    apply_dwm_attributes(win_hwnd, &settings.theme);
    install_win11_snap_support(win_hwnd, proxy.clone());
    enable_uipi_drag_and_drop(win_hwnd);
    if !settings.compact_mode {
        let scale = window.scale_factor().max(1.0);
        let phys_w = (settings.window_width.clamp(420, 3840) as f64 * scale).round() as i32;
        let phys_h = (settings.window_height.clamp(500, 2160) as f64 * scale).round() as i32;
        let (cx, cy, cw, ch) = clamp_window_rect_to_work_area(
            win_hwnd,
            settings.window_x,
            settings.window_y,
            phys_w,
            phys_h,
        );
        window.set_inner_size(tao::dpi::PhysicalSize::new(cw as u32, ch as u32));
        window.set_outer_position(tao::dpi::PhysicalPosition::new(cx, cy));
    }
    // DEF-016: defer set_maximized(true) strictly until after WebViewBuilder::build & set_visible(true)
    let mut pending_startup_maximize = !settings.compact_mode && settings.window_maximized;
    let mut pre_fullscreen_was_maximized = false;
    let mut pre_fullscreen_placement: Option<WINDOWPLACEMENT> = None;
    let startup_placement_at = Instant::now();

    let mut taskbar = taskbar::TaskbarProgress::new(win_hwnd);
    let ui_ready = Arc::new(AtomicBool::new(false));
    let resize_save_gen = Arc::new(AtomicU64::new(0));
    let detail_req_gen = Arc::new(AtomicU64::new(0));
    let state_push_in_flight = Arc::new(AtomicBool::new(false));
    let detail_drawer_open = Arc::new(AtomicBool::new(true));
    let detail_wants_files = Arc::new(AtomicBool::new(false));
    let icon_sent_to_ui = Arc::new(AtomicBool::new(false));
    let ctrl = AppController {
        engine: Arc::clone(&engine),
        rt: Arc::clone(&rt),
        proxy: proxy.clone(),
        tray: Arc::clone(&tray),
        widget: Arc::clone(&widget),
        web: Arc::clone(&web),
        ui_ready: Arc::clone(&ui_ready),
        resize_save_gen: Arc::clone(&resize_save_gen),
        detail_req_gen,
        state_push_in_flight,
        detail_drawer_open,
        detail_wants_files,
        icon_sent_to_ui,
    };

    let mut web_context = WebContext::new(Some(storage::webview_data_dir()));
    let webview = match build_webview_with_retry(&mut web_context, &window, &ctrl, &settings.theme)
    {
        Ok(wv) => wv,
        Err(err) => {
            shutdown_all_subsystems(&web, &widget, &tray, &engine, &shutdown_flushed);
            log_fatal_and_show_dialog(
                "STORM TORRENT - WebView2 Error",
                &format!(
                    "Failed to initialize Microsoft Edge WebView2 after 3 attempts: {err}\n\nMake sure Microsoft Edge WebView2 Runtime is installed and not blocked by antivirus."
                ),
            );
            return;
        }
    };
    dnd::sync_universal_drag_drop(win_hwnd as HWND, &proxy);

    // Subscribe to engine state broadcasts: push to WebView when visible & update floating widget when shown
    let sub_engine = Arc::clone(&engine);
    let sub_proxy = proxy.clone();
    let sub_widget = Arc::clone(&widget);
    rt.spawn(async move {
        let mut rx = sub_engine.subscribe();
        let mut last_widget_update = Instant::now() - Duration::from_secs(5);
        loop {
            match rx.recv().await {
                Ok(()) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                    if sub_widget.is_visible()
                        && last_widget_update.elapsed() >= Duration::from_millis(900)
                    {
                        last_widget_update = Instant::now();
                        sub_widget.update(sub_engine.build_floating_widget_snapshot());
                    }
                    let _ = sub_proxy.send_event(UserEvent::StateDirty);
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            }
        }
    });

    // Startup non-blocking checks: STORM MINERVA (with auto-sync) & updates
    let startup_engine = Arc::clone(&engine);
    let startup_check_updates = settings.check_updates;
    let startup_proxy = proxy.clone();
    let startup_ui_ready = Arc::clone(&ui_ready);
    let startup_update_notified = Arc::new(AtomicBool::new(false));
    let startup_update_notified_bg = Arc::clone(&startup_update_notified);
    rt.spawn(async move {
        let _ = startup_engine.check_and_auto_sync_minerva().await;
        if startup_check_updates {
            if let Some(info) = startup_engine.check_updates().await {
                if info.update_available
                    && startup_ui_ready.load(Ordering::SeqCst)
                    && !startup_update_notified_bg.swap(true, Ordering::SeqCst)
                {
                    if let Ok(serialized) = serde_json::to_string(&info) {
                        let _ = startup_proxy.send_event(UserEvent::EvalJs(format!(
                            "window.__stormOnUpdateChecked && window.__stormOnUpdateChecked({serialized});"
                        )));
                    }
                }
            }
        }
    });

    // Safety fallback to reveal window even if WebView2 init is slow
    let fallback_proxy = proxy.clone();
    let fallback_ready = Arc::clone(&ui_ready);
    rt.spawn(async move {
        tokio::time::sleep(Duration::from_millis(2400)).await;
        if !fallback_ready.load(Ordering::SeqCst) {
            let _ = fallback_proxy.send_event(UserEvent::UiReady);
        }
    });

    let mut is_visible = false;
    let mut shown_once = false;
    let mut is_quitting_from_tray = false;
    let mut pending_initial_arg = initial_cli_arg;
    let mut last_offered_magnet: Option<String> = None;
    let selected_detail_hash: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let last_push = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(10)));
    let last_detail_push = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(10)));

    event_loop.run(move |event, _, control_flow| {
        let _ = &web_context;
        let _ = &_single_instance;
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::DroppedFile(path),
                ..
            } => {
                let _ = webview.evaluate_script(
                    "window.__stormDragOverlay && window.__stormDragOverlay(false);",
                );
                dispatch_dropped_paths(&ctrl, vec![path]);
            }
            Event::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            } => {
                dnd::sync_universal_drag_drop(win_hwnd as HWND, &ctrl.proxy);
                let win_showing = window.is_visible() && !window.is_minimized();
                let stale = last_push
                    .lock()
                    .map(|g| g.elapsed() >= Duration::from_secs(1))
                    .unwrap_or(true);
                if win_showing && (!is_visible || stale) {
                    is_visible = true;
                    let sel_hash = snapshot_selected_hash(&selected_detail_hash);
                    spawn_async_state_push(&ctrl, sel_hash);
                    *last_push.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
                }
                let watch_clipboard = ctrl
                    .engine
                    .settings
                    .read()
                    .unwrap_or_else(|e| e.into_inner())
                    .clipboard_magnet_watch;
                if watch_clipboard {
                    if let Some(clip) = read_text_from_clipboard() {
                        let trimmed = clip.trim();
                        if starts_with_ascii_ci(trimmed, "magnet:?xt=")
                            && last_offered_magnet.as_deref() != Some(trimmed)
                        {
                            last_offered_magnet = Some(trimmed.to_string());
                            if let Ok(json_magnet) = serde_json::to_string(trimmed) {
                                let _ = webview.evaluate_script(&format!(
                                    "window.__stormClipboardMagnet && window.__stormClipboardMagnet({json_magnet});"
                                ));
                            }
                        }
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::ScaleFactorChanged { .. },
                ..
            } => {
                sync_webview_to_client_rect(win_hwnd);
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(new_size),
                ..
            } => {
                sync_webview_to_client_rect(win_hwnd);
                let is_maximized = window.is_maximized();
                let _ = webview.evaluate_script(&format!(
                    "window.__stormSetMaximized && window.__stormSetMaximized({is_maximized});window.__stormWindowState && window.__stormWindowState({{ maximized: {is_maximized} }});"
                ));
                let is_compact = ctrl
                    .engine
                    .settings
                    .read()
                    .unwrap_or_else(|e| e.into_inner())
                    .compact_mode;
                if should_persist_bounds_in_mode(
                    startup_placement_at.elapsed().as_millis() as u64,
                    is_visible,
                    is_compact,
                    is_maximized,
                    window.is_minimized(),
                    window.fullscreen().is_some(),
                ) {
                    let logical = new_size.to_logical::<f64>(window.scale_factor());
                    let lw = logical.width.round() as u32;
                    let lh = logical.height.round() as u32;
                    if lw >= 420 && lh >= 500 {
                        let clamped_w = lw.clamp(420, 3840);
                        let clamped_h = lh.clamp(500, 2160);
                        let placement = capture_window_placement(win_hwnd);
                        let changed = {
                            let mut s = ctrl
                                .engine
                                .settings
                                .write()
                                .unwrap_or_else(|e| e.into_inner());
                            let (nx, ny, nw, nh, nmax) = placement.unwrap_or((
                                s.window_x.unwrap_or(64),
                                s.window_y.unwrap_or(48),
                                clamped_w,
                                clamped_h,
                                is_maximized,
                            ));
                            if s.window_width != nw
                                || s.window_height != nh
                                || s.window_x != Some(nx)
                                || s.window_y != Some(ny)
                                || s.window_maximized != nmax
                            {
                                s.window_x = Some(nx);
                                s.window_y = Some(ny);
                                s.window_width = nw;
                                s.window_height = nh;
                                s.window_maximized = nmax;
                                true
                            } else {
                                false
                            }
                        };
                        if changed {
                            let my_gen = ctrl
                                .resize_save_gen
                                .fetch_add(1, Ordering::SeqCst)
                                .wrapping_add(1);
                            let gen_ref = Arc::clone(&ctrl.resize_save_gen);
                            let eng = Arc::clone(&ctrl.engine);
                            ctrl.rt.spawn(async move {
                                tokio::time::sleep(Duration::from_millis(1500)).await;
                                if gen_ref.load(Ordering::SeqCst) == my_gen {
                                    let snapshot = eng
                                        .settings
                                        .read()
                                        .unwrap_or_else(|e| e.into_inner())
                                        .clone();
                                    let _ = tokio::task::spawn_blocking(move || {
                                        let _ = storage::save_settings(&snapshot);
                                    })
                                    .await;
                                }
                            });
                        }
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::Moved(_),
                ..
            } => {
                let is_compact = ctrl
                    .engine
                    .settings
                    .read()
                    .unwrap_or_else(|e| e.into_inner())
                    .compact_mode;
                if should_persist_bounds_in_mode(
                    startup_placement_at.elapsed().as_millis() as u64,
                    is_visible,
                    is_compact,
                    window.is_maximized(),
                    window.is_minimized(),
                    window.fullscreen().is_some(),
                ) {
                    if let Some((nx, ny, nw, nh, nmax)) = capture_window_placement(win_hwnd) {
                        let changed = {
                            let mut s = ctrl
                                .engine
                                .settings
                                .write()
                                .unwrap_or_else(|e| e.into_inner());
                            if s.window_x != Some(nx)
                                || s.window_y != Some(ny)
                                || s.window_maximized != nmax
                            {
                                s.window_x = Some(nx);
                                s.window_y = Some(ny);
                                s.window_width = nw;
                                s.window_height = nh;
                                s.window_maximized = nmax;
                                true
                            } else {
                                false
                            }
                        };
                        if changed {
                            let my_gen = ctrl
                                .resize_save_gen
                                .fetch_add(1, Ordering::SeqCst)
                                .wrapping_add(1);
                            let gen_ref = Arc::clone(&ctrl.resize_save_gen);
                            let eng = Arc::clone(&ctrl.engine);
                            ctrl.rt.spawn(async move {
                                tokio::time::sleep(Duration::from_millis(1200)).await;
                                if gen_ref.load(Ordering::SeqCst) == my_gen {
                                    let snapshot = eng
                                        .settings
                                        .read()
                                        .unwrap_or_else(|e| e.into_inner())
                                        .clone();
                                    let _ = tokio::task::spawn_blocking(move || {
                                        let _ = storage::save_settings(&snapshot);
                                    })
                                    .await;
                                }
                            });
                        }
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if window.fullscreen().is_none() {
                    if let Some((nx, ny, nw, nh, nmax)) = capture_window_placement(win_hwnd) {
                        let mut s = ctrl
                            .engine
                            .settings
                            .write()
                            .unwrap_or_else(|e| e.into_inner());
                        if !s.compact_mode {
                            s.window_x = Some(nx);
                            s.window_y = Some(ny);
                            s.window_width = nw;
                            s.window_height = nh;
                            s.window_maximized = nmax;
                        }
                    }
                }
                let close_to_tray = ctrl
                    .engine
                    .settings
                    .read()
                    .unwrap_or_else(|e| e.into_inner())
                    .close_to_tray;
                if is_quitting_from_tray {
                    shutdown_all_subsystems(
                        &ctrl.web,
                        &ctrl.widget,
                        &ctrl.tray,
                        &ctrl.engine,
                        &shutdown_flushed,
                    );
                    *control_flow = ControlFlow::Exit;
                } else if close_to_tray {
                    window.set_visible(false);
                    is_visible = false;
                    let _ = webview.evaluate_script(
                        "window.__stormSetHidden && window.__stormSetHidden(true);",
                    );
                } else if !ctrl.ui_ready.load(Ordering::SeqCst)
                    || webview
                        .evaluate_script(
                            "window.__stormOpenExitConfirm && window.__stormOpenExitConfirm();",
                        )
                        .is_err()
                {
                    shutdown_all_subsystems(
                        &ctrl.web,
                        &ctrl.widget,
                        &ctrl.tray,
                        &ctrl.engine,
                        &shutdown_flushed,
                    );
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(ue) => match ue {
                UserEvent::UiReady => {
                    dnd::sync_universal_drag_drop(win_hwnd as HWND, &ctrl.proxy);
                    if !shown_once {
                        shown_once = true;
                        if !start_hidden_to_tray {
                            window.set_visible(true);
                            if pending_startup_maximize {
                                pending_startup_maximize = false;
                                window.set_maximized(true);
                            }
                            sync_webview_to_client_rect(win_hwnd);
                            window.set_focus();
                            is_visible = true;
                        }
                    } else if !start_hidden_to_tray {
                        if !window.is_visible() {
                            window.set_visible(true);
                        }
                        if pending_startup_maximize {
                            pending_startup_maximize = false;
                            window.set_maximized(true);
                        }
                        sync_webview_to_client_rect(win_hwnd);
                        is_visible = true;
                    }
                    let is_maximized = window.is_maximized();
                    let _ = webview.evaluate_script(&format!(
                        "window.__stormSetMaximized && window.__stormSetMaximized({is_maximized});window.__stormWindowState && window.__stormWindowState({{ maximized: {is_maximized} }});"
                    ));
                    let effectively_visible = is_visible || window.is_visible();
                    if effectively_visible {
                        is_visible = true;
                        let _ = webview.evaluate_script(
                            "window.__stormSetHidden && window.__stormSetHidden(false);",
                        );
                    } else {
                        let _ = webview.evaluate_script(
                            "window.__stormSetHidden && window.__stormSetHidden(true);",
                        );
                    }
                    // Always push full state asynchronously on UiReady (reset icon cache on fresh WebView)
                    ctrl.icon_sent_to_ui.store(false, Ordering::Relaxed);
                    let sel_hash = snapshot_selected_hash(&selected_detail_hash);
                    spawn_async_state_push(&ctrl, sel_hash);
                    *last_push.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
                    let update_info = ctrl.engine.get_update_info();
                    if update_info.update_available
                        && !startup_update_notified.swap(true, Ordering::SeqCst)
                    {
                        if let Ok(serialized) = serde_json::to_string(&update_info) {
                            let _ = webview.evaluate_script(&format!(
                                "window.__stormOnUpdateChecked && window.__stormOnUpdateChecked({serialized});"
                            ));
                        }
                    }
                    // Schedule a 250ms follow-up PushStateNow after WebView2 finishes layout
                    if !start_hidden_to_tray || effectively_visible {
                        let followup_proxy = ctrl.proxy.clone();
                        ctrl.rt.spawn(async move {
                            tokio::time::sleep(Duration::from_millis(250)).await;
                            let _ = followup_proxy.send_event(UserEvent::PushStateNow);
                        });
                    }
                    if let Some(arg) = pending_initial_arg.take() {
                        ctrl.handle_external_arg(&arg);
                    }
                }
                UserEvent::ShowWindow => {
                    shown_once = true;
                    window.set_visible(true);
                    window.set_minimized(false);
                    if pending_startup_maximize {
                        pending_startup_maximize = false;
                        window.set_maximized(true);
                    }
                    sync_webview_to_client_rect(win_hwnd);
                    window.set_focus();
                    dnd::sync_universal_drag_drop(win_hwnd as HWND, &ctrl.proxy);
                    is_visible = true;
                    let is_maximized = window.is_maximized();
                    let _ = webview.evaluate_script(&format!(
                        "window.__stormSetMaximized && window.__stormSetMaximized({is_maximized});window.__stormWindowState && window.__stormWindowState({{ maximized: {is_maximized} }});"
                    ));
                    let _ = webview.evaluate_script(
                        "window.__stormSetHidden && window.__stormSetHidden(false);",
                    );
                    let sel_hash = snapshot_selected_hash(&selected_detail_hash);
                    spawn_async_state_push(&ctrl, sel_hash);
                    *last_push.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
                    let _ = ctrl.proxy.send_event(UserEvent::PushStateNow);
                }
                UserEvent::HideToTray => {
                    sync_snap_overlay_hwnd(win_hwnd, SnapMaxRect::default());
                    window.set_visible(false);
                    is_visible = false;
                    let _ = webview.evaluate_script(
                        "window.__stormSetHidden && window.__stormSetHidden(true);",
                    );
                }
                UserEvent::MinimizeWindow => {
                    window.set_minimized(true);
                }
                UserEvent::ToggleMaximizeWindow => {
                    let next = !window.is_maximized();
                    window.set_maximized(next);
                    sync_webview_to_client_rect(win_hwnd);
                    let _ = webview.evaluate_script(&format!(
                        "window.__stormSetMaximized && window.__stormSetMaximized({next});window.__stormWindowState && window.__stormWindowState({{ maximized: {next} }});"
                    ));
                }
                UserEvent::ToggleFullscreen(req) => {
                    let is_fs = window.fullscreen().is_some();
                    let next_fs = req.unwrap_or(!is_fs);
                    if next_fs && !is_fs {
                        let mut wp: WINDOWPLACEMENT = unsafe { std::mem::zeroed() };
                        wp.length = std::mem::size_of::<WINDOWPLACEMENT>() as u32;
                        let got_wp =
                            unsafe { GetWindowPlacement(win_hwnd as HWND, &mut wp) != 0 };
                        if got_wp {
                            pre_fullscreen_was_maximized =
                                wp.showCmd == SW_SHOWMAXIMIZED as u32 || window.is_maximized();
                            pre_fullscreen_placement = Some(wp);
                        } else {
                            pre_fullscreen_was_maximized = window.is_maximized();
                            pre_fullscreen_placement = None;
                        }
                        if let Some(sc) = SNAP_SUBCLASS_STATE.get() {
                            sc.is_fullscreen.store(true, Ordering::SeqCst);
                            let overlay_raw = sc.snap_overlay_hwnd.load(Ordering::Relaxed);
                            if overlay_raw != 0 {
                                unsafe {
                                    ShowWindow(overlay_raw as HWND, SW_HIDE);
                                }
                            }
                        }
                        window.set_fullscreen(Some(tao::window::Fullscreen::Borderless(None)));
                        sync_webview_to_client_rect(win_hwnd);
                        let _ = webview.evaluate_script(
                            "window.__stormSetFullscreen && window.__stormSetFullscreen(true);",
                        );
                    } else if !next_fs && is_fs {
                        window.set_fullscreen(None);
                        if let Some(mut wp) = pre_fullscreen_placement.take() {
                            if pre_fullscreen_was_maximized {
                                wp.showCmd = SW_SHOWMAXIMIZED as u32;
                                unsafe {
                                    SetWindowPlacement(win_hwnd as HWND, &wp);
                                }
                                if !window.is_maximized() {
                                    window.set_maximized(true);
                                }
                            } else {
                                wp.showCmd = SW_SHOWNORMAL as u32;
                                unsafe {
                                    SetWindowPlacement(win_hwnd as HWND, &wp);
                                }
                                let mut rc = RECT {
                                    left: 0,
                                    top: 0,
                                    right: 0,
                                    bottom: 0,
                                };
                                if unsafe { GetWindowRect(win_hwnd as HWND, &mut rc) != 0 } {
                                    let rw = (rc.right - rc.left).max(420);
                                    let rh = (rc.bottom - rc.top).max(500);
                                    let (cx, cy, cw, ch) = clamp_window_rect_to_work_area(
                                        win_hwnd,
                                        Some(rc.left),
                                        Some(rc.top),
                                        rw,
                                        rh,
                                    );
                                    if cx != rc.left || cy != rc.top || cw != rw || ch != rh {
                                        window.set_inner_size(tao::dpi::PhysicalSize::new(
                                            cw as u32, ch as u32,
                                        ));
                                        window.set_outer_position(tao::dpi::PhysicalPosition::new(
                                            cx, cy,
                                        ));
                                    }
                                }
                            }
                        } else if pre_fullscreen_was_maximized {
                            window.set_maximized(true);
                        }
                        if let Some(sc) = SNAP_SUBCLASS_STATE.get() {
                            sc.is_fullscreen.store(false, Ordering::SeqCst);
                        }
                        sync_webview_to_client_rect(win_hwnd);
                        let is_max = window.is_maximized();
                        let _ = webview.evaluate_script(&format!(
                            "window.__stormSetFullscreen && window.__stormSetFullscreen(false);window.__stormSetMaximized && window.__stormSetMaximized({is_max});"
                        ));
                    }
                }
                UserEvent::UpdateSnapOverlay(rect) => {
                    sync_snap_overlay_hwnd(win_hwnd, rect);
                }
                UserEvent::DragWindow => {
                    let _ = window.drag_window();
                }
                UserEvent::DragResizeWindow(dir) => {
                    let _ = window.drag_resize_window(dir);
                }
                UserEvent::DragOverlay(active) => {
                    let _ = webview.evaluate_script(&format!(
                        "window.__stormDragOverlay && window.__stormDragOverlay({active});"
                    ));
                }
                UserEvent::DroppedPaths(paths) => {
                    let _ = webview.evaluate_script(
                        "window.__stormDragOverlay && window.__stormDragOverlay(false);",
                    );
                    dispatch_dropped_paths(&ctrl, paths);
                }
                UserEvent::ApplyWindowMode {
                    compact,
                    always_on_top,
                } => {
                    let (saved_x, saved_y, saved_w, saved_h, saved_max) = {
                        let s = ctrl.engine.settings.read().unwrap_or_else(|e| e.into_inner());
                        (
                            s.window_x,
                            s.window_y,
                            s.window_width,
                            s.window_height,
                            s.window_maximized,
                        )
                    };
                    apply_window_mode(
                        &window,
                        compact,
                        always_on_top,
                        saved_x,
                        saved_y,
                        saved_w,
                        saved_h,
                        saved_max,
                    );
                }
                UserEvent::ApplyAppearance { theme } => {
                    apply_dwm_attributes(win_hwnd, &theme);
                }
                UserEvent::SettingsUpdatedFromWeb(updated) => {
                    ctrl.tray.update_theme(&updated.theme, &updated.accent);
                    ctrl.tray.update_language(&updated.language);
                    ctrl.tray.update_alt_speed_active(updated.alt_speed_enabled);
                    apply_dwm_attributes(win_hwnd, &updated.theme);
                    if updated.floating_widget_enabled {
                        ctrl.widget.set_visible(true);
                        ctrl.engine.set_floating_widget_visible(true);
                        ctrl.widget
                            .update(ctrl.engine.build_floating_widget_snapshot());
                    } else {
                        ctrl.widget.set_visible(false);
                        ctrl.engine.set_floating_widget_visible(false);
                    }
                    ctrl.push_state();
                }
                UserEvent::StateDirty => {
                    if !is_visible || !window.is_visible() || window.is_minimized() {
                        return;
                    }
                    let should_push = {
                        let mut guard = last_push.lock().unwrap_or_else(|e| e.into_inner());
                        if guard.elapsed() >= Duration::from_millis(500) {
                            *guard = Instant::now();
                            true
                        } else {
                            false
                        }
                    };
                    if should_push {
                        let include_detail = ctrl.detail_drawer_open.load(Ordering::Relaxed) && {
                            let mut dguard =
                                last_detail_push.lock().unwrap_or_else(|e| e.into_inner());
                            if dguard.elapsed() >= Duration::from_millis(1500) {
                                *dguard = Instant::now();
                                true
                            } else {
                                false
                            }
                        };
                        let sel_hash = if include_detail {
                            snapshot_selected_hash(&selected_detail_hash)
                        } else {
                            None
                        };
                        spawn_async_state_push(&ctrl, sel_hash);
                    }
                }
                UserEvent::PushStateNow => {
                    if !is_visible || !window.is_visible() || window.is_minimized() {
                        return;
                    }
                    *last_push.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
                    let sel_hash = snapshot_selected_hash(&selected_detail_hash);
                    spawn_async_state_push(&ctrl, sel_hash);
                }
                UserEvent::ForcePushState => {
                    if window.is_visible() {
                        is_visible = true;
                    }
                    *last_push.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
                    let sel_hash = snapshot_selected_hash(&selected_detail_hash);
                    spawn_async_state_push(&ctrl, sel_hash);
                }
                UserEvent::SetSelectedTorrent(hash_opt) => {
                    if let Ok(mut guard) = selected_detail_hash.try_borrow_mut() {
                        *guard = hash_opt.clone();
                    }
                    if let Some(h) = hash_opt {
                        *last_detail_push.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
                        spawn_async_detail_push(&ctrl, h);
                    } else {
                        ctrl.detail_req_gen.fetch_add(1, Ordering::SeqCst);
                    }
                }
                UserEvent::EvalJs(script) => {
                    let _ = webview.evaluate_script(&script);
                }
                UserEvent::ToastMessage { kind, text } => {
                    if let (Ok(k), Ok(m)) =
                        (serde_json::to_string(&kind), serde_json::to_string(&text))
                    {
                        let script =
                            format!("window.__stormToast && window.__stormToast({k}, {m});");
                        let _ = webview.evaluate_script(&script);
                    }
                }
                UserEvent::TaskbarUpdate { done, total, state } => {
                    taskbar.set_progress(done, total, state);
                    taskbar.set_tooltip("STORM TORRENT");
                    ctrl.tray.update_tooltip("STORM TORRENT");
                }
                UserEvent::TaskbarCreated => {
                    taskbar.rebind();
                }
                UserEvent::ExternalArg(arg) => {
                    ctrl.handle_external_arg(&arg);
                }
                UserEvent::Tray(action) => match action {
                    TrayAction::ShowWindow => {
                        let _ = ctrl.proxy.send_event(UserEvent::ShowWindow);
                    }
                    TrayAction::AddTorrent => {
                        shown_once = true;
                        window.set_visible(true);
                        window.set_minimized(false);
                        window.set_focus();
                        is_visible = true;
                        let _ = webview.evaluate_script(
                            "window.__stormSetHidden && window.__stormSetHidden(false);",
                        );
                        let sel_hash = snapshot_selected_hash(&selected_detail_hash);
                        spawn_async_state_push(&ctrl, sel_hash);
                        *last_push.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
                        let _ = webview.evaluate_script(
                            "window.__stormOpenAddUrl && window.__stormOpenAddUrl('');",
                        );
                    }
                    TrayAction::PauseAll => {
                        let c = ctrl.clone();
                        ctrl.rt.spawn(async move {
                            let _ = c.engine.pause(&["all".to_string()]).await;
                            c.push_state();
                        });
                    }
                    TrayAction::ResumeAll => {
                        let c = ctrl.clone();
                        ctrl.rt.spawn(async move {
                            let _ = c.engine.resume(&["all".to_string()]).await;
                            c.push_state();
                        });
                    }
                    TrayAction::ToggleAltSpeed => {
                        let active = ctrl.engine.toggle_alt_speed();
                        ctrl.tray.update_alt_speed_active(active);
                        ctrl.push_state();
                    }
                    TrayAction::SystemShutdown => {
                        is_quitting_from_tray = true;
                        shutdown_all_subsystems(
                            &ctrl.web,
                            &ctrl.widget,
                            &ctrl.tray,
                            &ctrl.engine,
                            &shutdown_flushed,
                        );
                        *control_flow = ControlFlow::Exit;
                    }
                    TrayAction::Exit => {
                        is_quitting_from_tray = true;
                        let _ = ctrl.proxy.send_event(UserEvent::ExitApp);
                    }
                },
                UserEvent::Widget(action) => match action {
                    FloatingWidgetAction::RestoreMainWindow => {
                        let _ = ctrl.proxy.send_event(UserEvent::ShowWindow);
                    }
                    FloatingWidgetAction::TogglePauseResumeAll => {
                        let c = ctrl.clone();
                        ctrl.rt.spawn(async move {
                            let snap = c.engine.build_floating_widget_snapshot();
                            if snap.active_count > 0 {
                                let _ = c.engine.pause(&["all".to_string()]).await;
                            } else {
                                let _ = c.engine.resume(&["all".to_string()]).await;
                            }
                            if c.widget.is_visible() {
                                c.widget.update(c.engine.build_floating_widget_snapshot());
                            }
                            c.push_state();
                        });
                    }
                    FloatingWidgetAction::HideWidget => {
                        let updated = {
                            let mut s = ctrl
                                .engine
                                .settings
                                .write()
                                .unwrap_or_else(|e| e.into_inner());
                            s.floating_widget_enabled = false;
                            s.clone()
                        };
                        ctrl.widget.set_visible(false);
                        ctrl.engine.set_floating_widget_visible(false);
                        ctrl.rt.spawn_blocking(move || {
                            let _ = storage::save_settings(&updated);
                        });
                        ctrl.push_state();
                    }
                    FloatingWidgetAction::PositionChanged(x, y) => {
                        let updated = {
                            let mut s = ctrl
                                .engine
                                .settings
                                .write()
                                .unwrap_or_else(|e| e.into_inner());
                            if s.floating_widget_x == Some(x) && s.floating_widget_y == Some(y) {
                                None
                            } else {
                                s.floating_widget_x = Some(x);
                                s.floating_widget_y = Some(y);
                                Some(s.clone())
                            }
                        };
                        if let Some(snapshot) = updated {
                            ctrl.rt.spawn_blocking(move || {
                                let _ = storage::save_settings(&snapshot);
                            });
                        }
                    }
                    FloatingWidgetAction::SetSizeMode(mode) => {
                        let normalized =
                            win_features::normalize_widget_size_mode(&mode).to_string();
                        let updated = {
                            let mut s = ctrl
                                .engine
                                .settings
                                .write()
                                .unwrap_or_else(|e| e.into_inner());
                            if s.floating_widget_size == normalized {
                                None
                            } else {
                                s.floating_widget_size = normalized;
                                Some(s.clone())
                            }
                        };
                        if let Some(snapshot) = updated {
                            ctrl.rt.spawn_blocking(move || {
                                let _ = storage::save_settings(&snapshot);
                            });
                        }
                        if ctrl.widget.is_visible() {
                            ctrl.widget
                                .update(ctrl.engine.build_floating_widget_snapshot());
                        }
                        ctrl.push_state();
                    }
                    FloatingWidgetAction::SetOpacity(opacity) => {
                        let clamped = opacity.clamp(45, 100);
                        let updated = {
                            let mut s = ctrl
                                .engine
                                .settings
                                .write()
                                .unwrap_or_else(|e| e.into_inner());
                            if s.floating_widget_opacity == clamped {
                                None
                            } else {
                                s.floating_widget_opacity = clamped;
                                Some(s.clone())
                            }
                        };
                        if let Some(snapshot) = updated {
                            ctrl.rt.spawn_blocking(move || {
                                let _ = storage::save_settings(&snapshot);
                            });
                        }
                        if ctrl.widget.is_visible() {
                            ctrl.widget
                                .update(ctrl.engine.build_floating_widget_snapshot());
                        }
                        ctrl.push_state();
                    }
                    FloatingWidgetAction::SetAlwaysOnTop(top) => {
                        let updated = {
                            let mut s = ctrl
                                .engine
                                .settings
                                .write()
                                .unwrap_or_else(|e| e.into_inner());
                            if s.floating_widget_always_on_top == top {
                                None
                            } else {
                                s.floating_widget_always_on_top = top;
                                Some(s.clone())
                            }
                        };
                        if let Some(snapshot) = updated {
                            ctrl.rt.spawn_blocking(move || {
                                let _ = storage::save_settings(&snapshot);
                            });
                        }
                        if ctrl.widget.is_visible() {
                            ctrl.widget
                                .update(ctrl.engine.build_floating_widget_snapshot());
                        }
                        ctrl.push_state();
                    }
                    FloatingWidgetAction::SetShowGraph(show) => {
                        let updated = {
                            let mut s = ctrl
                                .engine
                                .settings
                                .write()
                                .unwrap_or_else(|e| e.into_inner());
                            if s.floating_widget_show_graph == show {
                                None
                            } else {
                                s.floating_widget_show_graph = show;
                                Some(s.clone())
                            }
                        };
                        if let Some(snapshot) = updated {
                            ctrl.rt.spawn_blocking(move || {
                                let _ = storage::save_settings(&snapshot);
                            });
                        }
                        if ctrl.widget.is_visible() {
                            ctrl.widget
                                .update(ctrl.engine.build_floating_widget_snapshot());
                        }
                        ctrl.push_state();
                    }
                    FloatingWidgetAction::SetShowTopTorrent(show) => {
                        let updated = {
                            let mut s = ctrl
                                .engine
                                .settings
                                .write()
                                .unwrap_or_else(|e| e.into_inner());
                            if s.floating_widget_show_top_torrent == show {
                                None
                            } else {
                                s.floating_widget_show_top_torrent = show;
                                Some(s.clone())
                            }
                        };
                        if let Some(snapshot) = updated {
                            ctrl.rt.spawn_blocking(move || {
                                let _ = storage::save_settings(&snapshot);
                            });
                        }
                        if ctrl.widget.is_visible() {
                            ctrl.widget
                                .update(ctrl.engine.build_floating_widget_snapshot());
                        }
                        ctrl.push_state();
                    }
                    FloatingWidgetAction::ResetPosition => {
                        let updated = {
                            let mut s = ctrl
                                .engine
                                .settings
                                .write()
                                .unwrap_or_else(|e| e.into_inner());
                            if s.floating_widget_x.is_none() && s.floating_widget_y.is_none() {
                                None
                            } else {
                                s.floating_widget_x = None;
                                s.floating_widget_y = None;
                                Some(s.clone())
                            }
                        };
                        if let Some(snapshot) = updated {
                            ctrl.rt.spawn_blocking(move || {
                                let _ = storage::save_settings(&snapshot);
                            });
                        }
                        ctrl.widget.reset_position();
                        ctrl.push_state();
                    }
                },
                UserEvent::ExitApp => {
                    destroy_snap_overlay();
                    is_quitting_from_tray = true;
                    shutdown_all_subsystems(
                        &ctrl.web,
                        &ctrl.widget,
                        &ctrl.tray,
                        &ctrl.engine,
                        &shutdown_flushed,
                    );
                    *control_flow = ControlFlow::Exit;
                }
            },
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{SendMessageW, GWL_EXSTYLE};

    #[test]
    fn update_installer_args_and_open_extension_guard_work() {
        assert_eq!(
            build_update_installer_args(r"C:\Program Files\STORM TORRENT\", false),
            r#"--silent --auto --update "/D=C:\Program Files\STORM TORRENT""#
        );
        assert_eq!(
            build_update_installer_args(r"D:\Portable\STORM", true),
            r#"--silent --auto --update "/D=D:\Portable\STORM" --portable"#
        );
        assert!(is_blocked_open_extension(Path::new("setup.exe")));
        assert!(is_blocked_open_extension(Path::new("run.BAT")));
        assert!(is_blocked_open_extension(Path::new("x.ps1")));
        assert!(is_blocked_open_extension(Path::new("a.vbs")));
        assert!(is_blocked_open_extension(Path::new("pkg.msi")));
        assert!(is_blocked_open_extension(Path::new("bad.scr")));
        assert!(is_blocked_open_extension(Path::new("old.com")));
        assert!(!is_blocked_open_extension(Path::new("movie.mkv")));
        assert!(!is_blocked_open_extension(Path::new("archive.zip")));
    }

    #[test]
    fn def016_work_area_clamp_and_persistence_grace_guard_work() {
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        let (x, y, w, h) = clamp_rect_to_work_area(Some(1850), Some(-40), 1600, 1200, work);
        assert_eq!((w, h), (1600, 1040));
        assert_eq!((x, y), (320, 0));
        assert!(x >= work.left && y >= work.top && x + w <= work.right && y + h <= work.bottom);

        assert!(!should_persist_normal_bounds(200, true, false, false, false));
        assert!(!should_persist_normal_bounds(800, false, false, false, false));
        assert!(!should_persist_normal_bounds(800, true, true, false, false));
        assert!(!should_persist_normal_bounds(800, true, false, true, false));
        assert!(!should_persist_normal_bounds(800, true, false, false, true));
        assert!(should_persist_normal_bounds(650, true, false, false, false));
    }

    #[test]
    fn fullscreen_does_not_overwrite_saved_normal_bounds() {
        assert!(!should_persist_bounds_in_mode(1000, true, false, false, false, true));
        assert!(!should_persist_bounds_in_mode(1000, true, false, true, false, true));
        assert!(should_persist_bounds_in_mode(1000, true, false, false, false, false));
    }

    #[test]
    fn clipboard_magnet_prefix_handles_non_ascii_safely() {
        // Byte index 11 splits a 2-byte UTF-8 Cyrillic char and must never panic.
        assert!(!starts_with_ascii_ci("Привет мир и текст", "magnet:?xt="));
        assert!(!starts_with_ascii_ci("🚀🎉🔥✨🌟💫", "magnet:?xt="));
        assert!(starts_with_ascii_ci("MAGNET:?XT=urn:btih:0123", "magnet:?xt="));
    }

    #[test]
    fn snapshot_selected_hash_does_not_hold_borrow_or_panic() {
        let cell = RefCell::new(Some("abc".to_string()));
        let snap = snapshot_selected_hash(&cell);
        assert_eq!(snap.as_deref(), Some("abc"));
        // Borrow is already dropped, so mutable borrow succeeds immediately.
        *cell.borrow_mut() = Some("def".to_string());
        assert_eq!(snapshot_selected_hash(&cell).as_deref(), Some("def"));
    }

    #[test]
    fn main_window_title_filter_ignores_auxiliary_windows() {
        assert!(is_main_storm_window_title("STORM TORRENT"));
        assert!(!is_main_storm_window_title("STORM TORRENT 2.4.0"));
        assert!(!is_main_storm_window_title("STORM TORRENT Tray"));
        assert!(!is_main_storm_window_title("STORM TORRENT Menu"));
        assert!(!is_main_storm_window_title("STORM TORRENT Mini"));
        assert!(!is_main_storm_window_title("Other App"));
        assert!(is_auxiliary_storm_window_class("StormTorrentTrayClass"));
        assert!(is_auxiliary_storm_window_class("StormTorrentMenuClass"));
        assert!(is_auxiliary_storm_window_class("STORM_TORRENT_FLOATING_WIDGET"));
        assert!(!is_auxiliary_storm_window_class("Window Class"));
    }

    #[test]
    fn snap_max_rect_and_signed_multimonitor_coords_work() {
        let rect = SnapMaxRect {
            visible: true,
            x: 1200,
            y: 6,
            w: 34,
            h: 28,
        };
        assert!(rect.contains_client_point(1200, 6));
        assert!(rect.contains_client_point(1233, 33));
        assert!(!rect.contains_client_point(1234, 6));
        assert!(!rect.contains_client_point(1200, 34));
        assert!(!rect.contains_client_point(1199, 10));

        let hidden = SnapMaxRect {
            visible: false,
            ..rect
        };
        assert!(!hidden.contains_client_point(1210, 15));

        let neg_x: i16 = -540;
        let neg_y: i16 = -120;
        let packed = ((neg_x as u16 as u32) | ((neg_y as u16 as u32) << 16)) as isize;
        let pt = decode_lparam_screen_pt(packed);
        assert_eq!(pt.x, -540);
        assert_eq!(pt.y, -120);

        let pos_packed = ((1842u16 as u32) | ((18u16 as u32) << 16)) as isize;
        let pt2 = decode_lparam_screen_pt(pos_packed);
        assert_eq!(pt2.x, 1842);
        assert_eq!(pt2.y, 18);
    }

    #[test]
    fn snap_overlay_child_hwnd_returns_htmaxbutton_and_zero_ex_transparent() {
        ensure_snap_overlay_class();
        let class_w = to_wide(SNAP_OVERLAY_CLASS_NAME);
        let static_w = to_wide("STATIC");
        unsafe {
            let hinst = GetModuleHandleW(ptr::null());
            let parent = CreateWindowExW(
                0,
                static_w.as_ptr(),
                ptr::null(),
                0,
                -32000,
                -32000,
                300,
                100,
                ptr::null_mut(),
                ptr::null_mut(),
                hinst,
                ptr::null(),
            );
            assert!(!parent.is_null(), "offscreen test parent HWND must be created");

            let overlay = CreateWindowExW(
                0,
                class_w.as_ptr(),
                ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS,
                220,
                6,
                34,
                28,
                parent,
                ptr::null_mut(),
                hinst,
                ptr::null(),
            );
            assert!(
                !overlay.is_null(),
                "STORM_SNAP_MAX_OVERLAY child HWND must be created"
            );

            let ex = GetWindowLongPtrW(overlay, GWL_EXSTYLE) as u32;
            assert_eq!(ex & 0x20, 0, "overlay must not set WS_EX_TRANSPARENT");

            let ht = SendMessageW(overlay, WM_NCHITTEST, 0, 0);
            assert_eq!(
                ht, HTMAXBUTTON as LRESULT,
                "overlay WM_NCHITTEST must return HTMAXBUTTON (9)"
            );

            let erase = SendMessageW(overlay, WM_ERASEBKGND, 0, 0);
            assert_eq!(
                erase, 1,
                "overlay WM_ERASEBKGND must return 1 to prevent opaque paint"
            );

            let ncpaint = SendMessageW(overlay, WM_NCPAINT, 0, 0);
            assert_eq!(ncpaint, 0, "overlay WM_NCPAINT must return 0");

            let ldown = SendMessageW(overlay, WM_NCLBUTTONDOWN, HTMAXBUTTON as WPARAM, 0);
            assert_eq!(ldown, 0, "overlay WM_NCLBUTTONDOWN(HTMAXBUTTON) must return 0");

            let lup = SendMessageW(overlay, WM_NCLBUTTONUP, HTMAXBUTTON as WPARAM, 0);
            assert_eq!(lup, 0, "overlay WM_NCLBUTTONUP(HTMAXBUTTON) must return 0");

            let _ = DestroyWindow(overlay);
            let _ = DestroyWindow(parent);
        }
    }
}
