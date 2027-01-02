pub mod automation;
pub mod discovery;
pub mod embedded_fonts;
pub mod engine;
pub mod flat_storage;
pub mod models;
pub mod network_guard;
pub mod reseed;
pub mod stats;
pub mod storage;
pub mod tasks_snapshot;
pub mod torrent_creator;
pub mod updater;
pub mod web;

#[cfg(target_os = "windows")]
pub mod taskbar;
#[cfg(target_os = "windows")]
pub mod tray;
#[cfg(target_os = "windows")]
pub mod win_features;

#[cfg(target_os = "android")]
pub mod android;
