use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
#[cfg(target_os = "windows")]
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
#[cfg(target_os = "windows")]
use std::time::Duration;

use anyhow::Context;
use chrono::Local;
use serde::{Deserialize, Serialize};
#[cfg(target_os = "windows")]
use windows_sys::Win32::Foundation::GetLastError;
#[cfg(target_os = "windows")]
use windows_sys::Win32::Storage::FileSystem::{
    MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::models::CategoryInfo;

pub const SNAPSHOT_FORMAT: &str = "storm-tasks/1";
pub const SNAPSHOT_EXTENSION: &str = "stormtasks";
pub const MAX_SNAPSHOT_ENTRIES: usize = 10_000;
pub const MAX_SNAPSHOT_ENTRY_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_SNAPSHOT_TOTAL_BYTES: u64 = 512 * 1024 * 1024;

fn default_true() -> bool {
    true
}

fn default_duplicate_mode() -> String {
    "skip".to_string()
}

fn default_start_mode() -> String {
    "paused".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TaskSnapshotEntry {
    pub hash: String,
    pub name: String,
    pub custom_name: Option<String>,
    pub has_torrent_file: bool,
    pub has_bitv: bool,
    pub source_uri: String,
    pub save_path: String,
    pub effective_output_folder: String,
    pub temp_path: Option<String>,
    pub content_layout: Option<String>,
    pub flatten_files: bool,
    pub renamed_files: HashMap<String, String>,
    pub category: String,
    pub tags: Vec<String>,
    pub file_priorities: HashMap<usize, u8>,
    pub only_files: Option<Vec<usize>>,
    pub was_paused: bool,
    pub force_start: bool,
    pub priority: i32,
    pub sequential: bool,
    pub first_last_piece: bool,
    pub stop_condition: Option<String>,
    pub dl_limit_bps: u64,
    pub up_limit_bps: u64,
    pub extra_trackers: Vec<String>,
    pub removed_trackers: Vec<String>,
    pub web_seeds: Vec<String>,
    pub added_on: i64,
    pub completed_on: i64,
    pub seed_time_secs: u64,
    pub active_download_secs: u64,
    pub total_size_bytes: u64,
    pub last_downloaded_bytes: u64,
    pub last_pieces_completed: usize,
    pub last_pieces_count: usize,
    pub progress_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TaskSnapshotManifest {
    pub format: String,
    pub app: String,
    pub version: String,
    pub created_at_unix: i64,
    pub created_at_iso: String,
    pub task_count: usize,
    pub categories: HashMap<String, CategoryInfo>,
    pub tags: Vec<String>,
    pub detected_roots: Vec<String>,
    pub tasks: Vec<TaskSnapshotEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskSnapshotExportOptions {
    #[serde(default = "default_true")]
    pub include_bitv: bool,
    #[serde(default = "default_true")]
    pub include_categories_tags: bool,
    pub selected_hashes: Option<Vec<String>>,
}

impl Default for TaskSnapshotExportOptions {
    fn default() -> Self {
        Self {
            include_bitv: true,
            include_categories_tags: true,
            selected_hashes: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TaskSnapshotExportResult {
    pub path: String,
    pub task_count: usize,
    pub torrent_files_count: usize,
    pub bitv_files_count: usize,
    pub bytes_written: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(default)]
pub struct DetectedRoot {
    pub path: String,
    pub task_count: usize,
    pub exists_on_disk: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TaskSnapshotPreviewEntry {
    pub hash: String,
    pub name: String,
    pub custom_name: Option<String>,
    pub save_path: String,
    pub effective_output_folder: String,
    pub category: String,
    pub tags: Vec<String>,
    pub total_size_bytes: u64,
    pub progress_pct: f64,
    pub was_paused: bool,
    pub has_torrent_file: bool,
    pub has_bitv: bool,
    pub added_on: i64,
    pub completed_on: i64,
    pub already_exists: bool,
    pub save_path_exists: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TaskSnapshotPreview {
    pub format: String,
    pub version: String,
    pub created_at_iso: String,
    pub task_count: usize,
    pub categories_count: usize,
    pub tags_count: usize,
    pub torrent_files_count: usize,
    pub bitv_files_count: usize,
    pub detected_roots: Vec<DetectedRoot>,
    pub tasks: Vec<TaskSnapshotPreviewEntry>,
    pub source_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(default)]
pub struct PathRemapRule {
    pub from_prefix: String,
    pub to_prefix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskSnapshotRestoreOptions {
    pub selected_hashes: Option<Vec<String>>,
    #[serde(default = "default_duplicate_mode")]
    pub duplicate_mode: String,
    #[serde(default = "default_start_mode")]
    pub start_mode: String,
    #[serde(default = "default_true")]
    pub restore_fastresume: bool,
    #[serde(default = "default_true")]
    pub restore_categories_tags: bool,
    pub path_remaps: Vec<PathRemapRule>,
}

impl Default for TaskSnapshotRestoreOptions {
    fn default() -> Self {
        Self {
            selected_hashes: None,
            duplicate_mode: default_duplicate_mode(),
            start_mode: default_start_mode(),
            restore_fastresume: true,
            restore_categories_tags: true,
            path_remaps: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TaskSnapshotRestoreResult {
    pub restored_count: usize,
    pub merged_count: usize,
    pub skipped_count: usize,
    pub failed_count: usize,
    pub fastresume_applied: usize,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct TaskSnapshotItemPayload {
    pub entry: TaskSnapshotEntry,
    pub torrent_bytes: Option<Vec<u8>>,
    pub bitv_bytes: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Default)]
pub struct LoadedTaskSnapshot {
    pub manifest: TaskSnapshotManifest,
    pub torrents: HashMap<String, Vec<u8>>,
    pub bitvs: HashMap<String, Vec<u8>>,
}

/// Returns true iff `hash` is exactly 40 ASCII hexadecimal characters.
pub fn is_valid_info_hash(hash: &str) -> bool {
    hash.len() == 40 && hash.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Builds a standard BitTorrent magnet URI with optional display name and tracker list.
pub fn build_magnet_uri(hash: &str, name: &str, trackers: &[String]) -> String {
    let normalized_hash = hash.trim().to_ascii_lowercase();
    let mut uri = format!("magnet:?xt=urn:btih:{}", normalized_hash);

    let trimmed_name = name.trim();
    if !trimmed_name.is_empty() {
        let encoded_dn: String =
            url::form_urlencoded::byte_serialize(trimmed_name.as_bytes()).collect();
        uri.push_str("&dn=");
        uri.push_str(&encoded_dn);
    }

    let mut seen_trackers = HashSet::new();
    for tr in trackers {
        let trimmed = tr.trim();
        if trimmed.is_empty() || !seen_trackers.insert(trimmed.to_ascii_lowercase()) {
            continue;
        }
        let encoded_tr: String =
            url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect();
        uri.push_str("&tr=");
        uri.push_str(&encoded_tr);
    }

    uri
}

fn extract_root_from_path(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    let normalized = trimmed.replace('/', "\\");
    let bytes = normalized.as_bytes();

    // Windows drive root: e.g. "Q:\..." or "Q:"
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        let drive = (bytes[0] as char).to_ascii_uppercase();
        return Some(format!("{}:\\", drive));
    }

    // UNC share root: e.g. "\\server\share\..."
    if normalized.starts_with("\\\\") {
        let parts: Vec<&str> = normalized
            .trim_start_matches('\\')
            .split('\\')
            .filter(|s| !s.is_empty())
            .collect();
        if parts.len() >= 2 {
            return Some(format!("\\\\{}\\{}\\", parts[0], parts[1]));
        }
        if parts.len() == 1 {
            return Some(format!("\\\\{}\\", parts[0]));
        }
        return None;
    }

    // POSIX-style absolute path fallback: use first component (e.g. "/mnt") or "/"
    if trimmed.starts_with('/') {
        let first = trimmed
            .trim_start_matches('/')
            .split('/')
            .find(|s| !s.is_empty());
        return match first {
            Some(seg) => Some(format!("/{}", seg)),
            None => Some("/".to_string()),
        };
    }

    // Relative path fallback: first segment
    normalized
        .split('\\')
        .find(|s| !s.is_empty())
        .map(|s| s.to_string())
}

/// Extracts unique root paths (e.g. `Q:\`), deduplicated case-insensitively and sorted.
pub fn detect_roots(paths: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen: HashMap<String, String> = HashMap::new();
    for path in paths {
        if let Some(root) = extract_root_from_path(&path) {
            let key = root.to_ascii_lowercase();
            seen.entry(key).or_insert(root);
        }
    }
    let mut roots: Vec<String> = seen.into_values().collect();
    roots.sort_by(|a, b| a.to_ascii_lowercase().cmp(&b.to_ascii_lowercase()).then_with(|| a.cmp(b)));
    roots
}

fn is_windows_drive_root(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\'
}

fn normalize_windows_prefix(raw: &str) -> String {
    let trimmed = raw.trim().replace('/', "\\");
    if trimmed.is_empty() {
        return String::new();
    }
    // Preserve leading UNC double backslash while collapsing repeated internal backslashes
    let is_unc = trimmed.starts_with("\\\\");
    let mut collapsed = String::with_capacity(trimmed.len());
    let mut prev_slash = false;
    for (idx, ch) in trimmed.chars().enumerate() {
        if ch == '\\' {
            if (idx < 2 && is_unc) || !prev_slash {
                collapsed.push(ch);
            }
            prev_slash = true;
        } else {
            collapsed.push(ch);
            prev_slash = false;
        }
    }

    // Strip trailing '\' unless it's a bare drive root like "D:\"
    let mut out = collapsed;
    while out.ends_with('\\') && !is_windows_drive_root(&out) && out != "\\" {
        out.pop();
    }
    // Handle bare drive letter "D:" -> "D:\"
    let b = out.as_bytes();
    if b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        out.push('\\');
    }
    out
}

fn join_prefix_and_remainder(to_prefix: &str, remainder: &str) -> String {
    let to_norm = normalize_windows_prefix(to_prefix);
    let rem = remainder.trim_start_matches(['\\', '/']);
    if rem.is_empty() {
        return to_norm;
    }
    if to_norm.is_empty() {
        return rem.to_string();
    }
    if to_norm.ends_with('\\') {
        format!("{}{}", to_norm, rem)
    } else {
        format!("{}\\{}", to_norm, rem)
    }
}

/// Applies longest-matching case-insensitive prefix remapping on Windows/POSIX paths
/// while respecting directory separator boundaries (`D:\Games` does not match `D:\Games2`).
pub fn apply_path_remaps(path: &str, remaps: &[PathRemapRule]) -> String {
    if path.trim().is_empty() || remaps.is_empty() {
        return path.to_string();
    }

    let path_norm = normalize_windows_prefix(path);
    let path_lower = path_norm.to_ascii_lowercase();

    let mut best_match: Option<(usize, &str, String)> = None;

    for rule in remaps {
        let from_norm = normalize_windows_prefix(&rule.from_prefix);
        if from_norm.is_empty() || rule.to_prefix.trim().is_empty() {
            continue;
        }
        let from_lower = from_norm.to_ascii_lowercase();
        if !path_lower.starts_with(&from_lower) {
            continue;
        }

        let boundary_ok = if path_norm.len() == from_norm.len() {
            true
        } else if from_norm.ends_with('\\') {
            true
        } else {
            path_norm.as_bytes().get(from_norm.len()) == Some(&b'\\')
        };

        if !boundary_ok {
            continue;
        }

        let remainder = &path_norm[from_norm.len()..];
        let should_replace = match &best_match {
            None => true,
            Some((best_len, _, _)) => from_norm.len() > *best_len,
        };
        if should_replace {
            best_match = Some((from_norm.len(), &rule.to_prefix, remainder.to_string()));
        }
    }

    match best_match {
        Some((_, to_prefix, remainder)) => join_prefix_and_remainder(to_prefix, &remainder),
        None => path.to_string(),
    }
}

enum SnapshotEntryKind<'a> {
    Manifest,
    Torrent(&'a str),
    Bitv(&'a str),
}

fn classify_snapshot_entry_path(raw: &str) -> anyhow::Result<Option<SnapshotEntryKind<'_>>> {
    if raw.contains('\\') || raw.contains(':') || raw.contains('\0') || raw.starts_with('/') {
        anyhow::bail!("Unsafe path in snapshot archive: {}", raw);
    }

    let segments: Vec<&str> = raw.split('/').collect();
    if segments.iter().any(|s| *s == ".." || *s == ".") {
        anyhow::bail!("Path traversal detected in snapshot archive: {}", raw);
    }

    if raw == "torrents/" || raw == "bitv/" {
        return Ok(None);
    }

    if segments.len() == 1 {
        if segments[0] == "manifest.json" {
            return Ok(Some(SnapshotEntryKind::Manifest));
        }
        anyhow::bail!("Disallowed top-level entry in snapshot archive: {}", raw);
    }

    if segments.len() == 2 {
        let dir = segments[0];
        let fname = segments[1];
        if dir == "torrents" {
            if let Some(stem) = fname.strip_suffix(".torrent") {
                if is_valid_info_hash(stem) {
                    return Ok(Some(SnapshotEntryKind::Torrent(stem)));
                }
            }
            anyhow::bail!("Disallowed torrent entry in snapshot archive: {}", raw);
        }
        if dir == "bitv" {
            if let Some(stem) = fname.strip_suffix(".bitv") {
                if is_valid_info_hash(stem) {
                    return Ok(Some(SnapshotEntryKind::Bitv(stem)));
                }
            }
            anyhow::bail!("Disallowed bitv entry in snapshot archive: {}", raw);
        }
    }

    anyhow::bail!("Disallowed path in snapshot archive: {}", raw);
}

/// Serializes a task snapshot manifest and its `.torrent` / `.bitv` payloads into a `.stormtasks` zip byte buffer.
pub fn write_snapshot_bytes(
    manifest: &TaskSnapshotManifest,
    items: &[TaskSnapshotItemPayload],
) -> anyhow::Result<Vec<u8>> {
    if manifest.format != SNAPSHOT_FORMAT {
        anyhow::bail!(
            "Invalid snapshot manifest format '{}', expected '{}'",
            manifest.format,
            SNAPSHOT_FORMAT
        );
    }
    if manifest.tasks.len() > MAX_SNAPSHOT_ENTRIES || items.len() > MAX_SNAPSHOT_ENTRIES {
        anyhow::bail!("Snapshot exceeds max entries limit ({})", MAX_SNAPSHOT_ENTRIES);
    }

    for task in &manifest.tasks {
        if !is_valid_info_hash(&task.hash) {
            anyhow::bail!("Invalid info-hash in manifest: {}", task.hash);
        }
    }

    let manifest_bytes =
        serde_json::to_vec_pretty(manifest).context("failed to serialize snapshot manifest")?;
    if manifest_bytes.len() as u64 > MAX_SNAPSHOT_ENTRY_BYTES {
        anyhow::bail!("Snapshot manifest exceeds max entry size limit");
    }

    let mut total_unpacked: u64 = manifest_bytes.len() as u64;
    let mut entry_count: usize = 1;

    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut cursor);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        writer.start_file("manifest.json", opts)?;
        writer.write_all(&manifest_bytes)?;

        let mut seen_hashes = HashSet::new();
        for item in items {
            if !is_valid_info_hash(&item.entry.hash) {
                anyhow::bail!("Invalid info-hash in snapshot item: {}", item.entry.hash);
            }
            let hash_lower = item.entry.hash.to_ascii_lowercase();
            if !seen_hashes.insert(hash_lower.clone()) {
                anyhow::bail!("Duplicate info-hash in snapshot items: {}", hash_lower);
            }

            if let Some(torrent_bytes) = &item.torrent_bytes {
                if !torrent_bytes.is_empty() {
                    let size = torrent_bytes.len() as u64;
                    if size > MAX_SNAPSHOT_ENTRY_BYTES {
                        anyhow::bail!(
                            "Torrent payload exceeds entry size limit for {}",
                            hash_lower
                        );
                    }
                    entry_count += 1;
                    total_unpacked = total_unpacked.saturating_add(size);
                    if entry_count > MAX_SNAPSHOT_ENTRIES {
                        anyhow::bail!("Snapshot exceeds max entries limit ({})", MAX_SNAPSHOT_ENTRIES);
                    }
                    if total_unpacked > MAX_SNAPSHOT_TOTAL_BYTES {
                        anyhow::bail!("Snapshot exceeds max total uncompressed size limit");
                    }
                    let zip_path = format!("torrents/{}.torrent", hash_lower);
                    writer.start_file(&zip_path, opts)?;
                    writer.write_all(torrent_bytes)?;
                }
            }

            if let Some(bitv_bytes) = &item.bitv_bytes {
                if !bitv_bytes.is_empty() {
                    let size = bitv_bytes.len() as u64;
                    if size > MAX_SNAPSHOT_ENTRY_BYTES {
                        anyhow::bail!(
                            "Bitv payload exceeds entry size limit for {}",
                            hash_lower
                        );
                    }
                    entry_count += 1;
                    total_unpacked = total_unpacked.saturating_add(size);
                    if entry_count > MAX_SNAPSHOT_ENTRIES {
                        anyhow::bail!("Snapshot exceeds max entries limit ({})", MAX_SNAPSHOT_ENTRIES);
                    }
                    if total_unpacked > MAX_SNAPSHOT_TOTAL_BYTES {
                        anyhow::bail!("Snapshot exceeds max total uncompressed size limit");
                    }
                    let zip_path = format!("bitv/{}.bitv", hash_lower);
                    writer.start_file(&zip_path, opts)?;
                    writer.write_all(bitv_bytes)?;
                }
            }
        }

        writer.finish()?;
    }

    Ok(cursor.into_inner())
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

fn write_bytes_atomic(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .with_context(|| format!("failed to create directory {}", parent.display()))?;
        }
    }
    let tmp = append_suffix(path, ".tmp");
    let write_res = {
        let mut file = File::create(&tmp)
            .with_context(|| format!("failed to create temp file {}", tmp.display()))?;
        file.write_all(bytes).and_then(|_| file.sync_all())
    };
    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(err).with_context(|| format!("failed to write {}", tmp.display()));
    }

    #[cfg(target_os = "windows")]
    {
        let src_w = path_to_wide(&tmp);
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

        let _ = fs::remove_file(&tmp);
        anyhow::bail!(
            "MoveFileExW failed ({} -> {}): win32 error {}",
            tmp.display(),
            path.display(),
            last_err
        );
    }

    #[cfg(not(target_os = "windows"))]
    {
        if let Err(err) = fs::rename(&tmp, path) {
            let _ = fs::remove_file(&tmp);
            anyhow::bail!(
                "Failed to rename {} -> {}: {err}",
                tmp.display(),
                path.display()
            );
        }
        Ok(())
    }
}

/// Writes a task snapshot archive atomically to `dest_path` and returns export metrics.
pub fn write_snapshot_to_file(
    dest_path: &Path,
    manifest: &TaskSnapshotManifest,
    items: &[TaskSnapshotItemPayload],
) -> anyhow::Result<TaskSnapshotExportResult> {
    let bytes = write_snapshot_bytes(manifest, items)?;
    write_bytes_atomic(dest_path, &bytes)?;

    let torrent_files_count = items
        .iter()
        .filter(|item| item.torrent_bytes.as_ref().is_some_and(|b| !b.is_empty()))
        .count();
    let bitv_files_count = items
        .iter()
        .filter(|item| item.bitv_bytes.as_ref().is_some_and(|b| !b.is_empty()))
        .count();

    Ok(TaskSnapshotExportResult {
        path: dest_path.to_string_lossy().to_string(),
        task_count: manifest.tasks.len(),
        torrent_files_count,
        bitv_files_count,
        bytes_written: bytes.len() as u64,
    })
}

/// Reads and strictly validates a `.stormtasks` archive from an in-memory byte slice.
pub fn read_snapshot_from_bytes(bytes: &[u8]) -> anyhow::Result<LoadedTaskSnapshot> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).context("invalid snapshot zip archive")?;

    if archive.len() > MAX_SNAPSHOT_ENTRIES {
        anyhow::bail!(
            "Snapshot archive exceeds max entries limit ({})",
            MAX_SNAPSHOT_ENTRIES
        );
    }

    let mut manifest: Option<TaskSnapshotManifest> = None;
    let mut torrents: HashMap<String, Vec<u8>> = HashMap::new();
    let mut bitvs: HashMap<String, Vec<u8>> = HashMap::new();
    let mut total_unpacked: u64 = 0;

    for idx in 0..archive.len() {
        let mut entry = archive.by_index(idx)?;
        let raw_name = entry.name().to_string();

        if entry.enclosed_name().is_none() {
            anyhow::bail!("Unsafe path (Zip-Slip) in snapshot archive: {}", raw_name);
        }

        if entry.is_dir() {
            if raw_name == "torrents/" || raw_name == "bitv/" {
                continue;
            }
            anyhow::bail!("Disallowed directory in snapshot archive: {}", raw_name);
        }

        let kind = match classify_snapshot_entry_path(&raw_name)? {
            Some(k) => k,
            None => continue,
        };

        if entry.size() > MAX_SNAPSHOT_ENTRY_BYTES {
            anyhow::bail!("Snapshot entry exceeds size limit: {}", raw_name);
        }
        if total_unpacked.saturating_add(entry.size()) > MAX_SNAPSHOT_TOTAL_BYTES {
            anyhow::bail!("Snapshot archive exceeds total size limit");
        }

        let mut buf = Vec::new();
        entry
            .by_ref()
            .take(MAX_SNAPSHOT_ENTRY_BYTES + 1)
            .read_to_end(&mut buf)?;
        if buf.len() as u64 > MAX_SNAPSHOT_ENTRY_BYTES {
            anyhow::bail!("Snapshot entry exceeds unpacked size limit: {}", raw_name);
        }
        total_unpacked = total_unpacked.saturating_add(buf.len() as u64);
        if total_unpacked > MAX_SNAPSHOT_TOTAL_BYTES {
            anyhow::bail!("Snapshot archive exceeds total unpacked size limit");
        }

        match kind {
            SnapshotEntryKind::Manifest => {
                if manifest.is_some() {
                    anyhow::bail!("Duplicate manifest.json in snapshot archive");
                }
                let mut parsed: TaskSnapshotManifest =
                    serde_json::from_slice(&buf).context("corrupt manifest.json in snapshot")?;
                if parsed.format != SNAPSHOT_FORMAT {
                    anyhow::bail!(
                        "Unsupported snapshot format '{}', expected '{}'",
                        parsed.format,
                        SNAPSHOT_FORMAT
                    );
                }
                if parsed.tasks.len() > MAX_SNAPSHOT_ENTRIES {
                    anyhow::bail!(
                        "Snapshot manifest exceeds max task entries ({})",
                        MAX_SNAPSHOT_ENTRIES
                    );
                }
                for task in &mut parsed.tasks {
                    if !is_valid_info_hash(&task.hash) {
                        anyhow::bail!("Invalid info-hash in snapshot manifest: {}", task.hash);
                    }
                    task.hash = task.hash.to_ascii_lowercase();
                }
                manifest = Some(parsed);
            }
            SnapshotEntryKind::Torrent(hash) => {
                let key = hash.to_ascii_lowercase();
                if torrents.contains_key(&key) {
                    anyhow::bail!("Duplicate torrent entry in snapshot archive: {}", key);
                }
                torrents.insert(key, buf);
            }
            SnapshotEntryKind::Bitv(hash) => {
                let key = hash.to_ascii_lowercase();
                if bitvs.contains_key(&key) {
                    anyhow::bail!("Duplicate bitv entry in snapshot archive: {}", key);
                }
                bitvs.insert(key, buf);
            }
        }
    }

    let manifest = manifest.context("snapshot archive is missing manifest.json")?;
    Ok(LoadedTaskSnapshot {
        manifest,
        torrents,
        bitvs,
    })
}

/// Reads and validates a `.stormtasks` snapshot archive from disk.
pub fn read_snapshot_from_file(src_path: &Path) -> anyhow::Result<LoadedTaskSnapshot> {
    let meta = fs::metadata(src_path)
        .with_context(|| format!("snapshot file not found: {}", src_path.display()))?;
    if meta.len() > MAX_SNAPSHOT_TOTAL_BYTES {
        anyhow::bail!(
            "Snapshot file {} exceeds maximum allowed archive size",
            src_path.display()
        );
    }
    let bytes = fs::read(src_path)
        .with_context(|| format!("failed to read snapshot file {}", src_path.display()))?;
    read_snapshot_from_bytes(&bytes)
}

/// Builds a UI preview of a loaded snapshot against existing engine info-hashes.
pub fn build_preview(
    snapshot: &LoadedTaskSnapshot,
    existing_hashes: &HashSet<String>,
    source_path: Option<String>,
) -> TaskSnapshotPreview {
    let existing_lower: HashSet<String> = existing_hashes
        .iter()
        .map(|h| h.trim().to_ascii_lowercase())
        .collect();

    let mut root_counts: HashMap<String, (String, usize)> = HashMap::new();
    let mut tasks = Vec::with_capacity(snapshot.manifest.tasks.len());

    for task in &snapshot.manifest.tasks {
        let hash_lower = task.hash.to_ascii_lowercase();
        let already_exists = existing_lower.contains(&hash_lower);
        let target_path = if !task.effective_output_folder.trim().is_empty() {
            &task.effective_output_folder
        } else {
            &task.save_path
        };
        let save_path_exists = !target_path.trim().is_empty() && Path::new(target_path).exists();

        if let Some(root) = extract_root_from_path(target_path) {
            let key = root.to_ascii_lowercase();
            let entry = root_counts.entry(key).or_insert((root, 0));
            entry.1 += 1;
        }

        tasks.push(TaskSnapshotPreviewEntry {
            hash: hash_lower.clone(),
            name: task.name.clone(),
            custom_name: task.custom_name.clone(),
            save_path: task.save_path.clone(),
            effective_output_folder: task.effective_output_folder.clone(),
            category: task.category.clone(),
            tags: task.tags.clone(),
            total_size_bytes: task.total_size_bytes,
            progress_pct: task.progress_pct,
            was_paused: task.was_paused,
            has_torrent_file: task.has_torrent_file || snapshot.torrents.contains_key(&hash_lower),
            has_bitv: task.has_bitv || snapshot.bitvs.contains_key(&hash_lower),
            added_on: task.added_on,
            completed_on: task.completed_on,
            already_exists,
            save_path_exists,
        });
    }

    for manifest_root in &snapshot.manifest.detected_roots {
        if let Some(root) = extract_root_from_path(manifest_root) {
            let key = root.to_ascii_lowercase();
            root_counts.entry(key).or_insert((root, 0));
        }
    }

    let mut detected_roots: Vec<DetectedRoot> = root_counts
        .into_values()
        .map(|(path, task_count)| {
            let exists_on_disk = Path::new(&path).exists();
            DetectedRoot {
                path,
                task_count,
                exists_on_disk,
            }
        })
        .collect();
    detected_roots.sort_by(|a, b| {
        a.path
            .to_ascii_lowercase()
            .cmp(&b.path.to_ascii_lowercase())
            .then_with(|| a.path.cmp(&b.path))
    });

    TaskSnapshotPreview {
        format: snapshot.manifest.format.clone(),
        version: snapshot.manifest.version.clone(),
        created_at_iso: snapshot.manifest.created_at_iso.clone(),
        task_count: tasks.len(),
        categories_count: snapshot.manifest.categories.len(),
        tags_count: snapshot.manifest.tags.len(),
        torrent_files_count: snapshot.torrents.len(),
        bitv_files_count: snapshot.bitvs.len(),
        detected_roots,
        tasks,
        source_path,
    }
}

/// Deletes oldest timestamped `storm_tasks_*.stormtasks` files in `dir` beyond `keep`,
/// always preserving `storm_tasks_latest.stormtasks`. Returns the count of deleted files.
pub fn prune_old_snapshots(dir: &Path, keep: usize) -> anyhow::Result<usize> {
    if !dir.is_dir() {
        return Ok(0);
    }

    let mut candidates: Vec<(String, PathBuf)> = Vec::new();
    let expected_suffix = format!(".{}", SNAPSHOT_EXTENSION);

    for entry in fs::read_dir(dir)
        .with_context(|| format!("failed to read snapshot directory {}", dir.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(fname) = path.file_name().and_then(OsStr::to_str) else {
            continue;
        };
        let lower = fname.to_ascii_lowercase();
        if lower == format!("storm_tasks_latest.{}", SNAPSHOT_EXTENSION) {
            continue;
        }
        if lower.starts_with("storm_tasks_") && lower.ends_with(&expected_suffix) {
            candidates.push((lower, path));
        }
    }

    if candidates.len() <= keep {
        return Ok(0);
    }

    // Sort ascending by timestamped filename so oldest entries are first.
    candidates.sort_by(|a, b| a.0.cmp(&b.0));

    let to_remove = candidates.len() - keep;
    let mut removed = 0usize;
    for (_, path) in candidates.into_iter().take(to_remove) {
        if fs::remove_file(&path).is_ok() {
            removed += 1;
        }
    }

    Ok(removed)
}

/// Generates a timestamped snapshot filename `storm_tasks_YYYYMMDD_HHMMSS.stormtasks`.
pub fn make_timestamped_snapshot_filename() -> String {
    format!(
        "storm_tasks_{}.{}",
        Local::now().format("%Y%m%d_%H%M%S"),
        SNAPSHOT_EXTENSION
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_hash(fill: char) -> String {
        std::iter::repeat(fill).take(40).collect()
    }

    fn make_temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "storm_tasks_snapshot_test_{}_{}_{}",
            label,
            std::process::id(),
            Local::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp test dir");
        dir
    }

    #[test]
    fn test_is_valid_info_hash() {
        assert!(is_valid_info_hash("0123456789abcdef0123456789abcdef01234567"));
        assert!(is_valid_info_hash("0123456789ABCDEF0123456789ABCDEF01234567"));
        assert!(!is_valid_info_hash("0123456789abcdef"));
        assert!(!is_valid_info_hash("0123456789abcdef0123456789abcdef0123456g"));
        assert!(!is_valid_info_hash("0123456789abcdef0123456789abcdef012345678"));
    }

    #[test]
    fn test_build_magnet_uri_with_name_and_trackers() {
        let h = "0123456789ABCDEF0123456789ABCDEF01234567";
        let uri = build_magnet_uri(
            h,
            "My Cool Game [v1.0]",
            &[
                "udp://tracker.opentrackr.org:1337/announce".to_string(),
                "UDP://TRACKER.OPENTRACKR.ORG:1337/ANNOUNCE".to_string(),
                "https://tracker.tamersunion.org:443/announce".to_string(),
                "   ".to_string(),
            ],
        );
        assert!(uri.starts_with("magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567"));
        assert!(uri.contains("&dn=My+Cool+Game+%5Bv1.0%5D"));
        assert!(uri.contains("&tr=udp%3A%2F%2Ftracker.opentrackr.org%3A1337%2Fannounce"));
        assert!(uri.contains("&tr=https%3A%2F%2Ftracker.tamersunion.org%3A443%2Fannounce"));
        assert_eq!(uri.matches("&tr=").count(), 2);
    }

    #[test]
    fn test_round_trip_export_and_read_with_payloads() {
        let dir = make_temp_dir("roundtrip");
        let dest = dir.join("backup.stormtasks");

        let hash_a = sample_hash('a');
        let hash_b = "0123456789ABCDEF0123456789ABCDEF01234567".to_string();

        let mut renamed_files = HashMap::new();
        renamed_files.insert("0".to_string(), "setup_ru.exe".to_string());

        let mut file_priorities = HashMap::new();
        file_priorities.insert(0usize, 7u8);
        file_priorities.insert(2usize, 0u8);

        let entry_a = TaskSnapshotEntry {
            hash: hash_a.clone(),
            name: "Game Pack".to_string(),
            custom_name: Some("Game Pack (RU)".to_string()),
            has_torrent_file: true,
            has_bitv: true,
            source_uri: build_magnet_uri(&hash_a, "Game Pack", &[]),
            save_path: r"D:\Games".to_string(),
            effective_output_folder: r"D:\Games\Game Pack".to_string(),
            temp_path: Some(r"C:\Temp\Storm".to_string()),
            content_layout: Some("subfolder".to_string()),
            flatten_files: true,
            renamed_files,
            category: "Games".to_string(),
            tags: vec!["RPG".to_string(), "Verified".to_string()],
            file_priorities,
            only_files: Some(vec![0, 1]),
            was_paused: false,
            force_start: true,
            priority: 2,
            sequential: true,
            first_last_piece: true,
            stop_condition: Some("none".to_string()),
            dl_limit_bps: 1024 * 1024,
            up_limit_bps: 256 * 1024,
            extra_trackers: vec!["udp://tracker.opentrackr.org:1337/announce".to_string()],
            removed_trackers: vec!["http://dead.tracker/announce".to_string()],
            web_seeds: vec!["https://cdn.example.com/game.iso".to_string()],
            added_on: 1700000000,
            completed_on: 1700003600,
            seed_time_secs: 7200,
            active_download_secs: 1800,
            total_size_bytes: 10_000_000,
            last_downloaded_bytes: 10_000_000,
            last_pieces_completed: 100,
            last_pieces_count: 100,
            progress_pct: 100.0,
        };

        let entry_b = TaskSnapshotEntry {
            hash: hash_b.clone(),
            name: "Magnet Only Distro".to_string(),
            has_torrent_file: false,
            has_bitv: false,
            source_uri: build_magnet_uri(&hash_b, "Magnet Only Distro", &[]),
            save_path: r"E:\ISO".to_string(),
            effective_output_folder: r"E:\ISO\Magnet Only Distro".to_string(),
            was_paused: true,
            ..Default::default()
        };

        let mut categories = HashMap::new();
        categories.insert(
            "Games".to_string(),
            CategoryInfo {
                name: "Games".to_string(),
                save_path: r"D:\Games".to_string(),
            },
        );

        let manifest = TaskSnapshotManifest {
            format: SNAPSHOT_FORMAT.to_string(),
            app: "STORM TORRENT".to_string(),
            version: "2.3.0".to_string(),
            created_at_unix: 1700005000,
            created_at_iso: "2026-12-21T14:00:00Z".to_string(),
            task_count: 2,
            categories,
            tags: vec!["RPG".to_string(), "Verified".to_string()],
            detected_roots: detect_roots([
                entry_a.effective_output_folder.clone(),
                entry_b.effective_output_folder.clone(),
            ]),
            tasks: vec![entry_a.clone(), entry_b.clone()],
        };

        let items = vec![
            TaskSnapshotItemPayload {
                entry: entry_a,
                torrent_bytes: Some(b"d8:announce4:test4:infod4:name4:gameee".to_vec()),
                bitv_bytes: Some(vec![0xAA, 0xBB, 0xCC, 0xDD]),
            },
            TaskSnapshotItemPayload {
                entry: entry_b,
                torrent_bytes: None,
                bitv_bytes: None,
            },
        ];

        let export_res = write_snapshot_to_file(&dest, &manifest, &items).expect("write snapshot");
        assert_eq!(export_res.task_count, 2);
        assert_eq!(export_res.torrent_files_count, 1);
        assert_eq!(export_res.bitv_files_count, 1);
        assert!(export_res.bytes_written > 0);
        assert!(dest.is_file());

        let loaded = read_snapshot_from_file(&dest).expect("read snapshot");
        assert_eq!(loaded.manifest.format, SNAPSHOT_FORMAT);
        assert_eq!(loaded.manifest.tasks.len(), 2);
        assert_eq!(loaded.manifest.categories.len(), 1);
        assert_eq!(loaded.manifest.tags, vec!["RPG", "Verified"]);
        assert_eq!(loaded.manifest.tasks[0].flatten_files, true);
        assert_eq!(
            loaded.manifest.tasks[0].renamed_files.get("0").map(String::as_str),
            Some("setup_ru.exe")
        );
        assert_eq!(loaded.manifest.tasks[0].file_priorities.get(&0), Some(&7));
        assert_eq!(
            loaded.manifest.tasks[1].hash,
            "0123456789abcdef0123456789abcdef01234567"
        );
        assert!(loaded.manifest.tasks[1]
            .source_uri
            .starts_with("magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567"));
        assert_eq!(
            loaded.torrents.get(&hash_a).map(Vec::as_slice),
            Some(b"d8:announce4:test4:infod4:name4:gameee".as_slice())
        );
        assert_eq!(
            loaded.bitvs.get(&hash_a).map(Vec::as_slice),
            Some(&[0xAA, 0xBB, 0xCC, 0xDD][..])
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_apply_path_remaps() {
        let rules = vec![
            PathRemapRule {
                from_prefix: r"D:\Games".to_string(),
                to_prefix: r"E:\Archive".to_string(),
            },
            PathRemapRule {
                from_prefix: r"D:\Games\RPG".to_string(),
                to_prefix: r"F:\RPGVault\".to_string(),
            },
            PathRemapRule {
                from_prefix: r"Q:\".to_string(),
                to_prefix: r"R:\Mirror".to_string(),
            },
        ];

        assert_eq!(
            apply_path_remaps(r"d:/games/Foo/Bar", &rules),
            r"E:\Archive\Foo\Bar"
        );
        assert_eq!(
            apply_path_remaps(r"D:\Games", &rules),
            r"E:\Archive"
        );
        // Boundary check: D:\Games2 must NOT match D:\Games
        assert_eq!(
            apply_path_remaps(r"D:\Games2\Foo", &rules),
            r"D:\Games2\Foo"
        );
        // Longest prefix wins
        assert_eq!(
            apply_path_remaps(r"D:\Games\RPG\Baldur", &rules),
            r"F:\RPGVault\Baldur"
        );
        // Drive root remap
        assert_eq!(
            apply_path_remaps(r"q:\Torrents\ISO", &rules),
            r"R:\Mirror\Torrents\ISO"
        );
    }

    #[test]
    fn test_security_rejections() {
        let valid_hash = sample_hash('c');
        let valid_manifest = serde_json::to_vec(&TaskSnapshotManifest {
            format: SNAPSHOT_FORMAT.to_string(),
            app: "STORM TORRENT".to_string(),
            version: "2.3.0".to_string(),
            tasks: vec![TaskSnapshotEntry {
                hash: valid_hash.clone(),
                name: "Valid".to_string(),
                ..Default::default()
            }],
            ..Default::default()
        })
        .unwrap();

        fn make_zip(entries: Vec<(&str, &[u8])>) -> Vec<u8> {
            let mut cur = Cursor::new(Vec::new());
            {
                let mut zw = ZipWriter::new(&mut cur);
                let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
                for (name, data) in entries {
                    zw.start_file(name, opts).unwrap();
                    zw.write_all(data).unwrap();
                }
                zw.finish().unwrap();
            }
            cur.into_inner()
        }

        // 1. Zip-Slip traversal
        let zip_slip = make_zip(vec![
            ("manifest.json", &valid_manifest),
            ("../../evil.json", b"{}"),
        ]);
        assert!(read_snapshot_from_bytes(&zip_slip).is_err());

        // 2. Disallowed extension / path
        let bad_ext_name = format!("torrents/{}.exe", valid_hash);
        let bad_ext = make_zip(vec![
            ("manifest.json", &valid_manifest),
            (&bad_ext_name, b"MZ"),
        ]);
        assert!(read_snapshot_from_bytes(&bad_ext).is_err());

        // 3. Non-hex hash in entry filename
        let bad_entry_hash = make_zip(vec![
            ("manifest.json", &valid_manifest),
            ("torrents/zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz.torrent", b"abc"),
        ]);
        assert!(read_snapshot_from_bytes(&bad_entry_hash).is_err());

        // 4. Non-hex hash in manifest task
        let bad_manifest_hash = serde_json::to_vec(&TaskSnapshotManifest {
            format: SNAPSHOT_FORMAT.to_string(),
            tasks: vec![TaskSnapshotEntry {
                hash: "not-a-valid-hash".to_string(),
                ..Default::default()
            }],
            ..Default::default()
        })
        .unwrap();
        let bad_manifest_zip = make_zip(vec![("manifest.json", &bad_manifest_hash)]);
        assert!(read_snapshot_from_bytes(&bad_manifest_zip).is_err());

        // 5. Wrong format string
        let wrong_fmt = serde_json::to_vec(&TaskSnapshotManifest {
            format: "unknown-format/99".to_string(),
            ..Default::default()
        })
        .unwrap();
        let wrong_fmt_zip = make_zip(vec![("manifest.json", &wrong_fmt)]);
        assert!(read_snapshot_from_bytes(&wrong_fmt_zip).is_err());

        // 6. Entry count limit exceeded
        let mut cur = Cursor::new(Vec::new());
        {
            let mut zw = ZipWriter::new(&mut cur);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
            zw.start_file("manifest.json", opts).unwrap();
            zw.write_all(&valid_manifest).unwrap();
            for i in 0..MAX_SNAPSHOT_ENTRIES {
                let h = format!("{:040x}", i);
                let name = format!("torrents/{}.torrent", h);
                zw.start_file(&name, opts).unwrap();
                zw.write_all(b"x").unwrap();
            }
            zw.finish().unwrap();
        }
        assert!(read_snapshot_from_bytes(&cur.into_inner()).is_err());
    }

    #[test]
    fn test_detect_roots_and_build_preview() {
        let dir = make_temp_dir("preview");
        let existing_folder = dir.join("DownloadedItem");
        fs::create_dir_all(&existing_folder).unwrap();

        let roots = detect_roots([
            r"q:\Games\A".to_string(),
            r"Q:/Games/B".to_string(),
            r"d:\Downloads\C".to_string(),
            r"\\NAS\Media\Movies".to_string(),
            r"\\nas\media\Series".to_string(),
        ]);
        assert_eq!(
            roots,
            vec![
                r"\\NAS\Media\".to_string(),
                r"D:\".to_string(),
                r"Q:\".to_string()
            ]
        );

        let hash_existing = sample_hash('1');
        let hash_new = sample_hash('2');
        let manifest = TaskSnapshotManifest {
            format: SNAPSHOT_FORMAT.to_string(),
            app: "STORM TORRENT".to_string(),
            version: "2.3.0".to_string(),
            created_at_unix: 1797861600,
            created_at_iso: "2026-12-21T14:00:00Z".to_string(),
            task_count: 2,
            categories: HashMap::new(),
            tags: vec!["ISO".to_string()],
            detected_roots: Vec::new(),
            tasks: vec![
                TaskSnapshotEntry {
                    hash: hash_existing.clone(),
                    name: "Existing".to_string(),
                    save_path: dir.to_string_lossy().to_string(),
                    effective_output_folder: existing_folder.to_string_lossy().to_string(),
                    has_torrent_file: true,
                    ..Default::default()
                },
                TaskSnapshotEntry {
                    hash: hash_new.clone(),
                    name: "Missing".to_string(),
                    save_path: r"Z:\NonExistent\Dir".to_string(),
                    effective_output_folder: r"Z:\NonExistent\Dir\Missing".to_string(),
                    ..Default::default()
                },
            ],
        };

        let mut torrents = HashMap::new();
        torrents.insert(hash_existing.clone(), vec![1, 2, 3]);
        let snapshot = LoadedTaskSnapshot {
            manifest,
            torrents,
            bitvs: HashMap::new(),
        };

        let mut existing_set = HashSet::new();
        existing_set.insert(hash_existing.to_ascii_uppercase());

        let preview = build_preview(
            &snapshot,
            &existing_set,
            Some("test.stormtasks".to_string()),
        );
        assert_eq!(preview.task_count, 2);
        assert_eq!(preview.torrent_files_count, 1);
        assert_eq!(preview.bitv_files_count, 0);
        assert_eq!(preview.tags_count, 1);
        assert!(preview.tasks[0].already_exists);
        assert!(preview.tasks[0].save_path_exists);
        assert!(!preview.tasks[1].already_exists);
        assert!(!preview.tasks[1].save_path_exists);
        assert!(!preview.detected_roots.is_empty());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_prune_old_snapshots_preserves_latest() {
        let dir = make_temp_dir("prune");
        let files = [
            "storm_tasks_latest.stormtasks",
            "storm_tasks_20261201_100000.stormtasks",
            "storm_tasks_20261202_100000.stormtasks",
            "storm_tasks_20261203_100000.stormtasks",
            "storm_tasks_20261204_100000.stormtasks",
            "unrelated_file.txt",
        ];
        for f in files {
            fs::write(dir.join(f), b"data").unwrap();
        }

        let deleted = prune_old_snapshots(&dir, 2).expect("prune snapshots");
        assert_eq!(deleted, 2);
        assert!(dir.join("storm_tasks_latest.stormtasks").exists());
        assert!(dir.join("unrelated_file.txt").exists());
        assert!(!dir.join("storm_tasks_20261201_100000.stormtasks").exists());
        assert!(!dir.join("storm_tasks_20261202_100000.stormtasks").exists());
        assert!(dir.join("storm_tasks_20261203_100000.stormtasks").exists());
        assert!(dir.join("storm_tasks_20261204_100000.stormtasks").exists());

        let ts_name = make_timestamped_snapshot_filename();
        assert!(ts_name.starts_with("storm_tasks_"));
        assert!(ts_name.ends_with(".stormtasks"));

        let _ = fs::remove_dir_all(&dir);
    }
}
