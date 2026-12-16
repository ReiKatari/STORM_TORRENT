use std::collections::{HashMap, HashSet, VecDeque};
use std::net::SocketAddr;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU16, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use anyhow::Context;
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use chrono::{Datelike, Local, Timelike, Utc};
use librqbit::api::TorrentIdOrHash;
use librqbit::dht::DhtPersistenceConfig;
use librqbit::http_api_types::PeerStatsFilter;
use librqbit::limits::LimitsConfig;
use librqbit::{
    AddTorrent, AddTorrentOptions, Api, DhtSessionConfig, ListenerMode, ListenerOptions,
    ManagedTorrent, Session, SessionOptions, SessionPersistenceConfig, TorrentStatsState,
};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use tokio::sync::broadcast;
use url::Url;

use crate::models::{
    AddTorrentRequest, AppSettings, CategoryInfo, EngineMetaStore, FullAppState,
    InspectFileEntry, LogEntry, MinervaStatus, SpeedSample, SystemMetrics, TorrentDetailView,
    TorrentFileView, TorrentInspectPreview, TorrentMeta, TorrentPeerView, TorrentTrackerView,
    TorrentView, UpdateInfo,
};
use crate::storage;

const MAX_SPEED_HISTORY: usize = 120;
const MAX_LOGS: usize = 500;
const PIECE_MAP_BINS: usize = 160;
const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon_128.png");

type ManagedTorrentHandle = Arc<ManagedTorrent>;
type TaskbarCallback = Arc<dyn Fn(u64, u64, u8, String) + Send + Sync>;

pub struct TorrentEngine {
    pub session: Arc<Session>,
    pub settings: RwLock<AppSettings>,
    pub meta: RwLock<EngineMetaStore>,
    speed_history: RwLock<VecDeque<SpeedSample>>,
    logs: RwLock<VecDeque<LogEntry>>,
    minerva_status: RwLock<MinervaStatus>,
    update_info: RwLock<Option<UpdateInfo>>,
    sys: Mutex<System>,
    notify_tx: broadcast::Sender<()>,
    session_dl_base: AtomicU64,
    session_ul_base: AtomicU64,
    taskbar_cb: RwLock<Option<TaskbarCallback>>,
    next_log_id: AtomicU64,
    started_at: Instant,
    cached_metrics: RwLock<SystemMetrics>,
    active_listen_port: AtomicU16,
    http_client: reqwest::Client,
    notified_completed: Mutex<HashSet<String>>,
    completed_event_seq: AtomicU64,
    last_completed_name: RwLock<Option<String>>,
    prev_active_dl_count: AtomicU64,
    prev_torrent_finished: Mutex<HashMap<String, bool>>,
}

impl TorrentEngine {
    pub async fn new(
        mut settings: AppSettings,
        mut meta: EngineMetaStore,
    ) -> anyhow::Result<Arc<Self>> {
        let download_dir = resolve_download_dir(&settings);
        if settings.download_dir.trim().is_empty() {
            settings.download_dir = download_dir.to_string_lossy().to_string();
        }
        let _ = storage::ensure_dir_long_path(&download_dir);
        let session_dir = storage::app_data_dir().join("session");
        let _ = storage::ensure_dir_long_path(&session_dir);

        let initial_port = settings.listen_port;
        let opts = build_session_options(&settings, initial_port);

        let mut used_port = initial_port;
        let mut fallback_warn: Option<String> = None;
        let session = match Session::new_with_opts(download_dir.clone(), opts).await {
            Ok(s) => s,
            Err(err) => {
                fallback_warn = Some(format!(
                    "Failed to bind BitTorrent listener on port {initial_port} ({err:#}); falling back to ephemeral port 0"
                ));
                used_port = 0;
                let fallback_opts = build_session_options(&settings, 0);
                Session::new_with_opts(download_dir.clone(), fallback_opts)
                    .await
                    .context("failed to initialize librqbit Session even on port 0")?
            }
        };

        let bound_port = session
            .listen_addr()
            .map(|a| a.port())
            .filter(|&p| p > 0)
            .unwrap_or(used_port);

        // Ensure every restored torrent has a meta entry.
        let now_ts = Utc::now().timestamp();
        let initial_handles = collect_session_handles(&session);
        let mut initial_notified = HashSet::new();
        let mut initial_finished_map = HashMap::new();
        for handle in initial_handles {
            let hash = handle.info_hash().as_string().to_lowercase();
            let folder = handle.output_folder().to_string_lossy().to_string();
            let is_finished = handle.stats().finished;
            let entry = meta
                .torrents
                .entry(hash.clone())
                .or_insert_with(|| TorrentMeta {
                    hash: hash.clone(),
                    added_on: now_ts,
                    save_path: folder.clone(),
                    ..Default::default()
                });
            if entry.added_on == 0 {
                entry.added_on = now_ts;
            }
            if entry.save_path.is_empty() {
                entry.save_path = folder;
            }
            let already_done = is_finished || entry.completed_on > 0;
            initial_finished_map.insert(hash.clone(), already_done);
            if already_done {
                initial_notified.insert(hash);
            }
        }

        let snap = session.stats_snapshot();
        let (notify_tx, _) = broadcast::channel(64);
        let http_client = reqwest::Client::builder()
            .timeout(Duration::from_secs(8))
            .user_agent(format!("STORM-TORRENT/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .unwrap_or_default();

        let minerva_initial = MinervaStatus {
            url: settings.minerva_url.clone(),
            ..Default::default()
        };

        let mut sys = System::new();
        if let Ok(pid) = sysinfo::get_current_pid() {
            sys.refresh_processes_specifics(
                ProcessesToUpdate::Some(&[pid]),
                false,
                ProcessRefreshKind::nothing().with_memory().with_cpu(),
            );
        }
        sys.refresh_memory();
        let initial_metrics = collect_system_metrics(&mut sys, &download_dir.to_string_lossy(), 0);

        let engine = Arc::new(Self {
            session,
            settings: RwLock::new(settings),
            meta: RwLock::new(meta),
            speed_history: RwLock::new(VecDeque::with_capacity(MAX_SPEED_HISTORY)),
            logs: RwLock::new(VecDeque::with_capacity(MAX_LOGS)),
            minerva_status: RwLock::new(minerva_initial),
            update_info: RwLock::new(None),
            sys: Mutex::new(sys),
            notify_tx,
            session_dl_base: AtomicU64::new(snap.counters.fetched_bytes),
            session_ul_base: AtomicU64::new(snap.counters.uploaded_bytes),
            taskbar_cb: RwLock::new(None),
            next_log_id: AtomicU64::new(1),
            started_at: Instant::now(),
            cached_metrics: RwLock::new(initial_metrics),
            active_listen_port: AtomicU16::new(bound_port),
            http_client,
            notified_completed: Mutex::new(initial_notified),
            completed_event_seq: AtomicU64::new(0),
            last_completed_name: RwLock::new(None),
            prev_active_dl_count: AtomicU64::new(0),
            prev_torrent_finished: Mutex::new(initial_finished_map),
        });

        if let Some(msg) = fallback_warn {
            engine.log("warn", msg);
        } else {
            engine.log(
                "info",
                format!("Torrent engine started on listen port {bound_port}"),
            );
        }

        Self::spawn_background_ticker(Arc::downgrade(&engine));
        Ok(engine)
    }

    pub fn subscribe(&self) -> broadcast::Receiver<()> {
        self.notify_tx.subscribe()
    }

    pub fn set_taskbar_callback(&self, cb: TaskbarCallback) {
        *self.taskbar_cb.write().unwrap_or_else(|e| e.into_inner()) = Some(cb);
    }

    pub fn log(&self, level: &str, msg: impl Into<String>) {
        self.log_with_source(level, "engine", msg);
    }

    fn log_with_source(&self, level: &str, source: &str, msg: impl Into<String>) {
        let id = self.next_log_id.fetch_add(1, Ordering::Relaxed);
        let entry = LogEntry {
            id,
            timestamp: Utc::now().timestamp(),
            level: level.to_string(),
            source: source.to_string(),
            message: msg.into(),
        };
        let mut logs = self.logs.write().unwrap_or_else(|e| e.into_inner());
        if logs.len() >= MAX_LOGS {
            logs.pop_front();
        }
        logs.push_back(entry);
    }

    pub fn clear_logs(&self) {
        self.logs.write().unwrap_or_else(|e| e.into_inner()).clear();
        let _ = self.notify_tx.send(());
    }

    pub fn inspect_torrent_bytes(bytes: &[u8]) -> anyhow::Result<TorrentInspectPreview> {
        let parsed = librqbit::torrent_from_bytes(bytes)
            .map_err(|e| anyhow::anyhow!("Failed to parse torrent metainfo: {e}"))?;
        let hash = parsed.info_hash.as_string().to_lowercase();
        let trackers: Vec<String> = parsed
            .iter_announce()
            .filter_map(|b| std::str::from_utf8(b.as_ref()).ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let comment = parsed
            .comment
            .as_ref()
            .and_then(|b| std::str::from_utf8(b.as_ref()).ok())
            .map(|s| s.to_string());
        let created_by = parsed
            .created_by
            .as_ref()
            .and_then(|b| std::str::from_utf8(b.as_ref()).ok())
            .map(|s| s.to_string());

        let validated = parsed
            .info
            .data
            .validate()
            .map_err(|e| anyhow::anyhow!("Invalid torrent info dictionary: {e}"))?;
        let name = validated
            .name()
            .map(|n| n.into_owned())
            .unwrap_or_else(|| hash.clone());
        let total_size_bytes = validated.lengths().total_length();
        let piece_length = validated.lengths().default_piece_length() as u64;
        let pieces_count = validated.lengths().total_pieces() as usize;
        let private = validated.info().private;

        let files = validated
            .iter_file_details()
            .enumerate()
            .map(|(index, fd)| {
                let rel = fd.filename.to_string();
                let fname = fd
                    .filename
                    .iter_components()
                    .last()
                    .map(|c| c.into_owned())
                    .unwrap_or_else(|| rel.clone());
                InspectFileEntry {
                    index,
                    name: fname,
                    relative_path: rel,
                    size_bytes: fd.len,
                }
            })
            .collect();

        Ok(TorrentInspectPreview {
            hash,
            name,
            total_size_bytes,
            piece_length,
            pieces_count,
            files,
            trackers,
            comment,
            created_by,
            private,
            source_uri: String::new(),
            source_path: None,
        })
    }

    pub async fn add_torrent_url(
        &self,
        url: &str,
        req: AddTorrentRequest,
    ) -> anyhow::Result<String> {
        let trimmed = url.trim();
        if trimmed.is_empty() {
            anyhow::bail!("Empty torrent URL");
        }
        // If a local file path was passed, load its bytes directly.
        let p = Path::new(trimmed);
        if p.exists() && p.is_file() {
            let bytes = std::fs::read(p)
                .with_context(|| format!("Failed to read torrent file {}", p.display()))?;
            let mut r = req;
            if r.urls.is_empty() {
                r.urls.push(trimmed.to_string());
            }
            return self.add_torrent_bytes_with_source(bytes, r, trimmed).await;
        }

        let (opts, save_path, merged_trackers, seq, flp) = self.prepare_add_options(&req)?;
        let resp = self
            .session
            .add_torrent(AddTorrent::from_url(trimmed), Some(opts))
            .await
            .with_context(|| format!("Failed to add torrent from URL {trimmed}"))?;
        let handle = resp
            .into_handle()
            .context("Torrent added in list-only mode unexpectedly")?;
        self.finalize_added_torrent(&handle, req, save_path, merged_trackers, seq, flp, trimmed)
    }

    pub async fn add_torrent_bytes(
        &self,
        bytes: Vec<u8>,
        req: AddTorrentRequest,
    ) -> anyhow::Result<String> {
        let src = req.urls.first().cloned().unwrap_or_default();
        self.add_torrent_bytes_with_source(bytes, req, &src).await
    }

    async fn add_torrent_bytes_with_source(
        &self,
        bytes: Vec<u8>,
        req: AddTorrentRequest,
        source_uri: &str,
    ) -> anyhow::Result<String> {
        let save_backup = self
            .settings
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .save_torrent_backup_copy;
        let backup_bytes = if save_backup { Some(bytes.clone()) } else { None };
        let (opts, save_path, merged_trackers, seq, flp) = self.prepare_add_options(&req)?;
        let resp = self
            .session
            .add_torrent(AddTorrent::from_bytes(bytes), Some(opts))
            .await
            .context("Failed to add torrent from bytes")?;
        let handle = resp
            .into_handle()
            .context("Torrent added in list-only mode unexpectedly")?;
        let hash = self.finalize_added_torrent(
            &handle,
            req,
            save_path,
            merged_trackers,
            seq,
            flp,
            source_uri,
        )?;
        if let Some(raw) = backup_bytes {
            let torrents_dir = storage::app_data_dir().join("torrents");
            if storage::ensure_dir_long_path(&torrents_dir).is_ok() {
                let dst = storage::to_long_path(&torrents_dir.join(format!("{hash}.torrent")));
                let _ = std::fs::write(dst, raw);
            }
        }
        Ok(hash)
    }

    fn prepare_add_options(
        &self,
        req: &AddTorrentRequest,
    ) -> anyhow::Result<(AddTorrentOptions, String, Vec<String>, bool, bool)> {
        let settings = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
        let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());

        let cat_path = req
            .category
            .as_deref()
            .and_then(|c| meta.categories.get(c))
            .map(|c| c.save_path.clone())
            .filter(|s| !s.trim().is_empty());

        let save_path = req
            .save_path
            .clone()
            .filter(|s| !s.trim().is_empty())
            .or(cat_path)
            .unwrap_or_else(|| {
                if settings.download_dir.trim().is_empty() {
                    storage::default_download_dir()
                        .to_string_lossy()
                        .to_string()
                } else {
                    settings.download_dir.clone()
                }
            });

        let _ = storage::ensure_dir_long_path(Path::new(&save_path));

        let mut trackers = Vec::new();
        for t in &req.extra_trackers {
            let s = t.trim();
            if !s.is_empty() && !trackers.iter().any(|x| x == s) {
                trackers.push(s.to_string());
            }
        }
        if settings.auto_boost_trackers {
            for t in &settings.extra_trackers {
                let s = t.trim();
                if !s.is_empty() && !trackers.iter().any(|x| x == s) {
                    trackers.push(s.to_string());
                }
            }
        }

        let paused = req.paused || !settings.auto_start_torrents;
        let sequential = req.sequential || settings.sequential_default;
        let first_last_piece = req.first_last_piece || settings.first_last_piece_default;

        let opts = AddTorrentOptions {
            paused,
            overwrite: true,
            output_folder: Some(save_path.clone()),
            only_files: req.only_files.clone(),
            trackers: if trackers.is_empty() {
                None
            } else {
                Some(trackers.clone())
            },
            peer_limit: Some(settings.max_peers_per_torrent),
            ..Default::default()
        };

        Ok((opts, save_path, trackers, sequential, first_last_piece))
    }

    fn finalize_added_torrent(
        &self,
        handle: &ManagedTorrentHandle,
        req: AddTorrentRequest,
        save_path: String,
        merged_trackers: Vec<String>,
        sequential: bool,
        first_last_piece: bool,
        source_uri: &str,
    ) -> anyhow::Result<String> {
        let hash = handle.info_hash().as_string().to_lowercase();
        let now = Utc::now().timestamp();
        let display_name = handle.name().unwrap_or_else(|| hash.clone());
        let has_custom_save_path = req
            .save_path
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty());
        let recorded_save_path = save_path.clone();

        {
            let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
            let clean_tags: Vec<String> = req
                .tags
                .into_iter()
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
                .collect();
            for t in &clean_tags {
                if !meta.tags.contains(t) {
                    meta.tags.push(t.clone());
                }
            }

            let entry = meta.torrents.entry(hash.clone()).or_insert_with(|| TorrentMeta {
                hash: hash.clone(),
                added_on: now,
                ..Default::default()
            });
            if entry.added_on == 0 {
                entry.added_on = now;
            }
            if let Some(rename) = req.rename.filter(|s| !s.trim().is_empty()) {
                entry.custom_name = Some(rename.trim().to_string());
            }
            if let Some(cat) = req.category {
                entry.category = cat.trim().to_string();
            }
            for t in clean_tags {
                if !entry.tags.contains(&t) {
                    entry.tags.push(t);
                }
            }
            entry.save_path = save_path;
            entry.sequential = sequential;
            entry.first_last_piece = first_last_piece;
            if !merged_trackers.is_empty() {
                entry.extra_trackers = merged_trackers;
            }
            if !source_uri.is_empty() {
                entry.source_uri = source_uri.to_string();
            }
            if let Some(only) = &req.only_files {
                let selected: HashSet<usize> = only.iter().copied().collect();
                let count = handle
                    .metadata
                    .load()
                    .as_ref()
                    .map(|m| m.file_infos.len())
                    .unwrap_or(0);
                for idx in 0..count {
                    entry
                        .file_priorities
                        .insert(idx, if selected.contains(&idx) { 1 } else { 0 });
                }
            }
            let _ = storage::save_meta_store(&meta);
        }

        if has_custom_save_path {
            self.record_recent_save_path(&recorded_save_path);
        }

        self.log("info", format!("Added torrent: {display_name} ({hash})"));
        let _ = self.notify_tx.send(());
        Ok(hash)
    }

    fn resolve_handles(&self, hashes: &[String]) -> Vec<(String, ManagedTorrentHandle)> {
        let wants_all = hashes.iter().any(|h| h.eq_ignore_ascii_case("all"));
        let wanted: HashSet<String> = hashes.iter().map(|h| h.trim().to_lowercase()).collect();

        collect_session_handles(&self.session)
            .into_iter()
            .filter_map(|handle| {
                let hash = handle.info_hash().as_string().to_lowercase();
                if wants_all || wanted.contains(&hash) {
                    Some((hash, handle))
                } else {
                    None
                }
            })
            .collect()
    }

    fn find_handle(&self, hash: &str) -> Option<(String, ManagedTorrentHandle)> {
        let target = hash.trim().to_lowercase();
        collect_session_handles(&self.session)
            .into_iter()
            .find_map(|handle| {
                let h = handle.info_hash().as_string().to_lowercase();
                if h == target {
                    Some((h, handle))
                } else {
                    None
                }
            })
    }

    pub async fn pause(&self, hashes: &[String]) -> anyhow::Result<()> {
        let targets = self.resolve_handles(hashes);
        for (hash, handle) in &targets {
            if let Err(err) = self.session.pause(handle).await {
                let msg = format!("{err:#}");
                if !msg.contains("already paused") {
                    self.log("warn", format!("Pause {hash}: {msg}"));
                }
            }
        }
        {
            let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
            for (hash, _) in &targets {
                if let Some(t) = meta.torrents.get_mut(hash) {
                    t.paused_by_queue = false;
                }
            }
            let _ = storage::save_meta_store(&meta);
        }
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub async fn resume(&self, hashes: &[String]) -> anyhow::Result<()> {
        let targets = self.resolve_handles(hashes);
        for (hash, handle) in &targets {
            if let Err(err) = self.session.unpause(handle).await {
                let msg = format!("{err:#}");
                if !msg.contains("already live") {
                    self.log("warn", format!("Resume {hash}: {msg}"));
                }
            }
        }
        {
            let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
            for (hash, _) in &targets {
                if let Some(t) = meta.torrents.get_mut(hash) {
                    t.paused_by_queue = false;
                }
            }
            let _ = storage::save_meta_store(&meta);
        }
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub async fn delete(&self, hashes: &[String], delete_files: bool) -> anyhow::Result<()> {
        let targets = self.resolve_handles(hashes);
        for (hash, handle) in &targets {
            let id_or_hash = TorrentIdOrHash::Id(handle.id());
            self.session
                .delete(id_or_hash, delete_files)
                .await
                .with_context(|| format!("Failed to delete torrent {hash}"))?;
        }
        {
            let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
            for (hash, _) in &targets {
                meta.torrents.remove(hash);
            }
            let _ = storage::save_meta_store(&meta);
        }
        if let Ok(mut notified) = self.notified_completed.lock() {
            for (hash, _) in &targets {
                notified.remove(hash);
            }
        }
        if let Ok(mut prev_fin) = self.prev_torrent_finished.lock() {
            for (hash, _) in &targets {
                prev_fin.remove(hash);
            }
        }
        self.log(
            "info",
            format!(
                "Deleted {} torrent(s) (delete_files={delete_files})",
                targets.len()
            ),
        );
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub async fn recheck(&self, hashes: &[String]) -> anyhow::Result<()> {
        let targets = self.resolve_handles(hashes);
        for (hash, handle) in targets {
            let was_paused = handle.is_paused();
            let only_files = handle.only_files();
            let output_folder = handle.output_folder().to_string_lossy().to_string();
            let torrent_bytes = handle
                .metadata
                .load()
                .as_ref()
                .map(|m| m.torrent_bytes.clone());

            let Some(bytes) = torrent_bytes else {
                self.log(
                    "warn",
                    format!("Cannot recheck {hash}: metadata is not resolved yet"),
                );
                continue;
            };

            let trackers: Vec<String> = handle
                .shared()
                .trackers
                .iter()
                .map(|u| u.to_string())
                .collect();

            self.session
                .delete(TorrentIdOrHash::Id(handle.id()), false)
                .await
                .with_context(|| format!("Failed to detach torrent {hash} for recheck"))?;

            let opts = AddTorrentOptions {
                paused: was_paused,
                overwrite: true,
                output_folder: Some(output_folder),
                only_files,
                trackers: if trackers.is_empty() {
                    None
                } else {
                    Some(trackers)
                },
                ..Default::default()
            };
            self.session
                .add_torrent(AddTorrent::from_bytes(bytes), Some(opts))
                .await
                .with_context(|| format!("Failed to re-add torrent {hash} for recheck"))?;
            self.log("info", format!("Rechecking torrent {hash}"));
        }
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub async fn reannounce(&self, hashes: &[String]) -> anyhow::Result<()> {
        let targets = self.resolve_handles(hashes);
        for (hash, handle) in targets {
            if !handle.is_paused() && handle.live().is_some() {
                if self.session.pause(&handle).await.is_ok() {
                    let _ = self.session.unpause(&handle).await;
                }
                self.log("info", format!("Reannounced trackers/DHT for {hash}"));
            }
        }
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub async fn set_file_priorities(
        &self,
        hash: &str,
        ids: &[usize],
        priority: u8,
    ) -> anyhow::Result<()> {
        let (norm_hash, handle) = self
            .find_handle(hash)
            .with_context(|| format!("Torrent {hash} not found"))?;
        let file_count = handle
            .metadata
            .load()
            .as_ref()
            .map(|m| m.file_infos.len())
            .context("Torrent metadata is not resolved yet")?;

        let selected: HashSet<usize> = {
            let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
            let entry = meta
                .torrents
                .entry(norm_hash.clone())
                .or_insert_with(|| TorrentMeta {
                    hash: norm_hash.clone(),
                    added_on: Utc::now().timestamp(),
                    ..Default::default()
                });
            for &id in ids {
                if id < file_count {
                    entry.file_priorities.insert(id, priority);
                }
            }
            let set = (0..file_count)
                .filter(|idx| entry.file_priorities.get(idx).copied().unwrap_or(1) > 0)
                .collect::<HashSet<usize>>();
            let _ = storage::save_meta_store(&meta);
            set
        };

        self.session
            .update_only_files(&handle, &selected)
            .await
            .with_context(|| format!("Failed to update file selection for {norm_hash}"))?;

        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub fn rename_torrent(&self, hash: &str, name: &str) -> anyhow::Result<()> {
        let (norm_hash, _) = self
            .find_handle(hash)
            .with_context(|| format!("Torrent {hash} not found"))?;
        let clean = name.trim();
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        let entry = meta
            .torrents
            .entry(norm_hash.clone())
            .or_insert_with(|| TorrentMeta {
                hash: norm_hash,
                added_on: Utc::now().timestamp(),
                ..Default::default()
            });
        entry.custom_name = if clean.is_empty() {
            None
        } else {
            Some(clean.to_string())
        };
        let _ = storage::save_meta_store(&meta);
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub fn rename_file(&self, hash: &str, old_path: &str, new_path: &str) -> anyhow::Result<()> {
        let (norm_hash, handle) = self
            .find_handle(hash)
            .with_context(|| format!("Torrent {hash} not found"))?;
        let base_dir = handle.output_folder().to_path_buf();
        let src = storage::to_long_path(&base_dir.join(old_path));
        let dst = storage::to_long_path(&base_dir.join(new_path));
        if src.exists() && src != dst {
            if let Some(parent) = dst.parent() {
                storage::ensure_dir_long_path(parent)?;
            }
            std::fs::rename(&src, &dst).with_context(|| {
                format!("Failed to rename file {} -> {}", src.display(), dst.display())
            })?;
        }
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        let entry = meta
            .torrents
            .entry(norm_hash.clone())
            .or_insert_with(|| TorrentMeta {
                hash: norm_hash,
                added_on: Utc::now().timestamp(),
                ..Default::default()
            });
        entry
            .renamed_files
            .insert(old_path.to_string(), new_path.to_string());
        let _ = storage::save_meta_store(&meta);
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub fn rename_folder(&self, hash: &str, old_path: &str, new_path: &str) -> anyhow::Result<()> {
        let (norm_hash, handle) = self
            .find_handle(hash)
            .with_context(|| format!("Torrent {hash} not found"))?;
        let base_dir = handle.output_folder().to_path_buf();
        let src = storage::to_long_path(&base_dir.join(old_path));
        let dst = storage::to_long_path(&base_dir.join(new_path));
        if src.exists() && src != dst {
            if let Some(parent) = dst.parent() {
                storage::ensure_dir_long_path(parent)?;
            }
            std::fs::rename(&src, &dst).with_context(|| {
                format!(
                    "Failed to rename folder {} -> {}",
                    src.display(),
                    dst.display()
                )
            })?;
        }

        let old_prefix = format!("{}/", old_path.trim_end_matches(['/', '\\']));
        let new_prefix = format!("{}/", new_path.trim_end_matches(['/', '\\']));
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        let entry = meta
            .torrents
            .entry(norm_hash.clone())
            .or_insert_with(|| TorrentMeta {
                hash: norm_hash,
                added_on: Utc::now().timestamp(),
                ..Default::default()
            });
        entry
            .renamed_files
            .insert(old_path.to_string(), new_path.to_string());
        if let Some(m) = handle.metadata.load().as_ref() {
            for fi in &m.file_infos {
                let rel = fi.relative_filename.to_string_lossy().replace('\\', "/");
                if let Some(rest) = rel.strip_prefix(&old_prefix) {
                    entry
                        .renamed_files
                        .insert(rel.clone(), format!("{new_prefix}{rest}"));
                }
            }
        }
        let _ = storage::save_meta_store(&meta);
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub fn set_location(&self, hashes: &[String], location: &str) -> anyhow::Result<()> {
        let target_dir = PathBuf::from(location.trim());
        if target_dir.as_os_str().is_empty() {
            anyhow::bail!("Target location cannot be empty");
        }
        storage::ensure_dir_long_path(&target_dir)?;

        let targets = self.resolve_handles(hashes);
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        for (hash, handle) in &targets {
            let old_dir = handle.output_folder().to_path_buf();
            if old_dir != target_dir {
                if let Some(m) = handle.metadata.load().as_ref() {
                    for fi in &m.file_infos {
                        let src = storage::to_long_path(&old_dir.join(&fi.relative_filename));
                        let dst = storage::to_long_path(&target_dir.join(&fi.relative_filename));
                        if src.exists() && !dst.exists() {
                            if let Some(parent) = dst.parent() {
                                let _ = storage::ensure_dir_long_path(parent);
                            }
                            if std::fs::rename(&src, &dst).is_err()
                                && std::fs::copy(&src, &dst).is_ok()
                            {
                                let _ = std::fs::remove_file(&src);
                            }
                        }
                    }
                }
            }
            let entry = meta
                .torrents
                .entry(hash.clone())
                .or_insert_with(|| TorrentMeta {
                    hash: hash.clone(),
                    added_on: Utc::now().timestamp(),
                    ..Default::default()
                });
            entry.save_path = target_dir.to_string_lossy().to_string();
        }
        let _ = storage::save_meta_store(&meta);
        self.log(
            "info",
            format!(
                "Updated location for {} torrent(s) to {}",
                targets.len(),
                target_dir.display()
            ),
        );
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub fn set_category(&self, hashes: &[String], category: &str) {
        let targets = self.resolve_handles(hashes);
        let cat = category.trim().to_string();
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        if !cat.is_empty() && !meta.categories.contains_key(&cat) {
            meta.categories.insert(
                cat.clone(),
                CategoryInfo {
                    name: cat.clone(),
                    save_path: String::new(),
                },
            );
        }
        for (hash, _) in targets {
            let entry = meta
                .torrents
                .entry(hash.clone())
                .or_insert_with(|| TorrentMeta {
                    hash,
                    added_on: Utc::now().timestamp(),
                    ..Default::default()
                });
            entry.category = cat.clone();
        }
        let _ = storage::save_meta_store(&meta);
        let _ = self.notify_tx.send(());
    }

    pub fn create_category(&self, name: &str, save_path: &str) {
        let clean = name.trim();
        if clean.is_empty() {
            return;
        }
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        meta.categories.insert(
            clean.to_string(),
            CategoryInfo {
                name: clean.to_string(),
                save_path: save_path.trim().to_string(),
            },
        );
        let _ = storage::save_meta_store(&meta);
        let _ = self.notify_tx.send(());
    }

    pub fn record_recent_save_path(&self, path: &str) {
        let clean = path.trim();
        if clean.is_empty() {
            return;
        }
        let updated = {
            let mut settings = self.settings.write().unwrap_or_else(|e| e.into_inner());
            settings
                .recent_save_paths
                .retain(|p| !p.eq_ignore_ascii_case(clean));
            settings.recent_save_paths.insert(0, clean.to_string());
            settings.recent_save_paths.truncate(6);
            settings.clone()
        };
        let _ = storage::save_settings(&updated);
        let _ = self.notify_tx.send(());
    }

    pub fn update_category(&self, old_name: &str, new_name: &str, save_path: &str) {
        let old_clean = old_name.trim();
        let new_clean = new_name.trim();
        if new_clean.is_empty() {
            return;
        }
        if old_clean.is_empty() {
            self.create_category(new_clean, save_path);
            return;
        }
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        if old_clean != new_clean {
            meta.categories.remove(old_clean);
            for t in meta.torrents.values_mut() {
                if t.category == old_clean {
                    t.category = new_clean.to_string();
                }
            }
        }
        meta.categories.insert(
            new_clean.to_string(),
            CategoryInfo {
                name: new_clean.to_string(),
                save_path: save_path.trim().to_string(),
            },
        );
        let _ = storage::save_meta_store(&meta);
        let _ = self.notify_tx.send(());
    }

    pub fn create_preset_categories(&self, presets: &[(String, String)]) {
        if presets.is_empty() {
            return;
        }
        let mut changed = false;
        {
            let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
            for (name, save_path) in presets {
                let clean = name.trim();
                if !clean.is_empty() && !meta.categories.contains_key(clean) {
                    meta.categories.insert(
                        clean.to_string(),
                        CategoryInfo {
                            name: clean.to_string(),
                            save_path: save_path.trim().to_string(),
                        },
                    );
                    changed = true;
                }
            }
            if changed {
                let _ = storage::save_meta_store(&meta);
            }
        }
        if changed {
            let _ = self.notify_tx.send(());
        }
    }

    pub fn delete_category(&self, name: &str) {
        let clean = name.trim();
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        meta.categories.remove(clean);
        for t in meta.torrents.values_mut() {
            if t.category == clean {
                t.category.clear();
            }
        }
        let _ = storage::save_meta_store(&meta);
        let _ = self.notify_tx.send(());
    }

    pub fn add_tags(&self, hashes: &[String], tags: &[String]) {
        let targets = self.resolve_handles(hashes);
        let clean_tags = normalize_tags(tags);
        if clean_tags.is_empty() {
            return;
        }
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        for t in &clean_tags {
            if !meta.tags.contains(t) {
                meta.tags.push(t.clone());
            }
        }
        for (hash, _) in targets {
            let entry = meta
                .torrents
                .entry(hash.clone())
                .or_insert_with(|| TorrentMeta {
                    hash,
                    added_on: Utc::now().timestamp(),
                    ..Default::default()
                });
            for t in &clean_tags {
                if !entry.tags.contains(t) {
                    entry.tags.push(t.clone());
                }
            }
        }
        let _ = storage::save_meta_store(&meta);
        let _ = self.notify_tx.send(());
    }

    pub fn remove_tags(&self, hashes: &[String], tags: &[String]) {
        let targets = self.resolve_handles(hashes);
        let remove_set: HashSet<String> = normalize_tags(tags).into_iter().collect();
        if remove_set.is_empty() {
            return;
        }
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        if targets.is_empty() && hashes.is_empty() {
            for t in meta.torrents.values_mut() {
                t.tags.retain(|x| !remove_set.contains(x));
            }
            meta.tags.retain(|x| !remove_set.contains(x));
        } else {
            for (hash, _) in targets {
                if let Some(entry) = meta.torrents.get_mut(&hash) {
                    entry.tags.retain(|x| !remove_set.contains(x));
                }
            }
        }
        let _ = storage::save_meta_store(&meta);
        let _ = self.notify_tx.send(());
    }

    pub fn create_tags(&self, tags: &[String]) {
        let clean_tags = normalize_tags(tags);
        if clean_tags.is_empty() {
            return;
        }
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        for t in clean_tags {
            if !meta.tags.contains(&t) {
                meta.tags.push(t);
            }
        }
        let _ = storage::save_meta_store(&meta);
        let _ = self.notify_tx.send(());
    }

    pub fn delete_tags(&self, tags: &[String]) {
        let remove_set: HashSet<String> = normalize_tags(tags).into_iter().collect();
        if remove_set.is_empty() {
            return;
        }
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        meta.tags.retain(|t| !remove_set.contains(t));
        for entry in meta.torrents.values_mut() {
            entry.tags.retain(|t| !remove_set.contains(t));
        }
        let _ = storage::save_meta_store(&meta);
        let _ = self.notify_tx.send(());
    }

    pub fn set_force_start(&self, hashes: &[String], value: bool) {
        let targets = self.resolve_handles(hashes);
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        for (hash, _) in targets {
            let entry = meta
                .torrents
                .entry(hash.clone())
                .or_insert_with(|| TorrentMeta {
                    hash,
                    added_on: Utc::now().timestamp(),
                    ..Default::default()
                });
            entry.force_start = value;
            if value {
                entry.paused_by_queue = false;
            }
        }
        let _ = storage::save_meta_store(&meta);
        let _ = self.notify_tx.send(());
    }

    pub fn set_sequential(&self, hashes: &[String], value: bool) {
        let targets = self.resolve_handles(hashes);
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        for (hash, _) in targets {
            let entry = meta
                .torrents
                .entry(hash.clone())
                .or_insert_with(|| TorrentMeta {
                    hash,
                    added_on: Utc::now().timestamp(),
                    ..Default::default()
                });
            entry.sequential = value;
        }
        let _ = storage::save_meta_store(&meta);
        let _ = self.notify_tx.send(());
    }

    pub fn set_first_last_piece(&self, hashes: &[String], value: bool) {
        let targets = self.resolve_handles(hashes);
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        for (hash, _) in targets {
            let entry = meta
                .torrents
                .entry(hash.clone())
                .or_insert_with(|| TorrentMeta {
                    hash,
                    added_on: Utc::now().timestamp(),
                    ..Default::default()
                });
            entry.first_last_piece = value;
        }
        let _ = storage::save_meta_store(&meta);
        let _ = self.notify_tx.send(());
    }

    pub fn queue_action(&self, hashes: &[String], action: &str) {
        let targets = self.resolve_handles(hashes);
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        let max_prio = meta
            .torrents
            .values()
            .map(|t| t.priority)
            .max()
            .unwrap_or(0);
        let min_prio = meta
            .torrents
            .values()
            .map(|t| t.priority)
            .min()
            .unwrap_or(0);

        for (hash, _) in targets {
            let entry = meta
                .torrents
                .entry(hash.clone())
                .or_insert_with(|| TorrentMeta {
                    hash,
                    added_on: Utc::now().timestamp(),
                    ..Default::default()
                });
            match action.trim().to_ascii_lowercase().as_str() {
                "top" | "topprio" => entry.priority = max_prio + 1,
                "bottom" | "bottomprio" => entry.priority = min_prio - 1,
                "up" | "increaseprio" => entry.priority += 1,
                "down" | "decreaseprio" => entry.priority -= 1,
                _ => {}
            }
        }
        let _ = storage::save_meta_store(&meta);
        let _ = self.notify_tx.send(());
    }

    pub fn add_trackers(&self, hash: &str, urls: &[String]) {
        let Some((norm_hash, _)) = self.find_handle(hash) else {
            return;
        };
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        let entry = meta
            .torrents
            .entry(norm_hash.clone())
            .or_insert_with(|| TorrentMeta {
                hash: norm_hash,
                added_on: Utc::now().timestamp(),
                ..Default::default()
            });
        for u in urls {
            let clean = u.trim().to_string();
            if !clean.is_empty() && !entry.extra_trackers.contains(&clean) {
                entry.extra_trackers.push(clean);
            }
        }
        let _ = storage::save_meta_store(&meta);
        let _ = self.notify_tx.send(());
    }

    pub fn boost_trackers(&self, hashes: &[String]) {
        let extra = self
            .settings
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .extra_trackers
            .clone();
        if extra.is_empty() {
            return;
        }
        let targets = self.resolve_handles(hashes);
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        for (hash, _) in &targets {
            let entry = meta
                .torrents
                .entry(hash.clone())
                .or_insert_with(|| TorrentMeta {
                    hash: hash.clone(),
                    added_on: Utc::now().timestamp(),
                    ..Default::default()
                });
            for t in &extra {
                let clean = t.trim().to_string();
                if !clean.is_empty() && !entry.extra_trackers.contains(&clean) {
                    entry.extra_trackers.push(clean);
                }
            }
        }
        let _ = storage::save_meta_store(&meta);
        self.log(
            "info",
            format!("Boosted public trackers for {} torrent(s)", targets.len()),
        );
        let _ = self.notify_tx.send(());
    }

    pub fn toggle_alt_speed(&self) -> bool {
        let (enabled, updated_settings) = {
            let mut settings = self.settings.write().unwrap_or_else(|e| e.into_inner());
            settings.alt_speed_enabled = !settings.alt_speed_enabled;
            let enabled = settings.alt_speed_enabled;
            let clone = settings.clone();
            (enabled, clone)
        };
        apply_session_ratelimits(&self.session, &updated_settings);
        let _ = storage::save_settings(&updated_settings);
        self.log(
            "info",
            if enabled {
                "Alternative speed limits enabled"
            } else {
                "Alternative speed limits disabled"
            },
        );
        let _ = self.notify_tx.send(());
        enabled
    }

    pub fn set_global_limits(&self, dl_bps: Option<u64>, up_bps: Option<u64>) {
        let updated_settings = {
            let mut settings = self.settings.write().unwrap_or_else(|e| e.into_inner());
            if let Some(dl) = dl_bps {
                settings.dl_limit_kib = (dl / 1024) as u32;
            }
            if let Some(up) = up_bps {
                settings.up_limit_kib = (up / 1024) as u32;
            }
            settings.clone()
        };
        apply_session_ratelimits(&self.session, &updated_settings);
        let _ = storage::save_settings(&updated_settings);
        let _ = self.notify_tx.send(());
    }

    pub fn set_torrent_limits(&self, hashes: &[String], dl_bps: Option<u64>, up_bps: Option<u64>) {
        let targets = self.resolve_handles(hashes);
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        for (hash, _) in targets {
            let entry = meta
                .torrents
                .entry(hash.clone())
                .or_insert_with(|| TorrentMeta {
                    hash,
                    added_on: Utc::now().timestamp(),
                    ..Default::default()
                });
            if let Some(dl) = dl_bps {
                entry.dl_limit_bps = dl;
            }
            if let Some(up) = up_bps {
                entry.up_limit_bps = up;
            }
        }
        let _ = storage::save_meta_store(&meta);
        let _ = self.notify_tx.send(());
    }

    pub fn update_settings(&self, mut new_settings: AppSettings) -> anyhow::Result<()> {
        let (prev_autostart, prev_minimized) = {
            let cur = self.settings.read().unwrap_or_else(|e| e.into_inner());
            if new_settings.web_password.is_empty() && new_settings.web_password_set {
                new_settings.web_password = cur.web_password.clone();
            }
            if new_settings.web_pin.is_empty() && new_settings.web_pin_set {
                new_settings.web_pin = cur.web_pin.clone();
            }
            new_settings.web_password_set = !new_settings.web_password.is_empty();
            new_settings.web_pin_set = !new_settings.web_pin.is_empty();
            (cur.start_with_windows, cur.start_minimized)
        };

        if !new_settings.download_dir.trim().is_empty() {
            let _ = storage::ensure_dir_long_path(Path::new(&new_settings.download_dir));
        }
        if new_settings.watch_enabled && !new_settings.watch_dir.trim().is_empty() {
            let _ = storage::ensure_dir_long_path(Path::new(&new_settings.watch_dir));
        }

        if new_settings.start_with_windows != prev_autostart
            || (new_settings.start_with_windows && new_settings.start_minimized != prev_minimized)
        {
            if let Err(err) = storage::set_autostart(
                new_settings.start_with_windows,
                new_settings.start_minimized,
            ) {
                self.log("warn", format!("Failed to update Windows autostart: {err:#}"));
            }
        }

        apply_session_ratelimits(&self.session, &new_settings);
        storage::save_settings(&new_settings).map_err(|e| anyhow::anyhow!(e))?;

        {
            let mut settings = self.settings.write().unwrap_or_else(|e| e.into_inner());
            *settings = new_settings.clone();
        }
        {
            let mut minerva = self.minerva_status.write().unwrap_or_else(|e| e.into_inner());
            minerva.url = new_settings.minerva_url;
        }
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub fn get_torrents_view(&self) -> Vec<TorrentView> {
        let settings = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
        let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
        let api = Api::new(self.session.clone(), None);

        let mut list: Vec<TorrentView> = collect_session_handles(&self.session)
            .into_iter()
            .map(|handle| build_torrent_view(handle.id(), &handle, &meta, &api))
            .collect();

        sort_torrents(&mut list, &settings.sort_by, settings.sort_desc);
        list
    }

    pub fn get_torrent_detail(&self, hash: &str) -> Option<TorrentDetailView> {
        let (norm_hash, handle) = self.find_handle(hash)?;
        let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
        let api = Api::new(self.session.clone(), None);
        let torrent = build_torrent_view(handle.id(), &handle, &meta, &api);
        let stats = handle.stats();
        let tmeta = meta.torrents.get(&norm_hash);
        let only_files = handle.only_files();

        let (files, comment, created_by, creation_date, private) =
            if let Some(m) = handle.metadata.load().as_ref() {
                let mut fviews = Vec::with_capacity(m.file_infos.len());
                for (idx, fi) in m.file_infos.iter().enumerate() {
                    let rel = fi.relative_filename.to_string_lossy().replace('\\', "/");
                    let display_rel = tmeta
                        .and_then(|tm| tm.renamed_files.get(&rel))
                        .cloned()
                        .unwrap_or_else(|| rel.clone());
                    let name = Path::new(&display_rel)
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| display_rel.clone());
                    let dl = stats.file_progress.get(idx).copied().unwrap_or(0);
                    let prog = if fi.len > 0 {
                        (dl as f64 / fi.len as f64).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    let included = only_files.as_ref().map(|o| o.contains(&idx)).unwrap_or(true);
                    let prio = tmeta
                        .and_then(|tm| tm.file_priorities.get(&idx).copied())
                        .unwrap_or(if included { 1 } else { 0 });

                    fviews.push(TorrentFileView {
                        index: idx,
                        name,
                        relative_path: display_rel,
                        size_bytes: fi.len,
                        downloaded_bytes: dl,
                        progress: prog,
                        priority: prio,
                        included: included && prio > 0,
                    });
                }

                let (comment, created_by, creation_date) =
                    if let Ok(parsed) = librqbit::torrent_from_bytes(&m.torrent_bytes) {
                        (
                            parsed
                                .comment
                                .as_ref()
                                .and_then(|b| std::str::from_utf8(b.as_ref()).ok())
                                .map(|s| s.to_string()),
                            parsed
                                .created_by
                                .as_ref()
                                .and_then(|b| std::str::from_utf8(b.as_ref()).ok())
                                .map(|s| s.to_string()),
                            parsed.creation_date.map(|d| d as i64),
                        )
                    } else {
                        (None, None, None)
                    };

                (
                    fviews,
                    comment,
                    created_by,
                    creation_date,
                    m.info.info().private,
                )
            } else {
                (Vec::new(), None, None, None, false)
            };

        let mut seen_trackers = HashSet::new();
        let mut trackers = Vec::new();
        for (tier, u) in handle.shared().trackers.iter().enumerate() {
            let s = u.to_string();
            if seen_trackers.insert(s.clone()) {
                trackers.push(TorrentTrackerView {
                    url: s,
                    tier,
                    status: if handle.is_paused() {
                        "disabled".to_string()
                    } else {
                        "working".to_string()
                    },
                    ..Default::default()
                });
            }
        }
        if let Some(tm) = tmeta {
            for u in &tm.extra_trackers {
                if seen_trackers.insert(u.clone()) {
                    trackers.push(TorrentTrackerView {
                        url: u.clone(),
                        tier: trackers.len(),
                        status: if handle.is_paused() {
                            "disabled".to_string()
                        } else {
                            "queued".to_string()
                        },
                        ..Default::default()
                    });
                }
            }
        }

        let peers = match api.api_peer_stats(TorrentIdOrHash::Id(handle.id()), PeerStatsFilter::default())
        {
            Ok(snapshot) => snapshot
                .peers
                .into_iter()
                .map(|(address, ps)| TorrentPeerView {
                    address,
                    client: ps.client_name.unwrap_or_default(),
                    country: String::new(),
                    flags: ps
                        .conn_kind
                        .map(|k| format!("{k:?}"))
                        .unwrap_or_default(),
                    progress: 0.0,
                    dl_speed_bps: 0,
                    up_speed_bps: 0,
                    downloaded_bytes: ps.counters.fetched_bytes,
                    uploaded_bytes: ps.counters.uploaded_bytes,
                    state: ps.state.to_string(),
                })
                .collect(),
            Err(_) => Vec::new(),
        };

        let piece_states = match api.api_dump_haves(TorrentIdOrHash::Id(handle.id())) {
            Ok((bf, total_pieces)) => {
                let len = total_pieces as usize;
                let bits: Vec<bool> = (0..len)
                    .map(|i| bf.get(i).map(|b| *b).unwrap_or(false))
                    .collect();
                compress_piece_map(&bits, PIECE_MAP_BINS)
            }
            Err(_) => Vec::new(),
        };

        Some(TorrentDetailView {
            torrent,
            files,
            trackers,
            peers,
            piece_states,
            comment,
            created_by,
            creation_date,
            private,
        })
    }

    pub fn get_piece_states(&self, hash: &str) -> Vec<u8> {
        let Some((_, handle)) = self.find_handle(hash) else {
            return Vec::new();
        };
        let api = Api::new(self.session.clone(), None);
        let Ok((bf, total_pieces)) = api.api_dump_haves(TorrentIdOrHash::Id(handle.id())) else {
            return Vec::new();
        };
        let len = total_pieces as usize;
        let mut states = Vec::with_capacity(len);
        for i in 0..len {
            let have = bf.get(i).map(|b| *b).unwrap_or(false);
            states.push(if have { 2 } else { 0 });
        }
        states
    }

    pub fn build_full_state(&self) -> FullAppState {
        let settings_raw = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
        let settings = settings_raw.redacted_for_ui();
        let torrents = self.get_torrents_view();
        let (categories, tags) = {
            let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
            let mut cats: Vec<CategoryInfo> = meta.categories.values().cloned().collect();
            cats.sort_by(|a, b| a.name.cmp(&b.name));
            (cats, meta.tags.clone())
        };
        let speed_history: Vec<SpeedSample> = self
            .speed_history
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .cloned()
            .collect();
        let logs: Vec<LogEntry> = self
            .logs
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .cloned()
            .collect();
        let minerva = self
            .minerva_status
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let update_info = self
            .update_info
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
            .unwrap_or_else(|| UpdateInfo {
                current_version: env!("CARGO_PKG_VERSION").to_string(),
                ..Default::default()
            });
        let system = self
            .cached_metrics
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();

        let snap = self.session.stats_snapshot();
        let total_dl_bps = snap.download_speed.as_bytes();
        let total_up_bps = snap.upload_speed.as_bytes();
        let session_downloaded_bytes = snap
            .counters
            .fetched_bytes
            .saturating_sub(self.session_dl_base.load(Ordering::Relaxed));
        let session_uploaded_bytes = snap
            .counters
            .uploaded_bytes
            .saturating_sub(self.session_ul_base.load(Ordering::Relaxed));

        let dht_nodes = self
            .session
            .get_dht()
            .map(|d| {
                let s = d.stats();
                (s.routing_table_size + s.routing_table_size_v6) as u64
            })
            .unwrap_or(0);

        let listen_port = self.active_listen_port.load(Ordering::Relaxed);
        let lan_ip = storage::get_lan_ip();
        let web_url = if settings.web_enabled {
            let host = lan_ip.as_deref().unwrap_or("127.0.0.1");
            Some(format!("http://{host}:{}", settings.web_port))
        } else {
            None
        };
        let web_qr_svg = web_url.as_deref().map(storage::generate_qr_svg);
        let app_icon_data_uri = format!("data:image/png;base64,{}", B64.encode(APP_ICON_PNG));

        FullAppState {
            version: env!("CARGO_PKG_VERSION").to_string(),
            settings,
            torrents,
            categories,
            tags,
            speed_history,
            total_dl_bps,
            total_up_bps,
            session_downloaded_bytes,
            session_uploaded_bytes,
            dht_nodes,
            listen_port,
            external_ip: None,
            lan_ip,
            web_url,
            web_qr_svg,
            magnet_associated: system.magnet_associated,
            torrent_associated: system.torrent_associated,
            minerva,
            update_info,
            system,
            logs,
            app_icon_data_uri,
            completed_event_seq: self.completed_event_seq.load(Ordering::Relaxed),
            last_completed_name: self
                .last_completed_name
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .clone(),
        }
    }

    pub async fn check_minerva_status(&self) -> MinervaStatus {
        let base_url = self
            .settings
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .minerva_url
            .trim()
            .trim_end_matches('/')
            .to_string();

        let mut status = MinervaStatus {
            url: base_url.clone(),
            last_sync: self
                .minerva_status
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .last_sync,
            ..Default::default()
        };

        if base_url.is_empty() {
            status.error = Some("Minerva URL is empty".to_string());
            *self.minerva_status.write().unwrap_or_else(|e| e.into_inner()) = status.clone();
            return status;
        }

        let endpoint = format!("{base_url}/api/health");
        match self.http_client.get(&endpoint).send().await {
            Ok(resp) => {
                if resp.status().is_success() {
                    if let Ok(val) = resp.json::<serde_json::Value>().await {
                        status.version = extract_minerva_version(&val)
                            .or_else(|| Some("STORM MINERVA".to_string()));
                        status.indexed_items = val
                            .get("indexed_items")
                            .or_else(|| val.get("indexedItems"))
                            .or_else(|| val.get("items"))
                            .and_then(|v| v.as_u64())
                            .unwrap_or(0);
                    } else {
                        status.version = Some("STORM MINERVA".to_string());
                    }

                    let torrent_status_url = format!("{base_url}/api/torrent/status");
                    match self.http_client.get(&torrent_status_url).send().await {
                        Ok(ts_resp) => {
                            if ts_resp.status().is_success() {
                                if let Ok(ts_val) = ts_resp.json::<serde_json::Value>().await {
                                    let (connected, err_msg) =
                                        evaluate_minerva_torrent_status(&ts_val);
                                    status.connected = connected;
                                    status.error = err_msg;
                                } else {
                                    status.connected = false;
                                    status.error = Some(
                                        "STORM MINERVA /api/torrent/status returned invalid JSON"
                                            .to_string(),
                                    );
                                }
                            } else {
                                status.connected = false;
                                status.error = Some(format!(
                                    "STORM MINERVA reachable, /api/torrent/status HTTP {}",
                                    ts_resp.status()
                                ));
                            }
                        }
                        Err(err) => {
                            status.connected = false;
                            status.error = Some(format!(
                                "STORM MINERVA reachable, /api/torrent/status error: {err}"
                            ));
                        }
                    }
                } else {
                    status.error = Some(format!("HTTP {}", resp.status()));
                }
            }
            Err(err) => {
                status.error = Some(format!("{err}"));
            }
        }

        *self.minerva_status.write().unwrap_or_else(|e| e.into_inner()) = status.clone();
        status
    }

    pub async fn sync_to_minerva(&self) -> anyhow::Result<MinervaStatus> {
        let settings = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
        let base_url = settings.minerva_url.trim().trim_end_matches('/').to_string();
        if base_url.is_empty() {
            anyhow::bail!("Minerva URL is empty");
        }

        let token_resp = self
            .http_client
            .get(format!("{base_url}/api/auth-tokens"))
            .header(reqwest::header::ORIGIN, &base_url)
            .header(reqwest::header::REFERER, format!("{base_url}/"))
            .send()
            .await
            .context("Failed to connect to Minerva /api/auth-tokens")?;

        if !token_resp.status().is_success() {
            let code = token_resp.status();
            let text = token_resp.text().await.unwrap_or_default();
            anyhow::bail!("Minerva /api/auth-tokens returned {code}: {text}");
        }

        let mut cookies = Vec::new();
        for hv in token_resp.headers().get_all(reqwest::header::SET_COOKIE) {
            if let Ok(s) = hv.to_str() {
                if let Some(pair) = s.split(';').next() {
                    let trimmed = pair.trim();
                    if !trimmed.is_empty() {
                        cookies.push(trimmed.to_string());
                    }
                }
            }
        }
        let token_json: serde_json::Value = token_resp
            .json()
            .await
            .unwrap_or_else(|_| serde_json::json!({}));
        let csrf_token = token_json
            .get("csrfToken")
            .or_else(|| token_json.get("csrf_token"))
            .or_else(|| token_json.get("token"))
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        if csrf_token.is_empty() {
            anyhow::bail!("Minerva /api/auth-tokens did not return csrfToken");
        }
        let token_version = extract_minerva_version(&token_json);

        let payload = serde_json::json!({
            "torrentClient": "storm_torrent",
            "stormTorrentHost": "127.0.0.1",
            "stormTorrentPort": settings.web_port,
            "stormTorrentUser": settings.web_username,
            "stormTorrentPass": settings.web_password,
            "stormTorrentUseHttps": false
        });

        let mut req = self
            .http_client
            .post(format!("{base_url}/api/config"))
            .header("X-STORM-CSRF", &csrf_token)
            .header(reqwest::header::ORIGIN, &base_url)
            .header(reqwest::header::REFERER, format!("{base_url}/"))
            .json(&payload);
        if !cookies.is_empty() {
            req = req.header(reqwest::header::COOKIE, cookies.join("; "));
        }

        let post_resp = req.send().await.context("Failed to POST Minerva /api/config")?;
        if !post_resp.status().is_success() {
            let code = post_resp.status();
            let text = post_resp.text().await.unwrap_or_default();
            anyhow::bail!("Minerva sync returned {code}: {text}");
        }

        let mut status = self.check_minerva_status().await;
        status.last_sync = Some(Utc::now().timestamp());
        if let Some(ver) = token_version {
            if status.version.as_deref().unwrap_or("STORM MINERVA") == "STORM MINERVA" {
                status.version = Some(ver);
            }
        } else if status.version.is_none() {
            status.version = Some("STORM MINERVA".to_string());
        }
        *self.minerva_status.write().unwrap_or_else(|e| e.into_inner()) = status.clone();
        if status.connected {
            self.log("info", format!("Synced Web Remote settings to Minerva ({base_url})"));
        } else {
            let reason = status
                .error
                .as_deref()
                .unwrap_or("STORM MINERVA reachable, waiting for sync");
            self.log(
                "warn",
                format!("Sent Web Remote settings to Minerva ({base_url}), status not connected: {reason}"),
            );
        }
        let _ = self.notify_tx.send(());
        Ok(status)
    }

    pub async fn check_updates(&self) -> Option<UpdateInfo> {
        let current_version = env!("CARGO_PKG_VERSION").to_string();
        let now = Utc::now().timestamp();
        let mut info = UpdateInfo {
            current_version: current_version.clone(),
            checked_at: Some(now),
            ..Default::default()
        };

        let storm_url = "https://stormgamesworld.ru/api/programs/releases?repo=STORM_TORRENT&latest=1";
        let mut resolved = false;

        if let Ok(resp) = self.http_client.get(storm_url).send().await {
            if resp.status().is_success() {
                if let Ok(val) = resp.json::<serde_json::Value>().await {
                    let candidate = val
                        .get("version")
                        .or_else(|| val.get("tag_name"))
                        .or_else(|| val.pointer("/release/version"))
                        .or_else(|| val.pointer("/release/tag_name"))
                        .and_then(|v| v.as_str())
                        .map(strip_version_prefix);
                    if let Some(ver) = candidate.filter(|s| !s.is_empty()) {
                        info.update_available = is_newer_version(&ver, &current_version);
                        info.latest_version = Some(ver);
                        info.release_url = val
                            .get("release_url")
                            .or_else(|| val.get("html_url"))
                            .or_else(|| val.get("url"))
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string());
                        info.download_url = val
                            .get("download_url")
                            .or_else(|| val.get("asset_url"))
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string());
                        info.notes = val
                            .get("notes")
                            .or_else(|| val.get("body"))
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string());
                        resolved = true;
                    }
                }
            }
        }

        if !resolved {
            let gh_url = "https://api.github.com/repos/ReiKatari/STORM_TORRENT/releases/latest";
            match self.http_client.get(gh_url).send().await {
                Ok(resp) if resp.status().is_success() => {
                    if let Ok(val) = resp.json::<serde_json::Value>().await {
                        if let Some(tag) = val.get("tag_name").and_then(|v| v.as_str()) {
                            let ver = strip_version_prefix(tag);
                            if !ver.is_empty() {
                                info.update_available = is_newer_version(&ver, &current_version);
                                info.latest_version = Some(ver);
                                info.release_url = val
                                    .get("html_url")
                                    .and_then(|v| v.as_str())
                                    .map(|s| s.to_string());
                                info.download_url = val
                                    .get("assets")
                                    .and_then(|a| a.as_array())
                                    .and_then(|arr| arr.first())
                                    .and_then(|item| item.get("browser_download_url"))
                                    .and_then(|v| v.as_str())
                                    .map(|s| s.to_string());
                                info.notes = val
                                    .get("body")
                                    .and_then(|v| v.as_str())
                                    .map(|s| s.to_string());
                                resolved = true;
                            }
                        }
                    }
                }
                Ok(resp) => {
                    info.error = Some(format!("Update check returned HTTP {}", resp.status()));
                }
                Err(err) => {
                    info.error = Some(format!("{err}"));
                }
            }
        }

        if resolved {
            info.error = None;
        }
        *self.update_info.write().unwrap_or_else(|e| e.into_inner()) = Some(info.clone());
        let _ = self.notify_tx.send(());
        Some(info)
    }

    pub async fn open_file_stream(
        &self,
        hash: &str,
        file_idx: usize,
    ) -> anyhow::Result<(
        impl tokio::io::AsyncRead + tokio::io::AsyncSeek + Unpin + Send + 'static,
        u64,
        String,
    )> {
        let (_, handle) = self
            .find_handle(hash)
            .with_context(|| format!("Torrent {hash} not found"))?;
        let file_name = handle
            .with_metadata(|m| {
                m.file_infos
                    .get(file_idx)
                    .and_then(|fi| fi.relative_filename.file_name())
                    .map(|n| n.to_string_lossy().to_string())
            })?
            .unwrap_or_else(|| format!("file_{file_idx}"));

        let api = Api::new(self.session.clone(), None);
        let stream = api
            .api_stream(TorrentIdOrHash::Id(handle.id()), file_idx)
            .await
            .map_err(|e| anyhow::anyhow!("Failed to open file stream: {e}"))?;
        let len = stream.len();
        Ok((stream, len, file_name))
    }

    fn spawn_background_ticker(weak: std::sync::Weak<Self>) {
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(1));
            let mut tick = 0u64;
            loop {
                interval.tick().await;
                let Some(engine) = weak.upgrade() else {
                    break;
                };
                tick = tick.wrapping_add(1);
                engine.on_ticker(tick).await;
            }
        });
    }

    async fn on_ticker(&self, tick: u64) {
        // 1. Speed history ring buffer (120 points)
        let snap = self.session.stats_snapshot();
        let dl_bps = snap.download_speed.as_bytes();
        let up_bps = snap.upload_speed.as_bytes();
        {
            let mut hist = self.speed_history.write().unwrap_or_else(|e| e.into_inner());
            if hist.len() >= MAX_SPEED_HISTORY {
                hist.pop_front();
            }
            hist.push_back(SpeedSample {
                timestamp: Utc::now().timestamp(),
                dl_bps,
                up_bps,
            });
        }

        // 2. Apply speed limits (including alt-speed and schedule)
        let settings = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
        apply_session_ratelimits(&self.session, &settings);

        // 3. Enforce seed ratio / seed time stop rules and queueing limits
        self.enforce_rules_and_queue(&settings).await;

        // 4. Scan watch_dir every 3s when enabled
        if tick % 3 == 0 && settings.watch_enabled && !settings.watch_dir.trim().is_empty() {
            self.scan_watch_dir(&settings).await;
        }

        // 5. Update process RAM & CPU (only current PID, every 2s) + system metrics
        if tick % 2 == 0 {
            let uptime = self.started_at.elapsed().as_secs();
            let dl_dir = resolve_download_dir(&settings);
            let dl_dir_str = dl_dir.to_string_lossy().to_string();
            if let Ok(mut sys) = self.sys.lock() {
                let metrics = collect_system_metrics(&mut sys, &dl_dir_str, uptime);
                *self.cached_metrics.write().unwrap_or_else(|e| e.into_inner()) = metrics;
            }
        }

        // 6. Taskbar progress callback + UI notification
        let cb = self.taskbar_cb.read().unwrap_or_else(|e| e.into_inner()).clone();
        if let Some(cb) = cb {
            let (done, total, state, tip) = self.compute_taskbar_progress(dl_bps, up_bps);
            cb(done, total, state, tip);
        }
        let _ = self.notify_tx.send(());
    }

    async fn enforce_rules_and_queue(&self, settings: &AppSettings) {
        struct TorrentRuleInfo {
            hash: String,
            handle: ManagedTorrentHandle,
            is_live: bool,
            is_paused: bool,
            finished: bool,
            ratio: f64,
            force_start: bool,
            paused_by_queue: bool,
            priority: i32,
            added_on: i64,
        }

        let mut items = Vec::new();
        let now = Utc::now().timestamp();
        let mut meta_dirty = false;
        let mut newly_completed: Vec<(String, String, String)> = Vec::new();

        {
            let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
            let mut prev_fin = self
                .prev_torrent_finished
                .lock()
                .unwrap_or_else(|e| e.into_inner());

            for handle in collect_session_handles(&self.session) {
                let hash = handle.info_hash().as_string().to_lowercase();
                let stats = handle.stats();
                let is_live = matches!(stats.state, TorrentStatsState::Live);
                let is_paused = handle.is_paused();
                let ratio = if stats.progress_bytes > 0 {
                    stats.uploaded_bytes as f64 / stats.progress_bytes as f64
                } else {
                    0.0
                };

                let entry = meta
                    .torrents
                    .entry(hash.clone())
                    .or_insert_with(|| TorrentMeta {
                        hash: hash.clone(),
                        added_on: now,
                        save_path: handle.output_folder().to_string_lossy().to_string(),
                        ..Default::default()
                    });

                let was_finished = prev_fin
                    .get(&hash)
                    .copied()
                    .unwrap_or(entry.completed_on > 0);
                prev_fin.insert(hash.clone(), stats.finished);

                if stats.finished && (!was_finished || entry.completed_on == 0) {
                    if entry.completed_on == 0 {
                        entry.completed_on = now;
                        meta_dirty = true;
                    }
                    let disp_name = entry
                        .custom_name
                        .clone()
                        .or_else(|| handle.name())
                        .unwrap_or_else(|| hash.clone());
                    let save_dir = if !entry.save_path.trim().is_empty() {
                        entry.save_path.clone()
                    } else {
                        handle.output_folder().to_string_lossy().to_string()
                    };
                    newly_completed.push((hash.clone(), disp_name, save_dir));
                }

                if stats.finished && is_live {
                    entry.seed_time_secs = entry.seed_time_secs.saturating_add(1);
                }

                items.push(TorrentRuleInfo {
                    hash,
                    handle,
                    is_live,
                    is_paused,
                    finished: stats.finished,
                    ratio,
                    force_start: entry.force_start,
                    paused_by_queue: entry.paused_by_queue,
                    priority: entry.priority,
                    added_on: entry.added_on,
                });
            }

            if !newly_completed.is_empty() {
                if let Ok(mut set) = self.notified_completed.lock() {
                    for (h, name, _) in &newly_completed {
                        if set.insert(h.clone()) {
                            self.completed_event_seq.fetch_add(1, Ordering::Relaxed);
                            *self
                                .last_completed_name
                                .write()
                                .unwrap_or_else(|e| e.into_inner()) = Some(name.clone());
                            self.log("info", format!("Completed: {name}"));
                        }
                    }
                }
            }
            if meta_dirty {
                let _ = storage::save_meta_store(&meta);
            }
        }

        let active_dl_count = items.iter().filter(|i| i.is_live && !i.finished).count();
        storage::set_prevent_sleep(settings.prevent_sleep_while_active && active_dl_count > 0);
        let prev_active = self
            .prev_active_dl_count
            .swap(active_dl_count as u64, Ordering::Relaxed);
        if prev_active > 0 && active_dl_count == 0 && !newly_completed.is_empty() {
            match settings.on_all_complete_action.trim().to_ascii_lowercase().as_str() {
                "open_folder" => {
                    let target_folder = newly_completed
                        .last()
                        .map(|(_, _, p)| p.as_str())
                        .filter(|p| !p.trim().is_empty())
                        .unwrap_or(settings.download_dir.as_str());
                    if !target_folder.trim().is_empty() {
                        let _ = open::that(target_folder);
                    }
                    self.log("info", "All downloads completed: opened target folder");
                }
                "sleep" => {
                    self.log("info", "All downloads completed: putting system to sleep");
                    if let Err(err) = storage::trigger_power_action("sleep") {
                        self.log("warn", format!("Failed to trigger sleep: {err:#}"));
                    }
                }
                "shutdown" => {
                    self.log(
                        "info",
                        "All downloads completed: scheduling system shutdown in 30s",
                    );
                    if let Err(err) = storage::trigger_power_action("shutdown") {
                        self.log("warn", format!("Failed to trigger shutdown: {err:#}"));
                    }
                }
                _ => {}
            }
        }

        // Seed ratio & seed time stop rules
        let mut to_pause_seed = Vec::new();
        for item in &items {
            if !item.finished || !item.is_live || item.force_start {
                continue;
            }
            let ratio_hit = settings.seed_ratio_limit_enabled
                && item.ratio >= settings.seed_ratio_limit;
            let seed_secs = {
                let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
                meta.torrents
                    .get(&item.hash)
                    .map(|t| t.seed_time_secs)
                    .unwrap_or(0)
            };
            let time_hit = settings.seed_time_limit_enabled
                && seed_secs >= settings.seed_time_limit_mins.saturating_mul(60);

            if ratio_hit || time_hit {
                to_pause_seed.push(item.hash.clone());
            }
        }
        if !to_pause_seed.is_empty() {
            let _ = self.pause(&to_pause_seed).await;
            self.log(
                "info",
                format!(
                    "Paused {} torrent(s) due to seed ratio/time limit",
                    to_pause_seed.len()
                ),
            );
        }

        // Queueing limits
        if !settings.queueing_enabled {
            return;
        }

        let mut active_dl: Vec<&TorrentRuleInfo> = items
            .iter()
            .filter(|i| i.is_live && !i.finished && !i.force_start)
            .collect();
        let mut active_ul: Vec<&TorrentRuleInfo> = items
            .iter()
            .filter(|i| i.is_live && i.finished && !i.force_start)
            .collect();

        active_dl.sort_by(|a, b| a.priority.cmp(&b.priority).then_with(|| b.added_on.cmp(&a.added_on)));
        active_ul.sort_by(|a, b| a.priority.cmp(&b.priority).then_with(|| b.added_on.cmp(&a.added_on)));

        let mut queue_pause_hashes = HashSet::new();
        if active_dl.len() > settings.max_active_downloads as usize {
            let excess = active_dl.len() - settings.max_active_downloads as usize;
            for item in active_dl.iter().take(excess) {
                queue_pause_hashes.insert(item.hash.clone());
            }
        }
        if active_ul.len() > settings.max_active_uploads as usize {
            let excess = active_ul.len() - settings.max_active_uploads as usize;
            for item in active_ul.iter().take(excess) {
                queue_pause_hashes.insert(item.hash.clone());
            }
        }

        let mut remaining_active: Vec<&TorrentRuleInfo> = items
            .iter()
            .filter(|i| i.is_live && !i.force_start && !queue_pause_hashes.contains(&i.hash))
            .collect();
        remaining_active
            .sort_by(|a, b| a.priority.cmp(&b.priority).then_with(|| b.added_on.cmp(&a.added_on)));
        if remaining_active.len() > settings.max_active_torrents as usize {
            let excess = remaining_active.len() - settings.max_active_torrents as usize;
            for item in remaining_active.iter().take(excess) {
                queue_pause_hashes.insert(item.hash.clone());
            }
        }

        for h in &queue_pause_hashes {
            if let Some(item) = items.iter().find(|i| &i.hash == h) {
                let _ = self.session.pause(&item.handle).await;
            }
        }
        if !queue_pause_hashes.is_empty() {
            let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
            for h in &queue_pause_hashes {
                if let Some(entry) = meta.torrents.get_mut(h) {
                    entry.paused_by_queue = true;
                }
            }
            let _ = storage::save_meta_store(&meta);
        }

        // Resume queued torrents if slots opened up
        let cur_dl = active_dl
            .iter()
            .filter(|i| !queue_pause_hashes.contains(&i.hash))
            .count();
        let cur_ul = active_ul
            .iter()
            .filter(|i| !queue_pause_hashes.contains(&i.hash))
            .count();
        let mut cur_total = cur_dl + cur_ul;
        let mut dl_slots = (settings.max_active_downloads as usize).saturating_sub(cur_dl);
        let mut ul_slots = (settings.max_active_uploads as usize).saturating_sub(cur_ul);

        let mut candidates: Vec<&TorrentRuleInfo> = items
            .iter()
            .filter(|i| i.is_paused && i.paused_by_queue && !queue_pause_hashes.contains(&i.hash))
            .collect();
        candidates
            .sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.added_on.cmp(&b.added_on)));

        let mut to_resume = Vec::new();
        for c in candidates {
            if cur_total >= settings.max_active_torrents as usize {
                break;
            }
            if !c.finished && dl_slots > 0 {
                dl_slots -= 1;
                cur_total += 1;
                to_resume.push(c);
            } else if c.finished && ul_slots > 0 {
                ul_slots -= 1;
                cur_total += 1;
                to_resume.push(c);
            }
        }

        for c in &to_resume {
            let _ = self.session.unpause(&c.handle).await;
        }
        if !to_resume.is_empty() {
            let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
            for c in &to_resume {
                if let Some(entry) = meta.torrents.get_mut(&c.hash) {
                    entry.paused_by_queue = false;
                }
            }
            let _ = storage::save_meta_store(&meta);
        }
    }

    async fn scan_watch_dir(&self, settings: &AppSettings) {
        let dir = PathBuf::from(settings.watch_dir.trim());
        if !dir.is_dir() {
            return;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let is_torrent = path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("torrent"));
            if !is_torrent {
                continue;
            }

            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            let req = AddTorrentRequest::default();
            match self.add_torrent_bytes(bytes, req).await {
                Ok(hash) => {
                    self.log(
                        "info",
                        format!("Watch folder added {} ({hash})", path.display()),
                    );
                    if settings.watch_delete_torrent {
                        let _ = std::fs::remove_file(&path);
                    } else {
                        let mut renamed = path.as_os_str().to_os_string();
                        renamed.push(".added");
                        let _ = std::fs::rename(&path, PathBuf::from(renamed));
                    }
                }
                Err(err) => {
                    self.log(
                        "warn",
                        format!("Watch folder failed to add {}: {err:#}", path.display()),
                    );
                }
            }
        }
    }

    fn compute_taskbar_progress(&self, dl_bps: u64, up_bps: u64) -> (u64, u64, u8, String) {
        let mut dl_done = 0u64;
        let mut dl_total = 0u64;
        let mut any_downloading = false;
        let mut any_checking = false;
        let mut any_error = false;
        let mut active_count = 0usize;

        for handle in collect_session_handles(&self.session) {
            let stats = handle.stats();
            match stats.state {
                TorrentStatsState::Error => any_error = true,
                TorrentStatsState::Initializing { paused } if !paused => any_checking = true,
                TorrentStatsState::Live if !stats.finished => {
                    any_downloading = true;
                    active_count += 1;
                    dl_done = dl_done.saturating_add(stats.progress_bytes);
                    dl_total = dl_total.saturating_add(stats.total_bytes);
                }
                TorrentStatsState::Live => {
                    active_count += 1;
                }
                _ => {}
            }
        }

        let state = if any_error {
            3 // Error
        } else if any_downloading && dl_total > 0 {
            1 // Normal
        } else if any_checking {
            4 // Indeterminate
        } else {
            0 // NoProgress
        };

        let tip = format!(
            "STORM TORRENT - {} active | DL {} | UL {}",
            active_count,
            format_speed(dl_bps),
            format_speed(up_bps)
        );
        (dl_done, dl_total, state, tip)
    }
}

fn collect_session_handles(session: &Session) -> Vec<ManagedTorrentHandle> {
    session.with_torrents(|iter| {
        let mut list = Vec::new();
        for (_, handle) in iter {
            list.push(handle.clone());
        }
        list
    })
}

fn resolve_download_dir(settings: &AppSettings) -> PathBuf {
    if settings.download_dir.trim().is_empty() {
        storage::default_download_dir()
    } else {
        PathBuf::from(settings.download_dir.trim())
    }
}

fn build_session_options(settings: &AppSettings, listen_port: u16) -> SessionOptions {
    let dht = if settings.enable_dht {
        Some(DhtSessionConfig {
            bootstrap_addrs: None,
            port: None,
            persistence: Some(DhtPersistenceConfig {
                dump_interval: None,
                config_filename: Some(storage::app_data_dir().join("dht.json")),
            }),
        })
    } else {
        None
    };

    let trackers: HashSet<Url> = settings
        .extra_trackers
        .iter()
        .filter_map(|s| Url::parse(s.trim()).ok())
        .collect();

    let ratelimits = compute_limits_config(settings);

    SessionOptions {
        fastresume: settings.fastresume,
        persistence: Some(SessionPersistenceConfig::Json {
            folder: Some(storage::app_data_dir().join("session")),
        }),
        dht,
        listen: Some(ListenerOptions {
            mode: if settings.enable_utp {
                ListenerMode::TcpAndUtp
            } else {
                ListenerMode::TcpOnly
            },
            listen_addr: SocketAddr::from(([0, 0, 0, 0], listen_port)),
            enable_upnp_port_forwarding: settings.enable_upnp,
            ipv4_only: settings.ipv4_only,
            ..Default::default()
        }),
        disable_local_service_discovery: !settings.enable_lsd,
        ipv4_only: settings.ipv4_only,
        peer_limit: Some(settings.max_peers_per_torrent),
        ratelimits,
        trackers,
        client_name_and_version: Some(format!("STORM TORRENT/{}", env!("CARGO_PKG_VERSION"))),
        ..Default::default()
    }
}

fn is_schedule_active(settings: &AppSettings) -> bool {
    if !settings.schedule_enabled {
        return false;
    }
    let now = Local::now();
    let day = now.weekday().num_days_from_monday() as u8;
    if !settings.schedule_days.is_empty() && !settings.schedule_days.contains(&day) {
        return false;
    }
    let cur_mins = now.hour() as u16 * 60 + now.minute() as u16;
    let from_mins = settings.schedule_from_hour as u16 * 60 + settings.schedule_from_min as u16;
    let to_mins = settings.schedule_to_hour as u16 * 60 + settings.schedule_to_min as u16;
    if from_mins <= to_mins {
        cur_mins >= from_mins && cur_mins < to_mins
    } else {
        cur_mins >= from_mins || cur_mins < to_mins
    }
}

fn kib_to_nonzero_bps(kib: u32) -> Option<NonZeroU32> {
    if kib == 0 {
        None
    } else {
        let bps = (kib as u64).saturating_mul(1024).min(u32::MAX as u64) as u32;
        NonZeroU32::new(bps)
    }
}

fn compute_limits_config(settings: &AppSettings) -> LimitsConfig {
    let use_alt = settings.alt_speed_enabled || is_schedule_active(settings);
    let dl_kib = if use_alt {
        settings.alt_dl_limit_kib
    } else {
        settings.dl_limit_kib
    };
    let up_kib = if use_alt {
        settings.alt_up_limit_kib
    } else {
        settings.up_limit_kib
    };

    let download_bps = kib_to_nonzero_bps(dl_kib);
    let upload_bps = if settings.disable_upload {
        NonZeroU32::new(1)
    } else {
        kib_to_nonzero_bps(up_kib)
    };

    LimitsConfig {
        download_bps,
        upload_bps,
    }
}

fn apply_session_ratelimits(session: &Session, settings: &AppSettings) {
    let cfg = compute_limits_config(settings);
    session.ratelimits.set_download_bps(cfg.download_bps);
    session.ratelimits.set_upload_bps(cfg.upload_bps);
}

fn build_torrent_view(
    id: usize,
    handle: &ManagedTorrentHandle,
    meta: &EngineMetaStore,
    api: &Api,
) -> TorrentView {
    let hash = handle.info_hash().as_string().to_lowercase();
    let stats = handle.stats();
    let tmeta = meta.torrents.get(&hash);

    let name = tmeta
        .and_then(|m| m.custom_name.clone())
        .filter(|s| !s.trim().is_empty())
        .or_else(|| handle.name())
        .unwrap_or_else(|| hash.clone());

    let (dl_speed_bps, up_speed_bps, seeds_connected, peers_connected, peers_total) =
        if let Some(live) = &stats.live {
            (
                live.download_speed.as_bytes(),
                live.upload_speed.as_bytes(),
                live.snapshot.peer_stats.live_seeders,
                live.snapshot.peer_stats.live,
                live.snapshot.peer_stats.seen,
            )
        } else {
            (0, 0, 0, 0, 0)
        };

    let has_metadata = handle.metadata.load().is_some();
    let state = match stats.state {
        TorrentStatsState::Error => "error",
        TorrentStatsState::Initializing { paused } => {
            if paused {
                "pausedDL"
            } else {
                "checking"
            }
        }
        TorrentStatsState::Paused => {
            if stats.finished {
                "pausedUP"
            } else if tmeta.is_some_and(|m| m.paused_by_queue) {
                "queuedDL"
            } else {
                "pausedDL"
            }
        }
        TorrentStatsState::Live => {
            if stats.finished {
                if up_speed_bps > 0 {
                    "uploading"
                } else {
                    "stalledUP"
                }
            } else if !has_metadata {
                "metaDL"
            } else if dl_speed_bps > 0 {
                "downloading"
            } else {
                "stalledDL"
            }
        }
    }
    .to_string();

    let size_bytes = stats.total_bytes;
    let downloaded_bytes = stats.progress_bytes;
    let uploaded_bytes = stats.uploaded_bytes;
    let progress = if size_bytes > 0 {
        (downloaded_bytes as f64 / size_bytes as f64).clamp(0.0, 1.0)
    } else if stats.finished {
        1.0
    } else {
        0.0
    };

    let eta_secs = if !stats.finished && dl_speed_bps > 0 && size_bytes > downloaded_bytes {
        Some((size_bytes - downloaded_bytes) / dl_speed_bps)
    } else {
        None
    };

    let ratio = if downloaded_bytes > 0 {
        uploaded_bytes as f64 / downloaded_bytes as f64
    } else {
        0.0
    };

    let (pieces_count, piece_length, file_count) = handle
        .metadata
        .load()
        .as_ref()
        .map(|m| {
            (
                m.info.lengths().total_pieces(),
                m.info.lengths().default_piece_length() as u64,
                m.file_infos.len(),
            )
        })
        .unwrap_or((0, 0, 0));

    let pieces_completed = if let Ok((bf, _)) = api.api_dump_haves(TorrentIdOrHash::Id(id)) {
        bf.count_ones() as u32
    } else if piece_length > 0 {
        (downloaded_bytes / piece_length) as u32
    } else {
        0
    };

    let save_path = tmeta
        .map(|m| m.save_path.clone())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| handle.output_folder().to_string_lossy().to_string());

    let encoded_dn: String = url::form_urlencoded::byte_serialize(name.as_bytes()).collect();
    let magnet_uri = format!("magnet:?xt=urn:btih:{hash}&dn={encoded_dn}");

    TorrentView {
        id,
        hash,
        name,
        state,
        progress,
        size_bytes,
        downloaded_bytes,
        uploaded_bytes,
        dl_speed_bps,
        up_speed_bps,
        eta_secs,
        ratio,
        seeds_connected,
        seeds_total: seeds_connected,
        peers_connected,
        peers_total,
        pieces_count,
        pieces_completed,
        piece_length,
        save_path,
        category: tmeta.map(|m| m.category.clone()).unwrap_or_default(),
        tags: tmeta.map(|m| m.tags.clone()).unwrap_or_default(),
        added_on: tmeta.map(|m| m.added_on).unwrap_or(0),
        completed_on: tmeta.map(|m| m.completed_on).unwrap_or(0),
        priority: tmeta.map(|m| m.priority).unwrap_or(0),
        force_start: tmeta.is_some_and(|m| m.force_start),
        sequential: tmeta.is_some_and(|m| m.sequential),
        first_last_piece: tmeta.is_some_and(|m| m.first_last_piece),
        dl_limit_bps: tmeta.map(|m| m.dl_limit_bps).unwrap_or(0),
        up_limit_bps: tmeta.map(|m| m.up_limit_bps).unwrap_or(0),
        seed_time_secs: tmeta.map(|m| m.seed_time_secs).unwrap_or(0),
        file_count,
        error: stats.error,
        paused_by_queue: tmeta.is_some_and(|m| m.paused_by_queue),
        source_uri: tmeta.map(|m| m.source_uri.clone()).unwrap_or_default(),
        magnet_uri,
    }
}

fn sort_torrents(list: &mut [TorrentView], sort_by: &str, desc: bool) {
    list.sort_by(|a, b| {
        let ord = match sort_by {
            "name" => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            "size" => a.size_bytes.cmp(&b.size_bytes),
            "progress" => a
                .progress
                .partial_cmp(&b.progress)
                .unwrap_or(std::cmp::Ordering::Equal),
            "dl_speed" => a.dl_speed_bps.cmp(&b.dl_speed_bps),
            "up_speed" => a.up_speed_bps.cmp(&b.up_speed_bps),
            "ratio" => a
                .ratio
                .partial_cmp(&b.ratio)
                .unwrap_or(std::cmp::Ordering::Equal),
            "state" => a.state.cmp(&b.state),
            "priority" => a.priority.cmp(&b.priority),
            _ => a.added_on.cmp(&b.added_on),
        };
        if desc {
            ord.reverse()
        } else {
            ord
        }
    });
}

fn compress_piece_map(bits: &[bool], bins: usize) -> Vec<u8> {
    let len = bits.len();
    if len == 0 || bins == 0 {
        return Vec::new();
    }
    if len <= bins {
        return bits
            .iter()
            .map(|&have| if have { 2 } else { 0 })
            .collect();
    }

    let mut out = Vec::with_capacity(bins);
    for b in 0..bins {
        let start = b * len / bins;
        let end = ((b + 1) * len / bins).max(start + 1).min(len);
        let mut have_count = 0usize;
        let total = end - start;
        for &have in &bits[start..end] {
            if have {
                have_count += 1;
            }
        }
        let state = if have_count == 0 {
            0
        } else if have_count == total {
            2
        } else {
            1
        };
        out.push(state);
    }
    out
}

fn collect_system_metrics(sys: &mut System, download_dir: &str, uptime_secs: u64) -> SystemMetrics {
    sys.refresh_memory();
    let mut cpu_percent = 0.0f32;
    let mut process_memory_bytes = 0u64;

    if let Ok(pid) = sysinfo::get_current_pid() {
        let pids: [Pid; 1] = [pid];
        sys.refresh_processes_specifics(
            ProcessesToUpdate::Some(&pids),
            false,
            ProcessRefreshKind::nothing().with_memory().with_cpu(),
        );
        if let Some(proc) = sys.process(pid) {
            cpu_percent = proc.cpu_usage();
            process_memory_bytes = proc.memory();
        }
    }

    let (disk_free_bytes, disk_total_bytes) = storage::disk_space_info(download_dir);
    let (magnet_associated, torrent_associated) = storage::check_file_associations();

    SystemMetrics {
        cpu_percent,
        memory_used_bytes: sys.used_memory(),
        memory_total_bytes: sys.total_memory(),
        disk_free_bytes,
        disk_total_bytes,
        process_memory_bytes,
        uptime_secs,
        long_paths_enabled: storage::is_long_paths_enabled(),
        firewall_rules_installed: storage::check_firewall_exclusions(),
        magnet_associated,
        torrent_associated,
    }
}

fn strip_version_prefix(raw: &str) -> String {
    raw.trim().trim_start_matches(['v', 'V']).to_string()
}

fn parse_semver(ver: &str) -> (u64, u64, u64) {
    let clean = strip_version_prefix(ver);
    let mut parts = clean
        .split(['.', '-', '+'])
        .filter_map(|p| p.parse::<u64>().ok());
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

fn is_newer_version(latest: &str, current: &str) -> bool {
    parse_semver(latest) > parse_semver(current)
}

fn format_speed(bps: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    let v = bps as f64;
    if v >= MIB {
        format!("{:.1} MiB/s", v / MIB)
    } else if v >= KIB {
        format!("{:.0} KiB/s", v / KIB)
    } else {
        format!("{bps} B/s")
    }
}

fn normalize_tags(tags: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for raw in tags {
        let trimmed = raw.trim();
        if !trimmed.is_empty() && !out.iter().any(|existing| existing == trimmed) {
            out.push(trimmed.to_string());
        }
    }
    out
}

fn extract_minerva_version(val: &serde_json::Value) -> Option<String> {
    val.get("version")
        .or_else(|| val.get("serverVersion"))
        .and_then(|v| v.as_str())
        .map(strip_version_prefix)
        .filter(|s| !s.is_empty())
}

fn evaluate_minerva_torrent_status(val: &serde_json::Value) -> (bool, Option<String>) {
    let connected = val
        .get("connected")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let client_type = val
        .get("clientType")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or("");
    let remote_error = val
        .get("error")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    if connected && client_type == "storm_torrent" {
        return (true, None);
    }

    if client_type != "storm_torrent" {
        if client_type.is_empty() {
            return (
                false,
                Some("STORM MINERVA reachable, waiting for sync".to_string()),
            );
        }
        return (
            false,
            Some(format!(
                "STORM MINERVA reachable, active client is {client_type} (connected={connected})"
            )),
        );
    }

    let msg = match remote_error {
        Some(err) => format!("STORM MINERVA reachable, waiting for sync ({err})"),
        None => "STORM MINERVA reachable, waiting for sync".to_string(),
    };
    (false, Some(msg))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_parsing_strips_v_and_compares() {
        assert_eq!(strip_version_prefix("v1.2.3"), "1.2.3");
        assert_eq!(strip_version_prefix("V2.0.1"), "2.0.1");
        assert!(is_newer_version("v1.0.1", "1.0.0"));
        assert!(is_newer_version("1.1.0", "1.0.9"));
        assert!(!is_newer_version("v1.0.0", "1.0.0"));
    }

    #[test]
    fn compress_piece_map_buckets_correctly() {
        let bits = vec![true, true, false, false, true, false];
        assert_eq!(compress_piece_map(&bits, 160), vec![2, 2, 0, 0, 2, 0]);
        assert_eq!(compress_piece_map(&bits, 3), vec![2, 0, 1]);
    }

    #[test]
    fn normalize_tags_trims_and_deduplicates() {
        let raw = vec![
            " verify ".to_string(),
            "".to_string(),
            "games".to_string(),
            "verify".to_string(),
        ];
        assert_eq!(normalize_tags(&raw), vec!["verify".to_string(), "games".to_string()]);
    }

    #[test]
    fn extract_minerva_version_handles_prefixed_and_missing() {
        let with_ver = serde_json::json!({ "version": "v1.2.3" });
        assert_eq!(extract_minerva_version(&with_ver).as_deref(), Some("1.2.3"));
        let with_srv = serde_json::json!({ "serverVersion": "1.1.9" });
        assert_eq!(extract_minerva_version(&with_srv).as_deref(), Some("1.1.9"));
        let no_ver = serde_json::json!({ "status": "ok", "service": "STORM MINERVA" });
        assert_eq!(extract_minerva_version(&no_ver), None);
    }

    #[test]
    fn evaluate_minerva_torrent_status_enforces_two_way_truth() {
        let ok = serde_json::json!({
            "connected": true,
            "clientType": "storm_torrent"
        });
        assert_eq!(evaluate_minerva_torrent_status(&ok), (true, None));

        let wrong_client = serde_json::json!({
            "connected": true,
            "clientType": "qbittorrent"
        });
        let (conn, err) = evaluate_minerva_torrent_status(&wrong_client);
        assert!(!conn);
        assert!(err.unwrap().contains("qbittorrent"));

        let disconnected = serde_json::json!({
            "connected": false,
            "clientType": "storm_torrent",
            "error": "auth failed"
        });
        let (conn2, err2) = evaluate_minerva_torrent_status(&disconnected);
        assert!(!conn2);
        let msg2 = err2.unwrap();
        assert!(msg2.contains("waiting for sync"));
        assert!(msg2.contains("auth failed"));

        let empty = serde_json::json!({});
        let (conn3, err3) = evaluate_minerva_torrent_status(&empty);
        assert!(!conn3);
        assert_eq!(
            err3.as_deref(),
            Some("STORM MINERVA reachable, waiting for sync")
        );
    }
}
