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

fn default_theme() -> String {
    "midnight".to_string()
}

fn default_window_width() -> u32 {
    1280
}

fn default_window_height() -> u32 {
    820
}

fn default_sidebar_width() -> u32 {
    268
}

fn default_nav_structure() -> String {
    "s1".to_string()
}

fn default_icon_pack() -> String {
    "sculpted_toy_hd".to_string()
}

fn default_layout_view() -> String {
    "flagship".to_string()
}

fn default_glass_blur() -> u8 {
    18
}

fn default_torrent_management_mode() -> String {
    "manual".to_string()
}

fn default_game_mode_action() -> String {
    "limit".to_string()
}

fn default_game_mode_dl_limit_kbps() -> u64 {
    512
}

fn default_game_mode_ul_limit_kbps() -> u64 {
    128
}

pub fn default_game_mode_processes() -> Vec<String> {
    vec![
        "cs2.exe".to_string(),
        "dota2.exe".to_string(),
        "Cyberpunk2077.exe".to_string(),
        "eldenring.exe".to_string(),
        "GTA5.exe".to_string(),
        "Valorant.exe".to_string(),
        "witcher3.exe".to_string(),
    ]
}

pub fn default_schedule_grid() -> Vec<Vec<u8>> {
    vec![vec![0u8; 24]; 7]
}

fn default_disk_guard_min_gb() -> u64 {
    5
}

pub fn default_tracker_list_url() -> String {
    "https://raw.githubusercontent.com/ngosang/trackerslist/master/trackers_best.txt".to_string()
}

fn default_proxy_type() -> String {
    "socks5".to_string()
}

fn default_proxy_port() -> u16 {
    1080
}

fn default_reseed_stall_minutes() -> u32 {
    30
}

fn default_reseed_cooldown_hours() -> u32 {
    24
}

fn default_smtp_port() -> u16 {
    587
}

fn default_smtp_tls_mode() -> String {
    "starttls".to_string()
}

fn default_floating_widget_opacity() -> u8 {
    92
}

fn default_floating_widget_size() -> String {
    "standard".to_string()
}

fn default_stop_condition() -> String {
    "none".to_string()
}

fn default_content_layout() -> String {
    "subfolder".to_string()
}

fn default_rom_filter_mode() -> String {
    "off".to_string()
}

fn default_rom_region_preset() -> String {
    "ru-eu-us-w-jp".to_string()
}

pub fn default_rom_1gar_regions() -> Vec<String> {
    vec![
        "Japan".to_string(),
        "USA".to_string(),
        "Europe".to_string(),
        "World".to_string(),
    ]
}

pub fn default_table_columns() -> Vec<TableColumnConfig> {
    vec![
        TableColumnConfig { id: "name".to_string(), visible: true, width: 260 },
        TableColumnConfig { id: "state".to_string(), visible: true, width: 110 },
        TableColumnConfig { id: "progress".to_string(), visible: true, width: 140 },
        TableColumnConfig { id: "size".to_string(), visible: true, width: 96 },
        TableColumnConfig { id: "remaining".to_string(), visible: true, width: 96 },
        TableColumnConfig { id: "dl_speed".to_string(), visible: true, width: 104 },
        TableColumnConfig { id: "up_speed".to_string(), visible: true, width: 104 },
        TableColumnConfig { id: "eta".to_string(), visible: true, width: 88 },
        TableColumnConfig { id: "peers".to_string(), visible: true, width: 84 },
        TableColumnConfig { id: "ratio".to_string(), visible: true, width: 72 },
        TableColumnConfig { id: "category".to_string(), visible: true, width: 110 },
        TableColumnConfig { id: "added_on".to_string(), visible: true, width: 130 },
        TableColumnConfig { id: "avg_speed".to_string(), visible: false, width: 104 },
        TableColumnConfig { id: "availability".to_string(), visible: false, width: 88 },
        TableColumnConfig { id: "save_path".to_string(), visible: false, width: 220 },
    ]
}

#[allow(dead_code)]
fn default_rss_poll_interval_mins() -> u32 {
    15
}

fn default_schedule_mode() -> String {
    "normal".to_string()
}

fn default_max_request_window() -> usize {
    512
}

fn default_write_cache_mib() -> usize {
    64
}

fn default_encryption_mode() -> String {
    "prefer".to_string()
}

fn default_auto_task_snapshot_interval_hours() -> u32 {
    24
}

fn default_auto_task_snapshot_keep() -> u32 {
    5
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct TableColumnConfig {
    pub id: String,
    pub visible: bool,
    pub width: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub language: String,
    #[serde(default = "default_theme")]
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
    // Game Mode (STORM LIMITS style)
    #[serde(default)]
    pub game_mode_enabled: bool,
    #[serde(default = "default_true")]
    pub game_mode_detect_fullscreen: bool,
    #[serde(default = "default_game_mode_action")]
    pub game_mode_action: String,
    #[serde(default = "default_game_mode_dl_limit_kbps")]
    pub game_mode_dl_limit_kbps: u64,
    #[serde(default = "default_game_mode_ul_limit_kbps")]
    pub game_mode_ul_limit_kbps: u64,
    #[serde(default = "default_game_mode_processes")]
    pub game_mode_processes: Vec<String>,
    // 7x24 Visual Schedule Grid
    #[serde(default)]
    pub schedule_grid_enabled: bool,
    #[serde(default = "default_schedule_grid")]
    pub schedule_grid: Vec<Vec<u8>>,
    // Auto-Move & Post-Download Actions
    #[serde(default)]
    pub auto_move_completed: bool,
    #[serde(default)]
    pub auto_extract_archives: bool,
    #[serde(default)]
    pub post_download_cmd_enabled: bool,
    #[serde(default)]
    pub post_download_cmd: String,
    // Disk Space Guard
    #[serde(default = "default_true")]
    pub disk_guard_enabled: bool,
    #[serde(default = "default_disk_guard_min_gb")]
    pub disk_guard_min_gb: u64,
    // Tracker Auto-Subscription
    #[serde(default = "default_tracker_list_url")]
    pub tracker_list_url: String,
    #[serde(default)]
    pub tracker_list_auto_update: bool,
    #[serde(default)]
    pub tracker_list_last_updated: i64,
    // Network Security (Interface Binding / VPN Kill Switch / Proxy / IP Filter)
    #[serde(default)]
    pub bind_interface: String,
    #[serde(default)]
    pub vpn_kill_switch: bool,
    #[serde(default = "default_true")]
    pub vpn_auto_resume: bool,
    #[serde(default)]
    pub proxy_enabled: bool,
    #[serde(default = "default_proxy_type")]
    pub proxy_type: String,
    #[serde(default)]
    pub proxy_host: String,
    #[serde(default = "default_proxy_port")]
    pub proxy_port: u16,
    #[serde(default)]
    pub proxy_username: String,
    #[serde(default)]
    pub proxy_password_enc: String,
    #[serde(default)]
    pub proxy_password_set: bool,
    #[serde(default)]
    pub ip_blocklist_enabled: bool,
    #[serde(default)]
    pub ip_blocklist_url: String,
    // Floating Mini-Widget & Native Windows Toasts
    #[serde(default)]
    pub sidebar_collapsed: bool,
    #[serde(default)]
    pub floating_widget_enabled: bool,
    #[serde(default = "default_floating_widget_opacity")]
    pub floating_widget_opacity: u8,
    #[serde(default = "default_floating_widget_size")]
    pub floating_widget_size: String,
    #[serde(default = "default_true")]
    pub floating_widget_always_on_top: bool,
    #[serde(default = "default_true")]
    pub floating_widget_show_graph: bool,
    #[serde(default = "default_true")]
    pub floating_widget_show_top_torrent: bool,
    #[serde(default)]
    pub floating_widget_x: Option<i32>,
    #[serde(default)]
    pub floating_widget_y: Option<i32>,
    #[serde(default = "default_true")]
    pub windows_toast_notifications: bool,
    // Customizable Table Columns
    #[serde(default = "default_table_columns")]
    pub table_columns: Vec<TableColumnConfig>,
    // 2.2.0 Default Add Torrent Parameters & ROM Filtering
    #[serde(default = "default_stop_condition")]
    pub default_stop_condition: String,
    #[serde(default = "default_content_layout")]
    pub default_content_layout: String,
    #[serde(default)]
    pub default_add_to_top_of_queue: bool,
    #[serde(default)]
    pub default_skip_checking: bool,
    #[serde(default)]
    pub default_tags: Vec<String>,
    #[serde(default = "default_rom_filter_mode")]
    pub default_rom_filter_mode: String,
    #[serde(default = "default_rom_region_preset")]
    pub default_rom_region_preset: String,
    #[serde(default = "default_rom_1gar_regions")]
    pub default_rom_1gar_regions: Vec<String>,
    #[serde(default = "default_true")]
    pub default_rom_exclude_beta: bool,
    #[serde(default = "default_true")]
    pub default_rom_exclude_proto: bool,
    #[serde(default = "default_true")]
    pub default_rom_exclude_demo: bool,
    #[serde(default = "default_true")]
    pub default_rom_exclude_sample: bool,
    #[serde(default = "default_true")]
    pub default_rom_exclude_unl: bool,
    #[serde(default = "default_true")]
    pub default_rom_exclude_pirate: bool,
    #[serde(default = "default_true")]
    pub default_rom_exclude_bios: bool,
    // 2.3.0 Engine throughput & Task Snapshot auto-backup
    #[serde(default = "default_max_request_window")]
    pub max_request_window: usize,
    #[serde(default = "default_write_cache_mib")]
    pub write_cache_mib: usize,
    #[serde(default = "default_encryption_mode")]
    pub encryption_mode: String,
    #[serde(default)]
    pub auto_task_snapshot_enabled: bool,
    #[serde(default)]
    pub auto_task_snapshot_dir: String,
    #[serde(default = "default_auto_task_snapshot_interval_hours")]
    pub auto_task_snapshot_interval_hours: u32,
    #[serde(default = "default_auto_task_snapshot_keep")]
    pub auto_task_snapshot_keep: u32,
    #[serde(default = "default_true")]
    pub auto_task_snapshot_on_exit: bool,
    #[serde(default)]
    pub window_x: Option<i32>,
    #[serde(default)]
    pub window_y: Option<i32>,
    #[serde(default)]
    pub window_maximized: bool,
    #[serde(default)]
    pub settings_modal_w: Option<u32>,
    #[serde(default)]
    pub settings_modal_h: Option<u32>,
    #[serde(default)]
    pub font_default_v2_migrated: bool,
    #[serde(default)]
    pub skipped_update_version: Option<String>,
    #[serde(default = "default_true")]
    pub ecosystem_profile_sync: bool,
    // STORM MONOLITH (4.0.0, Law 79) appearance & material controls
    #[serde(default = "default_nav_structure")]
    pub nav_structure: String,
    #[serde(default = "default_icon_pack")]
    pub icon_pack: String,
    #[serde(default = "default_layout_view")]
    pub layout_view: String,
    #[serde(default)]
    pub icon_only_nav: bool,
    #[serde(default)]
    pub reduced_motion: bool,
    #[serde(default = "default_glass_blur")]
    pub glass_blur: u8,
    #[serde(default = "default_true")]
    pub glass_enabled: bool,
    #[serde(default = "default_true")]
    pub dot_grid_enabled: bool,
    // 3.2.8 Reseed Author Signal & Optional SMTP Email
    #[serde(default = "default_true")]
    pub reseed_auto_signal: bool,
    #[serde(default = "default_reseed_stall_minutes")]
    pub reseed_stall_minutes: u32,
    #[serde(default = "default_reseed_cooldown_hours")]
    pub reseed_cooldown_hours: u32,
    #[serde(default)]
    pub reseed_auto_email: bool,
    #[serde(default)]
    pub reseed_default_email: String,
    #[serde(default)]
    pub smtp_host: String,
    #[serde(default = "default_smtp_port")]
    pub smtp_port: u16,
    #[serde(default)]
    pub smtp_username: String,
    #[serde(default)]
    pub smtp_password_enc: String,
    #[serde(default)]
    pub smtp_password_set: bool,
    #[serde(default)]
    pub smtp_from: String,
    #[serde(default = "default_smtp_tls_mode")]
    pub smtp_tls_mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EcosystemProfile {
    #[serde(default)]
    pub theme: Option<String>,
    #[serde(default)]
    pub accent: Option<String>,
    #[serde(default)]
    pub font: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub ui_scale: Option<serde_json::Value>,
    #[serde(default)]
    pub scale: Option<serde_json::Value>,
    #[serde(default)]
    pub reduced_motion: Option<bool>,
    #[serde(default)]
    pub nav_structure: Option<String>,
    #[serde(default)]
    pub icon_pack: Option<String>,
    #[serde(default)]
    pub layout_view: Option<String>,
    #[serde(default)]
    pub icon_only_nav: Option<bool>,
    #[serde(default)]
    pub glass_blur: Option<u8>,
    #[serde(default)]
    pub glass_enabled: Option<bool>,
    #[serde(default)]
    pub dot_grid_enabled: Option<bool>,
    #[serde(default)]
    pub change_source: Option<String>,
    #[serde(default)]
    pub appearance_rev: Option<u64>,
    #[serde(default)]
    pub appearance_changed_at: Option<String>,
    #[serde(default)]
    pub source_app: Option<String>,
    #[serde(default)]
    pub updated_by: Option<String>,
    #[serde(default)]
    pub updated_at: Option<serde_json::Value>,
}

impl EcosystemProfile {
    /// DEF-013: Only apply ecosystem_profile.json when stamped as an explicit user appearance change.
    pub fn is_explicit_user_appearance(&self) -> bool {
        self.change_source
            .as_deref()
            .map(|s| s.trim().eq_ignore_ascii_case("user_appearance"))
            .unwrap_or(false)
    }

    pub fn resolved_scale(&self) -> Option<String> {
        let raw = self.ui_scale.as_ref().or(self.scale.as_ref())?;
        let candidate = match raw {
            serde_json::Value::String(s) => s.trim().to_string(),
            serde_json::Value::Number(n) => {
                let f = n.as_f64()?;
                if f <= 3.0 {
                    format!("{}", (f * 100.0).round() as i64)
                } else {
                    format!("{}", f.round() as i64)
                }
            }
            _ => return None,
        };
        if matches!(
            candidate.as_str(),
            "auto" | "75" | "85" | "100" | "115" | "125" | "150" | "175" | "200"
        ) {
            Some(candidate)
        } else {
            None
        }
    }
}

pub fn normalize_theme_name(raw: &str) -> String {
    let cleaned = raw
        .trim()
        .to_ascii_lowercase()
        .replace('-', "_")
        .replace(' ', "_");
    let stripped = cleaned
        .strip_prefix("storm_")
        .or_else(|| cleaned.strip_prefix("theme_"))
        .unwrap_or(&cleaned);
    match stripped {
        "day" | "t01" => "day",
        "night" | "t02" => "night",
        "midnight" | "t03" => "midnight",
        "dream" | "t04" => "dream",
        "elements" | "elemental" | "t05" => "elements",
        "gothic" | "t06" => "gothic",
        "energy" | "storm" | "t07" => "energy",
        "blade" | "dark" | "t08" => "blade",
        "electro" | "t09" => "electro",
        "fantasy" | "t10" => "fantasy",
        "cyberpunk_2077" | "cyberpunk" | "cyberpunk2077" | "t11" => "cyberpunk_2077",
        "warhammer_40k" | "warhammer" | "warhammer40k" | "t12" => "warhammer_40k",
        "city" | "t13" => "city",
        _ => "midnight",
    }
    .to_string()
}

pub fn is_light_theme(raw: &str) -> bool {
    matches!(
        normalize_theme_name(raw).as_str(),
        "day" | "dream" | "elements" | "city"
    )
}

pub fn normalize_nav_structure(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "s1" | "s2" | "s3" | "s4" | "s5" => raw.trim().to_ascii_lowercase(),
        _ => "s1".to_string(),
    }
}

pub fn normalize_icon_pack(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "sculpted_toy_hd" => "sculpted_toy_hd",
        "ultra_gloss_3d" => "ultra_gloss_3d",
        "jewel_enamel_chrome" => "jewel_enamel_chrome",
        "hyper_vector_25d" => "hyper_vector_25d",
        "studio_cel_vivid" => "studio_cel_vivid",
        "anodized_neon_precision" => "anodized_neon_precision",
        "crisp_optical_glass" => "crisp_optical_glass",
        "vivid_porcelain_3d" => "vivid_porcelain_3d",
        "premium_ink_vivid" => "premium_ink_vivid",
        "luxe_electro_3d" => "luxe_electro_3d",
        // Legacy STORM MONOLITH / prism_* / sovereign_3d packs normalize gracefully to sculpted_toy_hd
        _ => "sculpted_toy_hd",
    }
    .to_string()
}

pub fn normalize_layout_view(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "flagship" | "compact" | "minimal" | "cybergrid" => raw.trim().to_ascii_lowercase(),
        _ => "flagship".to_string(),
    }
}

pub fn normalize_font_name(font: &str) -> String {
    let trimmed = font.trim();
    if trimmed.is_empty() {
        return "Century Gothic".to_string();
    }
    if trimmed.eq_ignore_ascii_case("orbitron") {
        return "Rajdhani".to_string();
    }
    const CANONICAL: &[&str] = &[
        "Century Gothic",
        "Inter",
        "Plus Jakarta Sans",
        "Geist",
        "Manrope",
        "Outfit",
        "Montserrat",
        "Rubik",
        "Rajdhani",
        "JetBrains Mono",
        "Cascadia Code",
    ];
    for &c in CANONICAL {
        if c.eq_ignore_ascii_case(trimmed) {
            return c.to_string();
        }
    }
    "Century Gothic".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: "auto".to_string(),
            theme: "midnight".to_string(),
            accent: "#8B5CF6".to_string(),
            font: "Century Gothic".to_string(),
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
            max_peers_per_torrent: 256,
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
            game_mode_enabled: false,
            game_mode_detect_fullscreen: default_true(),
            game_mode_action: default_game_mode_action(),
            game_mode_dl_limit_kbps: default_game_mode_dl_limit_kbps(),
            game_mode_ul_limit_kbps: default_game_mode_ul_limit_kbps(),
            game_mode_processes: default_game_mode_processes(),
            schedule_grid_enabled: false,
            schedule_grid: default_schedule_grid(),
            auto_move_completed: false,
            auto_extract_archives: false,
            post_download_cmd_enabled: false,
            post_download_cmd: String::new(),
            disk_guard_enabled: default_true(),
            disk_guard_min_gb: default_disk_guard_min_gb(),
            tracker_list_url: default_tracker_list_url(),
            tracker_list_auto_update: false,
            tracker_list_last_updated: 0,
            bind_interface: String::new(),
            vpn_kill_switch: false,
            vpn_auto_resume: default_true(),
            proxy_enabled: false,
            proxy_type: default_proxy_type(),
            proxy_host: String::new(),
            proxy_port: default_proxy_port(),
            proxy_username: String::new(),
            proxy_password_enc: String::new(),
            proxy_password_set: false,
            ip_blocklist_enabled: false,
            ip_blocklist_url: String::new(),
            sidebar_collapsed: false,
            floating_widget_enabled: false,
            floating_widget_opacity: default_floating_widget_opacity(),
            floating_widget_size: default_floating_widget_size(),
            floating_widget_always_on_top: default_true(),
            floating_widget_show_graph: default_true(),
            floating_widget_show_top_torrent: default_true(),
            floating_widget_x: None,
            floating_widget_y: None,
            windows_toast_notifications: default_true(),
            table_columns: default_table_columns(),
            default_stop_condition: default_stop_condition(),
            default_content_layout: default_content_layout(),
            default_add_to_top_of_queue: false,
            default_skip_checking: false,
            default_tags: Vec::new(),
            default_rom_filter_mode: default_rom_filter_mode(),
            default_rom_region_preset: default_rom_region_preset(),
            default_rom_1gar_regions: default_rom_1gar_regions(),
            default_rom_exclude_beta: default_true(),
            default_rom_exclude_proto: default_true(),
            default_rom_exclude_demo: default_true(),
            default_rom_exclude_sample: default_true(),
            default_rom_exclude_unl: default_true(),
            default_rom_exclude_pirate: default_true(),
            default_rom_exclude_bios: default_true(),
            max_request_window: default_max_request_window(),
            write_cache_mib: default_write_cache_mib(),
            encryption_mode: default_encryption_mode(),
            auto_task_snapshot_enabled: false,
            auto_task_snapshot_dir: String::new(),
            auto_task_snapshot_interval_hours: default_auto_task_snapshot_interval_hours(),
            auto_task_snapshot_keep: default_auto_task_snapshot_keep(),
            auto_task_snapshot_on_exit: default_true(),
            window_x: None,
            window_y: None,
            window_maximized: false,
            settings_modal_w: None,
            settings_modal_h: None,
            font_default_v2_migrated: true,
            skipped_update_version: None,
            ecosystem_profile_sync: true,
            nav_structure: default_nav_structure(),
            icon_pack: default_icon_pack(),
            layout_view: default_layout_view(),
            icon_only_nav: false,
            reduced_motion: false,
            glass_blur: default_glass_blur(),
            glass_enabled: true,
            dot_grid_enabled: true,
            reseed_auto_signal: default_true(),
            reseed_stall_minutes: default_reseed_stall_minutes(),
            reseed_cooldown_hours: default_reseed_cooldown_hours(),
            reseed_auto_email: false,
            reseed_default_email: String::new(),
            smtp_host: String::new(),
            smtp_port: default_smtp_port(),
            smtp_username: String::new(),
            smtp_password_enc: String::new(),
            smtp_password_set: false,
            smtp_from: String::new(),
            smtp_tls_mode: default_smtp_tls_mode(),
        }
    }
}

impl AppSettings {
    /// Returns true if any appearance field synced via STORM ecosystem_profile.json changed.
    pub fn appearance_changed_vs(&self, other: &Self) -> bool {
        normalize_theme_name(&self.theme) != normalize_theme_name(&other.theme)
            || !self.accent.eq_ignore_ascii_case(&other.accent)
            || normalize_font_name(&self.font) != normalize_font_name(&other.font)
            || !self.language.eq_ignore_ascii_case(&other.language)
            || self.ui_scale.trim() != other.ui_scale.trim()
            || self.reduced_motion != other.reduced_motion
            || normalize_nav_structure(&self.nav_structure)
                != normalize_nav_structure(&other.nav_structure)
            || normalize_icon_pack(&self.icon_pack) != normalize_icon_pack(&other.icon_pack)
            || normalize_layout_view(&self.layout_view) != normalize_layout_view(&other.layout_view)
            || self.icon_only_nav != other.icon_only_nav
            || self.glass_blur != other.glass_blur
            || self.glass_enabled != other.glass_enabled
            || self.dot_grid_enabled != other.dot_grid_enabled
    }
    /// Returns a clone with `web_password`, `web_pin`, `proxy_password_enc`, and `smtp_password_enc` cleared for safe UI/API serialization.
    pub fn redacted_for_ui(&self) -> Self {
        let mut copy = self.clone();
        copy.web_password_set = !self.web_password.is_empty();
        copy.web_pin_set = !self.web_pin.is_empty();
        copy.proxy_password_set = !self.proxy_password_enc.is_empty();
        copy.smtp_password_set = !self.smtp_password_enc.is_empty();
        copy.web_password.clear();
        copy.web_pin.clear();
        copy.proxy_password_enc.clear();
        copy.smtp_password_enc.clear();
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
    pub flatten_files: bool,
    #[serde(default)]
    pub stop_condition: Option<String>,
    #[serde(default)]
    pub temp_path: Option<String>,
    #[serde(default)]
    pub last_downloaded_bytes: u64,
    #[serde(default)]
    pub last_size_bytes: u64,
    #[serde(default)]
    pub last_pieces_completed: usize,
    #[serde(default)]
    pub last_pieces_count: usize,
    #[serde(default)]
    pub web_seeds: Vec<String>,
    #[serde(default)]
    pub removed_trackers: Vec<String>,
    #[serde(default)]
    pub moved_on_complete: bool,
    #[serde(default)]
    pub extracted_on_complete: bool,
    #[serde(default)]
    pub paused_by_kill_switch: bool,
    #[serde(default)]
    pub paused_by_disk_guard: bool,
    #[serde(default)]
    pub paused_by_game_mode: bool,
    #[serde(default)]
    pub paused_by_schedule: bool,
    #[serde(default)]
    pub active_download_secs: u64,
    #[serde(default)]
    pub last_reseed_signal_ts: i64,
    #[serde(default)]
    pub last_reseed_email_ts: i64,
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
    #[serde(default)]
    pub checking_progress: Option<f64>,
    #[serde(default)]
    pub remaining_bytes: u64,
    #[serde(default)]
    pub avg_dl_speed_bps: u64,
    #[serde(default)]
    pub availability: f64,
    #[serde(default)]
    pub web_seeds_count: usize,
    #[serde(default)]
    pub is_incomplete: bool,
    #[serde(default)]
    pub last_reseed_signal_ts: i64,
    #[serde(default)]
    pub last_reseed_email_ts: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub from: String,
    pub tls_mode: String,
}

#[derive(Debug, Clone, Default)]
pub struct ReseedMessageInput {
    pub name: String,
    pub hash: String,
    pub size_bytes: u64,
    pub downloaded_bytes: u64,
    pub finished: bool,
    pub seeds_connected: u32,
    pub seeds_total: u32,
    pub peers_connected: u32,
    pub peers_total: u32,
    pub magnet_uri: String,
    pub lang: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ReseedInfo {
    pub hash: String,
    pub name: String,
    pub size_bytes: u64,
    pub downloaded_bytes: u64,
    pub remaining_bytes: u64,
    pub progress_pct: f64,
    pub is_incomplete: bool,
    pub seeds_connected: u32,
    pub seeds_total: u32,
    pub peers_connected: u32,
    pub peers_total: u32,
    pub magnet_uri: String,
    pub detected_emails: Vec<String>,
    pub detected_urls: Vec<String>,
    pub default_email: String,
    pub suggested_to: String,
    pub subject: String,
    pub body: String,
    pub mailto_url: String,
    pub smtp_configured: bool,
    pub last_reseed_signal_ts: i64,
    pub last_reseed_email_ts: i64,
    pub cooldown_hours: u32,
    pub comment: String,
    pub created_by: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ReseedRequest {
    pub hash: String,
    pub mode: String,
    pub to: String,
    pub subject: String,
    pub body: String,
    pub force: bool,
    pub lang: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ReseedResult {
    pub ok: bool,
    pub hash: String,
    pub signal_sent: bool,
    pub email_sent: bool,
    pub cooldown_skipped: bool,
    pub mailto_url: String,
    pub last_reseed_signal_ts: i64,
    pub last_reseed_email_ts: i64,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SmtpTestRequest {
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_username: String,
    pub smtp_password: String,
    pub smtp_from: String,
    pub smtp_tls_mode: String,
    pub to: String,
    pub use_saved_password: bool,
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
pub struct WebSeedView {
    pub url: String,
    pub status: String,
    pub message: String,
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
    #[serde(default)]
    pub web_seeds: Vec<WebSeedView>,
    #[serde(default)]
    pub files_omitted: bool,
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
    #[serde(default)]
    pub web_seeds: Vec<String>,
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
    pub title: String,
    pub source: String,
    pub asset_name: String,
    pub asset_size: u64,
    pub published_at: String,
    pub sgw_download_url: String,
    pub sgw_asset_name: String,
    pub sgw_asset_size: u64,
    pub sgw_release_url: String,
    pub github_download_url: String,
    pub github_asset_name: String,
    pub github_asset_size: u64,
    pub github_release_url: String,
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
    #[serde(default)]
    pub web_seeds: Vec<String>,
    #[serde(default)]
    pub flatten_files: bool,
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

#[allow(dead_code)]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NetworkInterfaceInfo {
    pub name: String,
    pub description: String,
    pub ipv4: Vec<String>,
    pub ipv6: Vec<String>,
    pub is_up: bool,
    pub is_vpn: bool,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PortCheckResult {
    pub checked_at: i64,
    pub listen_port: u16,
    pub local_listening: bool,
    pub external_ip: String,
    pub port_open: Option<bool>,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct DailyStatEntry {
    pub date: String,
    pub downloaded_bytes: u64,
    pub uploaded_bytes: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct CategoryStatEntry {
    pub category: String,
    pub count: usize,
    pub total_bytes: u64,
    pub downloaded_bytes: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LifetimeStats {
    pub total_downloaded_bytes: u64,
    pub total_uploaded_bytes: u64,
    pub peak_dl_bps: u64,
    pub peak_ul_bps: u64,
    pub total_completed: u64,
    pub total_sessions: u64,
    pub total_active_secs: u64,
    pub daily: Vec<DailyStatEntry>,
    pub by_category: Vec<CategoryStatEntry>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RssFeedItem {
    pub guid: String,
    pub title: String,
    pub link: String,
    pub published: String,
    pub size_bytes: u64,
    pub downloaded: bool,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RssFeed {
    pub id: String,
    pub name: String,
    pub url: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_rss_poll_interval_mins")]
    pub poll_interval_mins: u32,
    pub last_checked: i64,
    pub last_error: String,
    pub items: Vec<RssFeedItem>,
}

impl Default for RssFeed {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            url: String::new(),
            enabled: default_true(),
            poll_interval_mins: default_rss_poll_interval_mins(),
            last_checked: 0,
            last_error: String::new(),
            items: Vec::new(),
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RssAutoRule {
    pub id: String,
    pub name: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub feed_ids: Vec<String>,
    pub must_contain: String,
    pub must_not_contain: String,
    pub use_regex: bool,
    pub category: String,
    pub tags: Vec<String>,
    pub save_path: String,
    pub apply_1g1r: bool,
    pub rom_mode: String,
    pub paused: bool,
    pub matched_count: u64,
}

impl Default for RssAutoRule {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            enabled: default_true(),
            feed_ids: Vec::new(),
            must_contain: String::new(),
            must_not_contain: String::new(),
            use_regex: false,
            category: String::new(),
            tags: Vec::new(),
            save_path: String::new(),
            apply_1g1r: false,
            rom_mode: String::new(),
            paused: false,
            matched_count: 0,
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RssStore {
    pub feeds: Vec<RssFeed>,
    pub rules: Vec<RssAutoRule>,
    pub seen_guids: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct RssRecommendation {
    pub id: String,
    pub name: String,
    pub url: String,
    pub category: String,
    pub description: String,
    pub lang: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct CreateSourceInfo {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    pub total_bytes: u64,
    pub files_count: usize,
    pub recommended_piece_length: u32,
    pub default_output_path: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CreateTorrentRequest {
    pub source_path: String,
    pub output_path: String,
    pub name: Option<String>,
    pub piece_length: u32,
    pub trackers: Vec<String>,
    pub web_seeds: Vec<String>,
    pub comment: String,
    pub private: bool,
    pub start_seeding: bool,
    pub category: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CreateTorrentProgress {
    pub active: bool,
    pub done: bool,
    pub progress: f64,
    pub pieces_hashed: usize,
    pub total_pieces: usize,
    pub output_path: String,
    pub info_hash: String,
    pub error: Option<String>,
    pub source_bytes: u64,
    pub files_count: usize,
    pub piece_length: u32,
    pub speed_bps: u64,
    pub eta_secs: Option<u64>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RuntimeStatusFlags {
    #[serde(default)]
    pub game_mode_active: bool,
    #[serde(default)]
    pub game_mode_reason: String,
    #[serde(default = "default_schedule_mode")]
    pub schedule_mode: String,
    #[serde(default)]
    pub vpn_kill_switch_active: bool,
    #[serde(default)]
    pub vpn_interface_up: bool,
    #[serde(default)]
    pub vpn_interface_ip: String,
    #[serde(default)]
    pub disk_guard_triggered: bool,
    #[serde(default)]
    pub disk_read_bps: u64,
    #[serde(default)]
    pub disk_write_bps: u64,
    #[serde(default)]
    pub floating_widget_visible: bool,
}

impl Default for RuntimeStatusFlags {
    fn default() -> Self {
        Self {
            game_mode_active: false,
            game_mode_reason: String::new(),
            schedule_mode: default_schedule_mode(),
            vpn_kill_switch_active: false,
            vpn_interface_up: false,
            vpn_interface_ip: String::new(),
            disk_guard_triggered: false,
            disk_read_bps: 0,
            disk_write_bps: 0,
            floating_widget_visible: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
    #[serde(default)]
    pub game_mode_active: bool,
    #[serde(default)]
    pub game_mode_reason: String,
    #[serde(default = "default_schedule_mode")]
    pub schedule_mode: String,
    #[serde(default)]
    pub vpn_kill_switch_active: bool,
    #[serde(default)]
    pub vpn_interface_up: bool,
    #[serde(default)]
    pub vpn_interface_ip: String,
    #[serde(default)]
    pub disk_guard_triggered: bool,
    #[serde(default)]
    pub disk_read_bps: u64,
    #[serde(default)]
    pub disk_write_bps: u64,
    #[serde(default)]
    pub floating_widget_visible: bool,
    #[serde(default)]
    pub lifetime_stats: LifetimeStats,
    #[serde(default)]
    pub create_torrent_progress: CreateTorrentProgress,
    #[serde(default)]
    pub os_language: String,
    #[serde(default)]
    pub data_dir: String,
    #[serde(default)]
    pub is_portable: bool,
}

impl Default for FullAppState {
    fn default() -> Self {
        Self {
            version: String::new(),
            settings: AppSettings::default(),
            torrents: Vec::new(),
            categories: Vec::new(),
            tags: Vec::new(),
            speed_history: Vec::new(),
            total_dl_bps: 0,
            total_up_bps: 0,
            session_downloaded_bytes: 0,
            session_uploaded_bytes: 0,
            dht_nodes: 0,
            listen_port: 0,
            external_ip: None,
            lan_ip: None,
            web_url: None,
            web_qr_svg: None,
            magnet_associated: false,
            torrent_associated: false,
            minerva: MinervaStatus::default(),
            minerva_error_code: String::new(),
            update_info: UpdateInfo::default(),
            system: SystemMetrics::default(),
            logs: Vec::new(),
            app_icon_data_uri: String::new(),
            completed_event_seq: 0,
            last_completed_name: None,
            game_mode_active: false,
            game_mode_reason: String::new(),
            schedule_mode: default_schedule_mode(),
            vpn_kill_switch_active: false,
            vpn_interface_up: false,
            vpn_interface_ip: String::new(),
            disk_guard_triggered: false,
            disk_read_bps: 0,
            disk_write_bps: 0,
            floating_widget_visible: false,
            lifetime_stats: LifetimeStats::default(),
            create_torrent_progress: CreateTorrentProgress::default(),
            os_language: String::new(),
            data_dir: String::new(),
            is_portable: false,
        }
    }
}

impl FullAppState {
    #[allow(dead_code)]
    pub fn apply_runtime_flags(&mut self, flags: &RuntimeStatusFlags) {
        self.game_mode_active = flags.game_mode_active;
        self.game_mode_reason = flags.game_mode_reason.clone();
        self.schedule_mode = flags.schedule_mode.clone();
        self.vpn_kill_switch_active = flags.vpn_kill_switch_active;
        self.vpn_interface_up = flags.vpn_interface_up;
        self.vpn_interface_ip = flags.vpn_interface_ip.clone();
        self.disk_guard_triggered = flags.disk_guard_triggered;
        self.disk_read_bps = flags.disk_read_bps;
        self.disk_write_bps = flags.disk_write_bps;
        self.floating_widget_visible = flags.floating_widget_visible;
    }
}

pub fn theme_bg_rgba(theme: &str) -> (u8, u8, u8, u8) {
    match normalize_theme_name(theme).as_str() {
        "day" => (248, 250, 253, 255),
        "night" => (6, 7, 10, 255),
        "midnight" => (10, 9, 28, 255),
        "dream" => (228, 210, 252, 255),
        "elements" => (239, 237, 228, 255),
        "gothic" => (16, 11, 20, 255),
        "energy" => (9, 18, 30, 255),
        "blade" => (15, 18, 22, 255),
        "electro" => (6, 21, 34, 255),
        "fantasy" => (19, 14, 36, 255),
        "cyberpunk_2077" => (8, 7, 12, 255),
        "warhammer_40k" => (11, 9, 8, 255),
        "city" => (185, 195, 209, 255),
        _ => (248, 250, 253, 255),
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
    // Win32 COLORREF is 0x00BBGGRR. Pure #000000 text on light themes, #FFFFFF on dark themes.
    match normalize_theme_name(theme).as_str() {
        "day" => TrayThemeColors {
            bg: 0x00FDFAF8,
            border,
            hover: 0x00F7EDE6,
            text: 0x00000000,
            muted: 0x00000000,
        },
        "dream" => TrayThemeColors {
            bg: 0x00FCEEE7,
            border,
            hover: 0x00F8C8E0,
            text: 0x00000000,
            muted: 0x00000000,
        },
        "elements" => TrayThemeColors {
            bg: 0x00F7FBFC,
            border,
            hover: 0x00D2DFE3,
            text: 0x00000000,
            muted: 0x00000000,
        },
        "city" => TrayThemeColors {
            bg: 0x00E7DCD3,
            border,
            hover: 0x00D6C5B8,
            text: 0x00000000,
            muted: 0x00000000,
        },
        "night" => TrayThemeColors {
            bg: 0x0016100D,
            border,
            hover: 0x003D2C24,
            text: 0x00FFFFFF,
            muted: 0x00FFFFFF,
        },
        "midnight" => TrayThemeColors {
            bg: 0x00301012,
            border,
            hover: 0x006B292D,
            text: 0x00FFFFFF,
            muted: 0x00FFFFFF,
        },
        "gothic" => TrayThemeColors {
            bg: 0x0021121A,
            border,
            hover: 0x004A2839,
            text: 0x00FFFFFF,
            muted: 0x00FFFFFF,
        },
        "energy" => TrayThemeColors {
            bg: 0x00301E10,
            border,
            hover: 0x006C4526,
            text: 0x00FFFFFF,
            muted: 0x00FFFFFF,
        },
        "blade" => TrayThemeColors {
            bg: 0x00221C18,
            border,
            hover: 0x004B3E34,
            text: 0x00FFFFFF,
            muted: 0x00FFFFFF,
        },
        "electro" => TrayThemeColors {
            bg: 0x0036220B,
            border,
            hover: 0x00784F1F,
            text: 0x00FFFFFF,
            muted: 0x00FFFFFF,
        },
        "fantasy" => TrayThemeColors {
            bg: 0x0036161D,
            border,
            hover: 0x0070303E,
            text: 0x00FFFFFF,
            muted: 0x00FFFFFF,
        },
        "cyberpunk_2077" => TrayThemeColors {
            bg: 0x000E0814,
            border,
            hover: 0x00241536,
            text: 0x00FFFFFF,
            muted: 0x00FFFFFF,
        },
        "warhammer_40k" => TrayThemeColors {
            bg: 0x000E1016,
            border,
            hover: 0x00202538,
            text: 0x00FFFFFF,
            muted: 0x00FFFFFF,
        },
        _ => TrayThemeColors {
            bg: 0x00FDFAF8,
            border,
            hover: 0x00F7EDE6,
            text: 0x00000000,
            muted: 0x00000000,
        },
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct PairedDevice {
    pub id: String,
    pub name: String,
    pub created_at: i64,
    pub last_used_at: i64,
    pub token_hash: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct PairedDeviceInfo {
    pub id: String,
    pub name: String,
    pub created_at: i64,
    pub last_used_at: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct RemotePcProfile {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub host_name: String,
    pub lan_ip: String,
    pub web_port: u16,
    pub instance_id: String,
    pub method: String,
    pub token_enc: String,
    pub pin_enc: String,
    pub username: String,
    pub password_enc: String,
    pub has_token: bool,
    pub has_pin: bool,
    pub has_password: bool,
    pub created_at: i64,
    pub last_connected_at: i64,
}

impl RemotePcProfile {
    pub fn redacted_for_ui(&self) -> Self {
        let mut copy = self.clone();
        copy.has_token = !self.token_enc.is_empty() || self.has_token;
        copy.has_pin = !self.pin_enc.is_empty() || self.has_pin;
        copy.has_password = !self.password_enc.is_empty() || self.has_password;
        copy.token_enc.clear();
        copy.pin_enc.clear();
        copy.password_enc.clear();
        copy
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
        assert_eq!(parsed.sidebar_width, 268);
        assert!(parsed.ecosystem_profile_sync);
        assert_eq!(parsed.nav_structure, "s1");
        assert_eq!(parsed.icon_pack, "sculpted_toy_hd");
        assert_eq!(parsed.layout_view, "flagship");
        assert!(!parsed.icon_only_nav);
        assert!(!parsed.reduced_motion);
        assert_eq!(parsed.glass_blur, 18);
        assert!(parsed.glass_enabled);
        assert!(parsed.dot_grid_enabled);
        let mut altered = parsed.clone();
        altered.glass_blur = 24;
        assert!(altered.appearance_changed_vs(&parsed));
        altered.glass_blur = 18;
        altered.glass_enabled = false;
        assert!(altered.appearance_changed_vs(&parsed));
        altered.glass_enabled = true;
        altered.dot_grid_enabled = false;
        assert!(altered.appearance_changed_vs(&parsed));
        assert!(parsed.remember_last_save_path);
        assert!(parsed.last_save_path.is_empty());
        assert!(parsed.default_category.is_empty());
        assert!(!parsed.skip_add_dialog);
        assert_eq!(parsed.torrent_management_mode, "manual");
        // 2.0.0 settings backward compatibility
        assert!(!parsed.game_mode_enabled);
        assert!(parsed.game_mode_detect_fullscreen);
        assert_eq!(parsed.game_mode_action, "limit");
        assert_eq!(parsed.game_mode_dl_limit_kbps, 512);
        assert_eq!(parsed.game_mode_ul_limit_kbps, 128);
        assert!(!parsed.game_mode_processes.is_empty());
        assert!(!parsed.schedule_grid_enabled);
        assert_eq!(parsed.schedule_grid.len(), 7);
        assert_eq!(parsed.schedule_grid[0].len(), 24);
        assert!(!parsed.auto_move_completed);
        assert!(!parsed.auto_extract_archives);
        assert!(!parsed.post_download_cmd_enabled);
        assert!(parsed.post_download_cmd.is_empty());
        assert!(parsed.disk_guard_enabled);
        assert_eq!(parsed.disk_guard_min_gb, 5);
        assert!(parsed.tracker_list_url.contains("trackers_best.txt"));
        assert!(!parsed.tracker_list_auto_update);
        assert_eq!(parsed.tracker_list_last_updated, 0);
        assert!(parsed.bind_interface.is_empty());
        assert!(!parsed.vpn_kill_switch);
        assert!(parsed.vpn_auto_resume);
        assert!(!parsed.proxy_enabled);
        assert_eq!(parsed.proxy_type, "socks5");
        assert!(parsed.proxy_host.is_empty());
        assert_eq!(parsed.proxy_port, 1080);
        assert!(parsed.proxy_username.is_empty());
        assert!(parsed.proxy_password_enc.is_empty());
        assert!(!parsed.ip_blocklist_enabled);
        assert!(parsed.ip_blocklist_url.is_empty());
        assert!(!parsed.sidebar_collapsed);
        assert!(!parsed.floating_widget_enabled);
        assert_eq!(parsed.floating_widget_opacity, 92);
        assert_eq!(parsed.floating_widget_size, "standard");
        assert!(parsed.floating_widget_always_on_top);
        assert!(parsed.floating_widget_show_graph);
        assert!(parsed.floating_widget_show_top_torrent);
        assert!(parsed.floating_widget_x.is_none());
        assert!(parsed.floating_widget_y.is_none());
        assert!(parsed.windows_toast_notifications);
        assert_eq!(parsed.table_columns.len(), 15);
        assert!(parsed.table_columns[0].visible);
        assert!(!parsed.table_columns.last().unwrap().visible);
    }

    #[test]
    fn meta_legacy_deserializes_with_defaults() {
        let old_meta = r#"{"hash":"abc123","category":"Games","added_on":1700000000}"#;
        let parsed: TorrentMeta = serde_json::from_str(old_meta).expect("parse legacy meta");
        assert_eq!(parsed.hash, "abc123");
        assert_eq!(parsed.category, "Games");
        assert_eq!(parsed.last_downloaded_bytes, 0);
        assert_eq!(parsed.last_size_bytes, 0);
        assert_eq!(parsed.last_pieces_completed, 0);
        assert_eq!(parsed.last_pieces_count, 0);
        assert!(parsed.web_seeds.is_empty());
        assert!(parsed.removed_trackers.is_empty());
        assert!(!parsed.moved_on_complete);
        assert!(!parsed.extracted_on_complete);
        assert!(!parsed.paused_by_kill_switch);
        assert!(!parsed.paused_by_disk_guard);
        assert!(!parsed.paused_by_game_mode);
        assert!(!parsed.paused_by_schedule);
        assert_eq!(parsed.active_download_secs, 0);
    }

    #[test]
    fn full_app_state_and_runtime_flags_defaults() {
        let state: FullAppState = serde_json::from_str("{}").expect("parse empty state");
        assert_eq!(state.schedule_mode, "normal");
        assert!(!state.game_mode_active);
        assert!(!state.vpn_kill_switch_active);
        assert!(!state.disk_guard_triggered);
        assert!(!state.create_torrent_progress.active);
        let prog: CreateTorrentProgress =
            serde_json::from_str(r#"{"active":true,"pieces_hashed":2,"total_pieces":4}"#)
                .expect("parse legacy create torrent progress");
        assert!(prog.active);
        assert_eq!(prog.source_bytes, 0);
        assert_eq!(prog.files_count, 0);
        assert_eq!(prog.piece_length, 0);
        assert_eq!(prog.speed_bps, 0);
        assert!(prog.eta_secs.is_none());
    }

    #[test]
    fn redacted_settings_hide_secrets_and_expose_flags() {
        let mut s = AppSettings::default();
        s.web_password = "secret".to_string();
        s.web_pin = "1234".to_string();
        s.proxy_password_enc = "enc_blob".to_string();
        s.smtp_password_enc = "smtp_secret".to_string();
        let redacted = s.redacted_for_ui();
        assert!(redacted.web_password.is_empty());
        assert!(redacted.web_pin.is_empty());
        assert!(redacted.proxy_password_enc.is_empty());
        assert!(redacted.smtp_password_enc.is_empty());
        assert!(redacted.web_password_set);
        assert!(redacted.web_pin_set);
        assert!(redacted.proxy_password_set);
        assert!(redacted.smtp_password_set);
    }

    #[test]
    fn parse_hex_colorref_handles_non_ascii_safely() {
        assert!(parse_hex_colorref("#абв").is_none());
        assert_eq!(parse_hex_colorref("#112233"), Some(0x00332211));
    }

    #[test]
    fn settings_210_deserializes_with_220_add_defaults() {
        let v210_json = r#"{
            "theme": "midnight",
            "language": "ru",
            "download_dir": "D:\\Downloads",
            "floating_widget_enabled": true,
            "floating_widget_size": "compact"
        }"#;
        let parsed: AppSettings =
            serde_json::from_str(v210_json).expect("parse 2.1.0 settings.json");
        assert_eq!(parsed.theme, "midnight");
        assert_eq!(parsed.language, "ru");
        assert!(parsed.floating_widget_enabled);
        assert_eq!(parsed.floating_widget_size, "compact");
        assert_eq!(parsed.default_stop_condition, "none");
        assert_eq!(parsed.default_content_layout, "subfolder");
        assert!(!parsed.default_add_to_top_of_queue);
        assert!(!parsed.default_skip_checking);
        assert!(parsed.default_tags.is_empty());
        assert_eq!(parsed.default_rom_filter_mode, "off");
        assert_eq!(parsed.default_rom_region_preset, "ru-eu-us-w-jp");
        assert_eq!(
            parsed.default_rom_1gar_regions,
            vec!["Japan", "USA", "Europe", "World"]
        );
        assert!(parsed.default_rom_exclude_beta);
        assert!(parsed.default_rom_exclude_proto);
        assert!(parsed.default_rom_exclude_demo);
        assert!(parsed.default_rom_exclude_sample);
        assert!(parsed.default_rom_exclude_unl);
        assert!(parsed.default_rom_exclude_pirate);
        assert!(parsed.default_rom_exclude_bios);
    }

    #[test]
    fn default_theme_is_midnight_and_icon_packs_are_prism_10() {
        assert_eq!(AppSettings::default().theme, "midnight");
        let empty_parsed: AppSettings = serde_json::from_str("{}").expect("empty json");
        assert_eq!(empty_parsed.theme, "midnight");
        assert_eq!(AppSettings::default().icon_pack, "sculpted_toy_hd");
        assert_eq!(normalize_theme_name(""), "midnight");
        assert_eq!(normalize_theme_name("unknown_theme"), "midnight");
        for pack in [
            "sculpted_toy_hd",
            "ultra_gloss_3d",
            "jewel_enamel_chrome",
            "hyper_vector_25d",
            "studio_cel_vivid",
            "anodized_neon_precision",
            "crisp_optical_glass",
            "vivid_porcelain_3d",
            "premium_ink_vivid",
            "luxe_electro_3d",
        ] {
            assert_eq!(normalize_icon_pack(pack), pack);
        }
        for legacy in [
            "minimal",
            "studio_3d",
            "neo_enamel",
            "vector_ink",
            "duotone_pro",
            "prism_crystal_3d",
            "isometric_diorama_3d",
            "candy_lacquer_studio",
            "stained_glass_facets",
            "cyber_hologram_tube",
            "tactile_clay_soft3d",
            "horology_microgear",
            "obsidian_plasma_core",
            "sovereign_3d",
            "unknown_pack",
        ] {
            assert_eq!(normalize_icon_pack(legacy), "sculpted_toy_hd");
        }
    }
}
