use std::collections::{HashMap, HashSet, VecDeque};
use std::net::SocketAddr;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock, Weak};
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
    AddTorrent, AddTorrentOptions, AddTorrentResponse, Api, DhtSessionConfig, ListenerMode,
    ListenerOptions, ManagedTorrent, Session, SessionOptions, SessionPersistenceConfig,
    TorrentStatsState,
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
const MAX_TORRENT_SPEED_HISTORY: usize = 90;
const MAX_LOGS: usize = 500;
const PIECE_MAP_BINS: usize = 160;
const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon_128.png");

#[derive(Debug, Clone, Copy)]
struct PeerSpeedSample {
    prev_dl: u64,
    prev_ul: u64,
    prev_at: Instant,
    dl_bps: u64,
    up_bps: u64,
}

struct AtomicFlagGuard {
    flag: Arc<AtomicBool>,
}

impl Drop for AtomicFlagGuard {
    fn drop(&mut self) {
        self.flag.store(false, Ordering::SeqCst);
    }
}

type ManagedTorrentHandle = Arc<ManagedTorrent>;
type TaskbarCallback = Arc<dyn Fn(u64, u64, u8, String) + Send + Sync>;

#[derive(Debug, Clone)]
pub struct PendingTorrent {
    pub hash: String,
    pub name: String,
    pub save_path: String,
    pub total_bytes: u64,
    pub files: Vec<InspectFileEntry>,
    pub trackers: Vec<String>,
    pub source_bytes: Option<Vec<u8>>,
    pub source_url: Option<String>,
    pub req: AddTorrentRequest,
    pub paused: bool,
    pub materializing: bool,
    pub error: Option<String>,
    pub piece_length: u64,
    pub pieces_count: usize,
    pub comment: Option<String>,
    pub created_by: Option<String>,
    pub creation_date: Option<i64>,
    pub private: bool,
    pub added_on: i64,
}

pub struct TorrentEngine {
    pub session: Arc<Session>,
    pub settings: RwLock<AppSettings>,
    pub meta: RwLock<EngineMetaStore>,
    pending_torrents: RwLock<HashMap<String, PendingTorrent>>,
    self_weak: OnceLock<Weak<Self>>,
    speed_history: RwLock<VecDeque<SpeedSample>>,
    torrent_speed_history: RwLock<HashMap<String, VecDeque<SpeedSample>>>,
    piece_map_cache: RwLock<HashMap<String, (Vec<u8>, String)>>,
    peer_prev_bytes: RwLock<HashMap<(String, String), PeerSpeedSample>>,
    torrent_uploaded_tracker: RwLock<HashMap<String, (u64, u64)>>,
    logs: RwLock<VecDeque<LogEntry>>,
    minerva_status: RwLock<MinervaStatus>,
    minerva_check_in_flight: Arc<AtomicBool>,
    minerva_health_ok: AtomicBool,
    minerva_last_auto_sync: Mutex<Option<Instant>>,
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
    local_http_client: reqwest::Client,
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
        let local_http_client = reqwest::Client::builder()
            .no_proxy()
            .connect_timeout(Duration::from_secs(3))
            .timeout(Duration::from_secs(6))
            .pool_max_idle_per_host(2)
            .user_agent(format!("STORM-TORRENT/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .unwrap_or_else(|_| http_client.clone());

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
            pending_torrents: RwLock::new(HashMap::new()),
            self_weak: OnceLock::new(),
            speed_history: RwLock::new(VecDeque::with_capacity(MAX_SPEED_HISTORY)),
            torrent_speed_history: RwLock::new(HashMap::new()),
            piece_map_cache: RwLock::new(HashMap::new()),
            peer_prev_bytes: RwLock::new(HashMap::new()),
            torrent_uploaded_tracker: RwLock::new(HashMap::new()),
            logs: RwLock::new(VecDeque::with_capacity(MAX_LOGS)),
            minerva_status: RwLock::new(minerva_initial),
            minerva_check_in_flight: Arc::new(AtomicBool::new(false)),
            minerva_health_ok: AtomicBool::new(false),
            minerva_last_auto_sync: Mutex::new(None),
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
            local_http_client,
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

        let _ = engine.self_weak.set(Arc::downgrade(&engine));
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
        let top_meta = parse_bencode_top_level(bytes);
        let hash = parsed.info_hash.as_string().to_lowercase();
        let trackers: Vec<String> = parsed
            .iter_announce()
            .filter_map(|b| std::str::from_utf8(b.as_ref()).ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let comment = top_meta.comment.or_else(|| {
            parsed
                .comment
                .as_ref()
                .and_then(|b| std::str::from_utf8(b.as_ref()).ok())
                .map(|s| s.to_string())
        });
        let created_by = top_meta.created_by.or_else(|| {
            parsed
                .created_by
                .as_ref()
                .and_then(|b| std::str::from_utf8(b.as_ref()).ok())
                .map(|s| s.to_string())
        });
        let creation_date = top_meta
            .creation_date
            .or_else(|| parsed.creation_date.map(|d| d as i64));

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
            creation_date,
            private,
            source_uri: String::new(),
            source_path: None,
        })
    }

    pub async fn inspect_magnet_url(&self, url: &str) -> anyhow::Result<TorrentInspectPreview> {
        let trimmed = url.trim();
        if trimmed.is_empty() {
            anyhow::bail!("Empty magnet URL");
        }
        let magnet_trackers = parse_magnet_info(trimmed)
            .map(|(_, _, tr)| tr)
            .unwrap_or_default();

        let opts = AddTorrentOptions {
            list_only: true,
            ..Default::default()
        };
        let resp = tokio::time::timeout(
            Duration::from_secs(35),
            self.session
                .add_torrent(AddTorrent::from_url(trimmed), Some(opts)),
        )
        .await
        .map_err(|_| anyhow::anyhow!("Timed out resolving magnet metadata (35s)"))?
        .with_context(|| format!("Failed to resolve magnet URL {trimmed}"))?;

        match resp {
            AddTorrentResponse::ListOnly(lo) => {
                let hash = lo.info_hash.as_string().to_lowercase();
                let name = lo
                    .info
                    .name()
                    .map(|n| n.into_owned())
                    .unwrap_or_else(|| hash.clone());
                let total_size_bytes = lo.info.lengths().total_length();
                let piece_length = lo.info.lengths().default_piece_length() as u64;
                let pieces_count = lo.info.lengths().total_pieces() as usize;
                let private = lo.info.info().private;
                let files = lo
                    .info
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
                    trackers: magnet_trackers,
                    comment: None,
                    created_by: None,
                    creation_date: None,
                    private,
                    source_uri: trimmed.to_string(),
                    source_path: None,
                })
            }
            AddTorrentResponse::AlreadyManaged(_, handle)
            | AddTorrentResponse::Added(_, handle) => {
                let hash = handle.info_hash().as_string().to_lowercase();
                let guard = handle.metadata.load();
                let m = guard
                    .as_ref()
                    .context("Torrent metadata is not resolved yet")?;
                let name = m
                    .info
                    .name()
                    .map(|n| n.into_owned())
                    .unwrap_or_else(|| hash.clone());
                let total_size_bytes = m.info.lengths().total_length();
                let piece_length = m.info.lengths().default_piece_length() as u64;
                let pieces_count = m.info.lengths().total_pieces() as usize;
                let private = m.info.info().private;
                let files = m
                    .info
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
                    trackers: magnet_trackers,
                    comment: None,
                    created_by: None,
                    creation_date: None,
                    private,
                    source_uri: trimmed.to_string(),
                    source_path: None,
                })
            }
        }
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

        if let Some((hash, dn, magnet_trackers)) = parse_magnet_info(trimmed) {
            if let Some((_, _)) = self.find_handle(&hash) {
                return Ok(hash);
            }

            let (save_path, merged_trackers, seq, flp, effective_paused, has_custom_save_path, resolved_category) =
                self.prepare_pending_meta_inputs(&req, &magnet_trackers);
            let now = Utc::now().timestamp();
            let display_name = dn.unwrap_or_else(|| hash.clone());
            let mut all_trackers = magnet_trackers;
            for t in &merged_trackers {
                if !all_trackers.iter().any(|x| x == t) {
                    all_trackers.push(t.clone());
                }
            }

            self.store_pending_meta(
                &hash,
                &req,
                &save_path,
                &resolved_category,
                &merged_trackers,
                seq,
                flp,
                trimmed,
                &[],
                now,
            );

            if has_custom_save_path {
                self.record_recent_save_path(&save_path);
            }

            let pending = PendingTorrent {
                hash: hash.clone(),
                name: display_name.clone(),
                save_path,
                total_bytes: 0,
                files: Vec::new(),
                trackers: all_trackers,
                source_bytes: None,
                source_url: Some(trimmed.to_string()),
                req,
                paused: effective_paused,
                materializing: !effective_paused,
                error: None,
                piece_length: 0,
                pieces_count: 0,
                comment: None,
                created_by: None,
                creation_date: None,
                private: false,
                added_on: now,
            };

            {
                let mut guard = self
                    .pending_torrents
                    .write()
                    .unwrap_or_else(|e| e.into_inner());
                guard.insert(hash.clone(), pending);
            }

            self.log(
                "info",
                format!("Queued magnet: {display_name} ({hash}, paused={effective_paused})"),
            );
            let _ = self.notify_tx.send(());

            if !effective_paused {
                self.spawn_materialize(hash.clone());
            }
            return Ok(hash);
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
        let preview = Self::inspect_torrent_bytes(&bytes)?;
        let hash = preview.hash.clone();

        let (
            save_path,
            merged_trackers,
            seq,
            flp,
            effective_paused,
            has_custom_save_path,
            resolved_category,
        ) = self.prepare_pending_meta_inputs(&req, &[]);

        let save_backup = self
            .settings
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .save_torrent_backup_copy;
        if save_backup {
            let hash_copy = hash.clone();
            let bytes_copy = bytes.clone();
            tokio::task::spawn_blocking(move || {
                let torrents_dir = storage::app_data_dir().join("torrents");
                if storage::ensure_dir_long_path(&torrents_dir).is_ok() {
                    let dst = storage::to_long_path(&torrents_dir.join(format!("{hash_copy}.torrent")));
                    let _ = std::fs::write(dst, bytes_copy);
                }
            });
        }

        let now = Utc::now().timestamp();
        self.store_pending_meta(
            &hash,
            &req,
            &save_path,
            &resolved_category,
            &merged_trackers,
            seq,
            flp,
            source_uri,
            &preview.files,
            now,
        );

        if has_custom_save_path {
            self.record_recent_save_path(&save_path);
        }

        // If already live in session, update selection/meta and return immediately.
        if let Some((_, handle)) = self.find_handle(&hash) {
            if !preview.files.is_empty()
                && (req.only_files.is_some() || !req.file_priorities.is_empty())
            {
                let selected: HashSet<usize> = {
                    let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
                    let file_prios = meta
                        .torrents
                        .get(&hash)
                        .map(|t| &t.file_priorities);
                    (0..preview.files.len())
                        .filter(|idx| {
                            file_prios
                                .and_then(|fp| fp.get(idx).copied())
                                .unwrap_or(1)
                                > 0
                        })
                        .collect()
                };
                let _ = self.session.update_only_files(&handle, &selected).await;
            }
            let _ = self.notify_tx.send(());
            return Ok(hash);
        }

        let mut all_trackers = preview.trackers;
        for t in &merged_trackers {
            if !all_trackers.iter().any(|x| x == t) {
                all_trackers.push(t.clone());
            }
        }

        let display_name = preview.name.clone();
        let pending = PendingTorrent {
            hash: hash.clone(),
            name: preview.name,
            save_path,
            total_bytes: preview.total_size_bytes,
            files: preview.files,
            trackers: all_trackers,
            source_bytes: Some(bytes),
            source_url: None,
            req,
            paused: effective_paused,
            materializing: !effective_paused,
            error: None,
            piece_length: preview.piece_length,
            pieces_count: preview.pieces_count,
            comment: preview.comment,
            created_by: preview.created_by,
            creation_date: preview.creation_date,
            private: preview.private,
            added_on: now,
        };

        {
            let mut guard = self
                .pending_torrents
                .write()
                .unwrap_or_else(|e| e.into_inner());
            guard.insert(hash.clone(), pending);
        }

        self.log(
            "info",
            format!("Added torrent: {display_name} ({hash}, paused={effective_paused})"),
        );
        let _ = self.notify_tx.send(());

        if !effective_paused {
            self.spawn_materialize(hash.clone());
        }

        Ok(hash)
    }

    fn spawn_materialize(&self, hash: String) {
        if let Some(engine) = self.self_weak.get().and_then(|w| w.upgrade()) {
            tokio::spawn(async move {
                engine.materialize_pending_torrent(hash).await;
            });
        }
    }

    async fn materialize_pending_torrent(&self, hash: String) {
        let pending = {
            let guard = self
                .pending_torrents
                .read()
                .unwrap_or_else(|e| e.into_inner());
            guard.get(&hash).cloned()
        };
        let Some(pending) = pending else {
            return;
        };

        if self.find_handle(&hash).is_some() {
            self.pending_torrents
                .write()
                .unwrap_or_else(|e| e.into_inner())
                .remove(&hash);
            let _ = self.notify_tx.send(());
            return;
        }

        let (
            save_path,
            temp_path,
            content_layout,
            stop_condition,
            only_files,
            merged_trackers,
            peer_limit,
        ) = {
            let settings = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
            let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
            let tmeta = meta.torrents.get(&hash);

            let save_path = tmeta
                .map(|m| m.save_path.clone())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| pending.save_path.clone());
            let temp_path = tmeta
                .and_then(|m| m.temp_path.clone())
                .or_else(|| pending.req.temp_path.clone())
                .filter(|s| !s.trim().is_empty());
            let content_layout = tmeta
                .and_then(|m| m.content_layout.clone())
                .or_else(|| pending.req.content_layout.clone());
            let stop_condition = tmeta
                .and_then(|m| m.stop_condition.clone())
                .or_else(|| pending.req.stop_condition.clone());

            let only_files = if !pending.files.is_empty() {
                let selected: Vec<usize> = (0..pending.files.len())
                    .filter(|idx| {
                        tmeta
                            .and_then(|tm| tm.file_priorities.get(idx).copied())
                            .unwrap_or(1)
                            > 0
                    })
                    .collect();
                Some(selected)
            } else {
                pending.req.only_files.clone()
            };

            let mut trackers = pending.trackers.clone();
            if let Some(tm) = tmeta {
                for t in &tm.extra_trackers {
                    let s = t.trim();
                    if !s.is_empty() && !trackers.iter().any(|x| x == s) {
                        trackers.push(s.to_string());
                    }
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

            (
                save_path,
                temp_path,
                content_layout,
                stop_condition,
                only_files,
                trackers,
                settings.max_peers_per_torrent,
            )
        };

        let effective_output_folder = resolve_effective_output_folder(
            &save_path,
            temp_path.as_deref(),
            content_layout.as_deref(),
            &pending.name,
            pending.files.len(),
        );
        let _ = storage::ensure_dir_long_path(Path::new(&effective_output_folder));

        let opts = AddTorrentOptions {
            paused: false,
            overwrite: true,
            output_folder: Some(effective_output_folder),
            only_files,
            trackers: if merged_trackers.is_empty() {
                None
            } else {
                Some(merged_trackers)
            },
            peer_limit: Some(peer_limit),
            ..Default::default()
        };

        let add_result = if let Some(bytes) = pending.source_bytes {
            self.session
                .add_torrent(AddTorrent::from_bytes(bytes), Some(opts))
                .await
        } else if let Some(url) = pending.source_url {
            self.session
                .add_torrent(AddTorrent::from_url(&url), Some(opts))
                .await
        } else {
            Err(anyhow::anyhow!("Missing torrent payload for {hash}"))
        };

        match add_result {
            Ok(resp) => {
                let handle = resp.into_handle();
                let removed = {
                    let mut guard = self
                        .pending_torrents
                        .write()
                        .unwrap_or_else(|e| e.into_inner());
                    guard.remove(&hash)
                };
                if let Some(handle) = handle {
                    let Some(removed_pending) = removed else {
                        // Deleted while materializing in background.
                        let _ = self
                            .session
                            .delete(TorrentIdOrHash::Id(handle.id()), false)
                            .await;
                        let _ = self.notify_tx.send(());
                        return;
                    };
                    let pause_on_metadata = removed_pending.source_url.is_some()
                        && stop_condition
                            .as_deref()
                            .is_some_and(|s| s.eq_ignore_ascii_case("MetadataReceived"));
                    if removed_pending.paused || pause_on_metadata {
                        let _ = self.session.pause(&handle).await;
                    }
                    if let Some(m) = handle.metadata.load().as_ref() {
                        if let Some(only) = &removed_pending.req.only_files {
                            let selected: HashSet<usize> = only.iter().copied().collect();
                            let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
                            if let Some(entry) = meta.torrents.get_mut(&hash) {
                                for idx in 0..m.file_infos.len() {
                                    entry
                                        .file_priorities
                                        .entry(idx)
                                        .or_insert(if selected.contains(&idx) { 1 } else { 0 });
                                }
                                let _ = storage::save_meta_store(&meta);
                            }
                        }
                    }
                }
            }
            Err(err) => {
                let err_msg = format!("{err:#}");
                self.log("warn", format!("Failed to start {hash}: {err_msg}"));
                let mut guard = self
                    .pending_torrents
                    .write()
                    .unwrap_or_else(|e| e.into_inner());
                if let Some(entry) = guard.get_mut(&hash) {
                    entry.materializing = false;
                    entry.paused = true;
                    entry.error = Some(err_msg);
                }
            }
        }
        let _ = self.notify_tx.send(());
    }

    fn prepare_pending_meta_inputs(
        &self,
        req: &AddTorrentRequest,
        extra_magnet_trackers: &[String],
    ) -> (String, Vec<String>, bool, bool, bool, bool, String) {
        let settings = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
        let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());

        let resolved_category = req
            .category
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| settings.default_category.trim().to_string());

        let cat_path = if resolved_category.is_empty() {
            None
        } else {
            meta.categories
                .get(&resolved_category)
                .map(|c| c.save_path.clone())
                .filter(|s| !s.trim().is_empty())
        };

        let has_custom_save_path = req
            .save_path
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty());

        let save_path = req
            .save_path
            .clone()
            .filter(|s| !s.trim().is_empty())
            .or(cat_path)
            .unwrap_or_else(|| {
                if settings.remember_last_save_path && !settings.last_save_path.trim().is_empty() {
                    settings.last_save_path.clone()
                } else if settings.download_dir.trim().is_empty() {
                    storage::default_download_dir()
                        .to_string_lossy()
                        .to_string()
                } else {
                    settings.download_dir.clone()
                }
            });

        let _ = storage::ensure_dir_long_path(Path::new(&save_path));

        let mut trackers = Vec::new();
        for t in extra_magnet_trackers {
            let s = t.trim();
            if !s.is_empty() && !trackers.iter().any(|x| x == s) {
                trackers.push(s.to_string());
            }
        }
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

        (
            save_path,
            trackers,
            sequential,
            first_last_piece,
            paused,
            has_custom_save_path,
            resolved_category,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn store_pending_meta(
        &self,
        hash: &str,
        req: &AddTorrentRequest,
        save_path: &str,
        resolved_category: &str,
        merged_trackers: &[String],
        sequential: bool,
        first_last_piece: bool,
        source_uri: &str,
        files: &[InspectFileEntry],
        now: i64,
    ) {
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        let max_prio = meta
            .torrents
            .values()
            .map(|t| t.priority)
            .max()
            .unwrap_or(0);

        let clean_tags: Vec<String> = req
            .tags
            .iter()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect();
        for t in &clean_tags {
            if !meta.tags.contains(t) {
                meta.tags.push(t.clone());
            }
        }

        let entry = meta
            .torrents
            .entry(hash.to_string())
            .or_insert_with(|| TorrentMeta {
                hash: hash.to_string(),
                added_on: now,
                ..Default::default()
            });
        if entry.added_on == 0 {
            entry.added_on = now;
        }
        if let Some(rename) = req.rename.as_deref().filter(|s| !s.trim().is_empty()) {
            entry.custom_name = Some(rename.trim().to_string());
        }
        if !resolved_category.is_empty() {
            entry.category = resolved_category.to_string();
        }
        for t in clean_tags {
            if !entry.tags.contains(&t) {
                entry.tags.push(t);
            }
        }
        entry.save_path = save_path.to_string();
        entry.sequential = sequential;
        entry.first_last_piece = first_last_piece;
        if req.add_to_top_of_queue {
            entry.priority = max_prio + 1;
        }
        if !merged_trackers.is_empty() {
            entry.extra_trackers = merged_trackers.to_vec();
        }
        if !source_uri.is_empty() {
            entry.source_uri = source_uri.to_string();
        }
        entry.content_layout = req.content_layout.clone();
        entry.stop_condition = req.stop_condition.clone();
        entry.temp_path = req.temp_path.clone();

        for (idx, new_rel) in &req.renamed_files {
            let trimmed_new = new_rel.trim();
            if trimmed_new.is_empty() {
                continue;
            }
            if let Some(f) = files.get(*idx) {
                let old_rel = f.relative_path.replace('\\', "/");
                entry
                    .renamed_files
                    .insert(old_rel, trimmed_new.replace('\\', "/"));
            }
        }

        if let Some(only) = &req.only_files {
            let selected: HashSet<usize> = only.iter().copied().collect();
            for idx in 0..files.len() {
                let prio = req
                    .file_priorities
                    .get(&idx)
                    .copied()
                    .unwrap_or(if selected.contains(&idx) { 1 } else { 0 });
                entry.file_priorities.insert(idx, prio);
            }
        } else if !req.file_priorities.is_empty() {
            for (&idx, &prio) in &req.file_priorities {
                if files.is_empty() || idx < files.len() {
                    entry.file_priorities.insert(idx, prio);
                }
            }
        }

        let _ = storage::save_meta_store(&meta);
    }

    fn prepare_add_options(
        &self,
        req: &AddTorrentRequest,
    ) -> anyhow::Result<(AddTorrentOptions, String, Vec<String>, bool, bool)> {
        let (save_path, trackers, sequential, first_last_piece, paused, _, _) =
            self.prepare_pending_meta_inputs(req, &[]);
        let settings = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
        let effective_out = resolve_effective_output_folder(
            &save_path,
            req.temp_path.as_deref(),
            req.content_layout.as_deref(),
            req.rename.as_deref().unwrap_or(""),
            0,
        );
        let _ = storage::ensure_dir_long_path(Path::new(&effective_out));

        let opts = AddTorrentOptions {
            paused,
            overwrite: true,
            output_folder: Some(effective_out),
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
            let max_prio = meta
                .torrents
                .values()
                .map(|t| t.priority)
                .max()
                .unwrap_or(0);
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
            if req.add_to_top_of_queue {
                entry.priority = max_prio + 1;
            }
            if !merged_trackers.is_empty() {
                entry.extra_trackers = merged_trackers;
            }
            if !source_uri.is_empty() {
                entry.source_uri = source_uri.to_string();
            }
            entry.content_layout = req.content_layout;
            entry.stop_condition = req.stop_condition;
            entry.temp_path = req.temp_path;
            if let Some(only) = &req.only_files {
                let selected: HashSet<usize> = only.iter().copied().collect();
                let count = handle
                    .metadata
                    .load()
                    .as_ref()
                    .map(|m| m.file_infos.len())
                    .unwrap_or(0);
                for idx in 0..count {
                    let prio = req
                        .file_priorities
                        .get(&idx)
                        .copied()
                        .unwrap_or(if selected.contains(&idx) { 1 } else { 0 });
                    entry.file_priorities.insert(idx, prio);
                }
            } else if !req.file_priorities.is_empty() {
                for (idx, prio) in req.file_priorities {
                    entry.file_priorities.insert(idx, prio);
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

    pub fn get_torrent_bytes(&self, info_hash: &str) -> Option<Vec<u8>> {
        let target = info_hash.trim().to_lowercase();
        if target.is_empty() {
            return None;
        }
        for (_, handle) in self.resolve_handles(&[target]) {
            if let Some(bytes) = handle
                .metadata
                .load()
                .as_ref()
                .map(|m| m.torrent_bytes.to_vec())
                .filter(|b| !b.is_empty())
            {
                return Some(bytes);
            }
        }
        None
    }

    fn resolve_pending_hashes(&self, hashes: &[String]) -> Vec<String> {
        let wants_all = hashes.iter().any(|h| h.eq_ignore_ascii_case("all"));
        let wanted: HashSet<String> = hashes.iter().map(|h| h.trim().to_lowercase()).collect();
        let guard = self
            .pending_torrents
            .read()
            .unwrap_or_else(|e| e.into_inner());
        guard
            .keys()
            .filter(|h| wants_all || wanted.contains(*h))
            .cloned()
            .collect()
    }

    fn resolve_all_known_hashes(&self, hashes: &[String]) -> Vec<String> {
        let mut out: Vec<String> = self
            .resolve_handles(hashes)
            .into_iter()
            .map(|(h, _)| h)
            .collect();
        for h in self.resolve_pending_hashes(hashes) {
            if !out.contains(&h) {
                out.push(h);
            }
        }
        out
    }

    fn has_pending_or_live(&self, hash: &str) -> Option<String> {
        if let Some((norm, _)) = self.find_handle(hash) {
            return Some(norm);
        }
        let target = hash.trim().to_lowercase();
        let guard = self
            .pending_torrents
            .read()
            .unwrap_or_else(|e| e.into_inner());
        if guard.contains_key(&target) {
            Some(target)
        } else {
            None
        }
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
        let pending_targets = self.resolve_pending_hashes(hashes);
        if !pending_targets.is_empty() {
            let mut guard = self
                .pending_torrents
                .write()
                .unwrap_or_else(|e| e.into_inner());
            for hash in &pending_targets {
                if let Some(p) = guard.get_mut(hash) {
                    p.paused = true;
                    p.materializing = false;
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
            for hash in &pending_targets {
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
        let pending_targets = self.resolve_pending_hashes(hashes);
        let mut to_materialize = Vec::new();
        if !pending_targets.is_empty() {
            let mut guard = self
                .pending_torrents
                .write()
                .unwrap_or_else(|e| e.into_inner());
            for hash in &pending_targets {
                if let Some(p) = guard.get_mut(hash) {
                    p.paused = false;
                    p.error = None;
                    if !p.materializing {
                        p.materializing = true;
                        to_materialize.push(hash.clone());
                    }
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
            for hash in &pending_targets {
                if let Some(t) = meta.torrents.get_mut(hash) {
                    t.paused_by_queue = false;
                }
            }
            let _ = storage::save_meta_store(&meta);
        }
        for hash in to_materialize {
            self.spawn_materialize(hash);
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
        let pending_targets = self.resolve_pending_hashes(hashes);
        if !pending_targets.is_empty() {
            let mut guard = self
                .pending_torrents
                .write()
                .unwrap_or_else(|e| e.into_inner());
            for hash in &pending_targets {
                guard.remove(hash);
            }
        }
        let total_deleted = targets.len() + pending_targets.len();
        {
            let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
            for (hash, _) in &targets {
                meta.torrents.remove(hash);
            }
            for hash in &pending_targets {
                meta.torrents.remove(hash);
            }
            let _ = storage::save_meta_store(&meta);
        }
        if let Ok(mut notified) = self.notified_completed.lock() {
            for (hash, _) in &targets {
                notified.remove(hash);
            }
            for hash in &pending_targets {
                notified.remove(hash);
            }
        }
        if let Ok(mut prev_fin) = self.prev_torrent_finished.lock() {
            for (hash, _) in &targets {
                prev_fin.remove(hash);
            }
            for hash in &pending_targets {
                prev_fin.remove(hash);
            }
        }
        {
            let mut removed_set = HashSet::new();
            for (hash, _) in &targets {
                removed_set.insert(hash.clone());
            }
            for hash in &pending_targets {
                removed_set.insert(hash.clone());
            }
            if !removed_set.is_empty() {
                if let Ok(mut hist) = self.torrent_speed_history.write() {
                    for h in &removed_set {
                        hist.remove(h);
                    }
                }
                if let Ok(mut pcache) = self.piece_map_cache.write() {
                    for h in &removed_set {
                        pcache.remove(h);
                    }
                }
                if let Ok(mut pbytes) = self.peer_prev_bytes.write() {
                    pbytes.retain(|(h, _), _| !removed_set.contains(h));
                }
                if let Ok(mut up) = self.torrent_uploaded_tracker.write() {
                    for h in &removed_set {
                        up.remove(h);
                    }
                }
            }
        }
        self.log(
            "info",
            format!(
                "Deleted {total_deleted} torrent(s) (delete_files={delete_files})"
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
        for hash in self.resolve_pending_hashes(hashes) {
            self.log("info", format!("Pending torrent {hash} has no local session handle yet"));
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
        if let Some((norm_hash, handle)) = self.find_handle(hash) {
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
            return Ok(());
        }

        let norm_hash = hash.trim().to_lowercase();
        let file_count = {
            let guard = self
                .pending_torrents
                .read()
                .unwrap_or_else(|e| e.into_inner());
            let p = guard
                .get(&norm_hash)
                .with_context(|| format!("Torrent {hash} not found"))?;
            if p.files.is_empty() {
                anyhow::bail!("Torrent metadata is not resolved yet");
            }
            p.files.len()
        };

        {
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
            let _ = storage::save_meta_store(&meta);
        }

        {
            let mut guard = self
                .pending_torrents
                .write()
                .unwrap_or_else(|e| e.into_inner());
            if let Some(p) = guard.get_mut(&norm_hash) {
                for &id in ids {
                    if id < file_count {
                        p.req.file_priorities.insert(id, priority);
                    }
                }
            }
        }

        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub fn rename_torrent(&self, hash: &str, name: &str) -> anyhow::Result<()> {
        let norm_hash = self
            .has_pending_or_live(hash)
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
        let (norm_hash, base_dir) = if let Some((h, handle)) = self.find_handle(hash) {
            (h, handle.output_folder().to_path_buf())
        } else {
            let norm = hash.trim().to_lowercase();
            let guard = self
                .pending_torrents
                .read()
                .unwrap_or_else(|e| e.into_inner());
            let p = guard
                .get(&norm)
                .with_context(|| format!("Torrent {hash} not found"))?;
            let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
            let dir = meta
                .torrents
                .get(&norm)
                .map(|m| m.save_path.clone())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| p.save_path.clone());
            (norm, PathBuf::from(dir))
        };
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
        let (norm_hash, base_dir, rel_files) = if let Some((h, handle)) = self.find_handle(hash) {
            let files: Vec<String> = handle
                .metadata
                .load()
                .as_ref()
                .map(|m| {
                    m.file_infos
                        .iter()
                        .map(|fi| fi.relative_filename.to_string_lossy().replace('\\', "/"))
                        .collect()
                })
                .unwrap_or_default();
            (h, handle.output_folder().to_path_buf(), files)
        } else {
            let norm = hash.trim().to_lowercase();
            let guard = self
                .pending_torrents
                .read()
                .unwrap_or_else(|e| e.into_inner());
            let p = guard
                .get(&norm)
                .with_context(|| format!("Torrent {hash} not found"))?;
            let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
            let dir = meta
                .torrents
                .get(&norm)
                .map(|m| m.save_path.clone())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| p.save_path.clone());
            let files: Vec<String> = p
                .files
                .iter()
                .map(|f| f.relative_path.replace('\\', "/"))
                .collect();
            (norm, PathBuf::from(dir), files)
        };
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
        for rel in rel_files {
            if let Some(rest) = rel.strip_prefix(&old_prefix) {
                entry
                    .renamed_files
                    .insert(rel.clone(), format!("{new_prefix}{rest}"));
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
        let pending_targets = self.resolve_pending_hashes(hashes);
        if !pending_targets.is_empty() {
            let loc_str = target_dir.to_string_lossy().to_string();
            let mut guard = self
                .pending_torrents
                .write()
                .unwrap_or_else(|e| e.into_inner());
            for hash in &pending_targets {
                if let Some(p) = guard.get_mut(hash) {
                    p.save_path = loc_str.clone();
                }
            }
        }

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
        for hash in &pending_targets {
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
                targets.len() + pending_targets.len(),
                target_dir.display()
            ),
        );
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub fn set_category(&self, hashes: &[String], category: &str) {
        let targets = self.resolve_all_known_hashes(hashes);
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
        for hash in targets {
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
            if settings.remember_last_save_path {
                settings.last_save_path = clean.to_string();
            }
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
        let targets = self.resolve_all_known_hashes(hashes);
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
        for hash in targets {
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
        let targets = self.resolve_all_known_hashes(hashes);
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
            for hash in targets {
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
        let targets = self.resolve_all_known_hashes(hashes);
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        for hash in targets {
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
        let targets = self.resolve_all_known_hashes(hashes);
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        for hash in targets {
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
        let targets = self.resolve_all_known_hashes(hashes);
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        for hash in targets {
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
        let targets = self.resolve_all_known_hashes(hashes);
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

        for hash in targets {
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
        let Some(norm_hash) = self.has_pending_or_live(hash) else {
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
        let targets = self.resolve_all_known_hashes(hashes);
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        for hash in &targets {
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
        let targets = self.resolve_all_known_hashes(hashes);
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        for hash in targets {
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

    fn http_for_url(&self, url: &str) -> &reqwest::Client {
        if is_local_or_lan_url(url) {
            &self.local_http_client
        } else {
            &self.http_client
        }
    }

    fn resolve_uploaded_bytes(&self, hash: &str, live_uploaded: u64, is_live: bool) -> u64 {
        let mut tracker = self
            .torrent_uploaded_tracker
            .write()
            .unwrap_or_else(|e| e.into_inner());
        let entry = tracker.entry(hash.to_string()).or_insert((0, 0));
        if is_live {
            if live_uploaded < entry.1 {
                entry.0 = entry.0.saturating_add(entry.1);
            }
            entry.1 = live_uploaded;
        } else if live_uploaded > entry.1 {
            entry.1 = live_uploaded;
        }
        entry.0.saturating_add(entry.1)
    }

    fn get_torrent_speed_history(&self, hash: &str, cur_dl: u64, cur_up: u64) -> Vec<SpeedSample> {
        let guard = self
            .torrent_speed_history
            .read()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(buf) = guard.get(hash) {
            if !buf.is_empty() {
                return buf.iter().cloned().collect();
            }
        }
        vec![SpeedSample {
            timestamp: Utc::now().timestamp(),
            dl_bps: cur_dl,
            up_bps: cur_up,
        }]
    }

    pub fn get_torrents_view(&self) -> Vec<TorrentView> {
        let settings = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
        let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
        let api = Api::new(self.session.clone(), None);

        let handles = collect_session_handles(&self.session);
        let mut live_hashes = HashSet::with_capacity(handles.len());
        let mut list: Vec<TorrentView> = handles
            .into_iter()
            .map(|handle| {
                let hash = handle.info_hash().as_string().to_lowercase();
                let stats = handle.stats();
                let live_up = stats
                    .uploaded_bytes
                    .max(stats.live.as_ref().map(|l| l.snapshot.uploaded_bytes).unwrap_or(0));
                let total_uploaded =
                    self.resolve_uploaded_bytes(&hash, live_up, stats.live.is_some());
                let tv = build_torrent_view(handle.id(), &handle, &meta, &api, total_uploaded);
                live_hashes.insert(tv.hash.clone());
                tv
            })
            .collect();

        {
            let pending = self
                .pending_torrents
                .read()
                .unwrap_or_else(|e| e.into_inner());
            for (idx, (hash, p)) in pending.iter().enumerate() {
                if !live_hashes.contains(hash) {
                    list.push(build_pending_torrent_view(1_000_000 + idx, p, &meta));
                }
            }
        }

        sort_torrents(&mut list, &settings.sort_by, settings.sort_desc);
        list
    }

    pub fn get_torrent_detail(&self, hash: &str) -> Option<TorrentDetailView> {
        self.get_torrent_detail_with_view(hash, None)
    }

    pub fn build_state_and_detail(
        &self,
        selected_hash: Option<&str>,
    ) -> (FullAppState, Option<TorrentDetailView>) {
        let state = self.build_full_state();
        let detail = selected_hash.and_then(|h| {
            let norm = h.trim().to_lowercase();
            if norm.is_empty() {
                return None;
            }
            let precomputed = state
                .torrents
                .iter()
                .find(|t| t.hash.eq_ignore_ascii_case(&norm))
                .cloned();
            self.get_torrent_detail_with_view(&norm, precomputed)
        });
        (state, detail)
    }

    fn get_torrent_detail_with_view(
        &self,
        hash: &str,
        precomputed_view: Option<TorrentView>,
    ) -> Option<TorrentDetailView> {
        let Some((norm_hash, handle)) = self.find_handle(hash) else {
            let norm = hash.trim().to_lowercase();
            let pending = self
                .pending_torrents
                .read()
                .unwrap_or_else(|e| e.into_inner());
            let p = pending.get(&norm)?;
            let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
            let tmeta = meta.torrents.get(&norm);
            let torrent = precomputed_view
                .unwrap_or_else(|| build_pending_torrent_view(1_000_000, p, &meta));

            let files: Vec<TorrentFileView> = p
                .files
                .iter()
                .map(|f| {
                    let rel = f.relative_path.replace('\\', "/");
                    let display_rel = tmeta
                        .and_then(|tm| tm.renamed_files.get(&rel))
                        .cloned()
                        .unwrap_or_else(|| rel.clone());
                    let name = Path::new(&display_rel)
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| f.name.clone());
                    let prio = tmeta
                        .and_then(|tm| tm.file_priorities.get(&f.index).copied())
                        .unwrap_or(1);
                    TorrentFileView {
                        index: f.index,
                        name,
                        relative_path: display_rel,
                        size_bytes: f.size_bytes,
                        downloaded_bytes: 0,
                        progress: 0.0,
                        priority: prio,
                        included: prio > 0,
                    }
                })
                .collect();

            let pending_status = if p.paused {
                "paused"
            } else if p.materializing {
                "updating"
            } else {
                "queued"
            };
            let mut seen_trackers = HashSet::new();
            let mut trackers = Vec::new();
            for (tier, u) in p.trackers.iter().enumerate() {
                if seen_trackers.insert(u.clone()) {
                    trackers.push(TorrentTrackerView {
                        url: u.clone(),
                        tier,
                        status: pending_status.to_string(),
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
                            status: if p.private {
                                "disabled".to_string()
                            } else {
                                pending_status.to_string()
                            },
                            ..Default::default()
                        });
                    }
                }
            }

            let is_checking = p.materializing && p.source_url.is_none();
            let (piece_states, piece_map_mode) = if torrent.size_bytes > 0 {
                (
                    vec![0u8; PIECE_MAP_BINS],
                    if is_checking { "checking" } else { "estimated" }.to_string(),
                )
            } else {
                (Vec::new(), "estimated".to_string())
            };
            let speed_history = self.get_torrent_speed_history(&norm, 0, 0);

            return Some(TorrentDetailView {
                torrent,
                files,
                trackers,
                peers: Vec::new(),
                piece_states,
                piece_map_mode,
                speed_history,
                comment: p.comment.clone(),
                created_by: p.created_by.clone(),
                creation_date: p.creation_date,
                private: p.private,
            });
        };

        let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
        let api = Api::new(self.session.clone(), None);
        let stats = handle.stats();
        let torrent = if let Some(view) = precomputed_view {
            view
        } else {
            let live_up = stats
                .uploaded_bytes
                .max(stats.live.as_ref().map(|l| l.snapshot.uploaded_bytes).unwrap_or(0));
            let total_uploaded =
                self.resolve_uploaded_bytes(&norm_hash, live_up, stats.live.is_some());
            build_torrent_view(handle.id(), &handle, &meta, &api, total_uploaded)
        };
        let tmeta = meta.torrents.get(&norm_hash);
        let only_files = handle.only_files();

        let (files, comment, created_by, creation_date, private, total_torrent_pieces) =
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
                    let dl = stats.file_progress.get(idx).copied().unwrap_or(0).min(fi.len);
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

                let top_meta = parse_bencode_top_level(&m.torrent_bytes);
                let (comment, created_by, creation_date) =
                    if let Ok(parsed) = librqbit::torrent_from_bytes(&m.torrent_bytes) {
                        (
                            top_meta.comment.or_else(|| {
                                parsed
                                    .comment
                                    .as_ref()
                                    .and_then(|b| std::str::from_utf8(b.as_ref()).ok())
                                    .map(|s| s.to_string())
                            }),
                            top_meta.created_by.or_else(|| {
                                parsed
                                    .created_by
                                    .as_ref()
                                    .and_then(|b| std::str::from_utf8(b.as_ref()).ok())
                                    .map(|s| s.to_string())
                            }),
                            top_meta
                                .creation_date
                                .or_else(|| parsed.creation_date.map(|d| d as i64)),
                        )
                    } else {
                        (top_meta.comment, top_meta.created_by, top_meta.creation_date)
                    };

                (
                    fviews,
                    comment,
                    created_by,
                    creation_date,
                    m.info.info().private,
                    m.info.lengths().total_pieces(),
                )
            } else {
                (Vec::new(), None, None, None, false, 0)
            };

        let enable_dht = self
            .settings
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .enable_dht;
        let dht_nodes = self
            .session
            .get_dht()
            .map(|d| {
                let s = d.stats();
                (s.routing_table_size + s.routing_table_size_v6) as u64
            })
            .unwrap_or(0);
        let is_paused = handle.is_paused()
            || matches!(
                stats.state,
                TorrentStatsState::Paused | TorrentStatsState::Initializing { paused: true }
            );
        let is_checking = matches!(stats.state, TorrentStatsState::Initializing { paused: false });
        let is_error = matches!(stats.state, TorrentStatsState::Error);
        let is_live = matches!(stats.state, TorrentStatsState::Live);
        let has_live_peers = torrent.peers_connected > 0 || torrent.peers_total > 0;
        let leeches_connected = torrent
            .peers_connected
            .saturating_sub(torrent.seeds_connected);
        let tracker_peer_count = torrent.peers_total.max(torrent.peers_connected);

        let mut seen_trackers = HashSet::new();
        let mut trackers = Vec::new();

        // Virtual DHT status row
        let (dht_status, dht_msg, dht_peers, dht_seeds, dht_leeches) = if private {
            ("disabled", "Private torrent".to_string(), 0, 0, 0)
        } else if !enable_dht {
            ("disabled", "Disabled".to_string(), 0, 0, 0)
        } else if is_paused {
            ("paused", String::new(), 0, 0, 0)
        } else if is_error {
            ("error", stats.error.clone().unwrap_or_default(), 0, 0, 0)
        } else if is_live && (dht_nodes > 0 || has_live_peers || stats.finished) {
            (
                "working",
                format!("{dht_nodes} nodes"),
                tracker_peer_count,
                torrent.seeds_connected,
                leeches_connected,
            )
        } else {
            ("updating", String::new(), 0, 0, 0)
        };
        trackers.push(TorrentTrackerView {
            url: "[DHT]".to_string(),
            tier: 0,
            status: dht_status.to_string(),
            peers: dht_peers,
            seeds: dht_seeds,
            leeches: dht_leeches,
            last_announce: None,
            next_announce: None,
            error: if is_error { stats.error.clone() } else { None },
            message: dht_msg,
        });

        let (shared_status, shared_msg, shared_peers, shared_seeds, shared_leeches) = if is_paused {
            ("paused", String::new(), 0, 0, 0)
        } else if is_error {
            ("error", stats.error.clone().unwrap_or_default(), 0, 0, 0)
        } else if is_checking {
            ("updating", String::new(), 0, 0, 0)
        } else if is_live && (has_live_peers || stats.finished) {
            (
                "working",
                String::new(),
                tracker_peer_count,
                torrent.seeds_connected,
                leeches_connected,
            )
        } else {
            ("updating", String::new(), 0, 0, 0)
        };

        for (idx, u) in handle.shared().trackers.iter().enumerate() {
            let s = u.to_string();
            if seen_trackers.insert(s.clone()) {
                trackers.push(TorrentTrackerView {
                    url: s,
                    tier: idx + 1,
                    status: shared_status.to_string(),
                    peers: shared_peers,
                    seeds: shared_seeds,
                    leeches: shared_leeches,
                    last_announce: None,
                    next_announce: None,
                    error: if is_error { stats.error.clone() } else { None },
                    message: shared_msg.clone(),
                });
            }
        }
        if let Some(tm) = tmeta {
            for u in &tm.extra_trackers {
                if seen_trackers.insert(u.clone()) {
                    let st = if private {
                        "disabled"
                    } else if is_paused {
                        "paused"
                    } else if is_live && has_live_peers {
                        "working"
                    } else {
                        "updating"
                    };
                    trackers.push(TorrentTrackerView {
                        url: u.clone(),
                        tier: trackers.len(),
                        status: st.to_string(),
                        peers: if st == "working" { tracker_peer_count } else { 0 },
                        seeds: if st == "working" { torrent.seeds_connected } else { 0 },
                        leeches: if st == "working" { leeches_connected } else { 0 },
                        last_announce: None,
                        next_announce: None,
                        error: None,
                        message: if private {
                            "Private torrent".to_string()
                        } else {
                            String::new()
                        },
                    });
                }
            }
        }

        // Live peers with delta-computed DL/UL speeds
        let peers = {
            let raw_snapshot = match api
                .api_peer_stats(TorrentIdOrHash::Id(handle.id()), PeerStatsFilter::default())
            {
                Ok(snap) if !snap.peers.is_empty() || is_paused => Some(snap),
                _ if !is_paused => {
                    let all_filter = serde_json::from_str::<PeerStatsFilter>(r#"{"state":"all"}"#)
                        .unwrap_or_default();
                    api.api_peer_stats(TorrentIdOrHash::Id(handle.id()), all_filter)
                        .ok()
                }
                _ => None,
            };

            if let Some(snapshot) = raw_snapshot {
                let now = Instant::now();
                let mut prev_map = self
                    .peer_prev_bytes
                    .write()
                    .unwrap_or_else(|e| e.into_inner());
                let mut out: Vec<TorrentPeerView> = snapshot
                    .peers
                    .into_iter()
                    .filter(|(_, ps)| {
                        matches!(ps.state, "live" | "connecting" | "queued")
                            || ps.counters.fetched_bytes > 0
                            || ps.counters.uploaded_bytes > 0
                    })
                    .map(|(address, ps)| {
                        let cur_dl = ps.counters.fetched_bytes;
                        let cur_ul = ps.counters.uploaded_bytes;
                        let key = (norm_hash.clone(), address.clone());
                        let (dl_speed_bps, up_speed_bps) = if ps.state != "live" {
                            prev_map.remove(&key);
                            (0u64, 0u64)
                        } else if let Some(prev) = prev_map.get_mut(&key) {
                            let dt = now.duration_since(prev.prev_at).as_secs_f64();
                            if dt >= 0.4 {
                                let d_dl = cur_dl.saturating_sub(prev.prev_dl);
                                let d_ul = cur_ul.saturating_sub(prev.prev_ul);
                                let dl_s = (d_dl as f64 / dt).round() as u64;
                                let ul_s = (d_ul as f64 / dt).round() as u64;
                                prev.prev_dl = cur_dl;
                                prev.prev_ul = cur_ul;
                                prev.prev_at = now;
                                prev.dl_bps = dl_s;
                                prev.up_bps = ul_s;
                                (dl_s, ul_s)
                            } else {
                                (prev.dl_bps, prev.up_bps)
                            }
                        } else {
                            prev_map.insert(
                                key,
                                PeerSpeedSample {
                                    prev_dl: cur_dl,
                                    prev_ul: cur_ul,
                                    prev_at: now,
                                    dl_bps: 0,
                                    up_bps: 0,
                                },
                            );
                            (0u64, 0u64)
                        };

                        let mut flag_parts: Vec<&'static str> = Vec::with_capacity(4);
                        if let Some(kind) = ps.conn_kind {
                            let k = format!("{kind:?}");
                            if k.eq_ignore_ascii_case("utp") {
                                flag_parts.push("uTP");
                            } else if k.eq_ignore_ascii_case("tcp") {
                                flag_parts.push("TCP");
                            } else if k.eq_ignore_ascii_case("socks") {
                                flag_parts.push("SOCKS");
                            }
                        }
                        if ps.counters.incoming_connections > 0 {
                            flag_parts.push("I");
                        } else if ps.state == "live" {
                            flag_parts.push("O");
                        }
                        if dl_speed_bps > 0 {
                            flag_parts.push("D");
                        }
                        if up_speed_bps > 0 {
                            flag_parts.push("U");
                        }
                        let flags = flag_parts.join(" ");

                        let progress = if total_torrent_pieces > 0
                            && ps.counters.downloaded_and_checked_pieces > 0
                        {
                            (ps.counters.downloaded_and_checked_pieces as f64
                                / total_torrent_pieces as f64)
                                .clamp(0.0, 1.0)
                        } else {
                            0.0
                        };

                        TorrentPeerView {
                            address,
                            client: ps.client_name.unwrap_or_default(),
                            country: String::new(),
                            flags,
                            progress,
                            dl_speed_bps,
                            up_speed_bps,
                            downloaded_bytes: cur_dl,
                            uploaded_bytes: cur_ul,
                            state: ps.state.to_string(),
                        }
                    })
                    .collect();

                out.sort_by(|a, b| {
                    let rank = |s: &str| match s {
                        "live" => 0u8,
                        "connecting" => 1u8,
                        "queued" => 2u8,
                        _ => 3u8,
                    };
                    rank(&a.state)
                        .cmp(&rank(&b.state))
                        .then_with(|| {
                            b.dl_speed_bps
                                .saturating_add(b.up_speed_bps)
                                .cmp(&a.dl_speed_bps.saturating_add(a.up_speed_bps))
                        })
                        .then_with(|| {
                            b.downloaded_bytes
                                .saturating_add(b.uploaded_bytes)
                                .cmp(&a.downloaded_bytes.saturating_add(a.uploaded_bytes))
                        })
                        .then_with(|| a.address.cmp(&b.address))
                });
                if out.len() > 100 {
                    out.truncate(100);
                }
                out
            } else {
                Vec::new()
            }
        };

        // Piece map: always 160 meaningful buckets whenever size_bytes > 0
        let active_downloading = is_live && torrent.dl_speed_bps > 0 && !stats.finished;
        let (piece_states, piece_map_mode) =
            match api.api_dump_haves(TorrentIdOrHash::Id(handle.id())) {
                Ok((bf, total_pieces)) if total_pieces > 0 => {
                    let len = total_pieces as usize;
                    let bits: Vec<bool> = if let Some(selected_indices) =
                        collect_selected_piece_indices(&handle, only_files.as_deref(), len)
                    {
                        selected_indices
                            .into_iter()
                            .map(|idx| bf.get(idx).map(|b| *b).unwrap_or(false))
                            .collect()
                    } else {
                        (0..len)
                            .map(|i| bf.get(i).map(|b| *b).unwrap_or(false))
                            .collect()
                    };
                    let states =
                        build_exact_piece_states(&bits, PIECE_MAP_BINS, active_downloading);
                    let mode = "exact".to_string();
                    if let Ok(mut cache) = self.piece_map_cache.write() {
                        cache.insert(norm_hash.clone(), (states.clone(), mode.clone()));
                    }
                    (states, mode)
                }
                _ => {
                    let file_ranges: Vec<(u64, u64)> = files
                        .iter()
                        .filter(|f| f.included && f.size_bytes > 0)
                        .map(|f| (f.size_bytes, f.downloaded_bytes))
                        .collect();
                    let (mut states, mode_str) = build_estimated_piece_states(
                        &file_ranges,
                        torrent.downloaded_bytes,
                        torrent.size_bytes,
                        is_checking,
                        PIECE_MAP_BINS,
                    );
                    let mut mode = mode_str.to_string();
                    let all_zero = states.iter().all(|&v| v == 0);
                    if all_zero && torrent.downloaded_bytes > 0 {
                        if let Ok(cache) = self.piece_map_cache.read() {
                            if let Some((cached_states, cached_mode)) = cache.get(&norm_hash) {
                                if !cached_states.is_empty() {
                                    states = cached_states.clone();
                                    mode = cached_mode.clone();
                                }
                            }
                        }
                    } else if !all_zero {
                        if let Ok(mut cache) = self.piece_map_cache.write() {
                            let keep_exact = cache
                                .get(&norm_hash)
                                .is_some_and(|(_, m)| m == "exact");
                            if !keep_exact {
                                cache.insert(norm_hash.clone(), (states.clone(), mode.clone()));
                            }
                        }
                    }
                    (states, mode)
                }
            };

        let speed_history = self.get_torrent_speed_history(
            &norm_hash,
            torrent.dl_speed_bps,
            torrent.up_speed_bps,
        );

        Some(TorrentDetailView {
            torrent,
            files,
            trackers,
            peers,
            piece_states,
            piece_map_mode,
            speed_history,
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

        let minerva_error_code = minerva.error_code.clone();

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
            minerva_error_code,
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

    pub fn minerva_status_json(status: &MinervaStatus) -> serde_json::Value {
        serde_json::json!({
            "ok": status.connected,
            "connected": status.connected,
            "error_code": status.error_code,
            "message": status.error.as_deref().unwrap_or(""),
            "status_code": status.status_code,
            "minerva_url": status.url,
            "url": status.url,
            "version": status.version,
            "indexed_items": status.indexed_items,
            "last_sync": status.last_sync,
            "error": status.error,
        })
    }

    pub async fn check_and_auto_sync_minerva(&self) -> MinervaStatus {
        let status = self.check_minerva_status().await;
        let auto_sync = self
            .settings
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .minerva_auto_sync;
        let health_ok = self.minerva_health_ok.load(Ordering::Relaxed);
        if auto_sync && health_ok && !status.connected {
            let can_sync = {
                let guard = self
                    .minerva_last_auto_sync
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                guard
                    .map(|t| t.elapsed() >= Duration::from_secs(30))
                    .unwrap_or(true)
            };
            if can_sync {
                {
                    let mut guard = self
                        .minerva_last_auto_sync
                        .lock()
                        .unwrap_or_else(|e| e.into_inner());
                    *guard = Some(Instant::now());
                }
                if let Ok(synced) = self.sync_to_minerva().await {
                    return synced;
                }
                return self
                    .minerva_status
                    .read()
                    .unwrap_or_else(|e| e.into_inner())
                    .clone();
            }
        }
        status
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
            self.minerva_health_ok.store(false, Ordering::Relaxed);
            status.error_code = "invalid_url".to_string();
            status.error = Some("Minerva URL is empty".to_string());
            *self.minerva_status.write().unwrap_or_else(|e| e.into_inner()) = status.clone();
            return status;
        }

        match Url::parse(&base_url) {
            Ok(parsed) if matches!(parsed.scheme(), "http" | "https") && parsed.host().is_some() => {}
            _ => {
                self.minerva_health_ok.store(false, Ordering::Relaxed);
                status.error_code = "invalid_url".to_string();
                status.error = Some(format!("Invalid Minerva URL: {base_url}"));
                *self.minerva_status.write().unwrap_or_else(|e| e.into_inner()) = status.clone();
                return status;
            }
        }

        let client = self.http_for_url(&base_url);
        let endpoint = format!("{base_url}/api/health");
        match client.get(&endpoint).send().await {
            Ok(resp) => {
                if resp.status().is_success() {
                    self.minerva_health_ok.store(true, Ordering::Relaxed);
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
                    match client.get(&torrent_status_url).send().await {
                        Ok(ts_resp) => {
                            if ts_resp.status().is_success() {
                                if let Ok(ts_val) = ts_resp.json::<serde_json::Value>().await {
                                    let (connected, err_msg) =
                                        evaluate_minerva_torrent_status(&ts_val);
                                    status.connected = connected;
                                    status.error = err_msg;
                                    status.error_code = String::new();
                                    status.status_code = Some(200);
                                } else {
                                    status.connected = false;
                                    status.error_code = "http_error".to_string();
                                    status.status_code = Some(200);
                                    status.error = Some(
                                        "STORM MINERVA /api/torrent/status returned invalid JSON"
                                            .to_string(),
                                    );
                                }
                            } else {
                                let code = ts_resp.status();
                                status.connected = false;
                                status.error_code = "http_error".to_string();
                                status.status_code = Some(code.as_u16());
                                status.error = Some(format!(
                                    "STORM MINERVA reachable, /api/torrent/status HTTP {code}"
                                ));
                            }
                        }
                        Err(err) => {
                            let (code, detail) = classify_reqwest_error(&err);
                            status.connected = false;
                            status.error_code = code.to_string();
                            status.error = Some(format!(
                                "STORM MINERVA reachable, /api/torrent/status error: {detail}"
                            ));
                        }
                    }
                } else {
                    let code = resp.status();
                    self.minerva_health_ok.store(false, Ordering::Relaxed);
                    status.error_code = "http_error".to_string();
                    status.status_code = Some(code.as_u16());
                    status.error = Some(format!("HTTP {code}"));
                }
            }
            Err(err) => {
                let (code, detail) = classify_reqwest_error(&err);
                self.minerva_health_ok.store(false, Ordering::Relaxed);
                status.error_code = code.to_string();
                status.error = Some(detail);
            }
        }

        *self.minerva_status.write().unwrap_or_else(|e| e.into_inner()) = status.clone();
        status
    }

    pub async fn sync_to_minerva(&self) -> anyhow::Result<MinervaStatus> {
        let settings = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
        let base_url = settings.minerva_url.trim().trim_end_matches('/').to_string();

        let store_error = |error_code: &str, status_code: Option<u16>, msg: String| {
            let mut cur = self
                .minerva_status
                .write()
                .unwrap_or_else(|e| e.into_inner());
            cur.url = base_url.clone();
            cur.connected = false;
            cur.error_code = error_code.to_string();
            cur.status_code = status_code;
            cur.error = Some(msg);
        };

        if base_url.is_empty() {
            store_error("invalid_url", None, "Minerva URL is empty".to_string());
            let _ = self.notify_tx.send(());
            anyhow::bail!("Minerva URL is empty");
        }

        match Url::parse(&base_url) {
            Ok(parsed) if matches!(parsed.scheme(), "http" | "https") && parsed.host().is_some() => {}
            _ => {
                let msg = format!("Invalid Minerva URL: {base_url}");
                store_error("invalid_url", None, msg.clone());
                let _ = self.notify_tx.send(());
                anyhow::bail!(msg);
            }
        }

        let client = self.http_for_url(&base_url);
        let token_resp = match client
            .get(format!("{base_url}/api/auth-tokens"))
            .header(reqwest::header::ORIGIN, &base_url)
            .header(reqwest::header::REFERER, format!("{base_url}/"))
            .send()
            .await
        {
            Ok(r) => r,
            Err(err) => {
                let (code, detail) = classify_reqwest_error(&err);
                self.minerva_health_ok.store(false, Ordering::Relaxed);
                store_error(code, None, detail.clone());
                let _ = self.notify_tx.send(());
                anyhow::bail!(detail);
            }
        };

        if !token_resp.status().is_success() {
            let code = token_resp.status();
            let text = token_resp.text().await.unwrap_or_default();
            let msg = format!("Minerva /api/auth-tokens returned {code}: {text}");
            let err_code = if code.as_u16() == 403 || text.to_ascii_lowercase().contains("csrf") {
                "csrf_error"
            } else {
                "http_error"
            };
            store_error(err_code, Some(code.as_u16()), msg.clone());
            let _ = self.notify_tx.send(());
            anyhow::bail!(msg);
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
            let msg = "Minerva /api/auth-tokens did not return csrfToken".to_string();
            store_error("csrf_error", Some(200), msg.clone());
            let _ = self.notify_tx.send(());
            anyhow::bail!(msg);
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

        let mut req = client
            .post(format!("{base_url}/api/config"))
            .header("X-STORM-CSRF", &csrf_token)
            .header(reqwest::header::ORIGIN, &base_url)
            .header(reqwest::header::REFERER, format!("{base_url}/"))
            .json(&payload);
        if !cookies.is_empty() {
            req = req.header(reqwest::header::COOKIE, cookies.join("; "));
        }

        let post_resp = match req.send().await {
            Ok(r) => r,
            Err(err) => {
                let (code, detail) = classify_reqwest_error(&err);
                store_error(code, None, detail.clone());
                let _ = self.notify_tx.send(());
                anyhow::bail!(detail);
            }
        };
        if !post_resp.status().is_success() {
            let code = post_resp.status();
            let text = post_resp.text().await.unwrap_or_default();
            let msg = format!("Minerva sync returned {code}: {text}");
            let err_code = if code.as_u16() == 403 || text.to_ascii_lowercase().contains("csrf") {
                "csrf_error"
            } else {
                "http_error"
            };
            store_error(err_code, Some(code.as_u16()), msg.clone());
            let _ = self.notify_tx.send(());
            anyhow::bail!(msg);
        }

        let mut status = self.check_minerva_status().await;
        status.last_sync = Some(Utc::now().timestamp());
        if status.connected {
            status.error_code.clear();
        }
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
        // 1. Speed history ring buffer (120 points) + per-torrent 90s speed history
        let now_ts = Utc::now().timestamp();
        let snap = self.session.stats_snapshot();
        let dl_bps = snap.download_speed.as_bytes();
        let up_bps = snap.upload_speed.as_bytes();
        {
            let mut hist = self.speed_history.write().unwrap_or_else(|e| e.into_inner());
            if hist.len() >= MAX_SPEED_HISTORY {
                hist.pop_front();
            }
            hist.push_back(SpeedSample {
                timestamp: now_ts,
                dl_bps,
                up_bps,
            });
        }
        {
            let handles = collect_session_handles(&self.session);
            let mut active_hashes = HashSet::with_capacity(handles.len());
            let mut per_samples: Vec<(String, u64, u64)> = Vec::with_capacity(handles.len());
            for handle in handles {
                let hash = handle.info_hash().as_string().to_lowercase();
                let stats = handle.stats();
                let (t_dl, t_up) = if let Some(live) = &stats.live {
                    (
                        live.download_speed.as_bytes(),
                        live.upload_speed.as_bytes(),
                    )
                } else {
                    (0, 0)
                };
                let live_up = stats
                    .uploaded_bytes
                    .max(stats.live.as_ref().map(|l| l.snapshot.uploaded_bytes).unwrap_or(0));
                let _ = self.resolve_uploaded_bytes(&hash, live_up, stats.live.is_some());
                active_hashes.insert(hash.clone());
                per_samples.push((hash, t_dl, t_up));
            }
            {
                let pending = self
                    .pending_torrents
                    .read()
                    .unwrap_or_else(|e| e.into_inner());
                for hash in pending.keys() {
                    if active_hashes.insert(hash.clone()) {
                        per_samples.push((hash.clone(), 0, 0));
                    }
                }
            }
            let mut tmap = self
                .torrent_speed_history
                .write()
                .unwrap_or_else(|e| e.into_inner());
            for (hash, t_dl, t_up) in per_samples {
                let buf = tmap
                    .entry(hash)
                    .or_insert_with(|| VecDeque::with_capacity(MAX_TORRENT_SPEED_HISTORY));
                if buf.len() >= MAX_TORRENT_SPEED_HISTORY {
                    buf.pop_front();
                }
                buf.push_back(SpeedSample {
                    timestamp: now_ts,
                    dl_bps: t_dl,
                    up_bps: t_up,
                });
            }
            tmap.retain(|h, _| active_hashes.contains(h));
        }

        // Prune stale peer speed samples every 30s
        if tick > 0 && tick % 30 == 0 {
            if let Ok(mut pbytes) = self.peer_prev_bytes.write() {
                pbytes.retain(|_, s| s.prev_at.elapsed() <= Duration::from_secs(60));
            }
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

        // 5. Periodic non-blocking STORM MINERVA health check + auto-sync (10s disconnected / 30s connected)
        let minerva_connected = self
            .minerva_status
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .connected;
        let minerva_interval = if minerva_connected { 30 } else { 10 };
        if tick > 0
            && tick % minerva_interval == 0
            && !settings.minerva_url.trim().is_empty()
            && self
                .minerva_check_in_flight
                .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
        {
            if let Some(engine_arc) = self.self_weak.get().and_then(|w| w.upgrade()) {
                let flag = Arc::clone(&self.minerva_check_in_flight);
                tokio::spawn(async move {
                    let _guard = AtomicFlagGuard { flag };
                    let _ = engine_arc.check_and_auto_sync_minerva().await;
                    let _ = engine_arc.notify_tx.send(());
                });
            } else {
                self.minerva_check_in_flight.store(false, Ordering::SeqCst);
            }
        }

        // 6. Update process RAM & CPU (only current PID, every 2s) + system metrics
        if tick % 2 == 0 {
            let uptime = self.started_at.elapsed().as_secs();
            let dl_dir = resolve_download_dir(&settings);
            let dl_dir_str = dl_dir.to_string_lossy().to_string();
            if let Ok(mut sys) = self.sys.lock() {
                let metrics = collect_system_metrics(&mut sys, &dl_dir_str, uptime);
                *self.cached_metrics.write().unwrap_or_else(|e| e.into_inner()) = metrics;
            }
        }

        // 7. Taskbar progress callback + UI notification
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

fn collect_selected_piece_indices(
    handle: &ManagedTorrentHandle,
    only_files: Option<&[usize]>,
    total_pieces: usize,
) -> Option<Vec<usize>> {
    let only = only_files?;
    let guard = handle.metadata.load();
    let m = guard.as_ref()?;
    if only.len() >= m.file_infos.len() {
        return None;
    }
    let selected_files: HashSet<usize> = only.iter().copied().collect();
    let mut mask = vec![false; total_pieces];
    for (idx, fi) in m.file_infos.iter().enumerate() {
        if fi.attrs.padding || !selected_files.contains(&idx) {
            continue;
        }
        let range = fi.piece_range_usize();
        let start = range.start.min(total_pieces);
        let end = range.end.min(total_pieces);
        for slot in &mut mask[start..end] {
            *slot = true;
        }
    }
    let indices: Vec<usize> = mask
        .into_iter()
        .enumerate()
        .filter_map(|(i, sel)| sel.then_some(i))
        .collect();
    if indices.is_empty() || indices.len() == total_pieces {
        None
    } else {
        Some(indices)
    }
}

fn build_torrent_view(
    id: usize,
    handle: &ManagedTorrentHandle,
    meta: &EngineMetaStore,
    api: &Api,
    total_uploaded_bytes: u64,
) -> TorrentView {
    let hash = handle.info_hash().as_string().to_lowercase();
    let stats = handle.stats();
    let tmeta = meta.torrents.get(&hash);

    let (dl_speed_bps, up_speed_bps, seeds_connected, peers_connected, peers_total, live_fetched) =
        if let Some(live) = &stats.live {
            let ps = &live.snapshot.peer_stats;
            let active_known = ps
                .live
                .saturating_add(ps.connecting)
                .saturating_add(ps.queued);
            (
                live.download_speed.as_bytes(),
                live.upload_speed.as_bytes(),
                ps.live_seeders,
                ps.live,
                ps.seen.max(active_known),
                live.snapshot.fetched_bytes,
            )
        } else {
            (0, 0, 0, 0, 0, 0)
        };

    let name = tmeta
        .and_then(|m| m.custom_name.clone())
        .filter(|s| !s.trim().is_empty())
        .or_else(|| handle.name())
        .unwrap_or_else(|| hash.clone());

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

    // Single source of truth for size_bytes and downloaded_bytes
    let size_bytes = stats.total_bytes;
    let downloaded_bytes = if size_bytes > 0 {
        stats.progress_bytes.min(size_bytes)
    } else {
        stats.progress_bytes
    };
    let uploaded_bytes = total_uploaded_bytes.max(stats.uploaded_bytes);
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
    } else if live_fetched > 0 {
        uploaded_bytes as f64 / live_fetched as f64
    } else if size_bytes > 0 && uploaded_bytes > 0 {
        uploaded_bytes as f64 / size_bytes as f64
    } else {
        0.0
    };

    let (full_pieces_count, piece_length, file_count, full_total_bytes) = handle
        .metadata
        .load()
        .as_ref()
        .map(|m| {
            (
                m.info.lengths().total_pieces(),
                m.info.lengths().default_piece_length() as u64,
                m.file_infos.len(),
                m.info.lengths().total_length(),
            )
        })
        .unwrap_or((0, 0, 0, 0));

    let only_files = handle.only_files();
    let selected_indices = collect_selected_piece_indices(
        handle,
        only_files.as_deref(),
        full_pieces_count as usize,
    );
    let all_files_selected = selected_indices.is_none()
        && (full_total_bytes == 0 || size_bytes == 0 || size_bytes == full_total_bytes);

    let (pieces_count, pieces_completed) = if all_files_selected {
        let count = full_pieces_count;
        let done = if stats.finished && size_bytes > 0 {
            count
        } else if let Ok((bf, total_p)) = api.api_dump_haves(TorrentIdOrHash::Id(id)) {
            let lim = (total_p as usize).min(count as usize);
            let haves = (0..lim)
                .filter(|&i| bf.get(i).map(|b| *b).unwrap_or(false))
                .count() as u32;
            haves.min(count)
        } else if size_bytes > 0 && downloaded_bytes >= size_bytes {
            count
        } else if piece_length > 0 {
            ((downloaded_bytes / piece_length) as u32).min(count)
        } else {
            0
        };
        (count, done)
    } else if let Some(indices) = selected_indices {
        let count = indices.len() as u32;
        let done = if stats.finished && size_bytes > 0 {
            count
        } else if let Ok((bf, _)) = api.api_dump_haves(TorrentIdOrHash::Id(id)) {
            let haves = indices
                .iter()
                .filter(|&&i| bf.get(i).map(|b| *b).unwrap_or(false))
                .count() as u32;
            haves.min(count)
        } else if size_bytes > 0 {
            if downloaded_bytes >= size_bytes {
                count
            } else {
                ((downloaded_bytes as f64 / size_bytes as f64) * count as f64).floor() as u32
            }
        } else {
            0
        };
        (count, done.min(count))
    } else {
        let count = if piece_length > 0 && size_bytes > 0 {
            ((size_bytes + piece_length - 1) / piece_length)
                .min(full_pieces_count as u64) as u32
        } else {
            full_pieces_count
        };
        let done = if stats.finished || (size_bytes > 0 && downloaded_bytes >= size_bytes) {
            count
        } else if size_bytes > 0 && count > 0 {
            ((downloaded_bytes as f64 / size_bytes as f64) * count as f64).floor() as u32
        } else if piece_length > 0 {
            (downloaded_bytes / piece_length) as u32
        } else {
            0
        };
        (count, done.min(count))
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

fn build_exact_piece_states(bits: &[bool], bins: usize, active_downloading: bool) -> Vec<u8> {
    if bits.is_empty() || bins == 0 {
        return Vec::new();
    }
    let mut states = if bits.len() >= bins {
        compress_piece_map(bits, bins)
    } else {
        let mut expanded = Vec::with_capacity(bins);
        for b in 0..bins {
            let idx = ((b as u128 * bits.len() as u128) / bins as u128) as usize;
            expanded.push(if bits.get(idx).copied().unwrap_or(false) {
                2
            } else {
                0
            });
        }
        expanded
    };
    if active_downloading && !states.contains(&1) {
        if let Some(slot) = states.iter_mut().find(|v| **v == 0) {
            *slot = 1;
        }
    }
    states
}

fn build_estimated_piece_states(
    file_progress: &[(u64, u64)],
    downloaded_bytes: u64,
    size_bytes: u64,
    is_checking: bool,
    bins: usize,
) -> (Vec<u8>, &'static str) {
    if bins == 0 || size_bytes == 0 {
        return (Vec::new(), "estimated");
    }

    let total_file_len: u64 = file_progress
        .iter()
        .map(|(len, _)| *len)
        .fold(0u64, |acc, v| acc.saturating_add(v));
    let any_file_dl = file_progress.iter().any(|(len, dl)| *len > 0 && *dl > 0);

    if total_file_len > 0 && any_file_dl {
        let mut intervals: Vec<(u64, u64, f64)> = Vec::with_capacity(file_progress.len());
        let mut cursor = 0u64;
        for &(len, dl) in file_progress {
            if len == 0 {
                continue;
            }
            let end = cursor.saturating_add(len);
            let ratio = (dl.min(len) as f64 / len as f64).clamp(0.0, 1.0);
            intervals.push((cursor, end, ratio));
            cursor = end;
        }

        let mut out = Vec::with_capacity(bins);
        let mut fi = 0usize;
        for b in 0..bins {
            let b_start = ((b as u128 * total_file_len as u128) / bins as u128) as u64;
            let b_end = ((((b + 1) as u128 * total_file_len as u128) / bins as u128) as u64)
                .max(b_start.saturating_add(1))
                .min(total_file_len);
            while fi < intervals.len() && intervals[fi].1 <= b_start {
                fi += 1;
            }
            let mut covered = 0.0f64;
            let mut done = 0.0f64;
            let mut j = fi;
            while j < intervals.len() && intervals[j].0 < b_end {
                let ov_start = b_start.max(intervals[j].0);
                let ov_end = b_end.min(intervals[j].1);
                if ov_end > ov_start {
                    let ov = (ov_end - ov_start) as f64;
                    covered += ov;
                    done += ov * intervals[j].2;
                }
                j += 1;
            }
            let frac = if covered > 0.0 { done / covered } else { 0.0 };
            let state = if frac >= 0.999 {
                2
            } else if frac > 0.001 {
                1
            } else {
                0
            };
            out.push(state);
        }
        return (out, "estimated");
    }

    let ratio = (downloaded_bytes.min(size_bytes) as f64 / size_bytes as f64).clamp(0.0, 1.0);
    let mut out = vec![0u8; bins];
    if is_checking {
        let mut filled = (ratio * bins as f64).round() as usize;
        if downloaded_bytes > 0 && filled == 0 {
            filled = 1;
        }
        filled = filled.min(bins);
        for slot in out.iter_mut().take(filled) {
            *slot = 1;
        }
        (out, "checking")
    } else {
        let exact = ratio * bins as f64;
        let full = (exact.floor() as usize).min(bins);
        let has_partial = (exact - full as f64) > 0.001 && full < bins;
        for slot in out.iter_mut().take(full) {
            *slot = 2;
        }
        if has_partial {
            out[full] = 1;
        }
        (out, "estimated")
    }
}

pub(crate) fn is_local_or_lan_url(raw_url: &str) -> bool {
    let trimmed = raw_url.trim();
    if trimmed.is_empty() {
        return false;
    }
    let parsed = Url::parse(trimmed)
        .or_else(|_| Url::parse(&format!("http://{trimmed}")));
    let Ok(url) = parsed else {
        return false;
    };
    match url.host() {
        Some(url::Host::Ipv4(ip)) => {
            ip.is_loopback()
                || ip.is_unspecified()
                || ip.is_private()
                || ip.is_link_local()
        }
        Some(url::Host::Ipv6(ip)) => {
            let seg0 = ip.segments()[0];
            ip.is_loopback()
                || ip.is_unspecified()
                || (seg0 & 0xfe00) == 0xfc00
                || (seg0 & 0xffc0) == 0xfe80
        }
        Some(url::Host::Domain(dom)) => {
            let lower = dom.trim_end_matches('.').to_ascii_lowercase();
            lower == "localhost"
                || lower.ends_with(".localhost")
                || lower.ends_with(".local")
                || lower == "127.0.0.1"
                || lower == "::1"
                || lower == "0.0.0.0"
        }
        None => false,
    }
}

fn classify_reqwest_error(err: &reqwest::Error) -> (&'static str, String) {
    if err.is_timeout() {
        return ("timeout", "Connection timed out".to_string());
    }
    if err.is_builder() {
        return ("invalid_url", format!("Invalid URL: {err}"));
    }
    if err.is_connect() {
        let dbg = format!("{err:?}").to_ascii_lowercase();
        if dbg.contains("dns")
            || dbg.contains("resolve")
            || dbg.contains("no such host")
            || dbg.contains("failed to lookup")
            || dbg.contains("getaddrinfo")
            || dbg.contains("name or service not known")
        {
            return ("dns_error", "DNS resolution failed".to_string());
        }
        return ("connection_refused", "Connection refused".to_string());
    }
    ("network_error", format!("{err}"))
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

struct BencodeTopMeta {
    creation_date: Option<i64>,
    comment: Option<String>,
    created_by: Option<String>,
}

fn read_bencode_bytes<'a>(bytes: &'a [u8], pos: &mut usize) -> Option<&'a [u8]> {
    let slice = bytes.get(*pos..)?;
    let colon_rel = slice.iter().position(|&b| b == b':')?;
    let len_str = std::str::from_utf8(&slice[..colon_rel]).ok()?;
    let len: usize = len_str.parse().ok()?;
    *pos += colon_rel + 1;
    let end = pos.checked_add(len)?;
    let out = bytes.get(*pos..end)?;
    *pos = end;
    Some(out)
}

fn read_bencode_int(bytes: &[u8], pos: &mut usize) -> Option<i64> {
    if bytes.get(*pos) != Some(&b'i') {
        return None;
    }
    *pos += 1;
    let slice = bytes.get(*pos..)?;
    let end_rel = slice.iter().position(|&b| b == b'e')?;
    let num_str = std::str::from_utf8(&slice[..end_rel]).ok()?;
    let val: i64 = num_str.parse().ok()?;
    *pos += end_rel + 1;
    Some(val)
}

fn skip_bencode_value(bytes: &[u8], pos: &mut usize, depth: usize) -> Option<()> {
    if depth > 64 {
        return None;
    }
    let b = *bytes.get(*pos)?;
    match b {
        b'i' => {
            *pos += 1;
            let slice = bytes.get(*pos..)?;
            let end_rel = slice.iter().position(|&b| b == b'e')?;
            *pos += end_rel + 1;
            Some(())
        }
        b'l' => {
            *pos += 1;
            while *pos < bytes.len() && bytes[*pos] != b'e' {
                skip_bencode_value(bytes, pos, depth + 1)?;
            }
            if bytes.get(*pos) == Some(&b'e') {
                *pos += 1;
                Some(())
            } else {
                None
            }
        }
        b'd' => {
            *pos += 1;
            while *pos < bytes.len() && bytes[*pos] != b'e' {
                let _ = read_bencode_bytes(bytes, pos)?;
                skip_bencode_value(bytes, pos, depth + 1)?;
            }
            if bytes.get(*pos) == Some(&b'e') {
                *pos += 1;
                Some(())
            } else {
                None
            }
        }
        b'0'..=b'9' => {
            let _ = read_bencode_bytes(bytes, pos)?;
            Some(())
        }
        _ => None,
    }
}

fn parse_bencode_top_level(bytes: &[u8]) -> BencodeTopMeta {
    let mut meta = BencodeTopMeta {
        creation_date: None,
        comment: None,
        created_by: None,
    };
    if bytes.first() != Some(&b'd') {
        return meta;
    }
    let mut pos = 1usize;
    while pos < bytes.len() && bytes[pos] != b'e' {
        let Some(key) = read_bencode_bytes(bytes, &mut pos) else {
            break;
        };
        match key {
            b"creation date" => {
                if let Some(ts) = read_bencode_int(bytes, &mut pos) {
                    meta.creation_date = Some(ts);
                } else if skip_bencode_value(bytes, &mut pos, 0).is_none() {
                    break;
                }
            }
            b"comment" => {
                if let Some(val) = read_bencode_bytes(bytes, &mut pos) {
                    if meta.comment.is_none() {
                        let s = String::from_utf8_lossy(val).into_owned();
                        if !s.is_empty() {
                            meta.comment = Some(s);
                        }
                    }
                } else if skip_bencode_value(bytes, &mut pos, 0).is_none() {
                    break;
                }
            }
            b"comment.utf-8" => {
                if let Some(val) = read_bencode_bytes(bytes, &mut pos) {
                    let s = String::from_utf8_lossy(val).into_owned();
                    if !s.is_empty() {
                        meta.comment = Some(s);
                    }
                } else if skip_bencode_value(bytes, &mut pos, 0).is_none() {
                    break;
                }
            }
            b"created by" => {
                if let Some(val) = read_bencode_bytes(bytes, &mut pos) {
                    let s = String::from_utf8_lossy(val).into_owned();
                    if !s.is_empty() {
                        meta.created_by = Some(s);
                    }
                } else if skip_bencode_value(bytes, &mut pos, 0).is_none() {
                    break;
                }
            }
            _ => {
                if skip_bencode_value(bytes, &mut pos, 0).is_none() {
                    break;
                }
            }
        }
    }
    meta
}

fn decode_base32_btih(s: &str) -> Option<String> {
    if s.len() != 32 {
        return None;
    }
    let mut buffer: u32 = 0;
    let mut bits_left: u8 = 0;
    let mut out = Vec::with_capacity(20);
    for ch in s.bytes() {
        let val = match ch {
            b'A'..=b'Z' => ch - b'A',
            b'a'..=b'z' => ch - b'a',
            b'2'..=b'7' => ch - b'2' + 26,
            _ => return None,
        };
        buffer = (buffer << 5) | (val as u32);
        bits_left += 5;
        if bits_left >= 8 {
            bits_left -= 8;
            out.push(((buffer >> bits_left) & 0xFF) as u8);
        }
    }
    if out.len() != 20 {
        return None;
    }
    let mut hex = String::with_capacity(40);
    for b in out {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{b:02x}");
    }
    Some(hex)
}

fn parse_magnet_info(url: &str) -> Option<(String, Option<String>, Vec<String>)> {
    let trimmed = url.trim();
    if !trimmed
        .as_bytes()
        .get(..8)
        .is_some_and(|head| head.eq_ignore_ascii_case(b"magnet:?"))
    {
        return None;
    }
    let query = trimmed.get(8..)?;
    let mut hash: Option<String> = None;
    let mut dn: Option<String> = None;
    let mut trackers: Vec<String> = Vec::new();

    for (k, v) in url::form_urlencoded::parse(query.as_bytes()) {
        if k.eq_ignore_ascii_case("xt") {
            let val = v.trim();
            if val
                .as_bytes()
                .get(..9)
                .is_some_and(|head| head.eq_ignore_ascii_case(b"urn:btih:"))
            {
                let raw_hash = val.get(9..).unwrap_or("").trim();
                if raw_hash.len() == 40 && raw_hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                    hash = Some(raw_hash.to_ascii_lowercase());
                } else if let Some(decoded) = decode_base32_btih(raw_hash) {
                    hash = Some(decoded);
                }
            }
        } else if k.eq_ignore_ascii_case("dn") {
            let clean = v.trim();
            if !clean.is_empty() && dn.is_none() {
                dn = Some(clean.to_string());
            }
        } else if k.eq_ignore_ascii_case("tr") {
            let clean = v.trim();
            if !clean.is_empty() && !trackers.iter().any(|x| x == clean) {
                trackers.push(clean.to_string());
            }
        }
    }

    hash.map(|h| (h, dn, trackers))
}

fn sanitize_subfolder_name(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            _ => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed == ".." || trimmed == "." {
        String::new()
    } else {
        trimmed.to_string()
    }
}

fn resolve_effective_output_folder(
    save_path: &str,
    temp_path: Option<&str>,
    content_layout: Option<&str>,
    torrent_name: &str,
    file_count: usize,
) -> String {
    let base_str = temp_path
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| save_path.trim());
    let base = PathBuf::from(base_str);
    let layout = content_layout.map(str::trim).unwrap_or("");
    let want_subfolder = if layout.eq_ignore_ascii_case("Subfolder") {
        true
    } else if layout.eq_ignore_ascii_case("Original") {
        file_count > 1
    } else {
        false
    };
    if !want_subfolder {
        return base.to_string_lossy().to_string();
    }
    let clean_folder = sanitize_subfolder_name(torrent_name);
    if clean_folder.is_empty() {
        return base.to_string_lossy().to_string();
    }
    if base
        .file_name()
        .is_some_and(|f| f.to_string_lossy().eq_ignore_ascii_case(&clean_folder))
    {
        return base.to_string_lossy().to_string();
    }
    base.join(clean_folder).to_string_lossy().to_string()
}

fn build_pending_torrent_view(
    id: usize,
    p: &PendingTorrent,
    meta: &EngineMetaStore,
) -> TorrentView {
    let tmeta = meta.torrents.get(&p.hash);
    let name = tmeta
        .and_then(|m| m.custom_name.clone())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| p.name.clone());

    let state = if p.error.is_some() {
        "error"
    } else if p.materializing {
        if p.source_url.is_some() {
            "metaDL"
        } else {
            "checking"
        }
    } else if p.paused {
        "pausedDL"
    } else {
        "queuedDL"
    }
    .to_string();

    let save_path = tmeta
        .map(|m| m.save_path.clone())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| p.save_path.clone());

    let encoded_dn: String = url::form_urlencoded::byte_serialize(name.as_bytes()).collect();
    let magnet_uri = format!("magnet:?xt=urn:btih:{}&dn={encoded_dn}", p.hash);

    TorrentView {
        id,
        hash: p.hash.clone(),
        name,
        state,
        progress: 0.0,
        size_bytes: p.total_bytes,
        downloaded_bytes: 0,
        uploaded_bytes: 0,
        dl_speed_bps: 0,
        up_speed_bps: 0,
        eta_secs: None,
        ratio: 0.0,
        seeds_connected: 0,
        seeds_total: 0,
        peers_connected: 0,
        peers_total: 0,
        pieces_count: p.pieces_count as u32,
        pieces_completed: 0,
        piece_length: p.piece_length,
        save_path,
        category: tmeta.map(|m| m.category.clone()).unwrap_or_default(),
        tags: tmeta.map(|m| m.tags.clone()).unwrap_or_default(),
        added_on: tmeta.map(|m| m.added_on).unwrap_or(p.added_on),
        completed_on: tmeta.map(|m| m.completed_on).unwrap_or(0),
        priority: tmeta.map(|m| m.priority).unwrap_or(0),
        force_start: tmeta.is_some_and(|m| m.force_start),
        sequential: tmeta.is_some_and(|m| m.sequential),
        first_last_piece: tmeta.is_some_and(|m| m.first_last_piece),
        dl_limit_bps: tmeta.map(|m| m.dl_limit_bps).unwrap_or(0),
        up_limit_bps: tmeta.map(|m| m.up_limit_bps).unwrap_or(0),
        seed_time_secs: tmeta.map(|m| m.seed_time_secs).unwrap_or(0),
        file_count: p.files.len(),
        error: p.error.clone(),
        paused_by_queue: tmeta.is_some_and(|m| m.paused_by_queue),
        source_uri: tmeta
            .map(|m| m.source_uri.clone())
            .filter(|s| !s.is_empty())
            .or_else(|| p.source_url.clone())
            .unwrap_or_default(),
        magnet_uri,
    }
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

    fn bencode_str(s: &[u8]) -> Vec<u8> {
        let mut out = format!("{}:", s.len()).into_bytes();
        out.extend_from_slice(s);
        out
    }

    fn build_synthetic_multifile_torrent(
        name: &str,
        file_count: usize,
        comment: Option<&str>,
        created_by: Option<&str>,
        creation_date: Option<i64>,
    ) -> Vec<u8> {
        let mut info = Vec::new();
        info.push(b'd');
        info.extend_from_slice(&bencode_str(b"files"));
        info.push(b'l');
        for i in 0..file_count {
            info.push(b'd');
            info.extend_from_slice(&bencode_str(b"length"));
            info.extend_from_slice(format!("i{}e", 1024 + i).as_bytes());
            info.extend_from_slice(&bencode_str(b"path"));
            info.push(b'l');
            info.extend_from_slice(&bencode_str(format!("rom_{i:04}.sfc").as_bytes()));
            info.push(b'e');
            info.push(b'e');
        }
        info.push(b'e');
        info.extend_from_slice(&bencode_str(b"name"));
        info.extend_from_slice(&bencode_str(name.as_bytes()));
        info.extend_from_slice(&bencode_str(b"piece length"));
        info.extend_from_slice(b"i16384e");
        info.extend_from_slice(&bencode_str(b"pieces"));
        info.extend_from_slice(&bencode_str(&[0u8; 20]));
        info.push(b'e');

        let mut root = Vec::new();
        root.push(b'd');
        root.extend_from_slice(&bencode_str(b"announce"));
        root.extend_from_slice(&bencode_str(b"udp://tracker.opentrackr.org:1337/announce"));
        if let Some(c) = comment {
            root.extend_from_slice(&bencode_str(b"comment"));
            root.extend_from_slice(&bencode_str(c.as_bytes()));
        }
        if let Some(cb) = created_by {
            root.extend_from_slice(&bencode_str(b"created by"));
            root.extend_from_slice(&bencode_str(cb.as_bytes()));
        }
        if let Some(ts) = creation_date {
            root.extend_from_slice(&bencode_str(b"creation date"));
            root.extend_from_slice(format!("i{ts}e").as_bytes());
        }
        root.extend_from_slice(&bencode_str(b"info"));
        root.extend_from_slice(&info);
        root.push(b'e');
        root
    }

    #[test]
    fn inspect_torrent_bytes_extracts_bencode_creation_date_and_comment() {
        let raw = build_synthetic_multifile_torrent(
            "SNES-Collection",
            3,
            Some("Verified 1G1R pack"),
            Some("mktorrent 1.1"),
            Some(1_735_000_000),
        );
        let preview = TorrentEngine::inspect_torrent_bytes(&raw).unwrap();
        assert_eq!(preview.name, "SNES-Collection");
        assert_eq!(preview.files.len(), 3);
        assert_eq!(preview.creation_date, Some(1_735_000_000));
        assert_eq!(preview.comment.as_deref(), Some("Verified 1G1R pack"));
        assert_eq!(preview.created_by.as_deref(), Some("mktorrent 1.1"));
        assert_eq!(preview.trackers.len(), 1);
    }

    #[test]
    fn parse_magnet_info_extracts_hex_and_base32_btih() {
        let hex_mag = "magnet:?xt=urn:btih:0123456789ABCDEF0123456789ABCDEF01234567&dn=Test+Pack&tr=udp%3A%2F%2Ftracker.opentrackr.org%3A1337%2Fannounce";
        let (h1, dn1, tr1) = parse_magnet_info(hex_mag).unwrap();
        assert_eq!(h1, "0123456789abcdef0123456789abcdef01234567");
        assert_eq!(dn1.as_deref(), Some("Test Pack"));
        assert_eq!(tr1, vec!["udp://tracker.opentrackr.org:1337/announce"]);

        let b32_mag = "magnet:?xt=urn:btih:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA&dn=Base32Set";
        let (h2, dn2, _) = parse_magnet_info(b32_mag).unwrap();
        assert_eq!(h2, "0000000000000000000000000000000000000000");
        assert_eq!(dn2.as_deref(), Some("Base32Set"));
    }

    #[test]
    fn resolve_effective_output_folder_honors_content_layout_and_temp_path() {
        let p_sub = resolve_effective_output_folder(
            r"D:\Downloads",
            None,
            Some("Subfolder"),
            "MyPack",
            1,
        );
        assert!(p_sub.ends_with("MyPack"));

        let p_orig_single = resolve_effective_output_folder(
            r"D:\Downloads",
            None,
            Some("Original"),
            "SingleFile",
            1,
        );
        assert_eq!(p_orig_single, r"D:\Downloads");

        let p_orig_multi = resolve_effective_output_folder(
            r"D:\Downloads",
            None,
            Some("Original"),
            "MultiPack",
            5,
        );
        assert!(p_orig_multi.ends_with("MultiPack"));

        let p_no_sub = resolve_effective_output_folder(
            r"D:\Downloads",
            Some(r"E:\Incomplete"),
            Some("NoSubfolder"),
            "MultiPack",
            5,
        );
        assert_eq!(p_no_sub, r"E:\Incomplete");
    }

    #[tokio::test]
    async fn pending_mega_torrent_instant_add_file_prio_detail_and_delete() {
        struct CleanDir(PathBuf);
        impl Drop for CleanDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let temp_root = std::env::temp_dir().join(format!(
            "storm_engine_test_{}_{}",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let dl_dir = temp_root.join("downloads");
        std::fs::create_dir_all(&dl_dir).unwrap();
        let _guard = CleanDir(temp_root);

        let settings = AppSettings {
            download_dir: dl_dir.to_string_lossy().to_string(),
            enable_dht: false,
            enable_upnp: false,
            enable_lsd: false,
            listen_port: 0,
            web_enabled: false,
            ..Default::default()
        };
        let engine = TorrentEngine::new(settings, EngineMetaStore::default())
            .await
            .unwrap();

        let raw = build_synthetic_multifile_torrent(
            "MegaRomSet",
            1000,
            Some("Mega comment"),
            Some("StormBuilder"),
            Some(1_735_111_222),
        );
        let req = AddTorrentRequest {
            save_path: Some(dl_dir.to_string_lossy().to_string()),
            paused: true,
            only_files: Some(vec![1, 5, 42]),
            add_to_top_of_queue: true,
            content_layout: Some("NoSubfolder".to_string()),
            ..Default::default()
        };
        let hash = engine.add_torrent_bytes(raw, req).await.unwrap();

        // Must be pending (not in librqbit session yet), and immediately visible.
        assert!(collect_session_handles(&engine.session).is_empty());
        let list = engine.get_torrents_view();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].hash, hash);
        assert_eq!(list[0].state, "pausedDL");
        assert_eq!(list[0].file_count, 1000);
        assert!(list[0].priority > 0);

        // Update file priorities on pending mega-torrent.
        engine.set_file_priorities(&hash, &[5], 0).await.unwrap();
        engine.set_file_priorities(&hash, &[42], 7).await.unwrap();

        let detail = engine.get_torrent_detail(&hash).unwrap();
        assert_eq!(detail.files.len(), 1000);
        assert_eq!(detail.creation_date, Some(1_735_111_222));
        assert_eq!(detail.comment.as_deref(), Some("Mega comment"));
        assert!(!detail.files[0].included);
        assert!(detail.files[1].included);
        assert!(!detail.files[5].included);
        assert_eq!(detail.files[42].priority, 7);
        assert!(detail.files[42].included);

        // Delete pending torrent cleanly.
        engine.delete(&[hash.clone()], false).await.unwrap();
        assert!(engine.get_torrents_view().is_empty());
        assert!(engine.get_torrent_detail(&hash).is_none());
    }

    #[test]
    fn is_local_or_lan_url_classifies_hosts_accurately() {
        assert!(is_local_or_lan_url("http://127.0.0.1:3800"));
        assert!(is_local_or_lan_url("http://localhost:3800"));
        assert!(is_local_or_lan_url("http://[::1]:3800"));
        assert!(is_local_or_lan_url("http://0.0.0.0:3800"));
        assert!(is_local_or_lan_url("http://192.168.1.10:3800"));
        assert!(is_local_or_lan_url("http://10.0.0.5:3800"));
        assert!(is_local_or_lan_url("http://172.16.0.1:3800"));
        assert!(is_local_or_lan_url("http://172.31.255.254:3800"));
        assert!(is_local_or_lan_url("http://minerva.local:3800"));
        assert!(!is_local_or_lan_url("http://172.32.0.1:3800"));
        assert!(!is_local_or_lan_url("https://stormminerva.ru"));
        assert!(!is_local_or_lan_url("https://api.github.com"));
        assert!(!is_local_or_lan_url(""));
    }

    #[test]
    fn build_estimated_piece_states_from_file_progress_and_checking() {
        // File progress: 1st half complete (500/500), 3rd quarter half done (125/250), 4th quarter empty (0/250)
        let files = vec![(500u64, 500u64), (250u64, 125u64), (250u64, 0u64)];
        let (states, mode) = build_estimated_piece_states(&files, 625, 1000, false, PIECE_MAP_BINS);
        assert_eq!(mode, "estimated");
        assert_eq!(states.len(), PIECE_MAP_BINS);
        assert!(states[..80].iter().all(|&v| v == 2));
        assert!(states[80..120].iter().all(|&v| v == 1));
        assert!(states[120..].iter().all(|&v| v == 0));

        // Checking mode with empty file_progress: 50% checked -> 80 buckets marked 1 ("checking")
        let (chk_states, chk_mode) =
            build_estimated_piece_states(&[], 500, 1000, true, PIECE_MAP_BINS);
        assert_eq!(chk_mode, "checking");
        assert_eq!(chk_states.len(), PIECE_MAP_BINS);
        assert!(chk_states[..80].iter().all(|&v| v == 1));
        assert!(chk_states[80..].iter().all(|&v| v == 0));

        // Non-checking fallback with empty file_progress: 25% done -> 40 buckets marked 2
        let (fb_states, fb_mode) =
            build_estimated_piece_states(&[], 250, 1000, false, PIECE_MAP_BINS);
        assert_eq!(fb_mode, "estimated");
        assert_eq!(fb_states.len(), PIECE_MAP_BINS);
        assert!(fb_states[..40].iter().all(|&v| v == 2));
        assert!(fb_states[40..].iter().all(|&v| v == 0));

        // Never empty when size_bytes > 0 (even at 0 downloaded bytes)
        let (zero_states, zero_mode) =
            build_estimated_piece_states(&[], 0, 1024, false, PIECE_MAP_BINS);
        assert_eq!(zero_mode, "estimated");
        assert_eq!(zero_states.len(), PIECE_MAP_BINS);
        assert!(zero_states.iter().all(|&v| v == 0));
    }

    #[test]
    fn build_exact_piece_states_expands_and_marks_active_frontier() {
        let small_bits = vec![true, false, false, false];
        let states = build_exact_piece_states(&small_bits, PIECE_MAP_BINS, true);
        assert_eq!(states.len(), PIECE_MAP_BINS);
        assert!(states[..40].iter().all(|&v| v == 2));
        // Active downloading marks first empty bucket as 1 (in-progress frontier)
        assert_eq!(states[40], 1);
        assert!(states[41..].iter().all(|&v| v == 0));
    }

    #[test]
    fn parse_magnet_info_handles_non_ascii_safely() {
        assert!(parse_magnet_info("Привет мир").is_none());
        assert!(parse_magnet_info("magnet:?xt=абвгдеёжзий").is_none());
    }
}
