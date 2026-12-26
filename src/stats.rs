#![allow(dead_code)]

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Write;
#[cfg(target_os = "windows")]
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use chrono::Local;
#[cfg(target_os = "windows")]
use windows_sys::Win32::Foundation::GetLastError;
#[cfg(target_os = "windows")]
use windows_sys::Win32::Storage::FileSystem::{
    MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
};

use crate::models::{CategoryStatEntry, DailyStatEntry, LifetimeStats, TorrentView};
use crate::storage;

const MAX_DAILY_DAYS: usize = 30;
const DEFAULT_FLUSH_INTERVAL_SECS: u64 = 30;

static STATS_IO_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

pub struct StatsStore {
    path: PathBuf,
    data: LifetimeStats,
    dirty: bool,
    last_flush: Instant,
    flush_interval: Duration,
    write_seq: Arc<AtomicU64>,
}

impl StatsStore {
    pub fn load() -> Self {
        Self::load_from_path(storage::app_data_dir().join("stats.json"))
    }

    pub fn load_from_path(path: PathBuf) -> Self {
        let mut data = load_stats_file_with_fallback(&path);
        data.by_category.clear();
        prune_daily_entries(&mut data.daily);
        data.total_sessions = data.total_sessions.saturating_add(1);

        Self {
            path,
            data,
            dirty: true,
            last_flush: Instant::now(),
            flush_interval: Duration::from_secs(DEFAULT_FLUSH_INTERVAL_SECS),
            write_seq: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn save(&mut self) -> Result<(), String> {
        self.write_seq.fetch_add(1, Ordering::SeqCst);
        save_stats_to(&self.path, &self.data)?;
        self.dirty = false;
        self.last_flush = Instant::now();
        Ok(())
    }

    pub fn flush(&mut self) -> Result<(), String> {
        self.save()
    }

    pub fn flush_if_due(&mut self) -> Result<bool, String> {
        if self.dirty && self.last_flush.elapsed() >= self.flush_interval {
            self.save()?;
            return Ok(true);
        }
        Ok(false)
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn record_tick(
        &mut self,
        dl_delta_bytes: u64,
        up_delta_bytes: u64,
        dl_bps: u64,
        up_bps: u64,
        active: bool,
    ) {
        let today = Local::now().format("%Y-%m-%d").to_string();
        self.record_tick_for_date(&today, dl_delta_bytes, up_delta_bytes, dl_bps, up_bps, active);
        if self.dirty && self.last_flush.elapsed() >= self.flush_interval {
            if let Ok(handle) = tokio::runtime::Handle::try_current() {
                let path = self.path.clone();
                let snapshot = self.data.clone();
                let seq_arc = Arc::clone(&self.write_seq);
                let my_seq = seq_arc.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
                self.dirty = false;
                self.last_flush = Instant::now();
                handle.spawn_blocking(move || {
                    // Skip stale snapshot if a newer save/flush was already queued.
                    if seq_arc.load(Ordering::SeqCst) == my_seq {
                        let _ = save_stats_to(&path, &snapshot);
                    }
                });
            } else {
                let _ = self.save();
            }
        }
    }

    fn record_tick_for_date(
        &mut self,
        date: &str,
        dl_delta_bytes: u64,
        up_delta_bytes: u64,
        dl_bps: u64,
        up_bps: u64,
        active: bool,
    ) {
        if dl_delta_bytes > 0 {
            self.data.total_downloaded_bytes = self
                .data
                .total_downloaded_bytes
                .saturating_add(dl_delta_bytes);
            self.dirty = true;
        }
        if up_delta_bytes > 0 {
            self.data.total_uploaded_bytes = self
                .data
                .total_uploaded_bytes
                .saturating_add(up_delta_bytes);
            self.dirty = true;
        }
        if dl_bps > self.data.peak_dl_bps {
            self.data.peak_dl_bps = dl_bps;
            self.dirty = true;
        }
        if up_bps > self.data.peak_ul_bps {
            self.data.peak_ul_bps = up_bps;
            self.dirty = true;
        }
        if active {
            self.data.total_active_secs = self.data.total_active_secs.saturating_add(1);
            self.dirty = true;
        }

        if dl_delta_bytes > 0 || up_delta_bytes > 0 {
            if let Some(entry) = self.data.daily.iter_mut().find(|d| d.date == date) {
                entry.downloaded_bytes = entry.downloaded_bytes.saturating_add(dl_delta_bytes);
                entry.uploaded_bytes = entry.uploaded_bytes.saturating_add(up_delta_bytes);
            } else {
                self.data.daily.push(DailyStatEntry {
                    date: date.to_string(),
                    downloaded_bytes: dl_delta_bytes,
                    uploaded_bytes: up_delta_bytes,
                });
                prune_daily_entries(&mut self.data.daily);
            }
            self.dirty = true;
        }
    }

    pub fn record_completed(&mut self) {
        self.data.total_completed = self.data.total_completed.saturating_add(1);
        self.dirty = true;
    }

    pub fn snapshot(&self, torrents: &[TorrentView]) -> LifetimeStats {
        let mut snap = self.data.clone();
        snap.by_category = compute_category_breakdown(torrents);
        snap
    }

    pub fn reset(&mut self) {
        self.data = LifetimeStats::default();
        self.dirty = true;
        let _ = self.save();
    }
}

fn compute_category_breakdown(torrents: &[TorrentView]) -> Vec<CategoryStatEntry> {
    let mut map: HashMap<String, CategoryStatEntry> = HashMap::new();
    for t in torrents {
        let key = t.category.trim().to_string();
        let entry = map.entry(key.clone()).or_insert_with(|| CategoryStatEntry {
            category: key,
            count: 0,
            total_bytes: 0,
            downloaded_bytes: 0,
        });
        entry.count += 1;
        entry.total_bytes = entry.total_bytes.saturating_add(t.size_bytes);
        entry.downloaded_bytes = entry.downloaded_bytes.saturating_add(t.downloaded_bytes);
    }

    let mut list: Vec<CategoryStatEntry> = map.into_values().collect();
    list.sort_by(|a, b| {
        b.total_bytes
            .cmp(&a.total_bytes)
            .then_with(|| a.category.cmp(&b.category))
    });
    list
}

fn prune_daily_entries(daily: &mut Vec<DailyStatEntry>) {
    daily.retain(|d| !d.date.trim().is_empty());
    daily.sort_by(|a, b| a.date.cmp(&b.date));

    // Merge duplicate dates if any existed in a manually edited or recovered file
    let mut merged: Vec<DailyStatEntry> = Vec::with_capacity(daily.len());
    for entry in daily.drain(..) {
        if let Some(last) = merged.last_mut() {
            if last.date == entry.date {
                last.downloaded_bytes = last.downloaded_bytes.saturating_add(entry.downloaded_bytes);
                last.uploaded_bytes = last.uploaded_bytes.saturating_add(entry.uploaded_bytes);
                continue;
            }
        }
        merged.push(entry);
    }

    if merged.len() > MAX_DAILY_DAYS {
        let excess = merged.len() - MAX_DAILY_DAYS;
        merged.drain(0..excess);
    }
    *daily = merged;
}

fn save_stats_to(path: &Path, data: &LifetimeStats) -> Result<(), String> {
    let lock = STATS_IO_LOCK.get_or_init(|| Mutex::new(()));
    let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());

    let mut persisted = data.clone();
    persisted.by_category.clear();
    prune_daily_entries(&mut persisted.daily);

    let bak = append_suffix(path, ".bak");
    if let Ok(existing) = fs::read(path) {
        if serde_json::from_slice::<LifetimeStats>(&existing).is_ok() {
            let _ = write_bytes_atomic(&bak, &existing);
        }
    }

    let json = serde_json::to_string_pretty(&persisted)
        .map_err(|e| format!("Failed to serialize stats JSON: {e}"))?;
    write_bytes_atomic(path, json.as_bytes())?;
    if !bak.exists() {
        let _ = write_bytes_atomic(&bak, json.as_bytes());
    }
    Ok(())
}

fn load_stats_file_with_fallback(path: &Path) -> LifetimeStats {
    let tmp = append_suffix(path, ".tmp");
    let bak = append_suffix(path, ".bak");

    if let Ok(parsed) = read_json_file(path) {
        return parsed;
    }

    for candidate in [&tmp, &bak] {
        if let Ok(parsed) = read_json_file(candidate) {
            if let Ok(json) = serde_json::to_string_pretty(&parsed) {
                let _ = write_bytes_atomic(path, json.as_bytes());
            }
            return parsed;
        }
    }

    LifetimeStats::default()
}

fn read_json_file(path: &Path) -> Result<LifetimeStats, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
    if raw.trim().is_empty() {
        return Err("Empty stats file".to_string());
    }
    serde_json::from_str::<LifetimeStats>(&raw)
        .map_err(|e| format!("Invalid stats JSON in {}: {e}", path.display()))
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

fn write_bytes_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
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
            .map_err(|e| format!("Failed to sync temp file: {e}"))?;
    }
    replace_file_atomic(&tmp, path)
}

fn replace_file_atomic(tmp: &Path, dst: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let src_w = path_to_wide(tmp);
        let dst_w = path_to_wide(dst);
        let flags = MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH;
        let delays_ms = [0u64, 25, 60, 120, 240];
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

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDirGuard(PathBuf);

    impl TempDirGuard {
        fn new(label: &str) -> Self {
            let unique = format!(
                "storm_stats_test_{}_{}_{}",
                label,
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos()
            );
            let dir = std::env::temp_dir().join(unique);
            fs::create_dir_all(&dir).expect("create temp dir");
            Self(dir)
        }
    }

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn stats_save_reload_and_session_increment() {
        let dir = TempDirGuard::new("save_reload");
        let path = dir.0.join("stats.json");

        let mut store = StatsStore::load_from_path(path.clone());
        assert_eq!(store.snapshot(&[]).total_sessions, 1);
        store.record_tick(1024, 512, 200_000, 50_000, true);
        store.record_tick(2048, 256, 150_000, 80_000, true);
        store.record_completed();
        assert!(store.is_dirty());
        store.save().expect("save stats");
        assert!(!store.is_dirty());

        let reloaded = StatsStore::load_from_path(path);
        let snap = reloaded.snapshot(&[]);
        assert_eq!(snap.total_sessions, 2);
        assert_eq!(snap.total_downloaded_bytes, 3072);
        assert_eq!(snap.total_uploaded_bytes, 768);
        assert_eq!(snap.peak_dl_bps, 200_000);
        assert_eq!(snap.peak_ul_bps, 80_000);
        assert_eq!(snap.total_completed, 1);
        assert_eq!(snap.total_active_secs, 2);
        assert_eq!(snap.daily.len(), 1);
        assert_eq!(snap.daily[0].downloaded_bytes, 3072);
        assert_eq!(snap.daily[0].uploaded_bytes, 768);
    }

    #[test]
    fn stats_daily_retains_latest_30_days() {
        let dir = TempDirGuard::new("daily_30");
        let path = dir.0.join("stats.json");
        let mut store = StatsStore::load_from_path(path);

        for day in 1..=35u32 {
            let date = if day <= 31 {
                format!("2026-01-{day:02}")
            } else {
                format!("2026-02-{:02}", day - 31)
            };
            store.record_tick_for_date(&date, day as u64 * 100, day as u64 * 10, 1000, 500, true);
        }

        let snap = store.snapshot(&[]);
        assert_eq!(snap.daily.len(), 30);
        assert_eq!(snap.daily.first().unwrap().date, "2026-01-06");
        assert_eq!(snap.daily.last().unwrap().date, "2026-02-04");
        assert_eq!(snap.total_active_secs, 35);
    }

    #[test]
    fn stats_snapshot_computes_live_category_breakdown() {
        let dir = TempDirGuard::new("categories");
        let store = StatsStore::load_from_path(dir.0.join("stats.json"));

        let torrents = vec![
            TorrentView {
                category: "Games".to_string(),
                size_bytes: 5000,
                downloaded_bytes: 2500,
                ..Default::default()
            },
            TorrentView {
                category: "Games".to_string(),
                size_bytes: 3000,
                downloaded_bytes: 3000,
                ..Default::default()
            },
            TorrentView {
                category: "Movies".to_string(),
                size_bytes: 12000,
                downloaded_bytes: 12000,
                ..Default::default()
            },
            TorrentView {
                category: String::new(),
                size_bytes: 1000,
                downloaded_bytes: 500,
                ..Default::default()
            },
        ];

        let snap = store.snapshot(&torrents);
        assert_eq!(snap.by_category.len(), 3);
        assert_eq!(snap.by_category[0].category, "Movies");
        assert_eq!(snap.by_category[0].count, 1);
        assert_eq!(snap.by_category[0].total_bytes, 12000);
        assert_eq!(snap.by_category[1].category, "Games");
        assert_eq!(snap.by_category[1].count, 2);
        assert_eq!(snap.by_category[1].total_bytes, 8000);
        assert_eq!(snap.by_category[1].downloaded_bytes, 5500);
        assert_eq!(snap.by_category[2].category, "");
        assert_eq!(snap.by_category[2].count, 1);
    }

    #[test]
    fn stats_corrupted_file_recovers_from_backup_or_defaults() {
        let dir = TempDirGuard::new("corrupt");
        let path = dir.0.join("stats.json");

        let mut store = StatsStore::load_from_path(path.clone());
        store.record_tick(9999, 1111, 5000, 1000, true);
        store.save().expect("save initial");

        // Corrupt primary, verify .bak recovery
        fs::write(&path, "{broken json").expect("corrupt primary");
        let recovered = StatsStore::load_from_path(path.clone());
        let snap = recovered.snapshot(&[]);
        assert_eq!(snap.total_downloaded_bytes, 9999);
        assert_eq!(snap.total_uploaded_bytes, 1111);

        // Corrupt primary and backup, verify clean default fallback
        fs::write(&path, "not json").expect("corrupt primary again");
        fs::write(append_suffix(&path, ".bak"), "also broken").expect("corrupt bak");
        let fallback = StatsStore::load_from_path(path);
        let fallback_snap = fallback.snapshot(&[]);
        assert_eq!(fallback_snap.total_downloaded_bytes, 0);
        assert_eq!(fallback_snap.total_sessions, 1);
    }

    #[test]
    fn stats_reset_clears_and_persists() {
        let dir = TempDirGuard::new("reset");
        let path = dir.0.join("stats.json");

        let mut store = StatsStore::load_from_path(path.clone());
        store.record_tick(50_000, 25_000, 9_000, 4_000, true);
        store.record_completed();
        store.save().expect("save");

        store.reset();
        let snap = store.snapshot(&[]);
        assert_eq!(snap.total_downloaded_bytes, 0);
        assert_eq!(snap.total_uploaded_bytes, 0);
        assert_eq!(snap.peak_dl_bps, 0);
        assert_eq!(snap.peak_ul_bps, 0);
        assert_eq!(snap.total_completed, 0);
        assert_eq!(snap.total_active_secs, 0);
        assert!(snap.daily.is_empty());

        let reloaded = StatsStore::load_from_path(path);
        assert_eq!(reloaded.snapshot(&[]).total_downloaded_bytes, 0);
        assert_eq!(reloaded.snapshot(&[]).total_sessions, 1);
    }

    #[tokio::test]
    async fn stats_record_tick_offloads_flush_under_tokio_and_flush_is_sync() {
        let dir = TempDirGuard::new("async_tick");
        let path = dir.0.join("stats.json");

        let mut store = StatsStore::load_from_path(path.clone());
        store.flush_interval = Duration::ZERO;
        store.record_tick(4096, 1024, 10_000, 2_000, true);
        assert!(!store.is_dirty());

        // Wait briefly for the spawned blocking write to land on disk
        for _ in 0..40 {
            if path.is_file() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert!(path.is_file());

        store.record_tick(512, 256, 10_000, 2_000, false);
        store.flush().expect("synchronous flush");
        assert!(!store.is_dirty());

        let reloaded = StatsStore::load_from_path(path);
        assert_eq!(reloaded.snapshot(&[]).total_downloaded_bytes, 4608);
    }
}
