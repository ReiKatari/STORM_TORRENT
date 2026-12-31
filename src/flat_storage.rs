use std::any::TypeId;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::{File, OpenOptions};
use std::io::IoSlice;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use anyhow::Context;
use librqbit::file_info::FileInfo;
use librqbit::storage::filesystem::{FilesystemStorage, FilesystemStorageFactory};
use librqbit::storage::{BoxStorageFactory, StorageFactory, StorageFactoryExt, TorrentStorage};
use librqbit::{ManagedTorrentShared, TorrentMetadata};

use crate::storage;

#[derive(Debug, Clone, Default)]
pub struct FlatTargetConfig {
    pub output_folder: PathBuf,
    pub flatten_files: bool,
    pub custom_paths: HashMap<usize, String>,
    pub preallocate: bool,
}

/// Normalizes a user-supplied relative file path (`\` -> `/`), strips leading `/`,
/// rejects traversal (`..`), UNC/network roots (`//`), drive prefixes or colons,
/// and null bytes, and trims Windows trailing dots/spaces per path segment.
pub fn sanitize_relative_file_path(raw: &str) -> Option<PathBuf> {
    if raw.contains('\0') {
        return None;
    }
    let normalized = raw.trim().replace('\\', "/");
    if normalized.is_empty() || normalized.contains(':') || normalized.starts_with("//") {
        return None;
    }
    if Path::new(&normalized)
        .components()
        .any(|c| matches!(c, Component::Prefix(_)))
    {
        return None;
    }
    let stripped = normalized.trim_start_matches('/');
    if stripped.is_empty() {
        return None;
    }
    let mut out = PathBuf::new();
    let mut count = 0usize;
    for seg in stripped.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            return None;
        }
        let cleaned = seg.trim_end_matches(|c| c == '.' || c == ' ');
        if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
            return None;
        }
        out.push(cleaned);
        count += 1;
    }
    if count == 0 {
        return None;
    }
    if out
        .components()
        .any(|c| matches!(c, Component::Prefix(_) | Component::RootDir | Component::ParentDir))
    {
        return None;
    }
    Some(out)
}

fn rel_path_key_lower(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/").to_lowercase()
}

fn append_collision_suffix(path: &Path, num: usize) -> PathBuf {
    let parent = path.parent();
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let numbered = if let Some((stem, ext)) = file_name.rsplit_once('.') {
        if !stem.is_empty() && !ext.is_empty() {
            format!("{stem} ({num}).{ext}")
        } else {
            format!("{file_name} ({num})")
        }
    } else {
        format!("{file_name} ({num})")
    };
    match parent {
        Some(p) if !p.as_os_str().is_empty() => p.join(numbered),
        _ => PathBuf::from(numbered),
    }
}

fn resolve_slot_relative_paths(
    orig_rels: &[&Path],
    is_padding: &[bool],
    flatten_files: bool,
    custom_paths: &HashMap<usize, String>,
) -> Vec<PathBuf> {
    let flat_rels = if flatten_files {
        Some(compute_flat_relative_names(orig_rels.iter().copied()))
    } else {
        None
    };
    let mut seen_lower: HashSet<String> = HashSet::new();
    let mut out = Vec::with_capacity(orig_rels.len());
    for (idx, &orig_rel) in orig_rels.iter().enumerate() {
        let padding = is_padding.get(idx).copied().unwrap_or(false);
        let preferred = custom_paths
            .get(&idx)
            .and_then(|raw| sanitize_relative_file_path(raw));
        let candidate = preferred
            .or_else(|| flat_rels.as_ref().and_then(|v| v.get(idx).cloned()))
            .unwrap_or_else(|| orig_rel.to_path_buf());
        if padding {
            out.push(candidate);
            continue;
        }
        if seen_lower.insert(rel_path_key_lower(&candidate)) {
            out.push(candidate);
            continue;
        }
        let orig_buf = orig_rel.to_path_buf();
        if seen_lower.insert(rel_path_key_lower(&orig_buf)) {
            out.push(orig_buf);
            continue;
        }
        let mut n = 2usize;
        loop {
            let numbered = append_collision_suffix(&candidate, n);
            if seen_lower.insert(rel_path_key_lower(&numbered)) {
                out.push(numbered);
                break;
            }
            n += 1;
        }
    }
    out
}

pub type FlatModeRegistry = Arc<RwLock<HashMap<String, FlatTargetConfig>>>;

pub fn new_flat_registry() -> FlatModeRegistry {
    Arc::new(RwLock::new(HashMap::new()))
}

/// Computes flat relative paths (file basenames directly inside `output_folder`)
/// for a list of torrent relative paths. If two files share the exact same
/// case-insensitive basename, keeps the original relative path for the colliding
/// file so no data is ever overwritten.
pub fn compute_flat_relative_names<'a, I>(rel_paths: I) -> Vec<PathBuf>
where
    I: IntoIterator<Item = &'a Path>,
{
    let mut seen_lower: HashSet<String> = HashSet::new();
    let mut out = Vec::new();
    for rel in rel_paths {
        let candidate = rel
            .file_name()
            .filter(|n| !n.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| rel.to_path_buf());
        let key = candidate.to_string_lossy().to_lowercase();
        if seen_lower.insert(key) {
            out.push(candidate);
        } else {
            out.push(rel.to_path_buf());
        }
    }
    out
}

pub fn compute_flat_relative_strings(rel_paths: &[String]) -> Vec<String> {
    let paths: Vec<PathBuf> = rel_paths.iter().map(PathBuf::from).collect();
    compute_flat_relative_names(paths.iter().map(|p| p.as_path()))
        .into_iter()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .collect()
}

fn first_normal_component_lower(path: &Path) -> Option<String> {
    for comp in path.components() {
        if let Component::Normal(os) = comp {
            let s = os.to_string_lossy().trim().to_lowercase();
            if !s.is_empty() {
                return Some(s);
            }
        }
    }
    None
}

fn normal_components_count(path: &Path) -> usize {
    path.components()
        .filter(|c| matches!(c, Component::Normal(_)))
        .count()
}

/// Detects when `output_folder` already ends with the archive subfolder that
/// would otherwise be duplicated by the torrent's internal directory tree:
/// e.g. `...\DOWNLOADS\No-Intro` + `No-Intro/Sega - Mega Drive - Genesis/file.zip`,
/// or `...\DOWNLOADS\Aftermarket` + `No-Intro/Sega - Mega Drive - Genesis (Aftermarket)/file.zip`,
/// or `...\DOWNLOADS\Private` + `No-Intro/Sega - Mega Drive - Genesis (Private)/file.zip`.
pub fn should_auto_flatten_paths(output_folder: &Path, rel_paths: &[&Path]) -> bool {
    if rel_paths.is_empty() {
        return false;
    }
    let Some(out_leaf) = output_folder
        .file_name()
        .map(|s| s.to_string_lossy().trim().to_lowercase())
        .filter(|s| !s.is_empty())
    else {
        return false;
    };

    let sample = match rel_paths.iter().find(|p| normal_components_count(p) >= 2) {
        Some(p) => *p,
        None => return false,
    };

    let first_seg = first_normal_component_lower(sample).unwrap_or_default();
    if !first_seg.is_empty() && first_seg == out_leaf {
        return true;
    }

    let sample_dir_lower = sample
        .parent()
        .map(|p| p.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if out_leaf == "aftermarket" && sample_dir_lower.contains("(aftermarket)") {
        return true;
    }
    if out_leaf == "private" && sample_dir_lower.contains("(private)") {
        return true;
    }

    false
}

pub fn should_auto_flatten_file_infos(output_folder: &Path, file_infos: &[FileInfo]) -> bool {
    let refs: Vec<&Path> = file_infos
        .iter()
        .filter(|fi| !fi.attrs.padding)
        .map(|fi| fi.relative_filename.as_path())
        .collect();
    should_auto_flatten_paths(output_folder, &refs)
}

pub fn should_auto_flatten_strings(output_folder: &Path, rel_paths: &[String]) -> bool {
    let bufs: Vec<PathBuf> = rel_paths.iter().map(PathBuf::from).collect();
    let refs: Vec<&Path> = bufs.iter().map(|p| p.as_path()).collect();
    should_auto_flatten_paths(output_folder, &refs)
}

#[derive(Clone)]
pub struct StormStorageFactory {
    registry: FlatModeRegistry,
    override_cfg: Option<FlatTargetConfig>,
    preallocate: Arc<AtomicBool>,
}

impl StormStorageFactory {
    #[allow(dead_code)]
    pub fn new(registry: FlatModeRegistry) -> Self {
        Self::new_with_preallocate(registry, Arc::new(AtomicBool::new(false)))
    }

    pub fn new_with_preallocate(registry: FlatModeRegistry, preallocate: Arc<AtomicBool>) -> Self {
        Self {
            registry,
            override_cfg: None,
            preallocate,
        }
    }

    #[allow(dead_code)]
    pub fn new_with_override(
        registry: FlatModeRegistry,
        output_folder: PathBuf,
        flatten_files: bool,
    ) -> Self {
        Self::new_with_override_and_options(
            registry,
            output_folder,
            flatten_files,
            HashMap::new(),
            false,
        )
    }

    #[allow(dead_code)]
    pub fn new_with_override_and_paths(
        registry: FlatModeRegistry,
        output_folder: PathBuf,
        flatten_files: bool,
        custom_paths: HashMap<usize, String>,
    ) -> Self {
        Self::new_with_override_and_options(
            registry,
            output_folder,
            flatten_files,
            custom_paths,
            false,
        )
    }

    pub fn new_with_override_and_options(
        registry: FlatModeRegistry,
        output_folder: PathBuf,
        flatten_files: bool,
        custom_paths: HashMap<usize, String>,
        preallocate: bool,
    ) -> Self {
        Self {
            registry,
            override_cfg: Some(FlatTargetConfig {
                output_folder,
                flatten_files,
                custom_paths,
                preallocate,
            }),
            preallocate: Arc::new(AtomicBool::new(preallocate)),
        }
    }
}

impl StorageFactory for StormStorageFactory {
    type Storage = StormTorrentStorage;

    fn create(
        &self,
        shared: &ManagedTorrentShared,
        metadata: &TorrentMetadata,
    ) -> anyhow::Result<Self::Storage> {
        let hash = shared.info_hash.as_string().to_lowercase();
        let has_override = self.override_cfg.is_some();
        let cfg = self.override_cfg.clone().or_else(|| {
            self.registry
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .get(&hash)
                .cloned()
        });
        let default_prealloc = self.preallocate.load(Ordering::Relaxed);

        let (output_folder, should_flat, custom_paths, preallocate) = if let Some(cfg) = cfg {
            let should_flat = cfg.flatten_files
                || should_auto_flatten_file_infos(&cfg.output_folder, &metadata.file_infos);
            if should_flat && !cfg.flatten_files {
                if let Ok(mut reg) = self.registry.write() {
                    reg.insert(
                        hash,
                        FlatTargetConfig {
                            output_folder: cfg.output_folder.clone(),
                            flatten_files: true,
                            custom_paths: cfg.custom_paths.clone(),
                            preallocate: cfg.preallocate,
                        },
                    );
                }
            }
            let prealloc = if has_override {
                cfg.preallocate
            } else {
                default_prealloc
            };
            (cfg.output_folder, should_flat, cfg.custom_paths, prealloc)
        } else {
            (
                shared.output_folder().to_path_buf(),
                false,
                HashMap::new(),
                default_prealloc,
            )
        };

        // Always use FlatFilesystemStorage on Windows for lazy open, \\?\ long paths,
        // and zero startup preallocation write storms even when flatten_files == false.
        Ok(StormTorrentStorage::Flat(
            FlatFilesystemStorage::new_with_options(
                output_folder,
                should_flat,
                custom_paths,
                preallocate,
            ),
        ))
    }

    fn is_type_id(&self, type_id: TypeId) -> bool {
        type_id == TypeId::of::<Self>() || type_id == TypeId::of::<FilesystemStorageFactory>()
    }

    fn clone_box(&self) -> BoxStorageFactory {
        self.clone().boxed()
    }
}

pub enum StormTorrentStorage {
    #[allow(dead_code)]
    Standard(FilesystemStorage),
    Flat(FlatFilesystemStorage),
}

impl TorrentStorage for StormTorrentStorage {
    fn init(
        &mut self,
        shared: &ManagedTorrentShared,
        metadata: &TorrentMetadata,
    ) -> anyhow::Result<()> {
        match self {
            Self::Standard(s) => s.init(shared, metadata),
            Self::Flat(s) => s.init(shared, metadata),
        }
    }

    fn pread_exact(&self, file_id: usize, offset: u64, buf: &mut [u8]) -> anyhow::Result<()> {
        match self {
            Self::Standard(s) => s.pread_exact(file_id, offset, buf),
            Self::Flat(s) => s.pread_exact(file_id, offset, buf),
        }
    }

    fn pwrite_all(&self, file_id: usize, offset: u64, buf: &[u8]) -> anyhow::Result<()> {
        match self {
            Self::Standard(s) => s.pwrite_all(file_id, offset, buf),
            Self::Flat(s) => s.pwrite_all(file_id, offset, buf),
        }
    }

    fn pwrite_all_vectored(
        &self,
        file_id: usize,
        offset: u64,
        bufs: [IoSlice<'_>; 2],
    ) -> anyhow::Result<usize> {
        match self {
            Self::Standard(s) => s.pwrite_all_vectored(file_id, offset, bufs),
            Self::Flat(s) => s.pwrite_all_vectored(file_id, offset, bufs),
        }
    }

    fn remove_file(&self, file_id: usize, filename: &Path) -> anyhow::Result<()> {
        match self {
            Self::Standard(s) => s.remove_file(file_id, filename),
            Self::Flat(s) => s.remove_file(file_id, filename),
        }
    }

    fn remove_directory_if_empty(&self, path: &Path) -> anyhow::Result<()> {
        match self {
            Self::Standard(s) => s.remove_directory_if_empty(path),
            Self::Flat(s) => s.remove_directory_if_empty(path),
        }
    }

    fn ensure_file_length(&self, file_id: usize, length: u64) -> anyhow::Result<()> {
        match self {
            Self::Standard(s) => s.ensure_file_length(file_id, length),
            Self::Flat(s) => s.ensure_file_length(file_id, length),
        }
    }

    fn take(&self) -> anyhow::Result<Box<dyn TorrentStorage>> {
        match self {
            Self::Standard(s) => s.take(),
            Self::Flat(s) => s.take(),
        }
    }
}

#[cfg(windows)]
pub(crate) fn try_mark_file_sparse(file: &File) -> bool {
    use std::os::windows::io::AsRawHandle;

    const FSCTL_SET_SPARSE: u32 = 0x0009_00C4;

    #[link(name = "kernel32")]
    extern "system" {
        fn DeviceIoControl(
            hDevice: *mut std::ffi::c_void,
            dwIoControlCode: u32,
            lpInBuffer: *const std::ffi::c_void,
            nInBufferSize: u32,
            lpOutBuffer: *mut std::ffi::c_void,
            nOutBufferSize: u32,
            lpBytesReturned: *mut u32,
            lpOverlapped: *mut std::ffi::c_void,
        ) -> i32;
    }

    let mut bytes_returned: u32 = 0;
    let ok = unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            FSCTL_SET_SPARSE,
            std::ptr::null(),
            0,
            std::ptr::null_mut(),
            0,
            &mut bytes_returned,
            std::ptr::null_mut(),
        )
    };
    ok != 0
}

#[cfg(not(windows))]
pub(crate) fn try_mark_file_sparse(_file: &File) -> bool {
    false
}

const MAX_OPEN_FILES_PER_TORRENT: usize = 64;

struct FlatFileSlot {
    full_path: PathBuf,
    is_padding: bool,
    fd: RwLock<Option<File>>,
}

impl FlatFileSlot {
    fn open_for_read(
        &self,
    ) -> anyhow::Result<(std::sync::RwLockReadGuard<'_, Option<File>>, bool)> {
        {
            let guard = self.fd.read().unwrap_or_else(|e| e.into_inner());
            if guard.is_some() {
                return Ok((guard, false));
            }
        }
        let mut was_closed = false;
        let mut wguard = self.fd.write().unwrap_or_else(|e| e.into_inner());
        if wguard.is_none() {
            let lp = storage::to_long_path(&self.full_path);
            let mut rw_opts = OpenOptions::new();
            rw_opts.read(true).write(true);
            let mut ro_opts = OpenOptions::new();
            ro_opts.read(true);
            #[cfg(windows)]
            {
                use std::os::windows::fs::OpenOptionsExt;
                // FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE (0x7)
                // prevents rename/move sharing violations on Windows.
                rw_opts.share_mode(0x7);
                ro_opts.share_mode(0x7);
            }
            let f = rw_opts
                .open(&lp)
                .or_else(|_| ro_opts.open(&lp))
                .with_context(|| format!("file not found for read: {:?}", self.full_path))?;
            *wguard = Some(f);
            was_closed = true;
        }
        drop(wguard);
        Ok((self.fd.read().unwrap_or_else(|e| e.into_inner()), was_closed))
    }

    fn open_for_write(
        &self,
        preallocate: bool,
    ) -> anyhow::Result<(std::sync::RwLockReadGuard<'_, Option<File>>, bool)> {
        {
            let guard = self.fd.read().unwrap_or_else(|e| e.into_inner());
            if guard.is_some() {
                return Ok((guard, false));
            }
        }
        let mut was_closed = false;
        let mut wguard = self.fd.write().unwrap_or_else(|e| e.into_inner());
        if wguard.is_none() {
            if let Some(parent) = self.full_path.parent() {
                storage::ensure_dir_long_path(parent)?;
            }
            let lp = storage::to_long_path(&self.full_path);
            let mut wr_opts = OpenOptions::new();
            wr_opts.create(true).truncate(false).read(true).write(true);
            #[cfg(windows)]
            {
                use std::os::windows::fs::OpenOptionsExt;
                wr_opts.share_mode(0x7);
            }
            let f = wr_opts
                .open(&lp)
                .with_context(|| format!("error opening {:?} for write", self.full_path))?;
            if !preallocate {
                let _ = try_mark_file_sparse(&f);
            }
            *wguard = Some(f);
            was_closed = true;
        }
        drop(wguard);
        Ok((self.fd.read().unwrap_or_else(|e| e.into_inner()), was_closed))
    }

    fn take_slot(&self) -> Self {
        let taken = self.fd.write().unwrap_or_else(|e| e.into_inner()).take();
        Self {
            full_path: self.full_path.clone(),
            is_padding: self.is_padding,
            fd: RwLock::new(taken),
        }
    }
}

pub struct FlatFilesystemStorage {
    output_folder: PathBuf,
    flatten_files: bool,
    custom_paths: HashMap<usize, String>,
    preallocate: bool,
    slots: Vec<FlatFileSlot>,
    open_lru: Mutex<VecDeque<usize>>,
}

impl FlatFilesystemStorage {
    #[allow(dead_code)]
    pub fn new(output_folder: PathBuf) -> Self {
        Self::new_with_options(output_folder, true, HashMap::new(), false)
    }

    #[allow(dead_code)]
    pub fn new_with_paths(
        output_folder: PathBuf,
        flatten_files: bool,
        custom_paths: HashMap<usize, String>,
    ) -> Self {
        Self::new_with_options(output_folder, flatten_files, custom_paths, false)
    }

    pub fn new_with_options(
        output_folder: PathBuf,
        flatten_files: bool,
        custom_paths: HashMap<usize, String>,
        preallocate: bool,
    ) -> Self {
        Self {
            output_folder,
            flatten_files,
            custom_paths,
            preallocate,
            slots: Vec::new(),
            open_lru: Mutex::new(VecDeque::new()),
        }
    }

    fn touch_open_lru(&self, file_id: usize) {
        let mut to_evict = Vec::new();
        {
            let mut lru = self.open_lru.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(pos) = lru.iter().position(|&id| id == file_id) {
                lru.remove(pos);
            }
            lru.push_back(file_id);
            while lru.len() > MAX_OPEN_FILES_PER_TORRENT {
                if let Some(front) = lru.pop_front() {
                    if front != file_id {
                        to_evict.push(front);
                    }
                }
            }
        }
        // Drop `open_lru` lock before acquiring any slot lock to avoid lock inversion.
        let mut busy = Vec::new();
        for evict_id in to_evict {
            if let Some(slot) = self.slots.get(evict_id) {
                if let Ok(mut wguard) = slot.fd.try_write() {
                    *wguard = None;
                } else {
                    busy.push(evict_id);
                }
            }
        }
        if !busy.is_empty() {
            let mut lru = self.open_lru.lock().unwrap_or_else(|e| e.into_inner());
            for id in busy {
                if !lru.contains(&id) {
                    lru.push_back(id);
                }
            }
        }
    }

    #[cfg(test)]
    fn open_handle_count(&self) -> usize {
        self.slots
            .iter()
            .filter(|s| s.fd.read().unwrap_or_else(|e| e.into_inner()).is_some())
            .count()
    }

    fn init_from_entries(&mut self, entries: &[(&Path, bool)]) -> anyhow::Result<()> {
        storage::ensure_dir_long_path(&self.output_folder)?;
        let orig_rels: Vec<&Path> = entries.iter().map(|(p, _)| *p).collect();
        let is_padding: Vec<bool> = entries.iter().map(|(_, pad)| *pad).collect();
        let resolved_rels = resolve_slot_relative_paths(
            &orig_rels,
            &is_padding,
            self.flatten_files,
            &self.custom_paths,
        );
        let mut slots = Vec::with_capacity(entries.len());
        for ((_, pad), final_rel) in entries.iter().zip(resolved_rels.into_iter()) {
            let full_path = self.output_folder.join(&final_rel);
            slots.push(FlatFileSlot {
                full_path,
                is_padding: *pad,
                fd: RwLock::new(None),
            });
        }
        self.slots = slots;
        self.open_lru
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        Ok(())
    }
}

#[cfg(windows)]
fn file_pread_exact(file: &File, mut offset: u64, mut buf: &mut [u8]) -> anyhow::Result<()> {
    use std::os::windows::fs::FileExt;
    while !buf.is_empty() {
        let n = file.seek_read(buf, offset)?;
        if n == 0 {
            return Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "eof").into());
        }
        offset += n as u64;
        buf = &mut buf[n..];
    }
    Ok(())
}

#[cfg(windows)]
fn file_pwrite_all(file: &File, mut offset: u64, mut buf: &[u8]) -> anyhow::Result<()> {
    use std::os::windows::fs::FileExt;
    while !buf.is_empty() {
        let written = file.seek_write(buf, offset)?;
        if written == 0 {
            return Err(std::io::Error::new(std::io::ErrorKind::WriteZero, "write zero").into());
        }
        offset += written as u64;
        buf = &buf[written..];
    }
    Ok(())
}

#[cfg(not(windows))]
fn file_pread_exact(file: &File, offset: u64, buf: &mut [u8]) -> anyhow::Result<()> {
    use std::os::unix::fs::FileExt;
    file.read_exact_at(buf, offset)?;
    Ok(())
}

#[cfg(not(windows))]
fn file_pwrite_all(file: &File, offset: u64, buf: &[u8]) -> anyhow::Result<()> {
    use std::os::unix::fs::FileExt;
    file.write_all_at(buf, offset)?;
    Ok(())
}

impl TorrentStorage for FlatFilesystemStorage {
    fn init(
        &mut self,
        _shared: &ManagedTorrentShared,
        metadata: &TorrentMetadata,
    ) -> anyhow::Result<()> {
        let entries: Vec<(&Path, bool)> = metadata
            .file_infos
            .iter()
            .map(|fi| (fi.relative_filename.as_path(), fi.attrs.padding))
            .collect();
        self.init_from_entries(&entries)
    }

    fn pread_exact(&self, file_id: usize, offset: u64, buf: &mut [u8]) -> anyhow::Result<()> {
        let slot = self.slots.get(file_id).context("no such file")?;
        if slot.is_padding {
            buf.fill(0);
            return Ok(());
        }
        for _ in 0..4 {
            let (guard, was_closed) = slot.open_for_read()?;
            if was_closed {
                self.touch_open_lru(file_id);
            }
            if let Some(file) = guard.as_ref() {
                return file_pread_exact(file, offset, buf);
            }
        }
        anyhow::bail!("file closed")
    }

    fn pwrite_all(&self, file_id: usize, offset: u64, buf: &[u8]) -> anyhow::Result<()> {
        let slot = self.slots.get(file_id).context("no such file")?;
        if slot.is_padding {
            return Ok(());
        }
        for _ in 0..4 {
            let (guard, was_closed) = slot.open_for_write(self.preallocate)?;
            if was_closed {
                self.touch_open_lru(file_id);
            }
            if let Some(file) = guard.as_ref() {
                return file_pwrite_all(file, offset, buf);
            }
        }
        anyhow::bail!("file closed")
    }

    fn pwrite_all_vectored(
        &self,
        file_id: usize,
        offset: u64,
        bufs: [IoSlice<'_>; 2],
    ) -> anyhow::Result<usize> {
        let total = bufs[0].len() + bufs[1].len();
        if bufs[1].is_empty() {
            self.pwrite_all(file_id, offset, &bufs[0])?;
            return Ok(total);
        }
        let slot = self.slots.get(file_id).context("no such file")?;
        if slot.is_padding {
            return Ok(total);
        }
        for _ in 0..4 {
            let (guard, was_closed) = slot.open_for_write(self.preallocate)?;
            if was_closed {
                self.touch_open_lru(file_id);
            }
            if let Some(file) = guard.as_ref() {
                if total <= 32768 {
                    let mut stack_buf = [0u8; 32768];
                    let b0 = bufs[0].len();
                    stack_buf[..b0].copy_from_slice(&bufs[0]);
                    stack_buf[b0..total].copy_from_slice(&bufs[1]);
                    file_pwrite_all(file, offset, &stack_buf[..total])?;
                } else {
                    let mut heap_buf = Vec::with_capacity(total);
                    heap_buf.extend_from_slice(&bufs[0]);
                    heap_buf.extend_from_slice(&bufs[1]);
                    file_pwrite_all(file, offset, &heap_buf)?;
                }
                return Ok(total);
            }
        }
        anyhow::bail!("file closed")
    }

    fn remove_file(&self, file_id: usize, filename: &Path) -> anyhow::Result<()> {
        let target = if let Some(slot) = self.slots.get(file_id) {
            if slot.is_padding {
                return Ok(());
            }
            let _ = slot.fd.write().unwrap_or_else(|e| e.into_inner()).take();
            if let Ok(mut lru) = self.open_lru.lock() {
                if let Some(pos) = lru.iter().position(|&id| id == file_id) {
                    lru.remove(pos);
                }
            }
            slot.full_path.clone()
        } else {
            let raw = filename.to_string_lossy();
            let Some(safe_rel) = sanitize_relative_file_path(&raw) else {
                return Ok(());
            };
            let rel_name = if self.flatten_files {
                safe_rel
                    .file_name()
                    .filter(|n| !n.is_empty())
                    .map(PathBuf::from)
                    .unwrap_or(safe_rel)
            } else {
                safe_rel
            };
            if rel_name.as_os_str().is_empty() {
                return Ok(());
            }
            self.output_folder.join(rel_name)
        };
        let lp = storage::to_long_path(&target);
        match std::fs::remove_file(&lp) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }

    fn remove_directory_if_empty(&self, path: &Path) -> anyhow::Result<()> {
        if path.as_os_str().is_empty() {
            return Ok(());
        }
        // When flatten_files or custom_paths are active, the torrent's logical
        // directory structure does not map 1:1 to disk folders.
        if self.flatten_files || !self.custom_paths.is_empty() {
            let candidate = self.output_folder.join(path);
            let still_used = self.slots.iter().any(|slot| {
                !slot.is_padding && slot.full_path.starts_with(&candidate)
            });
            if still_used {
                return Ok(());
            }
        }
        let raw = path.to_string_lossy();
        let Some(safe_rel) = sanitize_relative_file_path(&raw) else {
            return Ok(());
        };
        if safe_rel.as_os_str().is_empty() {
            return Ok(());
        }
        let logical_full = self.output_folder.join(&safe_rel);
        let full = storage::to_long_path(&logical_full);
        if !full.is_dir() {
            return Ok(());
        }
        // Avoid removing directories still referenced by any slot's custom path.
        if self.slots.iter().any(|s| !s.is_padding && s.full_path.starts_with(&logical_full)) {
            return Ok(());
        }
        if std::fs::read_dir(&full)?.count() == 0 {
            let _ = std::fs::remove_dir(&full);
        }
        Ok(())
    }

    fn ensure_file_length(&self, file_id: usize, length: u64) -> anyhow::Result<()> {
        let slot = self.slots.get(file_id).context("no such file")?;
        if slot.is_padding {
            return Ok(());
        }
        if !self.preallocate {
            return Ok(());
        }
        let lp = storage::to_long_path(&slot.full_path);
        if let Ok(meta) = std::fs::metadata(&lp) {
            if meta.len() == length {
                return Ok(());
            }
        }
        for _ in 0..4 {
            let (guard, was_closed) = slot.open_for_write(self.preallocate)?;
            if was_closed {
                self.touch_open_lru(file_id);
            }
            if let Some(file) = guard.as_ref() {
                file.set_len(length)?;
                return Ok(());
            }
        }
        anyhow::bail!("file closed")
    }

    fn take(&self) -> anyhow::Result<Box<dyn TorrentStorage>> {
        let taken_slots: Vec<FlatFileSlot> =
            self.slots.iter().map(FlatFileSlot::take_slot).collect();
        let preserved_lru = {
            let mut lru = self.open_lru.lock().unwrap_or_else(|e| e.into_inner());
            let mut next = std::mem::take(&mut *lru);
            next.retain(|&id| {
                taken_slots
                    .get(id)
                    .is_some_and(|s| s.fd.read().unwrap_or_else(|e| e.into_inner()).is_some())
            });
            next
        };
        Ok(Box::new(Self {
            output_folder: self.output_folder.clone(),
            flatten_files: self.flatten_files,
            custom_paths: self.custom_paths.clone(),
            preallocate: self.preallocate,
            slots: taken_slots,
            open_lru: Mutex::new(preserved_lru),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_names_strip_nested_archive_dirs_and_guard_collisions() {
        let p1 = Path::new("No-Intro/Sega - Mega Drive - Genesis/10 Super Jogos (Brazil) (En).zip");
        let p2 = Path::new("No-Intro/Sega - Mega Drive - Genesis/16t (Japan) (Game no Kanzume Vol. 2).zip");
        let p3 = Path::new("OtherSub/10 Super Jogos (Brazil) (En).zip");
        let flat = compute_flat_relative_names([p1, p2, p3]);
        assert_eq!(flat[0], PathBuf::from("10 Super Jogos (Brazil) (En).zip"));
        assert_eq!(flat[1], PathBuf::from("16t (Japan) (Game no Kanzume Vol. 2).zip"));
        // Colliding basename preserves its relative path instead of overwriting
        assert_eq!(flat[2], PathBuf::from("OtherSub/10 Super Jogos (Brazil) (En).zip"));
    }

    #[test]
    fn auto_flatten_detects_nointro_redump_aftermarket_private() {
        let md = [Path::new("No-Intro/Sega - Mega Drive - Genesis/Sonic.zip")];
        assert!(should_auto_flatten_paths(
            Path::new(r"Q:\CONSOLES\Sega Genesis\DOWNLOADS\No-Intro"),
            &md
        ));
        assert!(!should_auto_flatten_paths(
            Path::new(r"Q:\CONSOLES\Sega Genesis\DOWNLOADS"),
            &md
        ));

        let am = [Path::new("No-Intro/Sega - Mega Drive - Genesis (Aftermarket)/Game.zip")];
        assert!(should_auto_flatten_paths(
            Path::new(r"Q:\CONSOLES\Sega Genesis\DOWNLOADS\Aftermarket"),
            &am
        ));

        let pr = [Path::new("No-Intro/Sega - Mega Drive - Genesis (Private)/Game.zip")];
        assert!(should_auto_flatten_paths(
            Path::new(r"Q:\CONSOLES\Sega Genesis\DOWNLOADS\Private"),
            &pr
        ));
    }

    #[test]
    fn sanitize_relative_file_path_normalizes_and_rejects_unsafe() {
        assert_eq!(
            sanitize_relative_file_path(r"  \Custom Dir.\Sub Folder \Game .zip.. "),
            Some(PathBuf::from("Custom Dir").join("Sub Folder").join("Game .zip"))
        );
        assert_eq!(
            sanitize_relative_file_path("/nested/dir/rom.sfc"),
            Some(PathBuf::from("nested").join("dir").join("rom.sfc"))
        );
        assert_eq!(sanitize_relative_file_path(""), None);
        assert_eq!(sanitize_relative_file_path("   "), None);
        assert_eq!(sanitize_relative_file_path("/"), None);
        assert_eq!(sanitize_relative_file_path("../evil.bin"), None);
        assert_eq!(sanitize_relative_file_path("good/../evil.bin"), None);
        assert_eq!(sanitize_relative_file_path(r"C:\Windows\System32\cmd.exe"), None);
        assert_eq!(sanitize_relative_file_path(r"\\server\share\file.bin"), None);
        assert_eq!(sanitize_relative_file_path("bad\0name.bin"), None);
        assert_eq!(sanitize_relative_file_path("dir/.../file.bin"), None);
        assert_eq!(
            sanitize_relative_file_path("dir/file.bin."),
            Some(PathBuf::from("dir").join("file.bin"))
        );
    }

    #[test]
    fn flat_storage_writes_and_reads_custom_folders_and_deduplicates_collisions() {
        let base_tmp = std::env::temp_dir().join(format!(
            "storm_custom_paths_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base_tmp);
        std::fs::create_dir_all(&base_tmp).unwrap();

        let mut custom = HashMap::new();
        custom.insert(0, "My Custom Folder/Renamed Game.nup".to_string());
        custom.insert(1, "my custom folder/renamed game.nup".to_string());
        custom.insert(2, "../escape.bin".to_string());

        let mut store = FlatFilesystemStorage::new_with_paths(base_tmp.clone(), false, custom);
        let entries = [
            (Path::new("orig/a.nup"), false),
            (Path::new("orig/b.nup"), false),
            (Path::new("orig/c.bin"), false),
        ];
        store.init_from_entries(&entries).unwrap();

        let p0 = b"hello custom folder";
        let p1 = b"second file no overwrite";
        let p2 = b"unsafe fallback";
        store.pwrite_all(0, 0, p0).unwrap();
        store.pwrite_all(1, 0, p1).unwrap();
        store.pwrite_all(2, 0, p2).unwrap();

        let mut b0 = vec![0u8; p0.len()];
        let mut b1 = vec![0u8; p1.len()];
        let mut b2 = vec![0u8; p2.len()];
        store.pread_exact(0, 0, &mut b0).unwrap();
        store.pread_exact(1, 0, &mut b1).unwrap();
        store.pread_exact(2, 0, &mut b2).unwrap();
        assert_eq!(b0.as_slice(), p0);
        assert_eq!(b1.as_slice(), p1);
        assert_eq!(b2.as_slice(), p2);

        assert!(base_tmp
            .join("My Custom Folder")
            .join("Renamed Game.nup")
            .exists());
        // Colliding file falls back to its original relative path without overwriting slot 0
        assert!(base_tmp.join("orig").join("b.nup").exists());
        // Unsafe Zip-Slip path falls back safely inside output_folder
        assert!(base_tmp.join("orig").join("c.bin").exists());
        assert!(!base_tmp.parent().unwrap().join("escape.bin").exists());

        // Same-path collision when orig_rel also matches gets numbered suffix
        let mut dup_custom = HashMap::new();
        dup_custom.insert(0, "same.bin".to_string());
        dup_custom.insert(1, "same.bin".to_string());
        let resolved = resolve_slot_relative_paths(
            &[Path::new("same.bin"), Path::new("same.bin")],
            &[false, false],
            false,
            &dup_custom,
        );
        assert_eq!(resolved[0], PathBuf::from("same.bin"));
        assert_eq!(resolved[1], PathBuf::from("same (2).bin"));

        drop(store);
        let _ = std::fs::remove_dir_all(&base_tmp);
    }

    #[test]
    fn ensure_file_length_lazy_zero_prealloc_creates_no_files() {
        let base_tmp = std::env::temp_dir().join(format!(
            "storm_lazy_prealloc_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base_tmp);
        std::fs::create_dir_all(&base_tmp).unwrap();

        let mut store = FlatFilesystemStorage::new_with_options(
            base_tmp.clone(),
            false,
            HashMap::new(),
            false,
        );
        let entries = [
            (Path::new("nested/a.bin"), false),
            (Path::new("b.bin"), false),
        ];
        store.init_from_entries(&entries).unwrap();
        store.ensure_file_length(0, 1024 * 1024).unwrap();
        store.ensure_file_length(1, 2048).unwrap();
        assert!(!base_tmp.join("nested").join("a.bin").exists());
        assert!(!base_tmp.join("nested").exists());
        assert!(!base_tmp.join("b.bin").exists());

        // Missing file returns an error on pread_exact without panicking
        let mut buf = [0u8; 4];
        assert!(store.pread_exact(0, 0, &mut buf).is_err());

        // Preallocate = true still creates and sizes the file cleanly
        let mut prealloc_store = FlatFilesystemStorage::new_with_options(
            base_tmp.clone(),
            false,
            HashMap::new(),
            true,
        );
        prealloc_store.init_from_entries(&entries).unwrap();
        prealloc_store.ensure_file_length(1, 128).unwrap();
        assert_eq!(std::fs::metadata(base_tmp.join("b.bin")).unwrap().len(), 128);
        // Calling ensure_file_length again when size matches succeeds without error
        prealloc_store.ensure_file_length(1, 128).unwrap();

        drop(prealloc_store);
        drop(store);
        let _ = std::fs::remove_dir_all(&base_tmp);
    }

    #[test]
    fn pwrite_all_vectored_coalesces_split_slices_and_handles_padding() {
        let base_tmp = std::env::temp_dir().join(format!(
            "storm_vectored_write_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base_tmp);
        std::fs::create_dir_all(&base_tmp).unwrap();

        let mut store = FlatFilesystemStorage::new_with_options(
            base_tmp.clone(),
            false,
            HashMap::new(),
            false,
        );
        let entries = [
            (Path::new("vectored.bin"), false),
            (Path::new("pad.bin"), true),
        ];
        store.init_from_entries(&entries).unwrap();

        // Single slice fast path (second empty)
        let n0 = store
            .pwrite_all_vectored(0, 0, [IoSlice::new(b"HEAD-"), IoSlice::new(b"")])
            .unwrap();
        assert_eq!(n0, 5);

        // Split slice <= 32768 (stack coalesced path)
        let n1 = store
            .pwrite_all_vectored(0, 5, [IoSlice::new(b"hello "), IoSlice::new(b"world!")])
            .unwrap();
        assert_eq!(n1, 12);

        // Split slice > 32768 (heap coalesced path)
        let big_a = vec![0xAAu8; 20_000];
        let big_b = vec![0xBBu8; 20_000];
        let n2 = store
            .pwrite_all_vectored(0, 17, [IoSlice::new(&big_a), IoSlice::new(&big_b)])
            .unwrap();
        assert_eq!(n2, 40_000);

        let mut out = vec![0u8; 40_017];
        store.pread_exact(0, 0, &mut out).unwrap();
        assert_eq!(&out[..17], b"HEAD-hello world!");
        assert!(out[17..20_017].iter().all(|&b| b == 0xAA));
        assert!(out[20_017..].iter().all(|&b| b == 0xBB));

        // Padding slot returns Ok(total) without creating file
        let npad = store
            .pwrite_all_vectored(1, 0, [IoSlice::new(b"abc"), IoSlice::new(b"def")])
            .unwrap();
        assert_eq!(npad, 6);
        assert!(!base_tmp.join("pad.bin").exists());

        drop(store);
        let _ = std::fs::remove_dir_all(&base_tmp);
    }

    #[cfg(windows)]
    #[test]
    fn sparse_file_is_marked_when_not_preallocated() {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_SPARSE_FILE: u32 = 0x0200;

        let base_tmp = std::env::temp_dir().join(format!(
            "storm_sparse_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base_tmp);
        std::fs::create_dir_all(&base_tmp).unwrap();

        let mut sparse_store = FlatFilesystemStorage::new_with_options(
            base_tmp.clone(),
            false,
            HashMap::new(),
            false,
        );
        sparse_store
            .init_from_entries(&[(Path::new("sparse.bin"), false)])
            .unwrap();
        sparse_store.pwrite_all(0, 1024 * 1024, b"tail").unwrap();

        let probe_path = base_tmp.join("probe.bin");
        let probe_file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .open(&probe_path)
            .unwrap();
        let fs_supports_sparse = try_mark_file_sparse(&probe_file);
        drop(probe_file);

        if fs_supports_sparse {
            let sparse_attrs = std::fs::metadata(base_tmp.join("sparse.bin"))
                .unwrap()
                .file_attributes();
            assert_ne!(sparse_attrs & FILE_ATTRIBUTE_SPARSE_FILE, 0);
        }

        let mut prealloc_store = FlatFilesystemStorage::new_with_options(
            base_tmp.clone(),
            false,
            HashMap::new(),
            true,
        );
        prealloc_store
            .init_from_entries(&[(Path::new("dense.bin"), false)])
            .unwrap();
        prealloc_store.pwrite_all(0, 0, b"dense").unwrap();
        let dense_attrs = std::fs::metadata(base_tmp.join("dense.bin"))
            .unwrap()
            .file_attributes();
        assert_eq!(dense_attrs & FILE_ATTRIBUTE_SPARSE_FILE, 0);

        drop(prealloc_store);
        drop(sparse_store);
        let _ = std::fs::remove_dir_all(&base_tmp);
    }

    #[test]
    fn remove_file_and_dir_reject_path_traversal() {
        let root_tmp = std::env::temp_dir().join(format!(
            "storm_traversal_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root_tmp);
        let out_dir = root_tmp.join("output");
        let outside_dir = root_tmp.join("outside_dir");
        std::fs::create_dir_all(&out_dir).unwrap();
        std::fs::create_dir_all(&outside_dir).unwrap();
        let outside_file = root_tmp.join("outside.txt");
        std::fs::write(&outside_file, b"keep me").unwrap();

        let inside_sub = out_dir.join("sub");
        std::fs::create_dir_all(&inside_sub).unwrap();
        let inside_file = inside_sub.join("ok.txt");
        std::fs::write(&inside_file, b"bye").unwrap();

        let store = FlatFilesystemStorage::new_with_options(
            out_dir.clone(),
            false,
            HashMap::new(),
            false,
        );

        // Fallback path in remove_file (slot 99 does not exist) must reject traversal
        store
            .remove_file(99, Path::new("../outside.txt"))
            .unwrap();
        store
            .remove_file(99, Path::new(r"..\outside.txt"))
            .unwrap();
        store.remove_file(99, Path::new("/outside.txt")).unwrap();
        store.remove_file(99, Path::new("")).unwrap();
        assert!(outside_file.exists());

        // remove_directory_if_empty must reject traversal and root escapes
        store
            .remove_directory_if_empty(Path::new("../outside_dir"))
            .unwrap();
        store
            .remove_directory_if_empty(Path::new("/outside_dir"))
            .unwrap();
        store.remove_directory_if_empty(Path::new(".")).unwrap();
        assert!(outside_dir.exists());

        // Valid relative paths inside output_folder still work
        store.remove_file(99, Path::new("sub/ok.txt")).unwrap();
        assert!(!inside_file.exists());
        store.remove_directory_if_empty(Path::new("sub")).unwrap();
        assert!(!inside_sub.exists());

        drop(store);
        let _ = std::fs::remove_dir_all(&root_tmp);
    }

    #[test]
    fn lru_caps_open_file_handles_at_64() {
        let base_tmp = std::env::temp_dir().join(format!(
            "storm_lru_cap_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base_tmp);
        std::fs::create_dir_all(&base_tmp).unwrap();

        let mut store = FlatFilesystemStorage::new_with_options(
            base_tmp.clone(),
            false,
            HashMap::new(),
            false,
        );
        let rels: Vec<PathBuf> = (0..100)
            .map(|i| PathBuf::from(format!("rom_{i:03}.bin")))
            .collect();
        let entries: Vec<(&Path, bool)> = rels.iter().map(|p| (p.as_path(), false)).collect();
        store.init_from_entries(&entries).unwrap();

        for i in 0..100 {
            let payload = format!("payload-{i:03}");
            store.pwrite_all(i, 0, payload.as_bytes()).unwrap();
            assert!(
                store.open_handle_count() <= MAX_OPEN_FILES_PER_TORRENT,
                "open handle count exceeded cap after write {i}"
            );
        }
        assert_eq!(store.open_handle_count(), MAX_OPEN_FILES_PER_TORRENT);

        // Earlier files (evicted from the 64-slot cache) re-open cleanly for reads.
        for i in 0..100 {
            let expected = format!("payload-{i:03}");
            let mut buf = vec![0u8; expected.len()];
            store.pread_exact(i, 0, &mut buf).unwrap();
            assert_eq!(buf, expected.as_bytes());
            assert!(
                store.open_handle_count() <= MAX_OPEN_FILES_PER_TORRENT,
                "open handle count exceeded cap after read {i}"
            );
        }
        assert_eq!(store.open_handle_count(), MAX_OPEN_FILES_PER_TORRENT);

        drop(store);
        let _ = std::fs::remove_dir_all(&base_tmp);
    }
}
