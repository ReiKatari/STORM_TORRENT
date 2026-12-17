use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use anyhow::Context;
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use chrono::Utc;
use url::Url;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, GetMonitorInfoW,
    InvalidateRect, LineTo, MonitorFromRect, MoveToEx, RoundRect, SelectObject,
    SetBkMode, SetTextColor, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET,
    DEFAULT_PITCH, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_RIGHT, DT_SINGLELINE, DT_VCENTER,
    FF_SWISS, FW_BOLD, FW_NORMAL, HFONT, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    OUT_DEFAULT_PRECIS, PAINTSTRUCT, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, GetClientRect, GetCursorPos, GetMessageW, GetWindowLongPtrW, GetWindowRect,
    LoadCursorW, PostMessageW, PostQuitMessage, RegisterClassW, SetForegroundWindow,
    SetLayeredWindowAttributes, SetWindowLongPtrW, SetWindowPos, ShowWindow, TrackPopupMenu,
    TranslateMessage, CS_DBLCLKS, GWLP_USERDATA, HTCAPTION, HWND_TOPMOST, IDC_ARROW, LWA_ALPHA,
    MF_STRING, MSG, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER, SW_HIDE,
    SW_SHOWNOACTIVATE, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_APP, WM_CONTEXTMENU,
    WM_DESTROY, WM_DPICHANGED, WM_ERASEBKGND, WM_EXITSIZEMOVE, WM_LBUTTONDBLCLK,
    WM_NCHITTEST, WM_NCLBUTTONDBLCLK, WM_NCRBUTTONUP, WM_NULL, WM_PAINT, WM_RBUTTONUP, WNDCLASSW,
    WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::models::{theme_tray_colors, TrayThemeColors};

const BASE_WIDGET_WIDTH: i32 = 248;
const BASE_WIDGET_HEIGHT: i32 = 68;

const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
const DWMWA_BORDER_COLOR: u32 = 34;
const DWMWCP_ROUND: u32 = 2;

const WM_WIDGET_UPDATE: u32 = WM_APP + 101;
const WM_WIDGET_SET_VISIBLE: u32 = WM_APP + 102;
const WM_WIDGET_CLOSE: u32 = WM_APP + 103;

const MENU_CMD_RESTORE: u32 = 2001;
const MENU_CMD_TOGGLE_PAUSE: u32 = 2002;
const MENU_CMD_HIDE: u32 = 2003;

const CREATE_NO_WINDOW_BELOW_NORMAL: u32 = 0x0800_4000;
const MAX_BACKUP_FILE_BYTES: u64 = 64 * 1024 * 1024;
const BACKUP_TOP_LEVEL_FILES: &[&str] = &["settings.json", "meta.json", "stats.json", "rss.json"];
const BACKUP_PRE_BAK_JSON_FILES: &[&str] = &[
    "settings.json",
    "meta.json",
    "stats.json",
    "rss.json",
    "session/session.json",
];

#[derive(Clone, Debug, Default)]
pub struct FloatingWidgetSnapshot {
    pub dl_speed_text: String,
    pub ul_speed_text: String,
    pub active_count: usize,
    pub total_count: usize,
    pub progress: f64,
    pub theme: String,
    pub accent: String,
    pub opacity: u8,
    pub paused_all: bool,
    pub vpn_kill_switch: bool,
    pub game_mode: bool,
    pub lang: String,
}

#[derive(Clone, Debug)]
pub enum FloatingWidgetAction {
    RestoreMainWindow,
    TogglePauseResumeAll,
    HideWidget,
    PositionChanged(i32, i32),
}

struct WidgetSharedState {
    snapshot: FloatingWidgetSnapshot,
    dirty_while_hidden: bool,
}

pub struct FloatingWidgetHandle {
    hwnd: isize,
    visible: Arc<AtomicBool>,
    shared: Arc<Mutex<WidgetSharedState>>,
}

struct WidgetThreadCtx {
    on_action: Arc<dyn Fn(FloatingWidgetAction) + Send + Sync>,
    visible: Arc<AtomicBool>,
    shared: Arc<Mutex<WidgetSharedState>>,
    dpi: u32,
    last_alpha: u8,
    last_border_color: u32,
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn snapshots_equal(a: &FloatingWidgetSnapshot, b: &FloatingWidgetSnapshot) -> bool {
    let pa = if a.progress.is_finite() {
        a.progress.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let pb = if b.progress.is_finite() {
        b.progress.clamp(0.0, 1.0)
    } else {
        0.0
    };
    a.dl_speed_text == b.dl_speed_text
        && a.ul_speed_text == b.ul_speed_text
        && a.active_count == b.active_count
        && a.total_count == b.total_count
        && (pa - pb).abs() < 0.0005
        && a.theme == b.theme
        && a.accent == b.accent
        && a.opacity == b.opacity
        && a.paused_all == b.paused_all
        && a.vpn_kill_switch == b.vpn_kill_switch
        && a.game_mode == b.game_mode
        && a.lang == b.lang
}

fn opacity_to_alpha(opacity: u8) -> u8 {
    let clamped = u32::from(opacity.clamp(45, 100));
    ((clamped * 255 + 50) / 100) as u8
}

fn scale_px(base: i32, dpi: u32) -> i32 {
    let effective_dpi = if dpi == 0 { 96 } else { dpi };
    ((base as i64 * i64::from(effective_dpi) + 48) / 96).max(1) as i32
}

fn widget_menu_labels(lang: &str, paused_all: bool) -> (&'static str, &'static str, &'static str) {
    match lang {
        "ru" => (
            "Показать STORM TORRENT",
            if paused_all {
                "Возобновить все"
            } else {
                "Пауза / Возобновить все"
            },
            "Скрыть мини-виджет",
        ),
        "de" => (
            "STORM TORRENT anzeigen",
            if paused_all {
                "Alle fortsetzen"
            } else {
                "Alle pausieren / fortsetzen"
            },
            "Mini-Widget ausblenden",
        ),
        "fr" => (
            "Afficher STORM TORRENT",
            if paused_all {
                "Tout reprendre"
            } else {
                "Pause / Reprendre tout"
            },
            "Masquer le mini-widget",
        ),
        "es" => (
            "Mostrar STORM TORRENT",
            if paused_all {
                "Reanudar todo"
            } else {
                "Pausar / Reanudar todo"
            },
            "Ocultar mini-widget",
        ),
        "it" => (
            "Mostra STORM TORRENT",
            if paused_all {
                "Riprendi tutto"
            } else {
                "Pausa / Riprendi tutto"
            },
            "Nascondi mini-widget",
        ),
        "pt" => (
            "Mostrar STORM TORRENT",
            if paused_all {
                "Retomar tudo"
            } else {
                "Pausar / Retomar tudo"
            },
            "Ocultar mini-widget",
        ),
        "zh" => (
            "显示 STORM TORRENT",
            if paused_all {
                "全部恢复"
            } else {
                "全部暂停 / 恢复"
            },
            "隐藏迷你浮窗",
        ),
        _ => (
            "Show STORM TORRENT",
            if paused_all {
                "Resume all"
            } else {
                "Pause / Resume all"
            },
            "Hide mini-widget",
        ),
    }
}

fn clamp_position_to_work_area(
    initial_x: Option<i32>,
    initial_y: Option<i32>,
    width: i32,
    height: i32,
) -> (i32, i32) {
    unsafe {
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;

        let rc = match (initial_x, initial_y) {
            (Some(x), Some(y)) => RECT {
                left: x,
                top: y,
                right: x + width,
                bottom: y + height,
            },
            _ => RECT {
                left: 0,
                top: 0,
                right: width,
                bottom: height,
            },
        };

        let hmon = MonitorFromRect(&rc, MONITOR_DEFAULTTONEAREST);
        let (work_left, work_top, work_right, work_bottom) = if GetMonitorInfoW(hmon, &mut mi) != 0 {
            (
                mi.rcWork.left,
                mi.rcWork.top,
                mi.rcWork.right,
                mi.rcWork.bottom,
            )
        } else {
            (0, 0, 1920, 1080)
        };

        match (initial_x, initial_y) {
            (Some(x), Some(y)) => {
                let max_x = (work_right - width).max(work_left);
                let max_y = (work_bottom - height).max(work_top);
                (x.clamp(work_left, max_x), y.clamp(work_top, max_y))
            }
            _ => {
                let x = (work_right - width - 20).max(work_left);
                let y = (work_bottom - height - 20).max(work_top);
                (x, y)
            }
        }
    }
}

impl FloatingWidgetHandle {
    #[allow(dead_code)]
    pub fn spawn(
        initial_x: Option<i32>,
        initial_y: Option<i32>,
        on_action: Arc<dyn Fn(FloatingWidgetAction) + Send + Sync>,
    ) -> Self {
        Self::spawn_with_visibility(initial_x, initial_y, true, on_action)
    }

    pub fn spawn_with_visibility(
        initial_x: Option<i32>,
        initial_y: Option<i32>,
        initial_visible: bool,
        on_action: Arc<dyn Fn(FloatingWidgetAction) + Send + Sync>,
    ) -> Self {
        let initial_snapshot = FloatingWidgetSnapshot {
            dl_speed_text: "0 B/s".to_string(),
            ul_speed_text: "0 B/s".to_string(),
            theme: "midnight".to_string(),
            accent: "#8B5CF6".to_string(),
            opacity: 92,
            lang: "ru".to_string(),
            ..FloatingWidgetSnapshot::default()
        };

        let shared = Arc::new(Mutex::new(WidgetSharedState {
            snapshot: initial_snapshot,
            dirty_while_hidden: false,
        }));
        let visible = Arc::new(AtomicBool::new(initial_visible));

        let shared_clone = Arc::clone(&shared);
        let visible_clone = Arc::clone(&visible);
        let (tx, rx) = std::sync::mpsc::sync_channel::<isize>(1);

        let spawn_res = std::thread::Builder::new()
            .name("storm-torrent-widget".to_string())
            .spawn(move || unsafe {
                let hinstance = GetModuleHandleW(ptr::null());
                let class_name = to_wide("STORM_TORRENT_FLOATING_WIDGET");

                let wc = WNDCLASSW {
                    style: CS_DBLCLKS,
                    lpfnWndProc: Some(widget_wnd_proc),
                    cbClsExtra: 0,
                    cbWndExtra: 0,
                    hInstance: hinstance,
                    hIcon: ptr::null_mut(),
                    hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
                    hbrBackground: ptr::null_mut(),
                    lpszMenuName: ptr::null(),
                    lpszClassName: class_name.as_ptr(),
                };
                RegisterClassW(&wc);

                let sys_dpi = GetDpiForSystem();
                let init_dpi = if sys_dpi == 0 { 96 } else { sys_dpi };
                let init_w = scale_px(BASE_WIDGET_WIDTH, init_dpi);
                let init_h = scale_px(BASE_WIDGET_HEIGHT, init_dpi);
                let (pos_x, pos_y) =
                    clamp_position_to_work_area(initial_x, initial_y, init_w, init_h);

                let win_style = if initial_visible {
                    WS_POPUP | WS_VISIBLE
                } else {
                    WS_POPUP
                };
                let hwnd = CreateWindowExW(
                    WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
                    class_name.as_ptr(),
                    to_wide("STORM TORRENT Mini").as_ptr(),
                    win_style,
                    pos_x,
                    pos_y,
                    init_w,
                    init_h,
                    ptr::null_mut(),
                    ptr::null_mut(),
                    hinstance,
                    ptr::null_mut(),
                );

                if hwnd.is_null() {
                    let _ = tx.send(0);
                    return;
                }

                let win_dpi = GetDpiForWindow(hwnd);
                let actual_dpi = if win_dpi == 0 { init_dpi } else { win_dpi };
                if actual_dpi != init_dpi {
                    let w = scale_px(BASE_WIDGET_WIDTH, actual_dpi);
                    let h = scale_px(BASE_WIDGET_HEIGHT, actual_dpi);
                    let (nx, ny) = clamp_position_to_work_area(initial_x, initial_y, w, h);
                    SetWindowPos(hwnd, HWND_TOPMOST, nx, ny, w, h, SWP_NOACTIVATE);
                }

                let (init_alpha, init_colors) = shared_clone
                    .lock()
                    .map(|s| {
                        (
                            opacity_to_alpha(s.snapshot.opacity),
                            theme_tray_colors(&s.snapshot.theme, &s.snapshot.accent),
                        )
                    })
                    .unwrap_or((235, theme_tray_colors("midnight", "#8B5CF6")));

                SetLayeredWindowAttributes(hwnd, 0, init_alpha, LWA_ALPHA);

                let corner_pref = DWMWCP_ROUND;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_WINDOW_CORNER_PREFERENCE,
                    &corner_pref as *const u32 as *const _,
                    std::mem::size_of::<u32>() as u32,
                );
                let border_col = init_colors.border;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_BORDER_COLOR,
                    &border_col as *const u32 as *const _,
                    std::mem::size_of::<u32>() as u32,
                );

                let ctx = Box::new(WidgetThreadCtx {
                    on_action,
                    visible: visible_clone,
                    shared: shared_clone,
                    dpi: actual_dpi,
                    last_alpha: init_alpha,
                    last_border_color: border_col,
                });
                let ctx_ptr = Box::into_raw(ctx);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, ctx_ptr as isize);

                InvalidateRect(hwnd, ptr::null(), 0);
                let _ = tx.send(hwnd as isize);

                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                let _ = Box::from_raw(ctx_ptr);
            });

        if spawn_res.is_err() {
            visible.store(false, Ordering::Relaxed);
            return Self {
                hwnd: 0,
                visible,
                shared,
            };
        }

        let hwnd = rx.recv().unwrap_or(0);
        if hwnd == 0 {
            visible.store(false, Ordering::Relaxed);
        }

        Self {
            hwnd,
            visible,
            shared,
        }
    }

    pub fn set_visible(&self, visible: bool) {
        let prev = self.visible.swap(visible, Ordering::SeqCst);
        if self.hwnd == 0 {
            return;
        }
        if prev != visible {
            unsafe {
                PostMessageW(
                    self.hwnd as HWND,
                    WM_WIDGET_SET_VISIBLE,
                    if visible { 1 } else { 0 },
                    0,
                );
            }
        } else if visible {
            if let Ok(mut guard) = self.shared.lock() {
                if guard.dirty_while_hidden {
                    guard.dirty_while_hidden = false;
                    unsafe {
                        PostMessageW(self.hwnd as HWND, WM_WIDGET_UPDATE, 0, 0);
                    }
                }
            }
        }
    }

    pub fn update(&self, snap: FloatingWidgetSnapshot) {
        let mut changed = false;
        if let Ok(mut guard) = self.shared.lock() {
            if !snapshots_equal(&guard.snapshot, &snap) {
                guard.snapshot = snap;
                changed = true;
                if !self.is_visible() {
                    guard.dirty_while_hidden = true;
                }
            }
        }
        if changed && self.is_visible() && self.hwnd != 0 {
            unsafe {
                PostMessageW(self.hwnd as HWND, WM_WIDGET_UPDATE, 0, 0);
            }
        }
    }

    pub fn is_visible(&self) -> bool {
        self.visible.load(Ordering::SeqCst)
    }

    pub fn close(&self) {
        self.visible.store(false, Ordering::SeqCst);
        if self.hwnd != 0 {
            unsafe {
                PostMessageW(self.hwnd as HWND, WM_WIDGET_CLOSE, 0, 0);
            }
        }
    }
}

unsafe fn apply_window_style_attrs(hwnd: HWND, ctx: &mut WidgetThreadCtx, snap: &FloatingWidgetSnapshot) {
    let alpha = opacity_to_alpha(snap.opacity);
    if alpha != ctx.last_alpha {
        SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA);
        ctx.last_alpha = alpha;
    }

    let colors = theme_tray_colors(&snap.theme, &snap.accent);
    if colors.border != ctx.last_border_color {
        let border_col = colors.border;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &border_col as *const u32 as *const _,
            std::mem::size_of::<u32>() as u32,
        );
        ctx.last_border_color = colors.border;
    }
}

unsafe fn draw_pill(
    mem_dc: windows_sys::Win32::Graphics::Gdi::HDC,
    font: HFONT,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    bg_color: u32,
    border_color: u32,
    text_color: u32,
    label: &str,
) {
    let brush = CreateSolidBrush(bg_color);
    let pen = CreatePen(PS_SOLID as i32, 1, border_color);
    let old_brush = SelectObject(mem_dc, brush);
    let old_pen = SelectObject(mem_dc, pen);
    let radius = ((bottom - top) / 2).max(4);
    RoundRect(mem_dc, left, top, right, bottom, radius, radius);
    SelectObject(mem_dc, old_pen);
    SelectObject(mem_dc, old_brush);
    DeleteObject(pen);
    DeleteObject(brush);

    let old_font = SelectObject(mem_dc, font);
    SetTextColor(mem_dc, text_color);
    let mut rc = RECT {
        left,
        top,
        right,
        bottom,
    };
    let mut wide = to_wide(label);
    let len = wide.len().saturating_sub(1) as i32;
    DrawTextW(
        mem_dc,
        wide.as_mut_ptr(),
        len,
        &mut rc,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
    );
    SelectObject(mem_dc, old_font);
}

unsafe fn create_ui_font(height: i32, bold: bool) -> HFONT {
    let face = to_wide("Segoe UI");
    CreateFontW(
        height,
        0,
        0,
        0,
        if bold { FW_BOLD } else { FW_NORMAL } as i32,
        0,
        0,
        0,
        DEFAULT_CHARSET as u32,
        OUT_DEFAULT_PRECIS as u32,
        CLIP_DEFAULT_PRECIS as u32,
        CLEARTYPE_QUALITY as u32,
        (DEFAULT_PITCH | FF_SWISS) as u32,
        face.as_ptr(),
    )
}

unsafe fn paint_widget(
    hwnd: HWND,
    hdc: windows_sys::Win32::Graphics::Gdi::HDC,
    ctx: &WidgetThreadCtx,
) {
    let mut client_rc: RECT = std::mem::zeroed();
    if GetClientRect(hwnd, &mut client_rc) == 0 {
        return;
    }
    let w = client_rc.right - client_rc.left;
    let h = client_rc.bottom - client_rc.top;
    if w <= 0 || h <= 0 {
        return;
    }

    let snap = ctx
        .shared
        .lock()
        .map(|s| s.snapshot.clone())
        .unwrap_or_default();
    let colors: TrayThemeColors = theme_tray_colors(&snap.theme, &snap.accent);
    let is_light = snap.theme == "day";

    let mem_dc = CreateCompatibleDC(hdc);
    if mem_dc.is_null() {
        return;
    }
    let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
    if mem_bmp.is_null() {
        DeleteDC(mem_dc);
        return;
    }
    let old_bmp = SelectObject(mem_dc, mem_bmp);

    // Background fill
    let bg_brush = CreateSolidBrush(colors.bg);
    FillRect(mem_dc, &client_rc, bg_brush);
    DeleteObject(bg_brush);

    // Subtle outer 1px border
    let border_pen = CreatePen(PS_SOLID as i32, 1, colors.hover);
    let old_pen = SelectObject(mem_dc, border_pen);
    MoveToEx(mem_dc, 0, 0, ptr::null_mut());
    LineTo(mem_dc, w - 1, 0);
    LineTo(mem_dc, w - 1, h - 1);
    LineTo(mem_dc, 0, h - 1);
    LineTo(mem_dc, 0, 0);
    SelectObject(mem_dc, old_pen);
    DeleteObject(border_pen);

    let dpi = ctx.dpi;
    let pad_x = scale_px(10, dpi);
    let top_bar_h = scale_px(2, dpi);

    // Accent top bar
    let top_rc = RECT {
        left: 0,
        top: 0,
        right: w,
        bottom: top_bar_h,
    };
    let accent_brush = CreateSolidBrush(colors.border);
    FillRect(mem_dc, &top_rc, accent_brush);
    DeleteObject(accent_brush);

    let font_header = create_ui_font(-scale_px(10, dpi), true);
    let font_badge = create_ui_font(-scale_px(9, dpi), true);
    let font_speed = create_ui_font(-scale_px(13, dpi), true);

    SetBkMode(mem_dc, TRANSPARENT as i32);

    // Header row: STORM TORRENT + active badge + status pills
    let header_top = scale_px(6, dpi);
    let header_bottom = scale_px(23, dpi);

    let old_font = SelectObject(mem_dc, font_header);
    SetTextColor(mem_dc, colors.muted);
    let mut title_rc = RECT {
        left: pad_x,
        top: header_top,
        right: w / 2 + scale_px(12, dpi),
        bottom: header_bottom,
    };
    let mut title_wide = to_wide("STORM TORRENT");
    let title_len = title_wide.len().saturating_sub(1) as i32;
    DrawTextW(
        mem_dc,
        title_wide.as_mut_ptr(),
        title_len,
        &mut title_rc,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    SelectObject(mem_dc, old_font);

    // Right-side pills laid out right-to-left
    let pill_top = scale_px(7, dpi);
    let pill_bottom = scale_px(22, dpi);
    let pill_gap = scale_px(4, dpi);
    let mut cursor_right = w - pad_x;

    let count_text = format!("{}/{}", snap.active_count, snap.total_count);
    let count_w = scale_px(26 + (count_text.len().saturating_sub(3) as i32) * 6, dpi);
    let count_left = (cursor_right - count_w).max(pad_x);
    draw_pill(
        mem_dc,
        font_badge,
        count_left,
        pill_top,
        cursor_right,
        pill_bottom,
        colors.hover,
        colors.border,
        colors.text,
        &count_text,
    );
    cursor_right = count_left - pill_gap;

    if snap.paused_all {
        let pw = scale_px(40, dpi);
        let p_left = (cursor_right - pw).max(pad_x);
        let pause_col = if is_light { 0x00155E75 } else { 0x003B9EFF };
        draw_pill(
            mem_dc,
            font_badge,
            p_left,
            pill_top,
            cursor_right,
            pill_bottom,
            colors.hover,
            pause_col,
            pause_col,
            "PAUSE",
        );
        cursor_right = p_left - pill_gap;
    }

    if snap.vpn_kill_switch {
        let vw = scale_px(30, dpi);
        let v_left = (cursor_right - vw).max(pad_x);
        let vpn_col = if is_light { 0x003D8015 } else { 0x005EC522 };
        draw_pill(
            mem_dc,
            font_badge,
            v_left,
            pill_top,
            cursor_right,
            pill_bottom,
            colors.hover,
            vpn_col,
            vpn_col,
            "VPN",
        );
        cursor_right = v_left - pill_gap;
    }

    if snap.game_mode {
        let gw = scale_px(36, dpi);
        let g_left = (cursor_right - gw).max(pad_x);
        let game_col = if is_light { 0x000369A1 } else { 0x0038BDF8 };
        draw_pill(
            mem_dc,
            font_badge,
            g_left,
            pill_top,
            cursor_right,
            pill_bottom,
            colors.hover,
            game_col,
            game_col,
            "GAME",
        );
    }

    // Speed row: DL (left, cyan/accent) + UL (right, green)
    let speed_top = scale_px(28, dpi);
    let speed_bottom = scale_px(54, dpi);
    let mid_x = w / 2 + scale_px(4, dpi);

    let dl_color = if is_light { 0x00C78402 } else { 0x00F8BD38 };
    let ul_color = if is_light { 0x003D8015 } else { 0x005EC522 };

    let old_speed_font = SelectObject(mem_dc, font_speed);
    SetTextColor(mem_dc, dl_color);
    let dl_label = format!("\u{2193} {}", snap.dl_speed_text);
    let mut dl_wide = to_wide(&dl_label);
    let dl_len = dl_wide.len().saturating_sub(1) as i32;
    let mut dl_rc = RECT {
        left: pad_x,
        top: speed_top,
        right: mid_x,
        bottom: speed_bottom,
    };
    DrawTextW(
        mem_dc,
        dl_wide.as_mut_ptr(),
        dl_len,
        &mut dl_rc,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
    );

    SetTextColor(mem_dc, ul_color);
    let ul_label = format!("\u{2191} {}", snap.ul_speed_text);
    let mut ul_wide = to_wide(&ul_label);
    let ul_len = ul_wide.len().saturating_sub(1) as i32;
    let mut ul_rc = RECT {
        left: mid_x + scale_px(2, dpi),
        top: speed_top,
        right: w - pad_x,
        bottom: speed_bottom,
    };
    DrawTextW(
        mem_dc,
        ul_wide.as_mut_ptr(),
        ul_len,
        &mut ul_rc,
        DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
    );
    SelectObject(mem_dc, old_speed_font);

    // Bottom 4px smooth progress bar
    let bar_h = scale_px(4, dpi);
    let track_rc = RECT {
        left: 0,
        top: h - bar_h,
        right: w,
        bottom: h,
    };
    let track_brush = CreateSolidBrush(colors.hover);
    FillRect(mem_dc, &track_rc, track_brush);
    DeleteObject(track_brush);

    let clamped_progress = if snap.progress.is_finite() {
        snap.progress.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let fill_w = ((w as f64) * clamped_progress).round() as i32;
    if fill_w > 0 {
        let fill_rc = RECT {
            left: 0,
            top: h - bar_h,
            right: fill_w.min(w),
            bottom: h,
        };
        let fill_brush = CreateSolidBrush(colors.border);
        FillRect(mem_dc, &fill_rc, fill_brush);
        DeleteObject(fill_brush);
    }

    DeleteObject(font_header);
    DeleteObject(font_badge);
    DeleteObject(font_speed);

    BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
    SelectObject(mem_dc, old_bmp);
    DeleteObject(mem_bmp);
    DeleteDC(mem_dc);
}

unsafe fn show_widget_context_menu(hwnd: HWND, ctx: &WidgetThreadCtx) {
    let (lang, paused_all) = ctx
        .shared
        .lock()
        .map(|s| (s.snapshot.lang.clone(), s.snapshot.paused_all))
        .unwrap_or_else(|_| ("ru".to_string(), false));
    let (lbl_restore, lbl_toggle, lbl_hide) = widget_menu_labels(&lang, paused_all);

    let hmenu = CreatePopupMenu();
    if hmenu.is_null() {
        return;
    }

    let w_restore = to_wide(lbl_restore);
    let w_toggle = to_wide(lbl_toggle);
    let w_hide = to_wide(lbl_hide);

    AppendMenuW(hmenu, MF_STRING, MENU_CMD_RESTORE as usize, w_restore.as_ptr());
    AppendMenuW(hmenu, MF_STRING, MENU_CMD_TOGGLE_PAUSE as usize, w_toggle.as_ptr());
    AppendMenuW(hmenu, MF_STRING, MENU_CMD_HIDE as usize, w_hide.as_ptr());

    let mut pt: POINT = std::mem::zeroed();
    GetCursorPos(&mut pt);

    SetForegroundWindow(hwnd);
    let cmd = TrackPopupMenu(
        hmenu,
        TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
        pt.x,
        pt.y,
        0,
        hwnd,
        ptr::null(),
    ) as u32;
    PostMessageW(hwnd, WM_NULL, 0, 0);
    DestroyMenu(hmenu);

    match cmd {
        MENU_CMD_RESTORE => {
            (ctx.on_action)(FloatingWidgetAction::RestoreMainWindow);
        }
        MENU_CMD_TOGGLE_PAUSE => {
            (ctx.on_action)(FloatingWidgetAction::TogglePauseResumeAll);
        }
        MENU_CMD_HIDE => {
            ctx.visible.store(false, Ordering::SeqCst);
            ShowWindow(hwnd, SW_HIDE);
            (ctx.on_action)(FloatingWidgetAction::HideWidget);
        }
        _ => {}
    }
}

unsafe extern "system" fn widget_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ctx_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WidgetThreadCtx;

    match msg {
        WM_ERASEBKGND => 1,
        WM_NCHITTEST => HTCAPTION as LRESULT,
        WM_NCLBUTTONDBLCLK | WM_LBUTTONDBLCLK => {
            if !ctx_ptr.is_null() {
                let ctx = &*ctx_ptr;
                (ctx.on_action)(FloatingWidgetAction::RestoreMainWindow);
            }
            0
        }
        WM_NCRBUTTONUP | WM_RBUTTONUP => {
            if !ctx_ptr.is_null() {
                let ctx = &*ctx_ptr;
                show_widget_context_menu(hwnd, ctx);
            }
            0
        }
        WM_CONTEXTMENU => 0,
        WM_EXITSIZEMOVE => {
            if !ctx_ptr.is_null() {
                let ctx = &*ctx_ptr;
                let mut rc: RECT = std::mem::zeroed();
                if GetWindowRect(hwnd, &mut rc) != 0 {
                    (ctx.on_action)(FloatingWidgetAction::PositionChanged(rc.left, rc.top));
                }
            }
            0
        }
        WM_DPICHANGED => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
                let new_dpi = (wparam & 0xFFFF) as u32;
                if new_dpi > 0 {
                    ctx.dpi = new_dpi;
                }
                let w = scale_px(BASE_WIDGET_WIDTH, ctx.dpi);
                let h = scale_px(BASE_WIDGET_HEIGHT, ctx.dpi);
                let suggested = lparam as *const RECT;
                if !suggested.is_null() {
                    let sr = &*suggested;
                    SetWindowPos(
                        hwnd,
                        ptr::null_mut(),
                        sr.left,
                        sr.top,
                        w,
                        h,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                } else {
                    SetWindowPos(
                        hwnd,
                        ptr::null_mut(),
                        0,
                        0,
                        w,
                        h,
                        SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            0
        }
        WM_WIDGET_UPDATE => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
                let snap_opt = { ctx.shared.lock().ok().map(|s| s.snapshot.clone()) };
                if let Some(snap) = snap_opt {
                    apply_window_style_attrs(hwnd, ctx, &snap);
                }
                if ctx.visible.load(Ordering::SeqCst) {
                    InvalidateRect(hwnd, ptr::null(), 0);
                }
            }
            0
        }
        WM_WIDGET_SET_VISIBLE => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
                let show = wparam != 0;
                if show {
                    let snap_opt = {
                        ctx.shared.lock().ok().map(|mut guard| {
                            guard.dirty_while_hidden = false;
                            guard.snapshot.clone()
                        })
                    };
                    if let Some(snap) = snap_opt {
                        apply_window_style_attrs(hwnd, ctx, &snap);
                    }
                    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                    InvalidateRect(hwnd, ptr::null(), 0);
                } else {
                    ShowWindow(hwnd, SW_HIDE);
                }
            }
            0
        }
        WM_WIDGET_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !ctx_ptr.is_null() && !hdc.is_null() {
                let ctx = &*ctx_ptr;
                paint_widget(hwnd, hdc, ctx);
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if c.is_control() && c != '\n' && c != '\r' && c != '\t' => {}
            c => out.push(c),
        }
    }
    out
}

fn path_to_file_uri(raw_path: &str) -> String {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.starts_with("file:///") || trimmed.starts_with("file://") {
        return trimmed.to_string();
    }

    let cleaned = if let Some(rest) = trimmed.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{}", rest)
    } else if let Some(rest) = trimmed.strip_prefix(r"\\?\") {
        rest.to_string()
    } else {
        trimmed.to_string()
    };

    if let Ok(url) = Url::from_file_path(&cleaned) {
        return url.into();
    }

    let forward = cleaned.replace('\\', "/");
    let mut encoded = String::from("file:///");
    for byte in forward.trim_start_matches('/').as_bytes() {
        match *byte {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'_'
            | b'.'
            | b'~'
            | b'/'
            | b':' => encoded.push(*byte as char),
            b => {
                encoded.push('%');
                let hi = b >> 4;
                let lo = b & 0x0F;
                encoded.push(char::from_digit(u32::from(hi), 16).unwrap_or('0').to_ascii_uppercase());
                encoded.push(char::from_digit(u32::from(lo), 16).unwrap_or('0').to_ascii_uppercase());
            }
        }
    }
    encoded
}

pub fn build_toast_xml(
    title: &str,
    body: &str,
    open_folder_path: Option<&str>,
    open_file_path: Option<&str>,
    btn_open_folder: &str,
    btn_open_file: &str,
) -> String {
    let safe_title = xml_escape(title);
    let safe_body = xml_escape(body);

    let folder_uri = open_folder_path
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(path_to_file_uri)
        .filter(|s| !s.is_empty());

    let file_uri = open_file_path
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(path_to_file_uri)
        .filter(|s| !s.is_empty());

    let mut actions_xml = String::new();
    if folder_uri.is_some() || file_uri.is_some() {
        actions_xml.push_str("<actions>");
        if let Some(ref uri) = folder_uri {
            let label = if btn_open_folder.trim().is_empty() {
                "Open folder"
            } else {
                btn_open_folder
            };
            actions_xml.push_str(&format!(
                r#"<action activationType="protocol" content="{}" arguments="{}"/>"#,
                xml_escape(label),
                xml_escape(uri)
            ));
        }
        if let Some(ref uri) = file_uri {
            let label = if btn_open_file.trim().is_empty() {
                "Open file"
            } else {
                btn_open_file
            };
            actions_xml.push_str(&format!(
                r#"<action activationType="protocol" content="{}" arguments="{}"/>"#,
                xml_escape(label),
                xml_escape(uri)
            ));
        }
        actions_xml.push_str("</actions>");
    }

    let launch_attr = if let Some(ref uri) = folder_uri.as_ref().or(file_uri.as_ref()) {
        format!(
            r#" launch="{}" activationType="protocol""#,
            xml_escape(uri)
        )
    } else {
        String::new()
    };

    format!(
        r#"<toast{launch}><visual><binding template="ToastGeneric"><text>{title}</text><text>{body}</text></binding></visual>{actions}</toast>"#,
        launch = launch_attr,
        title = safe_title,
        body = safe_body,
        actions = actions_xml
    )
}

pub fn send_windows_toast(
    title: &str,
    body: &str,
    open_folder_path: Option<&str>,
    open_file_path: Option<&str>,
    btn_open_folder: &str,
    btn_open_file: &str,
) {
    let xml = build_toast_xml(
        title,
        body,
        open_folder_path,
        open_file_path,
        btn_open_folder,
        btn_open_file,
    );
    let xml_b64 = B64.encode(xml.as_bytes());

    let _ = std::thread::Builder::new()
        .name("storm-win-toast".to_string())
        .spawn(move || {
            let ps_script = format!(
                "$ErrorActionPreference='SilentlyContinue';\
[Windows.UI.Notifications.ToastNotificationManager,Windows.UI.Notifications,ContentType=WindowsRuntime]|Out-Null;\
[Windows.Data.Xml.Dom.XmlDocument,Windows.Data.Xml.Dom.XmlDocument,ContentType=WindowsRuntime]|Out-Null;\
$x=[System.Text.Encoding]::UTF8.GetString([System.Convert]::FromBase64String('{xml_b64}'));\
$d=New-Object Windows.Data.Xml.Dom.XmlDocument;\
$d.LoadXml($x);\
$t=[Windows.UI.Notifications.ToastNotification]::new($d);\
$a=if(Test-Path 'HKCU:\\Software\\Classes\\AppUserModelId\\STORM.TORRENT'){{'STORM.TORRENT'}}else{{'{{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}}\\WindowsPowerShell\\v1.0\\powershell.exe'}};\
[Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($a).Show($t)"
            );

            let _ = Command::new("powershell.exe")
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-WindowStyle",
                    "Hidden",
                    "-Command",
                    &ps_script,
                ])
                .creation_flags(CREATE_NO_WINDOW_BELOW_NORMAL)
                .output();
        });
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct BackupSummary {
    pub files_count: usize,
    pub torrents_count: usize,
    pub archive_bytes: u64,
}

fn is_whitelisted_session_filename(name: &str) -> bool {
    if name.is_empty()
        || name.contains('/')
        || name.contains('\\')
        || name.contains("..")
        || name.contains(':')
        || name.contains('\0')
    {
        return false;
    }
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".json") || lower.ends_with(".torrent") || lower.ends_with(".bitv")
}

fn normalize_archive_entry_path(raw: &str) -> anyhow::Result<Option<String>> {
    if raw.contains('\\') || raw.contains(':') || raw.contains('\0') || raw.starts_with('/') {
        anyhow::bail!("Unsafe path in backup archive: {}", raw);
    }
    let segments: Vec<&str> = raw.split('/').collect();
    if segments.iter().any(|s| *s == ".." || *s == ".") {
        anyhow::bail!("Path traversal detected in backup archive: {}", raw);
    }

    // Allow optional explicit "session/" directory entry
    if raw == "session/" {
        return Ok(None);
    }

    if segments.len() == 1 {
        let file = segments[0];
        if file == "backup_manifest.json" || BACKUP_TOP_LEVEL_FILES.contains(&file) {
            return Ok(Some(file.to_string()));
        }
        anyhow::bail!("Disallowed top-level entry in backup archive: {}", raw);
    }

    if segments.len() == 2 && segments[0] == "session" {
        let fname = segments[1];
        if is_whitelisted_session_filename(fname) {
            return Ok(Some(format!("session/{}", fname)));
        }
        anyhow::bail!("Disallowed session file in backup archive: {}", raw);
    }

    anyhow::bail!("Disallowed path depth in backup archive: {}", raw);
}

fn write_file_atomic(target: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create directory {}", parent.display()))?;
    }
    let tmp_path = PathBuf::from(format!("{}.tmp", target.display()));
    {
        let mut f = File::create(&tmp_path)
            .with_context(|| format!("failed to create temp file {}", tmp_path.display()))?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    if let Err(err) = fs::rename(&tmp_path, target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(err).with_context(|| format!("failed to replace {}", target.display()));
    }
    Ok(())
}

pub fn export_full_backup(
    app_data_dir: &Path,
    archive_path: &Path,
) -> anyhow::Result<BackupSummary> {
    if let Some(parent) = archive_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .with_context(|| format!("failed to create archive parent {}", parent.display()))?;
        }
    }

    let tmp_archive = PathBuf::from(format!("{}.tmp", archive_path.display()));
    let _ = fs::remove_file(&tmp_archive);

    let export_result = (|| -> anyhow::Result<(usize, usize)> {
        let file = File::create(&tmp_archive)
            .with_context(|| format!("failed to create temp archive {}", tmp_archive.display()))?;
        let mut writer = ZipWriter::new(file);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        let manifest = serde_json::json!({
            "app": "STORM TORRENT",
            "version": env!("CARGO_PKG_VERSION"),
            "created_at": Utc::now().to_rfc3339(),
        });
        let manifest_bytes = serde_json::to_vec_pretty(&manifest)?;
        writer.start_file("backup_manifest.json", opts)?;
        writer.write_all(&manifest_bytes)?;

        let mut files_count = 0usize;
        let mut torrents_count = 0usize;

        for name in BACKUP_TOP_LEVEL_FILES {
            let src = app_data_dir.join(name);
            if src.is_file() {
                let data = fs::read(&src)
                    .with_context(|| format!("failed to read {}", src.display()))?;
                writer.start_file(*name, opts)?;
                writer.write_all(&data)?;
                files_count += 1;
            }
        }

        let session_dir = app_data_dir.join("session");
        if session_dir.is_dir() {
            let mut entries: Vec<(String, PathBuf)> = Vec::new();
            for entry in fs::read_dir(&session_dir)
                .with_context(|| format!("failed to read {}", session_dir.display()))?
            {
                let entry = entry?;
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                if let Some(fname) = path.file_name().and_then(|s| s.to_str()) {
                    if is_whitelisted_session_filename(fname) {
                        entries.push((fname.to_string(), path));
                    }
                }
            }
            entries.sort_by(|a, b| a.0.cmp(&b.0));

            for (fname, path) in entries {
                let data = fs::read(&path)
                    .with_context(|| format!("failed to read {}", path.display()))?;
                let zip_name = format!("session/{}", fname);
                writer.start_file(&zip_name, opts)?;
                writer.write_all(&data)?;
                files_count += 1;
                if fname.to_ascii_lowercase().ends_with(".torrent") {
                    torrents_count += 1;
                }
            }
        }

        let finished_file = writer.finish()?;
        finished_file.sync_all()?;
        Ok((files_count, torrents_count))
    })();

    let (files_count, torrents_count) = match export_result {
        Ok(counts) => counts,
        Err(err) => {
            let _ = fs::remove_file(&tmp_archive);
            return Err(err);
        }
    };

    if let Err(err) = fs::rename(&tmp_archive, archive_path) {
        let _ = fs::remove_file(&tmp_archive);
        return Err(err).with_context(|| {
            format!("failed to move backup archive to {}", archive_path.display())
        });
    }

    let archive_bytes = fs::metadata(archive_path)?.len();
    Ok(BackupSummary {
        files_count,
        torrents_count,
        archive_bytes,
    })
}

pub fn import_full_backup(
    app_data_dir: &Path,
    archive_path: &Path,
) -> anyhow::Result<BackupSummary> {
    let archive_bytes = fs::metadata(archive_path)
        .with_context(|| format!("backup archive not found: {}", archive_path.display()))?
        .len();

    let file = File::open(archive_path)
        .with_context(|| format!("failed to open archive {}", archive_path.display()))?;
    let mut archive = ZipArchive::new(file).context("invalid zip archive")?;

    let mut staged_files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut has_manifest = false;
    let mut torrents_count = 0usize;

    for idx in 0..archive.len() {
        let mut entry = archive.by_index(idx)?;
        let raw_name = entry.name().to_string();

        if entry.enclosed_name().is_none() {
            anyhow::bail!("Unsafe path (Zip-Slip) in backup archive: {}", raw_name);
        }

        if entry.is_dir() {
            if raw_name == "session/" {
                continue;
            }
            anyhow::bail!("Disallowed directory in backup archive: {}", raw_name);
        }

        let Some(normalized) = normalize_archive_entry_path(&raw_name)? else {
            continue;
        };

        if entry.size() > MAX_BACKUP_FILE_BYTES {
            anyhow::bail!("Backup entry exceeds size limit: {}", normalized);
        }

        let mut buf = Vec::new();
        entry
            .by_ref()
            .take(MAX_BACKUP_FILE_BYTES + 1)
            .read_to_end(&mut buf)?;
        if buf.len() as u64 > MAX_BACKUP_FILE_BYTES {
            anyhow::bail!("Backup entry exceeds unpacked size limit: {}", normalized);
        }

        if normalized == "backup_manifest.json" {
            let val: serde_json::Value = serde_json::from_slice(&buf)
                .context("corrupt backup_manifest.json in archive")?;
            if let Some(app) = val.get("app").and_then(|v| v.as_str()) {
                if app != "STORM TORRENT" {
                    anyhow::bail!("Unexpected backup manifest app: {}", app);
                }
            }
            has_manifest = true;
            continue;
        }

        if normalized.to_ascii_lowercase().ends_with(".json") {
            let _: serde_json::Value = serde_json::from_slice(&buf)
                .with_context(|| format!("corrupt JSON in backup entry {}", normalized))?;
        }

        if normalized.to_ascii_lowercase().ends_with(".torrent") {
            torrents_count += 1;
        }

        staged_files.push((normalized, buf));
    }

    if !has_manifest && staged_files.is_empty() {
        anyhow::bail!("Backup archive contains no valid STORM TORRENT files");
    }

    fs::create_dir_all(app_data_dir)
        .with_context(|| format!("failed to prepare {}", app_data_dir.display()))?;

    // Backup existing JSON files as .pre_restore_bak before overwriting
    for rel in BACKUP_PRE_BAK_JSON_FILES {
        let existing = app_data_dir.join(rel);
        if existing.is_file() {
            let bak = PathBuf::from(format!("{}.pre_restore_bak", existing.display()));
            fs::copy(&existing, &bak).with_context(|| {
                format!(
                    "failed to create pre-restore backup {}",
                    bak.display()
                )
            })?;
        }
    }

    let files_count = staged_files.len();
    for (rel, data) in staged_files {
        let target = app_data_dir.join(&rel);
        write_file_atomic(&target, &data)?;
    }

    Ok(BackupSummary {
        files_count,
        torrents_count,
        archive_bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempTestDir {
        path: PathBuf,
    }

    impl TempTestDir {
        fn new(prefix: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let dir = std::env::temp_dir().join(format!(
                "storm_wf_{}_{}_{}",
                prefix,
                std::process::id(),
                nanos
            ));
            let _ = fs::create_dir_all(&dir);
            Self { path: dir }
        }
    }

    impl Drop for TempTestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn build_toast_xml_escapes_and_includes_action_buttons() {
        let xml = build_toast_xml(
            "Download <Complete> & \"Verified\"",
            "Movie '2026' & Extras <HD>",
            Some(r"D:\Downloads\My Movie & Clips"),
            Some(r"D:\Downloads\My Movie & Clips\film (1080p).mkv"),
            "Открыть папку",
            "Открыть файл",
        );

        assert!(xml.contains("Download &lt;Complete&gt; &amp; &quot;Verified&quot;"));
        assert!(xml.contains("Movie &apos;2026&apos; &amp; Extras &lt;HD&gt;"));
        assert!(xml.contains("<actions>"));
        assert!(xml.contains(r#"content="Открыть папку""#));
        assert!(xml.contains(r#"content="Открыть файл""#));
        assert!(xml.contains("activationType=\"protocol\""));
        assert!(xml.contains("file:///D:/Downloads/My%20Movie%20&amp;%20Clips"));
        assert!(xml.contains("film%20(1080p).mkv"));
    }

    #[test]
    fn build_toast_xml_omits_actions_when_no_paths() {
        let xml = build_toast_xml("Title", "Body", None, None, "Folder", "File");
        assert!(!xml.contains("<actions>"));
        assert!(!xml.contains("<action "));
        assert!(xml.contains("<text>Title</text><text>Body</text>"));
    }

    #[test]
    fn opacity_to_alpha_maps_45_to_100_into_115_to_255() {
        assert_eq!(opacity_to_alpha(0), 115);
        assert_eq!(opacity_to_alpha(45), 115);
        assert_eq!(opacity_to_alpha(100), 255);
        assert_eq!(opacity_to_alpha(120), 255);
    }

    #[test]
    fn backup_export_and_import_round_trip_with_pre_restore_bak() {
        let src_dir = TempTestDir::new("export_src");
        let dst_dir = TempTestDir::new("import_dst");
        let arc_dir = TempTestDir::new("archive");
        let archive_path = arc_dir.path.join("storm_backup.zip");

        fs::write(src_dir.path.join("settings.json"), r#"{"theme":"storm"}"#).expect("settings");
        fs::write(src_dir.path.join("meta.json"), r#"{"torrents":{}}"#).expect("meta");
        fs::write(src_dir.path.join("stats.json"), r#"{"total_dl":1234}"#).expect("stats");
        fs::write(src_dir.path.join("rss.json"), r#"{"feeds":[]}"#).expect("rss");
        fs::write(src_dir.path.join("ignored.txt"), "should not be backed up").expect("ignored");

        let session_dir = src_dir.path.join("session");
        fs::create_dir_all(&session_dir).expect("session dir");
        fs::write(session_dir.join("session.json"), r#"{"version":1}"#).expect("session.json");
        fs::write(session_dir.join("abc123.torrent"), b"d4:infod4:name4:teste").expect("torrent");
        fs::write(session_dir.join("abc123.bitv"), b"\xFF\x00\xAA").expect("bitv");

        let exported = export_full_backup(&src_dir.path, &archive_path).expect("export");
        assert_eq!(exported.files_count, 7);
        assert_eq!(exported.torrents_count, 1);
        assert!(exported.archive_bytes > 0);
        assert!(archive_path.is_file());

        // Pre-populate destination to verify .pre_restore_bak creation
        fs::write(dst_dir.path.join("settings.json"), r#"{"theme":"old"}"#).expect("old settings");
        let dst_session = dst_dir.path.join("session");
        fs::create_dir_all(&dst_session).expect("dst session");
        fs::write(dst_session.join("session.json"), r#"{"version":0}"#).expect("old session");

        let imported = import_full_backup(&dst_dir.path, &archive_path).expect("import");
        assert_eq!(imported.files_count, 7);
        assert_eq!(imported.torrents_count, 1);

        assert_eq!(
            fs::read_to_string(dst_dir.path.join("settings.json")).expect("restored settings"),
            r#"{"theme":"storm"}"#
        );
        assert_eq!(
            fs::read_to_string(dst_dir.path.join("settings.json.pre_restore_bak")).expect("bak"),
            r#"{"theme":"old"}"#
        );
        assert_eq!(
            fs::read_to_string(dst_session.join("session.json.pre_restore_bak"))
                .expect("session bak"),
            r#"{"version":0}"#
        );
        assert_eq!(
            fs::read(dst_session.join("abc123.torrent")).expect("restored torrent"),
            b"d4:infod4:name4:teste"
        );
        assert!(!dst_dir.path.join("ignored.txt").exists());
    }

    #[test]
    fn import_rejects_zip_slip_and_disallowed_files() {
        let dst_dir = TempTestDir::new("zip_slip_dst");
        let arc_dir = TempTestDir::new("zip_slip_arc");

        // 1. Zip-Slip path traversal
        let slip_zip = arc_dir.path.join("slip.zip");
        {
            let f = File::create(&slip_zip).expect("create slip zip");
            let mut w = ZipWriter::new(f);
            let opts = SimpleFileOptions::default();
            w.start_file("../evil.txt", opts).expect("start file");
            w.write_all(b"pwn").expect("write");
            w.finish().expect("finish");
        }
        let err = import_full_backup(&dst_dir.path, &slip_zip).expect_err("must reject zip-slip");
        assert!(err.to_string().contains("Unsafe path"));

        // 2. Disallowed arbitrary top-level file
        let bad_zip = arc_dir.path.join("disallowed.zip");
        {
            let f = File::create(&bad_zip).expect("create bad zip");
            let mut w = ZipWriter::new(f);
            let opts = SimpleFileOptions::default();
            w.start_file("settings.json", opts).expect("start settings");
            w.write_all(br#"{"theme":"day"}"#).expect("write");
            w.start_file("payload.exe", opts).expect("start exe");
            w.write_all(b"MZ").expect("write");
            w.finish().expect("finish");
        }
        let err2 =
            import_full_backup(&dst_dir.path, &bad_zip).expect_err("must reject non-whitelisted");
        assert!(err2.to_string().contains("Disallowed"));
        // Verify atomic pre-validation prevented settings.json from being written!
        assert!(!dst_dir.path.join("settings.json").exists());
    }
}
