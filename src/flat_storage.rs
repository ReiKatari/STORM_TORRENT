use std::any::TypeId;
use std::collections::{HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::IoSlice;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, RwLock};

use anyhow::Context;
use librqbit::file_info::FileInfo;
use librqbit::storage::filesystem::{FilesystemStorage, FilesystemStorageFactory};
use librqbit::storage::{BoxStorageFactory, StorageFactory, StorageFactoryExt, TorrentStorage};
use librqbit::{ManagedTorrentShared, TorrentMetadata};

use crate::storage;

#[derive(Debug, Clone)]
pub struct FlatTargetConfig {
    pub output_folder: PathBuf,
    pub flatten_files: bool,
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
}

impl StormStorageFactory {
    pub fn new(registry: FlatModeRegistry) -> Self {
        Self {
            registry,
            override_cfg: None,
        }
    }

    pub fn new_with_override(
        registry: FlatModeRegistry,
        output_folder: PathBuf,
        flatten_files: bool,
    ) -> Self {
        Self {
            registry,
            override_cfg: Some(FlatTargetConfig {
                output_folder,
                flatten_files,
            }),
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
        let cfg = self.override_cfg.clone().or_else(|| {
            self.registry
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .get(&hash)
                .cloned()
        });

        if let Some(cfg) = cfg {
            let should_flat = cfg.flatten_files
                || should_auto_flatten_file_infos(&cfg.output_folder, &metadata.file_infos);
            if should_flat {
                if !cfg.flatten_files {
                    if let Ok(mut reg) = self.registry.write() {
                        reg.insert(
                            hash,
                            FlatTargetConfig {
                                output_folder: cfg.output_folder.clone(),
                                flatten_files: true,
                            },
                        );
                    }
                }
                return Ok(StormTorrentStorage::Flat(FlatFilesystemStorage::new(
                    cfg.output_folder,
                )));
            }
        }

        let std_storage = FilesystemStorageFactory::default().create(shared, metadata)?;
        Ok(StormTorrentStorage::Standard(std_storage))
    }

    fn is_type_id(&self, type_id: TypeId) -> bool {
        type_id == TypeId::of::<Self>() || type_id == TypeId::of::<FilesystemStorageFactory>()
    }

    fn clone_box(&self) -> BoxStorageFactory {
        self.clone().boxed()
    }
}

pub enum StormTorrentStorage {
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

struct FlatFileSlot {
    full_path: PathBuf,
    is_padding: bool,
    fd: RwLock<Option<File>>,
}

impl FlatFileSlot {
    fn open_for_read(&self) -> anyhow::Result<std::sync::RwLockReadGuard<'_, Option<File>>> {
        {
            let guard = self.fd.read().unwrap_or_else(|e| e.into_inner());
            if guard.is_some() {
                return Ok(guard);
            }
        }
        let mut wguard = self.fd.write().unwrap_or_else(|e| e.into_inner());
        if wguard.is_none() {
            let lp = storage::to_long_path(&self.full_path);
            let f = OpenOptions::new()
                .read(true)
                .write(true)
                .open(&lp)
                .or_else(|_| OpenOptions::new().read(true).open(&lp))
                .with_context(|| format!("file not found for read: {:?}", self.full_path))?;
            *wguard = Some(f);
        }
        drop(wguard);
        Ok(self.fd.read().unwrap_or_else(|e| e.into_inner()))
    }

    fn open_for_write(&self) -> anyhow::Result<std::sync::RwLockReadGuard<'_, Option<File>>> {
        {
            let guard = self.fd.read().unwrap_or_else(|e| e.into_inner());
            if guard.is_some() {
                return Ok(guard);
            }
        }
        let mut wguard = self.fd.write().unwrap_or_else(|e| e.into_inner());
        if wguard.is_none() {
            if let Some(parent) = self.full_path.parent() {
                storage::ensure_dir_long_path(parent)?;
            }
            let lp = storage::to_long_path(&self.full_path);
            let f = OpenOptions::new()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .open(&lp)
                .with_context(|| format!("error opening {:?} for write", self.full_path))?;
            *wguard = Some(f);
        }
        drop(wguard);
        Ok(self.fd.read().unwrap_or_else(|e| e.into_inner()))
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
    slots: Vec<FlatFileSlot>,
}

impl FlatFilesystemStorage {
    pub fn new(output_folder: PathBuf) -> Self {
        Self {
            output_folder,
            slots: Vec::new(),
        }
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
        storage::ensure_dir_long_path(&self.output_folder)?;
        let flat_rels = compute_flat_relative_names(
            metadata
                .file_infos
                .iter()
                .map(|fi| fi.relative_filename.as_path()),
        );
        let mut slots = Vec::with_capacity(metadata.file_infos.len());
        for (fi, flat_rel) in metadata.file_infos.iter().zip(flat_rels.into_iter()) {
            let full_path = self.output_folder.join(&flat_rel);
            slots.push(FlatFileSlot {
                full_path,
                is_padding: fi.attrs.padding,
                fd: RwLock::new(None),
            });
        }
        self.slots = slots;
        Ok(())
    }

    fn pread_exact(&self, file_id: usize, offset: u64, buf: &mut [u8]) -> anyhow::Result<()> {
        let slot = self.slots.get(file_id).context("no such file")?;
        if slot.is_padding {
            buf.fill(0);
            return Ok(());
        }
        let guard = slot.open_for_read()?;
        let file = guard.as_ref().context("file closed")?;
        file_pread_exact(file, offset, buf)
    }

    fn pwrite_all(&self, file_id: usize, offset: u64, buf: &[u8]) -> anyhow::Result<()> {
        let slot = self.slots.get(file_id).context("no such file")?;
        if slot.is_padding {
            return Ok(());
        }
        let guard = slot.open_for_write()?;
        let file = guard.as_ref().context("file closed")?;
        file_pwrite_all(file, offset, buf)
    }

    fn remove_file(&self, file_id: usize, filename: &Path) -> anyhow::Result<()> {
        let target = if let Some(slot) = self.slots.get(file_id) {
            if slot.is_padding {
                return Ok(());
            }
            let _ = slot.fd.write().unwrap_or_else(|e| e.into_inner()).take();
            slot.full_path.clone()
        } else {
            let flat_name = filename
                .file_name()
                .map(PathBuf::from)
                .unwrap_or_else(|| filename.to_path_buf());
            self.output_folder.join(flat_name)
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
        let full = storage::to_long_path(&self.output_folder.join(path));
        if !full.is_dir() {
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
        let guard = slot.open_for_write()?;
        let file = guard.as_ref().context("file closed")?;
        file.set_len(length)?;
        Ok(())
    }

    fn take(&self) -> anyhow::Result<Box<dyn TorrentStorage>> {
        Ok(Box::new(Self {
            output_folder: self.output_folder.clone(),
            slots: self.slots.iter().map(FlatFileSlot::take_slot).collect(),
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
}
