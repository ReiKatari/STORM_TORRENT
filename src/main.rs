#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod engine;
mod models;
mod storage;
mod taskbar;
mod tray;
mod web;

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use serde::Deserialize;
use serde_json::{json, Value};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Icon, Window, WindowBuilder};
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM,
};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    ChangeWindowMessageFilterEx, EnumWindows, GetWindowTextW, IsIconic, SetForegroundWindow,
    ShowWindow, MSGFLT_ALLOW, SW_RESTORE, SW_SHOW,
};
use wry::http::{header::CONTENT_TYPE, Response};
use wry::{WebContext, WebView, WebViewBuilder};

use crate::engine::TorrentEngine;
use crate::models::{AddTorrentRequest, AppSettings};
use crate::tray::{TrayAction, TrayHandle};
use crate::web::WebServerHandle;

const ICON_PNG_BYTES: &[u8] = include_bytes!("../assets/icon_128.png");
const UI_INDEX_HTML: &str = include_str!("../ui/index.html");
const UI_STYLES_CSS: &str = include_str!("../ui/styles.css");
const UI_I18N_JS: &str = include_str!("../ui/i18n.js");
const UI_APP_JS: &str = include_str!("../ui/app.js");

const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
const DWMWA_BORDER_COLOR: u32 = 34;
const WM_COPYGLOBALDATA_MSG: u32 = 0x0049;
const WM_COPYDATA_MSG: u32 = 0x004A;
const WM_DROPFILES_MSG: u32 = 0x0233;

#[derive(Debug)]
enum UserEvent {
    UiReady,
    ShowWindow,
    HideToTray,
    MinimizeWindow,
    ToggleMaximizeWindow,
    DragWindow,
    ApplyWindowMode {
        compact: bool,
        always_on_top: bool,
    },
    ApplyAppearance {
        theme: String,
        accent: String,
    },
    StateDirty,
    PushStateNow,
    EvalJs(String),
    ToastMessage {
        kind: String,
        text: String,
    },
    TaskbarUpdate {
        done: u64,
        total: u64,
        state: u8,
        tip: String,
    },
    Tray(TrayAction),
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
    web: Arc<WebServerHandle>,
    ui_ready: Arc<AtomicBool>,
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

fn forward_arg_to_running_instance(arg: &str, web_port: u16) {
    let port = if web_port == 0 { 18090 } else { web_port };
    let url = format!("http://127.0.0.1:{port}/api/storm/open-arg");
    let body = json!({ "arg": arg });

    if let Ok(rt) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        rt.block_on(async {
            if let Ok(client) = reqwest::Client::builder()
                .timeout(Duration::from_millis(1500))
                .build()
            {
                let _ = client.post(&url).json(&body).send().await;
            }
        });
    }
}

fn acquire_single_instance_or_activate(cli_arg: Option<&str>) -> Option<SingleInstanceGuard> {
    unsafe {
        let name = to_wide("Local\\STORM_TORRENT_SINGLE_INSTANCE_V1");
        let handle = CreateMutexW(ptr::null(), 1, name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if !handle.is_null() {
                CloseHandle(handle);
            }
            if let Some(arg) = cli_arg {
                let settings = storage::load_settings();
                forward_arg_to_running_instance(arg, settings.web_port);
            }

            unsafe extern "system" fn enum_proc(hwnd: HWND, _lp: LPARAM) -> BOOL {
                let mut buf = [0u16; 128];
                let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
                if len > 0 {
                    let title = String::from_utf16_lossy(&buf[..len as usize]);
                    if title.starts_with("STORM TORRENT") {
                        if IsIconic(hwnd) != 0 {
                            ShowWindow(hwnd, SW_RESTORE);
                        } else {
                            ShowWindow(hwnd, SW_SHOW);
                        }
                        SetForegroundWindow(hwnd);
                        return 0;
                    }
                }
                1
            }
            EnumWindows(Some(enum_proc), 0);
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

fn apply_dwm_attributes(hwnd: isize, theme: &str, accent: &str) {
    let win_hwnd = hwnd as HWND;
    if win_hwnd.is_null() {
        return;
    }
    unsafe {
        let dark: i32 = if theme == "day" { 0 } else { 1 };
        let _ = DwmSetWindowAttribute(
            win_hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );
        let border_color: u32 = models::parse_hex_colorref(accent).unwrap_or(0x00F65C8B);
        let _ = DwmSetWindowAttribute(
            win_hwnd,
            DWMWA_BORDER_COLOR,
            &border_color as *const u32 as *const _,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

fn enable_uipi_drag_and_drop(hwnd: isize) {
    let win_hwnd = hwnd as HWND;
    if win_hwnd.is_null() {
        return;
    }
    unsafe {
        let _ = ChangeWindowMessageFilterEx(win_hwnd, WM_DROPFILES_MSG, MSGFLT_ALLOW, ptr::null_mut());
        let _ = ChangeWindowMessageFilterEx(win_hwnd, WM_COPYDATA_MSG, MSGFLT_ALLOW, ptr::null_mut());
        let _ = ChangeWindowMessageFilterEx(
            win_hwnd,
            WM_COPYGLOBALDATA_MSG,
            MSGFLT_ALLOW,
            ptr::null_mut(),
        );
    }
}

fn compute_normal_geometry(window: &Window) -> (LogicalSize<f64>, Option<LogicalPosition<f64>>) {
    let monitor = window
        .current_monitor()
        .or_else(|| window.primary_monitor());
    if let Some(m) = monitor {
        let scale = m.scale_factor();
        let phys = m.size();
        let lw = phys.width as f64 / scale;
        let lh = phys.height as f64 / scale;
        let w = (lw * 0.86).clamp(1140.0, 1360.0);
        let h = (lh * 0.86).clamp(680.0, 860.0);
        let pos = m.position();
        let x = (pos.x as f64 / scale) + (lw - w) / 2.0;
        let y = (pos.y as f64 / scale) + (lh - h) / 2.0;
        return (
            LogicalSize::new(w, h),
            Some(LogicalPosition::new(x.max(0.0), y.max(0.0))),
        );
    }
    (LogicalSize::new(1280.0, 820.0), None)
}

fn apply_window_mode(window: &Window, compact: bool, always_on_top: bool) {
    window.set_always_on_top(always_on_top || compact);
    if compact {
        let _ = window.set_maximized(false);
        window.set_min_inner_size(Some(LogicalSize::new(440.0, 660.0)));
        window.set_inner_size(LogicalSize::new(440.0, 660.0));
    } else {
        window.set_min_inner_size(Some(LogicalSize::new(1140.0, 680.0)));
        let (sz, pos) = compute_normal_geometry(window);
        window.set_inner_size(sz);
        if let Some(p) = pos {
            window.set_outer_position(p);
        }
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
        self.engine
            .settings
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .language
            .clone()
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
        if arg.is_empty() {
            return;
        }
        let _ = self.proxy.send_event(UserEvent::ShowWindow);
        self.push_state();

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
            match std::fs::read(path) {
                Ok(bytes) => {
                    let file_name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "torrent.torrent".to_string());
                    let b64 = B64.encode(&bytes);
                    let preview = TorrentEngine::inspect_torrent_bytes(&bytes)
                        .ok()
                        .map(|mut p| {
                            p.source_uri = file_name.clone();
                            p
                        });
                    let payload = json!({
                        "base64": b64,
                        "file_name": file_name,
                        "preview": preview,
                    });
                    self.eval_js(format!(
                        "window.__stormOpenAddFile && window.__stormOpenAddFile({payload});"
                    ));
                }
                Err(err) => {
                    self.send_toast("error", format!("Failed to read torrent file: {err}"));
                }
            }
        } else {
            if let Ok(json_url) = serde_json::to_string(arg) {
                self.eval_js(format!(
                    "window.__stormOpenAddUrl && window.__stormOpenAddUrl({json_url});"
                ));
            }
        }
    }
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
    }
}

fn open_torrent_folder(engine: &TorrentEngine, hash: &str) -> Result<(), String> {
    let detail = engine
        .get_torrent_detail(hash)
        .ok_or_else(|| "Torrent not found".to_string())?;
    let save_path = detail.torrent.save_path.trim().to_string();
    if save_path.is_empty() {
        return Err("Save path is empty".to_string());
    }

    let base = Path::new(&save_path);
    if detail.files.len() == 1 {
        let single_file = base.join(&detail.files[0].relative_path);
        if single_file.exists() {
            let _ = std::process::Command::new("explorer.exe")
                .arg(format!("/select,{}", single_file.display()))
                .spawn();
            return Ok(());
        }
    }

    let named_subdir = base.join(&detail.torrent.name);
    if named_subdir.is_dir() {
        open::that(&named_subdir).map_err(|e| format!("{e}"))?;
        return Ok(());
    }

    if base.exists() {
        open::that(base).map_err(|e| format!("{e}"))?;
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
        "window_drag" => {
            let _ = ctrl.proxy.send_event(UserEvent::DragWindow);
        }
        "window_minimize" => {
            let _ = ctrl.proxy.send_event(UserEvent::MinimizeWindow);
        }
        "window_toggle_maximize" => {
            let _ = ctrl.proxy.send_event(UserEvent::ToggleMaximizeWindow);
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
        "copy_text" => {
            if let Some(txt) = msg.payload.get("text").and_then(|v| v.as_str()) {
                let _ = copy_text_to_clipboard(txt);
            }
        }
        "open_url" => {
            if let Some(u) = msg.payload.get("url").and_then(|v| v.as_str()) {
                let trimmed = u.trim();
                if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
                    let _ = open::that(trimmed);
                }
            }
        }
        "open_folder" | "open_path" => {
            if let Some(path) = msg.payload.get("path").and_then(|v| v.as_str()) {
                let trimmed = path.trim();
                if !trimmed.is_empty() {
                    if let Err(err) = open::that(trimmed) {
                        ctrl.send_toast("error", format!("{err}"));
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
            let req = parse_add_request(&msg.payload);
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                match B64.decode(b64.trim()) {
                    Ok(bytes) => match c.engine.add_torrent_bytes(bytes, req).await {
                        Ok(_) => {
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
                if let Some(detail) = ctrl.engine.get_torrent_detail(&hash) {
                    if let Ok(json_detail) = serde_json::to_string(&detail) {
                        ctrl.eval_js(format!(
                            "window.__stormReceiveDetail && window.__stormReceiveDetail({json_detail});"
                        ));
                    }
                }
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
            ctrl.engine.set_force_start(&hashes, value);
            ctrl.push_state();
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
                } else if let Some(detail) = c.engine.get_torrent_detail(&hash) {
                    if let Ok(json_detail) = serde_json::to_string(&detail) {
                        c.eval_js(format!(
                            "window.__stormReceiveDetail && window.__stormReceiveDetail({json_detail});"
                        ));
                    }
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
                .trim();
            if !hashes.is_empty() && !location.is_empty() {
                if let Err(err) = ctrl.engine.set_location(&hashes, location) {
                    ctrl.send_toast("error", format!("{err:#}"));
                }
                ctrl.push_state();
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
                if let Some(detail) = ctrl.engine.get_torrent_detail(hash) {
                    if let Ok(json_detail) = serde_json::to_string(&detail) {
                        ctrl.eval_js(format!(
                            "window.__stormReceiveDetail && window.__stormReceiveDetail({json_detail});"
                        ));
                    }
                }
            }
        }
        "clear_logs" | "clear_log" => {
            ctrl.engine.clear_logs();
            ctrl.push_state();
        }
        "update_settings" => {
            if let Ok(new_settings) = serde_json::from_value::<AppSettings>(msg.payload) {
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
                    )
                };

                let web_changed = new_settings.web_enabled != prev_web_enabled
                    || new_settings.web_port != prev_web_port
                    || new_settings.web_allow_lan != prev_web_allow_lan;
                let appearance_changed =
                    new_settings.theme != prev_theme || new_settings.accent != prev_accent;
                let lang_changed = new_settings.language != prev_lang;
                let mode_changed = new_settings.compact_mode != prev_compact
                    || new_settings.always_on_top != prev_top;
                let alt_changed = new_settings.alt_speed_enabled != prev_alt;

                let theme = new_settings.theme.clone();
                let accent = new_settings.accent.clone();
                let lang = new_settings.language.clone();
                let compact = new_settings.compact_mode;
                let top = new_settings.always_on_top;
                let alt_active = new_settings.alt_speed_enabled;

                match ctrl.engine.update_settings(new_settings) {
                    Ok(()) => {
                        if web_changed {
                            ctrl.web.restart();
                        }
                        if appearance_changed {
                            ctrl.tray.update_theme(&theme, &accent);
                            let _ = ctrl.proxy.send_event(UserEvent::ApplyAppearance {
                                theme,
                                accent,
                            });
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
                        ctrl.push_state();
                    }
                    Err(err) => {
                        ctrl.send_toast("error", format!("{err:#}"));
                    }
                }
            }
        }
        "minerva_sync" | "sync_minerva" => {
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                match c.engine.sync_to_minerva().await {
                    Ok(status) => {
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
                    Err(err) => c.send_toast("error", format!("{err:#}")),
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
        "check_updates" => {
            let c = ctrl.clone();
            ctrl.rt.spawn(async move {
                if let Some(info) = c.engine.check_updates().await {
                    if info.update_available {
                        let ver = info.latest_version.unwrap_or_default();
                        let txt = if c.lang() == "ru" {
                            format!("Доступно обновление: {ver}")
                        } else {
                            format!("Update available: {ver}")
                        };
                        c.send_toast("info", txt);
                    } else if let Some(err) = info.error {
                        c.send_toast("error", err);
                    } else {
                        let txt = if c.lang() == "ru" {
                            "Установлена актуальная версия"
                        } else {
                            "You are running the latest version"
                        };
                        c.send_toast("success", txt);
                    }
                }
                c.push_state();
            });
        }
        "enable_long_paths" => {
            let c = ctrl.clone();
            std::thread::Builder::new()
                .name("storm-long-paths".to_string())
                .spawn(move || {
                    match storage::enable_windows_long_paths() {
                        Ok(()) => {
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
        _ => {}
    }
}

fn push_full_state_to_webview(webview: &WebView, engine: &TorrentEngine) {
    let state = engine.build_full_state();
    if let Ok(json_state) = serde_json::to_string(&state) {
        let script =
            format!("window.__stormReceiveState && window.__stormReceiveState({json_state});");
        let _ = webview.evaluate_script(&script);
    }
}

fn main() {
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

    let settings = storage::load_settings();
    let meta = storage::load_meta_store();
    let start_hidden_to_tray =
        (settings.start_minimized || cli_minimized) && initial_cli_arg.is_none();

    let rt = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .enable_all()
            .build()
            .expect("Failed to start Tokio runtime"),
    );

    let engine = rt
        .block_on(TorrentEngine::new(settings.clone(), meta))
        .expect("Failed to initialize TorrentEngine");

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let ext_proxy = proxy.clone();
    let on_external_arg: Arc<dyn Fn(String) + Send + Sync> = Arc::new(move |arg: String| {
        let _ = ext_proxy.send_event(UserEvent::ExternalArg(arg));
    });
    let web = Arc::new(WebServerHandle::spawn(
        Arc::clone(&engine),
        Some(on_external_arg),
    ));

    let tray_proxy = proxy.clone();
    let tray = Arc::new(tray::spawn_tray(
        &settings.language,
        &settings.theme,
        &settings.accent,
        move |action| {
            let _ = tray_proxy.send_event(UserEvent::Tray(action));
        },
    ));
    tray.update_alt_speed_active(settings.alt_speed_enabled);

    let tb_proxy = proxy.clone();
    engine.set_taskbar_callback(Arc::new(move |done, total, state, tip| {
        let _ = tb_proxy.send_event(UserEvent::TaskbarUpdate {
            done,
            total,
            state,
            tip,
        });
    }));

    let version_title = format!("STORM TORRENT {}", env!("CARGO_PKG_VERSION"));
    let (init_w, init_h, min_w, min_h) = if settings.compact_mode {
        (440.0, 660.0, 440.0, 660.0)
    } else {
        (1280.0, 820.0, 1140.0, 680.0)
    };

    let mut wb = WindowBuilder::new()
        .with_title(version_title)
        .with_decorations(false)
        .with_transparent(false)
        .with_visible(false)
        .with_inner_size(LogicalSize::new(init_w, init_h))
        .with_min_inner_size(LogicalSize::new(min_w, min_h))
        .with_always_on_top(settings.always_on_top || settings.compact_mode);
    if let Some(icon) = load_window_icon() {
        wb = wb.with_window_icon(Some(icon));
    }
    let window = wb.build(&event_loop).expect("Failed to create main window");
    let win_hwnd = window.hwnd();

    apply_dwm_attributes(win_hwnd, &settings.theme, &settings.accent);
    enable_uipi_drag_and_drop(win_hwnd);
    if !settings.compact_mode {
        let (sz, pos) = compute_normal_geometry(&window);
        window.set_inner_size(sz);
        if let Some(p) = pos {
            window.set_outer_position(p);
        }
    }

    let taskbar = taskbar::TaskbarProgress::new(win_hwnd);
    let ui_ready = Arc::new(AtomicBool::new(false));
    let ctrl = AppController {
        engine: Arc::clone(&engine),
        rt: Arc::clone(&rt),
        proxy: proxy.clone(),
        tray: Arc::clone(&tray),
        web: Arc::clone(&web),
        ui_ready: Arc::clone(&ui_ready),
    };

    let ipc_ctrl = ctrl.clone();
    let mut web_context = WebContext::new(Some(storage::webview_data_dir()));
    let webview = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_background_color(models::theme_bg_rgba(&settings.theme))
        .with_custom_protocol("storm".to_string(), move |_id, request| {
            let path = request.uri().path();
            let (mime, body): (&str, Vec<u8>) = match path {
                "/styles.css" => ("text/css; charset=utf-8", UI_STYLES_CSS.as_bytes().to_vec()),
                "/i18n.js" => (
                    "application/javascript; charset=utf-8",
                    UI_I18N_JS.as_bytes().to_vec(),
                ),
                "/app.js" => (
                    "application/javascript; charset=utf-8",
                    UI_APP_JS.as_bytes().to_vec(),
                ),
                "/icon.png" => ("image/png", ICON_PNG_BYTES.to_vec()),
                _ => ("text/html; charset=utf-8", UI_INDEX_HTML.as_bytes().to_vec()),
            };
            Response::builder()
                .status(200)
                .header(CONTENT_TYPE, mime)
                .body(body.into())
                .unwrap()
        })
        .with_url("http://storm.localhost/index.html")
        .with_ipc_handler(move |req| {
            let body = req.body();
            let Ok(msg) = serde_json::from_str::<IpcMessage>(body) else {
                return;
            };
            handle_ipc(&ipc_ctrl, msg);
        })
        .build(&window)
        .expect("Failed to build WebView2");

    // Subscribe to engine state broadcasts and push when window is visible
    let sub_engine = Arc::clone(&engine);
    let sub_proxy = proxy.clone();
    rt.spawn(async move {
        let mut rx = sub_engine.subscribe();
        loop {
            match rx.recv().await {
                Ok(()) => {
                    let _ = sub_proxy.send_event(UserEvent::StateDirty);
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                    let _ = sub_proxy.send_event(UserEvent::StateDirty);
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            }
        }
    });

    // Startup non-blocking checks: STORM MINERVA & updates
    let startup_engine = Arc::clone(&engine);
    let startup_check_updates = settings.check_updates;
    rt.spawn(async move {
        let _ = startup_engine.check_minerva_status().await;
        if startup_check_updates {
            let _ = startup_engine.check_updates().await;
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
    let last_push = Arc::new(Mutex::new(Instant::now() - Duration::from_secs(10)));

    event_loop.run(move |event, _, control_flow| {
        let _ = &web_context;
        let _ = &_single_instance;
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            } => {
                if !is_visible && window.is_visible() {
                    is_visible = true;
                    push_full_state_to_webview(&webview, &ctrl.engine);
                    *last_push.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                let close_to_tray = ctrl
                    .engine
                    .settings
                    .read()
                    .unwrap_or_else(|e| e.into_inner())
                    .close_to_tray;
                if close_to_tray && !is_quitting_from_tray {
                    window.set_visible(false);
                    is_visible = false;
                    let _ = webview.evaluate_script(
                        "window.__stormSetHidden && window.__stormSetHidden(true);",
                    );
                } else {
                    {
                        let s = ctrl.engine.settings.read().unwrap_or_else(|e| e.into_inner());
                        let _ = storage::save_settings(&s);
                    }
                    {
                        let m = ctrl.engine.meta.read().unwrap_or_else(|e| e.into_inner());
                        let _ = storage::save_meta_store(&m);
                    }
                    ctrl.tray.destroy();
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(ue) => match ue {
                UserEvent::UiReady => {
                    if !shown_once {
                        shown_once = true;
                        if !start_hidden_to_tray {
                            window.set_visible(true);
                            window.set_focus();
                            is_visible = true;
                        }
                    }
                    if is_visible {
                        let _ = webview.evaluate_script(
                            "window.__stormSetHidden && window.__stormSetHidden(false);",
                        );
                        push_full_state_to_webview(&webview, &ctrl.engine);
                        *last_push.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
                    } else {
                        let _ = webview.evaluate_script(
                            "window.__stormSetHidden && window.__stormSetHidden(true);",
                        );
                    }
                    if let Some(arg) = pending_initial_arg.take() {
                        ctrl.handle_external_arg(&arg);
                    }
                }
                UserEvent::ShowWindow => {
                    shown_once = true;
                    window.set_visible(true);
                    window.set_minimized(false);
                    window.set_focus();
                    is_visible = true;
                    let _ = webview.evaluate_script(
                        "window.__stormSetHidden && window.__stormSetHidden(false);",
                    );
                    push_full_state_to_webview(&webview, &ctrl.engine);
                    *last_push.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
                }
                UserEvent::HideToTray => {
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
                    window.set_maximized(!window.is_maximized());
                }
                UserEvent::DragWindow => {
                    let _ = window.drag_window();
                }
                UserEvent::ApplyWindowMode {
                    compact,
                    always_on_top,
                } => {
                    apply_window_mode(&window, compact, always_on_top);
                }
                UserEvent::ApplyAppearance { theme, accent } => {
                    apply_dwm_attributes(win_hwnd, &theme, &accent);
                }
                UserEvent::StateDirty => {
                    if !is_visible {
                        return;
                    }
                    let should_push = {
                        let mut guard = last_push.lock().unwrap_or_else(|e| e.into_inner());
                        if guard.elapsed() >= Duration::from_millis(250) {
                            *guard = Instant::now();
                            true
                        } else {
                            false
                        }
                    };
                    if should_push {
                        push_full_state_to_webview(&webview, &ctrl.engine);
                    }
                }
                UserEvent::PushStateNow => {
                    if !is_visible {
                        return;
                    }
                    *last_push.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
                    push_full_state_to_webview(&webview, &ctrl.engine);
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
                UserEvent::TaskbarUpdate {
                    done,
                    total,
                    state,
                    tip,
                } => {
                    taskbar.set_progress(done, total, state);
                    taskbar.set_tooltip(&tip);
                    ctrl.tray.update_tooltip(&tip);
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
                        push_full_state_to_webview(&webview, &ctrl.engine);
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
                    TrayAction::Exit => {
                        is_quitting_from_tray = true;
                        let _ = ctrl.proxy.send_event(UserEvent::ExitApp);
                    }
                },
                UserEvent::ExitApp => {
                    is_quitting_from_tray = true;
                    {
                        let s = ctrl.engine.settings.read().unwrap_or_else(|e| e.into_inner());
                        let _ = storage::save_settings(&s);
                    }
                    {
                        let m = ctrl.engine.meta.read().unwrap_or_else(|e| e.into_inner());
                        let _ = storage::save_meta_store(&m);
                    }
                    ctrl.tray.destroy();
                    *control_flow = ControlFlow::Exit;
                }
            },
            _ => {}
        }
    });
}
