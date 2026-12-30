use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Write};
#[cfg(target_os = "windows")]
use std::os::windows::ffi::OsStrExt;
#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use anyhow::{anyhow, Context, Result};
use chrono::{Datelike, Local, Timelike};
use regex::RegexBuilder;
use sysinfo::{Pid, System};
#[cfg(target_os = "windows")]
use windows_sys::Win32::Foundation::{GetLastError, HWND, RECT};
#[cfg(target_os = "windows")]
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
#[cfg(target_os = "windows")]
use windows_sys::Win32::Storage::FileSystem::{
    MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
};
#[cfg(target_os = "windows")]
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetProcessIoCounters, BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW,
    IO_COUNTERS,
};
#[cfg(target_os = "windows")]
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId,
    IsWindowVisible,
};
use zip::ZipArchive;

use crate::models::{AppSettings, RssAutoRule, RssFeedItem, RssRecommendation, RssStore};
use crate::storage;

pub const RSS_USER_AGENT: &str = concat!("STORM-TORRENT/", env!("CARGO_PKG_VERSION"));
const MAX_TORRENT_DOWNLOAD_BYTES: usize = 20 * 1024 * 1024;
const MAX_RSS_FEED_BYTES: usize = 10 * 1024 * 1024;
const MAX_EXTRACT_ENTRIES: usize = 50_000;
const MAX_EXTRACT_TOTAL_BYTES: u64 = 100 * 1024 * 1024 * 1024;
const MAX_COMPRESS_RATIO: u64 = 200;
const RATIO_CHECK_MIN_BYTES: u64 = 10 * 1024 * 1024;

static RSS_IO_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
static ATOMIC_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

#[cfg(target_os = "windows")]
const DETACHED_LOW_PRIO_FLAGS: u32 = CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS;
const COPY_BUF_SIZE: usize = 64 * 1024;
const GIB_BYTES: u64 = 1024 * 1024 * 1024;

// ---------------------------------------------------------------------------
// 1. Game Mode Detector (STORM LIMITS style)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameModeCheck {
    pub active: bool,
    pub reason: String,
}

/// Detect whether Game Mode should be active based on running processes or a
/// fullscreen foreground window.
pub fn detect_game_mode(settings: &AppSettings, sys: &System) -> GameModeCheck {
    if !settings.game_mode_enabled {
        return GameModeCheck::default();
    }

    let own_pid = std::process::id();
    let targets: Vec<&str> = settings
        .game_mode_processes
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();

    if !targets.is_empty() {
        for (pid, proc_info) in sys.processes() {
            if pid.as_u32() == own_pid {
                continue;
            }
            let proc_name = proc_info.name().to_string_lossy();
            if targets
                .iter()
                .any(|target| proc_name.eq_ignore_ascii_case(target))
            {
                return GameModeCheck {
                    active: true,
                    reason: proc_name.into_owned(),
                };
            }
        }
    }

    if settings.game_mode_detect_fullscreen {
        if let Some(reason) = detect_fullscreen_foreground(sys, own_pid) {
            return GameModeCheck {
                active: true,
                reason,
            };
        }
    }

    GameModeCheck::default()
}

#[cfg(target_os = "windows")]
fn detect_fullscreen_foreground(sys: &System, own_pid: u32) -> Option<String> {
    let hwnd: HWND = unsafe { GetForegroundWindow() };
    if hwnd.is_null() {
        return None;
    }
    if unsafe { IsWindowVisible(hwnd) } == 0 {
        return None;
    }

    let mut pid: u32 = 0;
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
    }
    if pid == 0 || pid == own_pid {
        return None;
    }

    let class_name = read_window_class_name(hwnd);
    if is_ignored_shell_class(&class_name) {
        return None;
    }

    let mut rc: RECT = unsafe { std::mem::zeroed() };
    if unsafe { GetWindowRect(hwnd, &mut rc) } == 0 {
        return None;
    }
    if rc.right <= rc.left || rc.bottom <= rc.top {
        return None;
    }

    let hmon = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    if hmon.is_null() {
        return None;
    }

    let mut mi: MONITORINFO = unsafe { std::mem::zeroed() };
    mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    if unsafe { GetMonitorInfoW(hmon, &mut mi) } == 0 {
        return None;
    }

    let mon = mi.rcMonitor;
    let covers_monitor = rc.left <= mon.left
        && rc.top <= mon.top
        && rc.right >= mon.right
        && rc.bottom >= mon.bottom;
    if !covers_monitor {
        return None;
    }

    let label = sys
        .process(Pid::from_u32(pid))
        .map(|p| p.name().to_string_lossy().into_owned())
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            let title = read_window_title(hwnd);
            if title.is_empty() {
                None
            } else {
                Some(title)
            }
        })
        .unwrap_or_else(|| format!("pid:{pid}"));

    Some(format!("fullscreen:{label}"))
}

#[cfg(not(target_os = "windows"))]
fn detect_fullscreen_foreground(_sys: &System, _own_pid: u32) -> Option<String> {
    let _ = Pid::from_u32(0);
    None
}

#[cfg(target_os = "windows")]
fn is_ignored_shell_class(class_name: &str) -> bool {
    matches!(
        class_name,
        "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
    )
}

#[cfg(target_os = "windows")]
fn read_window_class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let len = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..len as usize])
}

#[cfg(target_os = "windows")]
fn read_window_title(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let len = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..len as usize])
        .trim()
        .to_string()
}

// ---------------------------------------------------------------------------
// 2. 7x24 Visual Schedule Grid Evaluator
// ---------------------------------------------------------------------------

/// Evaluate the active schedule mode ("normal", "alt", "paused", or "turbo")
/// using the 7x24 visual schedule grid or the legacy time-window fallback.
pub fn evaluate_schedule_grid(settings: &AppSettings) -> &'static str {
    let now = Local::now();
    evaluate_schedule_grid_at(
        settings,
        now.weekday().num_days_from_monday() as usize,
        now.hour() as usize,
        now.minute() as usize,
    )
}

fn evaluate_schedule_grid_at(
    settings: &AppSettings,
    weekday_mon0: usize,
    hour: usize,
    minute: usize,
) -> &'static str {
    if settings.schedule_grid_enabled && settings.schedule_grid.len() == 7 {
        let day = weekday_mon0.min(6);
        let val = settings.schedule_grid[day].get(hour).copied().unwrap_or(0);
        return match val {
            1 => "alt",
            2 => "paused",
            3 => "turbo",
            _ => "normal",
        };
    }

    if is_legacy_schedule_active(settings, weekday_mon0, hour, minute) {
        "alt"
    } else {
        "normal"
    }
}

fn is_legacy_schedule_active(
    settings: &AppSettings,
    weekday_mon0: usize,
    hour: usize,
    minute: usize,
) -> bool {
    if !settings.schedule_enabled {
        return false;
    }
    let day = weekday_mon0 as u8;
    if !settings.schedule_days.is_empty() && !settings.schedule_days.contains(&day) {
        return false;
    }
    let cur_mins = (hour as u16) * 60 + (minute as u16);
    let from_mins = settings.schedule_from_hour as u16 * 60 + settings.schedule_from_min as u16;
    let to_mins = settings.schedule_to_hour as u16 * 60 + settings.schedule_to_min as u16;
    if from_mins <= to_mins {
        cur_mins >= from_mins && cur_mins < to_mins
    } else {
        cur_mins >= from_mins || cur_mins < to_mins
    }
}

// ---------------------------------------------------------------------------
// 3. Disk I/O Speed Tracker & Disk Space Guard
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct ProcessIoSampler {
    prev_read: u64,
    prev_write: u64,
    prev_at: Instant,
}

impl Default for ProcessIoSampler {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessIoSampler {
    /// Initialize a process I/O sampler with the current Win32 I/O counters.
    pub fn new() -> Self {
        let (prev_read, prev_write) = read_process_io_counters().unwrap_or((0, 0));
        Self {
            prev_read,
            prev_write,
            prev_at: Instant::now(),
        }
    }

    /// Sample real-time `(read_bps, write_bps)` for the current process.
    pub fn sample(&mut self) -> (u64, u64) {
        let now = Instant::now();
        let Some((cur_read, cur_write)) = read_process_io_counters() else {
            return (0, 0);
        };
        let elapsed = now.saturating_duration_since(self.prev_at).as_secs_f64();
        let read_delta = cur_read.saturating_sub(self.prev_read);
        let write_delta = cur_write.saturating_sub(self.prev_write);

        self.prev_read = cur_read;
        self.prev_write = cur_write;
        self.prev_at = now;

        if elapsed <= 0.001 {
            return (0, 0);
        }

        let read_bps = (read_delta as f64 / elapsed).round().max(0.0) as u64;
        let write_bps = (write_delta as f64 / elapsed).round().max(0.0) as u64;
        (read_bps, write_bps)
    }
}

#[cfg(target_os = "windows")]
fn read_process_io_counters() -> Option<(u64, u64)> {
    let mut io: IO_COUNTERS = unsafe { std::mem::zeroed() };
    let ok = unsafe { GetProcessIoCounters(GetCurrentProcess(), &mut io) };
    if ok != 0 {
        Some((io.ReadTransferCount, io.WriteTransferCount))
    } else {
        None
    }
}

#[cfg(not(target_os = "windows"))]
fn read_process_io_counters() -> Option<(u64, u64)> {
    let raw = fs::read_to_string("/proc/self/io").ok()?;
    let mut r = 0u64;
    let mut w = 0u64;
    for line in raw.lines() {
        if let Some(val) = line.strip_prefix("read_bytes:") {
            r = val.trim().parse::<u64>().unwrap_or(0);
        } else if let Some(val) = line.strip_prefix("write_bytes:") {
            w = val.trim().parse::<u64>().unwrap_or(0);
        }
    }
    Some((r, w))
}

/// Check whether free disk space at `path` is below `min_gb` GiB.
/// Returns `Some((free_bytes, threshold_bytes))` when low, otherwise `None`.
pub fn check_disk_space_low(path: &Path, min_gb: u64) -> Option<(u64, u64)> {
    if min_gb == 0 {
        return None;
    }
    let threshold_bytes = min_gb.saturating_mul(GIB_BYTES);
    let path_str = path.to_string_lossy();
    let (free_bytes, total_bytes) = storage::disk_space_info(&path_str);
    if total_bytes == 0 {
        return None;
    }
    if free_bytes < threshold_bytes {
        Some((free_bytes, threshold_bytes))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 4. Post-Download Actions (Auto-Move, Auto-Extract, Custom Command)
// ---------------------------------------------------------------------------

/// Move completed file or directory `item_name` from `src_root` to `dst_root`.
/// Uses fast `fs::rename`, falling back to verified recursive copy + delete on
/// cross-volume (`EXDEV` / OS error 17) moves.
pub fn move_completed_content(
    src_root: &Path,
    dst_root: &Path,
    item_name: &str,
) -> Result<PathBuf> {
    let clean_item = Path::new(item_name);
    if item_name.trim().is_empty()
        || clean_item
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(anyhow!("Invalid item name for move: {item_name}"));
    }

    let src = src_root.join(clean_item);
    let dst = dst_root.join(clean_item);
    if !src.exists() {
        return Err(anyhow!("Source path does not exist: {}", src.display()));
    }

    if let (Ok(canon_src), Ok(canon_dst)) = (fs::canonicalize(&src), fs::canonicalize(dst_root)) {
        let canon_target = canon_dst.join(clean_item);
        if canon_src == canon_target {
            return Ok(dst);
        }
    }

    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create destination parent {}", parent.display()))?;
    }

    match fs::rename(&src, &dst) {
        Ok(()) => Ok(dst),
        Err(err) => {
            if is_cross_volume_error(&err) {
                copy_verify_and_remove(&src, &dst)?;
                Ok(dst)
            } else {
                Err(err).with_context(|| {
                    format!("Failed to move {} to {}", src.display(), dst.display())
                })
            }
        }
    }
}

fn is_cross_volume_error(err: &std::io::Error) -> bool {
    err.raw_os_error() == Some(17) || err.kind() == std::io::ErrorKind::CrossesDevices
}

fn copy_verify_and_remove(src: &Path, dst: &Path) -> Result<()> {
    let meta = fs::symlink_metadata(src)
        .with_context(|| format!("Failed to stat source {}", src.display()))?;
    if meta.is_dir() {
        copy_dir_verified(src, dst)?;
        fs::remove_dir_all(src)
            .with_context(|| format!("Failed to remove source directory {}", src.display()))?;
    } else {
        copy_file_verified(src, dst)?;
        fs::remove_file(src)
            .with_context(|| format!("Failed to remove source file {}", src.display()))?;
    }
    Ok(())
}

fn copy_dir_verified(src_dir: &Path, dst_dir: &Path) -> Result<()> {
    fs::create_dir_all(dst_dir)
        .with_context(|| format!("Failed to create dir {}", dst_dir.display()))?;
    for entry in fs::read_dir(src_dir)
        .with_context(|| format!("Failed to read dir {}", src_dir.display()))?
    {
        let entry = entry?;
        let entry_path = entry.path();
        let target_path = dst_dir.join(entry.file_name());
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            copy_dir_verified(&entry_path, &target_path)?;
        } else if file_type.is_file() {
            copy_file_verified(&entry_path, &target_path)?;
        }
    }
    Ok(())
}

fn copy_file_verified(src_file: &Path, dst_file: &Path) -> Result<()> {
    if let Some(parent) = dst_file.parent() {
        fs::create_dir_all(parent)?;
    }
    let src_len = fs::metadata(src_file)
        .with_context(|| format!("Failed to stat {}", src_file.display()))?
        .len();
    {
        let input = File::open(src_file)
            .with_context(|| format!("Failed to open {}", src_file.display()))?;
        let output = File::create(dst_file)
            .with_context(|| format!("Failed to create {}", dst_file.display()))?;
        let mut reader = BufReader::with_capacity(COPY_BUF_SIZE, input);
        let mut writer = BufWriter::with_capacity(COPY_BUF_SIZE, output);
        let copied = copy_buffered(&mut reader, &mut writer)?;
        writer.flush()?;
        if copied != src_len {
            let _ = fs::remove_file(dst_file);
            return Err(anyhow!(
                "Size mismatch copying {} -> {}: expected {}, copied {}",
                src_file.display(),
                dst_file.display(),
                src_len,
                copied
            ));
        }
    }
    let dst_len = fs::metadata(dst_file)?.len();
    if dst_len != src_len {
        let _ = fs::remove_file(dst_file);
        return Err(anyhow!(
            "Verified size mismatch for {}: expected {}, got {}",
            dst_file.display(),
            src_len,
            dst_len
        ));
    }
    Ok(())
}

fn copy_buffered<R: Read, W: Write>(reader: &mut R, writer: &mut W) -> Result<u64> {
    let mut buf = vec![0u8; COPY_BUF_SIZE];
    let mut total = 0u64;
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        writer.write_all(&buf[..n])?;
        total += n as u64;
    }
    Ok(total)
}

/// Scan `target` (single file or directory up to depth 2) for `.zip` and `.7z`
/// archives and extract them safely. Returns the count of extracted archives.
pub fn extract_archives_in_path(target: &Path) -> Result<usize> {
    if !target.exists() {
        return Err(anyhow!("Extract target does not exist: {}", target.display()));
    }

    let mut archives = Vec::new();
    collect_archives(target, 0, &mut archives)?;
    archives.sort();

    let mut extracted = 0usize;
    for archive in archives {
        let ext = archive
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        match ext.as_str() {
            "zip" => {
                extract_zip_archive(&archive)?;
                extracted += 1;
            }
            "7z" => {
                extract_7z_archive(&archive)?;
                extracted += 1;
            }
            _ => {}
        }
    }
    Ok(extracted)
}

fn collect_archives(path: &Path, depth: usize, out: &mut Vec<PathBuf>) -> Result<()> {
    if path.is_file() {
        if is_supported_archive(path) {
            out.push(path.to_path_buf());
        }
        return Ok(());
    }
    if !path.is_dir() || depth >= 2 {
        return Ok(());
    }
    for entry in fs::read_dir(path)
        .with_context(|| format!("Failed to read directory {}", path.display()))?
    {
        let entry = entry?;
        let child = entry.path();
        let ftype = entry.file_type()?;
        if ftype.is_file() && is_supported_archive(&child) {
            out.push(child);
        } else if ftype.is_dir() && depth + 1 < 2 {
            collect_archives(&child, depth + 1, out)?;
        }
    }
    Ok(())
}

fn is_supported_archive(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("zip") || ext.eq_ignore_ascii_case("7z"))
        .unwrap_or(false)
}

fn extract_zip_archive(archive_path: &Path) -> Result<()> {
    let parent = archive_path.parent().unwrap_or_else(|| Path::new("."));
    let stem = archive_path
        .file_stem()
        .and_then(|s| s.to_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("extracted");

    let file = File::open(archive_path)
        .with_context(|| format!("Failed to open zip archive {}", archive_path.display()))?;
    let mut archive = ZipArchive::new(BufReader::new(file))
        .with_context(|| format!("Invalid zip archive {}", archive_path.display()))?;

    if archive.len() > MAX_EXTRACT_ENTRIES {
        return Err(anyhow!(
            "Zip archive exceeds maximum entry count ({} > {})",
            archive.len(),
            MAX_EXTRACT_ENTRIES
        ));
    }

    let mut validated_names = Vec::with_capacity(archive.len());
    for i in 0..archive.len() {
        let entry = archive.by_index(i)?;
        if entry
            .unix_mode()
            .map(|m| (m & 0o170000) == 0o120000)
            .unwrap_or(false)
        {
            return Err(anyhow!("Zip symlink entry rejected: {}", entry.name()));
        }

        let uncompressed = entry.size();
        let compressed = entry.compressed_size();
        if uncompressed >= RATIO_CHECK_MIN_BYTES
            && (compressed == 0 || uncompressed / compressed > MAX_COMPRESS_RATIO)
        {
            return Err(anyhow!(
                "Zip bomb compression ratio rejected for {}: {} bytes from {} compressed bytes",
                entry.name(),
                uncompressed,
                compressed
            ));
        }

        let rel = validate_zip_entry_path(entry.name(), entry.enclosed_name())?;
        validated_names.push(rel);
    }

    let single_root = detect_single_root_dir(&validated_names);
    let base_dest = if single_root {
        parent.to_path_buf()
    } else {
        parent.join(stem)
    };
    fs::create_dir_all(&base_dest)
        .with_context(|| format!("Failed to create extract dir {}", base_dest.display()))?;
    let canon_base = fs::canonicalize(&base_dest)
        .with_context(|| format!("Failed to canonicalize extract dir {}", base_dest.display()))?;

    let mut total_written: u64 = 0;

    for i in 0..archive.len() {
        let entry = archive.by_index(i)?;
        let entry_name = entry.name().to_string();
        let declared_size = entry.size();
        let rel = &validated_names[i];
        let dest_path = base_dest.join(rel);
        if !dest_path.starts_with(&base_dest) {
            return Err(anyhow!(
                "Zip Slip path traversal blocked for entry {}",
                entry_name
            ));
        }

        if entry.is_dir() {
            if let Some(p) = dest_path.parent() {
                fs::create_dir_all(p)?;
                let canon_p = fs::canonicalize(p)?;
                if !canon_p.starts_with(&canon_base) {
                    return Err(anyhow!(
                        "Zip symlink/junction escape blocked for {}",
                        entry_name
                    ));
                }
            }
            fs::create_dir_all(&dest_path)?;
            let canon_dir = fs::canonicalize(&dest_path)?;
            if !canon_dir.starts_with(&canon_base) {
                return Err(anyhow!(
                    "Zip symlink/junction escape blocked for {}",
                    entry_name
                ));
            }
            continue;
        }

        let parent_dir = dest_path.parent().unwrap_or(&base_dest);
        fs::create_dir_all(parent_dir)?;
        let canon_parent = fs::canonicalize(parent_dir)?;
        if !canon_parent.starts_with(&canon_base) {
            return Err(anyhow!(
                "Zip symlink/junction containment check failed for {}",
                entry_name
            ));
        }
        if let Ok(meta) = fs::symlink_metadata(&dest_path) {
            if meta.file_type().is_symlink() {
                return Err(anyhow!(
                    "Refusing to overwrite symlink at {}",
                    dest_path.display()
                ));
            }
        }

        let remaining_budget = MAX_EXTRACT_TOTAL_BYTES.saturating_sub(total_written);
        if remaining_budget == 0 && declared_size > 0 {
            return Err(anyhow!(
                "Zip archive exceeds maximum extracted size ({MAX_EXTRACT_TOTAL_BYTES} bytes)"
            ));
        }

        let out_file = File::create(&dest_path)
            .with_context(|| format!("Failed to create extracted file {}", dest_path.display()))?;
        let mut writer = BufWriter::with_capacity(COPY_BUF_SIZE, out_file);
        let read_limit = declared_size.min(remaining_budget).saturating_add(1);
        let mut limited_reader = entry.take(read_limit);
        let copied = copy_buffered(&mut limited_reader, &mut writer)?;
        writer.flush()?;

        if copied > declared_size || total_written.saturating_add(copied) > MAX_EXTRACT_TOTAL_BYTES {
            drop(writer);
            let _ = fs::remove_file(&dest_path);
            return Err(anyhow!(
                "Zip archive entry {} exceeded declared or total extracted size limit",
                entry_name
            ));
        }
        total_written = total_written.saturating_add(copied);
    }
    Ok(())
}

fn validate_zip_entry_path(raw_name: &str, enclosed: Option<PathBuf>) -> Result<PathBuf> {
    if raw_name.contains('\0')
        || raw_name.starts_with('/')
        || raw_name.starts_with('\\')
        || raw_name.contains("..")
    {
        return Err(anyhow!("Zip Slip path traversal rejected: {raw_name}"));
    }
    let Some(rel) = enclosed else {
        return Err(anyhow!("Zip Slip invalid entry path rejected: {raw_name}"));
    };
    if rel.as_os_str().is_empty() {
        return Err(anyhow!("Empty zip entry path rejected"));
    }
    for comp in rel.components() {
        if !matches!(comp, Component::Normal(_)) {
            return Err(anyhow!("Zip Slip unsafe path component rejected: {raw_name}"));
        }
    }
    Ok(rel)
}

fn detect_single_root_dir(paths: &[PathBuf]) -> bool {
    let mut root: Option<std::ffi::OsString> = None;
    for p in paths {
        let mut comps = p.components();
        let Some(Component::Normal(first)) = comps.next() else {
            return false;
        };
        let has_more = comps.next().is_some();
        if !has_more {
            // A single top-level file is not a single root directory.
            return false;
        }
        match &root {
            None => root = Some(first.to_os_string()),
            Some(existing) if existing != first => return false,
            _ => {}
        }
    }
    root.is_some()
}

fn validate_7z_list_output(stdout: &str) -> Result<()> {
    let mut in_entries = false;
    let mut entry_count: usize = 0;
    let mut total_bytes: u64 = 0;
    let mut current_size: u64 = 0;
    let mut current_packed: Option<u64> = None;

    for raw_line in stdout.lines() {
        let line = raw_line.trim();
        if !in_entries {
            if line.starts_with("----------") {
                in_entries = true;
            }
            continue;
        }

        if line.is_empty() {
            if current_size >= RATIO_CHECK_MIN_BYTES {
                if let Some(packed) = current_packed {
                    if packed == 0 || current_size / packed > MAX_COMPRESS_RATIO {
                        return Err(anyhow!(
                            "7z archive entry exceeds compression ratio limit ({current_size} from {packed})"
                        ));
                    }
                }
            }
            current_size = 0;
            current_packed = None;
            continue;
        }

        if let Some((key, val)) = line.split_once('=') {
            let key = key.trim();
            let val = val.trim();
            if key.eq_ignore_ascii_case("Path") {
                entry_count += 1;
                if entry_count > MAX_EXTRACT_ENTRIES {
                    return Err(anyhow!(
                        "7z archive exceeds maximum entry count ({entry_count} > {MAX_EXTRACT_ENTRIES})"
                    ));
                }
                if val.contains('\0')
                    || val.starts_with('/')
                    || val.starts_with('\\')
                    || val.contains(':')
                    || val.split(['/', '\\']).any(|seg| seg == "..")
                {
                    return Err(anyhow!("7z unsafe entry path rejected: {val}"));
                }
            } else if key.eq_ignore_ascii_case("Symbolic Link") && !val.is_empty() {
                return Err(anyhow!("7z symbolic link entry rejected: {val}"));
            } else if key.eq_ignore_ascii_case("Hard Link") && !val.is_empty() {
                return Err(anyhow!("7z hard link entry rejected: {val}"));
            } else if key.eq_ignore_ascii_case("Mode") {
                let lower = val.to_ascii_lowercase();
                if lower.starts_with('l') {
                    return Err(anyhow!("7z symlink mode entry rejected: Mode = {val}"));
                }
            } else if key.eq_ignore_ascii_case("Size") {
                if let Ok(sz) = val.parse::<u64>() {
                    current_size = sz;
                    total_bytes = total_bytes.saturating_add(sz);
                    if total_bytes > MAX_EXTRACT_TOTAL_BYTES {
                        return Err(anyhow!(
                            "7z archive exceeds maximum extracted size ({total_bytes} > {MAX_EXTRACT_TOTAL_BYTES})"
                        ));
                    }
                }
            } else if key.eq_ignore_ascii_case("Packed Size") {
                if let Ok(pk) = val.parse::<u64>() {
                    current_packed = Some(pk);
                }
            }
        }
    }

    if current_size >= RATIO_CHECK_MIN_BYTES {
        if let Some(packed) = current_packed {
            if packed == 0 || current_size / packed > MAX_COMPRESS_RATIO {
                return Err(anyhow!(
                    "7z archive entry exceeds compression ratio limit ({current_size} from {packed})"
                ));
            }
        }
    }

    Ok(())
}

fn extract_7z_archive(archive_path: &Path) -> Result<()> {
    let seven_zip = find_7z_executable()
        .ok_or_else(|| anyhow!("7z.exe not found for {}", archive_path.display()))?;

    let mut list_cmd = Command::new(&seven_zip);
    list_cmd
        .arg("l")
        .arg("-slt")
        .arg("-p-")
        .arg("-bd")
        .stdin(std::process::Stdio::null())
        .arg(archive_path);
    #[cfg(target_os = "windows")]
    list_cmd.creation_flags(DETACHED_LOW_PRIO_FLAGS);
    let list_output = list_cmd
        .output()
        .with_context(|| format!("Failed to inspect 7z archive {}", archive_path.display()))?;

    if !list_output.status.success() {
        let stderr = String::from_utf8_lossy(&list_output.stderr);
        return Err(anyhow!(
            "7z inspection failed for {} (code {:?}): {}",
            archive_path.display(),
            list_output.status.code(),
            stderr.trim()
        ));
    }
    let stdout = String::from_utf8_lossy(&list_output.stdout);
    validate_7z_list_output(&stdout)?;

    let parent = archive_path.parent().unwrap_or_else(|| Path::new("."));
    let stem = archive_path
        .file_stem()
        .and_then(|s| s.to_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("extracted");
    let dest_dir = parent.join(stem);
    fs::create_dir_all(&dest_dir)?;

    let out_arg = format!("-o{}", dest_dir.display());
    let mut ext_cmd = Command::new(&seven_zip);
    ext_cmd
        .arg("x")
        .arg("-y")
        .arg("-p-")
        .arg("-bd")
        .arg(&out_arg)
        .arg("--")
        .arg(archive_path)
        .stdin(std::process::Stdio::null());
    #[cfg(target_os = "windows")]
    ext_cmd.creation_flags(DETACHED_LOW_PRIO_FLAGS);
    let output = ext_cmd
        .output()
        .with_context(|| format!("Failed to launch 7z for {}", archive_path.display()))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!(
            "7z extraction failed for {} (code {:?}): {}",
            archive_path.display(),
            output.status.code(),
            stderr.trim()
        ));
    }
    Ok(())
}

fn find_7z_executable() -> Option<PathBuf> {
    let candidates = [
        r"C:\Program Files\7-Zip\7z.exe",
        r"C:\Program Files (x86)\7-Zip\7z.exe",
    ];
    for c in candidates {
        let p = Path::new(c);
        if p.is_file() {
            return Some(p.to_path_buf());
        }
    }
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let p = dir.join("7z.exe");
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

/// Split a Windows command line template into argument tokens, supporting
/// double-quoted segments and `\"` escapes while preserving unquoted Windows
/// backslashes.
pub fn split_windows_command_line(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut in_token = false;
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let mut i = 0usize;

    while i < len {
        let ch = chars[i];
        if !in_quotes && ch.is_whitespace() {
            if in_token {
                args.push(std::mem::take(&mut current));
                in_token = false;
            }
            i += 1;
            continue;
        }

        if ch == '\\' {
            let mut slashes = 0usize;
            while i < len && chars[i] == '\\' {
                slashes += 1;
                i += 1;
            }
            if i < len && chars[i] == '"' {
                for _ in 0..(slashes / 2) {
                    current.push('\\');
                }
                if slashes % 2 == 1 {
                    current.push('"');
                    in_token = true;
                } else {
                    in_quotes = !in_quotes;
                    in_token = true;
                }
                i += 1;
            } else {
                for _ in 0..slashes {
                    current.push('\\');
                }
                in_token = true;
            }
            continue;
        }

        if ch == '"' {
            in_quotes = !in_quotes;
            in_token = true;
            i += 1;
            continue;
        }

        current.push(ch);
        in_token = true;
        i += 1;
    }

    if in_token {
        args.push(current);
    }
    args
}

fn is_batch_script_program(program: &str) -> bool {
    let lower = program.trim().to_ascii_lowercase();
    if lower.ends_with(".bat") || lower.ends_with(".cmd") || lower.ends_with(".ps1") || lower.ends_with(".vbs") {
        return true;
    }
    let base = Path::new(&lower)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(&lower);
    matches!(
        base,
        "cmd" | "cmd.exe" | "powershell" | "powershell.exe" | "pwsh" | "pwsh.exe" | "wscript" | "wscript.exe" | "cscript" | "cscript.exe" | "mshta" | "mshta.exe"
    )
}

fn has_unsafe_batch_metachar(val: &str) -> bool {
    val.chars().any(|c| {
        matches!(
            c,
            '&' | '|' | '<' | '>' | '^' | '%' | '!' | '"' | ';' | '`' | '$' | '\r' | '\n' | '\0'
        )
    })
}

/// Tokenize `template`, expand `%N`, `%F`, `%D`, `%I`, `%C`, `%T` placeholders
/// per argument without invoking `cmd.exe`, and validate batch script safety.
pub fn build_post_download_command_args(
    template: &str,
    name: &str,
    content_path: &str,
    save_dir: &str,
    info_hash: &str,
    category: &str,
    tags: &[String],
) -> Result<(String, Vec<String>)> {
    let trimmed = template.trim();
    if trimmed.is_empty() {
        return Err(anyhow!("Post-download command template is empty"));
    }

    let raw_tokens = split_windows_command_line(trimmed);
    if raw_tokens.is_empty() {
        return Err(anyhow!("Post-download command has no executable"));
    }

    let program = expand_post_command_template(
        &raw_tokens[0],
        name,
        content_path,
        save_dir,
        info_hash,
        category,
        tags,
    );
    if program.trim().is_empty() {
        return Err(anyhow!("Post-download command executable is empty"));
    }

    let is_batch = is_batch_script_program(&program);
    if is_batch {
        let clean_tags = tags.join(",");
        let values = [name, content_path, save_dir, info_hash, category, clean_tags.as_str()];
        let markers = ["%N", "%F", "%D", "%I", "%C", "%T"];
        for (marker, raw_val) in markers.iter().zip(values.iter()) {
            let used = raw_tokens.iter().any(|tok| tok.contains(marker));
            if used && has_unsafe_batch_metachar(&sanitize_cmd_value(raw_val)) {
                return Err(anyhow!(
                    "Refusing to pass shell metacharacters in {marker} to batch script"
                ));
            }
        }
    }

    let args: Vec<String> = raw_tokens[1..]
        .iter()
        .map(|tok| {
            expand_post_command_template(
                tok,
                name,
                content_path,
                save_dir,
                info_hash,
                category,
                tags,
            )
        })
        .collect();

    Ok((program, args))
}

/// Expand `%N`, `%F`, `%D`, `%I`, `%C`, `%T` placeholders in `template` and
/// spawn the executable directly with `CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS`
/// without invoking `cmd.exe`.
pub fn run_post_download_command(
    template: &str,
    name: &str,
    content_path: &str,
    save_dir: &str,
    info_hash: &str,
    category: &str,
    tags: &[String],
) -> Result<()> {
    let trimmed = template.trim();
    if trimmed.is_empty() {
        return Ok(());
    }

    let (program, args) = build_post_download_command_args(
        trimmed,
        name,
        content_path,
        save_dir,
        info_hash,
        category,
        tags,
    )?;

    let mut cmd = Command::new(&program);
    cmd.args(&args);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(DETACHED_LOW_PRIO_FLAGS);
    let mut child = cmd
        .spawn()
        .with_context(|| format!("Failed to spawn post-download command: {program}"))?;

    std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            match child.try_wait() {
                Ok(Some(_)) | Err(_) => break,
                Ok(None) => {
                    if Instant::now() >= deadline {
                        let _ = child.kill();
                        let _ = child.wait();
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(250));
                }
            }
        }
    });

    Ok(())
}

fn expand_post_command_template(
    template: &str,
    name: &str,
    content_path: &str,
    save_dir: &str,
    info_hash: &str,
    category: &str,
    tags: &[String],
) -> String {
    let clean_name = sanitize_cmd_value(name);
    let clean_content = sanitize_cmd_value(content_path);
    let clean_save = sanitize_cmd_value(save_dir);
    let clean_hash = sanitize_cmd_value(info_hash);
    let clean_cat = sanitize_cmd_value(category);
    let clean_tags = sanitize_cmd_value(&tags.join(","));

    let mut out = String::with_capacity(template.len() + 64);
    let mut chars = template.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '%' {
            match chars.peek().copied() {
                Some('N') => {
                    chars.next();
                    out.push_str(&clean_name);
                }
                Some('F') => {
                    chars.next();
                    out.push_str(&clean_content);
                }
                Some('D') => {
                    chars.next();
                    out.push_str(&clean_save);
                }
                Some('I') => {
                    chars.next();
                    out.push_str(&clean_hash);
                }
                Some('C') => {
                    chars.next();
                    out.push_str(&clean_cat);
                }
                Some('T') => {
                    chars.next();
                    out.push_str(&clean_tags);
                }
                _ => out.push('%'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn sanitize_cmd_value(raw: &str) -> String {
    raw.chars()
        .filter(|&c| c != '\r' && c != '\n' && c != '\0')
        .collect()
}

// ---------------------------------------------------------------------------
// 5. RSS Feed Parser, Persistence & Auto-Download Rule Matcher
// ---------------------------------------------------------------------------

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

fn write_bytes_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let seq = ATOMIC_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_path = append_suffix(path, &format!(".{}.{}.tmp", std::process::id(), seq));

    {
        let mut f = File::create(&tmp_path)
            .with_context(|| format!("Failed to create temp RSS store {}", tmp_path.display()))?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }

    #[cfg(target_os = "windows")]
    {
        let src_w = path_to_wide(&tmp_path);
        let dst_w = path_to_wide(path);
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

        let _ = fs::remove_file(&tmp_path);
        Err(anyhow!(
            "MoveFileExW failed ({} -> {}): win32 error {last_err}",
            tmp_path.display(),
            path.display()
        ))
    }

    #[cfg(not(target_os = "windows"))]
    {
        if let Err(err) = fs::rename(&tmp_path, path) {
            let _ = fs::remove_file(&tmp_path);
            return Err(anyhow!(
                "Failed to rename {} -> {}: {err}",
                tmp_path.display(),
                path.display()
            ));
        }
        Ok(())
    }
}

/// Load the RSS store from `app_data_dir()/rss.json`, returning defaults on error.
pub fn load_rss_store() -> RssStore {
    let path = storage::app_data_dir().join("rss.json");
    load_rss_store_from(&path)
}

fn load_rss_store_from(path: &Path) -> RssStore {
    let lock = RSS_IO_LOCK.get_or_init(|| Mutex::new(()));
    let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
    let bak = append_suffix(path, ".bak");
    let tmp = append_suffix(path, ".tmp");

    if let Ok(raw) = fs::read_to_string(path) {
        if let Ok(parsed) = serde_json::from_str::<RssStore>(&raw) {
            if !bak.exists() {
                let _ = write_bytes_atomic(&bak, raw.as_bytes());
            }
            return parsed;
        }
    }

    for candidate in [&tmp, &bak] {
        if let Ok(raw) = fs::read_to_string(candidate) {
            if let Ok(parsed) = serde_json::from_str::<RssStore>(&raw) {
                let _ = write_bytes_atomic(path, raw.as_bytes());
                return parsed;
            }
        }
    }

    RssStore::default()
}

/// Atomically persist the RSS store to `app_data_dir()/rss.json`.
pub fn save_rss_store(store: &RssStore) -> Result<()> {
    let path = storage::app_data_dir().join("rss.json");
    save_rss_store_to(&path, store)
}

fn save_rss_store_to(path: &Path, store: &RssStore) -> Result<()> {
    let lock = RSS_IO_LOCK.get_or_init(|| Mutex::new(()));
    let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
    let bak = append_suffix(path, ".bak");

    if let Ok(existing) = fs::read(path) {
        if serde_json::from_slice::<RssStore>(&existing).is_ok() {
            let _ = write_bytes_atomic(&bak, &existing);
        }
    }

    let json = serde_json::to_string_pretty(store)?;
    write_bytes_atomic(path, json.as_bytes())?;
    if !bak.exists() {
        let _ = write_bytes_atomic(&bak, json.as_bytes());
    }
    Ok(())
}

/// Curated legal, open-source, Linux distribution, and public-domain archive RSS feeds.
pub fn rss_recommendations() -> Vec<RssRecommendation> {
    vec![
        RssRecommendation {
            id: "arch-linux".to_string(),
            name: "Arch Linux Releases".to_string(),
            url: "https://archlinux.org/feeds/releases/".to_string(),
            category: "Linux".to_string(),
            description: "Official Arch Linux ISO release torrent feed.".to_string(),
            lang: "en".to_string(),
        },
        RssRecommendation {
            id: "foss-torrents".to_string(),
            name: "FOSS Torrents (Linux & Open Source)".to_string(),
            url: "https://fosstorrents.com/feed/torrents.xml".to_string(),
            category: "Linux".to_string(),
            description: "Direct .torrent feed for Ubuntu, Debian, Linux Mint, LibreOffice, and more.".to_string(),
            lang: "en".to_string(),
        },
        RssRecommendation {
            id: "fedora-torrents".to_string(),
            name: "Fedora Project Torrents".to_string(),
            url: "https://torrent.fedoraproject.org/rss20.xml".to_string(),
            category: "Linux".to_string(),
            description: "Official Fedora Workstation, Server, and Spins BitTorrent feed.".to_string(),
            lang: "en".to_string(),
        },
        RssRecommendation {
            id: "linux-tracker".to_string(),
            name: "LinuxTracker".to_string(),
            url: "https://linuxtracker.org/rss_torrents.php".to_string(),
            category: "Linux".to_string(),
            description: "Community-maintained Linux distribution ISO torrent feed.".to_string(),
            lang: "en".to_string(),
        },
        RssRecommendation {
            id: "foss-torrents-news".to_string(),
            name: "FOSS Torrents Updates".to_string(),
            url: "https://fosstorrents.com/feed/rss.xml".to_string(),
            category: "Software".to_string(),
            description: "Latest open-source software and operating system release notices.".to_string(),
            lang: "en".to_string(),
        },
        RssRecommendation {
            id: "ubuntu-fridge".to_string(),
            name: "Ubuntu Releases & News".to_string(),
            url: "https://fridge.ubuntu.com/feed/".to_string(),
            category: "Linux".to_string(),
            description: "Official Ubuntu release announcements and community updates.".to_string(),
            lang: "en".to_string(),
        },
        RssRecommendation {
            id: "debian-news".to_string(),
            name: "Debian Project News".to_string(),
            url: "https://www.debian.org/News/news".to_string(),
            category: "Linux".to_string(),
            description: "Official Debian GNU/Linux release and project news feed.".to_string(),
            lang: "en".to_string(),
        },
        RssRecommendation {
            id: "archive-software".to_string(),
            name: "Internet Archive Software".to_string(),
            url: "https://archive.org/services/collection-rss.php?collection=software".to_string(),
            category: "Archive".to_string(),
            description: "Free, open-source, and historical software collections from Archive.org.".to_string(),
            lang: "en".to_string(),
        },
        RssRecommendation {
            id: "archive-public-domain-films".to_string(),
            name: "Internet Archive Public Domain Films".to_string(),
            url: "https://archive.org/services/collection-rss.php?collection=feature_films".to_string(),
            category: "Movies".to_string(),
            description: "Public domain classic feature films hosted by Internet Archive.".to_string(),
            lang: "en".to_string(),
        },
        RssRecommendation {
            id: "archive-audio".to_string(),
            name: "Internet Archive Audio".to_string(),
            url: "https://archive.org/services/collection-rss.php?collection=audio".to_string(),
            category: "Audio".to_string(),
            description: "Open-license audio recordings, podcasts, and audiobooks.".to_string(),
            lang: "en".to_string(),
        },
    ]
}

async fn read_response_bytes_capped(
    mut resp: reqwest::Response,
    max_bytes: usize,
    label: &str,
) -> Result<Vec<u8>> {
    if let Some(len) = resp.content_length() {
        if len > max_bytes as u64 {
            return Err(anyhow!(
                "{label} exceeds maximum size limit ({len} > {max_bytes} bytes)"
            ));
        }
    }

    let prealloc = resp
        .content_length()
        .map(|n| (n as usize).min(max_bytes).min(1024 * 1024))
        .unwrap_or(0);
    let mut buf = Vec::with_capacity(prealloc);

    while let Some(chunk) = resp
        .chunk()
        .await
        .with_context(|| format!("Failed reading streamed {label} chunk"))?
    {
        if buf.len().saturating_add(chunk.len()) > max_bytes {
            return Err(anyhow!(
                "{label} exceeds maximum size limit ({max_bytes} bytes)"
            ));
        }
        buf.extend_from_slice(&chunk);
    }

    Ok(buf)
}

/// Download raw `.torrent` file bytes from an HTTP(S) URL with validation.
pub async fn download_torrent_bytes_from_url(
    client: &reqwest::Client,
    url: &str,
) -> Result<Vec<u8>> {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return Err(anyhow!("Torrent download URL must use http:// or https://"));
    }
    let resp = client
        .get(trimmed)
        .header(reqwest::header::USER_AGENT, RSS_USER_AGENT)
        .header(
            reqwest::header::ACCEPT,
            "application/x-bittorrent, application/octet-stream, */*;q=0.8",
        )
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .with_context(|| format!("Failed to download .torrent from {trimmed}"))?
        .error_for_status()
        .with_context(|| format!("HTTP error downloading .torrent from {trimmed}"))?;

    let bytes = read_response_bytes_capped(resp, MAX_TORRENT_DOWNLOAD_BYTES, "Remote .torrent file").await?;
    if bytes.is_empty() {
        return Err(anyhow!("Remote server returned an empty .torrent response"));
    }
    if bytes[0] != b'd' {
        return Err(anyhow!(
            "URL did not return a valid .torrent file (expected bencoded dictionary)"
        ));
    }
    Ok(bytes)
}

/// Fetch and parse an RSS 2.0 or Atom feed from `url`.
pub async fn fetch_rss_feed(client: &reqwest::Client, url: &str) -> Result<Vec<RssFeedItem>> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err(anyhow!("RSS feed URL is empty"));
    }
    let lower = trimmed.to_ascii_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return Err(anyhow!("RSS feed URL must use http:// or https://"));
    }
    let resp = client
        .get(trimmed)
        .header(reqwest::header::USER_AGENT, RSS_USER_AGENT)
        .header(
            reqwest::header::ACCEPT,
            "application/rss+xml, application/atom+xml, application/xml, text/xml;q=0.9, */*;q=0.8",
        )
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .with_context(|| format!("Failed to fetch RSS feed {trimmed}"))?
        .error_for_status()
        .with_context(|| format!("HTTP error fetching RSS feed {trimmed}"))?;
    let bytes = read_response_bytes_capped(resp, MAX_RSS_FEED_BYTES, "RSS feed").await?;
    let body = String::from_utf8_lossy(&bytes);
    Ok(parse_rss_or_atom(&body))
}

/// Parse RSS 2.0 (`<item>`) or Atom (`<entry>`) XML into `RssFeedItem` entries.
/// Never panics on malformed XML, CDATA blocks, or HTML entities.
pub fn parse_rss_or_atom(xml: &str) -> Vec<RssFeedItem> {
    let rss_blocks = extract_element_blocks(xml, "item");
    if !rss_blocks.is_empty() {
        return rss_blocks.into_iter().filter_map(parse_rss_item).collect();
    }
    let atom_blocks = extract_element_blocks(xml, "entry");
    atom_blocks.into_iter().filter_map(parse_atom_entry).collect()
}

fn parse_rss_item(block: &str) -> Option<RssFeedItem> {
    let title = extract_first_tag_text(block, &["title"]).unwrap_or_default();
    let guid_raw = extract_first_tag_text(block, &["guid"]).unwrap_or_default();
    let link_tag = extract_first_tag_text(block, &["link"]).unwrap_or_default();
    let magnet_uri = extract_first_tag_text(
        block,
        &["magnetURI", "torrent:magnetURI", "magneturi"],
    )
    .unwrap_or_default();
    let published = extract_first_tag_text(
        block,
        &["pubDate", "published", "dc:date", "updated"],
    )
    .unwrap_or_default();

    let mut enc_url = String::new();
    let mut enc_type = String::new();
    let mut enc_len = 0u64;
    for attrs in find_tag_attributes(block, "enclosure") {
        if let Some(u) = get_attr(attrs, "url") {
            let decoded = decode_xml_text(&u);
            let t = get_attr(attrs, "type").unwrap_or_default();
            let l = get_attr(attrs, "length")
                .and_then(|s| s.trim().parse::<u64>().ok())
                .unwrap_or(0);
            if enc_url.is_empty() || is_torrent_or_magnet(&decoded, &t) {
                enc_url = decoded;
                enc_type = t;
                enc_len = l;
                if is_torrent_or_magnet(&enc_url, &enc_type) {
                    break;
                }
            }
        }
    }

    let size_bytes = if enc_len > 0 {
        enc_len
    } else {
        extract_first_tag_text(block, &["torrent:contentLength", "contentLength"])
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(0)
    };

    let link = select_preferred_link(&enc_url, &enc_type, &magnet_uri, &link_tag);
    let guid = if !guid_raw.is_empty() {
        guid_raw
    } else if !link.is_empty() {
        link.clone()
    } else {
        title.clone()
    };

    if title.is_empty() && link.is_empty() && guid.is_empty() {
        return None;
    }

    Some(RssFeedItem {
        guid,
        title,
        link,
        published,
        size_bytes,
        downloaded: false,
    })
}

fn parse_atom_entry(block: &str) -> Option<RssFeedItem> {
    let title = extract_first_tag_text(block, &["title"]).unwrap_or_default();
    let id_raw = extract_first_tag_text(block, &["id"]).unwrap_or_default();
    let published = extract_first_tag_text(block, &["updated", "published"]).unwrap_or_default();
    let magnet_uri = extract_first_tag_text(
        block,
        &["magnetURI", "torrent:magnetURI", "magneturi"],
    )
    .unwrap_or_default();

    let mut enclosure_url = String::new();
    let mut enclosure_type = String::new();
    let mut enclosure_len = 0u64;
    let mut alternate_url = String::new();
    let mut first_url = String::new();

    for attrs in find_tag_attributes(block, "link") {
        let Some(href_raw) = get_attr(attrs, "href") else {
            continue;
        };
        let href = decode_xml_text(&href_raw);
        if href.is_empty() {
            continue;
        }
        let rel = get_attr(attrs, "rel").unwrap_or_default();
        let link_type = get_attr(attrs, "type").unwrap_or_default();
        let len = get_attr(attrs, "length")
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(0);

        if first_url.is_empty() {
            first_url = href.clone();
        }
        if rel.eq_ignore_ascii_case("enclosure") || is_torrent_or_magnet(&href, &link_type) {
            if enclosure_url.is_empty() || is_torrent_or_magnet(&href, &link_type) {
                enclosure_url = href;
                enclosure_type = link_type;
                enclosure_len = len;
            }
        } else if rel.eq_ignore_ascii_case("alternate") && alternate_url.is_empty() {
            alternate_url = href;
        }
    }

    let fallback_link = if !alternate_url.is_empty() {
        alternate_url
    } else if !first_url.is_empty() {
        first_url
    } else {
        extract_first_tag_text(block, &["link"]).unwrap_or_default()
    };

    let link = select_preferred_link(&enclosure_url, &enclosure_type, &magnet_uri, &fallback_link);
    let guid = if !id_raw.is_empty() {
        id_raw
    } else if !link.is_empty() {
        link.clone()
    } else {
        title.clone()
    };

    if title.is_empty() && link.is_empty() && guid.is_empty() {
        return None;
    }

    Some(RssFeedItem {
        guid,
        title,
        link,
        published,
        size_bytes: enclosure_len,
        downloaded: false,
    })
}

fn select_preferred_link(
    enclosure_url: &str,
    enclosure_type: &str,
    magnet_uri: &str,
    fallback_link: &str,
) -> String {
    if !enclosure_url.is_empty() && is_torrent_or_magnet(enclosure_url, enclosure_type) {
        return enclosure_url.to_string();
    }
    if !magnet_uri.is_empty() {
        return magnet_uri.to_string();
    }
    if !fallback_link.is_empty() {
        return fallback_link.to_string();
    }
    enclosure_url.to_string()
}

fn is_torrent_or_magnet(url: &str, mime_type: &str) -> bool {
    let u = url.trim().to_ascii_lowercase();
    let m = mime_type.trim().to_ascii_lowercase();
    u.starts_with("magnet:")
        || u.ends_with(".torrent")
        || u.contains(".torrent?")
        || m.contains("bittorrent")
}

fn extract_element_blocks<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
    let mut blocks = Vec::new();
    let open_prefix = format!("<{tag}");
    let close_tag = format!("</{tag}>");
    let lower = xml.to_ascii_lowercase();
    let mut cursor = 0usize;

    while cursor < lower.len() {
        let Some(rel_start) = lower[cursor..].find(&open_prefix) else {
            break;
        };
        let start = cursor + rel_start;
        let after_name = start + open_prefix.len();
        let Some(next_ch) = lower[after_name..].chars().next() else {
            break;
        };
        if next_ch != '>' && !next_ch.is_ascii_whitespace() {
            cursor = after_name;
            continue;
        }
        let Some(rel_open_end) = lower[after_name..].find('>') else {
            break;
        };
        let content_start = after_name + rel_open_end + 1;
        if content_start > after_name && lower.as_bytes().get(content_start - 2) == Some(&b'/') {
            cursor = content_start;
            continue;
        }
        let Some(rel_close) = lower[content_start..].find(&close_tag) else {
            break;
        };
        let content_end = content_start + rel_close;
        blocks.push(&xml[content_start..content_end]);
        cursor = content_end + close_tag.len();
    }
    blocks
}

fn extract_first_tag_text(block: &str, tags: &[&str]) -> Option<String> {
    for tag in tags {
        if let Some(val) = extract_tag_inner_text(block, tag) {
            let trimmed = val.trim().to_string();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    None
}

fn extract_tag_inner_text(block: &str, tag: &str) -> Option<String> {
    let lower = block.to_ascii_lowercase();
    let tag_lower = tag.to_ascii_lowercase();
    let open_prefix = format!("<{tag_lower}");
    let close_tag = format!("</{tag_lower}>");
    let mut cursor = 0usize;

    while cursor < lower.len() {
        let rel_start = lower[cursor..].find(&open_prefix)?;
        let start = cursor + rel_start;
        let after_name = start + open_prefix.len();
        let next_ch = lower[after_name..].chars().next()?;
        if next_ch != '>' && !next_ch.is_ascii_whitespace() && next_ch != '/' {
            cursor = after_name;
            continue;
        }
        let rel_open_end = lower[after_name..].find('>')?;
        let content_start = after_name + rel_open_end + 1;
        if content_start >= 2 && lower.as_bytes().get(content_start - 2) == Some(&b'/') {
            cursor = content_start;
            continue;
        }
        let rel_close = lower[content_start..].find(&close_tag)?;
        let content_end = content_start + rel_close;
        return Some(decode_xml_text(&block[content_start..content_end]));
    }
    None
}

fn find_tag_attributes<'a>(block: &'a str, tag: &str) -> Vec<&'a str> {
    let lower = block.to_ascii_lowercase();
    let open_prefix = format!("<{}", tag.to_ascii_lowercase());
    let mut results = Vec::new();
    let mut cursor = 0usize;

    while cursor < lower.len() {
        let Some(rel_start) = lower[cursor..].find(&open_prefix) else {
            break;
        };
        let start = cursor + rel_start;
        let after_name = start + open_prefix.len();
        let Some(next_ch) = lower[after_name..].chars().next() else {
            break;
        };
        if next_ch != '>' && !next_ch.is_ascii_whitespace() && next_ch != '/' {
            cursor = after_name;
            continue;
        }
        let Some(rel_end) = lower[after_name..].find('>') else {
            break;
        };
        let end = after_name + rel_end;
        let raw_attrs = block[after_name..end].trim_end_matches('/').trim();
        results.push(raw_attrs);
        cursor = end + 1;
    }
    results
}

fn get_attr(attrs: &str, name: &str) -> Option<String> {
    let bytes = attrs.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    while i < len {
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let key_start = i;
        while i < len && !bytes[i].is_ascii_whitespace() && bytes[i] != b'=' {
            i += 1;
        }
        let key = &attrs[key_start..i];
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len || bytes[i] != b'=' {
            continue;
        }
        i += 1;
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len {
            break;
        }
        let val = if bytes[i] == b'"' || bytes[i] == b'\'' {
            let quote = bytes[i];
            i += 1;
            let val_start = i;
            while i < len && bytes[i] != quote {
                i += 1;
            }
            let slice = &attrs[val_start..i];
            if i < len {
                i += 1;
            }
            slice
        } else {
            let val_start = i;
            while i < len && !bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            &attrs[val_start..i]
        };
        if key.eq_ignore_ascii_case(name) {
            return Some(val.to_string());
        }
    }
    None
}

fn decode_xml_text(raw: &str) -> String {
    let mut stripped = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(cdata_start) = rest.find("<![CDATA[") {
        stripped.push_str(&rest[..cdata_start]);
        let after_marker = &rest[cdata_start + 9..];
        if let Some(cdata_end) = after_marker.find("]]>") {
            stripped.push_str(&after_marker[..cdata_end]);
            rest = &after_marker[cdata_end + 3..];
        } else {
            stripped.push_str(after_marker);
            rest = "";
            break;
        }
    }
    stripped.push_str(rest);
    decode_html_entities(&stripped).trim().to_string()
}

fn decode_html_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp..];
        if let Some(semi) = after.find(';').filter(|&idx| idx <= 12) {
            let entity = &after[1..semi];
            if let Some(decoded) = decode_single_entity(entity) {
                out.push_str(&decoded);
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

fn decode_single_entity(entity: &str) -> Option<String> {
    match entity {
        "amp" => Some("&".to_string()),
        "lt" => Some("<".to_string()),
        "gt" => Some(">".to_string()),
        "quot" => Some("\"".to_string()),
        "apos" | "#39" | "#x27" | "#X27" => Some("'".to_string()),
        "nbsp" => Some(" ".to_string()),
        _ if entity.starts_with("#x") || entity.starts_with("#X") => {
            u32::from_str_radix(&entity[2..], 16)
                .ok()
                .and_then(char::from_u32)
                .map(|c| c.to_string())
        }
        _ if entity.starts_with('#') => entity[1..]
            .parse::<u32>()
            .ok()
            .and_then(char::from_u32)
            .map(|c| c.to_string()),
        _ => None,
    }
}

/// Evaluate whether an `RssAutoRule` matches an `RssFeedItem` from `feed_id`.
/// Supports case-insensitive regex mode as well as wildcard/substring tokens.
pub fn rule_matches_item(rule: &RssAutoRule, feed_id: &str, item: &RssFeedItem) -> bool {
    if !rule.enabled {
        return false;
    }
    if !rule.feed_ids.is_empty() && !rule.feed_ids.iter().any(|id| id == feed_id) {
        return false;
    }

    let title = item.title.trim();
    if title.is_empty() {
        return false;
    }

    let must = rule.must_contain.trim();
    let must_not = rule.must_not_contain.trim();

    if rule.use_regex {
        if !must.is_empty() {
            let Ok(re) = RegexBuilder::new(must).case_insensitive(true).build() else {
                return false;
            };
            if !re.is_match(title) {
                return false;
            }
        }
        if !must_not.is_empty() {
            let Ok(re) = RegexBuilder::new(must_not).case_insensitive(true).build() else {
                return false;
            };
            if re.is_match(title) {
                return false;
            }
        }
        return true;
    }

    let must_tokens = split_rule_tokens(must);
    if !must_tokens.is_empty()
        && !must_tokens
            .iter()
            .any(|tok| wildcard_or_substr_match(tok, title))
    {
        return false;
    }

    let not_tokens = split_rule_tokens(must_not);
    if not_tokens
        .iter()
        .any(|tok| wildcard_or_substr_match(tok, title))
    {
        return false;
    }

    true
}

fn split_rule_tokens(raw: &str) -> Vec<&str> {
    raw.split([',', '\n', '\r', '|'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect()
}

fn wildcard_or_substr_match(pattern: &str, haystack: &str) -> bool {
    if !pattern.contains('*') && !pattern.contains('?') {
        return haystack
            .to_ascii_lowercase()
            .contains(&pattern.to_ascii_lowercase());
    }

    let mut regex_pat = String::with_capacity(pattern.len() * 2);
    for ch in pattern.chars() {
        match ch {
            '*' => regex_pat.push_str(".*"),
            '?' => regex_pat.push('.'),
            other => regex_pat.push_str(&regex::escape(&other.to_string())),
        }
    }
    RegexBuilder::new(&regex_pat)
        .case_insensitive(true)
        .dot_matches_new_line(true)
        .build()
        .map(|re| re.is_match(haystack))
        .unwrap_or(false)
}

// ---------------------------------------------------------------------------
// Unit Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    #[test]
    fn powershell_interpreter_rejects_shell_metacharacters() {
        let res = build_post_download_command_args(
            "powershell.exe -NoProfile -Command Write-Host %N",
            "game;calc.exe",
            "C:\\Downloads\\game",
            "C:\\Downloads",
            "abc123",
            "games",
            &[],
        );
        assert!(res.is_err(), "PowerShell interpreter must reject ';' metacharacter in %N");
        let ok = build_post_download_command_args(
            "powershell.exe -NoProfile -File C:\\Tools\\notify.ps1 %N",
            "Clean Release 2026",
            "C:\\Downloads\\Clean",
            "C:\\Downloads",
            "abc123",
            "games",
            &[],
        );
        assert!(ok.is_ok(), "Clean %N without shell metacharacters must succeed");
    }

    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    static TEST_SEQ: AtomicU64 = AtomicU64::new(1);

    fn make_temp_dir(label: &str) -> PathBuf {
        let seq = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "storm_automation_test_{}_{}_{}",
            label,
            std::process::id(),
            seq
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp test dir");
        dir
    }

    #[test]
    fn schedule_grid_evaluates_modes_and_legacy_fallback() {
        let mut settings = AppSettings::default();
        settings.schedule_grid_enabled = true;
        settings.schedule_grid = vec![vec![0u8; 24]; 7];
        settings.schedule_grid[0][10] = 1; // Mon 10:00 -> alt
        settings.schedule_grid[2][23] = 2; // Wed 23:00 -> paused
        settings.schedule_grid[6][3] = 3; // Sun 03:00 -> turbo

        assert_eq!(evaluate_schedule_grid_at(&settings, 0, 10, 15), "alt");
        assert_eq!(evaluate_schedule_grid_at(&settings, 2, 23, 0), "paused");
        assert_eq!(evaluate_schedule_grid_at(&settings, 6, 3, 59), "turbo");
        assert_eq!(evaluate_schedule_grid_at(&settings, 4, 12, 0), "normal");

        // Legacy fallback when visual grid is disabled
        settings.schedule_grid_enabled = false;
        settings.schedule_enabled = true;
        settings.schedule_from_hour = 23;
        settings.schedule_from_min = 0;
        settings.schedule_to_hour = 7;
        settings.schedule_to_min = 0;
        settings.schedule_days = vec![0, 1, 2, 3, 4, 5, 6];
        assert_eq!(evaluate_schedule_grid_at(&settings, 1, 23, 30), "alt");
        assert_eq!(evaluate_schedule_grid_at(&settings, 1, 6, 59), "alt");
        assert_eq!(evaluate_schedule_grid_at(&settings, 1, 14, 0), "normal");
    }

    #[test]
    fn rss_20_with_cdata_entities_and_enclosure_priority() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <rss version="2.0" xmlns:torrent="http://xmlns.ezrss.it/0.1/">
          <channel>
            <item>
              <title><![CDATA[Ubuntu 24.04 &amp; LTS [1080p]]]></title>
              <guid>guid-1</guid>
              <link>https://example.com/page/1</link>
              <enclosure url="https://example.com/dl/ubuntu.torrent?pass=1&amp;x=2" length="1234567" type="application/x-bittorrent" />
              <pubDate>Mon, 01 Dec 2025 12:00:00 GMT</pubDate>
            </item>
            <item>
              <title>Debian 12 &#39;Bookworm&#39;</title>
              <guid>guid-2</guid>
              <link>https://example.com/page/2</link>
              <torrent><magnetURI><![CDATA[magnet:?xt=urn:btih:ABCDEF123456]]></magnetURI></torrent>
            </item>
          </channel>
        </rss>"#;

        let items = parse_rss_or_atom(xml);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].guid, "guid-1");
        assert_eq!(items[0].title, "Ubuntu 24.04 & LTS [1080p]");
        assert_eq!(
            items[0].link,
            "https://example.com/dl/ubuntu.torrent?pass=1&x=2"
        );
        assert_eq!(items[0].size_bytes, 1_234_567);
        assert_eq!(items[1].title, "Debian 12 'Bookworm'");
        assert_eq!(items[1].link, "magnet:?xt=urn:btih:ABCDEF123456");
    }

    #[test]
    fn atom_feed_and_malformed_xml_do_not_panic() {
        let atom = r#"<feed xmlns="http://www.w3.org/2005/Atom">
          <entry>
            <title>Arch Linux &lt;2025&gt;</title>
            <id>tag:arch:2025</id>
            <updated>2025-12-01T10:00:00Z</updated>
            <link rel="alternate" href="https://archlinux.org/rel/1" />
            <link rel="enclosure" type="application/x-bittorrent" length="999" href="https://archlinux.org/arch.torrent" />
          </entry>
        </feed>"#;
        let items = parse_rss_or_atom(atom);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].guid, "tag:arch:2025");
        assert_eq!(items[0].title, "Arch Linux <2025>");
        assert_eq!(items[0].link, "https://archlinux.org/arch.torrent");
        assert_eq!(items[0].size_bytes, 999);

        let broken = "<rss><channel><item><title><![CDATA[unclosed";
        assert!(parse_rss_or_atom(broken).is_empty());
    }

    #[test]
    fn rss_rule_matches_regex_and_wildcards_without_panic() {
        let item = RssFeedItem {
            guid: "g1".to_string(),
            title: "My.Show.S02E05.1080p.WEB-DL.x265".to_string(),
            link: "magnet:?xt=urn:btih:111".to_string(),
            published: String::new(),
            size_bytes: 0,
            downloaded: false,
        };

        let wildcard_rule = RssAutoRule {
            id: "r1".to_string(),
            enabled: true,
            feed_ids: vec!["feed1".to_string()],
            must_contain: "720p | My.Show.S02E??*1080p".to_string(),
            must_not_contain: "CAM, TS".to_string(),
            use_regex: false,
            ..Default::default()
        };
        assert!(rule_matches_item(&wildcard_rule, "feed1", &item));
        assert!(!rule_matches_item(&wildcard_rule, "feed2", &item));

        let blocked_rule = RssAutoRule {
            must_not_contain: "*x265*".to_string(),
            ..wildcard_rule.clone()
        };
        assert!(!rule_matches_item(&blocked_rule, "feed1", &item));

        let regex_rule = RssAutoRule {
            id: "r2".to_string(),
            enabled: true,
            feed_ids: vec![],
            must_contain: r"s02e\d{2}.*(1080p|2160p)".to_string(),
            must_not_contain: r"(cam|hdts)".to_string(),
            use_regex: true,
            ..Default::default()
        };
        assert!(rule_matches_item(&regex_rule, "any", &item));

        let bad_regex_rule = RssAutoRule {
            must_contain: "[unclosed(".to_string(),
            ..regex_rule
        };
        assert!(!rule_matches_item(&bad_regex_rule, "any", &item));
    }

    #[test]
    fn rss_store_roundtrip_atomic() {
        let dir = make_temp_dir("rss_store");
        let path = dir.join("rss.json");
        let mut store = RssStore::default();
        store.seen_guids.push("guid-42".to_string());
        save_rss_store_to(&path, &store).expect("save rss store");
        let loaded = load_rss_store_from(&path);
        assert_eq!(loaded.seen_guids, vec!["guid-42".to_string()]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn zip_extract_and_zip_slip_guard() {
        let dir = make_temp_dir("zip_guard");
        let ok_zip = dir.join("bundle.zip");
        {
            let f = File::create(&ok_zip).expect("create ok zip");
            let mut zw = ZipWriter::new(f);
            zw.start_file("hello.txt", SimpleFileOptions::default())
                .unwrap();
            zw.write_all(b"storm-ok").unwrap();
            zw.finish().unwrap();
        }
        let count = extract_archives_in_path(&dir).expect("extract valid zip");
        assert_eq!(count, 1);
        assert_eq!(
            fs::read_to_string(dir.join("bundle").join("hello.txt")).unwrap(),
            "storm-ok"
        );

        let evil_dir = make_temp_dir("zip_slip");
        let evil_zip = evil_dir.join("evil.zip");
        {
            let f = File::create(&evil_zip).expect("create evil zip");
            let mut zw = ZipWriter::new(f);
            zw.start_file("../escape.txt", SimpleFileOptions::default())
                .unwrap();
            zw.write_all(b"pwned").unwrap();
            zw.finish().unwrap();
        }
        let res = extract_archives_in_path(&evil_zip);
        assert!(res.is_err());
        assert!(!evil_dir.parent().unwrap().join("escape.txt").exists());

        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&evil_dir);
    }

    #[test]
    fn move_completed_content_and_verified_copy() {
        let root = make_temp_dir("move");
        let src_dir = root.join("incomplete");
        let dst_dir = root.join("complete");
        fs::create_dir_all(src_dir.join("MyFolder")).unwrap();
        fs::write(src_dir.join("MyFolder").join("data.bin"), b"payload-123").unwrap();

        let moved = move_completed_content(&src_dir, &dst_dir, "MyFolder").expect("move folder");
        assert_eq!(moved, dst_dir.join("MyFolder"));
        assert!(!src_dir.join("MyFolder").exists());
        assert_eq!(
            fs::read(moved.join("data.bin")).unwrap(),
            b"payload-123"
        );

        // Verify cross-volume copy+verify+remove path explicitly
        let copy_src = dst_dir.join("MyFolder");
        let copy_dst = root.join("archived").join("MyFolder");
        copy_verify_and_remove(&copy_src, &copy_dst).expect("verified copy and remove");
        assert!(!copy_src.exists());
        assert_eq!(
            fs::read(copy_dst.join("data.bin")).unwrap(),
            b"payload-123"
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn disk_io_sampler_and_space_guard_smoke() {
        let mut sampler = ProcessIoSampler::new();
        let (r, w) = sampler.sample();
        assert!(r <= u64::MAX && w <= u64::MAX);
        assert!(check_disk_space_low(Path::new("C:\\"), 0).is_none());
        assert!(check_disk_space_low(Path::new("C:\\"), 1_000_000).is_some());
    }

    #[test]
    fn game_mode_disabled_and_command_template_expansion() {
        let mut settings = AppSettings::default();
        settings.game_mode_enabled = false;
        let sys = System::new();
        let check = detect_game_mode(&settings, &sys);
        assert!(!check.active);
        assert!(check.reason.is_empty());

        let expanded = expand_post_command_template(
            "echo %N|%F|%D|%I|%C|%T|%%",
            "Ubuntu",
            "D:\\dl\\Ubuntu",
            "D:\\dl",
            "deadbeef",
            "Linux",
            &["iso".to_string(), "lts".to_string()],
        );
        assert_eq!(expanded, "echo Ubuntu|D:\\dl\\Ubuntu|D:\\dl|deadbeef|Linux|iso,lts|%%");
    }

    #[test]
    fn rss_recommendations_contains_valid_curated_feeds() {
        let recs = rss_recommendations();
        assert!(recs.len() >= 8 && recs.len() <= 12);
        let mut ids = std::collections::HashSet::new();
        for rec in &recs {
            assert!(!rec.id.trim().is_empty());
            assert!(ids.insert(rec.id.clone()), "duplicate id {}", rec.id);
            assert!(!rec.name.trim().is_empty());
            assert!(rec.url.starts_with("https://"), "url must be https: {}", rec.url);
            assert!(!rec.category.trim().is_empty());
            assert!(!rec.description.trim().is_empty());
            assert!(!rec.lang.trim().is_empty());
        }
    }

    #[tokio::test]
    async fn download_torrent_and_fetch_rss_set_user_agent_and_validate() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        async fn spawn_one_shot(
            status: &'static str,
            ctype: &'static str,
            body: &'static [u8],
        ) -> (std::net::SocketAddr, tokio::task::JoinHandle<String>) {
            static NEXT: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(0);
            let mut bound_listener = None;
            let pid_seed = (std::process::id() as u16) % 4000;
            for _ in 0..64u16 {
                let offset = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let port = 43000 + ((pid_seed.wrapping_add(offset)) % 6000);
                if let Ok(l) = TcpListener::bind(("127.0.0.1", port)).await {
                    bound_listener = Some(l);
                    break;
                }
            }
            let listener = match bound_listener {
                Some(l) => l,
                None => TcpListener::bind("127.0.0.1:0").await.expect("bind loopback"),
            };
            let addr = listener.local_addr().unwrap();
            let handle = tokio::spawn(async move {
                let Ok((mut sock, _)) = listener.accept().await else {
                    return String::new();
                };
                let mut req_bytes = Vec::with_capacity(1024);
                let mut chunk = [0u8; 1024];
                while !req_bytes.windows(4).any(|w| w == b"\r\n\r\n") && req_bytes.len() < 16_384 {
                    let Ok(n) = sock.read(&mut chunk).await else {
                        break;
                    };
                    if n == 0 {
                        break;
                    }
                    req_bytes.extend_from_slice(&chunk[..n]);
                }
                let req = String::from_utf8_lossy(&req_bytes).to_string();
                let resp = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = sock.write_all(resp.as_bytes()).await;
                let _ = sock.write_all(body).await;
                let _ = sock.flush().await;
                let mut drain = [0u8; 128];
                let _ = tokio::time::timeout(Duration::from_millis(250), sock.read(&mut drain)).await;
                let _ = sock.shutdown().await;
                req
            });
            (addr, handle)
        }

        let (ok_addr, ok_srv) =
            spawn_one_shot("200 OK", "application/x-bittorrent", b"d4:infod4:name4:testee").await;
        let (bad_addr, bad_srv) =
            spawn_one_shot("200 OK", "text/html", b"<html>Not a torrent</html>").await;
        let (rss_addr, rss_srv) = spawn_one_shot(
            "200 OK",
            "application/rss+xml",
            b"<rss><channel><item><title>Test ISO</title><enclosure url=\"http://127.0.0.1/ok.torrent\" type=\"application/x-bittorrent\"/></item></channel></rss>",
        )
        .await;

        let client = reqwest::Client::builder()
            .no_proxy()
            .pool_max_idle_per_host(0)
            .redirect(reqwest::redirect::Policy::limited(5))
            .build()
            .unwrap();

        let ok_bytes = download_torrent_bytes_from_url(&client, &format!("http://{ok_addr}/ok.torrent"))
            .await
            .expect("valid torrent download");
        assert_eq!(ok_bytes, b"d4:infod4:name4:testee");

        let bad_err = download_torrent_bytes_from_url(&client, &format!("http://{bad_addr}/bad.torrent"))
            .await
            .expect_err("html body must fail");
        assert!(bad_err.to_string().contains("valid .torrent"));

        let items = fetch_rss_feed(&client, &format!("http://{rss_addr}/feed.xml"))
            .await
            .expect("rss fetch");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Test ISO");
        assert!(items[0].link.ends_with("/ok.torrent"));

        let seen = vec![
            ok_srv.await.expect("ok server task"),
            bad_srv.await.expect("bad server task"),
            rss_srv.await.expect("rss server task"),
        ];
        assert_eq!(seen.len(), 3);
        let expected_ua = format!("user-agent: {}", RSS_USER_AGENT.to_ascii_lowercase());
        for req in seen {
            assert!(
                req.to_ascii_lowercase().contains(&expected_ua),
                "missing User-Agent ({expected_ua}) in request: {req}"
            );
        }
    }

    #[test]
    fn split_windows_command_line_handles_quotes_and_escapes() {
        assert_eq!(
            split_windows_command_line(r#""C:\Program Files\App\notify.exe" --name "%N" --msg "hello \"world\"""#),
            vec![
                r"C:\Program Files\App\notify.exe",
                "--name",
                "%N",
                "--msg",
                r#"hello "world""#,
            ]
        );
        assert_eq!(
            split_windows_command_line(r#"tool.exe "" C:\Downloads\foo"#),
            vec!["tool.exe", "", r"C:\Downloads\foo"]
        );
        assert!(split_windows_command_line("   \t  ").is_empty());
    }

    #[test]
    fn build_post_download_command_args_blocks_cmd_injection() {
        let (prog, args) = build_post_download_command_args(
            r#""C:\Tools\notify.exe" "%N" "%D" %I"#,
            "Ubuntu &calc.exe|whoami",
            r"D:\dl\Ubuntu &calc.exe",
            r"D:\dl",
            "deadbeef",
            "Linux",
            &["iso".to_string()],
        )
        .expect("direct exe allows arbitrary literal characters safely");
        assert_eq!(prog, r"C:\Tools\notify.exe");
        assert_eq!(
            args,
            vec!["Ubuntu &calc.exe|whoami", r"D:\dl", "deadbeef"]
        );

        let batch_err = build_post_download_command_args(
            r"C:\Tools\hook.bat %N",
            "Movie &calc.exe|whoami",
            r"D:\dl\Movie",
            r"D:\dl",
            "deadbeef",
            "Video",
            &[],
        )
        .expect_err("batch script must reject shell metacharacters in placeholder");
        assert!(batch_err.to_string().contains("metacharacter"));

        let batch_ok = build_post_download_command_args(
            r"C:\Tools\hook.cmd %N %D",
            "Ubuntu 24.04",
            r"D:\dl\Ubuntu",
            r"D:\dl",
            "deadbeef",
            "Linux",
            &[],
        )
        .expect("safe args to batch script allowed");
        assert_eq!(batch_ok.0, r"C:\Tools\hook.cmd");
        assert_eq!(batch_ok.1, vec!["Ubuntu 24.04", r"D:\dl"]);
    }

    #[test]
    fn extract_zip_rejects_symlink_and_compression_ratio_bomb() {
        let dir = make_temp_dir("zip_symlink");
        let sym_zip = dir.join("symlink.zip");
        {
            let f = File::create(&sym_zip).expect("create sym zip");
            let mut zw = ZipWriter::new(f);
            let opts = SimpleFileOptions::default();
            zw.add_symlink("link.txt", "/etc/passwd", opts).unwrap();
            zw.finish().unwrap();
        }
        let err = extract_zip_archive(&sym_zip).expect_err("must reject zip symlink");
        assert!(err.to_string().contains("symlink"));

        let bomb_zip = dir.join("bomb.zip");
        {
            let f = File::create(&bomb_zip).expect("create bomb zip");
            let mut zw = ZipWriter::new(f);
            let opts = SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            zw.start_file("zeros.bin", opts).unwrap();
            let zeros = vec![0u8; 11 * 1024 * 1024];
            zw.write_all(&zeros).unwrap();
            zw.finish().unwrap();
        }
        let bomb_err = extract_zip_archive(&bomb_zip).expect_err("must reject high ratio zip bomb");
        assert!(bomb_err.to_string().contains("compression ratio"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn validate_7z_list_output_blocks_links_traversal_and_limits() {
        let clean = "----------\nPath = dir/file.txt\nSize = 100\nPacked Size = 50\nMode = -rw-r--r--\n";
        assert!(validate_7z_list_output(clean).is_ok());

        let traversal = "----------\nPath = dir/../../evil.txt\nSize = 10\n";
        assert!(validate_7z_list_output(traversal).is_err());

        let symlink = "----------\nPath = link\nSize = 0\nMode = lrwxrwxrwx\nSymbolic Link = target\n";
        assert!(validate_7z_list_output(symlink).is_err());

        let hardlink = "----------\nPath = hlink\nSize = 0\nHard Link = target\n";
        assert!(validate_7z_list_output(hardlink).is_err());
    }

    #[test]
    fn rss_store_bak_recovery_and_atomic_save() {
        let dir = make_temp_dir("rss_bak");
        let path = dir.join("rss.json");
        let mut store = RssStore::default();
        store.seen_guids.push("guid-1".to_string());
        save_rss_store_to(&path, &store).expect("save initial rss");

        store.seen_guids.push("guid-2".to_string());
        save_rss_store_to(&path, &store).expect("save updated rss");
        assert!(append_suffix(&path, ".bak").is_file());

        fs::write(&path, "{corrupt json").expect("corrupt primary");
        let recovered = load_rss_store_from(&path);
        assert_eq!(recovered.seen_guids, vec!["guid-1".to_string()]);
        let _ = fs::remove_dir_all(&dir);
    }
}
