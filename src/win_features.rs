use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use anyhow::Context;
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use chrono::Utc;
use url::Url;
use windows_sys::Win32::Foundation::{
    ERROR_CLASS_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, GetMonitorInfoW,
    InvalidateRect, LineTo, MonitorFromRect, MoveToEx, Polygon, Polyline, RedrawWindow, RoundRect,
    ScreenToClient, SelectObject, SetBkMode, SetTextColor, UpdateWindow, CLEARTYPE_QUALITY,
    CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT,
    DT_RIGHT, DT_SINGLELINE, DT_VCENTER, FF_SWISS, FW_BOLD, FW_NORMAL, HFONT, MONITORINFO,
    MONITOR_DEFAULTTONEAREST, OUT_DEFAULT_PRECIS, PAINTSTRUCT, PS_SOLID, RDW_FRAME, RDW_INVALIDATE,
    RDW_UPDATENOW, SRCCOPY, TRANSPARENT,
};
use windows_sys::Win32::Storage::FileSystem::{
    MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{GetDpiForSystem, GetDpiForWindow};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, GetClientRect, GetCursorPos, GetMessageW, GetWindowLongPtrW, GetWindowRect,
    LoadCursorW, PostMessageW, PostQuitMessage, RegisterClassW, SendMessageW, SetForegroundWindow,
    SetLayeredWindowAttributes, SetWindowLongPtrW, SetWindowPos, ShowWindow, TrackPopupMenu,
    TranslateMessage, CS_DBLCLKS, GWLP_USERDATA, HTCLIENT, HTCAPTION, HWND_NOTOPMOST,
    HWND_TOPMOST, IDC_ARROW, LWA_ALPHA, MF_CHECKED, MF_POPUP, MF_SEPARATOR, MF_STRING,
    MF_UNCHECKED, MSG, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SWP_SHOWWINDOW, SW_HIDE, SW_SHOWNOACTIVATE, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    WM_APP, WM_CONTEXTMENU, WM_DESTROY, WM_DPICHANGED, WM_ERASEBKGND, WM_EXITSIZEMOVE,
    WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_NCHITTEST,
    WM_NCLBUTTONDBLCLK, WM_NCLBUTTONDOWN, WM_NCRBUTTONUP, WM_NULL, WM_PAINT, WM_RBUTTONUP,
    WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::models::{theme_tray_colors, TrayThemeColors};

const WIDGET_COMPACT_WIDTH: i32 = 248;
const WIDGET_COMPACT_HEIGHT: i32 = 60;
const WIDGET_STANDARD_WIDTH: i32 = 304;
const WIDGET_STANDARD_HEIGHT: i32 = 104;
const WIDGET_EXPANDED_WIDTH: i32 = 352;
const WIDGET_EXPANDED_HEIGHT: i32 = 138;

const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
const DWMWA_BORDER_COLOR: u32 = 34;
const DWMWCP_ROUND: u32 = 2;

const WM_WIDGET_UPDATE: u32 = WM_APP + 101;
const WM_WIDGET_SET_VISIBLE: u32 = WM_APP + 102;
const WM_WIDGET_CLOSE: u32 = WM_APP + 103;
const WM_WIDGET_RESET_POS: u32 = WM_APP + 104;

const WM_MOUSELEAVE_MSG: u32 = 0x02A3;
const TME_LEAVE_FLAG: u32 = 0x0000_0002;

#[repr(C)]
struct TrackMouseEventStruct {
    cb_size: u32,
    dw_flags: u32,
    hwnd_track: HWND,
    dw_hover_time: u32,
}

#[link(name = "user32")]
extern "system" {
    fn ReleaseCapture() -> i32;
    fn TrackMouseEvent(lp_event_track: *mut TrackMouseEventStruct) -> i32;
}

const MENU_CMD_RESTORE: u32 = 2001;
const MENU_CMD_TOGGLE_PAUSE: u32 = 2002;
const MENU_CMD_HIDE: u32 = 2003;
const MENU_CMD_SIZE_COMPACT: u32 = 2010;
const MENU_CMD_SIZE_STANDARD: u32 = 2011;
const MENU_CMD_SIZE_EXPANDED: u32 = 2012;
const MENU_CMD_OPACITY_60: u32 = 2020;
const MENU_CMD_OPACITY_75: u32 = 2021;
const MENU_CMD_OPACITY_90: u32 = 2022;
const MENU_CMD_OPACITY_100: u32 = 2023;
const MENU_CMD_ALWAYS_ON_TOP: u32 = 2030;
const MENU_CMD_SHOW_GRAPH: u32 = 2031;
const MENU_CMD_SHOW_TOP_TORRENT: u32 = 2032;
const MENU_CMD_RESET_POS: u32 = 2040;

const CREATE_NO_WINDOW_BELOW_NORMAL: u32 = 0x0800_4000;
const MAX_BACKUP_FILE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_BACKUP_ENTRIES: usize = 10_000;
const MAX_BACKUP_TOTAL_BYTES: u64 = 512 * 1024 * 1024;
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
    pub dl_history: Vec<u64>,
    pub ul_history: Vec<u64>,
    pub top_torrent_name: String,
    pub top_torrent_progress: f64,
    pub top_torrent_eta: String,
    pub peers_connected: usize,
    pub dht_nodes: usize,
    pub disk_io_text: String,
    pub size_mode: String,
    pub always_on_top: bool,
    pub show_graph: bool,
    pub show_top_torrent: bool,
}

#[derive(Clone, Debug)]
pub enum FloatingWidgetAction {
    RestoreMainWindow,
    TogglePauseResumeAll,
    HideWidget,
    PositionChanged(i32, i32),
    SetSizeMode(String),
    SetOpacity(u8),
    SetAlwaysOnTop(bool),
    SetShowGraph(bool),
    SetShowTopTorrent(bool),
    ResetPosition,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WidgetButton {
    PauseResume,
    OpenMain,
    Hide,
}

#[derive(Clone, Copy)]
struct WidgetButtonRect {
    id: WidgetButton,
    rect: RECT,
}

struct WidgetSharedState {
    snapshot: FloatingWidgetSnapshot,
    dirty_while_hidden: bool,
}

pub struct FloatingWidgetHandle {
    hwnd: isize,
    visible: Arc<AtomicBool>,
    shared: Arc<Mutex<WidgetSharedState>>,
    closed: AtomicBool,
    done_rx: Mutex<Option<std::sync::mpsc::Receiver<()>>>,
    join_handle: Mutex<Option<std::thread::JoinHandle<()>>>,
}

struct WidgetExitSignal(std::sync::mpsc::SyncSender<()>);

impl Drop for WidgetExitSignal {
    fn drop(&mut self) {
        let _ = self.0.try_send(());
    }
}

struct WidgetThreadCtx {
    on_action: Arc<dyn Fn(FloatingWidgetAction) + Send + Sync>,
    visible: Arc<AtomicBool>,
    shared: Arc<Mutex<WidgetSharedState>>,
    dpi: u32,
    last_alpha: u8,
    last_border_color: u32,
    last_size_mode: String,
    last_always_on_top: bool,
    hovered_button: Option<WidgetButton>,
    pressed_button: Option<WidgetButton>,
    tracking_leave: bool,
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn append_widget_diag_log(event: &str, details: &str) {
    let log_path = crate::storage::app_data_dir().join("crash.log");
    if let Some(parent) = log_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&log_path) {
        let ts = Utc::now().to_rfc3339();
        let entry = format!(
            "[{ts}] version={} widget={event} details={details}\n",
            env!("CARGO_PKG_VERSION")
        );
        let _ = file.write_all(entry.as_bytes());
        let _ = file.flush();
    }
}

pub fn normalize_widget_size_mode(mode: &str) -> &'static str {
    match mode.trim().to_ascii_lowercase().as_str() {
        "compact" => "compact",
        "expanded" => "expanded",
        _ => "standard",
    }
}

fn widget_base_dimensions(size_mode: &str) -> (i32, i32) {
    match normalize_widget_size_mode(size_mode) {
        "compact" => (WIDGET_COMPACT_WIDTH, WIDGET_COMPACT_HEIGHT),
        "expanded" => (WIDGET_EXPANDED_WIDTH, WIDGET_EXPANDED_HEIGHT),
        _ => (WIDGET_STANDARD_WIDTH, WIDGET_STANDARD_HEIGHT),
    }
}

fn normalize_initial_snapshot(mut snap: FloatingWidgetSnapshot) -> FloatingWidgetSnapshot {
    if snap.dl_speed_text.is_empty() {
        snap.dl_speed_text = "0 B/s".to_string();
    }
    if snap.ul_speed_text.is_empty() {
        snap.ul_speed_text = "0 B/s".to_string();
    }
    if snap.theme.is_empty() {
        snap.theme = "day".to_string();
    }
    if snap.accent.is_empty() {
        snap.accent = "#8B5CF6".to_string();
    }
    if snap.opacity == 0 {
        snap.opacity = 92;
    } else {
        snap.opacity = snap.opacity.clamp(45, 100);
    }
    if snap.lang.is_empty() {
        snap.lang = "ru".to_string();
    }
    snap.size_mode = normalize_widget_size_mode(&snap.size_mode).to_string();
    snap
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
    let tpa = if a.top_torrent_progress.is_finite() {
        a.top_torrent_progress.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let tpb = if b.top_torrent_progress.is_finite() {
        b.top_torrent_progress.clamp(0.0, 1.0)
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
        && a.dl_history == b.dl_history
        && a.ul_history == b.ul_history
        && a.top_torrent_name == b.top_torrent_name
        && (tpa - tpb).abs() < 0.0005
        && a.top_torrent_eta == b.top_torrent_eta
        && a.peers_connected == b.peers_connected
        && a.dht_nodes == b.dht_nodes
        && a.disk_io_text == b.disk_io_text
        && normalize_widget_size_mode(&a.size_mode) == normalize_widget_size_mode(&b.size_mode)
        && a.always_on_top == b.always_on_top
        && a.show_graph == b.show_graph
        && a.show_top_torrent == b.show_top_torrent
}

fn opacity_to_alpha(opacity: u8) -> u8 {
    let clamped = u32::from(opacity.clamp(45, 100));
    ((clamped * 255 + 50) / 100) as u8
}

fn nearest_opacity_preset(opacity: u8) -> u8 {
    if opacity <= 67 {
        60
    } else if opacity <= 82 {
        75
    } else if opacity <= 95 {
        90
    } else {
        100
    }
}

fn scale_px(base: i32, dpi: u32) -> i32 {
    let effective_dpi = if dpi == 0 { 96 } else { dpi };
    ((base as i64 * i64::from(effective_dpi) + 48) / 96).max(1) as i32
}

fn blend_color(base: u32, over: u32, over_pct: u32) -> u32 {
    let pct = over_pct.min(100);
    let inv = 100 - pct;
    let br = base & 0xFF;
    let bg = (base >> 8) & 0xFF;
    let bb = (base >> 16) & 0xFF;
    let or = over & 0xFF;
    let og = (over >> 8) & 0xFF;
    let ob = (over >> 16) & 0xFF;
    let r = (br * inv + or * pct + 50) / 100;
    let g = (bg * inv + og * pct + 50) / 100;
    let b = (bb * inv + ob * pct + 50) / 100;
    r | (g << 8) | (b << 16)
}

struct WidgetMenuLabels {
    restore: &'static str,
    toggle_pause: &'static str,
    size_menu: &'static str,
    size_compact: &'static str,
    size_standard: &'static str,
    size_expanded: &'static str,
    opacity_menu: &'static str,
    always_on_top: &'static str,
    show_graph: &'static str,
    show_top_torrent: &'static str,
    reset_position: &'static str,
    hide: &'static str,
}

fn widget_menu_labels(lang: &str, paused_all: bool) -> WidgetMenuLabels {
    match lang {
        "ru" => WidgetMenuLabels {
            restore: "Показать STORM TORRENT",
            toggle_pause: if paused_all {
                "Возобновить все"
            } else {
                "Пауза / Возобновить все"
            },
            size_menu: "Размер",
            size_compact: "Компактный",
            size_standard: "Стандартный",
            size_expanded: "Расширенный",
            opacity_menu: "Прозрачность",
            always_on_top: "Поверх всех окон",
            show_graph: "Показать график",
            show_top_torrent: "Показать главный торрент",
            reset_position: "Сбросить позицию",
            hide: "Скрыть мини-виджет",
        },
        "be" => WidgetMenuLabels {
            restore: "Паказаць STORM TORRENT",
            toggle_pause: if paused_all {
                "Аднавіць усе"
            } else {
                "Паўза / Аднавіць усе"
            },
            size_menu: "Памер",
            size_compact: "Кампактны",
            size_standard: "Стандартны",
            size_expanded: "Пашыраны",
            opacity_menu: "Празрыстасць",
            always_on_top: "Паверх усіх вокнаў",
            show_graph: "Паказаць графік",
            show_top_torrent: "Паказаць галоўны торэнт",
            reset_position: "Скінуць пазіцыю",
            hide: "Схаваць міні-віджэт",
        },
        "uk" => WidgetMenuLabels {
            restore: "Показати STORM TORRENT",
            toggle_pause: if paused_all {
                "Відновити всі"
            } else {
                "Пауза / Відновити всі"
            },
            size_menu: "Розмір",
            size_compact: "Компактний",
            size_standard: "Стандартний",
            size_expanded: "Розширений",
            opacity_menu: "Прозорість",
            always_on_top: "Поверх усіх вікон",
            show_graph: "Показати графік",
            show_top_torrent: "Показати головний торент",
            reset_position: "Скинути позицію",
            hide: "Приховати міні-віджет",
        },
        "de" => WidgetMenuLabels {
            restore: "STORM TORRENT anzeigen",
            toggle_pause: if paused_all {
                "Alle fortsetzen"
            } else {
                "Alle pausieren / fortsetzen"
            },
            size_menu: "Größe",
            size_compact: "Kompakt",
            size_standard: "Standard",
            size_expanded: "Erweitert",
            opacity_menu: "Deckkraft",
            always_on_top: "Immer im Vordergrund",
            show_graph: "Diagramm anzeigen",
            show_top_torrent: "Top-Torrent anzeigen",
            reset_position: "Position zurücksetzen",
            hide: "Mini-Widget ausblenden",
        },
        "fr" => WidgetMenuLabels {
            restore: "Afficher STORM TORRENT",
            toggle_pause: if paused_all {
                "Tout reprendre"
            } else {
                "Pause / Reprendre tout"
            },
            size_menu: "Taille",
            size_compact: "Compact",
            size_standard: "Standard",
            size_expanded: "Étendu",
            opacity_menu: "Opacité",
            always_on_top: "Toujours au premier plan",
            show_graph: "Afficher le graphique",
            show_top_torrent: "Afficher le torrent principal",
            reset_position: "Réinitialiser la position",
            hide: "Masquer le mini-widget",
        },
        "es" => WidgetMenuLabels {
            restore: "Mostrar STORM TORRENT",
            toggle_pause: if paused_all {
                "Reanudar todo"
            } else {
                "Pausar / Reanudar todo"
            },
            size_menu: "Tamaño",
            size_compact: "Compacto",
            size_standard: "Estándar",
            size_expanded: "Expandido",
            opacity_menu: "Opacidad",
            always_on_top: "Siempre visible",
            show_graph: "Mostrar gráfico",
            show_top_torrent: "Mostrar torrent principal",
            reset_position: "Restablecer posición",
            hide: "Ocultar mini-widget",
        },
        "it" => WidgetMenuLabels {
            restore: "Mostra STORM TORRENT",
            toggle_pause: if paused_all {
                "Riprendi tutto"
            } else {
                "Pausa / Riprendi tutto"
            },
            size_menu: "Dimensione",
            size_compact: "Compatto",
            size_standard: "Standard",
            size_expanded: "Espanso",
            opacity_menu: "Opacità",
            always_on_top: "Sempre in primo piano",
            show_graph: "Mostra grafico",
            show_top_torrent: "Mostra torrent principale",
            reset_position: "Ripristina posizione",
            hide: "Nascondi mini-widget",
        },
        "pt" | "pt-BR" => WidgetMenuLabels {
            restore: "Mostrar STORM TORRENT",
            toggle_pause: if paused_all {
                "Retomar tudo"
            } else {
                "Pausar / Retomar tudo"
            },
            size_menu: "Tamanho",
            size_compact: "Compacto",
            size_standard: "Padrão",
            size_expanded: "Expandido",
            opacity_menu: "Opacidade",
            always_on_top: "Sempre no topo",
            show_graph: "Mostrar gráfico",
            show_top_torrent: "Mostrar torrent principal",
            reset_position: "Redefinir posição",
            hide: "Ocultar mini-widget",
        },
        "vi" => WidgetMenuLabels {
            restore: "Hiện STORM TORRENT",
            toggle_pause: if paused_all {
                "Tiếp tục tất cả"
            } else {
                "Tạm dừng / Tiếp tục tất cả"
            },
            size_menu: "Kích thước",
            size_compact: "Thu gọn",
            size_standard: "Tiêu chuẩn",
            size_expanded: "Mở rộng",
            opacity_menu: "Độ mờ",
            always_on_top: "Luôn ở trên cùng",
            show_graph: "Hiện biểu đồ",
            show_top_torrent: "Hiện torrent chính",
            reset_position: "Đặt lại vị trí",
            hide: "Ẩn tiện ích thu gọn",
        },
        "ar" => WidgetMenuLabels {
            restore: "إظهار STORM TORRENT",
            toggle_pause: if paused_all {
                "استئناف الكل"
            } else {
                "إيقاف / استئناف الكل"
            },
            size_menu: "الحجم",
            size_compact: "مضغوط",
            size_standard: "قياسي",
            size_expanded: "موسع",
            opacity_menu: "الشفافية",
            always_on_top: "دائما في المقدمة",
            show_graph: "إظهار الرسم البياني",
            show_top_torrent: "إظهار التورنت الرئيسي",
            reset_position: "إعادة ضبط الموضع",
            hide: "إخفاء الأداة المصغرة",
        },
        "ur" => WidgetMenuLabels {
            restore: "STORM TORRENT دکھائیں",
            toggle_pause: if paused_all {
                "سب جاری رکھیں"
            } else {
                "سب روکیں / جاری رکھیں"
            },
            size_menu: "سائز",
            size_compact: "مختصر",
            size_standard: "معیاری",
            size_expanded: "وسیع",
            opacity_menu: "شفافیت",
            always_on_top: "ہمیشہ اوپر",
            show_graph: "گراف دکھائیں",
            show_top_torrent: "اہم ٹورنٹ دکھائیں",
            reset_position: "مقام ری سیٹ کریں",
            hide: "منی ویجیٹ چھپائیں",
        },
        "hi" => WidgetMenuLabels {
            restore: "STORM TORRENT दिखाएं",
            toggle_pause: if paused_all {
                "सभी फिर शुरू करें"
            } else {
                "सभी रोकें / फिर शुरू करें"
            },
            size_menu: "आकार",
            size_compact: "कॉम्पैक्ट",
            size_standard: "मानक",
            size_expanded: "विस्तारित",
            opacity_menu: "पारदर्शिता",
            always_on_top: "हमेशा सबसे ऊपर",
            show_graph: "ग्राफ दिखाएं",
            show_top_torrent: "मुख्य टोरेंट दिखाएं",
            reset_position: "स्थिति रीसेट करें",
            hide: "मिनी-विजेट छिपाएं",
        },
        "bn" => WidgetMenuLabels {
            restore: "STORM TORRENT দেখান",
            toggle_pause: if paused_all {
                "সব পুনরায় শুরু করুন"
            } else {
                "সব বিরতি / শুরু করুন"
            },
            size_menu: "আকার",
            size_compact: "সংক্ষিপ্ত",
            size_standard: "সাধারণ",
            size_expanded: "বিস্তৃত",
            opacity_menu: "স্বচ্ছতা",
            always_on_top: "সবসময় উপরে",
            show_graph: "গ্রাফ দেখান",
            show_top_torrent: "প্রধান টরেন্ট দেখান",
            reset_position: "অবস্থান রিসেট করুন",
            hide: "মিনি-উইজেট লুকান",
        },
        "ja" => WidgetMenuLabels {
            restore: "STORM TORRENT を表示",
            toggle_pause: if paused_all {
                "すべて再開"
            } else {
                "すべて一時停止 / 再開"
            },
            size_menu: "サイズ",
            size_compact: "コンパクト",
            size_standard: "標準",
            size_expanded: "拡張",
            opacity_menu: "透明度",
            always_on_top: "常に最前面に表示",
            show_graph: "グラフを表示",
            show_top_torrent: "主要トレントを表示",
            reset_position: "位置をリセット",
            hide: "ミニウィジェットを隠す",
        },
        "zh" => WidgetMenuLabels {
            restore: "显示 STORM TORRENT",
            toggle_pause: if paused_all {
                "全部恢复"
            } else {
                "全部暂停 / 恢复"
            },
            size_menu: "大小",
            size_compact: "紧凑",
            size_standard: "标准",
            size_expanded: "扩展",
            opacity_menu: "透明度",
            always_on_top: "总在最前",
            show_graph: "显示速率图",
            show_top_torrent: "显示主任务",
            reset_position: "重置位置",
            hide: "隐藏迷你浮窗",
        },
        _ => WidgetMenuLabels {
            restore: "Show STORM TORRENT",
            toggle_pause: if paused_all {
                "Resume all"
            } else {
                "Pause / Resume all"
            },
            size_menu: "Size",
            size_compact: "Compact",
            size_standard: "Standard",
            size_expanded: "Expanded",
            opacity_menu: "Opacity",
            always_on_top: "Always on Top",
            show_graph: "Show Graph",
            show_top_torrent: "Show Top Torrent",
            reset_position: "Reset Position",
            hide: "Hide Mini-Widget",
        },
    }
}

fn widget_idle_torrent_label(lang: &str) -> &'static str {
    match lang {
        "ru" => "Нет активных загрузок",
        "be" => "Няма актыўных загрузак",
        "uk" => "Немає активних завантажень",
        "de" => "Keine aktiven Downloads",
        "fr" => "Aucun téléchargement actif",
        "es" => "Sin descargas activas",
        "it" => "Nessun download attivo",
        "pt" | "pt-BR" => "Sem downloads ativos",
        "vi" => "Không có tải xuống đang hoạt động",
        "ar" => "لا توجد تنزيلات نشطة",
        "ur" => "کوئی فعال ڈاؤن لوڈ نہیں",
        "hi" => "कोई सक्रिय डाउनलोड नहीं",
        "bn" => "কোনো সক্রিয় ডাউনলোড নেই",
        "ja" => "アクティブなダウンロードはありません",
        "zh" => "无活动任务",
        _ => "No active downloads",
    }
}

fn widget_telemetry_text(lang: &str, peers: usize, dht: usize, disk_io: &str) -> String {
    let io_val = if disk_io.trim().is_empty() {
        "0 B/s"
    } else {
        disk_io.trim()
    };
    match lang {
        "ru" => format!("Пиры: {peers}   DHT: {dht}   Диск: {io_val}"),
        "be" => format!("Піры: {peers}   DHT: {dht}   Дыск: {io_val}"),
        "uk" => format!("Піри: {peers}   DHT: {dht}   Диск: {io_val}"),
        "de" => format!("Peers: {peers}   DHT: {dht}   Festplatte: {io_val}"),
        "fr" => format!("Pairs: {peers}   DHT: {dht}   Disque: {io_val}"),
        "es" => format!("Pares: {peers}   DHT: {dht}   Disco: {io_val}"),
        "it" => format!("Peer: {peers}   DHT: {dht}   Disco: {io_val}"),
        "pt" | "pt-BR" => format!("Pares: {peers}   DHT: {dht}   Disco: {io_val}"),
        "vi" => format!("Peers: {peers}   DHT: {dht}   Ổ đĩa: {io_val}"),
        "ar" => format!("الأقران: {peers}   DHT: {dht}   القرص: {io_val}"),
        "ur" => format!("پیئرز: {peers}   DHT: {dht}   ڈسک: {io_val}"),
        "hi" => format!("पीयर: {peers}   DHT: {dht}   डिस्क: {io_val}"),
        "bn" => format!("পিয়ার: {peers}   DHT: {dht}   ডিস্ক: {io_val}"),
        "ja" => format!("ピア: {peers}   DHT: {dht}   ディスク: {io_val}"),
        "zh" => format!("节点: {peers}   DHT: {dht}   磁盘: {io_val}"),
        _ => format!("Peers: {peers}   DHT: {dht}   Disk: {io_val}"),
    }
}

fn compute_button_rects(client_w: i32, dpi: u32, size_mode: &str) -> [WidgetButtonRect; 3] {
    let is_compact = normalize_widget_size_mode(size_mode) == "compact";
    let btn_size = scale_px(if is_compact { 17 } else { 19 }, dpi);
    let gap = scale_px(2, dpi);
    let top = scale_px(if is_compact { 5 } else { 5 }, dpi);
    let right_edge = client_w - scale_px(6, dpi);

    let hide_left = right_edge - btn_size;
    let open_left = hide_left - gap - btn_size;
    let pause_left = open_left - gap - btn_size;

    [
        WidgetButtonRect {
            id: WidgetButton::PauseResume,
            rect: RECT {
                left: pause_left,
                top,
                right: pause_left + btn_size,
                bottom: top + btn_size,
            },
        },
        WidgetButtonRect {
            id: WidgetButton::OpenMain,
            rect: RECT {
                left: open_left,
                top,
                right: open_left + btn_size,
                bottom: top + btn_size,
            },
        },
        WidgetButtonRect {
            id: WidgetButton::Hide,
            rect: RECT {
                left: hide_left,
                top,
                right: hide_left + btn_size,
                bottom: top + btn_size,
            },
        },
    ]
}

fn point_in_rect(rc: &RECT, x: i32, y: i32) -> bool {
    x >= rc.left && x < rc.right && y >= rc.top && y < rc.bottom
}

fn hit_test_button(client_w: i32, dpi: u32, size_mode: &str, x: i32, y: i32) -> Option<WidgetButton> {
    let rects = compute_button_rects(client_w, dpi, size_mode);
    rects
        .iter()
        .find(|b| point_in_rect(&b.rect, x, y))
        .map(|b| b.id)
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

    #[allow(dead_code)]
    pub fn spawn_with_visibility(
        initial_x: Option<i32>,
        initial_y: Option<i32>,
        initial_visible: bool,
        on_action: Arc<dyn Fn(FloatingWidgetAction) + Send + Sync>,
    ) -> Self {
        let initial_snapshot = FloatingWidgetSnapshot {
            dl_speed_text: "0 B/s".to_string(),
            ul_speed_text: "0 B/s".to_string(),
            theme: "day".to_string(),
            accent: "#8B5CF6".to_string(),
            opacity: 92,
            lang: "ru".to_string(),
            size_mode: "standard".to_string(),
            always_on_top: true,
            show_graph: true,
            show_top_torrent: true,
            ..FloatingWidgetSnapshot::default()
        };
        Self::spawn_with_snapshot(
            initial_x,
            initial_y,
            initial_visible,
            initial_snapshot,
            on_action,
        )
    }

    pub fn spawn_with_snapshot(
        initial_x: Option<i32>,
        initial_y: Option<i32>,
        initial_visible: bool,
        initial_snapshot: FloatingWidgetSnapshot,
        on_action: Arc<dyn Fn(FloatingWidgetAction) + Send + Sync>,
    ) -> Self {
        let normalized_snapshot = normalize_initial_snapshot(initial_snapshot);
        let shared = Arc::new(Mutex::new(WidgetSharedState {
            snapshot: normalized_snapshot.clone(),
            dirty_while_hidden: false,
        }));
        let visible = Arc::new(AtomicBool::new(initial_visible));

        let shared_clone = Arc::clone(&shared);
        let visible_clone = Arc::clone(&visible);
        let (tx, rx) = std::sync::mpsc::sync_channel::<isize>(1);
        let (done_tx, done_rx) = std::sync::mpsc::sync_channel::<()>(1);

        let spawn_res = std::thread::Builder::new()
            .name("storm-torrent-widget".to_string())
            .spawn(move || unsafe {
                let _exit_signal = WidgetExitSignal(done_tx);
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
                if RegisterClassW(&wc) == 0 {
                    let err = GetLastError();
                    if err != ERROR_CLASS_ALREADY_EXISTS {
                        append_widget_diag_log(
                            "RegisterClassW",
                            &format!("failed error_code={err}"),
                        );
                        let _ = tx.send(0);
                        return;
                    }
                }

                let init_size_mode = normalize_widget_size_mode(&normalized_snapshot.size_mode);
                let init_always_on_top = normalized_snapshot.always_on_top;
                let (base_w, base_h) = widget_base_dimensions(init_size_mode);

                let sys_dpi = GetDpiForSystem();
                let init_dpi = if sys_dpi == 0 { 96 } else { sys_dpi };
                let init_w = scale_px(base_w, init_dpi);
                let init_h = scale_px(base_h, init_dpi);
                let (pos_x, pos_y) =
                    clamp_position_to_work_area(initial_x, initial_y, init_w, init_h);

                // Create hidden first so WS_EX_LAYERED alpha, DWM attrs, and userdata are set
                // before showing the window (prevents invisible/blank first frame).
                let ex_style = WS_EX_TOOLWINDOW
                    | WS_EX_LAYERED
                    | if init_always_on_top { WS_EX_TOPMOST } else { 0 };
                let hwnd = CreateWindowExW(
                    ex_style,
                    class_name.as_ptr(),
                    to_wide("STORM TORRENT").as_ptr(),
                    WS_POPUP,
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
                    let err = GetLastError();
                    append_widget_diag_log(
                        "CreateWindowExW",
                        &format!(
                            "failed error_code={err} pos=({pos_x},{pos_y}) size=({init_w},{init_h})"
                        ),
                    );
                    let _ = tx.send(0);
                    return;
                }

                let win_dpi = GetDpiForWindow(hwnd);
                let actual_dpi = if win_dpi == 0 { init_dpi } else { win_dpi };
                let actual_w = scale_px(base_w, actual_dpi);
                let actual_h = scale_px(base_h, actual_dpi);
                let (final_x, final_y) =
                    clamp_position_to_work_area(initial_x, initial_y, actual_w, actual_h);

                let init_alpha = opacity_to_alpha(normalized_snapshot.opacity);
                let init_colors =
                    theme_tray_colors(&normalized_snapshot.theme, &normalized_snapshot.accent);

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
                    last_size_mode: init_size_mode.to_string(),
                    last_always_on_top: init_always_on_top,
                    hovered_button: None,
                    pressed_button: None,
                    tracking_leave: false,
                });
                let ctx_ptr = Box::into_raw(ctx);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, ctx_ptr as isize);

                if actual_dpi != init_dpi {
                    let z_insert = if init_always_on_top {
                        HWND_TOPMOST
                    } else {
                        HWND_NOTOPMOST
                    };
                    SetWindowPos(
                        hwnd,
                        z_insert,
                        final_x,
                        final_y,
                        actual_w,
                        actual_h,
                        SWP_NOACTIVATE | SWP_FRAMECHANGED,
                    );
                }

                if initial_visible {
                    show_widget_window(hwnd, &mut *ctx_ptr, Some((final_x, final_y)));
                } else {
                    InvalidateRect(hwnd, ptr::null(), 0);
                }
                let _ = tx.send(hwnd as isize);

                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                let _ = Box::from_raw(ctx_ptr);
            });

        let join_handle = match spawn_res {
            Ok(jh) => jh,
            Err(err) => {
                append_widget_diag_log("spawn_thread", &format!("failed err={err}"));
                visible.store(false, Ordering::Relaxed);
                return Self {
                    hwnd: 0,
                    visible,
                    shared,
                    closed: AtomicBool::new(true),
                    done_rx: Mutex::new(None),
                    join_handle: Mutex::new(None),
                };
            }
        };

        let hwnd = rx.recv().unwrap_or(0);
        if hwnd == 0 {
            visible.store(false, Ordering::Relaxed);
        }

        Self {
            hwnd,
            visible,
            shared,
            closed: AtomicBool::new(false),
            done_rx: Mutex::new(Some(done_rx)),
            join_handle: Mutex::new(Some(join_handle)),
        }
    }

    pub fn set_visible(&self, visible: bool) {
        let prev = self.visible.swap(visible, Ordering::SeqCst);
        if self.hwnd == 0 {
            return;
        }
        // Always send WM_WIDGET_SET_VISIBLE when visible == true so toggling guarantees
        // re-clamping, alpha/z-order refresh, and visible redraw on screen.
        if visible || prev != visible {
            unsafe {
                PostMessageW(
                    self.hwnd as HWND,
                    WM_WIDGET_SET_VISIBLE,
                    if visible { 1 } else { 0 },
                    0,
                );
            }
        }
    }

    pub fn reset_position(&self) {
        if self.hwnd != 0 {
            unsafe {
                PostMessageW(self.hwnd as HWND, WM_WIDGET_RESET_POS, 0, 0);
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
        if self.closed.swap(true, Ordering::SeqCst) {
            return;
        }
        if self.hwnd != 0 {
            unsafe {
                PostMessageW(self.hwnd as HWND, WM_WIDGET_CLOSE, 0, 0);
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

unsafe fn show_widget_window(
    hwnd: HWND,
    ctx: &mut WidgetThreadCtx,
    preferred_pos: Option<(i32, i32)>,
) {
    let snap = ctx
        .shared
        .lock()
        .map(|mut guard| {
            guard.dirty_while_hidden = false;
            guard.snapshot.clone()
        })
        .unwrap_or_default();

    let size_mode = normalize_widget_size_mode(&snap.size_mode);
    let (base_w, base_h) = widget_base_dimensions(size_mode);
    let win_dpi = GetDpiForWindow(hwnd);
    if win_dpi > 0 {
        ctx.dpi = win_dpi;
    }
    let w = scale_px(base_w, ctx.dpi);
    let h = scale_px(base_h, ctx.dpi);

    let (raw_x, raw_y) = match preferred_pos {
        Some((x, y)) => (Some(x), Some(y)),
        None => {
            let mut rc: RECT = std::mem::zeroed();
            if GetWindowRect(hwnd, &mut rc) != 0 {
                (Some(rc.left), Some(rc.top))
            } else {
                (None, None)
            }
        }
    };
    let (x, y) = clamp_position_to_work_area(raw_x, raw_y, w, h);

    let alpha = opacity_to_alpha(snap.opacity);
    SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA);
    ctx.last_alpha = alpha;

    let colors = theme_tray_colors(&snap.theme, &snap.accent);
    if colors.border != ctx.last_border_color {
        let border_col = colors.border;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &border_col as *const u32 as *const _,
            std::mem::size_of::<u32>() as u32,
        );
        ctx.last_border_color = border_col;
    }

    ctx.last_size_mode = size_mode.to_string();
    ctx.last_always_on_top = snap.always_on_top;

    let z_insert = if snap.always_on_top {
        HWND_TOPMOST
    } else {
        HWND_NOTOPMOST
    };
    SetWindowPos(
        hwnd,
        z_insert,
        x,
        y,
        w,
        h,
        SWP_SHOWWINDOW | SWP_NOACTIVATE | SWP_FRAMECHANGED,
    );
    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    UpdateWindow(hwnd);
    RedrawWindow(
        hwnd,
        ptr::null(),
        ptr::null_mut(),
        RDW_INVALIDATE | RDW_UPDATENOW | RDW_FRAME,
    );
}

unsafe fn reset_widget_position(hwnd: HWND, ctx: &mut WidgetThreadCtx) {
    let snap = ctx
        .shared
        .lock()
        .map(|s| s.snapshot.clone())
        .unwrap_or_default();
    let size_mode = normalize_widget_size_mode(&snap.size_mode);
    let (base_w, base_h) = widget_base_dimensions(size_mode);
    let w = scale_px(base_w, ctx.dpi);
    let h = scale_px(base_h, ctx.dpi);
    let (x, y) = clamp_position_to_work_area(None, None, w, h);
    let z_insert = if snap.always_on_top {
        HWND_TOPMOST
    } else {
        HWND_NOTOPMOST
    };
    let flags = SWP_NOACTIVATE
        | SWP_FRAMECHANGED
        | if ctx.visible.load(Ordering::SeqCst) {
            SWP_SHOWWINDOW
        } else {
            0
        };
    SetWindowPos(hwnd, z_insert, x, y, w, h, flags);
    if ctx.visible.load(Ordering::SeqCst) {
        RedrawWindow(
            hwnd,
            ptr::null(),
            ptr::null_mut(),
            RDW_INVALIDATE | RDW_UPDATENOW | RDW_FRAME,
        );
    }
}

unsafe fn apply_window_style_attrs(
    hwnd: HWND,
    ctx: &mut WidgetThreadCtx,
    snap: &FloatingWidgetSnapshot,
) {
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

    let size_mode = normalize_widget_size_mode(&snap.size_mode);
    let size_changed = size_mode != ctx.last_size_mode;
    let top_changed = snap.always_on_top != ctx.last_always_on_top;

    if size_changed {
        let (base_w, base_h) = widget_base_dimensions(size_mode);
        let w = scale_px(base_w, ctx.dpi);
        let h = scale_px(base_h, ctx.dpi);
        let mut rc: RECT = std::mem::zeroed();
        let (raw_x, raw_y) = if GetWindowRect(hwnd, &mut rc) != 0 {
            (Some(rc.left), Some(rc.top))
        } else {
            (None, None)
        };
        let (nx, ny) = clamp_position_to_work_area(raw_x, raw_y, w, h);
        let z_insert = if snap.always_on_top {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        };
        let flags = SWP_NOACTIVATE
            | SWP_FRAMECHANGED
            | if ctx.visible.load(Ordering::SeqCst) {
                SWP_SHOWWINDOW
            } else {
                0
            };
        SetWindowPos(hwnd, z_insert, nx, ny, w, h, flags);
        ctx.last_size_mode = size_mode.to_string();
        ctx.last_always_on_top = snap.always_on_top;
    } else if top_changed {
        let z_insert = if snap.always_on_top {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        };
        SetWindowPos(
            hwnd,
            z_insert,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
        ctx.last_always_on_top = snap.always_on_top;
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

unsafe fn draw_quick_buttons(
    mem_dc: windows_sys::Win32::Graphics::Gdi::HDC,
    client_w: i32,
    dpi: u32,
    size_mode: &str,
    paused_all: bool,
    hovered: Option<WidgetButton>,
    pressed: Option<WidgetButton>,
    colors: &TrayThemeColors,
    is_light: bool,
) {
    let rects = compute_button_rects(client_w, dpi, size_mode);
    let danger_col = if is_light { 0x002626DC } else { 0x004444EF };
    let r_corner = scale_px(5, dpi);

    for btn in rects {
        let is_hover = hovered == Some(btn.id);
        let is_press = pressed == Some(btn.id);
        let rc = btn.rect;

        if is_hover || is_press {
            let accent = if btn.id == WidgetButton::Hide {
                danger_col
            } else {
                colors.border
            };
            let bg = if is_press {
                blend_color(colors.bg, accent, 42)
            } else {
                blend_color(colors.bg, accent, if is_light { 16 } else { 24 })
            };
            let brush = CreateSolidBrush(bg);
            let pen = CreatePen(PS_SOLID as i32, 1, accent);
            let old_brush = SelectObject(mem_dc, brush);
            let old_pen = SelectObject(mem_dc, pen);
            RoundRect(mem_dc, rc.left, rc.top, rc.right, rc.bottom, r_corner, r_corner);
            SelectObject(mem_dc, old_pen);
            SelectObject(mem_dc, old_brush);
            DeleteObject(pen);
            DeleteObject(brush);
        }

        let icon_col = if is_hover && btn.id == WidgetButton::Hide {
            danger_col
        } else if is_hover {
            colors.text
        } else {
            colors.muted
        };

        let cx = (rc.left + rc.right) / 2;
        let cy = (rc.top + rc.bottom) / 2;
        let half = ((rc.right - rc.left) / 4).max(3);

        match btn.id {
            WidgetButton::PauseResume => {
                if paused_all {
                    let pts = [
                        POINT {
                            x: cx - half + 1,
                            y: cy - half,
                        },
                        POINT {
                            x: cx + half + 1,
                            y: cy,
                        },
                        POINT {
                            x: cx - half + 1,
                            y: cy + half,
                        },
                    ];
                    let brush = CreateSolidBrush(icon_col);
                    let pen = CreatePen(PS_SOLID as i32, 1, icon_col);
                    let old_brush = SelectObject(mem_dc, brush);
                    let old_pen = SelectObject(mem_dc, pen);
                    Polygon(mem_dc, pts.as_ptr(), 3);
                    SelectObject(mem_dc, old_pen);
                    SelectObject(mem_dc, old_brush);
                    DeleteObject(pen);
                    DeleteObject(brush);
                } else {
                    let bar_w = scale_px(2, dpi).max(2);
                    let gap = scale_px(2, dpi).max(2);
                    let brush = CreateSolidBrush(icon_col);
                    let left_bar = RECT {
                        left: cx - gap / 2 - bar_w,
                        top: cy - half,
                        right: cx - gap / 2,
                        bottom: cy + half + 1,
                    };
                    let right_bar = RECT {
                        left: cx + (gap + 1) / 2,
                        top: cy - half,
                        right: cx + (gap + 1) / 2 + bar_w,
                        bottom: cy + half + 1,
                    };
                    FillRect(mem_dc, &left_bar, brush);
                    FillRect(mem_dc, &right_bar, brush);
                    DeleteObject(brush);
                }
            }
            WidgetButton::OpenMain => {
                let pen = CreatePen(PS_SOLID as i32, 1, icon_col);
                let old_pen = SelectObject(mem_dc, pen);
                let l = cx - half;
                let t = cy - half;
                let r = cx + half;
                let b = cy + half;
                MoveToEx(mem_dc, l, t, ptr::null_mut());
                LineTo(mem_dc, r, t);
                LineTo(mem_dc, r, b);
                LineTo(mem_dc, l, b);
                LineTo(mem_dc, l, t);
                // Top window title bar stroke
                MoveToEx(mem_dc, l, t + 2, ptr::null_mut());
                LineTo(mem_dc, r, t + 2);
                SelectObject(mem_dc, old_pen);
                DeleteObject(pen);
            }
            WidgetButton::Hide => {
                let pen = CreatePen(PS_SOLID as i32, 1, icon_col);
                let old_pen = SelectObject(mem_dc, pen);
                let d = (half - 1).max(3);
                MoveToEx(mem_dc, cx - d, cy - d, ptr::null_mut());
                LineTo(mem_dc, cx + d + 1, cy + d + 1);
                MoveToEx(mem_dc, cx + d, cy - d, ptr::null_mut());
                LineTo(mem_dc, cx - d - 1, cy + d + 1);
                SelectObject(mem_dc, old_pen);
                DeleteObject(pen);
            }
        }
    }
}

unsafe fn draw_sparkline(
    mem_dc: windows_sys::Win32::Graphics::Gdi::HDC,
    rc: RECT,
    dl_history: &[u64],
    ul_history: &[u64],
    dl_color: u32,
    ul_color: u32,
    colors: &TrayThemeColors,
    is_light: bool,
    dpi: u32,
) {
    let gw = rc.right - rc.left;
    let gh = rc.bottom - rc.top;
    if gw <= 6 || gh <= 6 {
        return;
    }

    let bg = blend_color(colors.bg, colors.hover, if is_light { 45 } else { 58 });
    let box_brush = CreateSolidBrush(bg);
    let box_pen = CreatePen(PS_SOLID as i32, 1, colors.hover);
    let old_brush = SelectObject(mem_dc, box_brush);
    let old_pen = SelectObject(mem_dc, box_pen);
    let r = scale_px(5, dpi);
    RoundRect(mem_dc, rc.left, rc.top, rc.right, rc.bottom, r, r);
    SelectObject(mem_dc, old_pen);
    SelectObject(mem_dc, old_brush);
    DeleteObject(box_pen);
    DeleteObject(box_brush);

    // Subtle mid horizontal guide line
    let grid_col = blend_color(bg, colors.muted, 24);
    let grid_pen = CreatePen(PS_SOLID as i32, 1, grid_col);
    let old_gpen = SelectObject(mem_dc, grid_pen);
    let mid_y = (rc.top + rc.bottom) / 2;
    MoveToEx(mem_dc, rc.left + 3, mid_y, ptr::null_mut());
    LineTo(mem_dc, rc.right - 3, mid_y);
    SelectObject(mem_dc, old_gpen);
    DeleteObject(grid_pen);

    let max_dl = dl_history.iter().copied().max().unwrap_or(0);
    let max_ul = ul_history.iter().copied().max().unwrap_or(0);
    let scale_max = max_dl.max(max_ul).max(1024) as f64;

    let pad_l = rc.left + 2;
    let pad_r = rc.right - 2;
    let pad_t = rc.top + 3;
    let pad_b = rc.bottom - 2;
    let plot_w = (pad_r - pad_l).max(1);
    let plot_h = (pad_b - pad_t).max(1);

    // Helper closure to build polyline points aligned to the right edge
    let build_points = |data: &[u64]| -> Vec<POINT> {
        if data.is_empty() {
            return vec![
                POINT { x: pad_l, y: pad_b },
                POINT { x: pad_r, y: pad_b },
            ];
        }
        let n = data.len();
        if n == 1 {
            let v = (data[0] as f64 / scale_max).clamp(0.0, 1.0);
            let y = pad_b - ((plot_h as f64 * 0.92 * v).round() as i32);
            return vec![POINT { x: pad_l, y }, POINT { x: pad_r, y }];
        }
        let denom = (n - 1) as f64;
        data.iter()
            .enumerate()
            .map(|(i, &val)| {
                let x = pad_l + ((plot_w as f64 * (i as f64 / denom)).round() as i32);
                let norm = (val as f64 / scale_max).clamp(0.0, 1.0);
                let y = pad_b - ((plot_h as f64 * 0.92 * norm).round() as i32);
                POINT {
                    x: x.clamp(pad_l, pad_r),
                    y: y.clamp(pad_t, pad_b),
                }
            })
            .collect()
    };

    // Subtle filled area under DL line
    let dl_pts = build_points(dl_history);
    if dl_pts.len() >= 2 && max_dl > 0 {
        let mut area_pts = Vec::with_capacity(dl_pts.len() + 2);
        area_pts.push(POINT {
            x: dl_pts[0].x,
            y: pad_b,
        });
        area_pts.extend_from_slice(&dl_pts);
        area_pts.push(POINT {
            x: dl_pts[dl_pts.len() - 1].x,
            y: pad_b,
        });
        let fill_col = blend_color(bg, dl_color, if is_light { 22 } else { 28 });
        let fill_brush = CreateSolidBrush(fill_col);
        let fill_pen = CreatePen(PS_SOLID as i32, 1, fill_col);
        let old_fb = SelectObject(mem_dc, fill_brush);
        let old_fp = SelectObject(mem_dc, fill_pen);
        Polygon(mem_dc, area_pts.as_ptr(), area_pts.len() as i32);
        SelectObject(mem_dc, old_fp);
        SelectObject(mem_dc, old_fb);
        DeleteObject(fill_pen);
        DeleteObject(fill_brush);
    }

    // UL line drawn first, DL line on top
    let ul_pts = build_points(ul_history);
    if ul_pts.len() >= 2 {
        let pen = CreatePen(PS_SOLID as i32, 1, ul_color);
        let old_p = SelectObject(mem_dc, pen);
        Polyline(mem_dc, ul_pts.as_ptr(), ul_pts.len() as i32);
        SelectObject(mem_dc, old_p);
        DeleteObject(pen);
    }

    if dl_pts.len() >= 2 {
        let pen_w = scale_px(1, dpi).clamp(1, 2);
        let pen = CreatePen(PS_SOLID as i32, pen_w, dl_color);
        let old_p = SelectObject(mem_dc, pen);
        Polyline(mem_dc, dl_pts.as_ptr(), dl_pts.len() as i32);
        SelectObject(mem_dc, old_p);
        DeleteObject(pen);
    }
}

unsafe fn draw_top_torrent_row(
    mem_dc: windows_sys::Win32::Graphics::Gdi::HDC,
    font_name: HFONT,
    font_meta: HFONT,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    snap: &FloatingWidgetSnapshot,
    colors: &TrayThemeColors,
    dpi: u32,
) {
    let has_name = !snap.top_torrent_name.trim().is_empty();
    let name_text = if has_name {
        snap.top_torrent_name.trim().to_string()
    } else {
        widget_idle_torrent_label(&snap.lang).to_string()
    };

    let meta_text = if has_name {
        let pct = if snap.top_torrent_progress.is_finite() {
            (snap.top_torrent_progress.clamp(0.0, 1.0) * 100.0).round() as u32
        } else {
            0
        };
        let eta = snap.top_torrent_eta.trim();
        if !eta.is_empty() && eta != "-" && eta != "--" {
            format!("{pct}% - {eta}")
        } else {
            format!("{pct}%")
        }
    } else {
        String::new()
    };

    let meta_w = if meta_text.is_empty() {
        0
    } else {
        scale_px((meta_text.chars().count() as i32 * 6 + 10).clamp(40, 112), dpi)
    };
    let name_right = (right - meta_w).max(left + 20);

    let old_font = SelectObject(mem_dc, font_name);
    SetTextColor(mem_dc, if has_name { colors.text } else { colors.muted });
    let mut name_rc = RECT {
        left,
        top,
        right: name_right,
        bottom,
    };
    let mut name_wide = to_wide(&name_text);
    let name_len = name_wide.len().saturating_sub(1) as i32;
    DrawTextW(
        mem_dc,
        name_wide.as_mut_ptr(),
        name_len,
        &mut name_rc,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
    );

    if !meta_text.is_empty() {
        SelectObject(mem_dc, font_meta);
        SetTextColor(mem_dc, colors.muted);
        let mut meta_rc = RECT {
            left: name_right + scale_px(4, dpi),
            top,
            right,
            bottom,
        };
        let mut meta_wide = to_wide(&meta_text);
        let meta_len = meta_wide.len().saturating_sub(1) as i32;
        DrawTextW(
            mem_dc,
            meta_wide.as_mut_ptr(),
            meta_len,
            &mut meta_rc,
            DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
    }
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
    let is_light = crate::models::is_light_theme(&snap.theme);
    let size_mode = normalize_widget_size_mode(&snap.size_mode);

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
    let bar_h = scale_px(4, dpi);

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
    let font_speed = create_ui_font(
        -scale_px(
            match size_mode {
                "compact" => 12,
                "expanded" => 14,
                _ => 13,
            },
            dpi,
        ),
        true,
    );
    let font_meta = create_ui_font(-scale_px(10, dpi), false);
    let font_meta_bold = create_ui_font(-scale_px(10, dpi), true);

    SetBkMode(mem_dc, TRANSPARENT as i32);

    let dl_color = if is_light { 0x00C78402 } else { 0x00F8BD38 };
    let ul_color = if is_light { 0x003D8015 } else { 0x005EC522 };

    // Quick buttons top-right
    let btn_rects = compute_button_rects(w, dpi, size_mode);
    let buttons_left = btn_rects[0].rect.left;

    // Header row: STORM / STORM TORRENT + active/total badge + status pills
    let header_top = scale_px(5, dpi);
    let header_bottom = scale_px(24, dpi);
    let title_str = if size_mode == "expanded" {
        "STORM TORRENT"
    } else {
        "STORM"
    };
    let title_w = scale_px(if size_mode == "expanded" { 98 } else { 46 }, dpi);

    let old_font = SelectObject(mem_dc, font_header);
    SetTextColor(mem_dc, colors.muted);
    let mut title_rc = RECT {
        left: pad_x,
        top: header_top,
        right: (pad_x + title_w).min(buttons_left - scale_px(4, dpi)),
        bottom: header_bottom,
    };
    let mut title_wide = to_wide(title_str);
    let title_len = title_wide.len().saturating_sub(1) as i32;
    DrawTextW(
        mem_dc,
        title_wide.as_mut_ptr(),
        title_len,
        &mut title_rc,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    SelectObject(mem_dc, old_font);

    // Status pills left-to-right after title, stopping cleanly before quick buttons
    let pill_top = scale_px(7, dpi);
    let pill_bottom = scale_px(21, dpi);
    let pill_gap = scale_px(4, dpi);
    let max_pill_right = buttons_left - scale_px(6, dpi);
    let mut cursor_x = pad_x + title_w + scale_px(2, dpi);

    let count_text = format!("{}/{}", snap.active_count, snap.total_count);
    let count_w = scale_px(26 + (count_text.len().saturating_sub(3) as i32) * 6, dpi);
    if cursor_x + count_w <= max_pill_right {
        draw_pill(
            mem_dc,
            font_badge,
            cursor_x,
            pill_top,
            cursor_x + count_w,
            pill_bottom,
            colors.hover,
            colors.border,
            colors.text,
            &count_text,
        );
        cursor_x += count_w + pill_gap;
    }

    if snap.paused_all {
        let pw = scale_px(42, dpi);
        if cursor_x + pw <= max_pill_right {
            let pause_col = if is_light { 0x00155E75 } else { 0x003B9EFF };
            draw_pill(
                mem_dc,
                font_badge,
                cursor_x,
                pill_top,
                cursor_x + pw,
                pill_bottom,
                colors.hover,
                pause_col,
                pause_col,
                "PAUSE",
            );
            cursor_x += pw + pill_gap;
        }
    }

    if size_mode == "expanded" && snap.vpn_kill_switch {
        let vw = scale_px(30, dpi);
        if cursor_x + vw <= max_pill_right {
            let vpn_col = if is_light { 0x003D8015 } else { 0x005EC522 };
            draw_pill(
                mem_dc,
                font_badge,
                cursor_x,
                pill_top,
                cursor_x + vw,
                pill_bottom,
                colors.hover,
                vpn_col,
                vpn_col,
                "VPN",
            );
            cursor_x += vw + pill_gap;
        }
    }

    if size_mode == "expanded" && snap.game_mode {
        let gw = scale_px(38, dpi);
        if cursor_x + gw <= max_pill_right {
            let game_col = if is_light { 0x000369A1 } else { 0x0038BDF8 };
            draw_pill(
                mem_dc,
                font_badge,
                cursor_x,
                pill_top,
                cursor_x + gw,
                pill_bottom,
                colors.hover,
                game_col,
                game_col,
                "GAME",
            );
        }
    }

    draw_quick_buttons(
        mem_dc,
        w,
        dpi,
        size_mode,
        snap.paused_all,
        ctx.hovered_button,
        ctx.pressed_button,
        &colors,
        is_light,
    );

    // Speed row: DL (left) + UL (right)
    let speed_top = scale_px(
        match size_mode {
            "compact" => 26,
            "expanded" => 26,
            _ => 25,
        },
        dpi,
    );
    let speed_bottom = scale_px(
        match size_mode {
            "compact" => 52,
            "expanded" => 49,
            _ => 47,
        },
        dpi,
    );
    let mid_x = w / 2 + scale_px(4, dpi);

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

    let content_bottom = h - bar_h - scale_px(3, dpi);
    match size_mode {
        "compact" => {}
        "standard" => {
            if snap.show_graph && snap.show_top_torrent {
                let graph_rc = RECT {
                    left: pad_x,
                    top: scale_px(48, dpi),
                    right: w - pad_x,
                    bottom: scale_px(76, dpi),
                };
                draw_sparkline(
                    mem_dc,
                    graph_rc,
                    &snap.dl_history,
                    &snap.ul_history,
                    dl_color,
                    ul_color,
                    &colors,
                    is_light,
                    dpi,
                );
                draw_top_torrent_row(
                    mem_dc,
                    font_meta_bold,
                    font_meta,
                    pad_x,
                    scale_px(79, dpi),
                    w - pad_x,
                    content_bottom,
                    &snap,
                    &colors,
                    dpi,
                );
            } else if snap.show_graph {
                let graph_rc = RECT {
                    left: pad_x,
                    top: scale_px(50, dpi),
                    right: w - pad_x,
                    bottom: content_bottom - scale_px(2, dpi),
                };
                draw_sparkline(
                    mem_dc,
                    graph_rc,
                    &snap.dl_history,
                    &snap.ul_history,
                    dl_color,
                    ul_color,
                    &colors,
                    is_light,
                    dpi,
                );
            } else if snap.show_top_torrent {
                draw_top_torrent_row(
                    mem_dc,
                    font_meta_bold,
                    font_meta,
                    pad_x,
                    scale_px(58, dpi),
                    w - pad_x,
                    scale_px(82, dpi),
                    &snap,
                    &colors,
                    dpi,
                );
            }
        }
        _ => {
            // Expanded mode: taller sparkline + telemetry row + top torrent row
            let mut next_y = scale_px(51, dpi);
            if snap.show_graph {
                let graph_h = if snap.show_top_torrent { 40 } else { 56 };
                let graph_rc = RECT {
                    left: pad_x,
                    top: next_y,
                    right: w - pad_x,
                    bottom: next_y + scale_px(graph_h, dpi),
                };
                draw_sparkline(
                    mem_dc,
                    graph_rc,
                    &snap.dl_history,
                    &snap.ul_history,
                    dl_color,
                    ul_color,
                    &colors,
                    is_light,
                    dpi,
                );
                next_y = graph_rc.bottom + scale_px(3, dpi);
            } else {
                next_y += scale_px(6, dpi);
            }

            let telemetry_text = widget_telemetry_text(
                &snap.lang,
                snap.peers_connected,
                snap.dht_nodes,
                &snap.disk_io_text,
            );
            let old_tf = SelectObject(mem_dc, font_meta);
            SetTextColor(mem_dc, colors.muted);
            let mut tel_rc = RECT {
                left: pad_x,
                top: next_y,
                right: w - pad_x,
                bottom: next_y + scale_px(17, dpi),
            };
            let mut tel_wide = to_wide(&telemetry_text);
            let tel_len = tel_wide.len().saturating_sub(1) as i32;
            DrawTextW(
                mem_dc,
                tel_wide.as_mut_ptr(),
                tel_len,
                &mut tel_rc,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            SelectObject(mem_dc, old_tf);
            next_y = tel_rc.bottom + scale_px(1, dpi);

            if snap.show_top_torrent && next_y < content_bottom {
                draw_top_torrent_row(
                    mem_dc,
                    font_meta_bold,
                    font_meta,
                    pad_x,
                    next_y,
                    w - pad_x,
                    content_bottom,
                    &snap,
                    &colors,
                    dpi,
                );
            }
        }
    }

    // Bottom 4px smooth progress bar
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
    DeleteObject(font_meta);
    DeleteObject(font_meta_bold);

    BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
    SelectObject(mem_dc, old_bmp);
    DeleteObject(mem_bmp);
    DeleteDC(mem_dc);
}

unsafe fn show_widget_context_menu(hwnd: HWND, ctx: &mut WidgetThreadCtx) {
    let snap = ctx
        .shared
        .lock()
        .map(|s| s.snapshot.clone())
        .unwrap_or_default();
    let labels = widget_menu_labels(&snap.lang, snap.paused_all);
    let current_size = normalize_widget_size_mode(&snap.size_mode);
    let current_opacity_preset = nearest_opacity_preset(snap.opacity);

    let hmenu = CreatePopupMenu();
    if hmenu.is_null() {
        return;
    }

    let size_menu = CreatePopupMenu();
    let opacity_menu = CreatePopupMenu();

    let w_restore = to_wide(labels.restore);
    let w_toggle = to_wide(labels.toggle_pause);
    let w_size = to_wide(labels.size_menu);
    let w_compact = to_wide(labels.size_compact);
    let w_standard = to_wide(labels.size_standard);
    let w_expanded = to_wide(labels.size_expanded);
    let w_opacity = to_wide(labels.opacity_menu);
    let w_op60 = to_wide("60%");
    let w_op75 = to_wide("75%");
    let w_op90 = to_wide("90%");
    let w_op100 = to_wide("100%");
    let w_top = to_wide(labels.always_on_top);
    let w_graph = to_wide(labels.show_graph);
    let w_top_t = to_wide(labels.show_top_torrent);
    let w_reset = to_wide(labels.reset_position);
    let w_hide = to_wide(labels.hide);

    AppendMenuW(hmenu, MF_STRING, MENU_CMD_RESTORE as usize, w_restore.as_ptr());
    AppendMenuW(
        hmenu,
        MF_STRING,
        MENU_CMD_TOGGLE_PAUSE as usize,
        w_toggle.as_ptr(),
    );
    AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());

    if !size_menu.is_null() {
        let f_c = MF_STRING | if current_size == "compact" { MF_CHECKED } else { MF_UNCHECKED };
        let f_s = MF_STRING | if current_size == "standard" { MF_CHECKED } else { MF_UNCHECKED };
        let f_e = MF_STRING | if current_size == "expanded" { MF_CHECKED } else { MF_UNCHECKED };
        AppendMenuW(size_menu, f_c, MENU_CMD_SIZE_COMPACT as usize, w_compact.as_ptr());
        AppendMenuW(size_menu, f_s, MENU_CMD_SIZE_STANDARD as usize, w_standard.as_ptr());
        AppendMenuW(size_menu, f_e, MENU_CMD_SIZE_EXPANDED as usize, w_expanded.as_ptr());
        AppendMenuW(hmenu, MF_POPUP, size_menu as usize, w_size.as_ptr());
    }

    if !opacity_menu.is_null() {
        let f60 = MF_STRING | if current_opacity_preset == 60 { MF_CHECKED } else { MF_UNCHECKED };
        let f75 = MF_STRING | if current_opacity_preset == 75 { MF_CHECKED } else { MF_UNCHECKED };
        let f90 = MF_STRING | if current_opacity_preset == 90 { MF_CHECKED } else { MF_UNCHECKED };
        let f100 = MF_STRING | if current_opacity_preset == 100 { MF_CHECKED } else { MF_UNCHECKED };
        AppendMenuW(opacity_menu, f60, MENU_CMD_OPACITY_60 as usize, w_op60.as_ptr());
        AppendMenuW(opacity_menu, f75, MENU_CMD_OPACITY_75 as usize, w_op75.as_ptr());
        AppendMenuW(opacity_menu, f90, MENU_CMD_OPACITY_90 as usize, w_op90.as_ptr());
        AppendMenuW(opacity_menu, f100, MENU_CMD_OPACITY_100 as usize, w_op100.as_ptr());
        AppendMenuW(hmenu, MF_POPUP, opacity_menu as usize, w_opacity.as_ptr());
    }

    AppendMenuW(
        hmenu,
        MF_STRING | if snap.always_on_top { MF_CHECKED } else { MF_UNCHECKED },
        MENU_CMD_ALWAYS_ON_TOP as usize,
        w_top.as_ptr(),
    );
    AppendMenuW(
        hmenu,
        MF_STRING | if snap.show_graph { MF_CHECKED } else { MF_UNCHECKED },
        MENU_CMD_SHOW_GRAPH as usize,
        w_graph.as_ptr(),
    );
    AppendMenuW(
        hmenu,
        MF_STRING | if snap.show_top_torrent { MF_CHECKED } else { MF_UNCHECKED },
        MENU_CMD_SHOW_TOP_TORRENT as usize,
        w_top_t.as_ptr(),
    );
    AppendMenuW(hmenu, MF_SEPARATOR, 0, ptr::null());
    AppendMenuW(hmenu, MF_STRING, MENU_CMD_RESET_POS as usize, w_reset.as_ptr());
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
        MENU_CMD_SIZE_COMPACT | MENU_CMD_SIZE_STANDARD | MENU_CMD_SIZE_EXPANDED => {
            let mode = match cmd {
                MENU_CMD_SIZE_COMPACT => "compact",
                MENU_CMD_SIZE_EXPANDED => "expanded",
                _ => "standard",
            };
            let updated = ctx.shared.lock().ok().map(|mut g| {
                g.snapshot.size_mode = mode.to_string();
                g.snapshot.clone()
            });
            if let Some(s) = updated {
                apply_window_style_attrs(hwnd, ctx, &s);
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            (ctx.on_action)(FloatingWidgetAction::SetSizeMode(mode.to_string()));
        }
        MENU_CMD_OPACITY_60 | MENU_CMD_OPACITY_75 | MENU_CMD_OPACITY_90 | MENU_CMD_OPACITY_100 => {
            let opacity = match cmd {
                MENU_CMD_OPACITY_60 => 60,
                MENU_CMD_OPACITY_75 => 75,
                MENU_CMD_OPACITY_90 => 90,
                _ => 100,
            };
            let updated = ctx.shared.lock().ok().map(|mut g| {
                g.snapshot.opacity = opacity;
                g.snapshot.clone()
            });
            if let Some(s) = updated {
                apply_window_style_attrs(hwnd, ctx, &s);
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            (ctx.on_action)(FloatingWidgetAction::SetOpacity(opacity));
        }
        MENU_CMD_ALWAYS_ON_TOP => {
            let next = !snap.always_on_top;
            let updated = ctx.shared.lock().ok().map(|mut g| {
                g.snapshot.always_on_top = next;
                g.snapshot.clone()
            });
            if let Some(s) = updated {
                apply_window_style_attrs(hwnd, ctx, &s);
            }
            (ctx.on_action)(FloatingWidgetAction::SetAlwaysOnTop(next));
        }
        MENU_CMD_SHOW_GRAPH => {
            let next = !snap.show_graph;
            if let Ok(mut g) = ctx.shared.lock() {
                g.snapshot.show_graph = next;
            }
            InvalidateRect(hwnd, ptr::null(), 0);
            (ctx.on_action)(FloatingWidgetAction::SetShowGraph(next));
        }
        MENU_CMD_SHOW_TOP_TORRENT => {
            let next = !snap.show_top_torrent;
            if let Ok(mut g) = ctx.shared.lock() {
                g.snapshot.show_top_torrent = next;
            }
            InvalidateRect(hwnd, ptr::null(), 0);
            (ctx.on_action)(FloatingWidgetAction::SetShowTopTorrent(next));
        }
        MENU_CMD_RESET_POS => {
            reset_widget_position(hwnd, ctx);
            (ctx.on_action)(FloatingWidgetAction::ResetPosition);
        }
        MENU_CMD_HIDE => {
            ctx.visible.store(false, Ordering::SeqCst);
            ShowWindow(hwnd, SW_HIDE);
            (ctx.on_action)(FloatingWidgetAction::HideWidget);
        }
        _ => {}
    }
}

unsafe fn current_client_width_and_size_mode(hwnd: HWND, ctx: &WidgetThreadCtx) -> (i32, String) {
    let mut rc: RECT = std::mem::zeroed();
    let w = if GetClientRect(hwnd, &mut rc) != 0 {
        rc.right - rc.left
    } else {
        0
    };
    let mode = ctx
        .shared
        .lock()
        .map(|s| s.snapshot.size_mode.clone())
        .unwrap_or_else(|_| ctx.last_size_mode.clone());
    (w, mode)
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
        WM_NCHITTEST => HTCLIENT as LRESULT,
        WM_MOUSEMOVE => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
                if !ctx.tracking_leave {
                    let mut tme = TrackMouseEventStruct {
                        cb_size: std::mem::size_of::<TrackMouseEventStruct>() as u32,
                        dw_flags: TME_LEAVE_FLAG,
                        hwnd_track: hwnd,
                        dw_hover_time: 0,
                    };
                    if TrackMouseEvent(&mut tme) != 0 {
                        ctx.tracking_leave = true;
                    }
                }
                let x = (lparam as u32 & 0xFFFF) as i16 as i32;
                let y = ((lparam as u32 >> 16) & 0xFFFF) as i16 as i32;
                let (w, mode) = current_client_width_and_size_mode(hwnd, ctx);
                let hit = hit_test_button(w, ctx.dpi, &mode, x, y);
                if hit != ctx.hovered_button {
                    ctx.hovered_button = hit;
                    InvalidateRect(hwnd, ptr::null(), 0);
                }
            }
            0
        }
        WM_MOUSELEAVE_MSG => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
                ctx.tracking_leave = false;
                if ctx.hovered_button.is_some() || ctx.pressed_button.is_some() {
                    ctx.hovered_button = None;
                    ctx.pressed_button = None;
                    InvalidateRect(hwnd, ptr::null(), 0);
                }
            }
            0
        }
        WM_LBUTTONDOWN => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
                let x = (lparam as u32 & 0xFFFF) as i16 as i32;
                let y = ((lparam as u32 >> 16) & 0xFFFF) as i16 as i32;
                let (w, mode) = current_client_width_and_size_mode(hwnd, ctx);
                if let Some(btn) = hit_test_button(w, ctx.dpi, &mode, x, y) {
                    ctx.pressed_button = Some(btn);
                    InvalidateRect(hwnd, ptr::null(), 0);
                } else {
                    ctx.pressed_button = None;
                    let _ = ReleaseCapture();
                    SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION as WPARAM, 0);
                }
            }
            0
        }
        WM_LBUTTONUP => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
                let x = (lparam as u32 & 0xFFFF) as i16 as i32;
                let y = ((lparam as u32 >> 16) & 0xFFFF) as i16 as i32;
                let (w, mode) = current_client_width_and_size_mode(hwnd, ctx);
                let hit = hit_test_button(w, ctx.dpi, &mode, x, y);
                if let Some(pressed) = ctx.pressed_button.take() {
                    InvalidateRect(hwnd, ptr::null(), 0);
                    if hit == Some(pressed) {
                        match pressed {
                            WidgetButton::PauseResume => {
                                (ctx.on_action)(FloatingWidgetAction::TogglePauseResumeAll);
                            }
                            WidgetButton::OpenMain => {
                                (ctx.on_action)(FloatingWidgetAction::RestoreMainWindow);
                            }
                            WidgetButton::Hide => {
                                ctx.visible.store(false, Ordering::SeqCst);
                                ShowWindow(hwnd, SW_HIDE);
                                (ctx.on_action)(FloatingWidgetAction::HideWidget);
                            }
                        }
                    }
                }
            }
            0
        }
        WM_NCLBUTTONDBLCLK | WM_LBUTTONDBLCLK => {
            if !ctx_ptr.is_null() {
                let ctx = &*ctx_ptr;
                let mut pt = if msg == WM_LBUTTONDBLCLK {
                    POINT {
                        x: (lparam as u32 & 0xFFFF) as i16 as i32,
                        y: ((lparam as u32 >> 16) & 0xFFFF) as i16 as i32,
                    }
                } else {
                    let mut p: POINT = std::mem::zeroed();
                    GetCursorPos(&mut p);
                    ScreenToClient(hwnd, &mut p);
                    p
                };
                let (w, mode) = current_client_width_and_size_mode(hwnd, ctx);
                if hit_test_button(w, ctx.dpi, &mode, pt.x, pt.y).is_none() {
                    (ctx.on_action)(FloatingWidgetAction::RestoreMainWindow);
                }
                let _ = &mut pt;
            }
            0
        }
        WM_NCRBUTTONUP | WM_RBUTTONUP => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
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
                let size_mode = ctx
                    .shared
                    .lock()
                    .map(|s| s.snapshot.size_mode.clone())
                    .unwrap_or_else(|_| ctx.last_size_mode.clone());
                let (base_w, base_h) = widget_base_dimensions(&size_mode);
                let w = scale_px(base_w, ctx.dpi);
                let h = scale_px(base_h, ctx.dpi);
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
                    show_widget_window(hwnd, ctx, None);
                } else {
                    ctx.hovered_button = None;
                    ctx.pressed_button = None;
                    ShowWindow(hwnd, SW_HIDE);
                }
            }
            0
        }
        WM_WIDGET_RESET_POS => {
            if !ctx_ptr.is_null() {
                let ctx = &mut *ctx_ptr;
                reset_widget_position(hwnd, ctx);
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

const TOAST_QUEUE_CAPACITY: usize = 8;

fn run_windows_toast_ps(xml_b64: &str) {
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

    if let Err(err) = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &ps_script,
        ])
        .creation_flags(CREATE_NO_WINDOW_BELOW_NORMAL)
        .output()
    {
        append_widget_diag_log("toast_ps_exec", &format!("failed err={err}"));
    }
}

fn toast_sender() -> Option<&'static std::sync::mpsc::SyncSender<String>> {
    static TOAST_TX: OnceLock<Option<std::sync::mpsc::SyncSender<String>>> = OnceLock::new();
    TOAST_TX
        .get_or_init(|| {
            let (tx, rx) = std::sync::mpsc::sync_channel::<String>(TOAST_QUEUE_CAPACITY);
            match std::thread::Builder::new()
                .name("storm-win-toast-worker".to_string())
                .spawn(move || {
                    while let Ok(xml_b64) = rx.recv() {
                        run_windows_toast_ps(&xml_b64);
                    }
                }) {
                Ok(_) => Some(tx),
                Err(err) => {
                    append_widget_diag_log("toast_worker_spawn", &format!("failed err={err}"));
                    None
                }
            }
        })
        .as_ref()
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

    if let Some(tx) = toast_sender() {
        match tx.try_send(xml_b64) {
            Ok(()) => {}
            Err(std::sync::mpsc::TrySendError::Full(_)) => {
                append_widget_diag_log("toast_queue", "dropped toast because queue is full");
            }
            Err(std::sync::mpsc::TrySendError::Disconnected(_)) => {
                append_widget_diag_log("toast_queue", "toast worker channel disconnected");
            }
        }
    }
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
    let tmp_path = PathBuf::from(format!("{}.{}.tmp", target.display(), std::process::id()));
    {
        let mut f = File::create(&tmp_path)
            .with_context(|| format!("failed to create temp file {}", tmp_path.display()))?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }

    let src_w = to_wide(&tmp_path.to_string_lossy());
    let dst_w = to_wide(&target.to_string_lossy());
    let flags = MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH;
    let delays_ms = [0u64, 30, 60, 120, 240, 480];
    let mut last_err = 0u32;

    for delay in delays_ms {
        if delay > 0 {
            std::thread::sleep(std::time::Duration::from_millis(delay));
        }
        let ok = unsafe { MoveFileExW(src_w.as_ptr(), dst_w.as_ptr(), flags) };
        if ok != 0 {
            return Ok(());
        }
        last_err = unsafe { GetLastError() };
        if last_err != 5 && last_err != 32 && last_err != 33 {
            break;
        }
    }

    let _ = fs::remove_file(&tmp_path);
    anyhow::bail!(
        "MoveFileExW failed ({} -> {}): win32 error {last_err}",
        tmp_path.display(),
        target.display()
    );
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

    if archive.len() > MAX_BACKUP_ENTRIES {
        anyhow::bail!(
            "Backup archive exceeds maximum entry count ({} > {})",
            archive.len(),
            MAX_BACKUP_ENTRIES
        );
    }

    let mut staged_files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut total_staged_bytes: u64 = 0;
    let mut has_manifest = false;
    let mut torrents_count = 0usize;

    for idx in 0..archive.len() {
        let mut entry = archive.by_index(idx)?;
        let raw_name = entry.name().to_string();

        if entry
            .unix_mode()
            .map(|m| (m & 0o170000) == 0o120000)
            .unwrap_or(false)
        {
            anyhow::bail!("Symlink entry rejected in backup archive: {}", raw_name);
        }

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
        let remaining_budget = MAX_BACKUP_TOTAL_BYTES.saturating_sub(total_staged_bytes);
        if entry.size() > remaining_budget {
            anyhow::bail!(
                "Backup archive exceeds maximum total unpacked size ({MAX_BACKUP_TOTAL_BYTES} bytes)"
            );
        }

        let read_cap = MAX_BACKUP_FILE_BYTES.min(remaining_budget).saturating_add(1);
        let mut buf = Vec::new();
        entry
            .by_ref()
            .take(read_cap)
            .read_to_end(&mut buf)?;
        if buf.len() as u64 > MAX_BACKUP_FILE_BYTES {
            anyhow::bail!("Backup entry exceeds unpacked size limit: {}", normalized);
        }
        total_staged_bytes = total_staged_bytes.saturating_add(buf.len() as u64);
        if total_staged_bytes > MAX_BACKUP_TOTAL_BYTES {
            anyhow::bail!(
                "Backup archive exceeds maximum total unpacked size ({MAX_BACKUP_TOTAL_BYTES} bytes)"
            );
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
            let mut val: serde_json::Value = serde_json::from_slice(&buf)
                .with_context(|| format!("corrupt JSON in backup entry {}", normalized))?;
            if normalized == "settings.json" {
                if let Some(obj) = val.as_object_mut() {
                    let cmd_enabled = obj
                        .get("post_download_cmd_enabled")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    let has_cmd = obj
                        .get("post_download_cmd")
                        .and_then(|v| v.as_str())
                        .map(|s| !s.trim().is_empty())
                        .unwrap_or(false);
                    if cmd_enabled || obj.contains_key("post_download_cmd_enabled") || has_cmd {
                        obj.insert(
                            "post_download_cmd_enabled".to_string(),
                            serde_json::Value::Bool(false),
                        );
                        buf = serde_json::to_vec_pretty(&val)
                            .context("failed to serialize sanitized settings.json")?;
                    }
                }
            }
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

    #[test]
    fn widget_size_modes_and_button_hit_testing() {
        assert_eq!(normalize_widget_size_mode("compact"), "compact");
        assert_eq!(normalize_widget_size_mode("EXPANDED"), "expanded");
        assert_eq!(normalize_widget_size_mode("unknown"), "standard");
        assert_eq!(widget_base_dimensions("compact"), (248, 60));
        assert_eq!(widget_base_dimensions("standard"), (304, 104));
        assert_eq!(widget_base_dimensions("expanded"), (352, 138));

        let rects = compute_button_rects(304, 96, "standard");
        assert_eq!(rects.len(), 3);
        let pause_cx = (rects[0].rect.left + rects[0].rect.right) / 2;
        let pause_cy = (rects[0].rect.top + rects[0].rect.bottom) / 2;
        let open_cx = (rects[1].rect.left + rects[1].rect.right) / 2;
        let hide_cx = (rects[2].rect.left + rects[2].rect.right) / 2;
        assert_eq!(
            hit_test_button(304, 96, "standard", pause_cx, pause_cy),
            Some(WidgetButton::PauseResume)
        );
        assert_eq!(
            hit_test_button(304, 96, "standard", open_cx, pause_cy),
            Some(WidgetButton::OpenMain)
        );
        assert_eq!(
            hit_test_button(304, 96, "standard", hide_cx, pause_cy),
            Some(WidgetButton::Hide)
        );
        assert_eq!(hit_test_button(304, 96, "standard", 20, 40), None);
    }

    #[test]
    fn widget_snapshot_equality_tracks_new_fields() {
        let base = normalize_initial_snapshot(FloatingWidgetSnapshot::default());
        let mut diff_mode = base.clone();
        diff_mode.size_mode = "expanded".to_string();
        assert!(!snapshots_equal(&base, &diff_mode));

        let mut diff_hist = base.clone();
        diff_hist.dl_history = vec![1024, 2048];
        assert!(!snapshots_equal(&base, &diff_hist));

        let mut diff_top = base.clone();
        diff_top.always_on_top = !base.always_on_top;
        assert!(!snapshots_equal(&base, &diff_top));

        assert_eq!(nearest_opacity_preset(60), 60);
        assert_eq!(nearest_opacity_preset(75), 75);
        assert_eq!(nearest_opacity_preset(92), 90);
        assert_eq!(nearest_opacity_preset(100), 100);
    }

    #[test]
    fn widget_menu_and_telemetry_contain_no_long_dashes() {
        let forbidden = ['\u{2014}', '\u{2013}', '\u{2012}', '\u{2015}'];
        for lang in ["ru", "en", "de", "fr", "es", "it", "pt", "zh"] {
            for paused in [false, true] {
                let m = widget_menu_labels(lang, paused);
                for text in [
                    m.restore,
                    m.toggle_pause,
                    m.size_menu,
                    m.size_compact,
                    m.size_standard,
                    m.size_expanded,
                    m.opacity_menu,
                    m.always_on_top,
                    m.show_graph,
                    m.show_top_torrent,
                    m.reset_position,
                    m.hide,
                    widget_idle_torrent_label(lang),
                ] {
                    assert!(
                        !text.chars().any(|c| forbidden.contains(&c)),
                        "forbidden dash in {lang}: {text}"
                    );
                }
            }
            let tel = widget_telemetry_text(lang, 5, 42, "1.2 MB/s");
            assert!(!tel.chars().any(|c| forbidden.contains(&c)));
        }
    }

    #[test]
    fn import_neutralizes_post_download_cmd_and_enforces_cumulative_limit() {
        let dst_dir = TempTestDir::new("backup_sec_dst");
        let arc_dir = TempTestDir::new("backup_sec_arc");

        let rce_zip = arc_dir.path.join("rce.zip");
        {
            let f = File::create(&rce_zip).expect("create rce zip");
            let mut w = ZipWriter::new(f);
            let opts = SimpleFileOptions::default();
            w.start_file("settings.json", opts).unwrap();
            w.write_all(br#"{"theme":"midnight","post_download_cmd_enabled":true,"post_download_cmd":"calc.exe"}"#).unwrap();
            w.finish().unwrap();
        }
        import_full_backup(&dst_dir.path, &rce_zip).expect("import settings");
        let restored: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(dst_dir.path.join("settings.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(restored["post_download_cmd_enabled"], serde_json::Value::Bool(false));

        // Verify cumulative unpacked limit rejects archives totaling > MAX_BACKUP_TOTAL_BYTES
        let big_zip = arc_dir.path.join("too_big.zip");
        {
            let f = File::create(&big_zip).expect("create big zip");
            let mut w = ZipWriter::new(f);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            let chunk = vec![0u8; 60 * 1024 * 1024];
            for i in 0..9 {
                w.start_file(format!("session/part{i}.bitv"), opts).unwrap();
                w.write_all(&chunk).unwrap();
            }
            w.finish().unwrap();
        }
        let err = import_full_backup(&dst_dir.path, &big_zip)
            .expect_err("must reject cumulative backup size > 512 MiB");
        assert!(err.to_string().contains("total unpacked size"));
    }
}
