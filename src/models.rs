use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub fn default_extra_trackers() -> Vec<String> {
    vec![
        "udp://tracker.opentrackr.org:1337/announce".to_string(),
        "udp://open.stealth.si:80/announce".to_string(),
        "udp://tracker.torrent.eu.org:451/announce".to_string(),
        "udp://exodus.desync.com:6969/announce".to_string(),
        "udp://open.demonii.com:1337/announce".to_string(),
        "udp://tracker.moeking.me:6969/announce".to_string(),
        "https://tracker.tamersunion.org:443/announce".to_string(),
        "http://tracker.openbittorrent.com:80/announce".to_string(),
    ]
}

fn default_true() -> bool {
    true
}

fn default_on_all_complete_action() -> String {
    "notify".to_string()
}

fn default_ui_density() -> String {
    "comfortable".to_string()
}

fn default_window_width() -> u32 {
    1280
}

fn default_window_height() -> u32 {
    820
}

fn default_sidebar_width() -> u32 {
    266
}

fn default_torrent_management_mode() -> String {
    "manual".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub language: String,
    pub theme: String,
    pub accent: String,
    pub font: String,
    pub ui_scale: String,
    pub view_mode: String,
    pub always_on_top: bool,
    pub compact_mode: bool,
    pub show_speed_graph: bool,
    pub show_details_panel: bool,
    pub sort_by: String,
    pub sort_desc: bool,
    pub download_dir: String,
    pub temp_dir: String,
    pub use_temp_dir: bool,
    pub watch_dir: String,
    pub watch_enabled: bool,
    pub watch_delete_torrent: bool,
    pub preallocate: bool,
    pub fastresume: bool,
    pub auto_start_torrents: bool,
    pub sequential_default: bool,
    pub first_last_piece_default: bool,
    pub auto_boost_trackers: bool,
    pub extra_trackers: Vec<String>,
    pub queueing_enabled: bool,
    pub max_active_downloads: u32,
    pub max_active_uploads: u32,
    pub max_active_torrents: u32,
    pub seed_ratio_limit_enabled: bool,
    pub seed_ratio_limit: f64,
    pub seed_time_limit_enabled: bool,
    pub seed_time_limit_mins: u64,
    pub disable_upload: bool,
    pub dl_limit_kib: u32,
    pub up_limit_kib: u32,
    pub alt_speed_enabled: bool,
    pub alt_dl_limit_kib: u32,
    pub alt_up_limit_kib: u32,
    pub schedule_enabled: bool,
    pub schedule_from_hour: u8,
    pub schedule_from_min: u8,
    pub schedule_to_hour: u8,
    pub schedule_to_min: u8,
    pub schedule_days: Vec<u8>,
    pub listen_port: u16,
    pub enable_dht: bool,
    pub enable_pex: bool,
    pub enable_lsd: bool,
    pub enable_upnp: bool,
    pub enable_utp: bool,
    pub max_peers_per_torrent: usize,
    pub ipv4_only: bool,
    pub web_enabled: bool,
    pub web_port: u16,
    pub web_allow_lan: bool,
    pub web_username: String,
    pub web_password: String,
    pub web_password_set: bool,
    pub web_bypass_localhost: bool,
    pub web_pin: String,
    pub web_pin_set: bool,
    pub minerva_url: String,
    pub minerva_auto_sync: bool,
    pub start_with_windows: bool,
    pub start_minimized: bool,
    pub close_to_tray: bool,
    pub confirm_delete: bool,
    pub check_updates: bool,
    pub notify_on_complete: bool,
    #[serde(default)]
    pub delete_source_torrent_on_add: bool,
    #[serde(default)]
    pub delete_source_torrent_on_cancel: bool,
    #[serde(default)]
    pub save_torrent_backup_copy: bool,
    #[serde(default = "default_true")]
    pub prevent_sleep_while_active: bool,
    #[serde(default = "default_true")]
    pub clipboard_magnet_watch: bool,
    #[serde(default = "default_true")]
    pub sound_on_complete: bool,
    #[serde(default = "default_on_all_complete_action")]
    pub on_all_complete_action: String,
    #[serde(default = "default_ui_density")]
    pub ui_density: String,
    #[serde(default)]
    pub recent_save_paths: Vec<String>,
    #[serde(default = "default_window_width")]
    pub window_width: u32,
    #[serde(default = "default_window_height")]
    pub window_height: u32,
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: u32,
    #[serde(default = "default_true")]
    pub remember_last_save_path: bool,
    #[serde(default)]
    pub last_save_path: String,
    #[serde(default)]
    pub default_category: String,
    #[serde(default)]
    pub skip_add_dialog: bool,
    #[serde(default = "default_torrent_management_mode")]
    pub torrent_management_mode: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: "en".to_string(),
            theme: "midnight".to_string(),
            accent: "#8B5CF6".to_string(),
            font: "Inter".to_string(),
            ui_scale: "auto".to_string(),
            view_mode: "cards".to_string(),
            always_on_top: false,
            compact_mode: false,
            show_speed_graph: true,
            show_details_panel: true,
            sort_by: "added".to_string(),
            sort_desc: true,
            download_dir: String::new(),
            temp_dir: String::new(),
            use_temp_dir: false,
            watch_dir: String::new(),
            watch_enabled: false,
            watch_delete_torrent: false,
            preallocate: false,
            fastresume: true,
            auto_start_torrents: true,
            sequential_default: false,
            first_last_piece_default: true,
            auto_boost_trackers: true,
            extra_trackers: default_extra_trackers(),
            queueing_enabled: false,
            max_active_downloads: 5,
            max_active_uploads: 5,
            max_active_torrents: 8,
            seed_ratio_limit_enabled: false,
            seed_ratio_limit: 2.0,
            seed_time_limit_enabled: false,
            seed_time_limit_mins: 1440,
            disable_upload: false,
            dl_limit_kib: 0,
            up_limit_kib: 0,
            alt_speed_enabled: false,
            alt_dl_limit_kib: 1024,
            alt_up_limit_kib: 256,
            schedule_enabled: false,
            schedule_from_hour: 23,
            schedule_from_min: 0,
            schedule_to_hour: 7,
            schedule_to_min: 0,
            schedule_days: vec![0, 1, 2, 3, 4, 5, 6],
            listen_port: 51413,
            enable_dht: true,
            enable_pex: true,
            enable_lsd: true,
            enable_upnp: true,
            enable_utp: true,
            max_peers_per_torrent: 128,
            ipv4_only: false,
            web_enabled: true,
            web_port: 18090,
            web_allow_lan: true,
            web_username: "admin".to_string(),
            web_password: String::new(),
            web_password_set: false,
            web_bypass_localhost: true,
            web_pin: String::new(),
            web_pin_set: false,
            minerva_url: "http://127.0.0.1:3800".to_string(),
            minerva_auto_sync: false,
            start_with_windows: false,
            start_minimized: false,
            close_to_tray: true,
            confirm_delete: true,
            check_updates: true,
            notify_on_complete: true,
            delete_source_torrent_on_add: false,
            delete_source_torrent_on_cancel: false,
            save_torrent_backup_copy: false,
            prevent_sleep_while_active: default_true(),
            clipboard_magnet_watch: default_true(),
            sound_on_complete: default_true(),
            on_all_complete_action: default_on_all_complete_action(),
            ui_density: default_ui_density(),
            recent_save_paths: Vec::new(),
            window_width: default_window_width(),
            window_height: default_window_height(),
            sidebar_width: default_sidebar_width(),
            remember_last_save_path: default_true(),
            last_save_path: String::new(),
            default_category: String::new(),
            skip_add_dialog: false,
            torrent_management_mode: default_torrent_management_mode(),
        }
    }
}

impl AppSettings {
    /// Returns a clone with `web_password` and `web_pin` cleared for safe UI/API serialization.
    pub fn redacted_for_ui(&self) -> Self {
        let mut copy = self.clone();
        copy.web_password_set = !self.web_password.is_empty();
        copy.web_pin_set = !self.web_pin.is_empty();
        copy.web_password.clear();
        copy.web_pin.clear();
        copy
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CategoryInfo {
    pub name: String,
    pub save_path: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TorrentMeta {
    pub hash: String,
    pub custom_name: Option<String>,
    pub category: String,
    pub tags: Vec<String>,
    pub added_on: i64,
    pub completed_on: i64,
    pub save_path: String,
    pub priority: i32,
    pub force_start: bool,
    pub sequential: bool,
    pub first_last_piece: bool,
    pub dl_limit_bps: u64,
    pub up_limit_bps: u64,
    pub extra_trackers: Vec<String>,
    pub file_priorities: HashMap<usize, u8>,
    pub seed_time_secs: u64,
    pub source_uri: String,
    pub paused_by_queue: bool,
    pub renamed_files: HashMap<String, String>,
    #[serde(default)]
    pub content_layout: Option<String>,
    #[serde(default)]
    pub stop_condition: Option<String>,
    #[serde(default)]
    pub temp_path: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct EngineMetaStore {
    pub categories: HashMap<String, CategoryInfo>,
    pub tags: Vec<String>,
    pub torrents: HashMap<String, TorrentMeta>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TorrentView {
    pub id: usize,
    pub hash: String,
    pub name: String,
    pub state: String,
    pub progress: f64,
    pub size_bytes: u64,
    pub downloaded_bytes: u64,
    pub uploaded_bytes: u64,
    pub dl_speed_bps: u64,
    pub up_speed_bps: u64,
    pub eta_secs: Option<u64>,
    pub ratio: f64,
    pub seeds_connected: u32,
    pub seeds_total: u32,
    pub peers_connected: u32,
    pub peers_total: u32,
    pub pieces_count: u32,
    pub pieces_completed: u32,
    pub piece_length: u64,
    pub save_path: String,
    pub category: String,
    pub tags: Vec<String>,
    pub added_on: i64,
    pub completed_on: i64,
    pub priority: i32,
    pub force_start: bool,
    pub sequential: bool,
    pub first_last_piece: bool,
    pub dl_limit_bps: u64,
    pub up_limit_bps: u64,
    pub seed_time_secs: u64,
    pub file_count: usize,
    pub error: Option<String>,
    pub paused_by_queue: bool,
    pub source_uri: String,
    pub magnet_uri: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TorrentFileView {
    pub index: usize,
    pub name: String,
    pub relative_path: String,
    pub size_bytes: u64,
    pub downloaded_bytes: u64,
    pub progress: f64,
    pub priority: u8,
    pub included: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TorrentTrackerView {
    pub url: String,
    pub tier: usize,
    pub status: String,
    pub peers: u32,
    pub seeds: u32,
    pub leeches: u32,
    pub last_announce: Option<i64>,
    pub next_announce: Option<i64>,
    pub error: Option<String>,
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TorrentPeerView {
    pub address: String,
    pub client: String,
    pub country: String,
    pub flags: String,
    pub progress: f64,
    pub dl_speed_bps: u64,
    pub up_speed_bps: u64,
    pub downloaded_bytes: u64,
    pub uploaded_bytes: u64,
    pub state: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TorrentDetailView {
    pub torrent: TorrentView,
    pub files: Vec<TorrentFileView>,
    pub trackers: Vec<TorrentTrackerView>,
    pub peers: Vec<TorrentPeerView>,
    pub piece_states: Vec<u8>,
    #[serde(default)]
    pub piece_map_mode: String,
    #[serde(default)]
    pub speed_history: Vec<SpeedSample>,
    pub comment: Option<String>,
    pub created_by: Option<String>,
    pub creation_date: Option<i64>,
    pub private: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct InspectFileEntry {
    pub index: usize,
    pub name: String,
    pub relative_path: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TorrentInspectPreview {
    pub hash: String,
    pub name: String,
    pub total_size_bytes: u64,
    pub piece_length: u64,
    pub pieces_count: usize,
    pub files: Vec<InspectFileEntry>,
    pub trackers: Vec<String>,
    pub comment: Option<String>,
    pub created_by: Option<String>,
    #[serde(default)]
    pub creation_date: Option<i64>,
    pub private: bool,
    pub source_uri: String,
    #[serde(default)]
    pub source_path: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SpeedSample {
    pub timestamp: i64,
    pub dl_bps: u64,
    pub up_bps: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LogEntry {
    pub id: u64,
    pub timestamp: i64,
    pub level: String,
    pub source: String,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MinervaStatus {
    pub connected: bool,
    pub url: String,
    pub version: Option<String>,
    pub indexed_items: u64,
    pub last_sync: Option<i64>,
    pub error: Option<String>,
    #[serde(default)]
    pub error_code: String,
    #[serde(default)]
    pub status_code: Option<u16>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub release_url: Option<String>,
    pub download_url: Option<String>,
    pub notes: Option<String>,
    pub checked_at: Option<i64>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AddTorrentRequest {
    pub urls: Vec<String>,
    pub save_path: Option<String>,
    pub paused: bool,
    pub rename: Option<String>,
    pub category: Option<String>,
    pub tags: Vec<String>,
    pub only_files: Option<Vec<usize>>,
    pub sequential: bool,
    pub first_last_piece: bool,
    pub extra_trackers: Vec<String>,
    pub skip_checking: bool,
    pub content_layout: Option<String>,
    pub stop_condition: Option<String>,
    pub temp_path: Option<String>,
    pub add_to_top_of_queue: bool,
    pub renamed_files: HashMap<usize, String>,
    pub file_priorities: HashMap<usize, u8>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SystemMetrics {
    pub cpu_percent: f32,
    pub memory_used_bytes: u64,
    pub memory_total_bytes: u64,
    pub disk_free_bytes: u64,
    pub disk_total_bytes: u64,
    pub process_memory_bytes: u64,
    pub uptime_secs: u64,
    #[serde(default)]
    pub long_paths_enabled: bool,
    #[serde(default)]
    pub firewall_rules_installed: bool,
    #[serde(default)]
    pub magnet_associated: bool,
    #[serde(default)]
    pub torrent_associated: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FullAppState {
    pub version: String,
    pub settings: AppSettings,
    pub torrents: Vec<TorrentView>,
    pub categories: Vec<CategoryInfo>,
    pub tags: Vec<String>,
    pub speed_history: Vec<SpeedSample>,
    pub total_dl_bps: u64,
    pub total_up_bps: u64,
    pub session_downloaded_bytes: u64,
    pub session_uploaded_bytes: u64,
    pub dht_nodes: u64,
    pub listen_port: u16,
    pub external_ip: Option<String>,
    pub lan_ip: Option<String>,
    pub web_url: Option<String>,
    pub web_qr_svg: Option<String>,
    pub magnet_associated: bool,
    pub torrent_associated: bool,
    pub minerva: MinervaStatus,
    #[serde(default)]
    pub minerva_error_code: String,
    pub update_info: UpdateInfo,
    pub system: SystemMetrics,
    pub logs: Vec<LogEntry>,
    pub app_icon_data_uri: String,
    #[serde(default)]
    pub completed_event_seq: u64,
    #[serde(default)]
    pub last_completed_name: Option<String>,
}

pub fn theme_bg_rgba(theme: &str) -> (u8, u8, u8, u8) {
    match theme {
        "day" => (245, 247, 251, 255),
        "night" => (15, 19, 29, 255),
        "dark" => (20, 20, 22, 255),
        "fantasy" => (27, 18, 36, 255),
        "cyberpunk" => (14, 10, 26, 255),
        "warhammer" => (21, 20, 20, 255),
        "elemental" => (13, 24, 28, 255),
        "storm" => (15, 22, 41, 255),
        _ => (20, 16, 38, 255),
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TrayThemeColors {
    pub bg: u32,
    pub border: u32,
    pub hover: u32,
    pub text: u32,
    pub muted: u32,
}

pub fn theme_tray_colors(theme: &str, accent_hex: &str) -> TrayThemeColors {
    let border = parse_hex_colorref(accent_hex).unwrap_or(0x00F65C8B);
    match theme {
        "day" => TrayThemeColors {
            bg: 0x00FAF7F5,
            border,
            hover: 0x00F3E8E2,
            text: 0x002B1E1A,
            muted: 0x008A736A,
        },
        "night" => TrayThemeColors {
            bg: 0x001D130F,
            border,
            hover: 0x0036241D,
            text: 0x00FAF2EE,
            muted: 0x00A89990,
        },
        "dark" => TrayThemeColors {
            bg: 0x00181818,
            border,
            hover: 0x002C2C2C,
            text: 0x00F5F5F5,
            muted: 0x00A0A0A0,
        },
        "fantasy" => TrayThemeColors {
            bg: 0x001E1624,
            border,
            hover: 0x00372844,
            text: 0x00F6EEFF,
            muted: 0x00B8A5D0,
        },
        "cyberpunk" => TrayThemeColors {
            bg: 0x001A0C12,
            border,
            hover: 0x00351626,
            text: 0x00F9FAFF,
            muted: 0x009EC5D6,
        },
        "warhammer" => TrayThemeColors {
            bg: 0x00141419,
            border,
            hover: 0x002B2834,
            text: 0x00EAE2D4,
            muted: 0x00A29886,
        },
        "elemental" => TrayThemeColors {
            bg: 0x001E170F,
            border,
            hover: 0x00382C1D,
            text: 0x00F2FAFF,
            muted: 0x009BB8C9,
        },
        "storm" => TrayThemeColors {
            bg: 0x00281511,
            border,
            hover: 0x00442620,
            text: 0x00F4F6FF,
            muted: 0x00A8B3D1,
        },
        _ => TrayThemeColors {
            bg: 0x00261014,
            border,
            hover: 0x0052262E,
            text: 0x00FFFFFF,
            muted: 0x00C4B5A8,
        },
    }
}

/// Convert `#RRGGBB` into Win32 `COLORREF` (`0x00BBGGRR`).
pub fn parse_hex_colorref(hex: &str) -> Option<u32> {
    let s = hex.trim().strip_prefix('#')?;
    if s.len() != 6 || !s.is_ascii() {
        return None;
    }
    let r = u32::from_str_radix(&s[0..2], 16).ok()?;
    let g = u32::from_str_radix(&s[2..4], 16).ok()?;
    let b = u32::from_str_radix(&s[4..6], 16).ok()?;
    Some((b << 16) | (g << 8) | r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_defaults_are_backward_compatible() {
        let partial = r#"{"theme":"storm","language":"ru","web_port":19000}"#;
        let parsed: AppSettings = serde_json::from_str(partial).expect("parse partial settings");
        assert_eq!(parsed.theme, "storm");
        assert_eq!(parsed.language, "ru");
        assert_eq!(parsed.web_port, 19000);
        assert_eq!(parsed.listen_port, 51413);
        assert_eq!(parsed.extra_trackers.len(), 8);
        assert!(parsed.close_to_tray);
        assert!(parsed.fastresume);
        assert!(!parsed.delete_source_torrent_on_add);
        assert!(!parsed.delete_source_torrent_on_cancel);
        assert!(!parsed.save_torrent_backup_copy);
        assert!(parsed.prevent_sleep_while_active);
        assert!(parsed.clipboard_magnet_watch);
        assert!(parsed.sound_on_complete);
        assert_eq!(parsed.on_all_complete_action, "notify");
        assert_eq!(parsed.ui_density, "comfortable");
        assert!(parsed.recent_save_paths.is_empty());
        assert_eq!(parsed.window_width, 1280);
        assert_eq!(parsed.window_height, 820);
        assert_eq!(parsed.sidebar_width, 266);
        assert!(parsed.remember_last_save_path);
        assert!(parsed.last_save_path.is_empty());
        assert!(parsed.default_category.is_empty());
        assert!(!parsed.skip_add_dialog);
        assert_eq!(parsed.torrent_management_mode, "manual");
    }

    #[test]
    fn redacted_settings_hide_secrets_and_expose_flags() {
        let mut s = AppSettings::default();
        s.web_password = "secret".to_string();
        s.web_pin = "1234".to_string();
        let redacted = s.redacted_for_ui();
        assert!(redacted.web_password.is_empty());
        assert!(redacted.web_pin.is_empty());
        assert!(redacted.web_password_set);
        assert!(redacted.web_pin_set);
    }

    #[test]
    fn parse_hex_colorref_handles_non_ascii_safely() {
        assert!(parse_hex_colorref("#абв").is_none());
        assert_eq!(parse_hex_colorref("#112233"), Some(0x00332211));
    }
}
