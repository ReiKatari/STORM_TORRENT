use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;
use std::sync::{Arc, Mutex};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, GetMonitorInfoW,
    InvalidateRect, LineTo, MonitorFromPoint, MoveToEx, SelectObject, SetBkMode, SetTextColor,
    CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DT_LEFT,
    DT_RIGHT, DT_RTLREADING, DT_SINGLELINE, DT_VCENTER, FF_SWISS, FW_BOLD, FW_NORMAL, HFONT,
    MONITORINFO,
    MONITOR_DEFAULTTONEAREST, OUT_DEFAULT_PRECIS, PAINTSTRUCT, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetCursorPos,
    GetMessageW, GetWindowLongPtrW, LoadCursorW, LoadIconW, LoadImageW, PostMessageW,
    PostQuitMessage, RegisterClassW, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, TranslateMessage, CW_USEDEFAULT, GWLP_USERDATA, HICON, HWND_TOPMOST, IDC_ARROW,
    IDI_APPLICATION, IMAGE_ICON, LR_DEFAULTSIZE, LR_LOADFROMFILE, LR_SHARED, MSG, SWP_NOACTIVATE,
    SWP_SHOWWINDOW, SW_HIDE, SW_SHOW, WA_INACTIVE, WM_ACTIVATE, WM_APP, WM_CONTEXTMENU, WM_DESTROY,
    WM_ENDSESSION, WM_ERASEBKGND, WM_KEYDOWN, WM_KILLFOCUS, WM_LBUTTONDBLCLK, WM_LBUTTONUP,
    WM_MOUSEMOVE, WM_PAINT, WM_QUERYENDSESSION, WM_RBUTTONUP, WNDCLASSW, WS_CLIPSIBLINGS,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::models::{theme_tray_colors, TrayThemeColors};

const WM_TRAY_ICON: u32 = WM_APP + 42;
const WM_UPDATE_TOOLTIP: u32 = WM_APP + 43;
const WM_EXIT_TRAY_THREAD: u32 = WM_APP + 44;
const WM_REFRESH_MENU: u32 = WM_APP + 45;
const WM_MOUSELEAVE: u32 = 0x02A3;

const TME_LEAVE: u32 = 0x0000_0002;
const VK_ESCAPE: u16 = 0x001B;

#[repr(C)]
#[allow(non_snake_case)]
struct TRACKMOUSEEVENT {
    cbSize: u32,
    dwFlags: u32,
    hwndTrack: HWND,
    dwHoverTime: u32,
}

#[link(name = "user32")]
extern "system" {
    fn TrackMouseEvent(lp_event_track: *mut TRACKMOUSEEVENT) -> i32;
}

const CMD_OPEN: usize = 1001;
const CMD_ADD_TORRENT: usize = 1002;
const CMD_PAUSE_ALL: usize = 1003;
const CMD_RESUME_ALL: usize = 1004;
const CMD_TOGGLE_ALT_SPEED: usize = 1005;
const CMD_EXIT: usize = 1006;

const MENU_WIDTH: i32 = 284;
const ITEM_HEIGHT: i32 = 34;
const SEP_HEIGHT: i32 = 9;
const PAD_V: i32 = 5;
const MENU_HEIGHT: i32 = PAD_V * 2 + ITEM_HEIGHT * 6 + SEP_HEIGHT;

const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
const DWMWA_BORDER_COLOR: u32 = 34;
const DWMWCP_DONOTROUND: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    ShowWindow,
    AddTorrent,
    PauseAll,
    ResumeAll,
    ToggleAltSpeed,
    SystemShutdown,
    Exit,
}

#[derive(Clone)]
struct TraySharedState {
    colors: TrayThemeColors,
    language: String,
    tooltip: String,
    alt_speed_active: bool,
}

pub struct TrayHandle {
    hwnd: isize,
    shared: Arc<Mutex<TraySharedState>>,
    destroyed: std::sync::atomic::AtomicBool,
    done_rx: Mutex<Option<std::sync::mpsc::Receiver<()>>>,
    join_handle: Mutex<Option<std::thread::JoinHandle<()>>>,
}

struct ThreadExitSignal(std::sync::mpsc::SyncSender<()>);

impl Drop for ThreadExitSignal {
    fn drop(&mut self) {
        let _ = self.0.try_send(());
    }
}

impl TrayHandle {
    #[allow(dead_code)]
    pub fn is_active(&self) -> bool {
        self.hwnd != 0
    }

    pub fn update_theme(&self, theme: &str, accent: &str) {
        if let Ok(mut s) = self.shared.lock() {
            s.colors = theme_tray_colors(theme, accent);
        }
        if self.hwnd != 0 {
            unsafe {
                PostMessageW(self.hwnd as HWND, WM_REFRESH_MENU, 0, 0);
            }
        }
    }

    pub fn update_language(&self, lang: &str) {
        let resolved = crate::storage::resolve_effective_language(lang);
        if let Ok(mut s) = self.shared.lock() {
            s.language = resolved;
        }
        if self.hwnd != 0 {
            unsafe {
                PostMessageW(self.hwnd as HWND, WM_REFRESH_MENU, 0, 0);
            }
        }
    }

    pub fn update_tooltip(&self, text: &str) {
        if let Ok(mut s) = self.shared.lock() {
            s.tooltip = text.to_string();
        }
        if self.hwnd != 0 {
            unsafe {
                PostMessageW(self.hwnd as HWND, WM_UPDATE_TOOLTIP, 0, 0);
            }
        }
    }

    pub fn update_alt_speed_active(&self, active: bool) {
        if let Ok(mut s) = self.shared.lock() {
            s.alt_speed_active = active;
        }
        if self.hwnd != 0 {
            unsafe {
                PostMessageW(self.hwnd as HWND, WM_REFRESH_MENU, 0, 0);
            }
        }
    }

    pub fn destroy(&self) {
        if self.destroyed.swap(true, std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        if self.hwnd != 0 {
            unsafe {
                PostMessageW(self.hwnd as HWND, WM_EXIT_TRAY_THREAD, 0, 0);
            }
        }
        let is_self_thread = self
            .join_handle
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|h| h.thread().id() == std::thread::current().id()))
            .unwrap_or(false);
        if is_self_thread {
            return;
        }
        let rx_opt = self.done_rx.lock().ok().and_then(|mut g| g.take());
        let exited_in_time = match rx_opt {
            Some(rx) => match rx.recv_timeout(std::time::Duration::from_millis(500)) {
                Ok(()) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => true,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => false,
            },
            None => false,
        };
        if exited_in_time {
            if let Some(jh) = self.join_handle.lock().ok().and_then(|mut g| g.take()) {
                let _ = jh.join();
            }
        }
    }
}

struct ThreadCtx {
    on_action: Box<dyn Fn(TrayAction) + Send + Sync>,
    shared: Arc<Mutex<TraySharedState>>,
    nid: NOTIFYICONDATAW,
    menu_hwnd: HWND,
    hovered_idx: i32,
    tracking_mouse: bool,
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn menu_labels(
    lang: &str,
    alt_active: bool,
) -> (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
) {
    let resolved = crate::storage::resolve_effective_language(lang);
    match resolved.as_str() {
        "ru" => (
            "Открыть STORM TORRENT",
            "Добавить торрент",
            "Приостановить все",
            "Возобновить все",
            if alt_active {
                "Альтернативные лимиты [ВКЛ]"
            } else {
                "Альтернативные лимиты [ВЫКЛ]"
            },
            "Выход",
        ),
        "be" => (
            "Адкрыць STORM TORRENT",
            "Дадаць торэнт",
            "Прыпыніць усе",
            "Аднавіць усе",
            if alt_active {
                "Альтэрнатыўныя ліміты [УКЛ]"
            } else {
                "Альтэрнатыўныя ліміты [ВЫКЛ]"
            },
            "Выхад",
        ),
        "uk" => (
            "Відкрити STORM TORRENT",
            "Додати торент",
            "Призупинити всі",
            "Відновити всі",
            if alt_active {
                "Альтернативні ліміти [УВІМК]"
            } else {
                "Альтернативні ліміти [ВИМК]"
            },
            "Вихід",
        ),
        "de" => (
            "STORM TORRENT öffnen",
            "Torrent hinzufügen",
            "Alle pausieren",
            "Alle fortsetzen",
            if alt_active {
                "Alternative Limits [EIN]"
            } else {
                "Alternative Limits [AUS]"
            },
            "Beenden",
        ),
        "fr" => (
            "Ouvrir STORM TORRENT",
            "Ajouter un torrent",
            "Tout mettre en pause",
            "Tout reprendre",
            if alt_active {
                "Limites alternatives [ON]"
            } else {
                "Limites alternatives [OFF]"
            },
            "Quitter",
        ),
        "es" => (
            "Abrir STORM TORRENT",
            "Añadir torrent",
            "Pausar todo",
            "Reanudar todo",
            if alt_active {
                "Límites alternativos [ON]"
            } else {
                "Límites alternativos [OFF]"
            },
            "Salir",
        ),
        "it" => (
            "Apri STORM TORRENT",
            "Aggiungi torrent",
            "Sospendi tutto",
            "Riprendi tutto",
            if alt_active {
                "Limiti alternativi [ON]"
            } else {
                "Limiti alternativi [OFF]"
            },
            "Esci",
        ),
        "pt" | "pt-BR" => (
            "Abrir STORM TORRENT",
            "Adicionar torrent",
            "Pausar tudo",
            "Retomar tudo",
            if alt_active {
                "Limites alternativos [ON]"
            } else {
                "Limites alternativos [OFF]"
            },
            "Sair",
        ),
        "vi" => (
            "Mở STORM TORRENT",
            "Thêm torrent",
            "Tạm dừng tất cả",
            "Tiếp tục tất cả",
            if alt_active {
                "Giới hạn thay thế [BẬT]"
            } else {
                "Giới hạn thay thế [TẮT]"
            },
            "Thoát",
        ),
        "ar" => (
            "فتح STORM TORRENT",
            "إضافة تورنت",
            "إيقاف الكل مؤقتا",
            "استئناف الكل",
            if alt_active {
                "الحدود البديلة [تشغيل]"
            } else {
                "الحدود البديلة [إيقاف]"
            },
            "خروج",
        ),
        "ur" => (
            "STORM TORRENT کھولیں",
            "ٹورنٹ شامل کریں",
            "سب روکیں",
            "سب جاری رکھیں",
            if alt_active {
                "متبادل حدیں [آن]"
            } else {
                "متبادل حدیں [آف]"
            },
            "بند کریں",
        ),
        "hi" => (
            "STORM TORRENT खोलें",
            "टोरेंट जोड़ें",
            "सभी रोकें",
            "सभी फिर शुरू करें",
            if alt_active {
                "वैकल्पिक गति सीमा [चालू]"
            } else {
                "वैकल्पिक गति सीमा [बंद]"
            },
            "बाहर निकलें",
        ),
        "bn" => (
            "STORM TORRENT খুলুন",
            "টরেন্ট যোগ করুন",
            "সব বিরতি দিন",
            "সব পুনরায় শুরু করুন",
            if alt_active {
                "বিকল্প সীমা [চালু]"
            } else {
                "বিকল্প সীমা [বন্ধ]"
            },
            "প্রস্থান",
        ),
        "ja" => (
            "STORM TORRENT を開く",
            "トレントを追加",
            "すべて一時停止",
            "すべて再開",
            if alt_active {
                "代替速度制限 [ON]"
            } else {
                "代替速度制限 [OFF]"
            },
            "終了",
        ),
        "zh" => (
            "打开 STORM TORRENT",
            "添加种子",
            "全部暂停",
            "全部恢复",
            if alt_active {
                "备用速度限制 [开]"
            } else {
                "备用速度限制 [关]"
            },
            "退出",
        ),
        _ => (
            "Open STORM TORRENT",
            "Add Torrent",
            "Pause All",
            "Resume All",
            if alt_active {
                "Alternative Speed Limits [ON]"
            } else {
                "Alternative Speed Limits [OFF]"
            },
            "Exit",
        ),
    }
}

#[derive(Clone, Copy)]
struct MenuRow {
    top: i32,
    bottom: i32,
    cmd: Option<usize>,
}

fn menu_rows() -> [MenuRow; 7] {
    let y0 = PAD_V;
    let y1 = y0 + ITEM_HEIGHT;
    let y2 = y1 + ITEM_HEIGHT;
    let y3 = y2 + ITEM_HEIGHT;
    let y4 = y3 + ITEM_HEIGHT;
    let y5 = y4 + ITEM_HEIGHT;
    let y6 = y5 + SEP_HEIGHT;
    let y7 = y6 + ITEM_HEIGHT;
    [
        MenuRow {
            top: y0,
            bottom: y1,
            cmd: Some(CMD_OPEN),
        },
        MenuRow {
            top: y1,
            bottom: y2,
            cmd: Some(CMD_ADD_TORRENT),
        },
        MenuRow {
            top: y2,
            bottom: y3,
            cmd: Some(CMD_PAUSE_ALL),
        },
        MenuRow {
            top: y3,
            bottom: y4,
            cmd: Some(CMD_RESUME_ALL),
        },
        MenuRow {
            top: y4,
            bottom: y5,
            cmd: Some(CMD_TOGGLE_ALT_SPEED),
        },
        MenuRow {
            top: y5,
            bottom: y6,
            cmd: None,
        },
        MenuRow {
            top: y6,
            bottom: y7,
            cmd: Some(CMD_EXIT),
        },
    ]
}

fn hit_test_row(y: i32) -> i32 {
    for (i, row) in menu_rows().iter().enumerate() {
        if row.cmd.is_some() && y >= row.top && y < row.bottom {
            return i as i32;
        }
    }
    -1
}

unsafe fn load_tray_icon(hinstance: windows_sys::Win32::Foundation::HINSTANCE) -> HICON {
    let mut hicon = LoadImageW(
        hinstance,
        1usize as *const u16,
        IMAGE_ICON,
        0,
        0,
        LR_DEFAULTSIZE | LR_SHARED,
    ) as HICON;

    if hicon.is_null() {
        let mut candidates = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("assets").join("AppIcon.ico"));
                candidates.push(dir.join("AppIcon.ico"));
            }
        }
        candidates.push(std::path::PathBuf::from("assets/AppIcon.ico"));
        for path in candidates {
            if path.is_file() {
                if let Some(s) = path.to_str() {
                    let wide = to_wide(s);
                    let loaded = LoadImageW(
                        ptr::null_mut(),
                        wide.as_ptr(),
                        IMAGE_ICON,
                        0,
                        0,
                        LR_LOADFROMFILE | LR_DEFAULTSIZE,
                    ) as HICON;
                    if !loaded.is_null() {
                        hicon = loaded;
                        break;
                    }
                }
            }
        }
    }

    if hicon.is_null() {
        hicon = LoadIconW(ptr::null_mut(), IDI_APPLICATION);
    }

    hicon
}

pub fn spawn_tray<F: Fn(TrayAction) + Send + Sync + 'static>(
    initial_lang: &str,
    initial_theme: &str,
    initial_accent: &str,
    on_action: F,
) -> TrayHandle {
    let shared = Arc::new(Mutex::new(TraySharedState {
        colors: theme_tray_colors(initial_theme, initial_accent),
        language: crate::storage::resolve_effective_language(initial_lang),
        tooltip: "STORM TORRENT".to_string(),
        alt_speed_active: false,
    }));
    let shared_clone = Arc::clone(&shared);
    let (tx, rx) = std::sync::mpsc::sync_channel::<isize>(1);
    let (done_tx, done_rx) = std::sync::mpsc::sync_channel::<()>(1);

    let spawn_res = std::thread::Builder::new()
        .name("storm-torrent-tray".to_string())
        .spawn(move || unsafe {
            let _exit_signal = ThreadExitSignal(done_tx);
            let hinstance = GetModuleHandleW(ptr::null());
            let class_name = to_wide("StormTorrentTrayClass");
            let menu_class_name = to_wide("StormTorrentMenuClass");

            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(tray_wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: ptr::null_mut(),
                hCursor: ptr::null_mut(),
                hbrBackground: ptr::null_mut(),
                lpszMenuName: ptr::null(),
                lpszClassName: class_name.as_ptr(),
            };
            RegisterClassW(&wc);

            let menu_wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(menu_wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: ptr::null_mut(),
                hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
                hbrBackground: ptr::null_mut(),
                lpszMenuName: ptr::null(),
                lpszClassName: menu_class_name.as_ptr(),
            };
            RegisterClassW(&menu_wc);

            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                to_wide("STORM TORRENT").as_ptr(),
                0,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                0,
                0,
                ptr::null_mut(),
                ptr::null_mut(),
                hinstance,
                ptr::null_mut(),
            );

            let menu_hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                menu_class_name.as_ptr(),
                to_wide("STORM TORRENT").as_ptr(),
                WS_POPUP | WS_CLIPSIBLINGS,
                0,
                0,
                MENU_WIDTH,
                MENU_HEIGHT,
                hwnd,
                ptr::null_mut(),
                hinstance,
                ptr::null_mut(),
            );

            let hicon = load_tray_icon(hinstance);

            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = hwnd;
            nid.uID = 1;
            nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            nid.uCallbackMessage = WM_TRAY_ICON;
            nid.hIcon = hicon;
            write_tip(&mut nid, "STORM TORRENT");

            let ctx = Box::new(ThreadCtx {
                on_action: Box::new(on_action),
                shared: shared_clone,
                nid,
                menu_hwnd,
                hovered_idx: -1,
                tracking_mouse: false,
            });
            let ctx_ptr = Box::into_raw(ctx);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, ctx_ptr as isize);
            SetWindowLongPtrW(menu_hwnd, GWLP_USERDATA, ctx_ptr as isize);

            Shell_NotifyIconW(NIM_ADD, &(*ctx_ptr).nid);
            let _ = tx.send(hwnd as isize);

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let _ = Box::from_raw(ctx_ptr);
        });

    let (hwnd, join_handle) = match spawn_res {
        Ok(jh) => (rx.recv().unwrap_or(0), Some(jh)),
        Err(err) => {
            eprintln!("STORM TORRENT: failed to spawn tray thread: {err}");
            (0, None)
        }
    };
    TrayHandle {
        hwnd,
        shared,
        destroyed: std::sync::atomic::AtomicBool::new(false),
        done_rx: Mutex::new(join_handle.as_ref().map(|_| done_rx)),
        join_handle: Mutex::new(join_handle),
    }
}

fn write_tip(nid: &mut NOTIFYICONDATAW, text: &str) {
    nid.szTip.fill(0);
    let wide: Vec<u16> = text.encode_utf16().take(127).collect();
    for (i, ch) in wide.iter().enumerate() {
        nid.szTip[i] = *ch;
    }
}

unsafe fn show_custom_popup_menu(ctx: &mut ThreadCtx) {
    let mut pt: POINT = std::mem::zeroed();
    GetCursorPos(&mut pt);

    let hmon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
    let mut mi: MONITORINFO = std::mem::zeroed();
    mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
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

    let mut x = pt.x;
    let mut y = pt.y - MENU_HEIGHT;
    if x + MENU_WIDTH > work_right {
        x = (work_right - MENU_WIDTH).max(work_left);
    }
    if x < work_left {
        x = work_left;
    }
    if y < work_top {
        y = pt.y;
    }
    if y + MENU_HEIGHT > work_bottom {
        y = (work_bottom - MENU_HEIGHT).max(work_top);
    }

    let colors = ctx
        .shared
        .lock()
        .map(|s| s.colors)
        .unwrap_or_else(|_| theme_tray_colors("midnight", "#8B5CF6"));

    // Eliminate any Windows 11 white non-client DWM frame
    let corner_pref = DWMWCP_DONOTROUND;
    let _ = DwmSetWindowAttribute(
        ctx.menu_hwnd,
        DWMWA_WINDOW_CORNER_PREFERENCE,
        &corner_pref as *const u32 as *const _,
        std::mem::size_of::<u32>() as u32,
    );
    let border_col = colors.border;
    let _ = DwmSetWindowAttribute(
        ctx.menu_hwnd,
        DWMWA_BORDER_COLOR,
        &border_col as *const u32 as *const _,
        std::mem::size_of::<u32>() as u32,
    );

    ctx.hovered_idx = -1;
    ctx.tracking_mouse = false;

    SetWindowPos(
        ctx.menu_hwnd,
        HWND_TOPMOST,
        x,
        y,
        MENU_WIDTH,
        MENU_HEIGHT,
        SWP_SHOWWINDOW | SWP_NOACTIVATE,
    );
    ShowWindow(ctx.menu_hwnd, SW_SHOW);
    SetForegroundWindow(ctx.menu_hwnd);
    InvalidateRect(ctx.menu_hwnd, ptr::null(), 0);
}

unsafe fn dispatch_menu_cmd(ctx: &ThreadCtx, cmd: usize) {
    let action = match cmd {
        CMD_OPEN => Some(TrayAction::ShowWindow),
        CMD_ADD_TORRENT => Some(TrayAction::AddTorrent),
        CMD_PAUSE_ALL => Some(TrayAction::PauseAll),
        CMD_RESUME_ALL => Some(TrayAction::ResumeAll),
        CMD_TOGGLE_ALT_SPEED => Some(TrayAction::ToggleAltSpeed),
        CMD_EXIT => Some(TrayAction::Exit),
        _ => None,
    };
    if let Some(act) = action {
        (ctx.on_action)(act);
    }
}

unsafe extern "system" fn menu_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ctx_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ThreadCtx;

    match msg {
        WM_ERASEBKGND => 1,
        WM_ACTIVATE => {
            if (wparam & 0xFFFF) as u32 == WA_INACTIVE {
                ShowWindow(hwnd, SW_HIDE);
            }
            0
        }
        WM_KILLFOCUS => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        WM_KEYDOWN => {
            if wparam as u16 == VK_ESCAPE {
                ShowWindow(hwnd, SW_HIDE);
            }
            0
        }
        WM_MOUSEMOVE => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
                if !ctx.tracking_mouse {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    TrackMouseEvent(&mut tme);
                    ctx.tracking_mouse = true;
                }
                let y = ((lparam as usize) >> 16) as i16 as i32;
                let idx = hit_test_row(y);
                if idx != ctx.hovered_idx {
                    ctx.hovered_idx = idx;
                    InvalidateRect(hwnd, ptr::null(), 0);
                }
            }
            0
        }
        WM_MOUSELEAVE => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
                ctx.tracking_mouse = false;
                if ctx.hovered_idx != -1 {
                    ctx.hovered_idx = -1;
                    InvalidateRect(hwnd, ptr::null(), 0);
                }
            }
            0
        }
        WM_LBUTTONUP => {
            ShowWindow(hwnd, SW_HIDE);
            if !ctx_ptr.is_null() {
                let ctx = &*ctx_ptr;
                let y = ((lparam as usize) >> 16) as i16 as i32;
                let idx = hit_test_row(y);
                if idx >= 0 {
                    if let Some(cmd) = menu_rows()[idx as usize].cmd {
                        dispatch_menu_cmd(ctx, cmd);
                    }
                }
            }
            0
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !ctx_ptr.is_null() && !hdc.is_null() {
                let ctx = &*ctx_ptr;
                let (colors, lang, alt_active) = ctx
                    .shared
                    .lock()
                    .map(|s| (s.colors, s.language.clone(), s.alt_speed_active))
                    .unwrap_or_else(|_| {
                        (
                            theme_tray_colors("midnight", "#8B5CF6"),
                            "en".to_string(),
                            false,
                        )
                    });
                let (lbl_open, lbl_add, lbl_pause, lbl_resume, lbl_alt, lbl_exit) =
                    menu_labels(&lang, alt_active);

                let mut client_rc: RECT = std::mem::zeroed();
                GetClientRect(hwnd, &mut client_rc);
                let w = client_rc.right - client_rc.left;
                let h = client_rc.bottom - client_rc.top;

                let mem_dc = CreateCompatibleDC(hdc);
                let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
                let old_bmp = SelectObject(mem_dc, mem_bmp);

                let bg_brush = CreateSolidBrush(colors.bg);
                FillRect(mem_dc, &client_rc, bg_brush);
                DeleteObject(bg_brush);

                // Crisp 1px outer accent border (zero white lines)
                let border_pen = CreatePen(PS_SOLID as i32, 1, colors.border);
                let old_pen = SelectObject(mem_dc, border_pen);
                MoveToEx(mem_dc, 0, 0, ptr::null_mut());
                LineTo(mem_dc, w - 1, 0);
                LineTo(mem_dc, w - 1, h - 1);
                LineTo(mem_dc, 0, h - 1);
                LineTo(mem_dc, 0, 0);
                SelectObject(mem_dc, old_pen);
                DeleteObject(border_pen);

                let font_name = to_wide("Segoe UI");
                let font_bold: HFONT = CreateFontW(
                    -13,
                    0,
                    0,
                    0,
                    FW_BOLD as i32,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET as u32,
                    OUT_DEFAULT_PRECIS as u32,
                    CLIP_DEFAULT_PRECIS as u32,
                    CLEARTYPE_QUALITY as u32,
                    (DEFAULT_PITCH | FF_SWISS) as u32,
                    font_name.as_ptr(),
                );
                let font_norm: HFONT = CreateFontW(
                    -13,
                    0,
                    0,
                    0,
                    FW_NORMAL as i32,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET as u32,
                    OUT_DEFAULT_PRECIS as u32,
                    CLIP_DEFAULT_PRECIS as u32,
                    CLEARTYPE_QUALITY as u32,
                    (DEFAULT_PITCH | FF_SWISS) as u32,
                    font_name.as_ptr(),
                );

                SetBkMode(mem_dc, TRANSPARENT as i32);
                SetTextColor(mem_dc, colors.text);

                let rows = menu_rows();
                for (i, row) in rows.iter().enumerate() {
                    if let Some(cmd) = row.cmd {
                        let selected = ctx.hovered_idx == i as i32;
                        if selected {
                            let hover_rc = RECT {
                                left: 4,
                                top: row.top + 1,
                                right: w - 4,
                                bottom: row.bottom - 1,
                            };
                            let hbrush = CreateSolidBrush(colors.hover);
                            FillRect(mem_dc, &hover_rc, hbrush);
                            DeleteObject(hbrush);

                            let is_rtl = matches!(lang.as_str(), "ar" | "ur");
                            let bar_rc = if is_rtl {
                                RECT {
                                    left: w - 7,
                                    top: row.top + 6,
                                    right: w - 4,
                                    bottom: row.bottom - 6,
                                }
                            } else {
                                RECT {
                                    left: 4,
                                    top: row.top + 6,
                                    right: 7,
                                    bottom: row.bottom - 6,
                                }
                            };
                            let bbrush = CreateSolidBrush(colors.border);
                            FillRect(mem_dc, &bar_rc, bbrush);
                            DeleteObject(bbrush);
                        }

                        let text = match cmd {
                            CMD_OPEN => lbl_open,
                            CMD_ADD_TORRENT => lbl_add,
                            CMD_PAUSE_ALL => lbl_pause,
                            CMD_RESUME_ALL => lbl_resume,
                            CMD_TOGGLE_ALT_SPEED => lbl_alt,
                            CMD_EXIT => lbl_exit,
                            _ => "",
                        };

                        let old_font =
                            SelectObject(mem_dc, if cmd == CMD_OPEN { font_bold } else { font_norm });
                        let is_rtl = matches!(lang.as_str(), "ar" | "ur");
                        let mut text_rc = if is_rtl {
                            RECT {
                                left: 12,
                                top: row.top,
                                right: w - 16,
                                bottom: row.bottom,
                            }
                        } else {
                            RECT {
                                left: 16,
                                top: row.top,
                                right: w - 12,
                                bottom: row.bottom,
                            }
                        };
                        let mut wide_text = to_wide(text);
                        let char_len = (wide_text.len().saturating_sub(1)) as i32;
                        let dt_flags = if is_rtl {
                            DT_RIGHT | DT_RTLREADING | DT_VCENTER | DT_SINGLELINE
                        } else {
                            DT_LEFT | DT_VCENTER | DT_SINGLELINE
                        };
                        DrawTextW(
                            mem_dc,
                            wide_text.as_mut_ptr(),
                            char_len,
                            &mut text_rc,
                            dt_flags,
                        );
                        SelectObject(mem_dc, old_font);
                    } else {
                        let sep_pen = CreatePen(PS_SOLID as i32, 1, colors.muted);
                        let old_sp = SelectObject(mem_dc, sep_pen);
                        let mid_y = (row.top + row.bottom) / 2;
                        MoveToEx(mem_dc, 12, mid_y, ptr::null_mut());
                        LineTo(mem_dc, w - 12, mid_y);
                        SelectObject(mem_dc, old_sp);
                        DeleteObject(sep_pen);
                    }
                }

                DeleteObject(font_bold);
                DeleteObject(font_norm);

                BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
                SelectObject(mem_dc, old_bmp);
                DeleteObject(mem_bmp);
                DeleteDC(mem_dc);
            }
            EndPaint(hwnd, &ps);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn tray_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ctx_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ThreadCtx;

    match msg {
        WM_TRAY_ICON => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
                let event = lparam as u32;
                if event == WM_LBUTTONUP || event == WM_LBUTTONDBLCLK {
                    ShowWindow(ctx.menu_hwnd, SW_HIDE);
                    (ctx.on_action)(TrayAction::ShowWindow);
                } else if event == WM_RBUTTONUP || event == WM_CONTEXTMENU {
                    show_custom_popup_menu(ctx);
                }
            }
            0
        }
        WM_UPDATE_TOOLTIP => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
                let tip = ctx
                    .shared
                    .lock()
                    .map(|s| s.tooltip.clone())
                    .unwrap_or_else(|_| "STORM TORRENT".to_string());
                write_tip(&mut ctx.nid, &tip);
                Shell_NotifyIconW(NIM_MODIFY, &ctx.nid);
            }
            0
        }
        WM_REFRESH_MENU => {
            if !ctx_ptr.is_null() {
                let ctx = &*ctx_ptr;
                if let Ok(s) = ctx.shared.lock() {
                    let border_col = s.colors.border;
                    let _ = DwmSetWindowAttribute(
                        ctx.menu_hwnd,
                        DWMWA_BORDER_COLOR,
                        &border_col as *const u32 as *const _,
                        std::mem::size_of::<u32>() as u32,
                    );
                }
                InvalidateRect(ctx.menu_hwnd, ptr::null(), 0);
            }
            0
        }
        WM_QUERYENDSESSION => {
            // Return TRUE (1) immediately so Windows reboot/logoff is never blocked.
            1
        }
        WM_ENDSESSION => {
            if wparam != 0 && !ctx_ptr.is_null() {
                let ctx = &*ctx_ptr;
                Shell_NotifyIconW(NIM_DELETE, &ctx.nid);
                (ctx.on_action)(TrayAction::SystemShutdown);
            }
            0
        }
        WM_EXIT_TRAY_THREAD => {
            if !ctx_ptr.is_null() {
                let ctx = &*ctx_ptr;
                Shell_NotifyIconW(NIM_DELETE, &ctx.nid);
                DestroyWindow(ctx.menu_hwnd);
            }
            DestroyWindow(hwnd);
            PostQuitMessage(0);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has_disallowed_glyph(s: &str) -> bool {
        s.chars().any(|c| {
            matches!(c, '\u{2012}'..='\u{2015}')
                || ('\u{1F300}'..='\u{1FAFF}').contains(&c)
                || ('\u{2600}'..='\u{27BF}').contains(&c)
        })
    }

    #[test]
    fn tray_labels_cover_all_16_languages_without_emoji_or_dashes() {
        let langs = [
            "de", "en", "es", "fr", "it", "pt-BR", "pt", "vi", "be", "ru", "uk", "ur", "ar", "hi",
            "bn", "ja", "zh", "ko",
        ];
        for lang in langs {
            for alt in [false, true] {
                let (open, add, pause, resume, alt_lbl, exit) = menu_labels(lang, alt);
                for lbl in [open, add, pause, resume, alt_lbl, exit] {
                    assert!(!lbl.trim().is_empty(), "empty label for {lang}");
                    assert!(!has_disallowed_glyph(lbl), "disallowed glyph in {lang}: {lbl}");
                }
            }
        }
    }
}
