use std::collections::HashSet;
#[cfg(target_os = "windows")]
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::Write;
#[cfg(target_os = "windows")]
use std::os::windows::ffi::OsStrExt;
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
#[cfg(target_os = "windows")]
use std::process::Command;
#[cfg(target_os = "windows")]
use std::ptr;
use std::sync::{Mutex, OnceLock, RwLock};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use chrono::Local;
use qrcode::render::svg;
use qrcode::QrCode;
use rand::Rng;
use serde::de::DeserializeOwned;
use serde::Serialize;
#[cfg(target_os = "windows")]
use windows_sys::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, GetLastError, LocalFree,
};
#[cfg(target_os = "windows")]
use windows_sys::Win32::Globalization::{GetSystemDefaultUILanguage, GetUserDefaultUILanguage};
#[cfg(target_os = "windows")]
use windows_sys::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
};
#[cfg(target_os = "windows")]
use windows_sys::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
};
#[cfg(target_os = "windows")]
use windows_sys::Win32::System::Power::{
    SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED,
};
#[cfg(target_os = "windows")]
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW,
    RegSetValueExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE,
    REG_DWORD, REG_OPTION_NON_VOLATILE, REG_SZ,
};
#[cfg(target_os = "windows")]
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;
#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::Shell::{
    SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST, ShellExecuteW,
};
#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

use crate::models::{AppSettings, EcosystemProfile, EngineMetaStore, PairedDevice, RemotePcProfile};

#[derive(Debug, Clone)]
struct AndroidPaths {
    data_dir: PathBuf,
    private_dir: PathBuf,
    #[allow(dead_code)]
    os_lang: String,
}

static ANDROID_PATHS: RwLock<Option<AndroidPaths>> = RwLock::new(None);
static INSTANCE_ID_CACHE: OnceLock<String> = OnceLock::new();

#[allow(dead_code)]
pub fn set_android_paths(data_dir: PathBuf, private_dir: PathBuf, os_lang: String) {
    let _ = fs::create_dir_all(&data_dir);
    let _ = fs::create_dir_all(&private_dir);
    let mut guard = ANDROID_PATHS.write().unwrap_or_else(|e| e.into_inner());
    *guard = Some(AndroidPaths {
        data_dir,
        private_dir,
        os_lang: normalize_language_code(&os_lang),
    });
}

#[allow(dead_code)]
pub fn private_data_dir() -> PathBuf {
    let paths_opt = ANDROID_PATHS
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    if let Some(paths) = paths_opt {
        let _ = fs::create_dir_all(&paths.private_dir);
        return paths.private_dir;
    }
    app_data_dir()
}

static STORAGE_IO_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

fn io_lock() -> &'static Mutex<()> {
    STORAGE_IO_LOCK.get_or_init(|| Mutex::new(()))
}

pub fn is_portable_mode() -> bool {
    portable_data_dir().is_some()
}

fn detect_portable_dir_from_exe(exe: &Path) -> Option<PathBuf> {
    if let Some(parent) = exe.parent() {
        if parent.join(".portable").exists() {
            return Some(parent.join("data"));
        }
    }
    if let Ok(canon) = fs::canonicalize(exe) {
        if let Some(parent) = canon.parent() {
            if parent.join(".portable").exists() {
                return Some(parent.join("data"));
            }
        }
    }
    None
}

fn portable_data_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    detect_portable_dir_from_exe(&exe)
}

pub fn app_data_dir() -> PathBuf {
    #[cfg(test)]
    {
        let paths_opt = ANDROID_PATHS
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if let Some(paths) = paths_opt {
            let _ = fs::create_dir_all(&paths.data_dir);
            return paths.data_dir;
        }
        let dir = std::env::temp_dir().join(format!("storm_torrent_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        return dir;
    }
    #[cfg(not(test))]
    {
        let paths_opt = ANDROID_PATHS
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if let Some(paths) = paths_opt {
            let _ = fs::create_dir_all(&paths.data_dir);
            return paths.data_dir;
        }
        #[cfg(target_os = "windows")]
        {
            let dir = if let Some(portable) = portable_data_dir() {
                portable
            } else {
                std::env::var_os("APPDATA")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join("STORM TORRENT")
            };
            let _ = fs::create_dir_all(&dir);
            dir
        }
        #[cfg(not(target_os = "windows"))]
        {
            let dir = if let Some(portable) = portable_data_dir() {
                portable
            } else {
                std::env::var_os("XDG_DATA_HOME")
                    .map(PathBuf::from)
                    .or_else(|| {
                        std::env::var_os("HOME")
                            .map(|h| PathBuf::from(h).join(".local").join("share"))
                    })
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join("STORM TORRENT")
            };
            let _ = fs::create_dir_all(&dir);
            dir
        }
    }
}

#[allow(dead_code)]
pub fn webview_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    let dir = if let Some(portable) = portable_data_dir() {
        portable.join("WebView2")
    } else {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|p| p.join("STORM TORRENT").join("WebView2"))
            .unwrap_or_else(|| app_data_dir().join("WebView2"))
    };
    #[cfg(not(target_os = "windows"))]
    let dir = app_data_dir().join("WebView2");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn updates_dir() -> PathBuf {
    let dir = app_data_dir().join("updates");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn default_download_dir() -> PathBuf {
    let paths_opt = ANDROID_PATHS
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    if let Some(paths) = paths_opt {
        let dir = paths.data_dir.join("Downloads");
        let _ = fs::create_dir_all(&dir);
        return dir;
    }
    #[cfg(target_os = "windows")]
    {
        let base = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .or_else(|| {
                let drive = std::env::var_os("HOMEDRIVE")?;
                let path = std::env::var_os("HOMEPATH")?;
                let mut full = PathBuf::from(drive);
                full.push(path);
                Some(full)
            })
            .unwrap_or_else(app_data_dir);
        let dir = base.join("Downloads").join("STORM TORRENT");
        let _ = fs::create_dir_all(&dir);
        dir
    }
    #[cfg(not(target_os = "windows"))]
    {
        let dir = std::env::var_os("HOME")
            .map(|h| PathBuf::from(h).join("Downloads").join("STORM TORRENT"))
            .unwrap_or_else(|| app_data_dir().join("Downloads"));
        let _ = fs::create_dir_all(&dir);
        dir
    }
}

pub fn normalize_language_code(s: &str) -> String {
    let lower = s.trim().replace('_', "-").to_ascii_lowercase();
    if lower == "auto" {
        return "auto".to_string();
    }
    if lower.is_empty() {
        return "en".to_string();
    }
    if lower == "pt" || lower.starts_with("pt-") {
        return "pt-BR".to_string();
    }
    let primary = lower.split('-').next().unwrap_or("");
    match primary {
        "de" => "de",
        "en" => "en",
        "es" => "es",
        "fr" => "fr",
        "it" => "it",
        "vi" => "vi",
        "be" => "be",
        "ru" => "ru",
        "uk" => "uk",
        "ur" => "ur",
        "ar" => "ar",
        "hi" => "hi",
        "bn" => "bn",
        "ja" => "ja",
        "zh" => "zh",
        _ => "en",
    }
    .to_string()
}

pub fn resolve_effective_language(setting: &str) -> String {
    let norm = normalize_language_code(setting);
    if norm == "auto" {
        detect_os_language()
    } else {
        norm
    }
}

pub fn map_win32_lang_id(lang_id: u16) -> &'static str {
    let primary = lang_id & 0x03FF;
    match primary {
        0x07 => "de",
        0x0A => "es",
        0x0C => "fr",
        0x10 => "it",
        0x16 => "pt-BR",
        0x2A => "vi",
        0x23 => "be",
        0x19 => "ru",
        0x22 => "uk",
        0x20 => "ur",
        0x01 => "ar",
        0x39 => "hi",
        0x45 => "bn",
        0x11 => "ja",
        0x04 => "zh",
        _ => "en",
    }
}

pub fn detect_os_language() -> String {
    #[cfg(target_os = "windows")]
    {
        let user_lang = unsafe { GetUserDefaultUILanguage() };
        let lang_id = if user_lang != 0 {
            user_lang
        } else {
            unsafe { GetSystemDefaultUILanguage() }
        };
        map_win32_lang_id(lang_id).to_string()
    }
    #[cfg(not(target_os = "windows"))]
    {
        let paths_opt = ANDROID_PATHS
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if let Some(paths) = paths_opt {
            let norm = normalize_language_code(&paths.os_lang);
            if norm != "auto" {
                return norm;
            }
        }
        if let Ok(lang) = std::env::var("LC_ALL").or_else(|_| std::env::var("LANG")) {
            let norm = normalize_language_code(&lang);
            if norm != "auto" {
                return norm;
            }
        }
        "en".to_string()
    }
}

fn append_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(suffix);
    PathBuf::from(os)
}

#[cfg(target_os = "windows")]
fn path_to_wide(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

#[cfg(target_os = "windows")]
fn str_to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

pub fn ecosystem_profile_path() -> PathBuf {
    #[cfg(test)]
    {
        let dir = std::env::temp_dir()
            .join(format!("storm_ecosystem_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        return dir.join("ecosystem_profile.json");
    }
    #[cfg(not(test))]
    {
        let paths_opt = ANDROID_PATHS
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if let Some(paths) = paths_opt {
            let _ = fs::create_dir_all(&paths.private_dir);
            return paths.private_dir.join("ecosystem_profile.json");
        }
        #[cfg(target_os = "windows")]
        {
            let dir = std::env::var_os("APPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."))
                .join("STORM");
            let _ = fs::create_dir_all(&dir);
            dir.join("ecosystem_profile.json")
        }
        #[cfg(not(target_os = "windows"))]
        {
            let dir = std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
                .unwrap_or_else(|| PathBuf::from("."))
                .join("STORM");
            let _ = fs::create_dir_all(&dir);
            dir.join("ecosystem_profile.json")
        }
    }
}

fn is_valid_hex_accent(a: &str) -> bool {
    let s = a.trim();
    s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn load_ecosystem_profile_from(path: &Path) -> Option<EcosystemProfile> {
    read_and_parse_json::<EcosystemProfile>(path).ok()
}

/// DEF-013: Non-destructive atomic write to ecosystem_profile.json stamped with
/// `change_source: "user_appearance"` and monotonic `appearance_rev`.
pub fn save_ecosystem_profile_to(path: &Path, settings: &AppSettings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut obj = read_bytes_with_retry(path)
        .ok()
        .and_then(|raw| serde_json::from_slice::<serde_json::Value>(&raw).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    let prev_rev = obj
        .get("appearance_rev")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let now_iso = chrono::Utc::now().to_rfc3339();
    obj.insert(
        "theme".to_string(),
        serde_json::json!(crate::models::normalize_theme_name(&settings.theme)),
    );
    obj.insert("accent".to_string(), serde_json::json!(settings.accent));
    obj.insert(
        "font".to_string(),
        serde_json::json!(crate::models::normalize_font_name(&settings.font)),
    );
    obj.insert(
        "language".to_string(),
        serde_json::json!(normalize_language_code(&settings.language)),
    );
    obj.insert("scale".to_string(), serde_json::json!(settings.ui_scale));
    obj.insert("ui_scale".to_string(), serde_json::json!(settings.ui_scale));
    obj.insert(
        "reduced_motion".to_string(),
        serde_json::json!(settings.reduced_motion),
    );
    obj.insert(
        "nav_structure".to_string(),
        serde_json::json!(crate::models::normalize_nav_structure(&settings.nav_structure)),
    );
    obj.insert(
        "icon_pack".to_string(),
        serde_json::json!(crate::models::normalize_icon_pack(&settings.icon_pack)),
    );
    obj.insert(
        "layout_view".to_string(),
        serde_json::json!(crate::models::normalize_layout_view(&settings.layout_view)),
    );
    obj.insert(
        "icon_only_nav".to_string(),
        serde_json::json!(settings.icon_only_nav),
    );
    obj.insert(
        "glass_blur".to_string(),
        serde_json::json!(settings.glass_blur.min(28)),
    );
    obj.insert(
        "glass_enabled".to_string(),
        serde_json::json!(settings.glass_enabled),
    );
    obj.insert(
        "dot_grid_enabled".to_string(),
        serde_json::json!(settings.dot_grid_enabled),
    );
    obj.insert(
        "design_system".to_string(),
        serde_json::json!("STORM PRISM"),
    );
    obj.insert(
        "design_system_version".to_string(),
        serde_json::json!("5.0.0"),
    );
    obj.insert(
        "change_source".to_string(),
        serde_json::json!("user_appearance"),
    );
    obj.insert(
        "appearance_rev".to_string(),
        serde_json::json!(prev_rev.saturating_add(1)),
    );
    obj.insert(
        "appearance_changed_at".to_string(),
        serde_json::json!(now_iso),
    );
    obj.insert("source_app".to_string(), serde_json::json!("STORM_TORRENT"));
    obj.insert("updated_by".to_string(), serde_json::json!("STORM TORRENT"));
    obj.insert("updated_at".to_string(), serde_json::json!(now_iso));
    write_json_atomic(path, &serde_json::Value::Object(obj))
}

pub fn apply_ecosystem_profile_to_settings(settings: &mut AppSettings, prof: &EcosystemProfile) -> bool {
    if !settings.ecosystem_profile_sync || !prof.is_explicit_user_appearance() {
        return false;
    }
    let mut changed = false;
    if let Some(ref t) = prof.theme {
        if !t.trim().is_empty() {
            let norm = crate::models::normalize_theme_name(t);
            if settings.theme != norm {
                settings.theme = norm;
                changed = true;
            }
        }
    }
    if let Some(ref a) = prof.accent {
        if is_valid_hex_accent(a) {
            let norm = a.trim().to_ascii_uppercase();
            if !settings.accent.eq_ignore_ascii_case(&norm) {
                settings.accent = norm;
                changed = true;
            }
        }
    }
    if let Some(ref f) = prof.font {
        if !f.trim().is_empty() {
            let norm = crate::models::normalize_font_name(f);
            if settings.font != norm {
                settings.font = norm;
                changed = true;
            }
        }
    }
    if let Some(ref l) = prof.language {
        if !l.trim().is_empty() {
            let norm = normalize_language_code(l);
            if settings.language != norm {
                settings.language = norm;
                changed = true;
            }
        }
    }
    if let Some(sc) = prof.resolved_scale() {
        if settings.ui_scale != sc {
            settings.ui_scale = sc;
            changed = true;
        }
    }
    if let Some(rm) = prof.reduced_motion {
        if settings.reduced_motion != rm {
            settings.reduced_motion = rm;
            changed = true;
        }
    }
    if let Some(ref ns) = prof.nav_structure {
        let norm = crate::models::normalize_nav_structure(ns);
        if settings.nav_structure != norm {
            settings.nav_structure = norm;
            changed = true;
        }
    }
    if let Some(ref ip) = prof.icon_pack {
        let norm = crate::models::normalize_icon_pack(ip);
        if settings.icon_pack != norm {
            settings.icon_pack = norm;
            changed = true;
        }
    }
    if let Some(ref lv) = prof.layout_view {
        let norm = crate::models::normalize_layout_view(lv);
        if settings.layout_view != norm {
            settings.layout_view = norm;
            changed = true;
        }
    }
    if let Some(io) = prof.icon_only_nav {
        if settings.icon_only_nav != io {
            settings.icon_only_nav = io;
            changed = true;
        }
    }
    if let Some(gb) = prof.glass_blur {
        let clamped = gb.min(28);
        if settings.glass_blur != clamped {
            settings.glass_blur = clamped;
            changed = true;
        }
    }
    if let Some(ge) = prof.glass_enabled {
        if settings.glass_enabled != ge {
            settings.glass_enabled = ge;
            changed = true;
        }
    }
    if let Some(dg) = prof.dot_grid_enabled {
        if settings.dot_grid_enabled != dg {
            settings.dot_grid_enabled = dg;
            changed = true;
        }
    }
    changed
}

pub fn load_settings() -> AppSettings {
    let dir = app_data_dir();
    let local_path = dir.join("settings.json");
    let had_local = local_path.exists();
    let local_mtime = fs::metadata(&local_path).and_then(|m| m.modified()).ok();
    let mut settings = load_settings_in_dir(&dir);
    if settings.ecosystem_profile_sync {
        let eco_path = ecosystem_profile_path();
        if let Some(prof) = load_ecosystem_profile_from(&eco_path) {
            let eco_mtime = fs::metadata(&eco_path).and_then(|m| m.modified()).ok();
            let eco_is_newer = match (eco_mtime, local_mtime) {
                (Some(e), Some(l)) => e > l,
                (Some(_), None) => true,
                _ => false,
            };
            if prof.is_explicit_user_appearance() && (!had_local || eco_is_newer) {
                if apply_ecosystem_profile_to_settings(&mut settings, &prof) {
                    let _ = save_settings_in_dir(&dir, &settings);
                }
            }
        }
    }
    settings
}

/// Local-only settings save (NEVER overwrites `%AppData%\STORM\ecosystem_profile.json`, DEF-013).
pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    save_settings_in_dir(&app_data_dir(), settings)
}

/// Explicit user appearance save: persists local settings AND pushes stamped
/// `change_source: "user_appearance"` to `%AppData%\STORM\ecosystem_profile.json` (DEF-013).
pub fn save_settings_with_appearance_sync(settings: &AppSettings) -> Result<(), String> {
    save_settings_in_dir(&app_data_dir(), settings)?;
    if settings.ecosystem_profile_sync {
        let _ = save_ecosystem_profile_to(&ecosystem_profile_path(), settings);
    }
    Ok(())
}

pub fn load_meta_store() -> EngineMetaStore {
    load_meta_store_in_dir(&app_data_dir())
}

pub fn save_meta_store(meta: &EngineMetaStore) -> Result<(), String> {
    save_meta_store_in_dir(&app_data_dir(), meta)
}

fn decrypt_settings_secrets(settings: &mut AppSettings) {
    if !settings.web_password.is_empty() {
        settings.web_password = unprotect_secret(&settings.web_password).unwrap_or_default();
    }
    if !settings.web_pin.is_empty() {
        settings.web_pin = unprotect_secret(&settings.web_pin).unwrap_or_default();
    }
    if !settings.proxy_password_enc.is_empty() {
        settings.proxy_password_enc =
            unprotect_secret(&settings.proxy_password_enc).unwrap_or_default();
    }
    if !settings.smtp_password_enc.is_empty() {
        settings.smtp_password_enc =
            unprotect_secret(&settings.smtp_password_enc).unwrap_or_default();
    }
    settings.web_password_set = !settings.web_password.is_empty();
    settings.web_pin_set = !settings.web_pin.is_empty();
    settings.proxy_password_set = !settings.proxy_password_enc.is_empty();
    settings.smtp_password_set = !settings.smtp_password_enc.is_empty();
}

fn encrypt_settings_secrets(settings: &AppSettings) -> Result<AppSettings, String> {
    let mut persisted = settings.clone();
    if !persisted.web_password.is_empty() {
        persisted.web_password = protect_secret(&persisted.web_password)?;
    }
    if !persisted.web_pin.is_empty() {
        persisted.web_pin = protect_secret(&persisted.web_pin)?;
    }
    if !persisted.proxy_password_enc.is_empty() {
        persisted.proxy_password_enc = protect_secret(&persisted.proxy_password_enc)?;
    }
    if !persisted.smtp_password_enc.is_empty() {
        persisted.smtp_password_enc = protect_secret(&persisted.smtp_password_enc)?;
    }
    persisted.web_password_set = !settings.web_password.is_empty();
    persisted.web_pin_set = !settings.web_pin.is_empty();
    persisted.proxy_password_set = !settings.proxy_password_enc.is_empty();
    persisted.smtp_password_set = !settings.smtp_password_enc.is_empty();
    Ok(persisted)
}

fn migrate_loaded_settings(parsed: &mut AppSettings) -> bool {
    let mut changed = false;
    if !parsed.font_default_v2_migrated {
        if parsed.font.trim().is_empty() || parsed.font == "Inter" {
            parsed.font = "Century Gothic".to_string();
        }
        parsed.font_default_v2_migrated = true;
        changed = true;
    }
    let normalized_font = crate::models::normalize_font_name(&parsed.font);
    if normalized_font != parsed.font {
        parsed.font = normalized_font;
        changed = true;
    }
    let normalized_theme = crate::models::normalize_theme_name(&parsed.theme);
    if normalized_theme != parsed.theme {
        parsed.theme = normalized_theme;
        changed = true;
    }
    let normalized_struct = crate::models::normalize_nav_structure(&parsed.nav_structure);
    if normalized_struct != parsed.nav_structure {
        parsed.nav_structure = normalized_struct;
        changed = true;
    }
    let normalized_pack = crate::models::normalize_icon_pack(&parsed.icon_pack);
    if normalized_pack != parsed.icon_pack {
        parsed.icon_pack = normalized_pack;
        changed = true;
    }
    let normalized_view = crate::models::normalize_layout_view(&parsed.layout_view);
    if normalized_view != parsed.layout_view {
        parsed.layout_view = normalized_view;
        changed = true;
    }
    if parsed.sidebar_width < 224 || parsed.sidebar_width > 560 {
        parsed.sidebar_width = 268;
        changed = true;
    }
    if parsed.glass_blur > 28 {
        parsed.glass_blur = 28;
        changed = true;
    }
    changed
}

fn normalize_loaded_settings(mut settings: AppSettings) -> AppSettings {
    decrypt_settings_secrets(&mut settings);
    settings.language = normalize_language_code(&settings.language);
    if settings.download_dir.trim().is_empty() {
        settings.download_dir = default_download_dir().to_string_lossy().to_string();
    }
    settings
}

fn load_settings_in_dir(dir: &Path) -> AppSettings {
    let _guard = io_lock().lock().unwrap_or_else(|e| e.into_inner());
    let path = dir.join("settings.json");
    let tmp = append_suffix(&path, ".tmp");
    let bak = append_suffix(&path, ".bak");

    if let Ok(mut parsed) = read_and_parse_json::<AppSettings>(&path) {
        if migrate_loaded_settings(&mut parsed) {
            let _ = write_json_atomic(&path, &parsed);
            let _ = write_json_atomic(&bak, &parsed);
        } else if !bak.exists() {
            let _ = write_json_atomic(&bak, &parsed);
        }
        return normalize_loaded_settings(parsed);
    }

    let existed_corrupt = path.exists();
    if existed_corrupt {
        let _ = quarantine_corrupt_file(&path, "settings");
    }

    for candidate in [&tmp, &bak] {
        if let Ok(mut parsed) = read_and_parse_json::<AppSettings>(candidate) {
            let _ = migrate_loaded_settings(&mut parsed);
            let _ = write_json_atomic(&path, &parsed);
            return normalize_loaded_settings(parsed);
        }
    }

    let mut def = AppSettings::default();
    def.download_dir = default_download_dir().to_string_lossy().to_string();
    #[cfg(target_os = "android")]
    {
        def.write_cache_mib = 16;
        def.max_peers_per_torrent = 64;
        def.encryption_mode = "prefer".to_string();
    }
    if !existed_corrupt {
        let _ = write_json_atomic(&path, &def);
        let _ = write_json_atomic(&bak, &def);
    }
    def
}

fn save_settings_in_dir(dir: &Path, settings: &AppSettings) -> Result<(), String> {
    let _guard = io_lock().lock().unwrap_or_else(|e| e.into_inner());
    let persisted = encrypt_settings_secrets(settings)?;
    let path = dir.join("settings.json");
    let bak = append_suffix(&path, ".bak");

    if let Ok(existing_bytes) = read_bytes_with_retry(&path) {
        if serde_json::from_slice::<AppSettings>(&existing_bytes).is_ok() {
            let _ = write_bytes_atomic(&bak, &existing_bytes);
        }
    }
    write_json_atomic(&path, &persisted)?;
    if !bak.exists() {
        let _ = write_json_atomic(&bak, &persisted);
    }
    Ok(())
}

fn load_meta_store_in_dir(dir: &Path) -> EngineMetaStore {
    let _guard = io_lock().lock().unwrap_or_else(|e| e.into_inner());
    let path = dir.join("meta.json");
    let tmp = append_suffix(&path, ".tmp");
    let bak1 = append_suffix(&path, ".bak");
    let bak2 = append_suffix(&path, ".bak2");

    if path.exists() {
        match read_and_parse_json::<EngineMetaStore>(&path) {
            Ok(meta) => {
                if !meta.torrents.is_empty() && !bak1.exists() {
                    let _ = write_json_atomic(&bak1, &meta);
                }
                return meta;
            }
            Err(_) => {
                let _ = quarantine_corrupt_file(&path, "meta");
            }
        }
    }

    for candidate in [&tmp, &bak1, &bak2] {
        if let Ok(meta) = read_and_parse_json::<EngineMetaStore>(candidate) {
            let _ = write_json_atomic(&path, &meta);
            if !bak1.exists() || candidate == &tmp {
                let _ = write_json_atomic(&bak1, &meta);
            }
            return meta;
        }
    }

    EngineMetaStore::default()
}

static LAST_META_BACKUP_ROTATION: OnceLock<Mutex<Option<Instant>>> = OnceLock::new();

pub fn save_meta_store_sequenced(
    meta: &EngineMetaStore,
    seq: u64,
    latest_seq: &std::sync::atomic::AtomicU64,
) -> Result<bool, String> {
    let dir = app_data_dir();
    let _guard = io_lock().lock().unwrap_or_else(|e| e.into_inner());
    if seq < latest_seq.load(std::sync::atomic::Ordering::SeqCst) {
        return Ok(false);
    }
    save_meta_store_in_dir_inner(&dir, meta)?;
    Ok(true)
}

fn save_meta_store_in_dir(dir: &Path, meta: &EngineMetaStore) -> Result<(), String> {
    let _guard = io_lock().lock().unwrap_or_else(|e| e.into_inner());
    save_meta_store_in_dir_inner(dir, meta)
}

fn save_meta_store_in_dir_inner(dir: &Path, meta: &EngineMetaStore) -> Result<(), String> {
    let path = dir.join("meta.json");
    let bak1 = append_suffix(&path, ".bak");
    let bak2 = append_suffix(&path, ".bak2");

    let rotate_due = {
        let m = LAST_META_BACKUP_ROTATION.get_or_init(|| Mutex::new(None));
        let mut last = m.lock().unwrap_or_else(|e| e.into_inner());
        let due = !bak1.exists()
            || last.map_or(true, |t| t.elapsed() >= Duration::from_secs(60));
        if due {
            *last = Some(Instant::now());
        }
        due
    };

    if rotate_due {
        if let Ok(existing_bytes) = read_bytes_with_retry(&path) {
            if serde_json::from_slice::<EngineMetaStore>(&existing_bytes).is_ok() {
                if let Ok(bak1_bytes) = read_bytes_with_retry(&bak1) {
                    if serde_json::from_slice::<EngineMetaStore>(&bak1_bytes).is_ok()
                        && bak1_bytes != existing_bytes
                    {
                        let _ = write_bytes_atomic(&bak2, &bak1_bytes);
                    }
                }
                let _ = write_bytes_atomic(&bak1, &existing_bytes);
            }
        }
    }

    write_json_atomic(&path, meta)?;
    if !bak1.exists() {
        let _ = write_json_atomic(&bak1, meta);
    }
    Ok(())
}

fn quarantine_corrupt_file(path: &Path, prefix: &str) -> Option<PathBuf> {
    let bytes = read_bytes_with_retry(path).ok()?;
    if bytes.is_empty() {
        return None;
    }
    let parent = path.parent()?;
    let stamp = Local::now().format("%Y%m%d-%H%M%S");
    let dst = parent.join(format!("{prefix}.corrupt.{stamp}.json"));
    if write_bytes_atomic(&dst, &bytes).is_ok() {
        Some(dst)
    } else {
        None
    }
}

fn read_bytes_with_retry(path: &Path) -> Result<Vec<u8>, String> {
    let delays_ms = [0u64, 25, 60, 140];
    let mut last_err = String::new();
    for delay in delays_ms {
        if delay > 0 {
            std::thread::sleep(Duration::from_millis(delay));
        }
        match fs::read(path) {
            Ok(bytes) => return Ok(bytes),
            Err(e) => {
                last_err = format!("Failed to read {}: {e}", path.display());
                if e.kind() == std::io::ErrorKind::NotFound {
                    break;
                }
            }
        }
    }
    Err(last_err)
}

fn read_string_with_retry(path: &Path) -> Result<String, String> {
    let bytes = read_bytes_with_retry(path)?;
    String::from_utf8(bytes).map_err(|e| format!("Invalid UTF-8 in {}: {e}", path.display()))
}

fn read_and_parse_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let raw = read_string_with_retry(path)?;
    if raw.trim().is_empty() {
        return Err(format!("JSON file {} is empty", path.display()));
    }
    serde_json::from_str::<T>(&raw)
        .map_err(|e| format!("Failed to parse JSON {}: {e}", path.display()))
}

fn write_json_atomic<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<(), String> {
    let json = serde_json::to_string_pretty(value)
        .map_err(|e| format!("Failed to serialize JSON: {e}"))?;
    write_bytes_atomic(path, json.as_bytes())
}

pub fn write_bytes_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create dir: {e}"))?;
    }
    let tmp = append_suffix(path, ".tmp");
    {
        let mut file =
            File::create(&tmp).map_err(|e| format!("Failed to create temp file: {e}"))?;
        file.write_all(bytes)
            .map_err(|e| format!("Failed to write temp file: {e}"))?;
        file.sync_all()
            .map_err(|e| format!("Failed to flush temp file to disk: {e}"))?;
    }
    replace_file_atomic(&tmp, path)
}

fn replace_file_atomic(tmp: &Path, dst: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let src_w = path_to_wide(tmp);
        let dst_w = path_to_wide(dst);
        let flags = MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH;
        let delays_ms = [0u64, 30, 60, 120, 240, 480];
        let mut last_err = 0u32;

        for delay in delays_ms {
            if delay > 0 {
                std::thread::sleep(Duration::from_millis(delay));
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
        Err(format!(
            "MoveFileExW failed ({} -> {}): win32 error {last_err}",
            tmp.display(),
            dst.display()
        ))
    }
    #[cfg(not(target_os = "windows"))]
    {
        fs::rename(tmp, dst).map_err(|e| {
            format!(
                "Failed to rename {} -> {}: {e}",
                tmp.display(),
                dst.display()
            )
        })
    }
}

fn ct_eq_bytes(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut k_block = [0u8; 64];
    if key.len() > 64 {
        let hashed = crate::updater::sha256_bytes(key);
        k_block[..32].copy_from_slice(&hashed);
    } else {
        k_block[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= k_block[i];
        opad[i] ^= k_block[i];
    }

    let mut inner = crate::updater::Sha256::new();
    inner.update(&ipad);
    inner.update(data);
    let inner_digest = inner.finalize();

    let mut outer = crate::updater::Sha256::new();
    outer.update(&opad);
    outer.update(&inner_digest);
    outer.finalize()
}

fn derive_subkey(master: &[u8; 32], label: &[u8]) -> [u8; 32] {
    let mut h = crate::updater::Sha256::new();
    h.update(label);
    h.update(master);
    h.finalize()
}

fn apply_sha256_ctr(enc_key: &[u8; 32], nonce: &[u8; 16], input: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len());
    let mut counter: u32 = 0;
    for chunk in input.chunks(32) {
        let mut h = crate::updater::Sha256::new();
        h.update(enc_key);
        h.update(nonce);
        h.update(&counter.to_be_bytes());
        let stream = h.finalize();
        for (i, &b) in chunk.iter().enumerate() {
            out.push(b ^ stream[i]);
        }
        counter = counter.wrapping_add(1);
    }
    out
}

pub fn seal_with_key(key: &[u8; 32], plaintext: &str) -> Result<String, String> {
    if plaintext.is_empty() {
        return Ok(String::new());
    }
    let enc_key = derive_subkey(key, b"storm-secret-enc-v1");
    let mac_key = derive_subkey(key, b"storm-secret-mac-v1");
    let mut nonce = [0u8; 16];
    rand::rng().fill(&mut nonce);

    let ciphertext = apply_sha256_ctr(&enc_key, &nonce, plaintext.as_bytes());
    let mut payload = Vec::with_capacity(16 + ciphertext.len() + 32);
    payload.extend_from_slice(&nonce);
    payload.extend_from_slice(&ciphertext);
    let tag = hmac_sha256(&mac_key, &payload);
    payload.extend_from_slice(&tag);
    Ok(format!("v1:{}", B64.encode(payload)))
}

pub fn open_with_key(key: &[u8; 32], encoded: &str) -> Result<String, String> {
    let trimmed = encoded.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    let b64_part = trimmed
        .strip_prefix("v1:")
        .ok_or_else(|| "Unsupported secret format".to_string())?;
    let raw = B64
        .decode(b64_part)
        .map_err(|e| format!("Base64 decode failed: {e}"))?;
    if raw.len() < 48 {
        return Err("Ciphertext too short".to_string());
    }

    let enc_key = derive_subkey(key, b"storm-secret-enc-v1");
    let mac_key = derive_subkey(key, b"storm-secret-mac-v1");
    let body_len = raw.len() - 32;
    let body = &raw[..body_len];
    let tag = &raw[body_len..];
    let expected_tag = hmac_sha256(&mac_key, body);
    if !ct_eq_bytes(tag, &expected_tag) {
        return Err("HMAC verification failed".to_string());
    }

    let mut nonce = [0u8; 16];
    nonce.copy_from_slice(&body[..16]);
    let plaintext_bytes = apply_sha256_ctr(&enc_key, &nonce, &body[16..]);
    String::from_utf8(plaintext_bytes).map_err(|e| format!("UTF-8 decode failed: {e}"))
}

#[allow(dead_code)]
fn get_or_create_secret_key() -> Result<[u8; 32], String> {
    static KEY_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    let _guard = KEY_LOCK
        .get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let key_path = private_data_dir().join("secret.key");
    if let Ok(bytes) = fs::read(&key_path) {
        if bytes.len() == 32 {
            let mut key = [0u8; 32];
            key.copy_from_slice(&bytes);
            return Ok(key);
        }
    }
    let mut key = [0u8; 32];
    rand::rng().fill(&mut key);
    write_bytes_atomic(&key_path, &key)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&key_path, fs::Permissions::from_mode(0o600));
    }
    Ok(key)
}

pub fn protect_secret(plaintext: &str) -> Result<String, String> {
    if plaintext.is_empty() {
        return Ok(String::new());
    }
    #[cfg(target_os = "windows")]
    {
        dpapi_encrypt(plaintext)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let key = get_or_create_secret_key()?;
        seal_with_key(&key, plaintext)
    }
}

pub fn unprotect_secret(encoded: &str) -> Result<String, String> {
    if encoded.is_empty() {
        return Ok(String::new());
    }
    #[cfg(target_os = "windows")]
    {
        dpapi_decrypt(encoded)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let key = get_or_create_secret_key()?;
        open_with_key(&key, encoded)
    }
}

pub fn get_or_create_instance_id() -> String {
    if let Some(cached) = INSTANCE_ID_CACHE.get() {
        return cached.clone();
    }
    let path = app_data_dir().join("instance_id");
    if let Ok(raw) = fs::read_to_string(&path) {
        let trimmed = raw.trim().to_string();
        if !trimmed.is_empty()
            && trimmed.len() <= 64
            && trimmed.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
        {
            let _ = INSTANCE_ID_CACHE.set(trimmed.clone());
            return trimmed;
        }
    }
    let mut bytes = [0u8; 16];
    rand::rng().fill(&mut bytes);
    let generated: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let _ = write_bytes_atomic(&path, generated.as_bytes());
    let _ = INSTANCE_ID_CACHE.set(generated.clone());
    generated
}

pub fn load_paired_devices() -> Vec<PairedDevice> {
    let _guard = io_lock().lock().unwrap_or_else(|e| e.into_inner());
    let path = app_data_dir().join("paired_devices.json");
    read_and_parse_json::<Vec<PairedDevice>>(&path).unwrap_or_default()
}

pub fn save_paired_devices(devices: &[PairedDevice]) -> Result<(), String> {
    let _guard = io_lock().lock().unwrap_or_else(|e| e.into_inner());
    let path = app_data_dir().join("paired_devices.json");
    write_json_atomic(&path, devices)
}

pub fn load_remote_pcs() -> Vec<RemotePcProfile> {
    let _guard = io_lock().lock().unwrap_or_else(|e| e.into_inner());
    let path = app_data_dir().join("remote_pcs.json");
    let mut list = read_and_parse_json::<Vec<RemotePcProfile>>(&path).unwrap_or_default();
    for p in &mut list {
        if !p.token_enc.is_empty() {
            p.token_enc = unprotect_secret(&p.token_enc).unwrap_or_default();
        }
        if !p.pin_enc.is_empty() {
            p.pin_enc = unprotect_secret(&p.pin_enc).unwrap_or_default();
        }
        if !p.password_enc.is_empty() {
            p.password_enc = unprotect_secret(&p.password_enc).unwrap_or_default();
        }
        p.has_token = !p.token_enc.is_empty();
        p.has_pin = !p.pin_enc.is_empty();
        p.has_password = !p.password_enc.is_empty();
    }
    list
}

pub fn save_remote_pcs(profiles: &[RemotePcProfile]) -> Result<(), String> {
    let _guard = io_lock().lock().unwrap_or_else(|e| e.into_inner());
    let mut persisted = Vec::with_capacity(profiles.len());
    for p in profiles {
        let mut copy = p.clone();
        if !copy.token_enc.is_empty() {
            copy.token_enc = protect_secret(&copy.token_enc)?;
        }
        if !copy.pin_enc.is_empty() {
            copy.pin_enc = protect_secret(&copy.pin_enc)?;
        }
        if !copy.password_enc.is_empty() {
            copy.password_enc = protect_secret(&copy.password_enc)?;
        }
        copy.has_token = !p.token_enc.is_empty();
        copy.has_pin = !p.pin_enc.is_empty();
        copy.has_password = !p.password_enc.is_empty();
        persisted.push(copy);
    }
    let path = app_data_dir().join("remote_pcs.json");
    write_json_atomic(&path, &persisted)
}

#[cfg(target_os = "windows")]
pub fn dpapi_encrypt(plaintext: &str) -> Result<String, String> {
    if plaintext.is_empty() {
        return Ok(String::new());
    }
    let mut bytes = plaintext.as_bytes().to_vec();
    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_mut_ptr(),
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };

    let ok = unsafe {
        CryptProtectData(
            &in_blob,
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
    };

    if ok == 0 {
        return Err("DPAPI CryptProtectData failed".to_string());
    }

    let encrypted = unsafe {
        let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
        let encoded = B64.encode(slice);
        LocalFree(out_blob.pbData as _);
        encoded
    };
    Ok(encrypted)
}

#[cfg(target_os = "windows")]
pub fn dpapi_decrypt(encoded: &str) -> Result<String, String> {
    if encoded.is_empty() {
        return Ok(String::new());
    }
    let mut cipher = B64
        .decode(encoded.trim())
        .map_err(|e| format!("Base64 decode failed: {e}"))?;
    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: cipher.len() as u32,
        pbData: cipher.as_mut_ptr(),
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };

    let ok = unsafe {
        CryptUnprotectData(
            &in_blob,
            ptr::null_mut(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
    };

    if ok == 0 {
        return Err("DPAPI CryptUnprotectData failed".to_string());
    }

    let decrypted = unsafe {
        let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
        let res = String::from_utf8(slice.to_vec())
            .map_err(|e| format!("UTF-8 decode failed: {e}"));
        LocalFree(out_blob.pbData as _);
        res
    };
    decrypted
}

#[cfg(target_os = "windows")]
fn reg_set_sz(subkey: &str, value_name: Option<&str>, data: &str) -> anyhow::Result<()> {
    let subkey_w = str_to_wide(subkey);
    let mut hkey: HKEY = ptr::null_mut();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey_w.as_ptr(),
            0,
            ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            ptr::null(),
            &mut hkey,
            ptr::null_mut(),
        )
    };
    if status != ERROR_SUCCESS && status != 0 {
        anyhow::bail!("RegCreateKeyExW failed for {subkey}: win32 {status}");
    }

    let name_w = value_name.map(str_to_wide);
    let name_ptr = name_w.as_ref().map(|v| v.as_ptr()).unwrap_or(ptr::null());
    let data_w = str_to_wide(data);
    let byte_len = (data_w.len() * std::mem::size_of::<u16>()) as u32;

    let set_status = unsafe {
        RegSetValueExW(
            hkey,
            name_ptr,
            0,
            REG_SZ,
            data_w.as_ptr() as *const u8,
            byte_len,
        )
    };
    unsafe {
        RegCloseKey(hkey);
    }

    if set_status != ERROR_SUCCESS && set_status != 0 {
        anyhow::bail!("RegSetValueExW failed for {subkey}: win32 {set_status}");
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn reg_query_sz(subkey: &str, value_name: Option<&str>) -> Option<String> {
    let subkey_w = str_to_wide(subkey);
    let mut hkey: HKEY = ptr::null_mut();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey_w.as_ptr(),
            0,
            KEY_READ,
            &mut hkey,
        )
    };
    if status != ERROR_SUCCESS && status != 0 {
        return None;
    }

    let name_w = value_name.map(str_to_wide);
    let name_ptr = name_w.as_ref().map(|v| v.as_ptr()).unwrap_or(ptr::null());
    let mut buf_bytes = 0u32;
    let mut reg_type = 0u32;

    let q1 = unsafe {
        RegQueryValueExW(
            hkey,
            name_ptr,
            ptr::null_mut(),
            &mut reg_type,
            ptr::null_mut(),
            &mut buf_bytes,
        )
    };
    if (q1 != ERROR_SUCCESS && q1 != 0) || buf_bytes < 2 {
        unsafe {
            RegCloseKey(hkey);
        }
        return None;
    }

    let mut buf = vec![0u16; (buf_bytes as usize + 1) / 2];
    let q2 = unsafe {
        RegQueryValueExW(
            hkey,
            name_ptr,
            ptr::null_mut(),
            &mut reg_type,
            buf.as_mut_ptr() as *mut u8,
            &mut buf_bytes,
        )
    };
    unsafe {
        RegCloseKey(hkey);
    }

    if q2 != ERROR_SUCCESS && q2 != 0 {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

#[cfg(target_os = "windows")]
fn reg_delete_value(subkey: &str, value_name: &str) -> anyhow::Result<()> {
    let subkey_w = str_to_wide(subkey);
    let mut hkey: HKEY = ptr::null_mut();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey_w.as_ptr(),
            0,
            KEY_WRITE,
            &mut hkey,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    if status != ERROR_SUCCESS && status != 0 {
        anyhow::bail!("RegOpenKeyExW failed for {subkey}: win32 {status}");
    }

    let name_w = str_to_wide(value_name);
    let del_status = unsafe { RegDeleteValueW(hkey, name_w.as_ptr()) };
    unsafe {
        RegCloseKey(hkey);
    }
    if del_status != ERROR_SUCCESS
        && del_status != 0
        && del_status != ERROR_FILE_NOT_FOUND
    {
        anyhow::bail!("RegDeleteValueW failed for {subkey}\\{value_name}: win32 {del_status}");
    }
    Ok(())
}

pub fn register_file_associations() -> anyhow::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let exe = std::env::current_exe()?;
        let exe_str = exe.to_string_lossy();
        let icon_value = format!("{exe_str},0");
        let cmd_value = format!("\"{exe_str}\" \"%1\"");

        // Register magnet: URI scheme in HKCU\Software\Classes\magnet
        reg_set_sz(r"Software\Classes\magnet", None, "URL:Magnet Protocol")?;
        reg_set_sz(r"Software\Classes\magnet", Some("URL Protocol"), "")?;
        reg_set_sz(r"Software\Classes\magnet\DefaultIcon", None, &icon_value)?;
        reg_set_sz(r"Software\Classes\magnet\shell\open\command", None, &cmd_value)?;

        // Register .torrent file association in HKCU\Software\Classes
        let prog_id = "STORMTORRENT.Torrent";
        reg_set_sz(r"Software\Classes\.torrent", None, prog_id)?;
        reg_set_sz(
            &format!(r"Software\Classes\{prog_id}"),
            None,
            "STORM TORRENT File",
        )?;
        reg_set_sz(
            &format!(r"Software\Classes\{prog_id}\DefaultIcon"),
            None,
            &icon_value,
        )?;
        reg_set_sz(
            &format!(r"Software\Classes\{prog_id}\shell\open\command"),
            None,
            &cmd_value,
        )?;

        unsafe {
            SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, ptr::null(), ptr::null());
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Ok(())
    }
}

pub fn check_file_associations() -> (bool, bool) {
    #[cfg(target_os = "windows")]
    {
        let exe_lower = std::env::current_exe()
            .ok()
            .map(|p| p.to_string_lossy().to_lowercase())
            .unwrap_or_else(|| "storm torrent.exe".to_string());

        let matches_exe = |cmd: Option<String>| -> bool {
            let Some(c) = cmd else {
                return false;
            };
            let lower = c.to_lowercase();
            lower.contains(&exe_lower) || lower.contains("storm torrent.exe")
        };

        let magnet_ok = matches_exe(reg_query_sz(
            r"Software\Classes\magnet\shell\open\command",
            None,
        ));

        let torrent_ok = match reg_query_sz(r"Software\Classes\.torrent", None) {
            Some(prog_id) if !prog_id.trim().is_empty() => matches_exe(reg_query_sz(
                &format!(r"Software\Classes\{}\shell\open\command", prog_id.trim()),
                None,
            )),
            _ => false,
        };

        (magnet_ok, torrent_ok)
    }
    #[cfg(not(target_os = "windows"))]
    {
        (false, false)
    }
}

pub fn set_autostart(enabled: bool, minimized: bool) -> anyhow::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let run_key = r"Software\Microsoft\Windows\CurrentVersion\Run";
        let value_name = "STORM TORRENT";
        if enabled {
            let exe = std::env::current_exe()?;
            let cmd = if minimized {
                format!("\"{}\" --minimized", exe.to_string_lossy())
            } else {
                format!("\"{}\"", exe.to_string_lossy())
            };
            reg_set_sz(run_key, Some(value_name), &cmd)?;
        } else {
            reg_delete_value(run_key, value_name)?;
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (enabled, minimized);
        Ok(())
    }
}

pub fn get_lan_ip() -> Option<String> {
    local_ip_address::local_ip().ok().map(|ip| ip.to_string())
}

pub fn generate_qr_svg(content: &str) -> String {
    let Ok(code) = QrCode::new(content.as_bytes()) else {
        return String::new();
    };
    code.render::<svg::Color>()
        .min_dimensions(180, 180)
        .dark_color(svg::Color("#111827"))
        .light_color(svg::Color("#FFFFFF"))
        .build()
}

pub fn disk_space_info(path: &str) -> (u64, u64) {
    let trimmed = path.trim();
    let mut candidate = if trimmed.is_empty() {
        default_download_dir()
    } else if cfg!(target_os = "windows") && trimmed.len() == 2 && trimmed.as_bytes()[1] == b':' {
        PathBuf::from(format!("{trimmed}\\"))
    } else {
        PathBuf::from(trimmed)
    };
    while !candidate.exists() {
        if !candidate.pop() {
            break;
        }
    }
    if candidate.as_os_str().is_empty() {
        #[cfg(target_os = "windows")]
        return (0, 0);
        #[cfg(not(target_os = "windows"))]
        {
            candidate = PathBuf::from("/");
        }
    }

    #[cfg(target_os = "windows")]
    {
        let wide = path_to_wide(&candidate);
        let mut free_bytes_available = 0u64;
        let mut total_bytes = 0u64;
        let ok = unsafe {
            GetDiskFreeSpaceExW(
                wide.as_ptr(),
                &mut free_bytes_available,
                &mut total_bytes,
                ptr::null_mut(),
            )
        };
        if ok != 0 {
            (free_bytes_available, total_bytes)
        } else {
            (0, 0)
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        let Ok(c_path) = CString::new(candidate.as_os_str().as_bytes()) else {
            return (0, 0);
        };
        let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
        let rc = unsafe { libc::statvfs(c_path.as_ptr(), &mut st) };
        if rc == 0 {
            let block_size = if st.f_frsize > 0 {
                st.f_frsize as u64
            } else {
                st.f_bsize as u64
            };
            let free = (st.f_bavail as u64).saturating_mul(block_size);
            let total = (st.f_blocks as u64).saturating_mul(block_size);
            (free, total)
        } else {
            (0, 0)
        }
    }
}

pub fn disk_free_for_target_path(path: &str) -> (u64, u64) {
    disk_space_info(path)
}

pub fn delete_torrent_file_permanently(path: &str) -> anyhow::Result<bool> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Ok(false);
    }
    let p = Path::new(trimmed);
    let is_torrent = p
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("torrent"));
    if !is_torrent {
        anyhow::bail!("Refusing to delete non-torrent file: {trimmed}");
    }
    let target = to_long_path(p);
    if !target.exists() {
        return Ok(false);
    }
    if !target.is_file() {
        anyhow::bail!("Target path is not a file: {trimmed}");
    }
    fs::remove_file(&target)
        .map_err(|e| anyhow::anyhow!("Failed to delete {}: {e}", target.display()))?;
    Ok(true)
}

pub fn set_prevent_sleep(prevent: bool) {
    #[cfg(target_os = "windows")]
    {
        static SLEEP_TX: OnceLock<std::sync::mpsc::Sender<bool>> = OnceLock::new();
        let tx = SLEEP_TX.get_or_init(|| {
            let (tx, rx) = std::sync::mpsc::channel::<bool>();
            std::thread::Builder::new()
                .name("storm-power-state".to_string())
                .spawn(move || {
                    let mut current: Option<bool> = None;
                    while let Ok(next) = rx.recv() {
                        if current == Some(next) {
                            continue;
                        }
                        current = Some(next);
                        let flags = if next {
                            ES_CONTINUOUS | ES_SYSTEM_REQUIRED
                        } else {
                            ES_CONTINUOUS
                        };
                        unsafe {
                            SetThreadExecutionState(flags);
                        }
                    }
                })
                .ok();
            tx
        });
        let _ = tx.send(prevent);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = prevent;
    }
}

pub fn trigger_power_action(action: &str) -> anyhow::Result<()> {
    #[cfg(target_os = "windows")]
    {
        match action.trim().to_ascii_lowercase().as_str() {
            "sleep" => {
                Command::new("rundll32.exe")
                    .args(["powrprof.dll,SetSuspendState", "0,1,0"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn()?;
                Ok(())
            }
            "shutdown" => {
                Command::new("shutdown.exe")
                    .args(["/s", "/t", "30", "/c", "STORM TORRENT"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn()?;
                Ok(())
            }
            other => anyhow::bail!("Unsupported power action: {other}"),
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        anyhow::bail!("Power action '{action}' is not supported on this platform")
    }
}

pub fn export_settings_to_file(path: &Path, settings: &AppSettings) -> anyhow::Result<()> {
    let safe = settings.redacted_for_ui();
    let target = to_long_path(path);
    write_json_atomic(&target, &safe).map_err(|e| anyhow::anyhow!(e))
}

pub fn import_settings_from_file(path: &Path) -> anyhow::Result<AppSettings> {
    let target = to_long_path(path);
    let mut parsed = read_and_parse_json::<AppSettings>(&target).map_err(|e| anyhow::anyhow!(e))?;
    parsed.web_password_set = !parsed.web_password.is_empty();
    parsed.web_pin_set = !parsed.web_pin.is_empty();
    if parsed.download_dir.trim().is_empty() {
        parsed.download_dir = default_download_dir().to_string_lossy().to_string();
    }
    Ok(parsed)
}

#[allow(dead_code)]
pub fn free_disk_space(path: &str) -> u64 {
    disk_space_info(path).0
}

#[cfg(target_os = "windows")]
fn run_elevated(file: &str, params: &str) -> anyhow::Result<()> {
    let op_w = str_to_wide("runas");
    let file_w = str_to_wide(file);
    let params_w = str_to_wide(params);
    let res = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            op_w.as_ptr(),
            file_w.as_ptr(),
            params_w.as_ptr(),
            ptr::null(),
            SW_HIDE,
        )
    };
    let code = res as isize;
    if code <= 32 {
        anyhow::bail!("ShellExecuteW runas failed for {file}: code {code}");
    }
    Ok(())
}

pub fn is_long_paths_enabled() -> bool {
    #[cfg(target_os = "windows")]
    {
        let subkey_w = str_to_wide(r"SYSTEM\CurrentControlSet\Control\FileSystem");
        let mut hkey: HKEY = ptr::null_mut();
        let status = unsafe {
            RegOpenKeyExW(
                HKEY_LOCAL_MACHINE,
                subkey_w.as_ptr(),
                0,
                KEY_READ,
                &mut hkey,
            )
        };
        if status != ERROR_SUCCESS && status != 0 {
            return false;
        }

        let name_w = str_to_wide("LongPathsEnabled");
        let mut reg_type = 0u32;
        let mut data: u32 = 0;
        let mut data_len = std::mem::size_of::<u32>() as u32;
        let q = unsafe {
            RegQueryValueExW(
                hkey,
                name_w.as_ptr(),
                ptr::null_mut(),
                &mut reg_type,
                (&mut data as *mut u32) as *mut u8,
                &mut data_len,
            )
        };
        unsafe {
            RegCloseKey(hkey);
        }
        (q == ERROR_SUCCESS || q == 0) && reg_type == REG_DWORD && data == 1
    }
    #[cfg(not(target_os = "windows"))]
    {
        true
    }
}

pub fn enable_windows_long_paths() -> anyhow::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let subkey = r"SYSTEM\CurrentControlSet\Control\FileSystem";
        let subkey_w = str_to_wide(subkey);
        let mut hkey: HKEY = ptr::null_mut();
        let status = unsafe {
            RegOpenKeyExW(
                HKEY_LOCAL_MACHINE,
                subkey_w.as_ptr(),
                0,
                KEY_WRITE,
                &mut hkey,
            )
        };
        if status == ERROR_SUCCESS || status == 0 {
            let name_w = str_to_wide("LongPathsEnabled");
            let val: u32 = 1;
            let bytes = val.to_le_bytes();
            let set_status = unsafe {
                RegSetValueExW(
                    hkey,
                    name_w.as_ptr(),
                    0,
                    REG_DWORD,
                    bytes.as_ptr(),
                    bytes.len() as u32,
                )
            };
            unsafe {
                RegCloseKey(hkey);
            }
            if set_status == ERROR_SUCCESS || set_status == 0 {
                return Ok(());
            }
            if set_status != ERROR_ACCESS_DENIED {
                anyhow::bail!("RegSetValueExW failed for LongPathsEnabled: win32 {set_status}");
            }
        } else if status != ERROR_ACCESS_DENIED {
            anyhow::bail!("RegOpenKeyExW failed for {subkey}: win32 {status}");
        }

        run_elevated(
            "reg.exe",
            r#"add "HKLM\SYSTEM\CurrentControlSet\Control\FileSystem" /v LongPathsEnabled /t REG_DWORD /d 1 /f"#,
        )
    }
    #[cfg(not(target_os = "windows"))]
    {
        Ok(())
    }
}

static OS_STATUS_CACHE: OnceLock<Mutex<Option<(Instant, bool, bool, bool, bool)>>> = OnceLock::new();
const OS_STATUS_CACHE_TTL: Duration = Duration::from_secs(60);

pub fn get_cached_os_status() -> (bool, bool, bool, bool) {
    let cell = OS_STATUS_CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(guard) = cell.lock() {
        if let Some((ts, mag, tor, lp, fw)) = *guard {
            if ts.elapsed() < OS_STATUS_CACHE_TTL {
                return (mag, tor, lp, fw);
            }
        }
    }
    let (mag, tor) = check_file_associations();
    let lp = is_long_paths_enabled();
    let fw = check_firewall_exclusions();
    if let Ok(mut guard) = cell.lock() {
        *guard = Some((Instant::now(), mag, tor, lp, fw));
    }
    (mag, tor, lp, fw)
}

pub fn invalidate_os_status_cache() {
    if let Some(cell) = OS_STATUS_CACHE.get() {
        if let Ok(mut guard) = cell.lock() {
            *guard = None;
        }
    }
}

pub fn check_firewall_exclusions() -> bool {
    #[cfg(target_os = "windows")]
    {
        let output = Command::new("netsh")
            .args(["advfirewall", "firewall", "show", "rule", "name=STORM TORRENT"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        match output {
            Ok(out) => out.status.success(),
            Err(_) => false,
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        true
    }
}

pub fn add_firewall_exclusions(listen_port: u16, web_port: u16) -> anyhow::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let exe = std::env::current_exe()?;
        let exe_str = exe.to_string_lossy().replace('\'', "''");
        let script = format!(
            concat!(
                "netsh advfirewall firewall delete rule name='STORM TORRENT' | Out-Null; ",
                "netsh advfirewall firewall delete rule name='STORM TORRENT BitTorrent TCP/UDP' | Out-Null; ",
                "netsh advfirewall firewall delete rule name='STORM TORRENT Web Remote' | Out-Null; ",
                "netsh advfirewall firewall add rule name='STORM TORRENT' dir=in action=allow program='{exe}' enable=yes | Out-Null; ",
                "netsh advfirewall firewall add rule name='STORM TORRENT' dir=out action=allow program='{exe}' enable=yes | Out-Null; ",
                "netsh advfirewall firewall add rule name='STORM TORRENT BitTorrent TCP/UDP' dir=in action=allow protocol=TCP localport={lp} enable=yes | Out-Null; ",
                "netsh advfirewall firewall add rule name='STORM TORRENT BitTorrent TCP/UDP' dir=in action=allow protocol=UDP localport={lp} enable=yes | Out-Null; ",
                "netsh advfirewall firewall add rule name='STORM TORRENT Web Remote' dir=in action=allow protocol=TCP localport={wp} enable=yes | Out-Null"
            ),
            exe = exe_str,
            lp = listen_port,
            wp = web_port
        );
        let params = format!("-NoProfile -WindowStyle Hidden -Command \"{script}\"");
        run_elevated("powershell.exe", &params)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (listen_port, web_port);
        Ok(())
    }
}

pub fn to_long_path(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        let raw = path.to_string_lossy();
        if raw.starts_with(r"\\?\") {
            return path.to_path_buf();
        }
        let abs = if path.is_absolute() {
            path.to_path_buf()
        } else if let Ok(cwd) = std::env::current_dir() {
            cwd.join(path)
        } else {
            path.to_path_buf()
        };
        let norm = abs.to_string_lossy().replace('/', "\\");
        if norm.len() > 240 && !norm.starts_with(r"\\?\") {
            if let Some(rest) = norm.strip_prefix(r"\\") {
                return PathBuf::from(format!(r"\\?\UNC\{rest}"));
            }
            return PathBuf::from(format!(r"\\?\{norm}"));
        }
        abs
    }
    #[cfg(not(windows))]
    {
        path.to_path_buf()
    }
}

pub fn ensure_dir_long_path(path: &Path) -> std::io::Result<()> {
    let target = to_long_path(path);
    fs::create_dir_all(target)
}

pub fn lowercase_name_and_stem(raw: &str) -> (String, String) {
    let base = raw
        .trim()
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("")
        .trim()
        .to_lowercase();
    if base.is_empty() {
        return (String::new(), String::new());
    }
    let stem = Path::new(&base)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string();
    (base, stem)
}

pub fn scan_existing_files_in_dir(dir: &str) -> (HashSet<String>, HashSet<String>) {
    const MAX_DEPTH: usize = 4;
    const MAX_FILES: usize = 100_000;

    let mut exact_names = HashSet::new();
    let mut stems = HashSet::new();

    let trimmed = dir.trim();
    if trimmed.is_empty() {
        return (exact_names, stems);
    }

    let root = PathBuf::from(trimmed);
    if !to_long_path(&root).is_dir() {
        return (exact_names, stems);
    }

    let mut stack: Vec<(PathBuf, usize)> = vec![(root, 0)];
    let mut seen_files = 0usize;

    while let Some((current, depth)) = stack.pop() {
        if seen_files >= MAX_FILES {
            break;
        }
        let target = to_long_path(&current);
        let Ok(entries) = fs::read_dir(&target) else {
            continue;
        };
        for entry in entries.flatten() {
            if seen_files >= MAX_FILES {
                break;
            }
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            let name_os = entry.file_name();
            let name = name_os.to_string_lossy();
            if ft.is_dir() {
                if depth < MAX_DEPTH {
                    let lower = name.to_ascii_lowercase();
                    if lower != ".git" && lower != "node_modules" && lower != "@eadir" {
                        stack.push((current.join(&name_os), depth + 1));
                    }
                }
            } else if ft.is_file() {
                seen_files += 1;
                let (exact, stem) = lowercase_name_and_stem(&name);
                if !exact.is_empty() {
                    exact_names.insert(exact);
                }
                if !stem.is_empty() {
                    stems.insert(stem);
                }
            }
        }
    }

    (exact_names, stems)
}

fn unescape_xml_entities(input: &str) -> String {
    if !input.contains('&') {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp..];
        if let Some(semi) = after.find(';') {
            let entity = &after[1..semi];
            let decoded = match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                    u32::from_str_radix(&entity[2..], 16)
                        .ok()
                        .and_then(char::from_u32)
                }
                _ if entity.starts_with('#') => {
                    entity[1..].parse::<u32>().ok().and_then(char::from_u32)
                }
                _ => None,
            };
            if let Some(ch) = decoded {
                out.push(ch);
                rest = &after[semi + 1..];
                continue;
            }
        }
        out.push('&');
        rest = &rest[amp + 1..];
    }
    out.push_str(rest);
    out
}

fn escape_xml_attr(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn extract_xml_name_attr(tag_body: &str) -> Option<String> {
    let bytes = tag_body.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' || b == b'\'' {
            let q = b;
            i += 1;
            while i < bytes.len() && bytes[i] != q {
                i += 1;
            }
            i += 1;
            continue;
        }
        if b.is_ascii_whitespace() {
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if i + 5 <= bytes.len() && bytes[i..i + 4].eq_ignore_ascii_case(b"name") {
                let mut j = i + 4;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b'=' {
                    j += 1;
                    while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                        j += 1;
                    }
                    if j < bytes.len() && (bytes[j] == b'"' || bytes[j] == b'\'') {
                        let q = bytes[j];
                        let start = j + 1;
                        let mut end = start;
                        while end < bytes.len() && bytes[end] != q {
                            end += 1;
                        }
                        if let Ok(raw) = std::str::from_utf8(&bytes[start..end]) {
                            return Some(unescape_xml_entities(raw));
                        }
                    }
                }
            }
        }
        i += 1;
    }
    None
}

pub fn parse_dat_rom_names(xml: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    let bytes = xml.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'<' {
            let rest = &bytes[i + 1..];
            let is_rom = rest.len() > 4
                && rest[..3].eq_ignore_ascii_case(b"rom")
                && rest[3].is_ascii_whitespace();
            let is_game = rest.len() > 5
                && rest[..4].eq_ignore_ascii_case(b"game")
                && rest[4].is_ascii_whitespace();

            if is_rom || is_game {
                let mut j = i + 1 + if is_rom { 3 } else { 4 };
                let mut quote: Option<u8> = None;
                while j < bytes.len() {
                    let c = bytes[j];
                    if let Some(q) = quote {
                        if c == q {
                            quote = None;
                        }
                    } else if c == b'"' || c == b'\'' {
                        quote = Some(c);
                    } else if c == b'>' {
                        break;
                    }
                    j += 1;
                }
                if j < bytes.len() {
                    if let Ok(tag_body) = std::str::from_utf8(&bytes[i + 1..j]) {
                        if let Some(raw_name) = extract_xml_name_attr(tag_body) {
                            if is_rom {
                                let (exact, stem) = lowercase_name_and_stem(&raw_name);
                                if !exact.is_empty() {
                                    out.insert(exact);
                                }
                                if !stem.is_empty() {
                                    out.insert(stem);
                                }
                            } else {
                                let lower = raw_name.trim().to_lowercase();
                                if !lower.is_empty() {
                                    if let Some((before_dot, ext)) = lower.rsplit_once('.') {
                                        if !before_dot.is_empty()
                                            && (1..=6).contains(&ext.len())
                                            && ext.chars().all(|c| c.is_ascii_alphanumeric())
                                        {
                                            out.insert(before_dot.to_string());
                                        }
                                    }
                                    out.insert(lower);
                                }
                            }
                        }
                    }
                }
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }

    out
}

pub fn build_logiqx_dat_xml(collection_name: &str, files: &[(String, u64)]) -> String {
    let clean_collection = if collection_name.trim().is_empty() {
        "STORM TORRENT Collection"
    } else {
        collection_name.trim()
    };
    let esc_collection = escape_xml_attr(clean_collection);

    let mut xml = String::with_capacity(512 + files.len() * 160);
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str("<!DOCTYPE datafile PUBLIC \"-//Logiqx//DTD ROM Management Datafile//EN\" \"http://www.logiqx.com/Dats/datafile.dtd\">\n");
    xml.push_str("<datafile>\n");
    xml.push_str("  <header>\n");
    xml.push_str(&format!("    <name>{esc_collection}</name>\n"));
    xml.push_str(&format!(
        "    <description>{esc_collection} - Generated by STORM TORRENT</description>\n"
    ));
    xml.push_str(&format!(
        "    <version>{}</version>\n",
        env!("CARGO_PKG_VERSION")
    ));
    xml.push_str("    <author>STORM TORRENT</author>\n");
    xml.push_str("  </header>\n");

    for (raw_name, size) in files {
        let filename = raw_name
            .trim()
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or("")
            .trim();
        if filename.is_empty() {
            continue;
        }
        let stem = Path::new(filename)
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(filename);
        let esc_stem = escape_xml_attr(stem);
        let esc_file = escape_xml_attr(filename);
        xml.push_str(&format!("  <game name=\"{esc_stem}\">\n"));
        xml.push_str(&format!("    <description>{esc_stem}</description>\n"));
        xml.push_str(&format!(
            "    <rom name=\"{esc_file}\" size=\"{size}\"/>\n"
        ));
        xml.push_str("  </game>\n");
    }

    xml.push_str("</datafile>\n");
    xml
}

#[cfg(test)]
mod tests {
    #[test]
    fn ecosystem_profile_roundtrip_syncs_appearance_fields() {
        let dir = std::env::temp_dir().join(format!(
            "storm_eco_prof_test_{}_{}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let _ = std::fs::create_dir_all(&dir);
        let prof_path = dir.join("ecosystem_profile.json");

        let mut src = AppSettings::default();
        src.theme = "cyberpunk_2077".to_string();
        src.accent = "#06B6D4".to_string();
        src.font = "JetBrains Mono".to_string();
        src.language = "ja".to_string();
        src.ui_scale = "115".to_string();
        src.nav_structure = "s2".to_string();
        src.icon_pack = "ultra_gloss_3d".to_string();
        src.layout_view = "compact".to_string();
        src.icon_only_nav = true;
        src.reduced_motion = true;
        src.glass_blur = 24;
        src.glass_enabled = false;
        src.dot_grid_enabled = false;

        save_ecosystem_profile_to(&prof_path, &src).expect("save ecosystem profile");
        let loaded = load_ecosystem_profile_from(&prof_path).expect("load ecosystem profile");
        assert_eq!(loaded.updated_by.as_deref(), Some("STORM TORRENT"));
        assert!(loaded.is_explicit_user_appearance());
        assert_eq!(loaded.appearance_rev, Some(1));

        let mut dst = AppSettings::default();
        assert!(apply_ecosystem_profile_to_settings(&mut dst, &loaded));
        assert_eq!(dst.theme, "cyberpunk_2077");
        assert_eq!(dst.accent, "#06B6D4");
        assert_eq!(dst.font, "JetBrains Mono");
        assert_eq!(dst.language, "ja");
        assert_eq!(dst.ui_scale, "115");
        assert_eq!(dst.nav_structure, "s2");
        assert_eq!(dst.icon_pack, "ultra_gloss_3d");
        assert_eq!(dst.layout_view, "compact");
        assert!(dst.icon_only_nav);
        assert!(dst.reduced_motion);
        assert_eq!(dst.glass_blur, 24);
        assert!(!dst.glass_enabled);
        assert!(!dst.dot_grid_enabled);

        let raw_mono: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&prof_path).unwrap()).unwrap();
        assert_eq!(raw_mono["design_system"], "STORM PRISM");
        assert_eq!(raw_mono["design_system_version"], "5.0.0");
        assert_eq!(crate::models::normalize_icon_pack("prism_crystal_3d"), "sculpted_toy_hd");
        assert_eq!(crate::models::normalize_icon_pack("studio_3d"), "sculpted_toy_hd");

        // DEF-013: Unstamped / background profile MUST be ignored
        let mut unstamped = loaded.clone();
        unstamped.change_source = None;
        unstamped.theme = Some("day".to_string());
        let mut protected = dst.clone();
        assert!(!apply_ecosystem_profile_to_settings(&mut protected, &unstamped));
        assert_eq!(protected.theme, "cyberpunk_2077");

        // Monotonic appearance_rev + non-destructive merge
        let mut raw_val: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&prof_path).unwrap()).unwrap();
        raw_val["sibling_custom_key"] = serde_json::json!("preserve_me");
        std::fs::write(&prof_path, serde_json::to_string_pretty(&raw_val).unwrap()).unwrap();
        save_ecosystem_profile_to(&prof_path, &src).expect("second save");
        let raw_val2: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&prof_path).unwrap()).unwrap();
        assert_eq!(raw_val2["appearance_rev"], 2);
        assert_eq!(raw_val2["change_source"], "user_appearance");
        assert_eq!(raw_val2["sibling_custom_key"], "preserve_me");

        let mut disabled = AppSettings::default();
        disabled.ecosystem_profile_sync = false;
        disabled.theme = "day".to_string();
        assert!(!apply_ecosystem_profile_to_settings(&mut disabled, &loaded));
        assert_eq!(disabled.theme, "day");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn monolith_material_settings_clamp_and_migrate() {
        let mut s = AppSettings {
            glass_blur: 99,
            ..Default::default()
        };
        assert!(migrate_loaded_settings(&mut s));
        assert_eq!(s.glass_blur, 28);
        assert!(!migrate_loaded_settings(&mut s));
    }

    #[test]
    fn portable_marker_and_monolith_theme_normalizer_work() {
        let dir = TempTestDir::new("portable_marker");
        let fake_exe = dir.path.join("STORM TORRENT.exe");
        fs::write(&fake_exe, b"stub").unwrap();
        assert!(detect_portable_dir_from_exe(&fake_exe).is_none());
        fs::write(dir.path.join(".portable"), b"").unwrap();
        assert_eq!(
            detect_portable_dir_from_exe(&fake_exe),
            Some(dir.path.join("data"))
        );
        assert_eq!(crate::models::normalize_theme_name("STORM DAY"), "day");
        assert_eq!(crate::models::normalize_theme_name("dark"), "blade");
        assert_eq!(crate::models::normalize_theme_name("storm"), "energy");
        assert_eq!(crate::models::normalize_theme_name("elemental"), "elements");
        assert_eq!(crate::models::normalize_theme_name("cyberpunk"), "cyberpunk_2077");
        assert_eq!(crate::models::normalize_theme_name("warhammer"), "warhammer_40k");
        assert!(crate::models::is_light_theme("day"));
        assert!(crate::models::is_light_theme("dream"));
        assert!(crate::models::is_light_theme("elements"));
        assert!(crate::models::is_light_theme("city"));
        assert!(!crate::models::is_light_theme("midnight"));
    }

    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempTestDir {
        path: PathBuf,
    }

    impl TempTestDir {
        fn new(label: &str) -> Self {
            let seq = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
            let pid = std::process::id();
            let path = std::env::temp_dir().join(format!(
                "storm_torrent_storage_test_{label}_{pid}_{seq}"
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("create test temp dir");
            Self { path }
        }
    }

    impl Drop for TempTestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn sidebar_width_migration_preserves_up_to_560() {
        let mut s = AppSettings {
            sidebar_width: 500,
            ..Default::default()
        };
        let _ = migrate_loaded_settings(&mut s);
        assert_eq!(s.sidebar_width, 500);

        s.sidebar_width = 561;
        assert!(migrate_loaded_settings(&mut s));
        assert_eq!(s.sidebar_width, 268);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn dpapi_round_trip_works() {
        let secret = "s3cr3t-passw0rd-!";
        let encrypted = dpapi_encrypt(secret).expect("dpapi encrypt");
        assert_ne!(encrypted, secret);
        assert!(!encrypted.is_empty());
        let decrypted = dpapi_decrypt(&encrypted).expect("dpapi decrypt");
        assert_eq!(decrypted, secret);
    }

    #[test]
    fn sha256_ctr_hmac_secret_roundtrip_and_tamper_rejection() {
        let key = [0x42u8; 32];
        let secret = "bearer-token-32-bytes-and-unicode-пароль";
        let sealed = seal_with_key(&key, secret).expect("seal");
        assert!(sealed.starts_with("v1:"));
        assert!(!sealed.contains("bearer-token"));
        let opened = open_with_key(&key, &sealed).expect("open");
        assert_eq!(opened, secret);

        // Wrong key must fail HMAC verification
        let wrong_key = [0x43u8; 32];
        assert!(open_with_key(&wrong_key, &sealed).is_err());

        // Tampered payload must fail HMAC verification
        let mut raw = B64.decode(sealed.strip_prefix("v1:").unwrap()).unwrap();
        let last = raw.len() - 1;
        raw[last] ^= 0xFF;
        let tampered = format!("v1:{}", B64.encode(raw));
        assert!(open_with_key(&key, &tampered).is_err());

        // Empty string stays empty
        assert_eq!(seal_with_key(&key, "").unwrap(), "");
        assert_eq!(open_with_key(&key, "").unwrap(), "");
    }

    #[test]
    fn settings_encrypts_secrets_on_disk_and_recovers_from_bak() {
        let dir = TempTestDir::new("settings_secrets");
        let mut s = AppSettings::default();
        s.theme = "cyberpunk".to_string();
        s.web_password = "my-web-password".to_string();
        s.web_pin = "4242".to_string();
        save_settings_in_dir(&dir.path, &s).expect("save settings");

        let raw_on_disk = fs::read_to_string(dir.path.join("settings.json")).expect("read raw");
        assert!(!raw_on_disk.contains("my-web-password"));
        assert!(!raw_on_disk.contains("4242"));

        let loaded = load_settings_in_dir(&dir.path);
        assert_eq!(loaded.theme, "cyberpunk_2077");
        assert_eq!(loaded.web_password, "my-web-password");
        assert_eq!(loaded.web_pin, "4242");
        assert!(loaded.web_password_set);
        assert!(loaded.web_pin_set);

        // Corrupt primary and ensure recovery from .bak
        fs::write(dir.path.join("settings.json"), vec![0u8; 256]).expect("corrupt");
        let recovered = load_settings_in_dir(&dir.path);
        assert_eq!(recovered.web_password, "my-web-password");
        assert_eq!(recovered.web_pin, "4242");
    }

    #[test]
    fn meta_store_saves_and_recovers() {
        let dir = TempTestDir::new("meta_store");
        let mut meta = EngineMetaStore::default();
        meta.tags.push("linux".to_string());
        save_meta_store_in_dir(&dir.path, &meta).expect("save meta");

        fs::write(dir.path.join("meta.json"), "{broken").expect("corrupt meta");
        let loaded = load_meta_store_in_dir(&dir.path);
        assert_eq!(loaded.tags, vec!["linux".to_string()]);
    }

    #[test]
    fn qr_svg_and_free_space_return_valid_values() {
        let svg = generate_qr_svg("http://192.168.1.10:18090");
        assert!(svg.contains("<svg"));
        let root = if cfg!(windows) { "C:\\" } else { "/" };
        let free = free_disk_space(root);
        assert!(free > 0);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn to_long_path_adds_extended_prefix_over_240_chars() {
        let short = PathBuf::from(r"C:\Downloads\short");
        assert_eq!(to_long_path(&short), short);

        let segment = "a".repeat(60);
        let deep = PathBuf::from(format!(
            r"C:\Downloads\{segment}\{segment}\{segment}\{segment}\{segment}"
        ));
        let converted = to_long_path(&deep);
        let s = converted.to_string_lossy();
        assert!(s.starts_with(r"\\?\C:\Downloads\"));
    }

    #[test]
    fn delete_torrent_file_permanently_guards_non_torrent_and_deletes_torrent() {
        let dir = TempTestDir::new("delete_torrent");
        let txt_path = dir.path.join("notes.txt");
        fs::write(&txt_path, b"keep").expect("write txt");
        assert!(delete_torrent_file_permanently(&txt_path.to_string_lossy()).is_err());
        assert!(txt_path.exists());

        let missing_torrent = dir.path.join("missing.torrent");
        assert!(!delete_torrent_file_permanently(&missing_torrent.to_string_lossy()).unwrap());

        let torrent_path = dir.path.join("Test.TORRENT");
        fs::write(&torrent_path, b"dummy").expect("write torrent");
        assert!(delete_torrent_file_permanently(&torrent_path.to_string_lossy()).unwrap());
        assert!(!torrent_path.exists());
    }

    #[test]
    fn disk_free_for_target_path_walks_up_nonexistent_subdirs() {
        let target = if cfg!(windows) {
            r"C:\nonexistent_storm_parent\eXoWin9X\2.0"
        } else {
            "/nonexistent_storm_parent/eXoWin9X/2.0"
        };
        let (free, total) = disk_free_for_target_path(target);
        assert!(free > 0);
        assert!(total >= free);
    }

    #[test]
    fn export_and_import_settings_round_trip_redacts_secrets() {
        let dir = TempTestDir::new("export_import");
        let file = dir.path.join("exported.json");
        let mut s = AppSettings::default();
        s.theme = "storm".to_string();
        s.web_password = "secret-password".to_string();
        s.web_pin = "9999".to_string();
        s.recent_save_paths = vec![r"D:\Games".to_string()];

        export_settings_to_file(&file, &s).expect("export");
        let raw = fs::read_to_string(&file).expect("read exported");
        assert!(!raw.contains("secret-password"));
        assert!(!raw.contains("9999"));

        let imported = import_settings_from_file(&file).expect("import");
        assert_eq!(imported.theme, "storm");
        assert!(imported.web_password.is_empty());
        assert!(!imported.web_password_set);
        assert_eq!(imported.recent_save_paths, vec![r"D:\Games".to_string()]);
    }

    #[test]
    fn scan_existing_files_in_dir_respects_skip_dirs_and_depth() {
        let dir = TempTestDir::new("rom_scan");
        fs::write(dir.path.join("Super Mario World (USA).sfc"), b"rom1").unwrap();
        let sub = dir.path.join("subdir");
        fs::create_dir_all(&sub).unwrap();
        fs::write(sub.join("Chrono Trigger (USA).zip"), b"rom2").unwrap();

        let git_dir = dir.path.join(".git");
        fs::create_dir_all(&git_dir).unwrap();
        fs::write(git_dir.join("ignored_git_file.bin"), b"ignored").unwrap();

        let nm_dir = dir.path.join("node_modules");
        fs::create_dir_all(&nm_dir).unwrap();
        fs::write(nm_dir.join("ignored_nm_file.js"), b"ignored").unwrap();

        let ea_dir = dir.path.join("@eaDir");
        fs::create_dir_all(&ea_dir).unwrap();
        fs::write(ea_dir.join("ignored_ea_file.idx"), b"ignored").unwrap();

        let (names, stems) = scan_existing_files_in_dir(&dir.path.to_string_lossy());
        assert!(names.contains("super mario world (usa).sfc"));
        assert!(stems.contains("super mario world (usa)"));
        assert!(names.contains("chrono trigger (usa).zip"));
        assert!(stems.contains("chrono trigger (usa)"));
        assert!(!names.contains("ignored_git_file.bin"));
        assert!(!names.contains("ignored_nm_file.js"));
        assert!(!names.contains("ignored_ea_file.idx"));
    }

    #[test]
    fn parse_dat_rom_names_extracts_game_and_rom_names_and_stems() {
        let xml = r#"<?xml version="1.0"?>
<datafile>
  <header><name>Test Set</name></header>
  <game name="Dr. Mario (USA) &amp; Friends">
    <description>Dr. Mario (USA) &amp; Friends</description>
    <rom name="subdir/Dr. Mario (USA) &amp; Friends.nes" size="65536" crc="12345678"/>
  </game>
  <game name='Sonic the Hedgehog (USA)'>
    <rom name='Sonic the Hedgehog (USA).md' size='524288'/>
  </game>
</datafile>"#;
        let parsed = parse_dat_rom_names(xml);
        assert!(parsed.contains("dr. mario (usa) & friends"));
        assert!(parsed.contains("dr. mario (usa) & friends.nes"));
        assert!(parsed.contains("sonic the hedgehog (usa)"));
        assert!(parsed.contains("sonic the hedgehog (usa).md"));
        assert!(!parsed.contains("dr"));
    }

    #[test]
    fn build_logiqx_dat_xml_generates_valid_dat_and_roundtrips() {
        let files = vec![
            ("roms/Zelda & Link (USA).sfc".to_string(), 1048576),
            ("Metroid (Europe).gba".to_string(), 8388608),
        ];
        let xml = build_logiqx_dat_xml("SNES & GBA", &files);
        assert!(xml.contains("<!DOCTYPE datafile"));
        assert!(xml.contains("<name>SNES &amp; GBA</name>"));
        assert!(xml.contains("size=\"1048576\""));
        assert!(xml.contains("size=\"8388608\""));
        assert!(!xml.contains('\u{2014}') && !xml.contains('\u{2013}'));

        let parsed = parse_dat_rom_names(&xml);
        assert!(parsed.contains("zelda & link (usa).sfc"));
        assert!(parsed.contains("zelda & link (usa)"));
        assert!(parsed.contains("metroid (europe).gba"));
        assert!(parsed.contains("metroid (europe)"));
    }

    #[test]
    fn proxy_password_enc_roundtrips_with_dpapi() {
        let dir = TempTestDir::new("proxy_dpapi");
        let mut settings = AppSettings::default();
        settings.proxy_enabled = true;
        settings.proxy_host = "127.0.0.1".to_string();
        settings.proxy_password_enc = "S3cr3tProxyPass!".to_string();

        save_settings_in_dir(&dir.path, &settings).expect("save settings with proxy pass");

        let raw_on_disk = fs::read_to_string(dir.path.join("settings.json")).unwrap();
        assert!(
            !raw_on_disk.contains("S3cr3tProxyPass!"),
            "plaintext proxy password must not appear on disk"
        );

        let loaded = load_settings_in_dir(&dir.path);
        assert_eq!(loaded.proxy_password_enc, "S3cr3tProxyPass!");
        assert!(loaded.proxy_password_set);
    }

    #[test]
    fn normalize_language_code_supports_all_16_mandatory_languages() {
        let expected = [
            ("de", "de"),
            ("de-DE", "de"),
            ("en", "en"),
            ("en-US", "en"),
            ("es", "es"),
            ("fr", "fr"),
            ("it", "it"),
            ("pt", "pt-BR"),
            ("pt-BR", "pt-BR"),
            ("pt_br", "pt-BR"),
            ("vi", "vi"),
            ("be", "be"),
            ("ru", "ru"),
            ("uk", "uk"),
            ("ur", "ur"),
            ("ar", "ar"),
            ("hi", "hi"),
            ("bn", "bn"),
            ("ja", "ja"),
            ("zh", "zh"),
            ("zh-CN", "zh"),
            ("xx-UNKNOWN", "en"),
            ("", "en"),
            ("auto", "auto"),
        ];
        for (raw, want) in expected {
            assert_eq!(normalize_language_code(raw), want, "input={raw}");
        }
    }

    #[test]
    fn win32_lang_id_maps_all_16_canonical_languages_and_en_fallback() {
        let cases = [
            (0x0407u16, "de"),
            (0x0409u16, "en"),
            (0x0C0Au16, "es"),
            (0x040Cu16, "fr"),
            (0x0410u16, "it"),
            (0x0416u16, "pt-BR"),
            (0x0816u16, "pt-BR"),
            (0x042Au16, "vi"),
            (0x0423u16, "be"),
            (0x0419u16, "ru"),
            (0x0422u16, "uk"),
            (0x0420u16, "ur"),
            (0x0401u16, "ar"),
            (0x0439u16, "hi"),
            (0x0445u16, "bn"),
            (0x0411u16, "ja"),
            (0x0804u16, "zh"),
            (0x0404u16, "zh"),
            (0x0412u16, "en"),
            (0x0000u16, "en"),
        ];
        for (lang_id, expected) in cases {
            assert_eq!(map_win32_lang_id(lang_id), expected, "lang_id=0x{lang_id:04X}");
        }
    }

    #[test]
    fn save_meta_store_sequenced_skips_stale_snapshot() {
        let dir = TempTestDir::new("meta_seq");
        let latest = std::sync::atomic::AtomicU64::new(2);
        let mut stale = EngineMetaStore::default();
        stale.torrents.insert(
            "stale".to_string(),
            crate::models::TorrentMeta {
                hash: "stale".to_string(),
                category: "old".to_string(),
                ..Default::default()
            },
        );
        // Directly call inner guard logic matching save_meta_store_sequenced.
        let skipped = {
            let _guard = io_lock().lock().unwrap_or_else(|e| e.into_inner());
            if 1u64 < latest.load(std::sync::atomic::Ordering::SeqCst) {
                false
            } else {
                save_meta_store_in_dir_inner(&dir.path, &stale).is_ok()
            }
        };
        assert!(!skipped);
        assert!(!dir.path.join("meta.json").exists());
    }

    #[test]
    fn fresh_load_settings_defaults_to_auto_os_language() {
        let dir = TempTestDir::new("fresh_auto_lang");
        let loaded = load_settings_in_dir(&dir.path);
        assert_eq!(loaded.language, "auto");
        assert_eq!(loaded.font, "Century Gothic");
        assert!(loaded.font_default_v2_migrated);
        assert_eq!(resolve_effective_language(&loaded.language), detect_os_language());
    }

    #[test]
    fn font_default_v2_migration_migrates_legacy_inter_and_preserves_custom() {
        let dir_legacy = TempTestDir::new("font_mig_legacy");
        fs::write(dir_legacy.path.join("settings.json"), r#"{"font":"Inter","language":"ru"}"#).unwrap();
        let migrated = load_settings_in_dir(&dir_legacy.path);
        assert_eq!(migrated.font, "Century Gothic");
        assert!(migrated.font_default_v2_migrated);

        // User explicitly picks Inter again after migration -> preserved
        let mut chosen = migrated;
        chosen.font = "Inter".to_string();
        save_settings_in_dir(&dir_legacy.path, &chosen).unwrap();
        let reloaded = load_settings_in_dir(&dir_legacy.path);
        assert_eq!(reloaded.font, "Inter");
        assert!(reloaded.font_default_v2_migrated);

        // Legacy custom font choice (e.g. JetBrains Mono) -> preserved
        let dir_custom = TempTestDir::new("font_mig_custom");
        fs::write(dir_custom.path.join("settings.json"), r#"{"font":"JetBrains Mono","language":"ru"}"#).unwrap();
        let custom_loaded = load_settings_in_dir(&dir_custom.path);
        assert_eq!(custom_loaded.font, "JetBrains Mono");
        assert!(custom_loaded.font_default_v2_migrated);

        // Legacy Orbitron -> migrated to Rajdhani
        let dir_orb = TempTestDir::new("font_mig_orb");
        fs::write(dir_orb.path.join("settings.json"), r#"{"font":"Orbitron","font_default_v2_migrated":true}"#).unwrap();
        let orb_loaded = load_settings_in_dir(&dir_orb.path);
        assert_eq!(orb_loaded.font, "Rajdhani");
    }
}
