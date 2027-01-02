use std::collections::{HashMap, HashSet, VecDeque};
use std::net::{IpAddr, SocketAddr};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, AtomicU8, Ordering};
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
use librqbit::storage::StorageFactoryExt;
use librqbit::{
    AddTorrent, AddTorrentOptions, AddTorrentResponse, Api, ConnectionOptions, DhtSessionConfig,
    EncryptionMode, ListenerMode, ListenerOptions, ManagedTorrent, Session, SessionOptions,
    SessionPersistenceConfig, TorrentStatsState,
};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use tokio::sync::broadcast;
use url::Url;

use crate::automation::{self, GameModeCheck, ProcessIoSampler};
use crate::discovery::PairingStore;
use crate::flat_storage::{self, FlatModeRegistry, FlatTargetConfig, StormStorageFactory};
use crate::models::{
    AddTorrentRequest, AppSettings, CategoryInfo, CreateSourceInfo, CreateTorrentProgress,
    CreateTorrentRequest, EngineMetaStore, FullAppState, InspectFileEntry, LifetimeStats,
    LogEntry, MinervaStatus, NetworkInterfaceInfo, PortCheckResult, ReseedInfo,
    ReseedMessageInput, ReseedRequest, ReseedResult, RssAutoRule, RssFeed,
    RssRecommendation, RssStore, RuntimeStatusFlags, SmtpConfig, SmtpTestRequest, SpeedSample,
    SystemMetrics, TorrentDetailView, TorrentFileView, TorrentInspectPreview, TorrentMeta,
    TorrentPeerView, TorrentTrackerView, TorrentView, UpdateInfo, WebSeedView,
};
use crate::network_guard;
use crate::stats::StatsStore;
use crate::storage;
use crate::torrent_creator;
#[cfg(target_os = "windows")]
use crate::win_features::{self, BackupSummary};

const MAX_SPEED_HISTORY: usize = 120;
const MAX_TORRENT_SPEED_HISTORY: usize = 90;
const MAX_LOGS: usize = 500;
const PIECE_MAP_BINS: usize = 160;
const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon_128.png");
static APP_ICON_DATA_URI: OnceLock<String> = OnceLock::new();

type WebQrCacheKey = (bool, u16, String, bool);
type WebQrCacheEntry = (
    WebQrCacheKey,
    Instant,
    Option<String>,
    Option<String>,
    Option<String>,
);
static META_WRITE_SEQ: AtomicU64 = AtomicU64::new(0);

type HavesCountCache = Mutex<HashMap<String, (u64, Option<Vec<usize>>, u32, Option<Vec<usize>>)>>;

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

#[derive(Debug, Clone, Default)]
struct CachedTorrentFileMeta {
    files: Vec<String>,
    comment: Option<String>,
    created_by: Option<String>,
    creation_date: Option<i64>,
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

#[derive(Default)]
struct MinervaInboundActivity {
    last_v2_version_at: Option<Instant>,
    last_v2_version_ip: Option<IpAddr>,
    last_v2_torrents_at: Option<Instant>,
    last_v2_torrents_ip: Option<IpAddr>,
    last_explicit_minerva_at: Option<Instant>,
    last_explicit_minerva_ip: Option<IpAddr>,
}

pub struct TorrentEngine {
    pub session: Arc<Session>,
    pub settings: RwLock<AppSettings>,
    pub meta: RwLock<EngineMetaStore>,
    rt_handle: tokio::runtime::Handle,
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
    minerva_consecutive_failures: AtomicU8,
    minerva_last_connected_at: Mutex<Option<Instant>>,
    minerva_inbound: RwLock<MinervaInboundActivity>,
    minerva_last_auto_sync: Mutex<Option<Instant>>,
    update_info: RwLock<Option<UpdateInfo>>,
    sys: Mutex<System>,
    notify_tx: broadcast::Sender<()>,
    session_dl_base: AtomicU64,
    session_ul_base: AtomicU64,
    prev_session_fetched: AtomicU64,
    prev_session_uploaded: AtomicU64,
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
    stats_store: Mutex<StatsStore>,
    rss_store: RwLock<RssStore>,
    io_sampler: Mutex<ProcessIoSampler>,
    runtime_flags: RwLock<RuntimeStatusFlags>,
    create_torrent_progress: Arc<RwLock<CreateTorrentProgress>>,
    create_torrent_cancel: Arc<AtomicBool>,
    meta_dirty: AtomicBool,
    meta_counters_dirty: AtomicBool,
    last_meta_flush: Mutex<Instant>,
    last_applied_limits: Mutex<(Option<u32>, Option<u32>)>,
    last_external_ip: RwLock<Option<String>>,
    rss_refresh_in_flight: Arc<AtomicBool>,
    tracker_refresh_in_flight: Arc<AtomicBool>,
    disk_guard_toast_sent: AtomicBool,
    game_mode_check: RwLock<GameModeCheck>,
    flat_registry: FlatModeRegistry,
    explicit_recheck_hashes: RwLock<HashSet<String>>,
    preallocate_flag: Arc<AtomicBool>,
    web_qr_cache: Mutex<Option<WebQrCacheEntry>>,
    haves_count_cache: HavesCountCache,
    last_auto_snapshot: Mutex<Option<Instant>>,
    sysinfo_refresh_in_flight: Arc<AtomicBool>,
    torrent_file_meta_cache: RwLock<HashMap<String, Arc<CachedTorrentFileMeta>>>,
    stalled_since: Mutex<HashMap<String, i64>>,
    reseed_auto_in_flight: Arc<AtomicBool>,
    pub pairing: Arc<PairingStore>,
}

impl TorrentEngine {
    pub async fn new(
        mut settings: AppSettings,
        mut meta: EngineMetaStore,
    ) -> anyhow::Result<Arc<Self>> {
        let rt_handle = tokio::runtime::Handle::current();
        let mut startup_logs: Vec<(&'static str, String)> = Vec::new();

        let (mut download_dir, dl_warn) = resolve_boot_download_dir(&settings.download_dir);
        if let Some(w) = dl_warn {
            startup_logs.push(("warn", w));
        }
        if settings.download_dir.trim().is_empty() {
            settings.download_dir = download_dir.to_string_lossy().to_string();
        }
        let session_dir = storage::app_data_dir().join("session");
        let _ = storage::ensure_dir_long_path(&session_dir);
        if let Some(w) = ensure_healthy_session_json(&session_dir) {
            startup_logs.push(("warn", w));
        }
        let dht_path = storage::app_data_dir().join("dht.json");
        if let Some(w) = ensure_healthy_dht_json(&dht_path) {
            startup_logs.push(("warn", w));
        }

        let (vpn_up, vpn_ip) = network_guard::check_bound_interface(&settings.bind_interface);
        let vpn_iface_configured = !settings.bind_interface.trim().is_empty();
        let vpn_kill_switch_boot_engaged =
            vpn_iface_configured && !vpn_up && settings.vpn_kill_switch;
        if vpn_kill_switch_boot_engaged {
            startup_logs.push((
                "warn",
                format!(
                    "Bound interface '{}' is down at startup with VPN Kill Switch enabled; starting isolated (listener/DHT off) until VPN reconnects",
                    settings.bind_interface.trim()
                ),
            ));
        } else if vpn_iface_configured && !vpn_up {
            startup_logs.push((
                "warn",
                format!(
                    "Bound interface '{}' is down at startup; continuing without binding its IP",
                    settings.bind_interface.trim()
                ),
            ));
        }

        let tier1_dht = if vpn_kill_switch_boot_engaged || !settings.enable_dht {
            DhtMode::Disabled
        } else {
            DhtMode::PersistentPortZero
        };
        let tier1_port = if vpn_kill_switch_boot_engaged {
            0
        } else {
            settings.listen_port
        };

        let preallocate_flag = Arc::new(AtomicBool::new(settings.preallocate));
        let flat_registry = flat_storage::new_flat_registry();
        {
            let mut reg = flat_registry.write().unwrap_or_else(|e| e.into_inner());
            for (h, tm) in &meta.torrents {
                let save_str = tm.save_path.trim();
                if save_str.is_empty() && tm.temp_path.as_deref().unwrap_or("").trim().is_empty() {
                    continue;
                }
                let effective_out = resolve_effective_output_folder(
                    save_str,
                    tm.temp_path.as_deref(),
                    tm.content_layout.as_deref(),
                    tm.custom_name.as_deref().unwrap_or(""),
                    0,
                );
                if !effective_out.trim().is_empty() {
                    let custom_paths = extract_custom_paths_from_meta(tm);
                    reg.insert(
                        h.to_lowercase(),
                        FlatTargetConfig {
                            output_folder: PathBuf::from(effective_out),
                            flatten_files: tm.flatten_files,
                            custom_paths,
                            preallocate: settings.preallocate,
                        },
                    );
                }
            }
        }

        let mut started_tier: u8 = 1;
        let mut used_port: u16 = tier1_port;
        let mut used_dht_mode: DhtMode = tier1_dht;
        let mut used_ipv4_only: bool = settings.ipv4_only;
        let mut session_opt: Option<Arc<Session>> = None;

        // Tier 1: Full user settings (DHT always uses port: Some(0) to avoid stale Hyper-V port conflicts)
        let mut opts_t1 = build_session_options(&settings, tier1_port, tier1_dht);
        opts_t1.default_storage_factory = Some(
            StormStorageFactory::new_with_preallocate(
                flat_registry.clone(),
                preallocate_flag.clone(),
            )
            .boxed(),
        );
        match Session::new_with_opts(download_dir.clone(), opts_t1).await {
            Ok(s) => {
                session_opt = Some(s);
            }
            Err(err1) => {
                startup_logs.push((
                    "warn",
                    format!(
                        "Startup Tier 1 (full settings, port {tier1_port}) failed: {err1:#}; falling back to Tier 2 (ephemeral port 0, no proxy/blocklist/bind)"
                    ),
                ));
            }
        }

        // Tier 2: Ephemeral port 0; NEVER silently drop VPN Kill Switch binding or active Proxy (fail-closed)
        let mut safe_t2 = settings.clone();
        if !vpn_kill_switch_boot_engaged && !settings.vpn_kill_switch {
            safe_t2.bind_interface.clear();
        }
        if !settings.proxy_enabled {
            safe_t2.proxy_enabled = false;
        }
        safe_t2.ip_blocklist_enabled = false;
        if session_opt.is_none() {
            let mut opts_t2 = build_session_options(&safe_t2, 0, tier1_dht);
            opts_t2.default_storage_factory = Some(
                StormStorageFactory::new_with_preallocate(
                    flat_registry.clone(),
                    preallocate_flag.clone(),
                )
                .boxed(),
            );
            match Session::new_with_opts(download_dir.clone(), opts_t2).await {
                Ok(s) => {
                    started_tier = 2;
                    used_port = 0;
                    used_dht_mode = tier1_dht;
                    used_ipv4_only = safe_t2.ipv4_only;
                    session_opt = Some(s);
                }
                Err(err2) => {
                    startup_logs.push((
                        "warn",
                        format!(
                            "Startup Tier 2 (ephemeral port 0) failed: {err2:#}; falling back to Tier 3 (IPv4-only + ephemeral DHT)"
                        ),
                    ));
                }
            }
        }

        // Tier 3: Tier 2 + ipv4_only = true + ephemeral DHT without dht.json
        let mut safe_t3 = safe_t2;
        safe_t3.ipv4_only = true;
        if session_opt.is_none() {
            let tier3_dht = if vpn_kill_switch_boot_engaged || !settings.enable_dht {
                DhtMode::Disabled
            } else {
                DhtMode::EphemeralNoFile
            };
            let mut opts_t3 = build_session_options(&safe_t3, 0, tier3_dht);
            opts_t3.default_storage_factory = Some(
                StormStorageFactory::new_with_preallocate(
                    flat_registry.clone(),
                    preallocate_flag.clone(),
                )
                .boxed(),
            );
            match Session::new_with_opts(download_dir.clone(), opts_t3).await {
                Ok(s) => {
                    started_tier = 3;
                    used_port = 0;
                    used_dht_mode = tier3_dht;
                    used_ipv4_only = true;
                    session_opt = Some(s);
                }
                Err(err3) => {
                    startup_logs.push((
                        "warn",
                        format!(
                            "Startup Tier 3 (IPv4-only) failed: {err3:#}; falling back to Tier 4 (DHT disabled)"
                        ),
                    ));
                }
            }
        }

        // Tier 4: Tier 3 + DHT disabled (recovers if UDP/DHT sockets are blocked by firewall/AV)
        let mut safe_t4 = safe_t3;
        safe_t4.enable_dht = false;
        safe_t4.enable_upnp = false;
        safe_t4.enable_lsd = false;
        if session_opt.is_none() {
            let mut opts_t4 = build_session_options(&safe_t4, 0, DhtMode::Disabled);
            opts_t4.default_storage_factory = Some(
                StormStorageFactory::new_with_preallocate(
                    flat_registry.clone(),
                    preallocate_flag.clone(),
                )
                .boxed(),
            );
            match Session::new_with_opts(download_dir.clone(), opts_t4).await {
                Ok(s) => {
                    started_tier = 4;
                    used_port = 0;
                    used_dht_mode = DhtMode::Disabled;
                    used_ipv4_only = true;
                    session_opt = Some(s);
                }
                Err(err4) => {
                    startup_logs.push((
                        "warn",
                        format!(
                            "Startup Tier 4 (DHT disabled) failed: {err4:#}; falling back to Tier 5 (minimal safe mode)"
                        ),
                    ));
                }
            }
        }

        // Tier 5: Safe minimal mode (listen: None, dht: None, ipv4_only: true, fallback dir, session.json quarantine retry)
        let session = if let Some(s) = session_opt {
            s
        } else {
            started_tier = 5;
            used_port = 0;
            used_dht_mode = DhtMode::Disabled;
            used_ipv4_only = true;

            let safe_dl_dir = fallback_boot_download_dir();
            if safe_dl_dir != download_dir {
                startup_logs.push((
                    "warn",
                    format!(
                        "Startup Tier 5 switching boot download directory from '{}' to '{}'",
                        download_dir.display(),
                        safe_dl_dir.display()
                    ),
                ));
                download_dir = safe_dl_dir;
            }

            let build_tier5_opts = |with_persistence: bool| {
                let mut opts = build_session_options(&safe_t4, 0, DhtMode::Disabled);
                opts.default_storage_factory = Some(
                    StormStorageFactory::new_with_preallocate(
                        flat_registry.clone(),
                        preallocate_flag.clone(),
                    )
                    .boxed(),
                );
                opts.listen = None;
                opts.dht = None;
                opts.ipv4_only = true;
                opts.disable_local_service_discovery = true;
                opts.connect = None;
                opts.blocklist_url = None;
                if !with_persistence {
                    opts.persistence = None;
                }
                opts
            };

            match Session::new_with_opts(download_dir.clone(), build_tier5_opts(true)).await {
                Ok(s) => s,
                Err(err5a) => {
                    let session_file = session_dir.join("session.json");
                    if session_file.exists() {
                        if let Some(qpath) = quarantine_file(&session_file, "session") {
                            startup_logs.push((
                                "warn",
                                format!(
                                    "Startup Tier 5 failed with existing session.json ({err5a:#}); quarantined to '{}' and retrying",
                                    qpath.display()
                                ),
                            ));
                        } else {
                            let _ = std::fs::remove_file(&session_file);
                            startup_logs.push((
                                "warn",
                                format!(
                                    "Startup Tier 5 failed with existing session.json ({err5a:#}); removed broken session.json and retrying"
                                ),
                            ));
                        }
                        match Session::new_with_opts(download_dir.clone(), build_tier5_opts(true))
                            .await
                        {
                            Ok(s) => s,
                            Err(err5b) => {
                                startup_logs.push((
                                    "warn",
                                    format!(
                                        "Startup Tier 5 retry with fresh session.json failed ({err5b:#}); starting in memory-only emergency mode"
                                    ),
                                ));
                                Session::new_with_opts(download_dir.clone(), build_tier5_opts(false))
                                    .await
                                    .context(
                                        "failed to initialize librqbit Session across all 5 startup tiers",
                                    )?
                            }
                        }
                    } else {
                        startup_logs.push((
                            "warn",
                            format!(
                                "Startup Tier 5 failed ({err5a:#}); starting in memory-only emergency mode"
                            ),
                        ));
                        Session::new_with_opts(download_dir.clone(), build_tier5_opts(false))
                            .await
                            .context(
                                "failed to initialize librqbit Session across all 5 startup tiers",
                            )?
                    }
                }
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
            if flat_registry
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .get(&hash)
                .is_some_and(|c| c.flatten_files)
            {
                entry.flatten_files = true;
            }
            if entry.web_seeds.is_empty() {
                if let Some(bytes) = load_handle_torrent_bytes(&handle) {
                    let top = parse_bencode_top_level(&bytes);
                    for ws in top.web_seeds {
                        if !entry.web_seeds.contains(&ws) {
                            entry.web_seeds.push(ws);
                        }
                    }
                }
            }
            let already_done = is_finished || entry.completed_on > 0;
            initial_finished_map.insert(hash.clone(), already_done);
            if already_done {
                initial_notified.insert(hash);
            }
        }

        if migrate_categories_and_dedup_tags(&mut meta) {
            let _ = storage::save_meta_store(&meta);
            startup_logs.push((
                "info",
                "Migrated torrent categories and removed duplicate category tags".to_string(),
            ));
        }

        if vpn_kill_switch_boot_engaged {
            for handle in collect_session_handles(&session) {
                let st = handle.stats().state;
                let active = matches!(
                    st,
                    TorrentStatsState::Live | TorrentStatsState::Initializing { paused: false }
                ) || !handle.is_paused();
                if active && session.pause(&handle).await.is_ok() {
                    let hash = handle.info_hash().as_string().to_lowercase();
                    if let Some(entry) = meta.torrents.get_mut(&hash) {
                        entry.paused_by_kill_switch = true;
                    }
                }
            }
        }

        let snap = session.stats_snapshot();
        let (notify_tx, _) = broadcast::channel(64);
        let http_client = build_engine_http_client(&settings);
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

        let initial_limits = compute_limits_config(&settings);
        let initial_limits_tuple = (
            initial_limits.download_bps.map(|n| n.get()),
            initial_limits.upload_bps.map(|n| n.get()),
        );
        let initial_flags = RuntimeStatusFlags {
            schedule_mode: automation::evaluate_schedule_grid(&settings).to_string(),
            vpn_interface_up: vpn_up,
            vpn_interface_ip: vpn_ip,
            vpn_kill_switch_active: vpn_kill_switch_boot_engaged,
            floating_widget_visible: settings.floating_widget_enabled,
            ..Default::default()
        };

        let stats_store = StatsStore::load();
        let rss_store = automation::load_rss_store();
        let io_sampler = ProcessIoSampler::new();

        let engine = Arc::new(Self {
            session,
            settings: RwLock::new(settings),
            meta: RwLock::new(meta),
            rt_handle,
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
            minerva_consecutive_failures: AtomicU8::new(0),
            minerva_last_connected_at: Mutex::new(None),
            minerva_inbound: RwLock::new(MinervaInboundActivity::default()),
            minerva_last_auto_sync: Mutex::new(None),
            update_info: RwLock::new(None),
            sys: Mutex::new(sys),
            notify_tx,
            session_dl_base: AtomicU64::new(snap.counters.fetched_bytes),
            session_ul_base: AtomicU64::new(snap.counters.uploaded_bytes),
            prev_session_fetched: AtomicU64::new(snap.counters.fetched_bytes),
            prev_session_uploaded: AtomicU64::new(snap.counters.uploaded_bytes),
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
            stats_store: Mutex::new(stats_store),
            rss_store: RwLock::new(rss_store),
            io_sampler: Mutex::new(io_sampler),
            runtime_flags: RwLock::new(initial_flags),
            create_torrent_progress: Arc::new(RwLock::new(CreateTorrentProgress::default())),
            create_torrent_cancel: Arc::new(AtomicBool::new(false)),
            meta_dirty: AtomicBool::new(false),
            meta_counters_dirty: AtomicBool::new(false),
            last_meta_flush: Mutex::new(Instant::now()),
            last_applied_limits: Mutex::new(initial_limits_tuple),
            last_external_ip: RwLock::new(None),
            rss_refresh_in_flight: Arc::new(AtomicBool::new(false)),
            tracker_refresh_in_flight: Arc::new(AtomicBool::new(false)),
            disk_guard_toast_sent: AtomicBool::new(false),
            game_mode_check: RwLock::new(GameModeCheck::default()),
            flat_registry,
            explicit_recheck_hashes: RwLock::new(HashSet::new()),
            preallocate_flag,
            web_qr_cache: Mutex::new(None),
            haves_count_cache: Mutex::new(HashMap::new()),
            last_auto_snapshot: Mutex::new(None),
            sysinfo_refresh_in_flight: Arc::new(AtomicBool::new(false)),
            torrent_file_meta_cache: RwLock::new(HashMap::new()),
            stalled_since: Mutex::new(HashMap::new()),
            reseed_auto_in_flight: Arc::new(AtomicBool::new(false)),
            pairing: Arc::new(PairingStore::new_loaded()),
        });

        for (level, msg) in startup_logs {
            engine.log(level, msg);
        }
        let dht_label = match used_dht_mode {
            DhtMode::PersistentPortZero => "persistent(port=0)",
            DhtMode::EphemeralNoFile => "ephemeral(port=0)",
            DhtMode::Disabled => "disabled",
        };
        engine.log(
            "info",
            format!(
                "Session started on tier {started_tier} (listen_port={bound_port}, dht={dht_label}, ipv4_only={used_ipv4_only})"
            ),
        );

        let _ = engine.self_weak.set(Arc::downgrade(&engine));
        Self::spawn_background_ticker(Arc::downgrade(&engine));
        Ok(engine)
    }

    pub fn subscribe(&self) -> broadcast::Receiver<()> {
        self.notify_tx.subscribe()
    }

    pub fn notify_state_dirty(&self) {
        let _ = self.notify_tx.send(());
    }

    pub fn get_torrent_exists(&self, hash: &str) -> bool {
        self.has_pending_or_live(hash).is_some()
    }

    fn spawn_save_meta(snapshot: EngineMetaStore) {
        let seq = META_WRITE_SEQ.fetch_add(1, Ordering::SeqCst) + 1;
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            handle.spawn_blocking(move || {
                if seq < META_WRITE_SEQ.load(Ordering::SeqCst) {
                    return;
                }
                let _ = storage::save_meta_store_sequenced(&snapshot, seq, &META_WRITE_SEQ);
            });
        } else {
            let _ = storage::save_meta_store_sequenced(&snapshot, seq, &META_WRITE_SEQ);
        }
    }

    fn spawn_save_settings(settings: AppSettings) {
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            handle.spawn_blocking(move || {
                let _ = storage::save_settings(&settings);
            });
        } else {
            let _ = storage::save_settings(&settings);
        }
    }

    fn torrent_limits_config(dl_bps: u64, up_bps: u64) -> LimitsConfig {
        LimitsConfig {
            download_bps: NonZeroU32::new(dl_bps.min(u32::MAX as u64) as u32),
            upload_bps: NonZeroU32::new(up_bps.min(u32::MAX as u64) as u32),
        }
    }

    fn persist_meta_snapshot_async(&self, snapshot: EngineMetaStore) {
        self.meta_dirty.store(false, Ordering::Relaxed);
        self.meta_counters_dirty.store(false, Ordering::Relaxed);
        if let Ok(mut ts) = self.last_meta_flush.lock() {
            *ts = Instant::now();
        }
        Self::spawn_save_meta(snapshot);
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
            web_seeds: top_meta.web_seeds,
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
                    web_seeds: Vec::new(),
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
                    web_seeds: Vec::new(),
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
        // If a local file path was passed, load its bytes directly off the async worker.
        let p = PathBuf::from(trimmed);
        let read_local = tokio::task::spawn_blocking(move || {
            if p.exists() && p.is_file() {
                Some(std::fs::read(&p).with_context(|| format!("Failed to read torrent file {}", p.display())))
            } else {
                None
            }
        })
        .await
        .ok()
        .flatten();
        if let Some(bytes_res) = read_local {
            let bytes = bytes_res?;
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
            {
                let guard = self
                    .pending_torrents
                    .read()
                    .unwrap_or_else(|e| e.into_inner());
                if guard.contains_key(&hash) {
                    return Ok(hash);
                }
            }

            let (
                save_path,
                merged_trackers,
                seq,
                flp,
                effective_paused,
                has_custom_save_path,
                resolved_category,
                effective_content_layout,
                effective_stop_condition,
            ) = self.prepare_pending_meta_inputs(&req, &magnet_trackers, false);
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
                &display_name,
                &save_path,
                &resolved_category,
                &merged_trackers,
                &[],
                seq,
                flp,
                effective_content_layout.as_deref(),
                effective_stop_condition.as_deref(),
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
                if guard.contains_key(&hash) {
                    return Ok(hash);
                }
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

        let (opts, save_path, merged_trackers, seq, flp, effective_layout, effective_stop) =
            self.prepare_add_options(&req)?;
        let resp = self
            .session
            .add_torrent(AddTorrent::from_url(trimmed), Some(opts))
            .await
            .with_context(|| format!("Failed to add torrent from URL {trimmed}"))?;
        let handle = resp
            .into_handle()
            .context("Torrent added in list-only mode unexpectedly")?;
        if normalize_stop_condition(effective_stop.as_deref()) == Some("metadata")
            && !handle.is_paused()
        {
            let _ = self.session.pause(&handle).await;
        }
        self.finalize_added_torrent(
            &handle,
            req,
            save_path,
            merged_trackers,
            seq,
            flp,
            effective_layout,
            effective_stop,
            trimmed,
        )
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
            effective_content_layout,
            effective_stop_condition,
        ) = self.prepare_pending_meta_inputs(&req, &[], true);

        let save_backup = self
            .settings
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .save_torrent_backup_copy;
        let persisted_on_disk = if save_backup || effective_paused {
            let hash_copy = hash.clone();
            let bytes_copy = bytes.clone();
            tokio::task::spawn_blocking(move || {
                let torrents_dir = storage::app_data_dir().join("torrents");
                if storage::ensure_dir_long_path(&torrents_dir).is_ok() {
                    let dst =
                        storage::to_long_path(&torrents_dir.join(format!("{hash_copy}.torrent")));
                    storage::write_bytes_atomic(&dst, &bytes_copy).is_ok()
                } else {
                    false
                }
            })
            .await
            .unwrap_or(false)
        } else {
            false
        };

        let now = Utc::now().timestamp();
        self.store_pending_meta(
            &hash,
            &req,
            &preview.name,
            &save_path,
            &resolved_category,
            &merged_trackers,
            &preview.web_seeds,
            seq,
            flp,
            effective_content_layout.as_deref(),
            effective_stop_condition.as_deref(),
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
            source_bytes: if persisted_on_disk { None } else { Some(bytes) },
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
            if guard.contains_key(&hash) {
                return Ok(hash);
            }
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
            flatten_files_flag,
            custom_paths,
            folder_display_name,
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
                .or_else(|| pending.req.content_layout.clone())
                .or_else(|| {
                    normalize_content_layout(Some(&settings.default_content_layout))
                        .map(str::to_string)
                });
            let stop_condition = tmeta
                .and_then(|m| m.stop_condition.clone())
                .or_else(|| pending.req.stop_condition.clone())
                .or_else(|| {
                    normalize_stop_condition(Some(&settings.default_stop_condition))
                        .map(str::to_string)
                });
            let flatten_files_flag =
                tmeta.is_some_and(|m| m.flatten_files) || pending.req.flatten_files;
            let mut custom_paths = sanitize_custom_paths_map(&pending.req.renamed_files);
            if let Some(tm) = tmeta {
                for (idx, clean_rel) in extract_custom_paths_from_meta(tm) {
                    custom_paths.insert(idx, clean_rel);
                }
            }
            let folder_display_name = tmeta
                .and_then(|m| m.custom_name.clone())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| pending.name.clone());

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
                flatten_files_flag,
                custom_paths,
                folder_display_name,
            )
        };

        let effective_output_folder = resolve_effective_output_folder(
            &save_path,
            temp_path.as_deref(),
            content_layout.as_deref(),
            &folder_display_name,
            pending.files.len(),
        );
        let _ = storage::ensure_dir_long_path(Path::new(&effective_output_folder));

        let pending_rel_paths: Vec<String> = pending
            .files
            .iter()
            .map(|f| f.relative_path.clone())
            .collect();
        let effective_flatten = flatten_files_flag
            || flat_storage::should_auto_flatten_strings(
                Path::new(&effective_output_folder),
                &pending_rel_paths,
            );
        {
            let mut reg = self
                .flat_registry
                .write()
                .unwrap_or_else(|e| e.into_inner());
            reg.insert(
                hash.clone(),
                FlatTargetConfig {
                    output_folder: PathBuf::from(&effective_output_folder),
                    flatten_files: effective_flatten,
                    custom_paths: custom_paths.clone(),
                    preallocate: self.preallocate_flag.load(Ordering::Relaxed),
                },
            );
        }
        if effective_flatten && !flatten_files_flag {
            let meta_snap = {
                let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
                let updated = if let Some(entry) = meta.torrents.get_mut(&hash) {
                    entry.flatten_files = true;
                    true
                } else {
                    false
                };
                if updated {
                    Some(meta.clone())
                } else {
                    None
                }
            };
            if let Some(snap) = meta_snap {
                Self::spawn_save_meta(snap);
            }
        }

        let kill_switch_now = self
            .runtime_flags
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .vpn_kill_switch_active;
        if kill_switch_now {
            let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
            if let Some(entry) = meta.torrents.get_mut(&hash) {
                entry.paused_by_kill_switch = true;
            }
        }
        let (torrent_dl_limit, torrent_up_limit) = {
            let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
            meta.torrents
                .get(&hash)
                .map(|tm| (tm.dl_limit_bps, tm.up_limit_bps))
                .unwrap_or((0, 0))
        };
        let opts = AddTorrentOptions {
            paused: kill_switch_now,
            overwrite: true,
            output_folder: Some(effective_output_folder.clone()),
            only_files,
            trackers: if merged_trackers.is_empty() {
                None
            } else {
                Some(merged_trackers)
            },
            peer_limit: Some(peer_limit),
            ratelimits: Self::torrent_limits_config(torrent_dl_limit, torrent_up_limit),
            storage_factory: Some(
                StormStorageFactory::new_with_override_and_options(
                    self.flat_registry.clone(),
                    PathBuf::from(&effective_output_folder),
                    effective_flatten,
                    custom_paths,
                    self.preallocate_flag.load(Ordering::Relaxed),
                )
                .boxed(),
            ),
            ..Default::default()
        };

        let disk_bytes = if pending.source_bytes.is_none() && pending.source_url.is_none() {
            let hash_copy = hash.clone();
            tokio::task::spawn_blocking(move || {
                let torrents_path = storage::app_data_dir()
                    .join("torrents")
                    .join(format!("{hash_copy}.torrent"));
                Self::read_nonempty_bytes(&torrents_path).or_else(|| {
                    let session_path = storage::app_data_dir()
                        .join("session")
                        .join(format!("{hash_copy}.torrent"));
                    Self::read_nonempty_bytes(&session_path)
                })
            })
            .await
            .ok()
            .flatten()
        } else {
            None
        };

        let add_result = if let Some(bytes) = pending.source_bytes.or(disk_bytes) {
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
                        && normalize_stop_condition(stop_condition.as_deref()) == Some("metadata");
                    if removed_pending.paused || pause_on_metadata {
                        let _ = self.session.pause(&handle).await;
                    }
                    if let Some(m) = handle.metadata.load().as_ref() {
                        if let Some(only) = &removed_pending.req.only_files {
                            let selected: HashSet<usize> = only.iter().copied().collect();
                            let meta_snap = {
                                let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
                                let updated = if let Some(entry) = meta.torrents.get_mut(&hash) {
                                    for idx in 0..m.file_infos.len() {
                                        entry
                                            .file_priorities
                                            .entry(idx)
                                            .or_insert(if selected.contains(&idx) { 1 } else { 0 });
                                    }
                                    true
                                } else {
                                    false
                                };
                                if updated {
                                    Some(meta.clone())
                                } else {
                                    None
                                }
                            };
                            if let Some(snap) = meta_snap {
                                Self::spawn_save_meta(snap);
                            }
                        }
                    }
                }
            }
            Err(err) => {
                let err_msg = format!("{err:#}");
                self.log("warn", format!("Failed to start {hash}: {err_msg}"));
                let spilled_bytes = {
                    let mut guard = self
                        .pending_torrents
                        .write()
                        .unwrap_or_else(|e| e.into_inner());
                    if let Some(entry) = guard.get_mut(&hash) {
                        entry.materializing = false;
                        entry.paused = true;
                        entry.error = Some(err_msg);
                        entry.source_bytes.take()
                    } else {
                        None
                    }
                };
                if let Some(bytes) = spilled_bytes {
                    let hash_copy = hash.clone();
                    tokio::task::spawn_blocking(move || {
                        let torrents_dir = storage::app_data_dir().join("torrents");
                        if storage::ensure_dir_long_path(&torrents_dir).is_ok() {
                            let dst = storage::to_long_path(
                                &torrents_dir.join(format!("{hash_copy}.torrent")),
                            );
                            if !dst.exists() {
                                let _ = storage::write_bytes_atomic(&dst, &bytes);
                            }
                        }
                    });
                }
            }
        }
        let _ = self.notify_tx.send(());
    }

    fn prepare_pending_meta_inputs(
        &self,
        req: &AddTorrentRequest,
        extra_magnet_trackers: &[String],
        has_metadata_now: bool,
    ) -> (
        String,
        Vec<String>,
        bool,
        bool,
        bool,
        bool,
        String,
        Option<String>,
        Option<String>,
    ) {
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

        let effective_content_layout = req
            .content_layout
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(|s| {
                normalize_content_layout(Some(s))
                    .map(str::to_string)
                    .unwrap_or_else(|| s.trim().to_string())
            })
            .or_else(|| {
                normalize_content_layout(Some(&settings.default_content_layout))
                    .map(str::to_string)
            });
        let effective_stop_condition = req
            .stop_condition
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(|s| {
                normalize_stop_condition(Some(s))
                    .map(str::to_string)
                    .unwrap_or_else(|| s.trim().to_string())
            })
            .or_else(|| {
                normalize_stop_condition(Some(&settings.default_stop_condition))
                    .map(str::to_string)
            });
        let norm_stop = normalize_stop_condition(effective_stop_condition.as_deref());
        let stop_forces_pause = norm_stop == Some("added")
            || (has_metadata_now && norm_stop == Some("metadata"));
        let paused = req.paused || !settings.auto_start_torrents || stop_forces_pause;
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
            effective_content_layout,
            effective_stop_condition,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn store_pending_meta(
        &self,
        hash: &str,
        req: &AddTorrentRequest,
        torrent_name: &str,
        save_path: &str,
        resolved_category: &str,
        merged_trackers: &[String],
        extra_web_seeds: &[String],
        sequential: bool,
        first_last_piece: bool,
        effective_content_layout: Option<&str>,
        effective_stop_condition: Option<&str>,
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

        if !resolved_category.trim().is_empty() {
            register_category_if_missing(&mut meta.categories, resolved_category, save_path);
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
        strip_category_dup_tags(&mut entry.tags, &entry.category);
        entry.save_path = save_path.to_string();
        entry.sequential = sequential;
        entry.first_last_piece = first_last_piece;
        if req.add_to_top_of_queue {
            entry.priority = max_prio + 1;
        }
        if !merged_trackers.is_empty() {
            entry.extra_trackers = merged_trackers.to_vec();
        }
        for ws in extra_web_seeds.iter().chain(req.web_seeds.iter()) {
            let clean = ws.trim();
            if !clean.is_empty() && !entry.web_seeds.iter().any(|x| x == clean) {
                entry.web_seeds.push(clean.to_string());
            }
        }
        if !source_uri.is_empty() {
            entry.source_uri = source_uri.to_string();
        }
        let folder_name = req
            .rename
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(torrent_name);
        let effective_out = resolve_effective_output_folder(
            save_path,
            req.temp_path.as_deref(),
            effective_content_layout,
            folder_name,
            files.len(),
        );
        let file_rels: Vec<String> = files.iter().map(|f| f.relative_path.clone()).collect();
        let effective_flatten = req.flatten_files
            || flat_storage::should_auto_flatten_strings(Path::new(&effective_out), &file_rels);
        entry.content_layout = effective_content_layout.map(str::to_string);
        entry.flatten_files = effective_flatten;
        entry.stop_condition = effective_stop_condition.map(str::to_string);
        entry.temp_path = req.temp_path.clone();

        for (idx, new_rel) in &req.renamed_files {
            let Some(clean_path) = flat_storage::sanitize_relative_file_path(new_rel) else {
                continue;
            };
            let clean_str = clean_path.to_string_lossy().replace('\\', "/");
            entry.renamed_files.insert(idx.to_string(), clean_str.clone());
            if let Some(f) = files.get(*idx) {
                let old_rel = f.relative_path.replace('\\', "/");
                entry.renamed_files.insert(old_rel, clean_str);
            }
        }

        let custom_paths = extract_custom_paths_from_meta(entry);
        {
            let mut reg = self
                .flat_registry
                .write()
                .unwrap_or_else(|e| e.into_inner());
            reg.insert(
                hash.to_lowercase(),
                FlatTargetConfig {
                    output_folder: PathBuf::from(&effective_out),
                    flatten_files: effective_flatten,
                    custom_paths,
                    preallocate: self.preallocate_flag.load(Ordering::Relaxed),
                },
            );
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

        let meta_snap = meta.clone();
        drop(meta);
        Self::spawn_save_meta(meta_snap);
    }

    fn prepare_add_options(
        &self,
        req: &AddTorrentRequest,
    ) -> anyhow::Result<(
        AddTorrentOptions,
        String,
        Vec<String>,
        bool,
        bool,
        Option<String>,
        Option<String>,
    )> {
        let (
            save_path,
            trackers,
            sequential,
            first_last_piece,
            paused,
            _,
            _,
            effective_content_layout,
            effective_stop_condition,
        ) = self.prepare_pending_meta_inputs(req, &[], false);
        let settings = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
        let effective_out = resolve_effective_output_folder(
            &save_path,
            req.temp_path.as_deref(),
            effective_content_layout.as_deref(),
            req.rename.as_deref().unwrap_or(""),
            0,
        );
        let _ = storage::ensure_dir_long_path(Path::new(&effective_out));
        let custom_paths = sanitize_custom_paths_map(&req.renamed_files);

        let opts = AddTorrentOptions {
            paused,
            overwrite: true,
            output_folder: Some(effective_out.clone()),
            only_files: req.only_files.clone(),
            trackers: if trackers.is_empty() {
                None
            } else {
                Some(trackers.clone())
            },
            peer_limit: Some(settings.max_peers_per_torrent),
            ratelimits: Self::torrent_limits_config(0, 0),
            storage_factory: Some(
                StormStorageFactory::new_with_override_and_options(
                    self.flat_registry.clone(),
                    PathBuf::from(&effective_out),
                    req.flatten_files,
                    custom_paths,
                    self.preallocate_flag.load(Ordering::Relaxed),
                )
                .boxed(),
            ),
            ..Default::default()
        };

        Ok((
            opts,
            save_path,
            trackers,
            sequential,
            first_last_piece,
            effective_content_layout,
            effective_stop_condition,
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn finalize_added_torrent(
        &self,
        handle: &ManagedTorrentHandle,
        req: AddTorrentRequest,
        save_path: String,
        merged_trackers: Vec<String>,
        sequential: bool,
        first_last_piece: bool,
        effective_content_layout: Option<String>,
        effective_stop_condition: Option<String>,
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

        let meta_snap = {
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
            let final_cat = entry.category.clone();
            let final_save_path = save_path.clone();
            for t in clean_tags {
                if !entry.tags.contains(&t) {
                    entry.tags.push(t);
                }
            }
            strip_category_dup_tags(&mut entry.tags, &final_cat);
            entry.save_path = save_path;
            entry.sequential = sequential;
            entry.first_last_piece = first_last_piece;
            if req.add_to_top_of_queue {
                entry.priority = max_prio + 1;
            }
            if !merged_trackers.is_empty() {
                entry.extra_trackers = merged_trackers;
            }
            for ws in &req.web_seeds {
                let clean = ws.trim();
                if !clean.is_empty() && !entry.web_seeds.iter().any(|x| x == clean) {
                    entry.web_seeds.push(clean.to_string());
                }
            }
            if let Some(bytes) = load_handle_torrent_bytes(&handle) {
                let top = parse_bencode_top_level(&bytes);
                for ws in top.web_seeds {
                    if !entry.web_seeds.contains(&ws) {
                        entry.web_seeds.push(ws);
                    }
                }
            }
            if !source_uri.is_empty() {
                entry.source_uri = source_uri.to_string();
            }
            let auto_flat = handle.metadata.load().as_ref().is_some_and(|m| {
                flat_storage::should_auto_flatten_file_infos(handle.output_folder(), &m.file_infos)
            });
            let effective_flatten = req.flatten_files || auto_flat;
            entry.content_layout = effective_content_layout;
            entry.flatten_files = effective_flatten;
            entry.stop_condition = effective_stop_condition;
            entry.temp_path = req.temp_path;
            if !req.renamed_files.is_empty() {
                let meta_files: Vec<String> = handle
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
                for (idx, new_rel) in &req.renamed_files {
                    let Some(clean_path) = flat_storage::sanitize_relative_file_path(new_rel) else {
                        continue;
                    };
                    let clean_str = clean_path.to_string_lossy().replace('\\', "/");
                    entry.renamed_files.insert(idx.to_string(), clean_str.clone());
                    if let Some(orig_rel) = meta_files.get(*idx) {
                        entry.renamed_files.insert(orig_rel.clone(), clean_str);
                    }
                }
            }
            let custom_paths = extract_custom_paths_from_meta(entry);
            {
                let mut reg = self
                    .flat_registry
                    .write()
                    .unwrap_or_else(|e| e.into_inner());
                reg.insert(
                    hash.clone(),
                    FlatTargetConfig {
                        output_folder: handle.output_folder().to_path_buf(),
                        flatten_files: effective_flatten,
                        custom_paths,
                        preallocate: self.preallocate_flag.load(Ordering::Relaxed),
                    },
                );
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
            register_category_if_missing(&mut meta.categories, &final_cat, &final_save_path);
            meta.clone()
        };
        Self::spawn_save_meta(meta_snap);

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
            if let Some(bytes) = load_handle_torrent_bytes(&handle) {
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
        {
            // Snapshot honest downloaded progress before pausing so fast-resume always knows true bytes.
            let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
            for (hash, handle) in &targets {
                if let Some(entry) = meta.torrents.get_mut(hash) {
                    snapshot_handle_progress_into_meta(handle, entry);
                }
            }
        }
        let raw_handles: Vec<_> = targets.iter().map(|(_, h)| h.clone()).collect();
        let pause_errors = self.session.pause_many(&raw_handles).await;
        for (idx, err) in pause_errors {
            if let Some((hash, _)) = targets.get(idx) {
                self.log("warn", format!("Pause {hash}: {err:#}"));
            }
        }
        let pending_targets = self.resolve_pending_hashes(hashes);
        {
            let mut explicit = self
                .explicit_recheck_hashes
                .write()
                .unwrap_or_else(|e| e.into_inner());
            for (hash, _) in &targets {
                explicit.remove(&hash.to_lowercase());
            }
            for hash in &pending_targets {
                explicit.remove(&hash.to_lowercase());
            }
        }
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
                    t.force_start = false;
                    t.paused_by_queue = false;
                    t.paused_by_schedule = false;
                    t.paused_by_game_mode = false;
                    t.paused_by_disk_guard = false;
                    t.paused_by_kill_switch = false;
                }
            }
            for hash in &pending_targets {
                if let Some(t) = meta.torrents.get_mut(hash) {
                    t.force_start = false;
                    t.paused_by_queue = false;
                    t.paused_by_schedule = false;
                    t.paused_by_game_mode = false;
                    t.paused_by_disk_guard = false;
                    t.paused_by_kill_switch = false;
                }
            }
            let snap = meta.clone();
            drop(meta);
            self.persist_meta_snapshot_async(snap);
        }
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub async fn resume(&self, hashes: &[String]) -> anyhow::Result<()> {
        if self
            .runtime_flags
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .vpn_kill_switch_active
        {
            self.log(
                "warn",
                "Cannot resume torrents while VPN Kill Switch is active (bound interface is down)",
            );
            anyhow::bail!("VPN Kill Switch is active: bound network interface is down");
        }
        let targets = self.resolve_handles(hashes);
        let raw_handles: Vec<_> = targets.iter().map(|(_, h)| h.clone()).collect();
        let resume_errors = self.session.unpause_many(&raw_handles).await;
        for (idx, err) in resume_errors {
            if let Some((hash, _)) = targets.get(idx) {
                self.log("warn", format!("Resume {hash}: {err:#}"));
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
                    t.paused_by_schedule = false;
                    t.paused_by_game_mode = false;
                    t.paused_by_disk_guard = false;
                    t.paused_by_kill_switch = false;
                }
            }
            for hash in &pending_targets {
                if let Some(t) = meta.torrents.get_mut(hash) {
                    t.paused_by_queue = false;
                    t.paused_by_schedule = false;
                    t.paused_by_game_mode = false;
                    t.paused_by_disk_guard = false;
                    t.paused_by_kill_switch = false;
                }
            }
            let snap = meta.clone();
            drop(meta);
            self.persist_meta_snapshot_async(snap);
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
            let snap = meta.clone();
            drop(meta);
            self.persist_meta_snapshot_async(snap);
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
                if let Ok(mut hcache) = self.haves_count_cache.lock() {
                    for h in &removed_set {
                        hcache.remove(h);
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
                if let Ok(mut explicit) = self.explicit_recheck_hashes.write() {
                    for h in &removed_set {
                        explicit.remove(&h.to_lowercase());
                    }
                }
                if let Ok(mut fcache) = self.torrent_file_meta_cache.write() {
                    for h in &removed_set {
                        fcache.remove(&h.to_lowercase());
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
        let preallocate = self.preallocate_flag.load(Ordering::Relaxed);
        for (hash, handle) in targets {
            let norm_hash = hash.to_lowercase();
            let was_paused = handle.is_paused();
            let only_files = handle.only_files();
            let output_folder = handle.output_folder().to_string_lossy().to_string();
            let torrent_bytes = load_handle_torrent_bytes(&handle);

            let Some(bytes) = torrent_bytes else {
                self.log(
                    "warn",
                    format!("Cannot recheck {hash}: metadata is not resolved yet"),
                );
                continue;
            };
            // Validate torrent metadata BEFORE deleting the live session handle (P1-002).
            let preview = match Self::inspect_torrent_bytes(&bytes) {
                Ok(p) => p,
                Err(err) => {
                    self.log(
                        "warn",
                        format!("Cannot recheck {hash}: invalid torrent metadata ({err:#})"),
                    );
                    continue;
                }
            };

            let trackers: Vec<String> = handle
                .shared()
                .trackers
                .iter()
                .map(|u| u.to_string())
                .collect();

            let (flatten_files, custom_paths, dl_lim, up_lim, saved_cat, saved_seq) = {
                let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
                if let Some(tm) = meta.torrents.get(&norm_hash) {
                    (
                        tm.flatten_files,
                        extract_custom_paths_from_meta(tm),
                        tm.dl_limit_bps,
                        tm.up_limit_bps,
                        tm.category.clone(),
                        tm.sequential,
                    )
                } else {
                    let reg = self
                        .flat_registry
                        .read()
                        .unwrap_or_else(|e| e.into_inner());
                    let (fl, cp) = reg
                        .get(&norm_hash)
                        .map(|c| (c.flatten_files, c.custom_paths.clone()))
                        .unwrap_or((false, HashMap::new()));
                    (fl, cp, 0, 0, String::new(), false)
                }
            };

            self.explicit_recheck_hashes
                .write()
                .unwrap_or_else(|e| e.into_inner())
                .insert(norm_hash.clone());

            if let Err(err) = self
                .session
                .delete(TorrentIdOrHash::Id(handle.id()), false)
                .await
            {
                self.explicit_recheck_hashes
                    .write()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(&norm_hash);
                return Err(err)
                    .with_context(|| format!("Failed to detach torrent {hash} for recheck"));
            }

            let opts = AddTorrentOptions {
                paused: was_paused,
                overwrite: true,
                output_folder: Some(output_folder.clone()),
                only_files: only_files.clone(),
                trackers: if trackers.is_empty() {
                    None
                } else {
                    Some(trackers.clone())
                },
                ratelimits: Self::torrent_limits_config(dl_lim, up_lim),
                storage_factory: Some(
                    StormStorageFactory::new_with_override_and_options(
                        self.flat_registry.clone(),
                        PathBuf::from(&output_folder),
                        flatten_files,
                        custom_paths,
                        preallocate,
                    )
                    .boxed(),
                ),
                ..Default::default()
            };
            if let Err(err) = self
                .session
                .add_torrent(AddTorrent::from_bytes(bytes.clone()), Some(opts))
                .await
            {
                self.explicit_recheck_hashes
                    .write()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(&norm_hash);
                // Re-queue into pending_torrents so the torrent is never lost on add failure.
                let err_msg = format!("Recheck re-add failed: {err:#}");
                let pending = PendingTorrent {
                    hash: norm_hash.clone(),
                    name: preview.name,
                    save_path: output_folder,
                    total_bytes: preview.total_size_bytes,
                    files: preview.files,
                    trackers,
                    source_bytes: Some(bytes),
                    source_url: None,
                    req: AddTorrentRequest {
                        category: if saved_cat.is_empty() { None } else { Some(saved_cat) },
                        only_files,
                        sequential: saved_seq,
                        flatten_files,
                        ..Default::default()
                    },
                    paused: true,
                    materializing: false,
                    error: Some(err_msg.clone()),
                    piece_length: preview.piece_length,
                    pieces_count: preview.pieces_count,
                    comment: preview.comment,
                    created_by: preview.created_by,
                    creation_date: preview.creation_date,
                    private: preview.private,
                    added_on: Utc::now().timestamp(),
                };
                self.pending_torrents
                    .write()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(norm_hash.clone(), pending);
                self.log("error", format!("Recheck failed for {hash}: {err_msg}"));
                let _ = self.notify_tx.send(());
                return Err(err)
                    .with_context(|| format!("Failed to re-add torrent {hash} for recheck"));
            }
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

    pub fn get_reseed_info(&self, hash: &str, lang: &str) -> anyhow::Result<ReseedInfo> {
        let norm_hash = hash.trim().to_ascii_lowercase();
        let detail = self
            .get_torrent_detail(&norm_hash)
            .ok_or_else(|| anyhow::anyhow!("Torrent not found: {norm_hash}"))?;
        let settings = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
        let t = &detail.torrent;
        let tracker_urls: Vec<String> = detail.trackers.iter().map(|tr| tr.url.clone()).collect();
        let contacts = crate::reseed::extract_reseed_contacts(
            detail.comment.as_deref(),
            detail.created_by.as_deref(),
            &tracker_urls,
        );
        let remaining_bytes = t.size_bytes.saturating_sub(t.downloaded_bytes);
        let finished = t.state == "completed"
            || t.state == "seeding"
            || t.state == "stalledUP"
            || t.state == "pausedUP"
            || t.state == "forcedUP";
        let progress_pct = crate::reseed::safe_progress_pct(t.downloaded_bytes, t.size_bytes, finished);
        let use_lang = if lang.trim().is_empty() {
            settings.language.as_str()
        } else {
            lang.trim()
        };
        let (subject, body) = crate::reseed::build_reseed_message(&ReseedMessageInput {
            name: t.name.clone(),
            hash: t.hash.clone(),
            size_bytes: t.size_bytes,
            downloaded_bytes: t.downloaded_bytes,
            finished,
            seeds_connected: t.seeds_connected,
            seeds_total: t.seeds_total,
            peers_connected: t.peers_connected,
            peers_total: t.peers_total,
            magnet_uri: t.magnet_uri.clone(),
            lang: use_lang.to_string(),
        });
        let suggested_to = contacts
            .emails
            .first()
            .cloned()
            .unwrap_or_else(|| settings.reseed_default_email.trim().to_string());
        let mailto_url =
            crate::reseed::build_mailto_url(&suggested_to, &subject, &body).unwrap_or_default();
        let smtp_configured = !settings.smtp_host.trim().is_empty()
            && (!settings.smtp_from.trim().is_empty() || !settings.smtp_username.trim().is_empty());

        Ok(ReseedInfo {
            hash: t.hash.clone(),
            name: t.name.clone(),
            size_bytes: t.size_bytes,
            downloaded_bytes: t.downloaded_bytes,
            remaining_bytes,
            progress_pct,
            is_incomplete: !finished && remaining_bytes > 0,
            seeds_connected: t.seeds_connected,
            seeds_total: t.seeds_total,
            peers_connected: t.peers_connected,
            peers_total: t.peers_total,
            magnet_uri: t.magnet_uri.clone(),
            detected_emails: contacts.emails,
            detected_urls: contacts.urls,
            default_email: settings.reseed_default_email.clone(),
            suggested_to,
            subject,
            body,
            mailto_url,
            smtp_configured,
            last_reseed_signal_ts: t.last_reseed_signal_ts,
            last_reseed_email_ts: t.last_reseed_email_ts,
            cooldown_hours: settings.reseed_cooldown_hours.clamp(1, 168),
            comment: detail.comment.unwrap_or_default(),
            created_by: detail.created_by.unwrap_or_default(),
        })
    }

    pub async fn request_reseed(&self, req: ReseedRequest) -> anyhow::Result<ReseedResult> {
        let norm_hash = req.hash.trim().to_ascii_lowercase();
        let info = self.get_reseed_info(&norm_hash, &req.lang)?;
        let mode = match req.mode.trim().to_ascii_lowercase().as_str() {
            "email" => "email",
            "both" => "both",
            _ => "signal",
        };
        let now_ts = Utc::now().timestamp();
        let settings = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
        let cooldown_secs = (settings.reseed_cooldown_hours.clamp(1, 168) as i64) * 3600;

        let mut signal_sent = false;
        let mut email_sent = false;
        let mut cooldown_skipped = false;
        let mut messages: Vec<String> = Vec::new();
        let mut last_signal_ts = info.last_reseed_signal_ts;
        let mut last_email_ts = info.last_reseed_email_ts;

        if mode == "signal" || mode == "both" {
            let _ = self.reannounce(&[norm_hash.clone()]).await;
            self.boost_trackers(&[norm_hash.clone()]);
            signal_sent = true;
            last_signal_ts = now_ts;
            {
                let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
                let entry = meta.torrents.entry(norm_hash.clone()).or_insert_with(|| TorrentMeta {
                    hash: norm_hash.clone(),
                    added_on: now_ts,
                    ..Default::default()
                });
                entry.last_reseed_signal_ts = now_ts;
                self.meta_dirty.store(true, Ordering::Relaxed);
            }
            self.log(
                "info",
                format!("Reseed signal (tracker reannounce + boost) sent for {}", info.name),
            );
            messages.push("Сигнал трекерам/DHT отправлен".to_string());
        }

        let to_addr = if !req.to.trim().is_empty() {
            req.to.trim().to_string()
        } else {
            info.suggested_to.clone()
        };
        let subject = if !req.subject.trim().is_empty() {
            req.subject.trim().to_string()
        } else {
            info.subject.clone()
        };
        let body = if !req.body.trim().is_empty() {
            req.body.clone()
        } else {
            info.body.clone()
        };
        let mailto_url =
            crate::reseed::build_mailto_url(&to_addr, &subject, &body).unwrap_or_default();

        if mode == "email" || mode == "both" {
            if !req.force && last_email_ts > 0 && now_ts.saturating_sub(last_email_ts) < cooldown_secs
            {
                cooldown_skipped = true;
                messages.push("Письмо пропущено из-за антиспам-интервала".to_string());
            } else {
                if to_addr.is_empty() || !crate::reseed::is_valid_email_addr(&to_addr) {
                    return Err(anyhow::anyhow!("Укажите корректный email получателя"));
                }
                if !info.smtp_configured {
                    return Err(anyhow::anyhow!(
                        "SMTP не настроен. Укажите SMTP-сервер в Настройках -> Автоматизация или используйте mailto:"
                    ));
                }
                let smtp_cfg = SmtpConfig {
                    host: settings.smtp_host.clone(),
                    port: settings.smtp_port,
                    username: settings.smtp_username.clone(),
                    password: resolve_plaintext_proxy_password(&settings.smtp_password_enc),
                    from: settings.smtp_from.clone(),
                    tls_mode: settings.smtp_tls_mode.clone(),
                };
                crate::reseed::send_smtp_email(&smtp_cfg, &to_addr, &subject, &body).await?;
                email_sent = true;
                last_email_ts = now_ts;
                {
                    let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
                    let entry =
                        meta.torrents
                            .entry(norm_hash.clone())
                            .or_insert_with(|| TorrentMeta {
                                hash: norm_hash.clone(),
                                added_on: now_ts,
                                ..Default::default()
                            });
                    entry.last_reseed_email_ts = now_ts;
                    self.meta_dirty.store(true, Ordering::Relaxed);
                }
                self.log(
                    "info",
                    format!("Reseed request email sent to {to_addr} for {}", info.name),
                );
                messages.push(format!("Письмо отправлено на {to_addr}"));
            }
        }

        if signal_sent || email_sent {
            let snapshot = self
                .meta
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .clone();
            Self::spawn_save_meta(snapshot);
        }
        let _ = self.notify_tx.send(());

        Ok(ReseedResult {
            ok: true,
            hash: norm_hash,
            signal_sent,
            email_sent,
            cooldown_skipped,
            mailto_url,
            last_reseed_signal_ts: last_signal_ts,
            last_reseed_email_ts: last_email_ts,
            message: messages.join(" | "),
        })
    }

    pub async fn test_smtp(&self, req: SmtpTestRequest) -> anyhow::Result<String> {
        let settings = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
        let host = if req.smtp_host.trim().is_empty() {
            settings.smtp_host.clone()
        } else {
            req.smtp_host.trim().to_string()
        };
        let port = if req.smtp_port == 0 {
            settings.smtp_port
        } else {
            req.smtp_port
        };
        let username = if req.smtp_username.trim().is_empty() && req.smtp_host.trim().is_empty() {
            settings.smtp_username.clone()
        } else {
            req.smtp_username.trim().to_string()
        };
        let password = if !req.smtp_password.is_empty() {
            req.smtp_password.clone()
        } else if req.use_saved_password || !settings.smtp_password_enc.is_empty() {
            resolve_plaintext_proxy_password(&settings.smtp_password_enc)
        } else {
            String::new()
        };
        let from = if req.smtp_from.trim().is_empty() {
            if !settings.smtp_from.trim().is_empty() {
                settings.smtp_from.clone()
            } else {
                username.clone()
            }
        } else {
            req.smtp_from.trim().to_string()
        };
        let tls_mode = if req.smtp_tls_mode.trim().is_empty() {
            settings.smtp_tls_mode.clone()
        } else {
            req.smtp_tls_mode.trim().to_string()
        };
        let to = if !req.to.trim().is_empty() {
            req.to.trim().to_string()
        } else if !settings.reseed_default_email.trim().is_empty() {
            settings.reseed_default_email.trim().to_string()
        } else {
            from.clone()
        };
        if !crate::reseed::is_valid_email_addr(&to) {
            return Err(anyhow::anyhow!("Укажите корректный email получателя для теста"));
        }
        let cfg = SmtpConfig {
            host: host.clone(),
            port,
            username,
            password,
            from,
            tls_mode,
        };
        let subject = "STORM TORRENT - SMTP test";
        let body = "Тестовое письмо от STORM TORRENT: настройки SMTP работают корректно.";
        crate::reseed::send_smtp_email(&cfg, &to, subject, body).await?;
        Ok(format!("Тестовое письмо отправлено на {to} через {host}:{port}"))
    }

    async fn check_auto_reseed_stalled(&self, settings: &AppSettings, now_ts: i64) {
        if !settings.reseed_auto_signal && !settings.reseed_auto_email {
            return;
        }
        let stall_secs = (settings.reseed_stall_minutes.clamp(5, 1440) as i64) * 60;
        let cooldown_secs = (settings.reseed_cooldown_hours.clamp(1, 168) as i64) * 3600;
        let handles = collect_session_handles(&self.session);
        let mut active_hashes = HashSet::with_capacity(handles.len());
        let mut due_hashes: Vec<String> = Vec::new();

        {
            let mut stalled_map = self.stalled_since.lock().unwrap_or_else(|e| e.into_inner());
            let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
            for handle in &handles {
                let hash = handle.info_hash().as_string().to_lowercase();
                active_hashes.insert(hash.clone());
                let stats = handle.stats();
                let remaining = stats.total_bytes.saturating_sub(stats.progress_bytes);
                let live_dl = stats
                    .live
                    .as_ref()
                    .map(|l| l.download_speed.as_bytes())
                    .unwrap_or(0);
                let seeds_conn = stats
                    .live
                    .as_ref()
                    .map(|l| l.snapshot.peer_stats.live)
                    .unwrap_or(0);
                let is_stalled = !handle.is_paused()
                    && !stats.finished
                    && remaining > 0
                    && live_dl == 0
                    && seeds_conn == 0;
                if is_stalled {
                    let first_ts = *stalled_map.entry(hash.clone()).or_insert(now_ts);
                    let tmeta = meta.torrents.get(&hash);
                    let last_sig = tmeta.map(|m| m.last_reseed_signal_ts).unwrap_or(0);
                    let last_mail = tmeta.map(|m| m.last_reseed_email_ts).unwrap_or(0);
                    let sig_due = settings.reseed_auto_signal
                        && now_ts.saturating_sub(last_sig) >= cooldown_secs;
                    let mail_due = settings.reseed_auto_email
                        && now_ts.saturating_sub(last_mail) >= cooldown_secs;
                    if now_ts.saturating_sub(first_ts) >= stall_secs && (sig_due || mail_due) {
                        due_hashes.push(hash);
                    }
                } else {
                    stalled_map.remove(&hash);
                }
            }
            stalled_map.retain(|h, _| active_hashes.contains(h));
        }

        for hash in due_hashes.into_iter().take(3) {
            let Ok(info) = self.get_reseed_info(&hash, &settings.language) else {
                continue;
            };
            let sig_due = settings.reseed_auto_signal
                && now_ts.saturating_sub(info.last_reseed_signal_ts) >= cooldown_secs;
            let mail_due = settings.reseed_auto_email
                && info.smtp_configured
                && !info.suggested_to.is_empty()
                && now_ts.saturating_sub(info.last_reseed_email_ts) >= cooldown_secs;
            if !sig_due && !mail_due {
                continue;
            }
            let mode = match (sig_due, mail_due) {
                (true, true) => "both",
                (true, false) => "signal",
                (false, true) => "email",
                _ => continue,
            };
            if let Err(err) = self
                .request_reseed(ReseedRequest {
                    hash: hash.clone(),
                    mode: mode.to_string(),
                    to: info.suggested_to,
                    subject: info.subject,
                    body: info.body,
                    force: false,
                    lang: settings.language.clone(),
                })
                .await
            {
                self.log(
                    "warn",
                    format!("Auto reseed ({mode}) failed for {}: {err:#}", info.name),
                );
            }
        }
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

            let (selected, meta_snap) = {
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
                (set, meta.clone())
            };
            Self::spawn_save_meta(meta_snap);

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

        let meta_snap = {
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
            meta.clone()
        };
        Self::spawn_save_meta(meta_snap);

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
                hash: norm_hash.clone(),
                added_on: Utc::now().timestamp(),
                ..Default::default()
            });
        entry.custom_name = if clean.is_empty() {
            None
        } else {
            Some(clean.to_string())
        };
        let snap = meta.clone();
        drop(meta);
        if let Ok(mut fcache) = self.torrent_file_meta_cache.write() {
            fcache.remove(&norm_hash);
        }
        Self::spawn_save_meta(snap);
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub fn rename_file(&self, hash: &str, old_path: &str, new_path: &str) -> anyhow::Result<()> {
        let clean_old = sanitize_relative_path(old_path)?;
        let clean_new = sanitize_relative_path(new_path)?;
        let (norm_hash, base_dir, rel_files) = self.resolve_torrent_dir_and_files(hash)?;

        let mut matched_idx: Option<usize> = None;
        let mut matched_orig: Option<String> = None;
        {
            let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
            let tmeta = meta.torrents.get(&norm_hash);
            for (idx, orig_rel) in rel_files.iter().enumerate() {
                let current_rel = tmeta
                    .and_then(|tm| {
                        tm.renamed_files
                            .get(&idx.to_string())
                            .or_else(|| tm.renamed_files.get(orig_rel))
                    })
                    .map(|s| s.as_str())
                    .unwrap_or(orig_rel.as_str());
                if current_rel == clean_old || orig_rel == &clean_old {
                    matched_idx = Some(idx);
                    matched_orig = Some(orig_rel.clone());
                    break;
                }
            }
        }

        let src = storage::to_long_path(&base_dir.join(&clean_old));
        let dst = storage::to_long_path(&base_dir.join(&clean_new));
        // Pause live handle BEFORE renaming on disk so file I/O cannot race (P0-001).
        let was_running = self
            .find_handle(&norm_hash)
            .is_some_and(|(_, h)| h.pause_sync());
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
                hash: norm_hash.clone(),
                added_on: Utc::now().timestamp(),
                ..Default::default()
            });
        let key_orig = matched_orig.unwrap_or_else(|| clean_old.clone());
        entry.renamed_files.insert(key_orig, clean_new.clone());
        if let Some(idx) = matched_idx {
            entry.renamed_files.insert(idx.to_string(), clean_new);
        }
        let snap = meta.clone();
        drop(meta);
        if let Ok(mut fcache) = self.torrent_file_meta_cache.write() {
            fcache.remove(&norm_hash);
        }
        Self::spawn_save_meta(snap);
        self.schedule_reattach_live_torrent(&norm_hash, Some(!was_running));
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub fn rename_file_by_index(
        &self,
        hash: &str,
        file_idx: usize,
        new_path: &str,
    ) -> anyhow::Result<()> {
        let clean_new = sanitize_relative_path(new_path)?;
        let (norm_hash, base_dir, rel_files) = self.resolve_torrent_dir_and_files(hash)?;
        let orig_rel = rel_files
            .get(file_idx)
            .cloned()
            .with_context(|| format!("File index {file_idx} out of range for torrent {norm_hash}"))?;

        let current_rel = {
            let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
            meta.torrents
                .get(&norm_hash)
                .and_then(|tm| {
                    tm.renamed_files
                        .get(&file_idx.to_string())
                        .or_else(|| tm.renamed_files.get(&orig_rel))
                })
                .cloned()
                .unwrap_or_else(|| orig_rel.clone())
        };

        let src = storage::to_long_path(&base_dir.join(&current_rel));
        let dst = storage::to_long_path(&base_dir.join(&clean_new));
        // Pause live handle BEFORE renaming on disk so file I/O cannot race (P0-001).
        let was_running = self
            .find_handle(&norm_hash)
            .is_some_and(|(_, h)| h.pause_sync());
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
                hash: norm_hash.clone(),
                added_on: Utc::now().timestamp(),
                ..Default::default()
            });
        entry.renamed_files.insert(orig_rel, clean_new.clone());
        entry
            .renamed_files
            .insert(file_idx.to_string(), clean_new);
        let snap = meta.clone();
        drop(meta);
        if let Ok(mut fcache) = self.torrent_file_meta_cache.write() {
            fcache.remove(&norm_hash);
        }
        Self::spawn_save_meta(snap);
        self.schedule_reattach_live_torrent(&norm_hash, Some(!was_running));
        let _ = self.notify_tx.send(());
        Ok(())
    }

    fn resolve_torrent_dir_and_files(
        &self,
        hash: &str,
    ) -> anyhow::Result<(String, PathBuf, Vec<String>)> {
        if let Some((h, handle)) = self.find_handle(hash) {
            let is_flat = self
                .meta
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .torrents
                .get(&h)
                .is_some_and(|tm| tm.flatten_files);
            let raw_files: Vec<String> = handle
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
            let files = if is_flat {
                flat_storage::compute_flat_relative_strings(&raw_files)
            } else {
                raw_files
            };
            return Ok((h, handle.output_folder().to_path_buf(), files));
        }

        let norm = hash.trim().to_lowercase();
        let guard = self
            .pending_torrents
            .read()
            .unwrap_or_else(|e| e.into_inner());
        let p = guard
            .get(&norm)
            .with_context(|| format!("Torrent {hash} not found"))?;
        let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
        let tm = meta.torrents.get(&norm);
        let dir = tm
            .map(|m| m.save_path.clone())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| p.save_path.clone());
        let raw_files: Vec<String> = p
            .files
            .iter()
            .map(|f| f.relative_path.replace('\\', "/"))
            .collect();
        let files = if tm.is_some_and(|m| m.flatten_files) {
            flat_storage::compute_flat_relative_strings(&raw_files)
        } else {
            raw_files
        };
        Ok((norm, PathBuf::from(dir), files))
    }

    pub fn rename_folder(&self, hash: &str, old_path: &str, new_path: &str) -> anyhow::Result<()> {
        let clean_old = sanitize_relative_path(old_path)?;
        let clean_new = sanitize_relative_path(new_path)?;
        let (norm_hash, base_dir, rel_files) = self.resolve_torrent_dir_and_files(hash)?;
        let src = storage::to_long_path(&base_dir.join(&clean_old));
        let dst = storage::to_long_path(&base_dir.join(&clean_new));
        // Pause live handle BEFORE renaming folder on disk (P0-001).
        let was_running = self
            .find_handle(&norm_hash)
            .is_some_and(|(_, h)| h.pause_sync());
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

        let old_prefix = format!("{}/", clean_old.trim_end_matches('/'));
        let new_prefix = format!("{}/", clean_new.trim_end_matches('/'));
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        let entry = meta
            .torrents
            .entry(norm_hash.clone())
            .or_insert_with(|| TorrentMeta {
                hash: norm_hash.clone(),
                added_on: Utc::now().timestamp(),
                ..Default::default()
            });
        entry
            .renamed_files
            .insert(clean_old.clone(), clean_new.clone());
        for (idx, rel) in rel_files.into_iter().enumerate() {
            let current = entry
                .renamed_files
                .get(&idx.to_string())
                .or_else(|| entry.renamed_files.get(&rel))
                .cloned()
                .unwrap_or_else(|| rel.clone());
            if let Some(rest) = current.strip_prefix(&old_prefix) {
                let updated = format!("{new_prefix}{rest}");
                entry.renamed_files.insert(rel, updated.clone());
                entry.renamed_files.insert(idx.to_string(), updated);
            }
        }
        let snap = meta.clone();
        drop(meta);
        if let Ok(mut fcache) = self.torrent_file_meta_cache.write() {
            fcache.remove(&norm_hash);
        }
        Self::spawn_save_meta(snap);
        self.schedule_reattach_live_torrent(&norm_hash, Some(!was_running));
        let _ = self.notify_tx.send(());
        Ok(())
    }

    fn schedule_reattach_live_torrent(&self, hash: &str, was_paused_override: Option<bool>) {
        if self.find_handle(hash).is_none() {
            return;
        }
        let Some(engine) = self.self_weak.get().and_then(|w| w.upgrade()) else {
            return;
        };
        let norm_hash = hash.trim().to_lowercase();
        self.rt_handle.spawn(async move {
            engine
                .reattach_live_torrent(&norm_hash, None, was_paused_override)
                .await;
        });
    }

    async fn reattach_live_torrent(
        &self,
        hash: &str,
        new_output_folder: Option<PathBuf>,
        was_paused_override: Option<bool>,
    ) {
        let Some((norm_hash, handle)) = self.find_handle(hash) else {
            return;
        };
        let was_paused = was_paused_override.unwrap_or_else(|| handle.is_paused());
        let _ = self.session.pause(&handle).await;
        let Some(bytes) = load_handle_torrent_bytes(&handle) else {
            if !was_paused {
                let _ = self.session.unpause(&handle).await;
            }
            return;
        };
        let only_files = handle.only_files();
        let old_out = handle.output_folder().to_path_buf();
        let target_out = new_output_folder.unwrap_or(old_out);
        let target_out_str = target_out.to_string_lossy().to_string();
        let trackers: Vec<String> = handle
            .shared()
            .trackers
            .iter()
            .map(|u| u.to_string())
            .collect();
        let preallocate = self.preallocate_flag.load(Ordering::Relaxed);
        let (flatten_files, custom_paths, dl_lim, up_lim, extra_trackers, removed_trackers) = {
            let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
            if let Some(tm) = meta.torrents.get(&norm_hash) {
                (
                    tm.flatten_files,
                    extract_custom_paths_from_meta(tm),
                    tm.dl_limit_bps,
                    tm.up_limit_bps,
                    tm.extra_trackers.clone(),
                    tm.removed_trackers.clone(),
                )
            } else {
                (false, HashMap::new(), 0, 0, Vec::new(), Vec::new())
            }
        };
        let mut merged_trackers = trackers;
        merged_trackers.retain(|t| !removed_trackers.iter().any(|r| r == t));
        for t in extra_trackers {
            if !removed_trackers.iter().any(|r| r == &t) && !merged_trackers.iter().any(|x| x == &t) {
                merged_trackers.push(t);
            }
        }
        {
            let mut reg = self
                .flat_registry
                .write()
                .unwrap_or_else(|e| e.into_inner());
            reg.insert(
                norm_hash.clone(),
                FlatTargetConfig {
                    output_folder: target_out.clone(),
                    flatten_files,
                    custom_paths: custom_paths.clone(),
                    preallocate,
                },
            );
        }
        if let Err(err) = self
            .session
            .delete(TorrentIdOrHash::Id(handle.id()), false)
            .await
        {
            self.log("warn", format!("Storage re-attach detach failed for {norm_hash}: {err:#}"));
            return;
        }
        let opts = AddTorrentOptions {
            paused: was_paused,
            overwrite: true,
            output_folder: Some(target_out_str),
            only_files,
            trackers: if merged_trackers.is_empty() {
                None
            } else {
                Some(merged_trackers)
            },
            ratelimits: Self::torrent_limits_config(dl_lim, up_lim),
            storage_factory: Some(
                StormStorageFactory::new_with_override_and_options(
                    self.flat_registry.clone(),
                    target_out,
                    flatten_files,
                    custom_paths,
                    preallocate,
                )
                .boxed(),
            ),
            ..Default::default()
        };
        if let Err(err) = self
            .session
            .add_torrent(AddTorrent::from_bytes(bytes), Some(opts))
            .await
        {
            self.log("error", format!("Storage re-attach failed for {norm_hash}: {err:#}"));
        }
        let _ = self.notify_tx.send(());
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

        // Phase 1: snapshot metadata under a brief read lock, then drop lock before file I/O (P0-001).
        let move_plans: Vec<(String, PathBuf, bool, HashMap<usize, String>, Vec<(PathBuf, PathBuf)>)> = {
            let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
            targets
                .iter()
                .map(|(hash, handle)| {
                    let old_dir = handle.output_folder().to_path_buf();
                    let is_flat = meta.torrents.get(hash).is_some_and(|tm| tm.flatten_files);
                    let custom_paths = meta
                        .torrents
                        .get(hash)
                        .map(extract_custom_paths_from_meta)
                        .unwrap_or_default();
                    let mut pairs = Vec::new();
                    if old_dir != target_dir {
                        if let Some(m) = handle.metadata.load().as_ref() {
                            let base_rels: Vec<PathBuf> = if is_flat {
                                flat_storage::compute_flat_relative_names(
                                    m.file_infos.iter().map(|fi| fi.relative_filename.as_path()),
                                )
                            } else {
                                m.file_infos
                                    .iter()
                                    .map(|fi| fi.relative_filename.clone())
                                    .collect()
                            };
                            for (idx, base_rel) in base_rels.into_iter().enumerate() {
                                let rel = custom_paths
                                    .get(&idx)
                                    .and_then(|s| flat_storage::sanitize_relative_file_path(s))
                                    .unwrap_or(base_rel);
                                pairs.push((old_dir.join(&rel), target_dir.join(&rel)));
                            }
                        }
                    }
                    (hash.clone(), old_dir, is_flat, custom_paths, pairs)
                })
                .collect()
        };

        // Phase 2: pause live handles BEFORE moving files on disk without holding self.meta lock (P0-001).
        let mut reattach_hashes: Vec<(String, bool)> = Vec::new();
        let handle_map: HashMap<String, ManagedTorrentHandle> = targets.iter().cloned().collect();
        for (hash, old_dir, is_flat, custom_paths, pairs) in move_plans {
            let was_running = if old_dir != target_dir {
                handle_map.get(&hash).is_some_and(|h| h.pause_sync())
            } else {
                false
            };
            for (src_raw, dst_raw) in pairs {
                let src = storage::to_long_path(&src_raw);
                let dst = storage::to_long_path(&dst_raw);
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
            if is_flat || !custom_paths.is_empty() {
                let mut reg = self
                    .flat_registry
                    .write()
                    .unwrap_or_else(|e| e.into_inner());
                reg.insert(
                    hash.clone(),
                    FlatTargetConfig {
                        output_folder: target_dir.clone(),
                        flatten_files: is_flat,
                        custom_paths,
                        preallocate: self.preallocate_flag.load(Ordering::Relaxed),
                    },
                );
            }
            if old_dir != target_dir {
                reattach_hashes.push((hash, !was_running));
            }
        }

        // Phase 3: update metadata briefly and schedule live handle re-attach to new output_folder.
        let snap = {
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
            meta.clone()
        };
        Self::spawn_save_meta(snap);
        for (hash, was_paused) in reattach_hashes {
            if let Some(engine) = self.self_weak.get().and_then(|w| w.upgrade()) {
                let dst = target_dir.clone();
                self.rt_handle.spawn(async move {
                    engine
                        .reattach_live_torrent(&hash, Some(dst), Some(was_paused))
                        .await;
                });
            }
        }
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
        let fallback_save_path = targets
            .iter()
            .find_map(|h| {
                meta.torrents
                    .get(h)
                    .map(|t| t.save_path.trim().to_string())
                    .filter(|s| !s.is_empty())
            })
            .unwrap_or_default();
        register_category_if_missing(&mut meta.categories, &cat, &fallback_save_path);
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
            strip_category_dup_tags(&mut entry.tags, &cat);
        }
        let snap = meta.clone();
        drop(meta);
        Self::spawn_save_meta(snap);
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
        let snap = meta.clone();
        drop(meta);
        Self::spawn_save_meta(snap);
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
        Self::spawn_save_settings(updated);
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
        let snap = meta.clone();
        drop(meta);
        Self::spawn_save_meta(snap);
        let _ = self.notify_tx.send(());
    }

    pub fn create_preset_categories(&self, presets: &[(String, String)]) {
        if presets.is_empty() {
            return;
        }
        let mut changed = false;
        let meta_snap = {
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
                Some(meta.clone())
            } else {
                None
            }
        };
        if let Some(snap) = meta_snap {
            Self::spawn_save_meta(snap);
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
        let snap = meta.clone();
        drop(meta);
        Self::spawn_save_meta(snap);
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
        let snap = meta.clone();
        drop(meta);
        Self::spawn_save_meta(snap);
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
        let snap = meta.clone();
        drop(meta);
        Self::spawn_save_meta(snap);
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
        let snap = meta.clone();
        drop(meta);
        Self::spawn_save_meta(snap);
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
        let snap = meta.clone();
        drop(meta);
        Self::spawn_save_meta(snap);
        let _ = self.notify_tx.send(());
    }

    pub async fn set_force_start(&self, hashes: &[String], value: bool) {
        let targets = self.resolve_all_known_hashes(hashes);
        let mut names_to_log: Vec<String> = Vec::with_capacity(targets.len());
        {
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
                entry.force_start = value;
                if value {
                    entry.paused_by_queue = false;
                    entry.paused_by_schedule = false;
                    entry.paused_by_game_mode = false;
                }
                let disp = entry
                    .custom_name
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| self.find_handle(hash).and_then(|(_, h)| h.name()))
                    .unwrap_or_else(|| hash.clone());
                names_to_log.push(disp);
            }
            let snap = meta.clone();
            drop(meta);
            self.persist_meta_snapshot_async(snap);
        }

        let kill_switch_active = self
            .runtime_flags
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .vpn_kill_switch_active;

        if value && !kill_switch_active {
            let handles = self.resolve_handles(hashes);
            for (hash, handle) in &handles {
                let st = handle.stats().state;
                let needs_unpause = handle.is_paused()
                    || matches!(
                        st,
                        TorrentStatsState::Paused | TorrentStatsState::Initializing { paused: true }
                    );
                if needs_unpause {
                    if let Err(err) = self.session.unpause(handle).await {
                        let msg = format!("{err:#}");
                        if !msg.contains("already live") {
                            self.log("warn", format!("Force-start unpause {hash}: {msg}"));
                        }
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
            for hash in to_materialize {
                self.spawn_materialize(hash);
            }
        } else if value && kill_switch_active {
            self.log(
                "warn",
                "Force-start flag saved, but VPN Kill Switch is blocking traffic until bound interface recovers",
            );
        }

        for name in names_to_log {
            if value {
                self.log("info", format!("Force-started torrent {name}"));
            } else {
                self.log("info", format!("Disabled force-start for {name}"));
            }
        }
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
        let snap = meta.clone();
        drop(meta);
        Self::spawn_save_meta(snap);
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
        let snap = meta.clone();
        drop(meta);
        Self::spawn_save_meta(snap);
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
        let snap = meta.clone();
        drop(meta);
        Self::spawn_save_meta(snap);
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
            if !clean.is_empty() {
                entry.removed_trackers.retain(|r| r != &clean);
                if !entry.extra_trackers.contains(&clean) {
                    entry.extra_trackers.push(clean);
                }
            }
        }
        let snap = meta.clone();
        drop(meta);
        Self::spawn_save_meta(snap);
        let _ = self.notify_tx.send(());
    }

    pub fn edit_tracker(&self, hash: &str, old_url: &str, new_url: &str) -> anyhow::Result<()> {
        let old_clean = old_url.trim();
        let new_clean = new_url.trim();
        if old_clean.is_empty() || new_clean.is_empty() {
            anyhow::bail!("Tracker URL cannot be empty");
        }
        if old_clean.eq_ignore_ascii_case("[DHT]") {
            anyhow::bail!("Cannot edit virtual [DHT] tracker entry");
        }
        let norm_hash = self
            .has_pending_or_live(hash)
            .with_context(|| format!("Torrent {hash} not found"))?;
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        let entry = meta
            .torrents
            .entry(norm_hash.clone())
            .or_insert_with(|| TorrentMeta {
                hash: norm_hash,
                added_on: Utc::now().timestamp(),
                ..Default::default()
            });
        entry.extra_trackers.retain(|t| t != old_clean);
        if old_clean != new_clean && !entry.removed_trackers.iter().any(|r| r == old_clean) {
            entry.removed_trackers.push(old_clean.to_string());
        }
        entry.removed_trackers.retain(|r| r != new_clean);
        if !entry.extra_trackers.iter().any(|t| t == new_clean) {
            entry.extra_trackers.push(new_clean.to_string());
        }
        let snap = meta.clone();
        drop(meta);
        Self::spawn_save_meta(snap);
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub fn remove_tracker(&self, hash: &str, url: &str) -> anyhow::Result<()> {
        let clean = url.trim();
        if clean.is_empty() {
            anyhow::bail!("Tracker URL cannot be empty");
        }
        if clean.eq_ignore_ascii_case("[DHT]") {
            anyhow::bail!("Cannot remove virtual [DHT] tracker entry");
        }
        let norm_hash = self
            .has_pending_or_live(hash)
            .with_context(|| format!("Torrent {hash} not found"))?;
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        let entry = meta
            .torrents
            .entry(norm_hash.clone())
            .or_insert_with(|| TorrentMeta {
                hash: norm_hash,
                added_on: Utc::now().timestamp(),
                ..Default::default()
            });
        entry.extra_trackers.retain(|t| t != clean);
        if !entry.removed_trackers.iter().any(|r| r == clean) {
            entry.removed_trackers.push(clean.to_string());
        }
        let snap = meta.clone();
        drop(meta);
        Self::spawn_save_meta(snap);
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub fn add_web_seed(&self, hash: &str, url: &str) -> anyhow::Result<()> {
        let clean = url.trim();
        let parsed = Url::parse(clean)
            .with_context(|| format!("Invalid Web Seed URL: {clean}"))?;
        if !matches!(parsed.scheme(), "http" | "https") {
            anyhow::bail!("Web Seed URL must use http:// or https://");
        }
        let norm_hash = self
            .has_pending_or_live(hash)
            .with_context(|| format!("Torrent {hash} not found"))?;
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        let entry = meta
            .torrents
            .entry(norm_hash.clone())
            .or_insert_with(|| TorrentMeta {
                hash: norm_hash,
                added_on: Utc::now().timestamp(),
                ..Default::default()
            });
        if !entry.web_seeds.iter().any(|w| w == clean) {
            entry.web_seeds.push(clean.to_string());
        }
        let snap = meta.clone();
        drop(meta);
        Self::spawn_save_meta(snap);
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub fn remove_web_seed(&self, hash: &str, url: &str) -> anyhow::Result<()> {
        let clean = url.trim();
        let norm_hash = self
            .has_pending_or_live(hash)
            .with_context(|| format!("Torrent {hash} not found"))?;
        let meta_snap = {
            let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
            let updated = if let Some(entry) = meta.torrents.get_mut(&norm_hash) {
                entry.web_seeds.retain(|w| w != clean);
                true
            } else {
                false
            };
            if updated {
                Some(meta.clone())
            } else {
                None
            }
        };
        if let Some(snap) = meta_snap {
            Self::spawn_save_meta(snap);
        }
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub async fn test_web_seed(&self, url: &str) -> serde_json::Value {
        let clean = url.trim();
        let Ok(parsed) = Url::parse(clean) else {
            return serde_json::json!({
                "ok": false,
                "url": clean,
                "status_code": null,
                "message": "Invalid URL",
            });
        };
        if !matches!(parsed.scheme(), "http" | "https") {
            return serde_json::json!({
                "ok": false,
                "url": clean,
                "status_code": null,
                "message": "Web Seed URL must use http:// or https://",
            });
        }
        let client = self.http_for_url(clean);
        match client
            .head(clean)
            .timeout(Duration::from_secs(10))
            .send()
            .await
        {
            Ok(resp) => {
                let code = resp.status().as_u16();
                let ok = resp.status().is_success() || code == 206 || code == 302 || code == 301;
                let reason = resp.status().canonical_reason().unwrap_or("");
                let msg = if reason.is_empty() {
                    format!("HTTP {code}")
                } else {
                    format!("HTTP {code} {reason}")
                };
                serde_json::json!({
                    "ok": ok,
                    "url": clean,
                    "status_code": code,
                    "message": msg,
                })
            }
            Err(err) => {
                let (_, msg) = classify_reqwest_error(&err);
                serde_json::json!({
                    "ok": false,
                    "url": clean,
                    "status_code": null,
                    "message": msg,
                })
            }
        }
    }

    pub async fn refresh_tracker_list_subscription(&self) -> serde_json::Value {
        let url = self
            .settings
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .tracker_list_url
            .trim()
            .to_string();
        if url.is_empty() {
            return serde_json::json!({
                "ok": false,
                "count": 0,
                "message": "Tracker list subscription URL is empty",
            });
        }
        match network_guard::fetch_tracker_list(&self.http_client, &url).await {
            Ok(fetched) => {
                let count = fetched.len();
                let now = Utc::now().timestamp();
                let (added_count, total_count, updated_settings) = {
                    let mut s = self.settings.write().unwrap_or_else(|e| e.into_inner());
                    let mut added = 0usize;
                    for t in &fetched {
                        if !s.extra_trackers.iter().any(|existing| existing == t) {
                            s.extra_trackers.push(t.clone());
                            added += 1;
                        }
                    }
                    s.tracker_list_last_updated = now;
                    (added, s.extra_trackers.len(), s.clone())
                };
                Self::spawn_save_settings(updated_settings);
                self.log(
                    "info",
                    format!(
                        "Tracker list subscription updated: {count} fetched, {added_count} new ({total_count} total)"
                    ),
                );
                let _ = self.notify_tx.send(());
                serde_json::json!({
                    "ok": true,
                    "count": count,
                    "added": added_count,
                    "total": total_count,
                    "last_updated": now,
                    "message": format!("Loaded {count} trackers ({added_count} new)"),
                })
            }
            Err(err) => {
                let msg = format!("{err:#}");
                self.log("warn", format!("Tracker list update failed: {msg}"));
                serde_json::json!({
                    "ok": false,
                    "count": 0,
                    "message": msg,
                })
            }
        }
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
        let snap = meta.clone();
        drop(meta);
        Self::spawn_save_meta(snap);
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
        self.apply_effective_ratelimits(&updated_settings);
        Self::spawn_save_settings(updated_settings);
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
        self.apply_effective_ratelimits(&updated_settings);
        Self::spawn_save_settings(updated_settings);
        let _ = self.notify_tx.send(());
    }

    pub fn set_torrent_limits(&self, hashes: &[String], dl_bps: Option<u64>, up_bps: Option<u64>) {
        let targets = self.resolve_all_known_hashes(hashes);
        let mut applied_limits: Vec<(String, u64, u64)> = Vec::with_capacity(targets.len());
        let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
        for hash in targets {
            let entry = meta
                .torrents
                .entry(hash.clone())
                .or_insert_with(|| TorrentMeta {
                    hash: hash.clone(),
                    added_on: Utc::now().timestamp(),
                    ..Default::default()
                });
            if let Some(dl) = dl_bps {
                entry.dl_limit_bps = dl;
            }
            if let Some(up) = up_bps {
                entry.up_limit_bps = up;
            }
            applied_limits.push((hash, entry.dl_limit_bps, entry.up_limit_bps));
        }
        let snap = meta.clone();
        drop(meta);
        // Apply per-torrent rate limits immediately on live handles (P0-004).
        for (hash, dl, up) in applied_limits {
            if let Some((_, handle)) = self.find_handle(&hash) {
                let cfg = Self::torrent_limits_config(dl, up);
                handle.set_ratelimits(cfg.download_bps, cfg.upload_bps);
            }
        }
        Self::spawn_save_meta(snap);
        let _ = self.notify_tx.send(());
    }

    pub fn update_settings(&self, mut new_settings: AppSettings) -> anyhow::Result<()> {
        normalize_add_default_settings(&mut new_settings);
        new_settings.language = storage::normalize_language_code(&new_settings.language);
        new_settings.font = crate::models::normalize_font_name(&new_settings.font);
        new_settings.theme = crate::models::normalize_theme_name(&new_settings.theme);
        new_settings.nav_structure = crate::models::normalize_nav_structure(&new_settings.nav_structure);
        new_settings.icon_pack = crate::models::normalize_icon_pack(&new_settings.icon_pack);
        new_settings.layout_view = crate::models::normalize_layout_view(&new_settings.layout_view);
        new_settings.glass_blur = new_settings.glass_blur.min(28);
        new_settings.sidebar_width = new_settings.sidebar_width.clamp(224, 560);
        if new_settings.listen_port == 0 {
            new_settings.listen_port = 51413;
        }
        if new_settings.web_port < 1024 {
            new_settings.web_port = 18090;
        }
        if new_settings.proxy_port == 0 {
            new_settings.proxy_port = 1080;
        }
        new_settings.schedule_from_hour = new_settings.schedule_from_hour.min(23);
        new_settings.schedule_to_hour = new_settings.schedule_to_hour.min(23);
        new_settings.schedule_from_min = new_settings.schedule_from_min.min(59);
        new_settings.schedule_to_min = new_settings.schedule_to_min.min(59);
        new_settings.disk_guard_min_gb = new_settings.disk_guard_min_gb.clamp(1, 10000);
        new_settings.max_peers_per_torrent = new_settings.max_peers_per_torrent.clamp(10, 2000);
        new_settings.auto_task_snapshot_interval_hours =
            new_settings.auto_task_snapshot_interval_hours.clamp(1, 720);
        new_settings.auto_task_snapshot_keep = new_settings.auto_task_snapshot_keep.clamp(1, 200);
        new_settings.reseed_stall_minutes = new_settings.reseed_stall_minutes.clamp(5, 1440);
        new_settings.reseed_cooldown_hours = new_settings.reseed_cooldown_hours.clamp(1, 168);
        if new_settings.smtp_port == 0 {
            new_settings.smtp_port = match new_settings.smtp_tls_mode.trim().to_ascii_lowercase().as_str() {
                "smtps" => 465,
                "plain" => 25,
                _ => 587,
            };
        }
        let (prev_autostart, prev_minimized, appearance_changed) = {
            let cur = self.settings.read().unwrap_or_else(|e| e.into_inner());
            if new_settings.web_password.is_empty() && new_settings.web_password_set {
                new_settings.web_password = cur.web_password.clone();
            }
            if new_settings.web_pin.is_empty() && new_settings.web_pin_set {
                new_settings.web_pin = cur.web_pin.clone();
            }
            if new_settings.proxy_password_enc.is_empty() && new_settings.proxy_password_set {
                new_settings.proxy_password_enc = cur.proxy_password_enc.clone();
            }
            if new_settings.smtp_password_enc.is_empty() && new_settings.smtp_password_set {
                new_settings.smtp_password_enc = cur.smtp_password_enc.clone();
            }
            new_settings.web_password_set = !new_settings.web_password.is_empty();
            new_settings.web_pin_set = !new_settings.web_pin.is_empty();
            new_settings.proxy_password_set = !new_settings.proxy_password_enc.is_empty();
            new_settings.smtp_password_set = !new_settings.smtp_password_enc.is_empty();
            let app_changed = new_settings.appearance_changed_vs(&cur);
            (cur.start_with_windows, cur.start_minimized, app_changed)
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

        self.preallocate_flag
            .store(new_settings.preallocate, Ordering::Relaxed);
        self.apply_effective_ratelimits(&new_settings);
        if appearance_changed {
            storage::save_settings_with_appearance_sync(&new_settings)
                .map_err(|e| anyhow::anyhow!(e))?;
        } else {
            storage::save_settings(&new_settings).map_err(|e| anyhow::anyhow!(e))?;
        }

        {
            let mut flags = self
                .runtime_flags
                .write()
                .unwrap_or_else(|e| e.into_inner());
            flags.floating_widget_visible = new_settings.floating_widget_enabled;
            flags.schedule_mode = automation::evaluate_schedule_grid(&new_settings).to_string();
        }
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

    fn apply_effective_ratelimits(&self, settings: &AppSettings) {
        let (gm_active, sched_mode) = {
            let flags = self.runtime_flags.read().unwrap_or_else(|e| e.into_inner());
            (flags.game_mode_active, flags.schedule_mode.clone())
        };
        let cfg = compute_effective_limits_config(settings, gm_active, &sched_mode);
        let next = (
            cfg.download_bps.map(|n| n.get()),
            cfg.upload_bps.map(|n| n.get()),
        );
        let changed = {
            let mut last = self
                .last_applied_limits
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if *last != next {
                *last = next;
                true
            } else {
                false
            }
        };
        if changed {
            self.session.ratelimits.set_download_bps(cfg.download_bps);
            self.session.ratelimits.set_upload_bps(cfg.upload_bps);
        }
    }

    pub fn inspect_create_source(path: &Path) -> anyhow::Result<CreateSourceInfo> {
        torrent_creator::inspect_create_source(path)
    }

    pub fn rss_recommendations() -> Vec<RssRecommendation> {
        automation::rss_recommendations()
    }

    pub fn start_create_torrent(&self, req: CreateTorrentRequest) {
        self.create_torrent_cancel.store(false, Ordering::SeqCst);
        {
            let mut prog = self
                .create_torrent_progress
                .write()
                .unwrap_or_else(|e| e.into_inner());
            *prog = CreateTorrentProgress {
                active: true,
                output_path: req.output_path.clone(),
                ..Default::default()
            };
        }
        let _ = self.notify_tx.send(());

        let progress_arc = Arc::clone(&self.create_torrent_progress);
        let cancel_arc = Arc::clone(&self.create_torrent_cancel);
        let weak_opt = self.self_weak.get().cloned();
        let rt_handle = self.rt_handle.clone();

        let _ = std::thread::Builder::new()
            .name("storm-torrent-creator".to_string())
            .spawn(move || {
                #[cfg(windows)]
                unsafe {
                    use windows_sys::Win32::System::Threading::{
                        GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL,
                    };
                    let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
                }

                let res = torrent_creator::create_torrent_with_cancel(
                    &req,
                    Some(Arc::clone(&progress_arc)),
                    Some(&cancel_arc),
                );
                match res {
                    Ok((info_hash, out_path, bytes)) => {
                        if let Some(eng) = weak_opt.as_ref().and_then(|w| w.upgrade()) {
                            eng.log(
                                "info",
                                format!(
                                    "Created .torrent file: {} ({info_hash})",
                                    out_path.display()
                                ),
                            );
                            if req.start_seeding {
                                let src = PathBuf::from(req.source_path.trim());
                                let seed_dir = if src.is_dir() {
                                    src.to_string_lossy().to_string()
                                } else {
                                    src.parent()
                                        .unwrap_or_else(|| Path::new("."))
                                        .to_string_lossy()
                                        .to_string()
                                };
                                let add_req = AddTorrentRequest {
                                    urls: vec![out_path.to_string_lossy().to_string()],
                                    save_path: Some(seed_dir),
                                    paused: false,
                                    category: if req.category.trim().is_empty() {
                                        None
                                    } else {
                                        Some(req.category.clone())
                                    },
                                    tags: req.tags.clone(),
                                    web_seeds: req.web_seeds.clone(),
                                    content_layout: Some("NoSubfolder".to_string()),
                                    ..Default::default()
                                };
                                let eng_seed = Arc::clone(&eng);
                                rt_handle.spawn(async move {
                                    if let Err(err) = eng_seed.add_torrent_bytes(bytes, add_req).await
                                    {
                                        eng_seed.log(
                                            "warn",
                                            format!("Created torrent auto-seed failed: {err:#}"),
                                        );
                                    }
                                });
                            }
                            let _ = eng.notify_tx.send(());
                        }
                    }
                    Err(err) => {
                        if let Some(eng) = weak_opt.as_ref().and_then(|w| w.upgrade()) {
                            eng.log("warn", format!("Create torrent failed: {err:#}"));
                            let _ = eng.notify_tx.send(());
                        }
                    }
                }
            });
    }

    pub fn cancel_create_torrent(&self) {
        self.create_torrent_cancel.store(true, Ordering::SeqCst);
        let _ = self.notify_tx.send(());
    }

    pub fn get_rss_store(&self) -> RssStore {
        self.rss_store
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn add_rss_feed(
        &self,
        name: &str,
        url: &str,
        poll_interval_mins: u32,
    ) -> anyhow::Result<RssFeed> {
        let clean_url = url.trim();
        let parsed = Url::parse(clean_url)
            .with_context(|| format!("Invalid RSS feed URL: {clean_url}"))?;
        if !matches!(parsed.scheme(), "http" | "https") {
            anyhow::bail!("RSS feed URL must use http:// or https://");
        }
        let clean_name = if name.trim().is_empty() {
            parsed
                .host_str()
                .unwrap_or("RSS Feed")
                .to_string()
        } else {
            name.trim().to_string()
        };
        let feed = RssFeed {
            id: format!("feed_{}", Utc::now().timestamp_millis()),
            name: clean_name,
            url: clean_url.to_string(),
            enabled: true,
            poll_interval_mins: poll_interval_mins.clamp(1, 1440),
            last_checked: 0,
            last_error: String::new(),
            items: Vec::new(),
        };
        {
            let mut store = self.rss_store.write().unwrap_or_else(|e| e.into_inner());
            store.feeds.push(feed.clone());
            automation::save_rss_store(&store)?;
        }
        self.log("info", format!("Added RSS feed: {} ({clean_url})", feed.name));
        let _ = self.notify_tx.send(());
        if let Some(eng) = self.self_weak.get().and_then(|w| w.upgrade()) {
            let feed_id = feed.id.clone();
            self.rt_handle.spawn(async move {
                let _ = eng.refresh_rss_feed(Some(&feed_id)).await;
            });
        }
        Ok(feed)
    }

    pub fn remove_rss_feed(&self, id: &str) -> anyhow::Result<()> {
        let clean_id = id.trim();
        {
            let mut store = self.rss_store.write().unwrap_or_else(|e| e.into_inner());
            store.feeds.retain(|f| f.id != clean_id);
            automation::save_rss_store(&store)?;
        }
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub fn toggle_rss_feed(&self, id: &str, enabled: bool) -> anyhow::Result<()> {
        let clean_id = id.trim();
        {
            let mut store = self.rss_store.write().unwrap_or_else(|e| e.into_inner());
            if let Some(feed) = store.feeds.iter_mut().find(|f| f.id == clean_id) {
                feed.enabled = enabled;
                automation::save_rss_store(&store)?;
            } else {
                anyhow::bail!("RSS feed {clean_id} not found");
            }
        }
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub fn add_rss_rule(&self, mut rule: RssAutoRule) -> anyhow::Result<RssAutoRule> {
        if rule.id.trim().is_empty() {
            rule.id = format!("rule_{}", Utc::now().timestamp_millis());
        }
        if rule.name.trim().is_empty() {
            rule.name = if rule.must_contain.trim().is_empty() {
                "RSS Rule".to_string()
            } else {
                rule.must_contain.trim().to_string()
            };
        }
        {
            let mut store = self.rss_store.write().unwrap_or_else(|e| e.into_inner());
            store.rules.push(rule.clone());
            automation::save_rss_store(&store)?;
        }
        let _ = self.notify_tx.send(());
        Ok(rule)
    }

    pub fn update_rss_rule(&self, mut rule: RssAutoRule) -> anyhow::Result<RssAutoRule> {
        if rule.id.trim().is_empty() {
            return self.add_rss_rule(rule);
        }
        if rule.name.trim().is_empty() {
            rule.name = "RSS Rule".to_string();
        }
        {
            let mut store = self.rss_store.write().unwrap_or_else(|e| e.into_inner());
            if let Some(existing) = store.rules.iter_mut().find(|r| r.id == rule.id) {
                rule.matched_count = existing.matched_count.max(rule.matched_count);
                *existing = rule.clone();
            } else {
                store.rules.push(rule.clone());
            }
            automation::save_rss_store(&store)?;
        }
        let _ = self.notify_tx.send(());
        Ok(rule)
    }

    pub fn remove_rss_rule(&self, id: &str) -> anyhow::Result<()> {
        let clean_id = id.trim();
        {
            let mut store = self.rss_store.write().unwrap_or_else(|e| e.into_inner());
            store.rules.retain(|r| r.id != clean_id);
            automation::save_rss_store(&store)?;
        }
        let _ = self.notify_tx.send(());
        Ok(())
    }

    pub async fn refresh_rss_feed(&self, feed_id: Option<&str>) -> anyhow::Result<RssStore> {
        let targets: Vec<(String, String, String)> = {
            let store = self.rss_store.read().unwrap_or_else(|e| e.into_inner());
            store
                .feeds
                .iter()
                .filter(|f| match feed_id {
                    Some(id) if !id.trim().is_empty() => f.id == id.trim(),
                    _ => f.enabled,
                })
                .map(|f| (f.id.clone(), f.name.clone(), f.url.clone()))
                .collect()
        };

        let mut auto_add_queue: Vec<(String, String, String, AddTorrentRequest, String)> =
            Vec::new();

        for (fid, fname, furl) in targets {
            let now = Utc::now().timestamp();
            match automation::fetch_rss_feed(&self.http_client, &furl).await {
                Ok(mut items) => {
                    let rss_snap = {
                        let mut store = self.rss_store.write().unwrap_or_else(|e| e.into_inner());
                        let seen_set: HashSet<String> = store.seen_guids.iter().cloned().collect();
                        let rules_snapshot = store.rules.clone();

                        for item in &mut items {
                            if seen_set.contains(&item.guid) {
                                item.downloaded = true;
                                continue;
                            }
                            if item.link.trim().is_empty() {
                                continue;
                            }
                            for rule in &rules_snapshot {
                                if automation::rule_matches_item(rule, &fid, item) {
                                    let req = AddTorrentRequest {
                                        save_path: if rule.save_path.trim().is_empty() {
                                            None
                                        } else {
                                            Some(rule.save_path.clone())
                                        },
                                        paused: rule.paused,
                                        category: if rule.category.trim().is_empty() {
                                            None
                                        } else {
                                            Some(rule.category.clone())
                                        },
                                        tags: rule.tags.clone(),
                                        ..Default::default()
                                    };
                                    auto_add_queue.push((
                                        fid.clone(),
                                        rule.id.clone(),
                                        item.guid.clone(),
                                        req,
                                        item.link.clone(),
                                    ));
                                    item.downloaded = true;
                                    break;
                                }
                            }
                        }

                        if let Some(feed) = store.feeds.iter_mut().find(|f| f.id == fid) {
                            feed.last_checked = now;
                            feed.last_error.clear();
                            feed.items = items;
                        }
                        store.clone()
                    };
                    let _ = tokio::task::spawn_blocking(move || {
                        automation::save_rss_store(&rss_snap)
                    })
                    .await;
                }
                Err(err) => {
                    let msg = format!("{err:#}");
                    self.log("warn", format!("RSS feed '{fname}' fetch error: {msg}"));
                    let rss_snap = {
                        let mut store = self.rss_store.write().unwrap_or_else(|e| e.into_inner());
                        if let Some(feed) = store.feeds.iter_mut().find(|f| f.id == fid) {
                            feed.last_checked = now;
                            feed.last_error = msg;
                        }
                        store.clone()
                    };
                    let _ = tokio::task::spawn_blocking(move || {
                        automation::save_rss_store(&rss_snap)
                    })
                    .await;
                }
            }
        }

        for (fid, rule_id, guid, req, link) in auto_add_queue {
            match self.add_torrent_from_rss_link(&link, req).await {
                Ok(_) => {
                    let rss_snap = {
                        let mut store = self.rss_store.write().unwrap_or_else(|e| e.into_inner());
                        if !store.seen_guids.iter().any(|g| g == &guid) {
                            store.seen_guids.push(guid.clone());
                            if store.seen_guids.len() > 5000 {
                                let excess = store.seen_guids.len() - 5000;
                                store.seen_guids.drain(0..excess);
                            }
                        }
                        if let Some(rule) = store.rules.iter_mut().find(|r| r.id == rule_id) {
                            rule.matched_count = rule.matched_count.saturating_add(1);
                        }
                        if let Some(feed) = store.feeds.iter_mut().find(|f| f.id == fid) {
                            if let Some(it) = feed.items.iter_mut().find(|i| i.guid == guid) {
                                it.downloaded = true;
                            }
                        }
                        store.clone()
                    };
                    let _ = tokio::task::spawn_blocking(move || {
                        automation::save_rss_store(&rss_snap)
                    })
                    .await;
                    self.log("info", format!("RSS rule auto-added torrent from {link}"));
                }
                Err(err) => {
                    self.log("warn", format!("RSS auto-add failed for {link}: {err:#}"));
                }
            }
        }

        let _ = self.notify_tx.send(());
        Ok(self.get_rss_store())
    }

    async fn refresh_rss_due_feeds(&self) {
        let now = Utc::now().timestamp();
        let due_ids: Vec<String> = {
            let store = self.rss_store.read().unwrap_or_else(|e| e.into_inner());
            store
                .feeds
                .iter()
                .filter(|f| {
                    f.enabled
                        && now.saturating_sub(f.last_checked)
                            >= (f.poll_interval_mins.max(1) as i64) * 60
                })
                .map(|f| f.id.clone())
                .collect()
        };
        for id in due_ids {
            let _ = self.refresh_rss_feed(Some(&id)).await;
        }
    }

    async fn add_torrent_from_rss_link(
        &self,
        link: &str,
        mut req: AddTorrentRequest,
    ) -> anyhow::Result<String> {
        let trimmed = link.trim();
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("magnet:") {
            return self.add_torrent_url(trimmed, req).await;
        }
        if lower.starts_with("http://") || lower.starts_with("https://") {
            let bytes = automation::download_torrent_bytes_from_url(&self.http_client, trimmed).await?;
            if req.urls.is_empty() {
                req.urls.push(trimmed.to_string());
            }
            return self.add_torrent_bytes(bytes, req).await;
        }
        anyhow::bail!("Unsupported RSS item link (expected magnet: or http(s):// .torrent URL)")
    }

    pub async fn download_rss_item(&self, feed_id: &str, guid: &str) -> anyhow::Result<String> {
        let link = {
            let store = self.rss_store.read().unwrap_or_else(|e| e.into_inner());
            let feed = store
                .feeds
                .iter()
                .find(|f| f.id == feed_id.trim())
                .with_context(|| format!("RSS feed '{feed_id}' not found"))?;
            let item = feed
                .items
                .iter()
                .find(|i| i.guid == guid.trim())
                .with_context(|| format!("RSS item '{guid}' not found"))?;
            item.link.clone()
        };
        if link.trim().is_empty() {
            anyhow::bail!("RSS item has no torrent/magnet link");
        }
        let hash = self
            .add_torrent_from_rss_link(&link, AddTorrentRequest::default())
            .await?;
        {
            let mut store = self.rss_store.write().unwrap_or_else(|e| e.into_inner());
            if !store.seen_guids.iter().any(|g| g == guid.trim()) {
                store.seen_guids.push(guid.trim().to_string());
                if store.seen_guids.len() > 5000 {
                    let excess = store.seen_guids.len() - 5000;
                    store.seen_guids.drain(0..excess);
                }
            }
            if let Some(feed) = store.feeds.iter_mut().find(|f| f.id == feed_id.trim()) {
                if let Some(item) = feed.items.iter_mut().find(|i| i.guid == guid.trim()) {
                    item.downloaded = true;
                }
            }
            let _ = automation::save_rss_store(&store);
        }
        let _ = self.notify_tx.send(());
        Ok(hash)
    }

    pub fn list_network_interfaces(&self) -> Vec<NetworkInterfaceInfo> {
        network_guard::list_network_interfaces()
    }

    pub async fn diagnose_port(&self) -> PortCheckResult {
        let (port, bind_interface) = {
            let s = self.settings.read().unwrap_or_else(|e| e.into_inner());
            let active_p = self.active_listen_port.load(Ordering::Relaxed);
            let p = if active_p > 0 { active_p } else { s.listen_port };
            (p, s.bind_interface.clone())
        };
        let res = network_guard::diagnose_incoming_port(&self.http_client, port, &bind_interface).await;
        if !res.external_ip.trim().is_empty() {
            *self
                .last_external_ip
                .write()
                .unwrap_or_else(|e| e.into_inner()) = Some(res.external_ip.clone());
        }
        self.log("info", format!("Port diagnostic (port {port}): {}", res.message));
        let _ = self.notify_tx.send(());
        res
    }

    pub fn get_lifetime_stats(&self) -> LifetimeStats {
        let torrents = self.get_torrents_view();
        self.stats_store
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .snapshot(&torrents)
    }

    pub fn reset_lifetime_stats(&self) {
        self.stats_store
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .reset();
        self.log("info", "Lifetime statistics reset");
        let _ = self.notify_tx.send(());
    }

    pub fn set_floating_widget_visible(&self, visible: bool) {
        self.runtime_flags
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .floating_widget_visible = visible;
        let _ = self.notify_tx.send(());
    }

    pub fn get_runtime_flags(&self) -> RuntimeStatusFlags {
        self.runtime_flags
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    #[cfg(target_os = "windows")]
    pub fn build_floating_widget_snapshot(&self) -> win_features::FloatingWidgetSnapshot {
        let snap = self.session.stats_snapshot();
        let dl_bps = snap.download_speed.as_bytes();
        let up_bps = snap.upload_speed.as_bytes();

        let handles = collect_session_handles(&self.session);
        let pending_count = self
            .pending_torrents
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .len();
        let mut active_count = 0usize;
        let mut paused_count = 0usize;
        let mut peers_connected = 0usize;
        let mut dl_done = 0u64;
        let mut dl_total = 0u64;
        let mut best_dl: Option<(u64, f64, String, String)> = None;
        let mut best_ul: Option<(u64, f64, String)> = None;

        let meta_names: HashMap<String, String> = {
            let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
            meta.torrents
                .iter()
                .filter_map(|(h, m)| {
                    m.custom_name
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(|s| (h.clone(), s.to_string()))
                })
                .collect()
        };

        for handle in &handles {
            let st = handle.stats();
            if let Some(live) = &st.live {
                peers_connected =
                    peers_connected.saturating_add(live.snapshot.peer_stats.live as usize);
            }
            match st.state {
                TorrentStatsState::Live => {
                    active_count += 1;
                    let hash = handle.info_hash().as_string().to_lowercase();
                    let name = meta_names
                        .get(&hash)
                        .cloned()
                        .or_else(|| handle.name())
                        .unwrap_or(hash);
                    let pct = if st.total_bytes > 0 {
                        (st.progress_bytes as f64 / st.total_bytes as f64).clamp(0.0, 1.0)
                    } else if st.finished {
                        1.0
                    } else {
                        0.0
                    };
                    if !st.finished {
                        dl_done = dl_done.saturating_add(st.progress_bytes.min(st.total_bytes));
                        dl_total = dl_total.saturating_add(st.total_bytes);
                        let h_dl = st
                            .live
                            .as_ref()
                            .map(|l| l.download_speed.as_bytes())
                            .unwrap_or(0);
                        let remaining = st.total_bytes.saturating_sub(st.progress_bytes);
                        let eta_str = if h_dl > 0 && remaining > 0 {
                            format_widget_eta(remaining.div_ceil(h_dl))
                        } else {
                            String::new()
                        };
                        let replace = best_dl
                            .as_ref()
                            .is_none_or(|(prev_dl, prev_pct, _, _)| (h_dl, pct) > (*prev_dl, *prev_pct));
                        if replace {
                            best_dl = Some((h_dl, pct, name, eta_str));
                        }
                    } else {
                        let h_ul = st
                            .live
                            .as_ref()
                            .map(|l| l.upload_speed.as_bytes())
                            .unwrap_or(0);
                        let replace = best_ul
                            .as_ref()
                            .is_none_or(|(prev_ul, _, _)| h_ul > *prev_ul);
                        if replace {
                            best_ul = Some((h_ul, 1.0, name));
                        }
                    }
                }
                TorrentStatsState::Paused | TorrentStatsState::Initializing { paused: true } => {
                    paused_count += 1;
                }
                _ => {}
            }
        }

        let (top_torrent_name, top_torrent_progress, top_torrent_eta) =
            if let Some((_, pct, name, eta)) = best_dl {
                (name, pct, eta)
            } else if let Some((_, pct, name)) = best_ul {
                (name, pct, String::new())
            } else {
                (String::new(), 0.0, String::new())
            };

        let total_count = handles.len() + pending_count;
        let progress = if dl_total > 0 {
            (dl_done as f64 / dl_total as f64).clamp(0.0, 1.0)
        } else if total_count > 0 && active_count > 0 {
            1.0
        } else {
            0.0
        };
        let paused_all = total_count > 0 && active_count == 0 && paused_count > 0;

        let (dl_history, ul_history) = {
            let hist = self.speed_history.read().unwrap_or_else(|e| e.into_inner());
            let skip = hist.len().saturating_sub(48);
            let mut dls = Vec::with_capacity(hist.len() - skip);
            let mut uls = Vec::with_capacity(hist.len() - skip);
            for s in hist.iter().skip(skip) {
                dls.push(s.dl_bps);
                uls.push(s.up_bps);
            }
            (dls, uls)
        };

        let dht_nodes = self
            .session
            .get_dht()
            .map(|d| {
                let s = d.stats();
                s.routing_table_size + s.routing_table_size_v6
            })
            .unwrap_or(0);

        let (
            theme,
            accent,
            opacity,
            lang,
            size_mode,
            always_on_top,
            show_graph,
            show_top_torrent,
        ) = {
            let s = self.settings.read().unwrap_or_else(|e| e.into_inner());
            (
                s.theme.clone(),
                s.accent.clone(),
                s.floating_widget_opacity,
                s.language.clone(),
                normalize_widget_size(&s.floating_widget_size).to_string(),
                s.floating_widget_always_on_top,
                s.floating_widget_show_graph,
                s.floating_widget_show_top_torrent,
            )
        };
        let flags = self
            .runtime_flags
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let disk_io_text = format_disk_io(flags.disk_read_bps, flags.disk_write_bps);

        win_features::FloatingWidgetSnapshot {
            dl_speed_text: format_speed(dl_bps),
            ul_speed_text: format_speed(up_bps),
            active_count,
            total_count,
            progress,
            theme,
            accent,
            opacity,
            paused_all,
            vpn_kill_switch: flags.vpn_kill_switch_active,
            game_mode: flags.game_mode_active,
            lang,
            dl_history,
            ul_history,
            top_torrent_name,
            top_torrent_progress,
            top_torrent_eta,
            peers_connected,
            dht_nodes,
            disk_io_text,
            size_mode,
            always_on_top,
            show_graph,
            show_top_torrent,
        }
    }

    #[cfg(target_os = "windows")]
    pub fn export_full_backup(&self, archive_path: &Path) -> anyhow::Result<BackupSummary> {
        {
            let s = self.settings.read().unwrap_or_else(|e| e.into_inner());
            let _ = storage::save_settings(&s);
        }
        {
            let mut m = self.meta.write().unwrap_or_else(|e| e.into_inner());
            for handle in collect_session_handles(&self.session) {
                let hash = handle.info_hash().as_string().to_lowercase();
                if let Some(entry) = m.torrents.get_mut(&hash) {
                    snapshot_handle_progress_into_meta(&handle, entry);
                }
            }
            let _ = storage::save_meta_store(&m);
        }
        {
            let mut stats = self.stats_store.lock().unwrap_or_else(|e| e.into_inner());
            let _ = stats.save();
        }
        {
            let rss = self.rss_store.read().unwrap_or_else(|e| e.into_inner());
            let _ = automation::save_rss_store(&rss);
        }
        let summary = win_features::export_full_backup(&storage::app_data_dir(), archive_path)?;
        self.log(
            "info",
            format!(
                "Exported full backup to {} ({} files, {} torrents)",
                archive_path.display(),
                summary.files_count,
                summary.torrents_count
            ),
        );
        Ok(summary)
    }

    #[cfg(target_os = "windows")]
    pub fn import_full_backup(&self, archive_path: &Path) -> anyhow::Result<BackupSummary> {
        let summary = win_features::import_full_backup(&storage::app_data_dir(), archive_path)?;
        let reloaded_settings = storage::load_settings();
        let reloaded_meta = storage::load_meta_store();
        let reloaded_stats = StatsStore::load();
        let reloaded_rss = automation::load_rss_store();

        {
            let mut s = self.settings.write().unwrap_or_else(|e| e.into_inner());
            *s = reloaded_settings.clone();
        }
        {
            let mut m = self.meta.write().unwrap_or_else(|e| e.into_inner());
            *m = reloaded_meta;
        }
        {
            let mut st = self.stats_store.lock().unwrap_or_else(|e| e.into_inner());
            *st = reloaded_stats;
        }
        {
            let mut r = self.rss_store.write().unwrap_or_else(|e| e.into_inner());
            *r = reloaded_rss;
        }
        self.apply_effective_ratelimits(&reloaded_settings);
        self.log(
            "info",
            format!(
                "Imported full backup from {} ({} files, {} torrents)",
                archive_path.display(),
                summary.files_count,
                summary.torrents_count
            ),
        );
        let _ = self.notify_tx.send(());
        Ok(summary)
    }

    pub fn graceful_shutdown(&self) {
        storage::set_prevent_sleep(false);
        {
            let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
            for handle in collect_session_handles(&self.session) {
                let hash = handle.info_hash().as_string().to_lowercase();
                if let Some(entry) = meta.torrents.get_mut(&hash) {
                    snapshot_handle_progress_into_meta(&handle, entry);
                }
            }
            let _ = storage::save_meta_store(&meta);
            self.meta_dirty.store(false, Ordering::Relaxed);
            self.meta_counters_dirty.store(false, Ordering::Relaxed);
        }
        {
            let s = self.settings.read().unwrap_or_else(|e| e.into_inner());
            let _ = storage::save_settings(&s);
        }
        {
            let mut stats = self.stats_store.lock().unwrap_or_else(|e| e.into_inner());
            let _ = stats.flush();
        }
        {
            let rss = self.rss_store.read().unwrap_or_else(|e| e.into_inner());
            let _ = automation::save_rss_store(&rss);
        }
        self.maybe_run_auto_snapshot(true);
        let session_dir = storage::app_data_dir().join("session");
        let _ = backup_session_json(&session_dir);
    }

    fn prune_stale_per_hash_caches(&self) {
        let mut known = HashSet::new();
        for handle in collect_session_handles(&self.session) {
            known.insert(handle.info_hash().as_string().to_lowercase());
        }
        if let Ok(pending) = self.pending_torrents.read() {
            for hash in pending.keys() {
                known.insert(hash.to_ascii_lowercase());
            }
        }
        if let Ok(mut cache) = self.piece_map_cache.write() {
            cache.retain(|h, _| known.contains(h));
        }
        if let Ok(mut cache) = self.haves_count_cache.lock() {
            cache.retain(|h, _| known.contains(h));
        }
        if let Ok(mut tracker) = self.torrent_uploaded_tracker.write() {
            tracker.retain(|h, _| known.contains(h));
        }
        if let Ok(mut set) = self.notified_completed.lock() {
            set.retain(|h| known.contains(h));
        }
        if let Ok(mut map) = self.prev_torrent_finished.lock() {
            map.retain(|h, _| known.contains(h));
        }
        if let Ok(mut set) = self.explicit_recheck_hashes.write() {
            set.retain(|h| known.contains(h));
        }
        if let Ok(mut map) = self.stalled_since.lock() {
            map.retain(|h, _| known.contains(h));
        }
        if let Ok(mut reg) = self.flat_registry.write() {
            reg.retain(|h, _| known.contains(h));
        }
        if let Ok(mut pbytes) = self.peer_prev_bytes.write() {
            pbytes.retain(|(h, _), _| known.contains(h));
        }
        if let Ok(mut fcache) = self.torrent_file_meta_cache.write() {
            fcache.retain(|h, _| known.contains(h));
        }
    }

    fn collect_existing_hashes_set(&self) -> HashSet<String> {
        let mut set = HashSet::new();
        for handle in collect_session_handles(&self.session) {
            set.insert(handle.info_hash().as_string().to_lowercase());
        }
        if let Ok(pending) = self.pending_torrents.read() {
            for hash in pending.keys() {
                set.insert(hash.to_ascii_lowercase());
            }
        }
        set
    }

    fn read_nonempty_bytes(path: &Path) -> Option<Vec<u8>> {
        let long_path = storage::to_long_path(path);
        std::fs::read(&long_path).ok().filter(|b| !b.is_empty())
    }

    fn build_tasks_snapshot_payload(
        &self,
        opts: &crate::tasks_snapshot::TaskSnapshotExportOptions,
    ) -> anyhow::Result<(
        crate::tasks_snapshot::TaskSnapshotManifest,
        Vec<crate::tasks_snapshot::TaskSnapshotItemPayload>,
    )> {
        let selected_set: Option<HashSet<String>> = opts.selected_hashes.as_ref().map(|hashes| {
            hashes
                .iter()
                .map(|h| h.trim().to_ascii_lowercase())
                .filter(|h| !h.is_empty())
                .collect()
        });

        let handles = collect_session_handles(&self.session);
        let pending_map = self
            .pending_torrents
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();

        let (categories, tags, meta_torrents) = {
            let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
            let cats = if opts.include_categories_tags {
                meta.categories.clone()
            } else {
                HashMap::new()
            };
            let tags = if opts.include_categories_tags {
                meta.tags.clone()
            } else {
                Vec::new()
            };
            (cats, tags, meta.torrents.clone())
        };

        let app_dir = storage::app_data_dir();
        let session_dir = app_dir.join("session");
        let torrents_dir = app_dir.join("torrents");

        let mut seen_hashes = HashSet::new();
        let mut root_paths = Vec::new();
        let mut tasks = Vec::new();
        let mut items = Vec::new();

        for handle in handles {
            let hash = handle.info_hash().as_string().to_lowercase();
            if !crate::tasks_snapshot::is_valid_info_hash(&hash) {
                continue;
            }
            if selected_set
                .as_ref()
                .is_some_and(|sel| !sel.contains(&hash))
            {
                continue;
            }
            if !seen_hashes.insert(hash.clone()) {
                continue;
            }

            let stats = handle.stats();
            let tmeta = meta_torrents.get(&hash);
            let torrent_bytes = handle
                .metadata
                .load()
                .as_ref()
                .map(|m| m.torrent_bytes().to_vec())
                .filter(|b| !b.is_empty())
                .or_else(|| {
                    pending_map
                        .get(&hash)
                        .and_then(|p| p.source_bytes.clone())
                        .filter(|b| !b.is_empty())
                })
                .or_else(|| {
                    Self::read_nonempty_bytes(&session_dir.join(format!("{hash}.torrent")))
                })
                .or_else(|| {
                    Self::read_nonempty_bytes(&torrents_dir.join(format!("{hash}.torrent")))
                });

            let bitv_bytes = if opts.include_bitv {
                Self::read_nonempty_bytes(&session_dir.join(format!("{hash}.bitv")))
            } else {
                None
            };

            let name = handle
                .name()
                .filter(|s| !s.trim().is_empty())
                .or_else(|| tmeta.and_then(|m| m.custom_name.clone()))
                .unwrap_or_else(|| hash.clone());
            let effective_output_folder =
                handle.shared().output_folder().to_string_lossy().to_string();
            let save_path = tmeta
                .map(|m| m.save_path.clone())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| effective_output_folder.clone());

            let mut trackers = Vec::new();
            if let Some(tm) = tmeta {
                for tr in &tm.extra_trackers {
                    let clean = tr.trim();
                    if !clean.is_empty() && !trackers.iter().any(|x| x == clean) {
                        trackers.push(clean.to_string());
                    }
                }
            }
            for tr in &handle.shared().trackers {
                let s = tr.as_str();
                if !s.is_empty() && !trackers.iter().any(|x| x == s) {
                    trackers.push(s.to_string());
                }
            }

            let raw_uri = tmeta.map(|m| m.source_uri.trim().to_string()).unwrap_or_default();
            let source_uri = if raw_uri.to_ascii_lowercase().starts_with("magnet:") {
                raw_uri
            } else {
                crate::tasks_snapshot::build_magnet_uri(&hash, &name, &trackers)
            };

            let total_size_bytes = if stats.total_bytes > 0 {
                stats.total_bytes
            } else {
                tmeta.map(|m| m.last_size_bytes).unwrap_or(0)
            };
            let is_initializing = matches!(stats.state, TorrentStatsState::Initializing { .. });
            let mut last_downloaded_bytes = if is_initializing {
                tmeta.map(|m| m.last_downloaded_bytes).unwrap_or(0)
            } else {
                stats.progress_bytes
            };
            if total_size_bytes > 0 {
                last_downloaded_bytes = last_downloaded_bytes.min(total_size_bytes);
            }
            let last_pieces_count = handle
                .metadata
                .load()
                .as_ref()
                .map(|m| m.info.lengths().total_pieces() as usize)
                .unwrap_or_else(|| tmeta.map(|m| m.last_pieces_count).unwrap_or(0));
            let last_pieces_completed = tmeta
                .map(|m| m.last_pieces_completed)
                .unwrap_or(0)
                .min(last_pieces_count);
            let progress_pct = if total_size_bytes > 0 {
                ((last_downloaded_bytes as f64 / total_size_bytes as f64) * 100.0).clamp(0.0, 100.0)
            } else if stats.finished {
                100.0
            } else {
                0.0
            };

            let was_paused = handle.is_paused()
                || matches!(
                    stats.state,
                    TorrentStatsState::Paused | TorrentStatsState::Initializing { paused: true }
                );

            root_paths.push(save_path.clone());
            root_paths.push(effective_output_folder.clone());

            let entry = crate::tasks_snapshot::TaskSnapshotEntry {
                hash,
                name,
                custom_name: tmeta.and_then(|m| m.custom_name.clone()),
                has_torrent_file: torrent_bytes.as_ref().is_some_and(|b| !b.is_empty()),
                has_bitv: bitv_bytes.as_ref().is_some_and(|b| !b.is_empty()),
                source_uri,
                save_path,
                effective_output_folder,
                temp_path: tmeta.and_then(|m| m.temp_path.clone()),
                content_layout: tmeta.and_then(|m| m.content_layout.clone()),
                flatten_files: tmeta.is_some_and(|m| m.flatten_files),
                renamed_files: tmeta.map(|m| m.renamed_files.clone()).unwrap_or_default(),
                category: tmeta.map(|m| m.category.clone()).unwrap_or_default(),
                tags: tmeta.map(|m| m.tags.clone()).unwrap_or_default(),
                file_priorities: tmeta.map(|m| m.file_priorities.clone()).unwrap_or_default(),
                only_files: handle.only_files(),
                was_paused,
                force_start: tmeta.is_some_and(|m| m.force_start),
                priority: tmeta.map(|m| m.priority).unwrap_or(0),
                sequential: tmeta.is_some_and(|m| m.sequential),
                first_last_piece: tmeta.is_some_and(|m| m.first_last_piece),
                stop_condition: tmeta.and_then(|m| m.stop_condition.clone()),
                dl_limit_bps: tmeta.map(|m| m.dl_limit_bps).unwrap_or(0),
                up_limit_bps: tmeta.map(|m| m.up_limit_bps).unwrap_or(0),
                extra_trackers: tmeta.map(|m| m.extra_trackers.clone()).unwrap_or_default(),
                removed_trackers: tmeta.map(|m| m.removed_trackers.clone()).unwrap_or_default(),
                web_seeds: tmeta.map(|m| m.web_seeds.clone()).unwrap_or_default(),
                added_on: tmeta.map(|m| m.added_on).unwrap_or(0),
                completed_on: tmeta.map(|m| m.completed_on).unwrap_or(0),
                seed_time_secs: tmeta.map(|m| m.seed_time_secs).unwrap_or(0),
                active_download_secs: tmeta.map(|m| m.active_download_secs).unwrap_or(0),
                total_size_bytes,
                last_downloaded_bytes,
                last_pieces_completed,
                last_pieces_count,
                progress_pct,
            };
            tasks.push(entry.clone());
            items.push(crate::tasks_snapshot::TaskSnapshotItemPayload {
                entry,
                torrent_bytes,
                bitv_bytes,
            });
        }

        for (raw_hash, pending) in &pending_map {
            let hash = raw_hash.trim().to_ascii_lowercase();
            if !crate::tasks_snapshot::is_valid_info_hash(&hash) {
                continue;
            }
            if selected_set
                .as_ref()
                .is_some_and(|sel| !sel.contains(&hash))
            {
                continue;
            }
            if !seen_hashes.insert(hash.clone()) {
                continue;
            }

            let tmeta = meta_torrents.get(&hash);
            let torrent_bytes = pending
                .source_bytes
                .clone()
                .filter(|b| !b.is_empty())
                .or_else(|| {
                    Self::read_nonempty_bytes(&session_dir.join(format!("{hash}.torrent")))
                })
                .or_else(|| {
                    Self::read_nonempty_bytes(&torrents_dir.join(format!("{hash}.torrent")))
                });
            let bitv_bytes = if opts.include_bitv {
                Self::read_nonempty_bytes(&session_dir.join(format!("{hash}.bitv")))
            } else {
                None
            };

            let name = if !pending.name.trim().is_empty() {
                pending.name.clone()
            } else {
                tmeta
                    .and_then(|m| m.custom_name.clone())
                    .unwrap_or_else(|| hash.clone())
            };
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
            let folder_display_name = tmeta
                .and_then(|m| m.custom_name.clone())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| name.clone());
            let effective_output_folder = resolve_effective_output_folder(
                &save_path,
                temp_path.as_deref(),
                content_layout.as_deref(),
                &folder_display_name,
                pending.files.len(),
            );

            let mut trackers = pending.trackers.clone();
            if let Some(tm) = tmeta {
                for tr in &tm.extra_trackers {
                    let clean = tr.trim();
                    if !clean.is_empty() && !trackers.iter().any(|x| x == clean) {
                        trackers.push(clean.to_string());
                    }
                }
            }
            let raw_uri = tmeta
                .map(|m| m.source_uri.trim().to_string())
                .filter(|s| !s.is_empty())
                .or_else(|| pending.source_url.clone())
                .unwrap_or_default();
            let source_uri = if raw_uri.to_ascii_lowercase().starts_with("magnet:") {
                raw_uri
            } else {
                crate::tasks_snapshot::build_magnet_uri(&hash, &name, &trackers)
            };

            let total_size_bytes = if pending.total_bytes > 0 {
                pending.total_bytes
            } else {
                tmeta.map(|m| m.last_size_bytes).unwrap_or(0)
            };
            let last_downloaded_bytes = tmeta.map(|m| m.last_downloaded_bytes).unwrap_or(0);
            let last_pieces_count = if pending.pieces_count > 0 {
                pending.pieces_count
            } else {
                tmeta.map(|m| m.last_pieces_count).unwrap_or(0)
            };
            let last_pieces_completed = tmeta
                .map(|m| m.last_pieces_completed)
                .unwrap_or(0)
                .min(last_pieces_count);
            let progress_pct = if total_size_bytes > 0 {
                ((last_downloaded_bytes as f64 / total_size_bytes as f64) * 100.0).clamp(0.0, 100.0)
            } else {
                0.0
            };

            root_paths.push(save_path.clone());
            root_paths.push(effective_output_folder.clone());

            let entry = crate::tasks_snapshot::TaskSnapshotEntry {
                hash,
                name,
                custom_name: tmeta.and_then(|m| m.custom_name.clone()),
                has_torrent_file: torrent_bytes.as_ref().is_some_and(|b| !b.is_empty()),
                has_bitv: bitv_bytes.as_ref().is_some_and(|b| !b.is_empty()),
                source_uri,
                save_path,
                effective_output_folder,
                temp_path,
                content_layout,
                flatten_files: tmeta.is_some_and(|m| m.flatten_files) || pending.req.flatten_files,
                renamed_files: tmeta.map(|m| m.renamed_files.clone()).unwrap_or_default(),
                category: tmeta.map(|m| m.category.clone()).unwrap_or_default(),
                tags: tmeta.map(|m| m.tags.clone()).unwrap_or_default(),
                file_priorities: tmeta.map(|m| m.file_priorities.clone()).unwrap_or_default(),
                only_files: pending.req.only_files.clone(),
                was_paused: pending.paused,
                force_start: tmeta.is_some_and(|m| m.force_start),
                priority: tmeta.map(|m| m.priority).unwrap_or(0),
                sequential: tmeta.is_some_and(|m| m.sequential) || pending.req.sequential,
                first_last_piece: tmeta.is_some_and(|m| m.first_last_piece)
                    || pending.req.first_last_piece,
                stop_condition: tmeta
                    .and_then(|m| m.stop_condition.clone())
                    .or_else(|| pending.req.stop_condition.clone()),
                dl_limit_bps: tmeta.map(|m| m.dl_limit_bps).unwrap_or(0),
                up_limit_bps: tmeta.map(|m| m.up_limit_bps).unwrap_or(0),
                extra_trackers: tmeta.map(|m| m.extra_trackers.clone()).unwrap_or_default(),
                removed_trackers: tmeta.map(|m| m.removed_trackers.clone()).unwrap_or_default(),
                web_seeds: tmeta.map(|m| m.web_seeds.clone()).unwrap_or_default(),
                added_on: tmeta.map(|m| m.added_on).unwrap_or(pending.added_on),
                completed_on: tmeta.map(|m| m.completed_on).unwrap_or(0),
                seed_time_secs: tmeta.map(|m| m.seed_time_secs).unwrap_or(0),
                active_download_secs: tmeta.map(|m| m.active_download_secs).unwrap_or(0),
                total_size_bytes,
                last_downloaded_bytes,
                last_pieces_completed,
                last_pieces_count,
                progress_pct,
            };
            tasks.push(entry.clone());
            items.push(crate::tasks_snapshot::TaskSnapshotItemPayload {
                entry,
                torrent_bytes,
                bitv_bytes,
            });
        }

        let detected_roots = crate::tasks_snapshot::detect_roots(root_paths);
        let manifest = crate::tasks_snapshot::TaskSnapshotManifest {
            format: crate::tasks_snapshot::SNAPSHOT_FORMAT.to_string(),
            app: "STORM TORRENT".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            created_at_unix: Utc::now().timestamp(),
            created_at_iso: Local::now().to_rfc3339(),
            task_count: tasks.len(),
            categories,
            tags,
            detected_roots,
            tasks,
        };
        Ok((manifest, items))
    }

    pub fn export_tasks_snapshot(
        &self,
        dest_path: &Path,
        opts: &crate::tasks_snapshot::TaskSnapshotExportOptions,
    ) -> anyhow::Result<crate::tasks_snapshot::TaskSnapshotExportResult> {
        let (manifest, items) = self.build_tasks_snapshot_payload(opts)?;
        let res = crate::tasks_snapshot::write_snapshot_to_file(dest_path, &manifest, &items)?;
        self.log(
            "info",
            format!(
                "Exported tasks snapshot to {} ({} tasks, {} .torrent, {} .bitv)",
                dest_path.display(),
                res.task_count,
                res.torrent_files_count,
                res.bitv_files_count
            ),
        );
        Ok(res)
    }

    pub fn export_tasks_snapshot_bytes(
        &self,
        opts: &crate::tasks_snapshot::TaskSnapshotExportOptions,
    ) -> anyhow::Result<(Vec<u8>, crate::tasks_snapshot::TaskSnapshotExportResult)> {
        let (manifest, items) = self.build_tasks_snapshot_payload(opts)?;
        let bytes = crate::tasks_snapshot::write_snapshot_bytes(&manifest, &items)?;
        let torrent_files_count = items
            .iter()
            .filter(|i| i.torrent_bytes.as_ref().is_some_and(|b| !b.is_empty()))
            .count();
        let bitv_files_count = items
            .iter()
            .filter(|i| i.bitv_bytes.as_ref().is_some_and(|b| !b.is_empty()))
            .count();
        let res = crate::tasks_snapshot::TaskSnapshotExportResult {
            path: String::new(),
            task_count: manifest.tasks.len(),
            torrent_files_count,
            bitv_files_count,
            bytes_written: bytes.len() as u64,
        };
        Ok((bytes, res))
    }

    pub fn inspect_tasks_snapshot_file(
        &self,
        src_path: &Path,
    ) -> anyhow::Result<crate::tasks_snapshot::TaskSnapshotPreview> {
        let loaded = crate::tasks_snapshot::read_snapshot_from_file(src_path)?;
        let existing = self.collect_existing_hashes_set();
        Ok(crate::tasks_snapshot::build_preview(
            &loaded,
            &existing,
            Some(src_path.to_string_lossy().to_string()),
        ))
    }

    pub fn inspect_tasks_snapshot_bytes(
        &self,
        bytes: &[u8],
        source_path: Option<String>,
    ) -> anyhow::Result<crate::tasks_snapshot::TaskSnapshotPreview> {
        let loaded = crate::tasks_snapshot::read_snapshot_from_bytes(bytes)?;
        let existing = self.collect_existing_hashes_set();
        Ok(crate::tasks_snapshot::build_preview(
            &loaded,
            &existing,
            source_path,
        ))
    }

    pub async fn restore_tasks_snapshot_file(
        &self,
        src_path: &Path,
        opts: crate::tasks_snapshot::TaskSnapshotRestoreOptions,
    ) -> anyhow::Result<crate::tasks_snapshot::TaskSnapshotRestoreResult> {
        let loaded = crate::tasks_snapshot::read_snapshot_from_file(src_path)?;
        self.restore_tasks_snapshot_loaded(loaded, opts).await
    }

    pub async fn restore_tasks_snapshot_bytes(
        &self,
        bytes: &[u8],
        opts: crate::tasks_snapshot::TaskSnapshotRestoreOptions,
    ) -> anyhow::Result<crate::tasks_snapshot::TaskSnapshotRestoreResult> {
        let loaded = crate::tasks_snapshot::read_snapshot_from_bytes(bytes)?;
        self.restore_tasks_snapshot_loaded(loaded, opts).await
    }

    async fn restore_tasks_snapshot_loaded(
        &self,
        loaded: crate::tasks_snapshot::LoadedTaskSnapshot,
        opts: crate::tasks_snapshot::TaskSnapshotRestoreOptions,
    ) -> anyhow::Result<crate::tasks_snapshot::TaskSnapshotRestoreResult> {
        let settings = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
        let default_dl_dir = resolve_download_dir(&settings).to_string_lossy().to_string();
        let preallocate = self.preallocate_flag.load(Ordering::Relaxed);
        let app_dir = storage::app_data_dir();
        let session_dir = app_dir.join("session");
        let torrents_dir = app_dir.join("torrents");
        let _ = storage::ensure_dir_long_path(&session_dir);

        if opts.restore_categories_tags {
            let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
            for (cat_name, cat_info) in &loaded.manifest.categories {
                let clean_name = cat_name.trim();
                if clean_name.is_empty() {
                    continue;
                }
                let remapped_path =
                    crate::tasks_snapshot::apply_path_remaps(&cat_info.save_path, &opts.path_remaps);
                meta.categories
                    .entry(clean_name.to_string())
                    .or_insert_with(|| CategoryInfo {
                        name: if cat_info.name.trim().is_empty() {
                            clean_name.to_string()
                        } else {
                            cat_info.name.trim().to_string()
                        },
                        save_path: remapped_path,
                    });
            }
            for tag in &loaded.manifest.tags {
                let clean_tag = tag.trim();
                if !clean_tag.is_empty() && !meta.tags.iter().any(|t| t == clean_tag) {
                    meta.tags.push(clean_tag.to_string());
                }
            }
        }

        let selected_set: Option<HashSet<String>> = opts.selected_hashes.as_ref().map(|hashes| {
            hashes
                .iter()
                .map(|h| h.trim().to_ascii_lowercase())
                .filter(|h| !h.is_empty())
                .collect()
        });
        let duplicate_mode = opts.duplicate_mode.trim().to_ascii_lowercase();
        let start_mode = opts.start_mode.trim().to_ascii_lowercase();

        let mut result = crate::tasks_snapshot::TaskSnapshotRestoreResult::default();
        let kill_switch_active = self
            .runtime_flags
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .vpn_kill_switch_active;

        for entry in &loaded.manifest.tasks {
            let hash = entry.hash.trim().to_ascii_lowercase();
            if !crate::tasks_snapshot::is_valid_info_hash(&hash) {
                continue;
            }
            if selected_set
                .as_ref()
                .is_some_and(|sel| !sel.contains(&hash))
            {
                continue;
            }

            if self.get_torrent_exists(&hash) {
                if duplicate_mode == "merge_meta" {
                    let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
                    let target = meta.torrents.entry(hash.clone()).or_insert_with(|| TorrentMeta {
                        hash: hash.clone(),
                        added_on: if entry.added_on > 0 {
                            entry.added_on
                        } else {
                            Utc::now().timestamp()
                        },
                        ..Default::default()
                    });
                    if target
                        .custom_name
                        .as_deref()
                        .is_none_or(|s| s.trim().is_empty())
                    {
                        if let Some(cn) = &entry.custom_name {
                            if !cn.trim().is_empty() {
                                target.custom_name = Some(cn.trim().to_string());
                            }
                        }
                    }
                    if target.category.trim().is_empty() && !entry.category.trim().is_empty() {
                        target.category = entry.category.trim().to_string();
                    }
                    for tag in &entry.tags {
                        let clean = tag.trim();
                        if !clean.is_empty() && !target.tags.iter().any(|t| t == clean) {
                            target.tags.push(clean.to_string());
                        }
                    }
                    let target_cat = target.category.clone();
                    strip_category_dup_tags(&mut target.tags, &target_cat);
                    if target.dl_limit_bps == 0 && entry.dl_limit_bps > 0 {
                        target.dl_limit_bps = entry.dl_limit_bps;
                    }
                    if target.up_limit_bps == 0 && entry.up_limit_bps > 0 {
                        target.up_limit_bps = entry.up_limit_bps;
                    }
                    for tr in &entry.extra_trackers {
                        let clean = tr.trim();
                        if !clean.is_empty() && !target.extra_trackers.iter().any(|x| x == clean) {
                            target.extra_trackers.push(clean.to_string());
                        }
                    }
                    for tr in &entry.removed_trackers {
                        let clean = tr.trim();
                        if !clean.is_empty()
                            && !target.removed_trackers.iter().any(|x| x == clean)
                        {
                            target.removed_trackers.push(clean.to_string());
                        }
                    }
                    for ws in &entry.web_seeds {
                        let clean = ws.trim();
                        if !clean.is_empty() && !target.web_seeds.iter().any(|x| x == clean) {
                            target.web_seeds.push(clean.to_string());
                        }
                    }
                    target.sequential |= entry.sequential;
                    target.first_last_piece |= entry.first_last_piece;
                    result.merged_count += 1;
                } else {
                    result.skipped_count += 1;
                }
                continue;
            }

            let raw_save = if entry.save_path.trim().is_empty() {
                default_dl_dir.clone()
            } else {
                entry.save_path.clone()
            };
            let remapped_save =
                crate::tasks_snapshot::apply_path_remaps(&raw_save, &opts.path_remaps);
            let remapped_temp = entry
                .temp_path
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .map(|s| crate::tasks_snapshot::apply_path_remaps(s, &opts.path_remaps));
            let remapped_effective = crate::tasks_snapshot::apply_path_remaps(
                &entry.effective_output_folder,
                &opts.path_remaps,
            );
            let display_name = entry
                .custom_name
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(&entry.name);
            let final_output_folder = if !remapped_effective.trim().is_empty() {
                remapped_effective
            } else {
                resolve_effective_output_folder(
                    &remapped_save,
                    remapped_temp.as_deref(),
                    entry.content_layout.as_deref(),
                    display_name,
                    0,
                )
            };

            let data_dir_exists = (!final_output_folder.trim().is_empty()
                && Path::new(&storage::to_long_path(Path::new(&final_output_folder))).exists())
                || (!remapped_save.trim().is_empty()
                    && Path::new(&storage::to_long_path(Path::new(&remapped_save))).exists());
            let _ = storage::ensure_dir_long_path(Path::new(&final_output_folder));

            let mut restored_tags = entry.tags.clone();
            strip_category_dup_tags(&mut restored_tags, entry.category.trim());
            let tm = TorrentMeta {
                hash: hash.clone(),
                custom_name: entry.custom_name.clone(),
                category: entry.category.trim().to_string(),
                tags: restored_tags,
                added_on: if entry.added_on > 0 {
                    entry.added_on
                } else {
                    Utc::now().timestamp()
                },
                completed_on: entry.completed_on,
                save_path: remapped_save.clone(),
                priority: entry.priority,
                force_start: entry.force_start,
                sequential: entry.sequential,
                first_last_piece: entry.first_last_piece,
                dl_limit_bps: entry.dl_limit_bps,
                up_limit_bps: entry.up_limit_bps,
                extra_trackers: entry.extra_trackers.clone(),
                file_priorities: entry.file_priorities.clone(),
                seed_time_secs: entry.seed_time_secs,
                source_uri: entry.source_uri.clone(),
                paused_by_queue: false,
                renamed_files: entry.renamed_files.clone(),
                content_layout: entry.content_layout.clone(),
                flatten_files: entry.flatten_files,
                stop_condition: entry.stop_condition.clone(),
                temp_path: remapped_temp.clone(),
                last_downloaded_bytes: entry.last_downloaded_bytes,
                last_size_bytes: entry.total_size_bytes,
                last_pieces_completed: entry.last_pieces_completed,
                last_pieces_count: entry.last_pieces_count,
                web_seeds: entry.web_seeds.clone(),
                removed_trackers: entry.removed_trackers.clone(),
                active_download_secs: entry.active_download_secs,
                ..Default::default()
            };
            let custom_paths = extract_custom_paths_from_meta(&tm);
            {
                let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
                meta.torrents.insert(hash.clone(), tm);
            }
            {
                let mut reg = self
                    .flat_registry
                    .write()
                    .unwrap_or_else(|e| e.into_inner());
                reg.insert(
                    hash.clone(),
                    FlatTargetConfig {
                        output_folder: PathBuf::from(&final_output_folder),
                        flatten_files: entry.flatten_files,
                        custom_paths: custom_paths.clone(),
                        preallocate,
                    },
                );
            }

            if opts.restore_fastresume && data_dir_exists {
                if let Some(bitv_bytes) = loaded.bitvs.get(&hash) {
                    if !bitv_bytes.is_empty() {
                        let bitv_dst = storage::to_long_path(&session_dir.join(format!("{hash}.bitv")));
                        if storage::write_bytes_atomic(&bitv_dst, bitv_bytes).is_ok() {
                            result.fastresume_applied += 1;
                        }
                    }
                }
            }

            let effective_paused = match start_mode.as_str() {
                "original" => entry.was_paused,
                _ => true,
            };

            if let Some(tbytes) = loaded.torrents.get(&hash).filter(|b| !b.is_empty()) {
                if effective_paused || settings.save_torrent_backup_copy {
                    if storage::ensure_dir_long_path(&torrents_dir).is_ok() {
                        let td =
                            storage::to_long_path(&torrents_dir.join(format!("{hash}.torrent")));
                        let _ = storage::write_bytes_atomic(&td, tbytes);
                    }
                }

                let only_files = if entry.only_files.is_some() {
                    entry.only_files.clone()
                } else if !entry.file_priorities.is_empty() {
                    Self::inspect_torrent_bytes(tbytes).ok().and_then(|p| {
                        let has_skipped = (0..p.files.len())
                            .any(|i| entry.file_priorities.get(&i).copied().unwrap_or(1) == 0);
                        if has_skipped {
                            Some(
                                (0..p.files.len())
                                    .filter(|i| entry.file_priorities.get(i).copied().unwrap_or(1) > 0)
                                    .collect(),
                            )
                        } else {
                            None
                        }
                    })
                } else {
                    None
                };

                let mut merged_trackers = Vec::new();
                for tr in &entry.extra_trackers {
                    let clean = tr.trim();
                    if !clean.is_empty()
                        && !entry.removed_trackers.iter().any(|r| r == clean)
                        && !merged_trackers.iter().any(|x| x == clean)
                    {
                        merged_trackers.push(clean.to_string());
                    }
                }

                let ratelimits = LimitsConfig {
                    download_bps: (entry.dl_limit_bps > 0)
                        .then(|| NonZeroU32::new(entry.dl_limit_bps.min(u32::MAX as u64) as u32))
                        .flatten(),
                    upload_bps: (entry.up_limit_bps > 0)
                        .then(|| NonZeroU32::new(entry.up_limit_bps.min(u32::MAX as u64) as u32))
                        .flatten(),
                };

                let add_opts = AddTorrentOptions {
                    paused: effective_paused,
                    overwrite: true,
                    output_folder: Some(final_output_folder.clone()),
                    only_files,
                    trackers: if merged_trackers.is_empty() {
                        None
                    } else {
                        Some(merged_trackers)
                    },
                    ratelimits,
                    peer_limit: Some(settings.max_peers_per_torrent),
                    storage_factory: Some(
                        StormStorageFactory::new_with_override_and_options(
                            self.flat_registry.clone(),
                            PathBuf::from(&final_output_folder),
                            entry.flatten_files,
                            custom_paths,
                            preallocate,
                        )
                        .boxed(),
                    ),
                    ..Default::default()
                };

                match self
                    .session
                    .add_torrent(AddTorrent::from_bytes(tbytes.clone()), Some(add_opts))
                    .await
                {
                    Ok(resp) => {
                        if let Some(handle) = resp.into_handle() {
                            if !effective_paused
                                && entry.force_start
                                && !kill_switch_active
                                && handle.is_paused()
                            {
                                let _ = self.session.unpause(&handle).await;
                            }
                        }
                        result.restored_count += 1;
                    }
                    Err(err) => {
                        result.failed_count += 1;
                        result.errors.push(format!("{hash}: {err:#}"));
                    }
                }
            } else {
                let magnet_uri = if entry
                    .source_uri
                    .trim()
                    .to_ascii_lowercase()
                    .starts_with("magnet:")
                {
                    entry.source_uri.clone()
                } else {
                    crate::tasks_snapshot::build_magnet_uri(
                        &hash,
                        &entry.name,
                        &entry.extra_trackers,
                    )
                };
                let mut req = AddTorrentRequest {
                    urls: vec![magnet_uri.clone()],
                    save_path: Some(remapped_save.clone()),
                    paused: effective_paused,
                    rename: entry.custom_name.clone(),
                    category: (!entry.category.is_empty()).then(|| entry.category.clone()),
                    tags: entry.tags.clone(),
                    only_files: entry.only_files.clone(),
                    sequential: entry.sequential,
                    first_last_piece: entry.first_last_piece,
                    extra_trackers: entry.extra_trackers.clone(),
                    content_layout: entry.content_layout.clone(),
                    stop_condition: entry.stop_condition.clone(),
                    temp_path: remapped_temp.clone(),
                    file_priorities: entry.file_priorities.clone(),
                    web_seeds: entry.web_seeds.clone(),
                    flatten_files: entry.flatten_files,
                    ..Default::default()
                };
                for (k, v) in &entry.renamed_files {
                    if let Ok(idx) = k.parse::<usize>() {
                        req.renamed_files.insert(idx, v.clone());
                    }
                }

                let pending = PendingTorrent {
                    hash: hash.clone(),
                    name: entry.name.clone(),
                    save_path: remapped_save,
                    total_bytes: entry.total_size_bytes,
                    files: Vec::new(),
                    trackers: entry.extra_trackers.clone(),
                    source_bytes: None,
                    source_url: Some(magnet_uri),
                    req,
                    paused: effective_paused,
                    materializing: !effective_paused,
                    error: None,
                    piece_length: 0,
                    pieces_count: entry.last_pieces_count,
                    comment: None,
                    created_by: None,
                    creation_date: None,
                    private: false,
                    added_on: if entry.added_on > 0 {
                        entry.added_on
                    } else {
                        Utc::now().timestamp()
                    },
                };
                {
                    let mut guard = self
                        .pending_torrents
                        .write()
                        .unwrap_or_else(|e| e.into_inner());
                    guard.insert(hash.clone(), pending);
                }
                if !effective_paused {
                    self.spawn_materialize(hash);
                }
                result.restored_count += 1;
            }
        }

        let meta_snap = self.meta.read().unwrap_or_else(|e| e.into_inner()).clone();
        self.persist_meta_snapshot_async(meta_snap);
        self.notify_state_dirty();
        self.log(
            "info",
            format!(
                "Restored tasks snapshot: restored={}, merged={}, skipped={}, failed={}, fastresume={}",
                result.restored_count,
                result.merged_count,
                result.skipped_count,
                result.failed_count,
                result.fastresume_applied
            ),
        );
        Ok(result)
    }

    pub fn maybe_run_auto_snapshot(&self, force: bool) {
        let settings = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
        if !settings.auto_task_snapshot_enabled {
            return;
        }
        if force && !settings.auto_task_snapshot_on_exit {
            return;
        }

        let dir = if settings.auto_task_snapshot_dir.trim().is_empty() {
            storage::app_data_dir().join("snapshots")
        } else {
            PathBuf::from(settings.auto_task_snapshot_dir.trim())
        };
        let latest_path = dir.join(format!(
            "storm_tasks_latest.{}",
            crate::tasks_snapshot::SNAPSHOT_EXTENSION
        ));
        let interval = Duration::from_secs(settings.auto_task_snapshot_interval_hours.max(1) as u64 * 3600);

        {
            let mut last = self
                .last_auto_snapshot
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if !force {
                if let Some(prev) = *last {
                    if prev.elapsed() < interval {
                        return;
                    }
                } else if let Ok(meta) = std::fs::metadata(storage::to_long_path(&latest_path)) {
                    if let Ok(modified) = meta.modified() {
                        if let Ok(age) = modified.elapsed() {
                            if age < interval {
                                *last = Some(Instant::now());
                                return;
                            }
                        }
                    }
                }
            }
            *last = Some(Instant::now());
        }

        let Ok((manifest, items)) =
            self.build_tasks_snapshot_payload(&crate::tasks_snapshot::TaskSnapshotExportOptions {
                include_bitv: true,
                include_categories_tags: true,
                selected_hashes: None,
            })
        else {
            return;
        };
        if manifest.tasks.is_empty() {
            return;
        }

        let keep = settings.auto_task_snapshot_keep as usize;
        let run_write = move || {
            if storage::ensure_dir_long_path(&dir).is_err() {
                return;
            }
            let ts_path = dir.join(crate::tasks_snapshot::make_timestamped_snapshot_filename());
            if let Ok(bytes) = crate::tasks_snapshot::write_snapshot_bytes(&manifest, &items) {
                let _ = storage::write_bytes_atomic(&storage::to_long_path(&latest_path), &bytes);
                let _ = storage::write_bytes_atomic(&storage::to_long_path(&ts_path), &bytes);
                let _ = crate::tasks_snapshot::prune_old_snapshots(&dir, keep);
            }
        };

        if force {
            run_write();
        } else if let Ok(handle) = tokio::runtime::Handle::try_current() {
            handle.spawn_blocking(run_write);
        } else {
            run_write();
        }
    }

    fn http_for_url(&self, url: &str) -> &reqwest::Client {
        if is_local_or_lan_url(url) {
            &self.local_http_client
        } else {
            &self.http_client
        }
    }

    fn resolve_uploaded_bytes(&self, hash: &str, live_uploaded: u64, is_live: bool) -> u64 {
        // Fast path: read lock without mutating shared tracker on read-only views (P2-003).
        {
            let tracker = self
                .torrent_uploaded_tracker
                .read()
                .unwrap_or_else(|e| e.into_inner());
            if let Some(&(base, prev)) = tracker.get(hash) {
                if !is_live {
                    return base.saturating_add(prev.max(live_uploaded));
                }
                if live_uploaded >= prev {
                    return base.saturating_add(live_uploaded);
                }
            }
        }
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
        let explicit_rechecks = self
            .explicit_recheck_hashes
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let mut finished_rechecks: Vec<String> = Vec::new();
        let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
        let api = Api::new(self.session.clone(), None);

        let handles = collect_session_handles(&self.session);
        let mut live_hashes = HashSet::with_capacity(handles.len());
        let mut list: Vec<TorrentView> = handles
            .into_iter()
            .map(|handle| {
                let hash = handle.info_hash().as_string().to_lowercase();
                let stats = handle.stats();
                let is_explicit = explicit_rechecks.contains(&hash);
                if is_explicit && !matches!(stats.state, TorrentStatsState::Initializing { .. }) {
                    finished_rechecks.push(hash.clone());
                }
                let live_up = stats
                    .uploaded_bytes
                    .max(stats.live.as_ref().map(|l| l.snapshot.uploaded_bytes).unwrap_or(0));
                let total_uploaded =
                    self.resolve_uploaded_bytes(&hash, live_up, stats.live.is_some());
                let tv = build_torrent_view_cached(
                    handle.id(),
                    &handle,
                    &meta,
                    &api,
                    total_uploaded,
                    is_explicit,
                    Some(&self.haves_count_cache),
                );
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
        drop(meta);
        if !finished_rechecks.is_empty() {
            let mut explicit = self
                .explicit_recheck_hashes
                .write()
                .unwrap_or_else(|e| e.into_inner());
            for h in finished_rechecks {
                explicit.remove(&h);
            }
        }

        sort_torrents(&mut list, &settings.sort_by, settings.sort_desc);
        list
    }

    pub fn get_torrent_detail(&self, hash: &str) -> Option<TorrentDetailView> {
        self.get_torrent_detail_opts(hash, true)
    }

    pub fn get_torrent_detail_opts(
        &self,
        hash: &str,
        include_files: bool,
    ) -> Option<TorrentDetailView> {
        self.get_torrent_detail_with_view(hash, None, include_files)
    }

    pub fn build_state_and_detail(
        &self,
        selected_hash: Option<&str>,
    ) -> (FullAppState, Option<TorrentDetailView>) {
        self.build_state_and_detail_opts(selected_hash, true)
    }

    pub fn build_state_and_detail_opts(
        &self,
        selected_hash: Option<&str>,
        include_files: bool,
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
            self.get_torrent_detail_with_view(&norm, precomputed, include_files)
        });
        (state, detail)
    }

    fn get_torrent_detail_with_view(
        &self,
        hash: &str,
        precomputed_view: Option<TorrentView>,
        include_files: bool,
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

            let is_flat_pending = tmeta.is_some_and(|tm| tm.flatten_files);
            let pending_raw_rels: Vec<String> = p
                .files
                .iter()
                .map(|f| f.relative_path.replace('\\', "/"))
                .collect();
            let pending_effective_rels = if is_flat_pending {
                flat_storage::compute_flat_relative_strings(&pending_raw_rels)
            } else {
                pending_raw_rels
            };

            let files: Vec<TorrentFileView> = if include_files {
                p.files
                    .iter()
                    .enumerate()
                    .map(|(pos, f)| {
                        let orig_rel = f.relative_path.replace('\\', "/");
                        let rel = pending_effective_rels
                            .get(pos)
                            .cloned()
                            .unwrap_or_else(|| orig_rel.clone());
                        let idx_key = f.index.to_string();
                        let display_rel = tmeta
                            .and_then(|tm| {
                                tm.renamed_files
                                    .get(&idx_key)
                                    .or_else(|| tm.renamed_files.get(&rel))
                                    .or_else(|| tm.renamed_files.get(&orig_rel))
                            })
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
                    .collect()
            } else {
                Vec::new()
            };

            let pending_status = if p.paused {
                "paused"
            } else if p.materializing {
                "updating"
            } else {
                "queued"
            };
            let removed_set: HashSet<&str> = tmeta
                .map(|tm| tm.removed_trackers.iter().map(|s| s.as_str()).collect())
                .unwrap_or_default();
            let mut seen_trackers = HashSet::new();
            let mut trackers = Vec::new();
            for (tier, u) in p.trackers.iter().enumerate() {
                if !removed_set.contains(u.as_str()) && seen_trackers.insert(u.clone()) {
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
                    if !removed_set.contains(u.as_str()) && seen_trackers.insert(u.clone()) {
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
            let web_seeds: Vec<WebSeedView> = tmeta
                .map(|tm| {
                    tm.web_seeds
                        .iter()
                        .map(|u| WebSeedView {
                            url: u.clone(),
                            status: pending_status.to_string(),
                            message: String::new(),
                        })
                        .collect()
                })
                .unwrap_or_default();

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
                web_seeds,
                files_omitted: !include_files,
            });
        };

        let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
        let api = Api::new(self.session.clone(), None);
        let stats = handle.stats();
        let torrent = if let Some(view) = precomputed_view {
            view
        } else {
            let is_explicit = self
                .explicit_recheck_hashes
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .contains(&norm_hash);
            if is_explicit && !matches!(stats.state, TorrentStatsState::Initializing { .. }) {
                self.explicit_recheck_hashes
                    .write()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(&norm_hash);
            }
            let live_up = stats
                .uploaded_bytes
                .max(stats.live.as_ref().map(|l| l.snapshot.uploaded_bytes).unwrap_or(0));
            let total_uploaded =
                self.resolve_uploaded_bytes(&norm_hash, live_up, stats.live.is_some());
            build_torrent_view(
                handle.id(),
                &handle,
                &meta,
                &api,
                total_uploaded,
                is_explicit,
            )
        };
        let tmeta = meta.torrents.get(&norm_hash);
        let only_files = handle.only_files();

        let (files, comment, created_by, creation_date, private, total_torrent_pieces) =
            if let Some(m) = handle.metadata.load().as_ref() {
                let cached_meta = self
                    .torrent_file_meta_cache
                    .read()
                    .unwrap_or_else(|e| e.into_inner())
                    .get(&norm_hash)
                    .cloned();

                let cached_entry = match cached_meta {
                    Some(c) if c.files.len() == m.file_infos.len() => c,
                    _ => {
                        let raw_rels: Vec<String> = m
                            .file_infos
                            .iter()
                            .map(|fi| fi.relative_filename.to_string_lossy().replace('\\', "/"))
                            .collect();
                        let (comment, created_by, creation_date) =
                            if let Some(tbytes) = load_handle_torrent_bytes(&handle) {
                                let top_meta = parse_bencode_top_level(&tbytes);
                                if let Ok(parsed) = librqbit::torrent_from_bytes(&tbytes) {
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
                                }
                            } else {
                                (None, None, None)
                            };
                        let entry = Arc::new(CachedTorrentFileMeta {
                            files: raw_rels,
                            comment,
                            created_by,
                            creation_date,
                        });
                        if let Ok(mut cache) = self.torrent_file_meta_cache.write() {
                            cache.insert(norm_hash.clone(), Arc::clone(&entry));
                        }
                        entry
                    }
                };

                let fviews = if include_files {
                    let is_flat_live = tmeta.is_some_and(|tm| tm.flatten_files);
                    let live_effective_rels = if is_flat_live {
                        flat_storage::compute_flat_relative_strings(&cached_entry.files)
                    } else {
                        cached_entry.files.clone()
                    };
                    let mut out = Vec::with_capacity(m.file_infos.len());
                    for (idx, fi) in m.file_infos.iter().enumerate() {
                        let orig_rel = cached_entry
                            .files
                            .get(idx)
                            .map(|s| s.as_str())
                            .unwrap_or("");
                        let rel = live_effective_rels
                            .get(idx)
                            .map(|s| s.as_str())
                            .unwrap_or(orig_rel);
                        let idx_key = idx.to_string();
                        let display_rel = tmeta
                            .and_then(|tm| {
                                tm.renamed_files
                                    .get(&idx_key)
                                    .or_else(|| tm.renamed_files.get(rel))
                                    .or_else(|| tm.renamed_files.get(orig_rel))
                            })
                            .cloned()
                            .unwrap_or_else(|| rel.to_string());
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

                        out.push(TorrentFileView {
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
                    out
                } else {
                    Vec::new()
                };

                (
                    fviews,
                    cached_entry.comment.clone(),
                    cached_entry.created_by.clone(),
                    cached_entry.creation_date,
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

        let removed_set: HashSet<&str> = tmeta
            .map(|tm| tm.removed_trackers.iter().map(|s| s.as_str()).collect())
            .unwrap_or_default();

        for (idx, u) in handle.shared().trackers.iter().enumerate() {
            let s = u.to_string();
            if !removed_set.contains(s.as_str()) && seen_trackers.insert(s.clone()) {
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
                if !removed_set.contains(u.as_str()) && seen_trackers.insert(u.clone()) {
                    let (st, msg) = if private {
                        ("disabled", "Private torrent".to_string())
                    } else if is_paused {
                        ("paused", String::new())
                    } else {
                        (
                            "pending",
                            "Queued for next torrent reload / recheck".to_string(),
                        )
                    };
                    trackers.push(TorrentTrackerView {
                        url: u.clone(),
                        tier: trackers.len(),
                        status: st.to_string(),
                        peers: 0,
                        seeds: 0,
                        leeches: 0,
                        last_announce: None,
                        next_announce: None,
                        error: None,
                        message: msg,
                    });
                }
            }
        }

        let web_seeds: Vec<WebSeedView> = tmeta
            .map(|tm| {
                let ws_status = if is_paused {
                    "paused"
                } else if is_error {
                    "error"
                } else {
                    "inactive"
                };
                let ws_msg = if ws_status == "inactive" {
                    "Stored in metadata; HTTP web seeding is not active in current engine"
                        .to_string()
                } else {
                    String::new()
                };
                tm.web_seeds
                    .iter()
                    .map(|u| WebSeedView {
                        url: u.clone(),
                        status: ws_status.to_string(),
                        message: ws_msg.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default();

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

        // Piece map: always 160 meaningful buckets whenever size_bytes > 0 (zero Vec<bool> alloc).
        let active_downloading = is_live && torrent.dl_speed_bps > 0 && !stats.finished;
        let (piece_states, piece_map_mode) =
            match api.api_dump_haves(TorrentIdOrHash::Id(handle.id())) {
                Ok((bf, total_pieces)) if total_pieces > 0 => {
                    let len = total_pieces as usize;
                    let selected_indices =
                        collect_selected_piece_indices(&handle, only_files.as_deref(), len);
                    let states = build_exact_piece_states_from_bitfield(
                        |i| bf.get(i).map(|b| *b).unwrap_or(false),
                        selected_indices.as_deref(),
                        len,
                        PIECE_MAP_BINS,
                        active_downloading,
                    );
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
            web_seeds,
            files_omitted: !include_files,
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
            let cats = build_union_categories(&meta.categories, &torrents);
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
        let qr_key = (
            settings.web_enabled,
            settings.web_port,
            settings_raw.web_pin.clone(),
            settings.web_allow_lan,
        );
        let (lan_ip, web_url, web_qr_svg) = {
            let mut cache = self
                .web_qr_cache
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let hit = cache.as_ref().and_then(|(k, ts, ip, url, svg)| {
                if *k == qr_key && ts.elapsed() < Duration::from_secs(30) {
                    Some((ip.clone(), url.clone(), svg.clone()))
                } else {
                    None
                }
            });
            if let Some(vals) = hit {
                vals
            } else {
                let lan_ip = storage::get_lan_ip();
                let web_url = if settings.web_enabled {
                    let host = lan_ip.as_deref().unwrap_or("127.0.0.1");
                    Some(format!("http://{host}:{}", settings.web_port))
                } else {
                    None
                };
                let web_qr_svg = web_url.as_deref().map(storage::generate_qr_svg);
                *cache = Some((
                    qr_key,
                    Instant::now(),
                    lan_ip.clone(),
                    web_url.clone(),
                    web_qr_svg.clone(),
                ));
                (lan_ip, web_url, web_qr_svg)
            }
        };
        let app_icon_data_uri = APP_ICON_DATA_URI
            .get_or_init(|| format!("data:image/png;base64,{}", B64.encode(APP_ICON_PNG)))
            .clone();

        let minerva_error_code = minerva.error_code.clone();
        let runtime_flags = self
            .runtime_flags
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let lifetime_stats = self
            .stats_store
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .snapshot(&torrents);
        let create_torrent_progress = self
            .create_torrent_progress
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let external_ip = self
            .last_external_ip
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();

        let mut state = FullAppState {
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
            external_ip,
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
            lifetime_stats,
            create_torrent_progress,
            os_language: storage::detect_os_language(),
            data_dir: storage::app_data_dir().to_string_lossy().to_string(),
            is_portable: storage::is_portable_mode(),
            ..Default::default()
        };
        state.apply_runtime_flags(&runtime_flags);
        state
    }

    pub fn record_web_api_activity(
        &self,
        peer_ip: IpAddr,
        endpoint: &str,
        origin_or_referer: Option<&str>,
        user_agent: Option<&str>,
    ) {
        let norm_ip = normalize_peer_ip(peer_ip);
        let now = Instant::now();
        let configured = self
            .settings
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .minerva_url
            .trim()
            .to_string();
        let configured_parsed = Url::parse(&configured).ok();
        let configured_host = configured_parsed
            .as_ref()
            .and_then(|u| u.host_str())
            .map(|h| h.to_ascii_lowercase());
        let configured_port = configured_parsed
            .as_ref()
            .and_then(|u| u.port_or_known_default())
            .unwrap_or(3800);

        let ua_is_minerva = user_agent
            .map(|ua| ua.to_ascii_lowercase().contains("storm-minerva"))
            .unwrap_or(false);
        let origin_matches_minerva = origin_or_referer
            .and_then(|raw| Url::parse(raw.trim()).ok())
            .map(|u| {
                let h = u.host_str().map(|s| s.to_ascii_lowercase());
                let p = u.port_or_known_default();
                (configured_host.is_some() && h == configured_host && p == Some(configured_port))
                    || (p == Some(3800) && is_local_or_lan_url(u.as_str()))
            })
            .unwrap_or(false);

        let mut act = self
            .minerva_inbound
            .write()
            .unwrap_or_else(|e| e.into_inner());
        if ua_is_minerva || origin_matches_minerva {
            act.last_explicit_minerva_at = Some(now);
            act.last_explicit_minerva_ip = Some(norm_ip);
        }
        match endpoint {
            "v2_version" => {
                act.last_v2_version_at = Some(now);
                act.last_v2_version_ip = Some(norm_ip);
            }
            "v2_torrents" => {
                act.last_v2_torrents_at = Some(now);
                act.last_v2_torrents_ip = Some(norm_ip);
            }
            _ => {}
        }
    }

    fn fresh_minerva_inbound_poll(
        &self,
        configured_host: Option<&str>,
        max_age: Duration,
    ) -> Option<IpAddr> {
        let act = self
            .minerva_inbound
            .read()
            .unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        let is_fresh = |t: Option<Instant>| {
            t.map(|ts| now.saturating_duration_since(ts) <= max_age)
                .unwrap_or(false)
        };
        if is_fresh(act.last_explicit_minerva_at) {
            if let Some(ip) = act.last_explicit_minerva_ip {
                if configured_host.is_none() || peer_matches_host(ip, configured_host) {
                    return Some(ip);
                }
            }
        }
        if is_fresh(act.last_v2_version_at) && is_fresh(act.last_v2_torrents_at) {
            if let (Some(v_ip), Some(t_ip)) = (act.last_v2_version_ip, act.last_v2_torrents_ip) {
                if v_ip == t_ip {
                    let local_lan = storage::get_lan_ip();
                    if peer_matches_configured_or_same_machine(
                        v_ip,
                        configured_host,
                        local_lan.as_deref(),
                    ) {
                        return Some(v_ip);
                    }
                }
            }
        }
        None
    }

    fn fresh_any_v2_poll_peer(&self, max_age: Duration) -> Option<IpAddr> {
        let act = self
            .minerva_inbound
            .read()
            .unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        let is_fresh = |t: Option<Instant>| {
            t.map(|ts| now.saturating_duration_since(ts) <= max_age)
                .unwrap_or(false)
        };
        if is_fresh(act.last_v2_version_at) && is_fresh(act.last_v2_torrents_at) {
            if let (Some(v_ip), Some(t_ip)) = (act.last_v2_version_ip, act.last_v2_torrents_ip) {
                if v_ip == t_ip {
                    return Some(v_ip);
                }
            }
        }
        None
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
        let status = self.check_minerva_status_inner(false).await;
        let auto_sync = self
            .settings
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .minerva_auto_sync;
        let health_ok = self.minerva_health_ok.load(Ordering::Relaxed);
        let inbound_active = self
            .fresh_minerva_inbound_poll(None, Duration::from_secs(20))
            .is_some();
        if auto_sync && health_ok && !status.connected && !inbound_active {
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
        self.check_minerva_status_inner(true).await
    }

    async fn check_minerva_status_inner(&self, is_manual: bool) -> MinervaStatus {
        let base_url = self
            .settings
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .minerva_url
            .trim()
            .trim_end_matches('/')
            .to_string();

        let prev_status = self
            .minerva_status
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let prev_connected = prev_status.connected;

        let mut status = MinervaStatus {
            url: base_url.clone(),
            last_sync: prev_status.last_sync,
            ..Default::default()
        };

        if base_url.is_empty() {
            self.minerva_health_ok.store(false, Ordering::Relaxed);
            self.minerva_consecutive_failures.store(0, Ordering::SeqCst);
            status.error_code = "invalid_url".to_string();
            status.error = Some("Minerva URL is empty".to_string());
            *self.minerva_status.write().unwrap_or_else(|e| e.into_inner()) = status.clone();
            return status;
        }

        let parsed_base = match Url::parse(&base_url) {
            Ok(parsed) if matches!(parsed.scheme(), "http" | "https") && parsed.host().is_some() => {
                parsed
            }
            _ => {
                self.minerva_health_ok.store(false, Ordering::Relaxed);
                self.minerva_consecutive_failures.store(0, Ordering::SeqCst);
                status.error_code = "invalid_url".to_string();
                status.error = Some(format!("Invalid Minerva URL: {base_url}"));
                *self.minerva_status.write().unwrap_or_else(|e| e.into_inner()) = status.clone();
                return status;
            }
        };

        let mut effective_url = base_url.clone();
        let mut effective_host = parsed_base.host_str().map(|s| s.to_string());
        let base_port = parsed_base.port_or_known_default().unwrap_or(3800);
        let client = self.http_for_url(&effective_url);
        let primary_health_url = format!("{effective_url}/api/health");
        let health_resp = client
            .get(&primary_health_url)
            .timeout(Duration::from_secs(5))
            .send()
            .await;

        let mut health_json_override: Option<serde_json::Value> = None;
        let primary_is_loopback = is_loopback_host(effective_host.as_deref());
        let primary_ok = matches!(&health_resp, Ok(r) if r.status().is_success());
        if !primary_ok && (!is_manual || primary_is_loopback) {
            if let Some(peer_ip) = self.fresh_any_v2_poll_peer(Duration::from_secs(20)) {
                if !peer_ip.is_loopback() {
                    let cand_url = format!("http://{peer_ip}:{base_port}");
                    let cand_client = self.http_for_url(&cand_url);
                    if let Ok(cand_resp) = cand_client
                        .get(format!("{cand_url}/api/health"))
                        .timeout(Duration::from_secs(4))
                        .send()
                        .await
                    {
                        if cand_resp.status().is_success() {
                            if let Ok(val) = cand_resp.json::<serde_json::Value>().await {
                                let is_minerva = val
                                    .get("service")
                                    .and_then(|v| v.as_str())
                                    .map(|s| s.to_ascii_uppercase().contains("STORM MINERVA"))
                                    .unwrap_or(false);
                                if is_minerva {
                                    effective_url = cand_url;
                                    effective_host = Some(peer_ip.to_string());
                                    status.url = effective_url.clone();
                                    health_json_override = Some(val);
                                }
                            }
                        }
                    }
                }
            }
        }

        let apply_hysteresis = |err_code: &str,
                                status_code: Option<u16>,
                                err_msg: String,
                                inbound_active: bool,
                                health_ok_now: bool|
         -> Option<MinervaStatus> {
            if is_manual || !prev_connected {
                self.minerva_consecutive_failures.store(0, Ordering::SeqCst);
                return None;
            }
            let fails = self
                .minerva_consecutive_failures
                .fetch_add(1, Ordering::SeqCst)
                .saturating_add(1);
            let transient =
                is_transient_minerva_failure(err_code, status_code, Some(err_msg.as_str()));
            if fails < 3 && (transient || inbound_active || (health_ok_now && fails == 1)) {
                let mut held = prev_status.clone();
                held.connected = true;
                held.error = None;
                held.error_code.clear();
                *self.minerva_status.write().unwrap_or_else(|e| e.into_inner()) = held.clone();
                return Some(held);
            }
            self.minerva_consecutive_failures.store(fails, Ordering::SeqCst);
            None
        };

        let mark_connected = |s: &mut MinervaStatus| {
            s.connected = true;
            s.status_code = Some(200);
            s.error = None;
            s.error_code.clear();
            if s.version.is_none() {
                s.version = prev_status
                    .version
                    .clone()
                    .or_else(|| Some("STORM MINERVA".to_string()));
            }
            if s.indexed_items == 0 && prev_status.indexed_items > 0 {
                s.indexed_items = prev_status.indexed_items;
            }
            self.minerva_consecutive_failures.store(0, Ordering::SeqCst);
            *self
                .minerva_last_connected_at
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
        };

        let health_val_opt = if let Some(val) = health_json_override {
            self.minerva_health_ok.store(true, Ordering::Relaxed);
            Some(val)
        } else {
            match health_resp {
                Ok(resp) if resp.status().is_success() => {
                    self.minerva_health_ok.store(true, Ordering::Relaxed);
                    resp.json::<serde_json::Value>().await.ok()
                }
                Ok(resp) => {
                    let code = resp.status();
                    self.minerva_health_ok.store(false, Ordering::Relaxed);
                    let err_msg = format!("HTTP {code}");
                    let inbound_active = self
                        .fresh_minerva_inbound_poll(
                            effective_host.as_deref(),
                            Duration::from_secs(20),
                        )
                        .is_some();
                    if let Some(held) = apply_hysteresis(
                        "http_error",
                        Some(code.as_u16()),
                        err_msg.clone(),
                        inbound_active,
                        false,
                    ) {
                        return held;
                    }
                    status.error_code = "http_error".to_string();
                    status.status_code = Some(code.as_u16());
                    status.error = Some(err_msg);
                    *self.minerva_status.write().unwrap_or_else(|e| e.into_inner()) = status.clone();
                    return status;
                }
                Err(err) => {
                    let (code, detail) = classify_reqwest_error(&err);
                    self.minerva_health_ok.store(false, Ordering::Relaxed);
                    let inbound_active = self
                        .fresh_minerva_inbound_poll(
                            effective_host.as_deref(),
                            Duration::from_secs(20),
                        )
                        .is_some();
                    if let Some(held) =
                        apply_hysteresis(code, None, detail.clone(), inbound_active, false)
                    {
                        return held;
                    }
                    status.error_code = code.to_string();
                    status.error = Some(detail);
                    *self.minerva_status.write().unwrap_or_else(|e| e.into_inner()) = status.clone();
                    return status;
                }
            }
        };

        if let Some(val) = health_val_opt {
            status.version = extract_minerva_version(&val)
                .or_else(|| prev_status.version.clone())
                .or_else(|| Some("STORM MINERVA".to_string()));
            status.indexed_items = val
                .get("indexed_items")
                .or_else(|| val.get("indexedItems"))
                .or_else(|| val.get("items"))
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
        } else {
            status.version = prev_status
                .version
                .clone()
                .or_else(|| Some("STORM MINERVA".to_string()));
        }

        let inbound_peer =
            self.fresh_minerva_inbound_poll(effective_host.as_deref(), Duration::from_secs(20));
        let inbound_active = inbound_peer.is_some();

        // Non-destructive keepalive fast-path: skip /api/torrent/status (which calls resetAuthCaches())
        // when background-checking an already-connected STORM MINERVA that is actively polling us.
        if !is_manual && prev_connected && inbound_active {
            mark_connected(&mut status);
            *self.minerva_status.write().unwrap_or_else(|e| e.into_inner()) = status.clone();
            return status;
        }

        let eff_client = self.http_for_url(&effective_url);
        let torrent_status_url = format!("{effective_url}/api/torrent/status");
        match eff_client
            .get(&torrent_status_url)
            .timeout(Duration::from_secs(12))
            .send()
            .await
        {
            Ok(ts_resp) => {
                if ts_resp.status().is_success() {
                    if let Ok(ts_val) = ts_resp.json::<serde_json::Value>().await {
                        let (connected, err_msg) = evaluate_minerva_torrent_status(&ts_val);
                        if connected {
                            mark_connected(&mut status);
                        } else if inbound_active
                            && (is_transient_minerva_failure("", Some(200), err_msg.as_deref())
                                || (!is_loopback_host(effective_host.as_deref())
                                    && is_lan_guest_session_status(&ts_val)))
                        {
                            mark_connected(&mut status);
                        } else {
                            let msg = err_msg.unwrap_or_else(|| {
                                "STORM MINERVA reachable, waiting for sync".to_string()
                            });
                            if let Some(held) =
                                apply_hysteresis("", Some(200), msg.clone(), inbound_active, true)
                            {
                                return held;
                            }
                            status.connected = false;
                            status.error = Some(msg);
                            status.error_code = String::new();
                            status.status_code = Some(200);
                        }
                    } else {
                        let msg = "STORM MINERVA /api/torrent/status returned invalid JSON"
                            .to_string();
                        if let Some(held) = apply_hysteresis(
                            "http_error",
                            Some(200),
                            msg.clone(),
                            inbound_active,
                            true,
                        ) {
                            return held;
                        }
                        status.connected = false;
                        status.error_code = "http_error".to_string();
                        status.status_code = Some(200);
                        status.error = Some(msg);
                    }
                } else {
                    let code = ts_resp.status();
                    let msg = format!("STORM MINERVA reachable, /api/torrent/status HTTP {code}");
                    if let Some(held) = apply_hysteresis(
                        "http_error",
                        Some(code.as_u16()),
                        msg.clone(),
                        inbound_active,
                        true,
                    ) {
                        return held;
                    }
                    status.connected = false;
                    status.error_code = "http_error".to_string();
                    status.status_code = Some(code.as_u16());
                    status.error = Some(msg);
                }
            }
            Err(err) => {
                let (code, detail) = classify_reqwest_error(&err);
                if inbound_active && is_transient_minerva_failure(code, None, Some(&detail)) {
                    mark_connected(&mut status);
                } else {
                    let msg =
                        format!("STORM MINERVA reachable, /api/torrent/status error: {detail}");
                    if let Some(held) =
                        apply_hysteresis(code, None, msg.clone(), inbound_active, true)
                    {
                        return held;
                    }
                    status.connected = false;
                    status.error_code = code.to_string();
                    status.error = Some(msg);
                }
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

        let storm_host = resolve_minerva_sync_host(&base_url, storage::get_lan_ip());
        let payload = serde_json::json!({
            "torrentClient": "storm_torrent",
            "stormTorrentHost": storm_host,
            "stormTorrentPort": settings.web_port,
            "stormTorrentUser": settings.web_username,
            "stormTorrentPass": settings.web_password,
            "stormTorrentUseHttps": false
        });

        let mut req = client
            .post(format!("{base_url}/api/config"))
            .timeout(Duration::from_secs(12))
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

    pub fn http_client(&self) -> reqwest::Client {
        self.http_client.clone()
    }

    pub fn get_update_info(&self) -> UpdateInfo {
        self.update_info
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
            .unwrap_or_else(|| UpdateInfo {
                current_version: env!("CARGO_PKG_VERSION").to_string(),
                ..Default::default()
            })
    }

    pub async fn check_updates(&self) -> Option<UpdateInfo> {
        let info = crate::updater::check_for_updates(&self.http_client).await;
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
        // 1. Speed history ring buffer (120 points) + per-torrent 90s speed history + disk I/O + lifetime stats
        let now_ts = Utc::now().timestamp();
        let snap = self.session.stats_snapshot();
        let dl_bps = snap.download_speed.as_bytes();
        let up_bps = snap.upload_speed.as_bytes();
        let cur_fetched = snap.counters.fetched_bytes;
        let cur_uploaded = snap.counters.uploaded_bytes;
        let prev_fetched = self.prev_session_fetched.swap(cur_fetched, Ordering::Relaxed);
        let prev_uploaded = self.prev_session_uploaded.swap(cur_uploaded, Ordering::Relaxed);
        let dl_delta = cur_fetched.saturating_sub(prev_fetched);
        let up_delta = cur_uploaded.saturating_sub(prev_uploaded);

        let (disk_read_bps, disk_write_bps) = self
            .io_sampler
            .lock()
            .map(|mut s| s.sample())
            .unwrap_or((0, 0));
        {
            let mut flags = self
                .runtime_flags
                .write()
                .unwrap_or_else(|e| e.into_inner());
            flags.disk_read_bps = disk_read_bps;
            flags.disk_write_bps = disk_write_bps;
        }
        {
            let mut st = self
                .stats_store
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            st.record_tick(dl_delta, up_delta, dl_bps, up_bps, dl_bps > 0 || up_bps > 0);
        }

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

        // Prune stale peer speed samples & auto-reseed stalled torrents every 30s
        if tick > 0 && tick % 30 == 0 {
            if let Ok(mut pbytes) = self.peer_prev_bytes.write() {
                pbytes.retain(|_, s| s.prev_at.elapsed() <= Duration::from_secs(60));
            }
            if self
                .reseed_auto_in_flight
                .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
            {
                if let Some(engine_arc) = self.self_weak.get().and_then(|w| w.upgrade()) {
                    let flag = Arc::clone(&self.reseed_auto_in_flight);
                    let settings_reseed = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();
                    tokio::spawn(async move {
                        let _guard = AtomicFlagGuard { flag };
                        engine_arc.check_auto_reseed_stalled(&settings_reseed, now_ts).await;
                    });
                } else {
                    self.reseed_auto_in_flight.store(false, Ordering::SeqCst);
                }
            }
        }

        let settings = self.settings.read().unwrap_or_else(|e| e.into_inner()).clone();

        // 2. Every 2s: VPN Kill Switch & bound interface health check
        if tick % 2 == 0 {
            self.check_vpn_kill_switch(&settings).await;
        }

        // 3. Every 3s: Throttled sysinfo + Game Mode (offloaded off Tokio workers) + Watch Folder
        if tick % 3 == 0 {
            if let Some(engine_arc) = self.self_weak.get().and_then(|w| w.upgrade()) {
                if engine_arc
                    .sysinfo_refresh_in_flight
                    .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                    .is_ok()
                {
                    let flag = Arc::clone(&engine_arc.sysinfo_refresh_in_flight);
                    let settings_snap = settings.clone();
                    let dl_dir = resolve_download_dir(&settings_snap);
                    let dl_dir_str = dl_dir.to_string_lossy().to_string();
                    let uptime = self.started_at.elapsed().as_secs();
                    tokio::spawn(async move {
                        let _guard = AtomicFlagGuard { flag };
                        let eng_for_block = Arc::clone(&engine_arc);
                        let settings_for_block = settings_snap.clone();
                        let res = tokio::task::spawn_blocking(move || {
                            if let Ok(mut sys) = eng_for_block.sys.lock() {
                                if settings_for_block.game_mode_enabled {
                                    sys.refresh_processes_specifics(
                                        ProcessesToUpdate::All,
                                        true,
                                        ProcessRefreshKind::nothing(),
                                    );
                                }
                                let metrics =
                                    collect_system_metrics(&mut sys, &dl_dir_str, uptime);
                                let gm_check =
                                    automation::detect_game_mode(&settings_for_block, &sys);
                                Some((metrics, gm_check))
                            } else {
                                None
                            }
                        })
                        .await
                        .ok()
                        .flatten();

                        if let Some((metrics, gm_check)) = res {
                            *engine_arc
                                .cached_metrics
                                .write()
                                .unwrap_or_else(|e| e.into_inner()) = metrics;
                            engine_arc
                                .evaluate_automation_modes(&settings_snap, gm_check)
                                .await;
                        }
                    });
                }
            } else {
                self.apply_effective_ratelimits(&settings);
            }

            if settings.watch_enabled && !settings.watch_dir.trim().is_empty() {
                self.scan_watch_dir(&settings).await;
            }
        } else {
            self.apply_effective_ratelimits(&settings);
        }

        // 4. Every 1s: Fast-resume memory snapshot, completion pipeline, seed rules, queue limits, 15s meta flush
        self.enforce_rules_and_queue(&settings).await;

        // 5. Every 5s: Disk Space Guard
        if tick % 5 == 0 {
            self.check_disk_space_guard(&settings).await;
        }

        // 6. Every 60s: Cache pruning, session backup, auto-snapshot, due RSS feeds & 24h tracker update
        if tick > 0 && tick % 60 == 0 {
            self.prune_stale_per_hash_caches();
            self.maybe_run_auto_snapshot(false);

            let session_dir = storage::app_data_dir().join("session");
            tokio::task::spawn_blocking(move || {
                let _ = backup_session_json(&session_dir);
            });

            if self
                .rss_refresh_in_flight
                .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
            {
                if let Some(engine_arc) = self.self_weak.get().and_then(|w| w.upgrade()) {
                    let flag = Arc::clone(&self.rss_refresh_in_flight);
                    tokio::spawn(async move {
                        let _guard = AtomicFlagGuard { flag };
                        engine_arc.refresh_rss_due_feeds().await;
                    });
                } else {
                    self.rss_refresh_in_flight.store(false, Ordering::SeqCst);
                }
            }

            if settings.tracker_list_auto_update
                && !settings.tracker_list_url.trim().is_empty()
                && now_ts.saturating_sub(settings.tracker_list_last_updated) >= 86_400
                && self
                    .tracker_refresh_in_flight
                    .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                    .is_ok()
            {
                if let Some(engine_arc) = self.self_weak.get().and_then(|w| w.upgrade()) {
                    let flag = Arc::clone(&self.tracker_refresh_in_flight);
                    tokio::spawn(async move {
                        let _guard = AtomicFlagGuard { flag };
                        let _ = engine_arc.refresh_tracker_list_subscription().await;
                    });
                } else {
                    self.tracker_refresh_in_flight.store(false, Ordering::SeqCst);
                }
            }
        }

        // 7. Periodic non-blocking STORM MINERVA health check + auto-sync (10s disconnected/retrying / 30s connected)
        let minerva_connected = self
            .minerva_status
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .connected;
        let minerva_retrying = self.minerva_consecutive_failures.load(Ordering::Relaxed) > 0;
        let minerva_interval = if minerva_connected && !minerva_retrying {
            30
        } else {
            10
        };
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

        // 8. Taskbar progress callback + UI notification
        let cb = self.taskbar_cb.read().unwrap_or_else(|e| e.into_inner()).clone();
        if let Some(cb) = cb {
            let (done, total, state, tip) = self.compute_taskbar_progress(dl_bps, up_bps);
            cb(done, total, state, tip);
        }
        let _ = self.notify_tx.send(());
    }

    async fn check_vpn_kill_switch(&self, settings: &AppSettings) {
        let iface = settings.bind_interface.trim().to_string();
        if iface.is_empty() {
            let mut flags = self
                .runtime_flags
                .write()
                .unwrap_or_else(|e| e.into_inner());
            flags.vpn_kill_switch_active = false;
            flags.vpn_interface_up = true;
            flags.vpn_interface_ip.clear();
            return;
        }

        let iface_check = iface.clone();
        let (is_up, iface_ip) = tokio::task::spawn_blocking(move || {
            network_guard::check_bound_interface(&iface_check)
        })
        .await
        .unwrap_or((false, String::new()));
        let prev_active = {
            let mut flags = self
                .runtime_flags
                .write()
                .unwrap_or_else(|e| e.into_inner());
            flags.vpn_interface_up = is_up;
            flags.vpn_interface_ip = iface_ip;
            let prev = flags.vpn_kill_switch_active;
            if settings.vpn_kill_switch {
                flags.vpn_kill_switch_active = !is_up;
            } else {
                flags.vpn_kill_switch_active = false;
            }
            prev
        };

        if !settings.vpn_kill_switch {
            return;
        }

        if !is_up {
            // Immediately pause ALL live or initializing non-paused torrents for IP safety.
            let mut paused_hashes = Vec::new();
            for handle in collect_session_handles(&self.session) {
                let st = handle.stats().state;
                let active = matches!(
                    st,
                    TorrentStatsState::Live | TorrentStatsState::Initializing { paused: false }
                ) || !handle.is_paused();
                if active {
                    if self.session.pause(&handle).await.is_ok() {
                        paused_hashes.push(handle.info_hash().as_string().to_lowercase());
                    }
                }
            }
            if !paused_hashes.is_empty() {
                let snap = {
                    let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
                    for h in &paused_hashes {
                        if let Some(entry) = meta.torrents.get_mut(h) {
                            entry.paused_by_kill_switch = true;
                        }
                    }
                    meta.clone()
                };
                Self::spawn_save_meta(snap);
            }
            if !prev_active {
                self.log(
                    "warn",
                    format!(
                        "VPN Kill Switch tripped: bound interface '{iface}' is down; paused {} torrent(s)",
                        paused_hashes.len()
                    ),
                );
                #[cfg(target_os = "windows")]
                if settings.windows_toast_notifications {
                    let (title, body) = if storage::resolve_effective_language(&settings.language) == "ru" {
                        (
                            "VPN Kill Switch активирован",
                            format!("Интерфейс {iface} недоступен - все торренты приостановлены"),
                        )
                    } else {
                        (
                            "VPN Kill Switch Triggered",
                            format!("Interface {iface} is down - all torrents paused"),
                        )
                    };
                    win_features::send_windows_toast(title, &body, None, None, "", "");
                }
            }
        } else if prev_active {
            self.log(
                "info",
                format!("VPN Kill Switch cleared: bound interface '{iface}' is up again"),
            );
            if settings.vpn_auto_resume {
                let (to_resume, meta_snap) = {
                    let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
                    let mut list = Vec::new();
                    for (h, entry) in meta.torrents.iter_mut() {
                        if entry.paused_by_kill_switch {
                            entry.paused_by_kill_switch = false;
                            if !entry.paused_by_disk_guard
                                && !entry.paused_by_queue
                                && !entry.paused_by_game_mode
                                && !entry.paused_by_schedule
                            {
                                list.push(h.clone());
                            }
                        }
                    }
                    let snap = if list.is_empty() {
                        None
                    } else {
                        Some(meta.clone())
                    };
                    (list, snap)
                };
                if let Some(snap) = meta_snap {
                    Self::spawn_save_meta(snap);
                }
                if !to_resume.is_empty() {
                    let handles = self.resolve_handles(&to_resume);
                    for (_, handle) in &handles {
                        let _ = self.session.unpause(handle).await;
                    }
                    self.log(
                        "info",
                        format!("VPN Kill Switch auto-resumed {} torrent(s)", handles.len()),
                    );
                }
            }
        }
    }

    async fn evaluate_automation_modes(&self, settings: &AppSettings, gm_check: GameModeCheck) {
        let sched_mode = automation::evaluate_schedule_grid(settings);
        let (prev_gm, prev_sched, kill_switch_active, disk_guard_active) = {
            let mut flags = self
                .runtime_flags
                .write()
                .unwrap_or_else(|e| e.into_inner());
            let pg = flags.game_mode_active;
            let ps = flags.schedule_mode.clone();
            flags.game_mode_active = gm_check.active;
            flags.game_mode_reason = gm_check.reason.clone();
            flags.schedule_mode = sched_mode.to_string();
            (pg, ps, flags.vpn_kill_switch_active, flags.disk_guard_triggered)
        };
        *self
            .game_mode_check
            .write()
            .unwrap_or_else(|e| e.into_inner()) = gm_check.clone();

        if gm_check.active != prev_gm {
            if gm_check.active {
                self.log(
                    "info",
                    format!(
                        "Game Mode activated ({}) - action: {}",
                        gm_check.reason, settings.game_mode_action
                    ),
                );
            } else {
                self.log("info", "Game Mode deactivated");
            }
        }
        if sched_mode != prev_sched {
            self.log("info", format!("Schedule mode changed: {prev_sched} -> {sched_mode}"));
        }

        // Apply effective limits only if changed
        self.apply_effective_ratelimits(settings);

        let want_gm_pause = gm_check.active
            && settings
                .game_mode_action
                .trim()
                .eq_ignore_ascii_case("pause");
        let want_sched_pause = sched_mode == "paused";

        // Pause active non-forced torrents if Game Mode or Schedule requests pause
        if want_gm_pause || want_sched_pause {
            let handles = collect_session_handles(&self.session);
            let mut to_pause: Vec<(String, ManagedTorrentHandle)> = Vec::new();
            {
                let meta = self.meta.read().unwrap_or_else(|e| e.into_inner());
                for handle in handles {
                    let st = handle.stats().state;
                    if !matches!(st, TorrentStatsState::Live) {
                        continue;
                    }
                    let hash = handle.info_hash().as_string().to_lowercase();
                    let is_forced = meta.torrents.get(&hash).is_some_and(|m| m.force_start);
                    if !is_forced {
                        to_pause.push((hash, handle));
                    }
                }
            }
            if !to_pause.is_empty() {
                for (_, handle) in &to_pause {
                    let _ = self.session.pause(handle).await;
                }
                let snap = {
                    let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
                    for (h, _) in &to_pause {
                        if let Some(entry) = meta.torrents.get_mut(h) {
                            if want_gm_pause {
                                entry.paused_by_game_mode = true;
                            }
                            if want_sched_pause {
                                entry.paused_by_schedule = true;
                            }
                        }
                    }
                    meta.clone()
                };
                Self::spawn_save_meta(snap);
            }
        }

        // Auto-resume torrents when Game Mode or Schedule pause ends (unless blocked by another guard)
        if (!want_gm_pause || !want_sched_pause) && !kill_switch_active && !disk_guard_active {
            let (to_resume, meta_snap) = {
                let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
                let mut list = Vec::new();
                for (h, entry) in meta.torrents.iter_mut() {
                    let mut cleared = false;
                    if !want_gm_pause && entry.paused_by_game_mode {
                        entry.paused_by_game_mode = false;
                        cleared = true;
                    }
                    if !want_sched_pause && entry.paused_by_schedule {
                        entry.paused_by_schedule = false;
                        cleared = true;
                    }
                    if cleared
                        && !entry.paused_by_game_mode
                        && !entry.paused_by_schedule
                        && !entry.paused_by_kill_switch
                        && !entry.paused_by_disk_guard
                        && !entry.paused_by_queue
                    {
                        list.push(h.clone());
                    }
                }
                let snap = if list.is_empty() {
                    None
                } else {
                    Some(meta.clone())
                };
                (list, snap)
            };
            if let Some(snap) = meta_snap {
                Self::spawn_save_meta(snap);
            }
            if !to_resume.is_empty() {
                let handles = self.resolve_handles(&to_resume);
                for (_, handle) in &handles {
                    let _ = self.session.unpause(handle).await;
                }
            }
        }
    }

    async fn check_disk_space_guard(&self, settings: &AppSettings) {
        if !settings.disk_guard_enabled || settings.disk_guard_min_gb == 0 {
            self.runtime_flags
                .write()
                .unwrap_or_else(|e| e.into_inner())
                .disk_guard_triggered = false;
            self.disk_guard_toast_sent.store(false, Ordering::SeqCst);
            return;
        }

        let handles = collect_session_handles(&self.session);
        let mut active_dl: Vec<(String, ManagedTorrentHandle, PathBuf)> = Vec::new();
        let mut dirs_to_check: Vec<PathBuf> = Vec::new();
        let default_dir = resolve_download_dir(settings);
        dirs_to_check.push(default_dir);

        for handle in handles {
            let stats = handle.stats();
            if matches!(stats.state, TorrentStatsState::Live) && !stats.finished {
                let out_dir = handle.output_folder().to_path_buf();
                if !dirs_to_check.iter().any(|d| d == &out_dir) {
                    dirs_to_check.push(out_dir.clone());
                }
                active_dl.push((
                    handle.info_hash().as_string().to_lowercase(),
                    handle,
                    out_dir,
                ));
            }
        }

        let mut low_hit: Option<(PathBuf, u64, u64)> = None;
        for dir in &dirs_to_check {
            if let Some((free_b, thresh_b)) =
                automation::check_disk_space_low(dir, settings.disk_guard_min_gb)
            {
                low_hit = Some((dir.clone(), free_b, thresh_b));
                break;
            }
        }

        if let Some((low_dir, free_b, _)) = low_hit {
            self.runtime_flags
                .write()
                .unwrap_or_else(|e| e.into_inner())
                .disk_guard_triggered = true;

            if !active_dl.is_empty() {
                for (_, handle, _) in &active_dl {
                    let _ = self.session.pause(handle).await;
                }
                let snap = {
                    let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
                    for (h, _, _) in &active_dl {
                        if let Some(entry) = meta.torrents.get_mut(h) {
                            entry.paused_by_disk_guard = true;
                        }
                    }
                    meta.clone()
                };
                Self::spawn_save_meta(snap);
            }

            if !self.disk_guard_toast_sent.swap(true, Ordering::SeqCst) {
                let free_gb = free_b as f64 / (1024.0 * 1024.0 * 1024.0);
                self.log(
                    "warn",
                    format!(
                        "Disk Space Guard: low free space on {} ({free_gb:.2} GiB < {} GiB); paused {} active download(s)",
                        low_dir.display(),
                        settings.disk_guard_min_gb,
                        active_dl.len()
                    ),
                );
                #[cfg(target_os = "windows")]
                if settings.windows_toast_notifications {
                    let eff_lang = storage::resolve_effective_language(&settings.language);
                    let (title, body) = if eff_lang == "ru" {
                        (
                            "Мало места на диске",
                            format!(
                                "Осталось {free_gb:.2} ГБ (порог {} ГБ) - загрузки приостановлены",
                                settings.disk_guard_min_gb
                            ),
                        )
                    } else {
                        (
                            "Low Disk Space Guard",
                            format!(
                                "Only {free_gb:.2} GiB free (threshold {} GiB) - active downloads paused",
                                settings.disk_guard_min_gb
                            ),
                        )
                    };
                    win_features::send_windows_toast(
                        title,
                        &body,
                        Some(&low_dir.to_string_lossy()),
                        None,
                        if eff_lang == "ru" {
                            "Открыть папку"
                        } else {
                            "Open Folder"
                        },
                        "",
                    );
                }
            }
        } else {
            let was_triggered = {
                let mut rf = self
                    .runtime_flags
                    .write()
                    .unwrap_or_else(|e| e.into_inner());
                let prev = rf.disk_guard_triggered;
                rf.disk_guard_triggered = false;
                prev
            };
            self.disk_guard_toast_sent.store(false, Ordering::SeqCst);
            if was_triggered {
                let mut to_resume_hashes: Vec<String> = Vec::new();
                let meta_snap = {
                    let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
                    for (h, entry) in meta.torrents.iter_mut() {
                        if entry.paused_by_disk_guard {
                            entry.paused_by_disk_guard = false;
                            if !entry.paused_by_kill_switch
                                && !entry.paused_by_queue
                                && !entry.paused_by_game_mode
                                && !entry.paused_by_schedule
                            {
                                to_resume_hashes.push(h.clone());
                            }
                        }
                    }
                    if to_resume_hashes.is_empty() {
                        None
                    } else {
                        Some(meta.clone())
                    }
                };
                if let Some(snap) = meta_snap {
                    Self::spawn_save_meta(snap);
                    let mut resumed = 0usize;
                    for h in to_resume_hashes {
                        if let Some((_, handle)) = self.find_handle(&h) {
                            if self.session.unpause(&handle).await.is_ok() {
                                resumed += 1;
                            }
                        }
                    }
                    if resumed > 0 {
                        self.log("info", format!("Disk Guard: free space recovered, auto-resumed {resumed} torrent(s)"));
                    }
                }
            }
        }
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
            paused_by_other_guard: bool,
            priority: i32,
            added_on: i64,
        }

        struct CompletionJob {
            hash: String,
            name: String,
            save_path: String,
            temp_path: Option<String>,
            output_folder: String,
            category: String,
            tags: Vec<String>,
            first_file_rel: Option<String>,
            file_count: usize,
            moved_on_complete: bool,
            extracted_on_complete: bool,
        }

        let mut items = Vec::new();
        let now = Utc::now().timestamp();
        let mut meta_flush_now = false;
        let mut structural_dirty = false;
        let mut counters_dirty = false;
        let mut newly_completed: Vec<CompletionJob> = Vec::new();
        let mut freshly_notified_jobs: Vec<CompletionJob> = Vec::new();

        {
            // Collect handle snapshots OUTSIDE meta.write() so the lock is held for microseconds.
            let handles = collect_session_handles(&self.session);
            let mut handle_snaps = Vec::with_capacity(handles.len());
            for handle in handles {
                let hash = handle.info_hash().as_string().to_lowercase();
                let stats = handle.stats();
                let is_live = matches!(stats.state, TorrentStatsState::Live);
                let is_paused = handle.is_paused();
                let t_dl = stats
                    .live
                    .as_ref()
                    .map(|l| l.download_speed.as_bytes())
                    .unwrap_or(0);
                let ratio = if stats.progress_bytes > 0 {
                    stats.uploaded_bytes as f64 / stats.progress_bytes as f64
                } else {
                    0.0
                };
                handle_snaps.push((hash, handle, stats, is_live, is_paused, t_dl, ratio));
            }

            let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
            let mut prev_fin = self
                .prev_torrent_finished
                .lock()
                .unwrap_or_else(|e| e.into_inner());

            for (hash, handle, stats, is_live, is_paused, t_dl, ratio) in handle_snaps {
                let entry = meta
                    .torrents
                    .entry(hash.clone())
                    .or_insert_with(|| TorrentMeta {
                        hash: hash.clone(),
                        added_on: now,
                        save_path: handle.output_folder().to_string_lossy().to_string(),
                        ..Default::default()
                    });

                // Update honest fast-resume progress snapshot in memory when NOT initializing
                if snapshot_handle_progress_into_meta(&handle, entry) {
                    structural_dirty = true;
                }

                if is_live && !stats.finished && t_dl > 0 {
                    entry.active_download_secs = entry.active_download_secs.saturating_add(1);
                    counters_dirty = true;
                }

                let was_finished = prev_fin
                    .get(&hash)
                    .copied()
                    .unwrap_or(entry.completed_on > 0);
                prev_fin.insert(hash.clone(), stats.finished);

                if stats.finished && (!was_finished || entry.completed_on == 0) {
                    if entry.completed_on == 0 {
                        entry.completed_on = now;
                        meta_flush_now = true;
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
                    let (first_file_rel, file_count) = handle
                        .metadata
                        .load()
                        .as_ref()
                        .map(|m| {
                            let first = m
                                .file_infos
                                .first()
                                .map(|fi| fi.relative_filename.to_string_lossy().to_string());
                            (first, m.file_infos.len())
                        })
                        .unwrap_or((None, 0));

                    newly_completed.push(CompletionJob {
                        hash: hash.clone(),
                        name: disp_name,
                        save_path: save_dir,
                        temp_path: entry.temp_path.clone(),
                        output_folder: handle.output_folder().to_string_lossy().to_string(),
                        category: entry.category.clone(),
                        tags: entry.tags.clone(),
                        first_file_rel,
                        file_count,
                        moved_on_complete: entry.moved_on_complete,
                        extracted_on_complete: entry.extracted_on_complete,
                    });
                }

                if stats.finished && is_live {
                    entry.seed_time_secs = entry.seed_time_secs.saturating_add(1);
                    counters_dirty = true;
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
                    paused_by_other_guard: entry.paused_by_kill_switch
                        || entry.paused_by_disk_guard
                        || entry.paused_by_game_mode
                        || entry.paused_by_schedule,
                    priority: entry.priority,
                    added_on: entry.added_on,
                });
            }

            if !newly_completed.is_empty() {
                if let Ok(mut set) = self.notified_completed.lock() {
                    for job in &newly_completed {
                        if set.insert(job.hash.clone()) {
                            self.completed_event_seq.fetch_add(1, Ordering::Relaxed);
                            *self
                                .last_completed_name
                                .write()
                                .unwrap_or_else(|e| e.into_inner()) = Some(job.name.clone());
                            self.log("info", format!("Completed: {}", job.name));
                            freshly_notified_jobs.push(CompletionJob {
                                hash: job.hash.clone(),
                                name: job.name.clone(),
                                save_path: job.save_path.clone(),
                                temp_path: job.temp_path.clone(),
                                output_folder: job.output_folder.clone(),
                                category: job.category.clone(),
                                tags: job.tags.clone(),
                                first_file_rel: job.first_file_rel.clone(),
                                file_count: job.file_count,
                                moved_on_complete: job.moved_on_complete,
                                extracted_on_complete: job.extracted_on_complete,
                            });
                        }
                    }
                }
            }

            if structural_dirty {
                self.meta_dirty.store(true, Ordering::Relaxed);
            }
            if counters_dirty {
                self.meta_counters_dirty.store(true, Ordering::Relaxed);
            }
            // Flush immediately on completion, every 15s on structural changes, or every 120s on counter-only ticks
            let elapsed = self
                .last_meta_flush
                .lock()
                .map(|ts| ts.elapsed())
                .unwrap_or(Duration::ZERO);
            let structural_due =
                self.meta_dirty.load(Ordering::Relaxed) && elapsed >= Duration::from_secs(15);
            let counters_due = self.meta_counters_dirty.load(Ordering::Relaxed)
                && elapsed >= Duration::from_secs(120);
            if meta_flush_now || structural_due || counters_due {
                let snap = meta.clone();
                drop(meta);
                self.persist_meta_snapshot_async(snap);
            }
        }

        // Record lifetime stats & spawn post-completion automation pipeline for newly completed torrents
        if !freshly_notified_jobs.is_empty() {
            {
                let mut st = self
                    .stats_store
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                for _ in &freshly_notified_jobs {
                    st.record_completed();
                }
            }
            if let Some(eng) = self.self_weak.get().and_then(|w| w.upgrade()) {
                for job in freshly_notified_jobs {
                    let eng_clone = Arc::clone(&eng);
                    let settings_snap = settings.clone();
                    tokio::spawn(async move {
                        let mut final_save_dir = job.save_path.clone();
                        let mut content_path = if job.file_count == 1 {
                            job.first_file_rel
                                .as_deref()
                                .map(|r| PathBuf::from(&job.output_folder).join(r))
                                .unwrap_or_else(|| PathBuf::from(&job.output_folder))
                        } else {
                            PathBuf::from(&job.output_folder)
                        };

                        // 1. Auto-Move Completed from temp_path / output_folder to save_path
                        if settings_snap.auto_move_completed && !job.moved_on_complete {
                            let src_folder = PathBuf::from(&job.output_folder);
                            let dst_root = PathBuf::from(&job.save_path);
                            let has_temp = job
                                .temp_path
                                .as_deref()
                                .is_some_and(|t| !t.trim().is_empty());
                            if (has_temp || src_folder != dst_root)
                                && !job.save_path.trim().is_empty()
                                && src_folder != dst_root
                            {
                                let move_res: anyhow::Result<PathBuf> = if job.file_count == 1 {
                                    if let Some(rel) = job.first_file_rel.clone() {
                                        let src_r = src_folder.clone();
                                        let dst_r = dst_root.clone();
                                        tokio::task::spawn_blocking(move || {
                                            automation::move_completed_content(&src_r, &dst_r, &rel)
                                        })
                                        .await
                                        .unwrap_or_else(|e| Err(anyhow::anyhow!("{e}")))
                                    } else {
                                        Ok(dst_root.clone())
                                    }
                                } else if let (Some(src_parent), Some(folder_name)) = (
                                    src_folder.parent().map(|p| p.to_path_buf()),
                                    src_folder
                                        .file_name()
                                        .map(|n| n.to_string_lossy().to_string()),
                                ) {
                                    let dst_r = dst_root.clone();
                                    tokio::task::spawn_blocking(move || {
                                        automation::move_completed_content(
                                            &src_parent,
                                            &dst_r,
                                            &folder_name,
                                        )
                                    })
                                    .await
                                    .unwrap_or_else(|e| Err(anyhow::anyhow!("{e}")))
                                } else {
                                    Ok(dst_root.clone())
                                };

                                match move_res {
                                    Ok(moved_path) => {
                                        content_path = moved_path.clone();
                                        final_save_dir = dst_root.to_string_lossy().to_string();
                                        let snap = {
                                            let mut meta = eng_clone
                                                .meta
                                                .write()
                                                .unwrap_or_else(|e| e.into_inner());
                                            if let Some(entry) = meta.torrents.get_mut(&job.hash) {
                                                entry.moved_on_complete = true;
                                                entry.temp_path = None;
                                                entry.save_path = final_save_dir.clone();
                                            }
                                            meta.clone()
                                        };
                                        Self::spawn_save_meta(snap);
                                        eng_clone
                                            .reattach_live_torrent(
                                                &job.hash,
                                                Some(PathBuf::from(&final_save_dir)),
                                                None,
                                            )
                                            .await;
                                        eng_clone.log(
                                            "info",
                                            format!(
                                                "Auto-moved completed torrent '{}' -> {}",
                                                job.name,
                                                moved_path.display()
                                            ),
                                        );
                                    }
                                    Err(err) => {
                                        eng_clone.log(
                                            "warn",
                                            format!(
                                                "Auto-move failed for '{}': {err:#}",
                                                job.name
                                            ),
                                        );
                                    }
                                }
                            }
                        }

                        // 2. Auto-Extract Archives (.zip / .7z)
                        if settings_snap.auto_extract_archives && !job.extracted_on_complete {
                            let target = content_path.clone();
                            let extract_res = tokio::task::spawn_blocking(move || {
                                automation::extract_archives_in_path(&target)
                            })
                            .await
                            .unwrap_or_else(|e| Err(anyhow::anyhow!("{e}")));
                            match extract_res {
                                Ok(count) => {
                                    let snap = {
                                        let mut meta = eng_clone
                                            .meta
                                            .write()
                                            .unwrap_or_else(|e| e.into_inner());
                                        if let Some(entry) = meta.torrents.get_mut(&job.hash) {
                                            entry.extracted_on_complete = true;
                                        }
                                        meta.clone()
                                    };
                                    Self::spawn_save_meta(snap);
                                    if count > 0 {
                                        eng_clone.log(
                                            "info",
                                            format!(
                                                "Auto-extracted {count} archive(s) for '{}'",
                                                job.name
                                            ),
                                        );
                                    }
                                }
                                Err(err) => {
                                    eng_clone.log(
                                        "warn",
                                        format!("Auto-extract failed for '{}': {err:#}", job.name),
                                    );
                                }
                            }
                        }

                        // 3. Post-Download Custom Command
                        if settings_snap.post_download_cmd_enabled
                            && !settings_snap.post_download_cmd.trim().is_empty()
                        {
                            let cmd = settings_snap.post_download_cmd.clone();
                            let nm = job.name.clone();
                            let cp = content_path.to_string_lossy().to_string();
                            let sd = final_save_dir.clone();
                            let ih = job.hash.clone();
                            let cat = job.category.clone();
                            let tags = job.tags.clone();
                            let cmd_res = tokio::task::spawn_blocking(move || {
                                automation::run_post_download_command(
                                    &cmd, &nm, &cp, &sd, &ih, &cat, &tags,
                                )
                            })
                            .await
                            .unwrap_or_else(|e| Err(anyhow::anyhow!("{e}")));
                            if let Err(err) = cmd_res {
                                eng_clone.log(
                                    "warn",
                                    format!(
                                        "Post-download command failed for '{}': {err:#}",
                                        job.name
                                    ),
                                );
                            }
                        }

                        // 4. Native Windows Toast Notification
                        #[cfg(target_os = "windows")]
                        if settings_snap.windows_toast_notifications {
                            let (title, btn_folder, btn_file) = if settings_snap.language == "ru" {
                                ("Загрузка завершена", "Открыть папку", "Открыть файл")
                            } else {
                                ("Download Complete", "Open Folder", "Open File")
                            };
                            let file_opt = if content_path.is_file() {
                                Some(content_path.to_string_lossy().to_string())
                            } else {
                                job.first_file_rel.as_deref().and_then(|rel| {
                                    let cand = PathBuf::from(&final_save_dir).join(rel);
                                    if cand.is_file() {
                                        Some(cand.to_string_lossy().to_string())
                                    } else {
                                        None
                                    }
                                })
                            };
                            win_features::send_windows_toast(
                                title,
                                &job.name,
                                Some(&final_save_dir),
                                file_opt.as_deref(),
                                btn_folder,
                                btn_file,
                            );
                        }
                    });
                }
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
                        .map(|j| j.save_path.as_str())
                        .filter(|p| !p.trim().is_empty())
                        .unwrap_or(settings.download_dir.as_str());
                    #[cfg(target_os = "windows")]
                    if !target_folder.trim().is_empty() {
                        let _ = open::that(target_folder);
                    }
                    #[cfg(not(target_os = "windows"))]
                    let _ = target_folder;
                    self.log("info", "All downloads completed: opened target folder");
                }
                "sleep" => {
                    let has_async_post = settings.auto_move_completed
                        || settings.auto_extract_archives
                        || settings.post_download_cmd_enabled;
                    if has_async_post {
                        if let Some(eng) = self.self_weak.get().and_then(|w| w.upgrade()) {
                            eng.log("info", "All downloads completed: waiting 15s for post-processing before sleep");
                            tokio::spawn(async move {
                                tokio::time::sleep(Duration::from_secs(15)).await;
                                if let Err(err) = storage::trigger_power_action("sleep") {
                                    eng.log("warn", format!("Failed to trigger sleep: {err:#}"));
                                }
                            });
                        }
                    } else {
                        self.log("info", "All downloads completed: putting system to sleep");
                        if let Err(err) = storage::trigger_power_action("sleep") {
                            self.log("warn", format!("Failed to trigger sleep: {err:#}"));
                        }
                    }
                }
                "shutdown" => {
                    let has_async_post = settings.auto_move_completed
                        || settings.auto_extract_archives
                        || settings.post_download_cmd_enabled;
                    if has_async_post {
                        if let Some(eng) = self.self_weak.get().and_then(|w| w.upgrade()) {
                            eng.log("info", "All downloads completed: waiting 15s for post-processing before shutdown");
                            tokio::spawn(async move {
                                tokio::time::sleep(Duration::from_secs(15)).await;
                                if let Err(err) = storage::trigger_power_action("shutdown") {
                                    eng.log("warn", format!("Failed to trigger shutdown: {err:#}"));
                                }
                            });
                        }
                    } else {
                        self.log(
                            "info",
                            "All downloads completed: scheduling system shutdown in 30s",
                        );
                        if let Err(err) = storage::trigger_power_action("shutdown") {
                            self.log("warn", format!("Failed to trigger shutdown: {err:#}"));
                        }
                    }
                }
                _ => {}
            }
        }

        // Seed ratio & seed time stop rules (NEVER stop force_start torrents)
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

        // Queueing limits (ALWAYS skip force_start torrents!)
        if !settings.queueing_enabled {
            let mut to_release = Vec::new();
            let snap = {
                let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
                let mut changed = false;
                for (h, entry) in meta.torrents.iter_mut() {
                    if entry.paused_by_queue {
                        entry.paused_by_queue = false;
                        changed = true;
                        if !entry.paused_by_kill_switch
                            && !entry.paused_by_disk_guard
                            && !entry.paused_by_game_mode
                            && !entry.paused_by_schedule
                        {
                            to_release.push(h.clone());
                        }
                    }
                }
                if changed { Some(meta.clone()) } else { None }
            };
            if let Some(s) = snap {
                Self::spawn_save_meta(s);
            }
            if !to_release.is_empty() {
                let handles = self.resolve_handles(&to_release);
                for (_, handle) in handles {
                    let _ = self.session.unpause(&handle).await;
                }
            }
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
            let snap = {
                let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
                for h in &queue_pause_hashes {
                    if let Some(entry) = meta.torrents.get_mut(h) {
                        entry.paused_by_queue = true;
                    }
                }
                meta.clone()
            };
            Self::spawn_save_meta(snap);
        }

        // Do not auto-resume queued torrents while VPN Kill Switch or Disk Guard is blocking traffic
        let flags_snap = self
            .runtime_flags
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if flags_snap.vpn_kill_switch_active
            || flags_snap.disk_guard_triggered
            || flags_snap.schedule_mode == "paused"
            || (flags_snap.game_mode_active
                && settings.game_mode_action.eq_ignore_ascii_case("pause"))
        {
            return;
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
            .filter(|i| {
                i.is_paused
                    && i.paused_by_queue
                    && !i.paused_by_other_guard
                    && !queue_pause_hashes.contains(&i.hash)
            })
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
            let snap = {
                let mut meta = self.meta.write().unwrap_or_else(|e| e.into_inner());
                for c in &to_resume {
                    if let Some(entry) = meta.torrents.get_mut(&c.hash) {
                        entry.paused_by_queue = false;
                    }
                }
                meta.clone()
            };
            Self::spawn_save_meta(snap);
        }
    }

    async fn scan_watch_dir(&self, settings: &AppSettings) {
        let dir = PathBuf::from(settings.watch_dir.trim());
        let files: Vec<(PathBuf, Vec<u8>)> = tokio::task::spawn_blocking(move || {
            if !dir.is_dir() {
                return Vec::new();
            }
            let Ok(entries) = std::fs::read_dir(&dir) else {
                return Vec::new();
            };
            let mut out = Vec::new();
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
                if let Ok(bytes) = std::fs::read(&path) {
                    out.push((path, bytes));
                }
            }
            out
        })
        .await
        .unwrap_or_default();

        for (path, bytes) in files {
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

    fn compute_taskbar_progress(&self, _dl_bps: u64, _up_bps: u64) -> (u64, u64, u8, String) {
        let mut dl_done = 0u64;
        let mut dl_total = 0u64;
        let mut any_downloading = false;
        let mut any_checking = false;
        let mut any_error = false;

        for handle in collect_session_handles(&self.session) {
            let stats = handle.stats();
            match stats.state {
                TorrentStatsState::Error => any_error = true,
                TorrentStatsState::Initializing { paused } if !paused => any_checking = true,
                TorrentStatsState::Live if !stats.finished => {
                    any_downloading = true;
                    dl_done = dl_done.saturating_add(stats.progress_bytes);
                    dl_total = dl_total.saturating_add(stats.total_bytes);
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

        (dl_done, dl_total, state, "STORM TORRENT".to_string())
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

fn load_handle_torrent_bytes(handle: &ManagedTorrentHandle) -> Option<Vec<u8>> {
    if let Some(m) = handle.metadata.load().as_ref() {
        let b = m.torrent_bytes();
        if !b.is_empty() {
            return Some(b.to_vec());
        }
    }
    let hash = handle.info_hash().as_string().to_ascii_lowercase();
    let app_dir = storage::app_data_dir();
    let p = storage::to_long_path(&app_dir.join("session").join(format!("{hash}.torrent")));
    if let Ok(bytes) = std::fs::read(&p) {
        if !bytes.is_empty() {
            return Some(bytes);
        }
    }
    let p_bak = storage::to_long_path(&app_dir.join("torrents").join(format!("{hash}.torrent")));
    std::fs::read(&p_bak).ok().filter(|b| !b.is_empty())
}

fn resolve_download_dir(settings: &AppSettings) -> PathBuf {
    if settings.download_dir.trim().is_empty() {
        storage::default_download_dir()
    } else {
        PathBuf::from(settings.download_dir.trim())
    }
}

fn sanitize_relative_path(raw: &str) -> anyhow::Result<String> {
    let clean = flat_storage::sanitize_relative_file_path(raw)
        .with_context(|| format!("Invalid relative path: {raw}"))?;
    Ok(clean.to_string_lossy().replace('\\', "/"))
}

/// Captures real downloaded bytes & piece counts from a non-initializing handle into `TorrentMeta`.
/// Returns `true` if any persisted progress field changed.
fn snapshot_handle_progress_into_meta(
    handle: &ManagedTorrentHandle,
    entry: &mut TorrentMeta,
) -> bool {
    let stats = handle.stats();
    if matches!(stats.state, TorrentStatsState::Initializing { .. }) {
        return false;
    }

    let mut changed = false;
    let total_bytes = stats.total_bytes;
    let dl_bytes = if total_bytes > 0 {
        stats.progress_bytes.min(total_bytes)
    } else {
        stats.progress_bytes
    };

    if total_bytes > 0 && entry.last_size_bytes != total_bytes {
        entry.last_size_bytes = total_bytes;
        changed = true;
    }
    if entry.last_downloaded_bytes != dl_bytes {
        entry.last_downloaded_bytes = dl_bytes;
        changed = true;
    }

    let (full_pieces, piece_len) = handle
        .metadata
        .load()
        .as_ref()
        .map(|m| {
            (
                m.info.lengths().total_pieces() as usize,
                m.info.lengths().default_piece_length() as u64,
            )
        })
        .unwrap_or((0, 0));

    if full_pieces > 0 {
        let pieces_done = if stats.finished {
            full_pieces
        } else if total_bytes > 0 {
            ((dl_bytes as f64 / total_bytes as f64) * full_pieces as f64)
                .floor()
                .min(full_pieces as f64) as usize
        } else if piece_len > 0 {
            ((dl_bytes / piece_len) as usize).min(full_pieces)
        } else {
            0
        };
        if entry.last_pieces_count != full_pieces {
            entry.last_pieces_count = full_pieces;
            changed = true;
        }
        if entry.last_pieces_completed != pieces_done {
            entry.last_pieces_completed = pieces_done;
            changed = true;
        }
    }

    changed
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DhtMode {
    PersistentPortZero,
    EphemeralNoFile,
    Disabled,
}

fn is_valid_json_object_bytes(bytes: &[u8]) -> bool {
    if bytes.is_empty() || bytes.iter().all(|b| b.is_ascii_whitespace()) {
        return false;
    }
    serde_json::from_slice::<serde_json::Value>(bytes)
        .map(|v| v.is_object())
        .unwrap_or(false)
}

fn write_file_atomic_replace(dst: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(parent) = dst.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut tmp_os = dst.as_os_str().to_os_string();
    tmp_os.push(".tmp");
    let tmp = PathBuf::from(tmp_os);
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }

    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::Foundation::GetLastError;
        use windows_sys::Win32::Storage::FileSystem::{
            MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
        };
        let src_w: Vec<u16> = tmp
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let dst_w: Vec<u16> = dst
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let flags = MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH;
        let mut last_err = 0u32;
        for delay_ms in [0u64, 25, 60, 120] {
            if delay_ms > 0 {
                std::thread::sleep(Duration::from_millis(delay_ms));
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
        let _ = std::fs::remove_file(&tmp);
        Err(std::io::Error::from_raw_os_error(last_err as i32))
    }

    #[cfg(not(windows))]
    {
        std::fs::rename(&tmp, dst)
    }
}

fn quarantine_file(path: &Path, prefix: &str) -> Option<PathBuf> {
    let parent = path.parent()?;
    let stamp = Utc::now().format("%Y%m%d-%H%M%S");
    let mut dst = parent.join(format!("{prefix}.corrupt.{stamp}.json"));
    if dst.exists() {
        let nanos = Utc::now().timestamp_subsec_nanos();
        dst = parent.join(format!("{prefix}.corrupt.{stamp}-{nanos}.json"));
    }
    if std::fs::rename(path, &dst).is_ok() {
        return Some(dst);
    }
    if let Ok(bytes) = std::fs::read(path) {
        let _ = write_file_atomic_replace(&dst, &bytes);
    }
    let _ = std::fs::remove_file(path);
    if dst.exists() {
        Some(dst)
    } else {
        None
    }
}

pub(crate) fn ensure_healthy_dht_json(dht_path: &Path) -> Option<String> {
    if !dht_path.exists() {
        return None;
    }
    let reason = match std::fs::read(dht_path) {
        Ok(bytes) if is_valid_json_object_bytes(&bytes) => return None,
        Ok(bytes) if bytes.is_empty() || bytes.iter().all(|b| b.is_ascii_whitespace()) => {
            "empty file".to_string()
        }
        Ok(_) => "invalid JSON".to_string(),
        Err(err) => format!("read error: {err}"),
    };
    if let Some(qpath) = quarantine_file(dht_path, "dht") {
        Some(format!(
            "Quarantined unhealthy dht.json ({reason}) to '{}'",
            qpath.display()
        ))
    } else {
        let _ = std::fs::remove_file(dht_path);
        Some(format!(
            "Removed unhealthy dht.json ({reason}) to prevent DHT startup failure"
        ))
    }
}

pub(crate) fn sanitize_dht_config_port(dht_path: &Path, ipv4_only: bool) -> Option<u16> {
    let _ = ensure_healthy_dht_json(dht_path);
    // Windows Hyper-V/WinNAT dynamically reserves ephemeral UDP port ranges on both IPv4 and IPv6
    // across reboots. Passing Some(0) overrides any stale stored_port in dht.json while keeping
    // peer_id, routing_table, and peer_store intact.
    let _ = ipv4_only;
    Some(0)
}

pub(crate) fn backup_session_json(session_dir: &Path) -> bool {
    let session_path = session_dir.join("session.json");
    let Ok(bytes) = std::fs::read(&session_path) else {
        return false;
    };
    if !is_valid_json_object_bytes(&bytes) {
        return false;
    }
    let bak_path = session_dir.join("session.json.bak");
    if let Ok(existing_bak) = std::fs::read(&bak_path) {
        if existing_bak == bytes {
            return false;
        }
    }
    write_file_atomic_replace(&bak_path, &bytes).is_ok()
}

pub(crate) fn ensure_healthy_session_json(session_dir: &Path) -> Option<String> {
    let session_path = session_dir.join("session.json");
    let bak_path = session_dir.join("session.json.bak");

    if !session_path.exists() {
        return None;
    }

    match std::fs::read(&session_path) {
        Ok(bytes) if is_valid_json_object_bytes(&bytes) => {
            let needs_backup = std::fs::read(&bak_path)
                .map(|existing| existing != bytes)
                .unwrap_or(true);
            if needs_backup {
                let _ = write_file_atomic_replace(&bak_path, &bytes);
            }
            return None;
        }
        _ => {}
    }

    let quarantine_desc = match quarantine_file(&session_path, "session") {
        Some(qpath) => format!("quarantined to '{}'", qpath.display()),
        None => {
            let _ = std::fs::remove_file(&session_path);
            "removed".to_string()
        }
    };

    if let Ok(bak_bytes) = std::fs::read(&bak_path) {
        if is_valid_json_object_bytes(&bak_bytes)
            && write_file_atomic_replace(&session_path, &bak_bytes).is_ok()
        {
            return Some(format!(
                "Corrupt or truncated session.json {quarantine_desc} and restored from session.json.bak"
            ));
        }
    }

    Some(format!(
        "Corrupt or truncated session.json {quarantine_desc} (no valid session.json.bak available); starting fresh session database"
    ))
}

fn fallback_boot_download_dir() -> PathBuf {
    let default_dir = storage::default_download_dir();
    let long_default = storage::to_long_path(&default_dir);
    if storage::ensure_dir_long_path(&default_dir).is_ok()
        && std::fs::metadata(&long_default)
            .map(|m| m.is_dir())
            .unwrap_or(false)
    {
        return default_dir;
    }
    let app_dl = storage::app_data_dir().join("downloads");
    let _ = storage::ensure_dir_long_path(&app_dl);
    app_dl
}

pub(crate) fn resolve_boot_download_dir(configured: &str) -> (PathBuf, Option<String>) {
    let trimmed = configured.trim();
    if trimmed.is_empty() {
        return (fallback_boot_download_dir(), None);
    }

    let candidate = PathBuf::from(trimmed);
    let long_candidate = storage::to_long_path(&candidate);
    if std::fs::metadata(&long_candidate)
        .map(|m| m.is_dir())
        .unwrap_or(false)
    {
        return (candidate, None);
    }

    match storage::ensure_dir_long_path(&candidate) {
        Ok(())
            if std::fs::metadata(&long_candidate)
                .map(|m| m.is_dir())
                .unwrap_or(false) =>
        {
            (candidate, None)
        }
        Ok(()) => {
            let fallback = fallback_boot_download_dir();
            (
                fallback.clone(),
                Some(format!(
                    "Configured download directory '{}' is not a directory; using fallback '{}'",
                    trimmed,
                    fallback.display()
                )),
            )
        }
        Err(err) => {
            let fallback = fallback_boot_download_dir();
            (
                fallback.clone(),
                Some(format!(
                    "Configured download directory '{}' is unreachable at startup ({err}); using fallback '{}'",
                    trimmed,
                    fallback.display()
                )),
            )
        }
    }
}

fn resolve_plaintext_proxy_password(raw: &str) -> String {
    if raw.is_empty() {
        return String::new();
    }
    if raw.starts_with("dpapi:") || raw.starts_with("v1:") {
        // Never leak raw ciphertext into proxy URL if decryption fails.
        storage::unprotect_secret(raw).unwrap_or_default()
    } else {
        raw.to_string()
    }
}

fn build_engine_http_client(settings: &AppSettings) -> reqwest::Client {
    let mut builder = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .redirect(reqwest::redirect::Policy::limited(10))
        .user_agent(automation::RSS_USER_AGENT);
    let proxy_pass = resolve_plaintext_proxy_password(&settings.proxy_password_enc);
    if let Some(proxy_url) = network_guard::build_proxy_url(settings, &proxy_pass) {
        if let Ok(proxy) = reqwest::Proxy::all(&proxy_url) {
            builder = builder.proxy(proxy);
        }
    } else if let Some(bind_ip) = network_guard::resolve_bind_ipv4(&settings.bind_interface) {
        builder = builder.local_address(std::net::IpAddr::V4(bind_ip));
    }
    builder.build().unwrap_or_default()
}

pub(crate) fn build_session_options(
    settings: &AppSettings,
    listen_port: u16,
    dht_mode: DhtMode,
) -> SessionOptions {
    let bind_iface_configured = !settings.bind_interface.trim().is_empty();
    let bind_ip = network_guard::resolve_bind_ipv4(&settings.bind_interface);
    let kill_switch_isolated =
        bind_iface_configured && bind_ip.is_none() && settings.vpn_kill_switch;

    let decrypted_proxy_pass = resolve_plaintext_proxy_password(&settings.proxy_password_enc);
    let proxy_url = network_guard::build_librqbit_proxy_url(settings, &decrypted_proxy_pass);
    let proxy_active = proxy_url.is_some();

    let dht_path = storage::app_data_dir().join("dht.json");
    let dht = if !settings.enable_dht || kill_switch_isolated || proxy_active {
        None
    } else {
        match dht_mode {
            DhtMode::PersistentPortZero => Some(DhtSessionConfig {
                bootstrap_addrs: None,
                port: sanitize_dht_config_port(&dht_path, settings.ipv4_only),
                persistence: Some(DhtPersistenceConfig {
                    dump_interval: None,
                    config_filename: Some(dht_path),
                }),
            }),
            DhtMode::EphemeralNoFile => Some(DhtSessionConfig {
                bootstrap_addrs: None,
                port: Some(0),
                persistence: None,
            }),
            DhtMode::Disabled => None,
        }
    };

    let trackers: HashSet<Url> = settings
        .extra_trackers
        .iter()
        .filter_map(|s| Url::parse(s.trim()).ok())
        .collect();

    let ratelimits = compute_limits_config(settings);

    let listen_addr = match bind_ip {
        Some(ip) => SocketAddr::from((ip, listen_port)),
        None => SocketAddr::from(([0, 0, 0, 0], listen_port)),
    };

    #[cfg(not(windows))]
    let bind_device_name = {
        let trimmed = settings.bind_interface.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    };
    #[cfg(windows)]
    let bind_device_name: Option<String> = None;

    let connect = Some(ConnectionOptions {
        proxy_url,
        enable_tcp: true,
        peer_opts: Some(librqbit::PeerConnectionOptions {
            connect_timeout: Some(Duration::from_secs(5)),
            read_write_timeout: Some(Duration::from_secs(120)),
            keep_alive_interval: Some(Duration::from_secs(60)),
            max_request_window: Some(settings.max_request_window.clamp(64, 1024)),
            ..Default::default()
        }),
    });

    let blocklist_url = if settings.ip_blocklist_enabled {
        network_guard::normalize_blocklist_url(&settings.ip_blocklist_url)
    } else {
        None
    };

    let listen = if kill_switch_isolated || proxy_active {
        None
    } else {
        Some(ListenerOptions {
            mode: if settings.enable_utp {
                ListenerMode::TcpAndUtp
            } else {
                ListenerMode::TcpOnly
            },
            listen_addr,
            enable_upnp_port_forwarding: settings.enable_upnp && bind_ip.is_none(),
            ipv4_only: settings.ipv4_only || bind_ip.is_some(),
            ..Default::default()
        })
    };

    SessionOptions {
        fastresume: settings.fastresume,
        persistence: Some(SessionPersistenceConfig::Json {
            folder: Some(storage::app_data_dir().join("session")),
        }),
        dht,
        bind_device_name,
        bind_local_ipv4: bind_ip,
        listen,
        connect,
        blocklist_url,
        disable_local_service_discovery: !settings.enable_lsd || kill_switch_isolated || proxy_active,
        ipv4_only: settings.ipv4_only || bind_ip.is_some(),
        peer_limit: Some(settings.max_peers_per_torrent),
        concurrent_init_limit: Some(8),
        runtime_worker_threads: Some(
            std::thread::available_parallelism()
                .map(|n| n.get().saturating_sub(1).clamp(4, 8))
                .unwrap_or(4),
        ),
        piece_write_cache_bytes: Some(settings.write_cache_mib.clamp(0, 512) * 1024 * 1024),
        encryption_mode: Some(parse_encryption_mode(&settings.encryption_mode)),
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

fn u64_kib_to_nonzero_bps(kib: u64) -> Option<NonZeroU32> {
    if kib == 0 {
        None
    } else {
        let bps = kib.saturating_mul(1024).min(u32::MAX as u64) as u32;
        NonZeroU32::new(bps)
    }
}

fn min_nonzero_limit(a: Option<NonZeroU32>, b: Option<NonZeroU32>) -> Option<NonZeroU32> {
    match (a, b) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (Some(x), None) => Some(x),
        (None, Some(y)) => Some(y),
        (None, None) => None,
    }
}

fn compute_limits_config(settings: &AppSettings) -> LimitsConfig {
    let sched_mode = automation::evaluate_schedule_grid(settings);
    compute_effective_limits_config(settings, false, sched_mode)
}

fn compute_effective_limits_config(
    settings: &AppSettings,
    game_mode_active: bool,
    schedule_mode: &str,
) -> LimitsConfig {
    let use_turbo = schedule_mode == "turbo" && !settings.alt_speed_enabled;
    let use_alt =
        settings.alt_speed_enabled || schedule_mode == "alt" || (!settings.schedule_grid_enabled && is_schedule_active(settings));

    let (base_dl, base_ul) = if use_turbo {
        (None, None)
    } else if use_alt {
        (
            kib_to_nonzero_bps(settings.alt_dl_limit_kib),
            kib_to_nonzero_bps(settings.alt_up_limit_kib),
        )
    } else {
        (
            kib_to_nonzero_bps(settings.dl_limit_kib),
            kib_to_nonzero_bps(settings.up_limit_kib),
        )
    };

    let (download_bps, mut upload_bps) = if game_mode_active
        && settings
            .game_mode_action
            .trim()
            .eq_ignore_ascii_case("limit")
    {
        let gm_dl = u64_kib_to_nonzero_bps(settings.game_mode_dl_limit_kbps);
        let gm_ul = u64_kib_to_nonzero_bps(settings.game_mode_ul_limit_kbps);
        (
            min_nonzero_limit(base_dl, gm_dl),
            min_nonzero_limit(base_ul, gm_ul),
        )
    } else {
        (base_dl, base_ul)
    };

    if settings.disable_upload {
        upload_bps = NonZeroU32::new(1);
    }

    LimitsConfig {
        download_bps,
        upload_bps,
    }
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
    explicit_recheck: bool,
) -> TorrentView {
    build_torrent_view_cached(
        id,
        handle,
        meta,
        api,
        total_uploaded_bytes,
        explicit_recheck,
        None,
    )
}

fn build_torrent_view_cached(
    id: usize,
    handle: &ManagedTorrentHandle,
    meta: &EngineMetaStore,
    api: &Api,
    total_uploaded_bytes: u64,
    explicit_recheck: bool,
    haves_cache: Option<&HavesCountCache>,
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
    let is_initializing = matches!(stats.state, TorrentStatsState::Initializing { .. });
    let is_forced = tmeta.is_some_and(|m| m.force_start);

    // Honest fast-resume display: during Initializing, stats.progress_bytes is checked_bytes,
    // NOT real downloaded bytes! Use persisted last_downloaded_bytes so display never jumps.
    let size_bytes = if stats.total_bytes > 0 {
        stats.total_bytes
    } else {
        tmeta.map(|m| m.last_size_bytes).unwrap_or(0)
    };
    let downloaded_bytes = if is_initializing {
        let saved_dl = tmeta.map(|m| m.last_downloaded_bytes).unwrap_or(0);
        if size_bytes > 0 {
            saved_dl.min(size_bytes)
        } else {
            saved_dl
        }
    } else if size_bytes > 0 {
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

    let checking_progress = match stats.state {
        TorrentStatsState::Initializing { paused } if explicit_recheck || !paused => {
            let pct = if stats.total_bytes > 0 {
                (stats.progress_bytes as f64 / stats.total_bytes as f64).clamp(0.0, 1.0)
            } else {
                0.0
            };
            Some(pct)
        }
        _ => None,
    };

    let state = match stats.state {
        TorrentStatsState::Error => "error",
        TorrentStatsState::Initializing { paused } => {
            if explicit_recheck {
                "checkingDL"
            } else if paused {
                if progress >= 0.9999 {
                    "pausedUP"
                } else {
                    "pausedDL"
                }
            } else {
                "checkingDL"
            }
        }
        TorrentStatsState::Paused => {
            if tmeta.is_some_and(|m| m.paused_by_queue) {
                if stats.finished {
                    "queuedUP"
                } else {
                    "queuedDL"
                }
            } else if stats.finished {
                "pausedUP"
            } else {
                "pausedDL"
            }
        }
        TorrentStatsState::Live => {
            if is_forced {
                if stats.finished {
                    "forcedUP"
                } else {
                    "forcedDL"
                }
            } else if stats.finished {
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

    let remaining_bytes = size_bytes.saturating_sub(downloaded_bytes);
    let active_download_secs = tmeta.map(|m| m.active_download_secs).unwrap_or(0);
    let avg_dl_speed_bps = if active_download_secs > 0 {
        downloaded_bytes / active_download_secs
    } else {
        dl_speed_bps
    };
    let availability = if stats.finished || seeds_connected > 0 {
        1.0
    } else {
        (progress + peers_connected as f64 * 0.1).min(0.99)
    };
    let web_seeds_count = tmeta.map(|m| m.web_seeds.len()).unwrap_or(0);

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
        .unwrap_or((
            tmeta.map(|m| m.last_pieces_count as u32).unwrap_or(0),
            0,
            0,
            0,
        ));

    let only_files = handle.only_files();
    let cached_selected = haves_cache.and_then(|c| {
        c.lock().ok().and_then(|m| {
            m.get(&hash)
                .filter(|(_, only, _, _)| *only == only_files)
                .map(|(_, _, _, sel)| sel.clone())
        })
    });
    let selected_indices = if let Some(cached_sel) = cached_selected {
        cached_sel
    } else {
        let computed = collect_selected_piece_indices(
            handle,
            only_files.as_deref(),
            full_pieces_count as usize,
        );
        if let Some(c) = haves_cache {
            if let Ok(mut m) = c.lock() {
                m.insert(
                    hash.clone(),
                    (u64::MAX, only_files.clone(), 0, computed.clone()),
                );
            }
        }
        computed
    };
    let all_files_selected = selected_indices.is_none()
        && (full_total_bytes == 0 || size_bytes == 0 || size_bytes == full_total_bytes);

    let (pieces_count, pieces_completed) = if is_initializing {
        let count = if let Some(indices) = &selected_indices {
            indices.len() as u32
        } else if full_pieces_count > 0 {
            full_pieces_count
        } else {
            tmeta.map(|m| m.last_pieces_count as u32).unwrap_or(0)
        };
        let done = tmeta
            .map(|m| m.last_pieces_completed as u32)
            .unwrap_or(0)
            .min(count);
        (count, done)
    } else if all_files_selected {
        let count = full_pieces_count;
        let cached_done = haves_cache.and_then(|c| {
            c.lock().ok().and_then(|m| {
                m.get(&hash)
                    .filter(|(p, only, _, _)| *p == stats.progress_bytes && *only == only_files)
                    .map(|(_, _, done, _)| *done)
            })
        });
        let done = if stats.finished && size_bytes > 0 {
            count
        } else if let Some(cached) = cached_done {
            cached.min(count)
        } else if let Ok((bf, total_p)) = api.api_dump_haves(TorrentIdOrHash::Id(id)) {
            let lim = (total_p as usize).min(count as usize);
            let haves = (0..lim)
                .filter(|&i| bf.get(i).map(|b| *b).unwrap_or(false))
                .count() as u32;
            let clamped = haves.min(count);
            if let Some(c) = haves_cache {
                if let Ok(mut m) = c.lock() {
                    m.insert(
                        hash.clone(),
                        (stats.progress_bytes, only_files.clone(), clamped, None),
                    );
                }
            }
            clamped
        } else if size_bytes > 0 && downloaded_bytes >= size_bytes {
            count
        } else if piece_length > 0 {
            ((downloaded_bytes / piece_length) as u32).min(count)
        } else {
            0
        };
        (count, done)
    } else if let Some(ref indices) = selected_indices {
        let count = indices.len() as u32;
        let cached_done = haves_cache.and_then(|c| {
            c.lock().ok().and_then(|m| {
                m.get(&hash)
                    .filter(|(p, only, _, _)| *p == stats.progress_bytes && *only == only_files)
                    .map(|(_, _, done, _)| *done)
            })
        });
        let done = if stats.finished && size_bytes > 0 {
            count
        } else if let Some(cached) = cached_done {
            cached.min(count)
        } else if let Ok((bf, _)) = api.api_dump_haves(TorrentIdOrHash::Id(id)) {
            let haves = indices
                .iter()
                .filter(|&&i| bf.get(i).map(|b| *b).unwrap_or(false))
                .count() as u32;
            let clamped = haves.min(count);
            if let Some(c) = haves_cache {
                if let Ok(mut m) = c.lock() {
                    m.insert(
                        hash.clone(),
                        (
                            stats.progress_bytes,
                            only_files.clone(),
                            clamped,
                            Some(indices.clone()),
                        ),
                    );
                }
            }
            clamped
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
        force_start: is_forced,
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
        checking_progress,
        remaining_bytes,
        avg_dl_speed_bps,
        availability,
        web_seeds_count,
        is_incomplete: !stats.finished && remaining_bytes > 0,
        last_reseed_signal_ts: tmeta.map(|m| m.last_reseed_signal_ts).unwrap_or(0),
        last_reseed_email_ts: tmeta.map(|m| m.last_reseed_email_ts).unwrap_or(0),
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

#[cfg(test)]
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

fn build_exact_piece_states_from_bitfield<F>(
    get_bit: F,
    selected_indices: Option<&[usize]>,
    total_pieces: usize,
    bins: usize,
    active_downloading: bool,
) -> Vec<u8>
where
    F: Fn(usize) -> bool,
{
    let len = selected_indices.map(|s| s.len()).unwrap_or(total_pieces);
    if len == 0 || bins == 0 {
        return Vec::new();
    }
    let bit_at = |pos: usize| -> bool {
        let piece_idx = match selected_indices {
            Some(sel) => sel[pos],
            None => pos,
        };
        get_bit(piece_idx)
    };
    let mut states = if len <= bins {
        let mut expanded = Vec::with_capacity(bins);
        for b in 0..bins {
            let idx = ((b as u128 * len as u128) / bins as u128) as usize;
            expanded.push(if bit_at(idx) { 2 } else { 0 });
        }
        expanded
    } else {
        let mut out = Vec::with_capacity(bins);
        for b in 0..bins {
            let start = b * len / bins;
            let end = ((b + 1) * len / bins).max(start + 1).min(len);
            let mut have_count = 0usize;
            let total = end - start;
            for pos in start..end {
                if bit_at(pos) {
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
    };
    if active_downloading && !states.contains(&1) {
        if let Some(slot) = states.iter_mut().find(|v| **v == 0) {
            *slot = 1;
        }
    }
    states
}

#[cfg(test)]
fn build_exact_piece_states(bits: &[bool], bins: usize, active_downloading: bool) -> Vec<u8> {
    build_exact_piece_states_from_bitfield(
        |i| bits.get(i).copied().unwrap_or(false),
        None,
        bits.len(),
        bins,
        active_downloading,
    )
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
    let (magnet_associated, torrent_associated, long_paths_enabled, firewall_rules_installed) =
        storage::get_cached_os_status();

    SystemMetrics {
        cpu_percent,
        memory_used_bytes: sys.used_memory(),
        memory_total_bytes: sys.total_memory(),
        disk_free_bytes,
        disk_total_bytes,
        process_memory_bytes,
        uptime_secs,
        long_paths_enabled,
        firewall_rules_installed,
        magnet_associated,
        torrent_associated,
    }
}

fn strip_version_prefix(raw: &str) -> String {
    raw.trim().trim_start_matches(['v', 'V']).to_string()
}

#[cfg(target_os = "windows")]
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

fn register_category_if_missing(
    categories: &mut HashMap<String, CategoryInfo>,
    category: &str,
    save_path: &str,
) -> bool {
    let cat = category.trim();
    if cat.is_empty()
        || categories
            .keys()
            .any(|k| k.trim().eq_ignore_ascii_case(cat))
    {
        return false;
    }
    categories.insert(
        cat.to_string(),
        CategoryInfo {
            name: cat.to_string(),
            save_path: save_path.trim().to_string(),
        },
    );
    true
}

fn strip_category_dup_tags(tags: &mut Vec<String>, category: &str) -> bool {
    let cat = category.trim();
    if cat.is_empty() {
        return false;
    }
    let before = tags.len();
    tags.retain(|t| !t.trim().eq_ignore_ascii_case(cat));
    tags.len() != before
}

fn migrate_categories_and_dedup_tags(meta: &mut EngineMetaStore) -> bool {
    let mut changed = false;
    for entry in meta.torrents.values_mut() {
        let cat = entry.category.trim().to_string();
        if cat.is_empty() {
            continue;
        }
        if entry.category != cat {
            entry.category = cat.clone();
            changed = true;
        }
        if register_category_if_missing(&mut meta.categories, &cat, &entry.save_path) {
            changed = true;
        }
        if strip_category_dup_tags(&mut entry.tags, &cat) {
            changed = true;
        }
    }
    changed
}

fn build_union_categories(
    meta_categories: &HashMap<String, CategoryInfo>,
    torrents: &[TorrentView],
) -> Vec<CategoryInfo> {
    let mut cats: Vec<CategoryInfo> = meta_categories.values().cloned().collect();
    let mut seen: HashSet<String> = cats
        .iter()
        .map(|c| c.name.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    for t in torrents {
        let cat = t.category.trim();
        if !cat.is_empty() && seen.insert(cat.to_lowercase()) {
            cats.push(CategoryInfo {
                name: cat.to_string(),
                save_path: t.save_path.clone(),
            });
        }
    }
    cats.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    cats
}

fn normalize_widget_size(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "compact" => "compact",
        "expanded" => "expanded",
        _ => "standard",
    }
}

#[cfg(target_os = "windows")]
fn format_widget_eta(secs: u64) -> String {
    if secs >= 86_400 {
        let d = secs / 86_400;
        let h = (secs % 86_400) / 3_600;
        format!("{d}d {h}h")
    } else if secs >= 3_600 {
        let h = secs / 3_600;
        let m = (secs % 3_600) / 60;
        format!("{h}h {m:02}m")
    } else if secs >= 60 {
        let m = secs / 60;
        let s = secs % 60;
        format!("{m}m {s:02}s")
    } else {
        format!("{secs}s")
    }
}

#[cfg(target_os = "windows")]
fn format_disk_io(read_bps: u64, write_bps: u64) -> String {
    format!("{} / {}", format_speed(read_bps), format_speed(write_bps))
}

struct BencodeTopMeta {
    creation_date: Option<i64>,
    comment: Option<String>,
    created_by: Option<String>,
    web_seeds: Vec<String>,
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
        web_seeds: Vec::new(),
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
            b"url-list" => {
                if bytes.get(pos) == Some(&b'l') {
                    pos += 1;
                    while pos < bytes.len() && bytes[pos] != b'e' {
                        if let Some(val) = read_bencode_bytes(bytes, &mut pos) {
                            let s = String::from_utf8_lossy(val).trim().to_string();
                            if (s.starts_with("http://") || s.starts_with("https://"))
                                && !meta.web_seeds.iter().any(|x| x == &s)
                            {
                                meta.web_seeds.push(s);
                            }
                        } else if skip_bencode_value(bytes, &mut pos, 0).is_none() {
                            break;
                        }
                    }
                    if bytes.get(pos) == Some(&b'e') {
                        pos += 1;
                    }
                } else if let Some(val) = read_bencode_bytes(bytes, &mut pos) {
                    let s = String::from_utf8_lossy(val).trim().to_string();
                    if (s.starts_with("http://") || s.starts_with("https://"))
                        && !meta.web_seeds.iter().any(|x| x == &s)
                    {
                        meta.web_seeds.push(s);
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

fn normalize_stop_condition(raw: Option<&str>) -> Option<&'static str> {
    let s = raw.map(str::trim).unwrap_or("");
    if s.is_empty() {
        return None;
    }
    match s.to_ascii_lowercase().as_str() {
        "none" => Some("none"),
        "metadata" | "metadatareceived" | "metadata_received" => Some("metadata"),
        "added" | "torrentadded" | "torrent_added" => Some("added"),
        "ratio" => Some("ratio"),
        _ => None,
    }
}

fn normalize_content_layout(raw: Option<&str>) -> Option<&'static str> {
    let s = raw.map(str::trim).unwrap_or("");
    if s.is_empty() {
        return None;
    }
    match s.to_ascii_lowercase().as_str() {
        "subfolder" | "createsubfolder" => Some("subfolder"),
        "original" => Some("original"),
        "no_subfolder" | "nosubfolder" => Some("no_subfolder"),
        _ => None,
    }
}

fn normalize_rom_filter_mode(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "1g1r" => "1g1r",
        "1gar" => "1gar",
        _ => "off",
    }
}

fn dedup_trimmed_strings(items: &[String]) -> Vec<String> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut out = Vec::new();
    for item in items {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            continue;
        }
        let key = trimmed.to_lowercase();
        if seen.insert(key) {
            out.push(trimmed.to_string());
        }
    }
    out
}

fn normalize_encryption_mode(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "allow" => "allow",
        "require" => "require",
        "disable" | "disabled" => "disable",
        _ => "prefer",
    }
}

pub(crate) fn parse_encryption_mode(raw: &str) -> EncryptionMode {
    match normalize_encryption_mode(raw) {
        "allow" => EncryptionMode::Allow,
        "require" => EncryptionMode::Require,
        "disable" => EncryptionMode::Disable,
        _ => EncryptionMode::Prefer,
    }
}

pub fn normalize_add_default_settings(settings: &mut AppSettings) {
    settings.encryption_mode = normalize_encryption_mode(&settings.encryption_mode).to_string();
    settings.write_cache_mib = settings.write_cache_mib.clamp(0, 512);
    settings.floating_widget_size =
        normalize_widget_size(&settings.floating_widget_size).to_string();
    settings.default_stop_condition =
        normalize_stop_condition(Some(&settings.default_stop_condition))
            .unwrap_or("none")
            .to_string();
    settings.default_content_layout =
        normalize_content_layout(Some(&settings.default_content_layout))
            .unwrap_or("subfolder")
            .to_string();
    settings.default_rom_filter_mode =
        normalize_rom_filter_mode(&settings.default_rom_filter_mode).to_string();
    let preset = settings.default_rom_region_preset.trim();
    settings.default_rom_region_preset = if preset.is_empty() {
        "ru-eu-us-w-jp".to_string()
    } else {
        preset.to_string()
    };
    settings.default_tags = dedup_trimmed_strings(&settings.default_tags);
    settings.default_rom_1gar_regions = dedup_trimmed_strings(&settings.default_rom_1gar_regions);
}

fn sanitize_custom_paths_map(raw: &HashMap<usize, String>) -> HashMap<usize, String> {
    let mut out = HashMap::new();
    for (&idx, value) in raw {
        if let Some(clean) = flat_storage::sanitize_relative_file_path(value) {
            out.insert(idx, clean.to_string_lossy().replace('\\', "/"));
        }
    }
    out
}

fn extract_custom_paths_from_meta(tm: &TorrentMeta) -> HashMap<usize, String> {
    let mut out = HashMap::new();
    for (k, v) in &tm.renamed_files {
        if let Ok(idx) = k.trim().parse::<usize>() {
            if let Some(clean) = flat_storage::sanitize_relative_file_path(v) {
                out.insert(idx, clean.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    out
}

/// Strips multi-part archive extensions (`.tar.gz`, `.tar.bz2`, `.tar.xz`, `.tar.zst`,
/// `.part01.rar`) or single extensions (`\.[A-Za-z0-9]{1,8}$` containing at least one ASCII
/// letter) when the stem is non-empty. Pure numeric suffixes like `.0`, `.1`, `.262144`
/// are preserved intact.
pub(crate) fn strip_single_file_extension(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let lower = trimmed.to_ascii_lowercase();
    for multi_ext in [".tar.gz", ".tar.bz2", ".tar.xz", ".tar.zst"] {
        if lower.ends_with(multi_ext) {
            let stem_len = trimmed.len() - multi_ext.len();
            let stem = &trimmed[..stem_len];
            if !stem.trim().is_empty() {
                return stem.to_string();
            }
            return trimmed.to_string();
        }
    }
    if lower.ends_with(".rar") {
        let before_rar = &trimmed[..trimmed.len() - 4];
        if let Some((stem, part_seg)) = before_rar.rsplit_once('.') {
            let part_lower = part_seg.to_ascii_lowercase();
            if let Some(digits) = part_lower.strip_prefix("part") {
                if !digits.is_empty()
                    && digits.bytes().all(|b| b.is_ascii_digit())
                    && !stem.trim().is_empty()
                {
                    return stem.to_string();
                }
            }
        }
    }
    if let Some((stem, ext)) = trimmed.rsplit_once('.') {
        if !stem.trim().is_empty()
            && (1..=8).contains(&ext.len())
            && ext.bytes().all(|b| b.is_ascii_alphanumeric())
            && ext.bytes().any(|b| b.is_ascii_alphabetic())
        {
            return stem.to_string();
        }
    }
    trimmed.to_string()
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
    let want_subfolder = match normalize_content_layout(content_layout) {
        Some("subfolder") => true,
        Some("original") => file_count > 1,
        Some("no_subfolder") | None => false,
        Some(_) => false,
    };
    if !want_subfolder {
        return base.to_string_lossy().to_string();
    }
    let folder_source = if file_count == 1 {
        strip_single_file_extension(torrent_name)
    } else {
        torrent_name.to_string()
    };
    let clean_folder = sanitize_subfolder_name(&folder_source);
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

    let is_checking_local = p.materializing && p.source_url.is_none();
    let state = if p.error.is_some() {
        "error"
    } else if p.materializing {
        if p.source_url.is_some() {
            "metaDL"
        } else {
            "checkingDL"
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
        checking_progress: if is_checking_local { Some(0.0) } else { None },
        remaining_bytes: p.total_bytes,
        avg_dl_speed_bps: 0,
        availability: 0.0,
        web_seeds_count: tmeta.map(|m| m.web_seeds.len()).unwrap_or(0),
        is_incomplete: p.total_bytes > 0,
        last_reseed_signal_ts: tmeta.map(|m| m.last_reseed_signal_ts).unwrap_or(0),
        last_reseed_email_ts: tmeta.map(|m| m.last_reseed_email_ts).unwrap_or(0),
    }
}

fn normalize_peer_ip(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => v6
            .to_ipv4_mapped()
            .map(IpAddr::V4)
            .unwrap_or(IpAddr::V6(v6)),
        IpAddr::V4(v4) => IpAddr::V4(v4),
    }
}

fn is_loopback_host(host: Option<&str>) -> bool {
    match host.map(|s| s.trim().trim_matches(['[', ']']).to_ascii_lowercase()) {
        Some(h) if h == "localhost" || h == "127.0.0.1" || h == "::1" => true,
        Some(h) => h.parse::<IpAddr>().map(|ip| ip.is_loopback()).unwrap_or(false),
        None => false,
    }
}

fn resolve_minerva_sync_host(minerva_base_url: &str, lan_ip: Option<String>) -> String {
    let host = Url::parse(minerva_base_url)
        .ok()
        .and_then(|u| u.host_str().map(|s| s.to_string()));
    if is_loopback_host(host.as_deref()) {
        "127.0.0.1".to_string()
    } else {
        lan_ip
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "127.0.0.1".to_string())
    }
}

fn peer_matches_host(ip: IpAddr, configured_host: Option<&str>) -> bool {
    let Some(host) = configured_host.map(|s| s.trim().trim_matches(['[', ']'])) else {
        return false;
    };
    if host.is_empty() {
        return false;
    }
    if is_loopback_host(Some(host)) {
        return ip.is_loopback();
    }
    host.parse::<IpAddr>()
        .map(|h_ip| normalize_peer_ip(h_ip) == normalize_peer_ip(ip))
        .unwrap_or_else(|_| host.eq_ignore_ascii_case(&ip.to_string()))
}

fn peer_matches_configured_or_same_machine(
    ip: IpAddr,
    configured_host: Option<&str>,
    local_lan_ip: Option<&str>,
) -> bool {
    if peer_matches_host(ip, configured_host) {
        return true;
    }
    if configured_host.is_none() || is_loopback_host(configured_host) {
        if ip.is_loopback() {
            return true;
        }
        if let Some(lan) = local_lan_ip {
            if let Ok(lan_addr) = lan.trim().parse::<IpAddr>() {
                if normalize_peer_ip(lan_addr) == normalize_peer_ip(ip) {
                    return true;
                }
            }
        }
    }
    false
}

fn is_transient_minerva_failure(
    error_code: &str,
    status_code: Option<u16>,
    error_msg: Option<&str>,
) -> bool {
    if matches!(error_code, "timeout" | "network_error") {
        return true;
    }
    if let Some(code) = status_code {
        if code >= 500 || code == 429 {
            return true;
        }
    }
    if let Some(msg) = error_msg {
        let lower = msg.to_ascii_lowercase();
        if lower.contains("timeout")
            || lower.contains("timed out")
            || msg.to_lowercase().contains("таймаут")
        {
            return true;
        }
    }
    false
}

fn is_lan_guest_session_status(val: &serde_json::Value) -> bool {
    let connected = val
        .get("connected")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if connected {
        return false;
    }
    let client_type = val
        .get("clientType")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or("");
    client_type.is_empty() || client_type == "qbittorrent"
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
        assert_eq!(strip_version_prefix("V2.0.2"), "2.0.2");
        assert!(crate::updater::is_newer_version("v1.0.1", "1.0.0"));
        assert!(crate::updater::is_newer_version("1.1.0", "1.0.9"));
        assert!(!crate::updater::is_newer_version("v1.0.0", "1.0.0"));
    }

    fn engine_test_lock() -> &'static tokio::sync::Mutex<()> {
        static LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();
        LOCK.get_or_init(|| tokio::sync::Mutex::new(()))
    }

    async fn lock_and_reset_test_session() -> tokio::sync::MutexGuard<'static, ()> {
        let guard = engine_test_lock().lock().await;
        let sess_dir = storage::app_data_dir().join("session");
        let _ = std::fs::remove_dir_all(&sess_dir);
        let _ = std::fs::create_dir_all(&sess_dir);
        guard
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

    #[test]
    fn minerva_helpers_resolve_lan_host_and_guest_status() {
        assert_eq!(
            resolve_minerva_sync_host("http://127.0.0.1:3800", Some("192.168.1.191".to_string())),
            "127.0.0.1"
        );
        assert_eq!(
            resolve_minerva_sync_host("http://localhost:3800", Some("192.168.1.191".to_string())),
            "127.0.0.1"
        );
        assert_eq!(
            resolve_minerva_sync_host("http://192.168.1.50:3800", Some("192.168.1.191".to_string())),
            "192.168.1.191"
        );
        assert!(is_lan_guest_session_status(&serde_json::json!({
            "connected": false,
            "clientType": "qbittorrent"
        })));
        assert!(!is_lan_guest_session_status(&serde_json::json!({
            "connected": false,
            "clientType": "transmission"
        })));
        assert!(is_transient_minerva_failure("timeout", None, None));
        assert!(is_transient_minerva_failure("", Some(503), None));
        assert!(is_transient_minerva_failure("", Some(200), Some("Таймаут ответа торрент-клиента (4с)")));
        assert!(!is_transient_minerva_failure("connection_refused", None, Some("Connection refused")));
    }

    #[tokio::test]
    async fn minerva_inbound_poll_detection_tracks_local_and_lan_peers() {
        struct CleanDir(PathBuf);
        impl Drop for CleanDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let temp_root = std::env::temp_dir().join(format!(
            "storm_minerva_in_{}_{}",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        std::fs::create_dir_all(&temp_root).unwrap();
        let _guard = CleanDir(temp_root.clone());

        let settings = AppSettings {
            download_dir: temp_root.to_string_lossy().to_string(),
            enable_dht: false,
            enable_upnp: false,
            enable_lsd: false,
            listen_port: 0,
            web_enabled: false,
            minerva_url: "http://192.168.1.50:3800".to_string(),
            ..Default::default()
        };
        let _engine_lock = lock_and_reset_test_session().await;
        let engine = TorrentEngine::new(settings, EngineMetaStore::default())
            .await
            .unwrap();

        let lan_mapped: IpAddr = "::ffff:192.168.1.50".parse().unwrap();
        let other_ip: IpAddr = "192.168.1.99".parse().unwrap();
        // Single endpoint from unrelated IP is not enough.
        engine.record_web_api_activity(other_ip, "v2_version", None, None);
        assert!(engine
            .fresh_minerva_inbound_poll(Some("192.168.1.50"), Duration::from_secs(20))
            .is_none());

        // Matching LAN peer hitting both v2_version and v2_torrents counts as active MINERVA poll.
        engine.record_web_api_activity(lan_mapped, "v2_version", None, None);
        engine.record_web_api_activity(lan_mapped, "v2_torrents", None, None);
        assert_eq!(
            engine.fresh_minerva_inbound_poll(Some("192.168.1.50"), Duration::from_secs(20)),
            Some("192.168.1.50".parse().unwrap())
        );

        // Explicit STORM-MINERVA UA also tracks origin activity.
        engine.record_web_api_activity(
            lan_mapped,
            "storm_info",
            Some("http://192.168.1.50:3800"),
            Some("Mozilla/5.0 STORM-MINERVA/1.0"),
        );
        assert!(engine
            .fresh_minerva_inbound_poll(Some("192.168.1.50"), Duration::from_secs(20))
            .is_some());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn minerva_keepalive_hysteresis_and_autosync_guard() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        struct CleanDir(PathBuf);
        impl Drop for CleanDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let temp_root = std::env::temp_dir().join(format!(
            "storm_minerva_mock_{}_{}",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        std::fs::create_dir_all(&temp_root).unwrap();
        let _guard = CleanDir(temp_root.clone());

        let mut bound_listener = None;
        let seed = ((std::process::id() as u16) % 4000)
            .wrapping_add((Utc::now().timestamp_subsec_micros() as u16) % 1000);
        for i in 0..64u16 {
            let port = 43000 + ((seed.wrapping_add(i)) % 6000);
            if let Ok(l) = TcpListener::bind(("127.0.0.1", port)).await {
                bound_listener = Some(l);
                break;
            }
        }
        let listener = match bound_listener {
            Some(l) => l,
            None => TcpListener::bind("127.0.0.1:0").await.unwrap(),
        };
        let addr = listener.local_addr().unwrap();

        let health_mode = Arc::new(AtomicU8::new(0)); // 0=200 ok, 1=503 fail
        let status_hits = Arc::new(AtomicU64::new(0));
        let config_hits = Arc::new(AtomicU64::new(0));
        let hm = Arc::clone(&health_mode);
        let sh = Arc::clone(&status_hits);
        let ch = Arc::clone(&config_hits);

        let srv = tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                let hm = Arc::clone(&hm);
                let sh = Arc::clone(&sh);
                let ch = Arc::clone(&ch);
                tokio::spawn(async move {
                    let mut req_buf = Vec::with_capacity(1024);
                    let mut tmp = [0u8; 1024];
                    loop {
                        match tokio::time::timeout(Duration::from_secs(2), sock.read(&mut tmp)).await
                        {
                            Ok(Ok(0)) => break,
                            Ok(Ok(n)) => {
                                req_buf.extend_from_slice(&tmp[..n]);
                                if req_buf.windows(4).any(|w| w == b"\r\n\r\n")
                                    || req_buf.len() >= 16384
                                {
                                    break;
                                }
                            }
                            _ => break,
                        }
                    }
                    if req_buf.is_empty() {
                        return;
                    }
                    let req = String::from_utf8_lossy(&req_buf);
                    let first_line = req.lines().next().unwrap_or("");
                    let (code, body) = if first_line.starts_with("GET /api/health") {
                        if hm.load(Ordering::SeqCst) == 0 {
                            (
                                "200 OK",
                                r#"{"status":"ok","service":"STORM MINERVA","version":"1.1.33"}"#,
                            )
                        } else {
                            ("503 Service Unavailable", r#"{"error":"busy"}"#)
                        }
                    } else if first_line.starts_with("GET /api/torrent/status") {
                        sh.fetch_add(1, Ordering::SeqCst);
                        (
                            "200 OK",
                            r#"{"connected":true,"clientType":"storm_torrent"}"#,
                        )
                    } else if first_line.starts_with("GET /api/auth-tokens") {
                        ("200 OK", r#"{"csrfToken":"tok"}"#)
                    } else if first_line.starts_with("POST /api/config") {
                        ch.fetch_add(1, Ordering::SeqCst);
                        ("200 OK", r#"{"ok":true}"#)
                    } else {
                        ("404 Not Found", r#"{}"#)
                    };
                    let resp = format!(
                        "HTTP/1.1 {code}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                    let _ = sock.flush().await;
                    let _ = sock.shutdown().await;
                    let mut drain = [0u8; 64];
                    let _ = tokio::time::timeout(Duration::from_millis(100), sock.read(&mut drain))
                        .await;
                });
            }
        });

        let settings = AppSettings {
            download_dir: temp_root.to_string_lossy().to_string(),
            enable_dht: false,
            enable_upnp: false,
            enable_lsd: false,
            listen_port: 0,
            web_enabled: false,
            minerva_url: format!("http://{addr}"),
            minerva_auto_sync: true,
            ..Default::default()
        };
        let _engine_lock = lock_and_reset_test_session().await;
        let engine = TorrentEngine::new(settings, EngineMetaStore::default())
            .await
            .unwrap();

        // 1. First background check calls /api/torrent/status and connects.
        let s1 = engine.check_minerva_status_inner(false).await;
        assert!(s1.connected, "s1 must connect: {s1:?}");
        assert_eq!(status_hits.load(Ordering::SeqCst), 1);

        // 2. With fresh inbound /api/v2/ polling, background keepalive skips /api/torrent/status!
        let lo: IpAddr = "127.0.0.1".parse().unwrap();
        engine.record_web_api_activity(lo, "v2_version", None, None);
        engine.record_web_api_activity(lo, "v2_torrents", None, None);
        let s2 = engine.check_minerva_status_inner(false).await;
        assert!(s2.connected, "s2 must connect: {s2:?}");
        assert_eq!(status_hits.load(Ordering::SeqCst), 1);

        // 3. Auto-sync must skip POST /api/config while inbound poll is active.
        let _ = engine.check_and_auto_sync_minerva().await;
        assert_eq!(config_hits.load(Ordering::SeqCst), 0);

        // 4. Two transient 503 blips hold connected=true; third drops to false.
        health_mode.store(1, Ordering::SeqCst);
        let h1 = engine.check_minerva_status_inner(false).await;
        assert!(h1.connected, "blip 1 must hold connected");
        let h2 = engine.check_minerva_status_inner(false).await;
        assert!(h2.connected, "blip 2 must hold connected");
        let h3 = engine.check_minerva_status_inner(false).await;
        assert!(!h3.connected, "blip 3 must drop connected");
        assert_eq!(h3.error_code, "http_error");

        // 5. Manual check fails immediately without masking.
        health_mode.store(0, Ordering::SeqCst);
        let rec = engine.check_minerva_status_inner(true).await;
        assert!(rec.connected, "rec must connect: {rec:?}");
        health_mode.store(1, Ordering::SeqCst);
        let man_fail = engine.check_minerva_status_inner(true).await;
        assert!(!man_fail.connected);

        srv.abort();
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
        let _engine_lock = lock_and_reset_test_session().await;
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
        assert!(!is_local_or_lan_url("http://172.32.0.2:3800"));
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

    #[test]
    fn bencode_top_level_parses_url_list_single_and_list() {
        let mut single = Vec::new();
        single.push(b'd');
        single.extend_from_slice(&bencode_str(b"url-list"));
        single.extend_from_slice(&bencode_str(b"https://cdn.example.org/files/"));
        single.push(b'e');
        let parsed_single = parse_bencode_top_level(&single);
        assert_eq!(
            parsed_single.web_seeds,
            vec!["https://cdn.example.org/files/".to_string()]
        );

        let mut list = Vec::new();
        list.push(b'd');
        list.extend_from_slice(&bencode_str(b"url-list"));
        list.push(b'l');
        list.extend_from_slice(&bencode_str(b"https://mirror1.example.org/a/"));
        list.extend_from_slice(&bencode_str(b"http://mirror2.example.org/b/"));
        list.extend_from_slice(&bencode_str(b"ftp://ignored.example.org/"));
        list.push(b'e');
        list.push(b'e');
        let parsed_list = parse_bencode_top_level(&list);
        assert_eq!(
            parsed_list.web_seeds,
            vec![
                "https://mirror1.example.org/a/".to_string(),
                "http://mirror2.example.org/b/".to_string()
            ]
        );
    }

    #[test]
    fn compute_effective_limits_respects_game_mode_and_schedule_grid() {
        let mut s = AppSettings::default();
        s.dl_limit_kib = 2000;
        s.up_limit_kib = 500;
        s.alt_dl_limit_kib = 800;
        s.alt_up_limit_kib = 200;
        s.game_mode_action = "limit".to_string();
        s.game_mode_dl_limit_kbps = 512;
        s.game_mode_ul_limit_kbps = 128;

        let normal = compute_effective_limits_config(&s, false, "normal");
        assert_eq!(normal.download_bps.map(|n| n.get()), Some(2000 * 1024));
        assert_eq!(normal.upload_bps.map(|n| n.get()), Some(500 * 1024));

        let turbo = compute_effective_limits_config(&s, false, "turbo");
        assert_eq!(turbo.download_bps, None);
        assert_eq!(turbo.upload_bps, None);

        let alt = compute_effective_limits_config(&s, false, "alt");
        assert_eq!(alt.download_bps.map(|n| n.get()), Some(800 * 1024));
        assert_eq!(alt.upload_bps.map(|n| n.get()), Some(200 * 1024));

        let gm = compute_effective_limits_config(&s, true, "normal");
        assert_eq!(gm.download_bps.map(|n| n.get()), Some(512 * 1024));
        assert_eq!(gm.upload_bps.map(|n| n.get()), Some(128 * 1024));

        s.disable_upload = true;
        let no_up = compute_effective_limits_config(&s, false, "turbo");
        assert_eq!(no_up.upload_bps.map(|n| n.get()), Some(1));
    }

    #[test]
    fn sanitize_relative_path_rejects_traversal() {
        assert_eq!(
            sanitize_relative_path("folder\\sub/file.bin").unwrap(),
            "folder/sub/file.bin"
        );
        assert!(sanitize_relative_path("../escape.txt").is_err());
        assert!(sanitize_relative_path("C:/Windows/win.ini").is_err());
        assert!(sanitize_relative_path("").is_err());
    }

    #[test]
    fn build_session_options_wires_proxy_and_blocklist() {
        let mut s = AppSettings::default();
        s.proxy_enabled = true;
        s.proxy_type = "socks5".to_string();
        s.proxy_host = "127.0.0.1".to_string();
        s.proxy_port = 1080;
        s.proxy_username = "user".to_string();
        s.proxy_password_enc = "pass".to_string();
        s.ip_blocklist_enabled = true;
        s.ip_blocklist_url = "https://example.org/blocklist.p2p".to_string();

        let opts = build_session_options(&s, 51413, DhtMode::PersistentPortZero);
        assert_eq!(
            opts.connect.as_ref().and_then(|c| c.proxy_url.as_deref()),
            Some("socks5h://user:pass@127.0.0.1:1080")
        );
        assert_eq!(
            opts.blocklist_url.as_deref(),
            Some("https://example.org/blocklist.p2p")
        );
        // When SOCKS5 proxy is active, non-proxied UDP leak transports (DHT, LSD, listener/uTP/UPnP) stay disabled.
        assert!(opts.dht.is_none());
        assert!(opts.disable_local_service_discovery);
        assert!(opts.listen.is_none());
        // Corrupt ciphertext must never be passed raw into proxy_url.
        assert_eq!(resolve_plaintext_proxy_password("dpapi:corrupt_blob"), "");
        assert_eq!(resolve_plaintext_proxy_password("v1:corrupt_blob"), "");
        assert_eq!(resolve_plaintext_proxy_password("plain_pass"), "plain_pass");
    }

    #[test]
    fn build_session_options_sets_dht_port_zero_and_respects_dht_modes() {
        let mut s = AppSettings::default();
        s.enable_dht = true;

        let persistent = build_session_options(&s, 51413, DhtMode::PersistentPortZero);
        let dht_p = persistent.dht.as_ref().expect("persistent DHT enabled");
        assert_eq!(dht_p.port, Some(0));
        assert!(dht_p.persistence.is_some());

        let ephemeral = build_session_options(&s, 0, DhtMode::EphemeralNoFile);
        let dht_e = ephemeral.dht.as_ref().expect("ephemeral DHT enabled");
        assert_eq!(dht_e.port, Some(0));
        assert!(dht_e.persistence.is_none());

        let disabled = build_session_options(&s, 0, DhtMode::Disabled);
        assert!(disabled.dht.is_none());
    }

    #[test]
    fn build_session_options_applies_v231_timeouts_cache_workers_and_encryption() {
        let s = AppSettings::default();
        assert_eq!(s.write_cache_mib, 64);
        assert_eq!(s.encryption_mode, "prefer");

        let opts = build_session_options(&s, 51413, DhtMode::Disabled);
        let peer_opts = opts
            .connect
            .as_ref()
            .and_then(|c| c.peer_opts)
            .expect("peer_opts present");
        assert_eq!(peer_opts.connect_timeout, Some(Duration::from_secs(5)));
        assert_eq!(
            peer_opts.read_write_timeout,
            Some(Duration::from_secs(120))
        );
        assert_eq!(
            peer_opts.keep_alive_interval,
            Some(Duration::from_secs(60))
        );
        assert_eq!(
            opts.runtime_worker_threads,
            Some(
                std::thread::available_parallelism()
                    .map(|n| n.get().saturating_sub(1).clamp(4, 8))
                    .unwrap_or(4)
            )
        );
        assert_eq!(opts.piece_write_cache_bytes, Some(64 * 1024 * 1024));
        assert_eq!(opts.encryption_mode, Some(EncryptionMode::Prefer));

        assert_eq!(parse_encryption_mode("allow"), EncryptionMode::Allow);
        assert_eq!(parse_encryption_mode(" REQUIRE "), EncryptionMode::Require);
        assert_eq!(parse_encryption_mode("disable"), EncryptionMode::Disable);
        assert_eq!(parse_encryption_mode("unknown"), EncryptionMode::Prefer);
    }

    #[test]
    fn sanitize_dht_config_port_quarantines_corrupt_file_and_returns_zero() {
        struct CleanDir(PathBuf);
        impl Drop for CleanDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let unique = format!(
            "storm_dht_health_{}_{}",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        );
        let root = std::env::temp_dir().join(unique);
        std::fs::create_dir_all(&root).unwrap();
        let _cleanup = CleanDir(root.clone());

        let dht_path = root.join("dht.json");
        std::fs::write(&dht_path, b"").unwrap();
        assert_eq!(sanitize_dht_config_port(&dht_path, false), Some(0));
        assert!(!dht_path.exists());
        let quarantined = std::fs::read_dir(&root)
            .unwrap()
            .filter_map(|e| e.ok())
            .any(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                name.starts_with("dht.corrupt.") && name.ends_with(".json")
            });
        assert!(quarantined, "empty dht.json should be quarantined");

        // Valid JSON dht.json is preserved and still returns port Some(0)
        std::fs::write(&dht_path, br#"{"addr":"[::]:61734","table":{}}"#).unwrap();
        assert_eq!(sanitize_dht_config_port(&dht_path, false), Some(0));
        assert!(dht_path.exists());
    }

    #[test]
    fn ensure_healthy_session_json_valid_creates_backup_and_corrupt_restores() {
        struct CleanDir(PathBuf);
        impl Drop for CleanDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let unique = format!(
            "storm_session_health_{}_{}",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        );
        let root = std::env::temp_dir().join(unique);
        std::fs::create_dir_all(&root).unwrap();
        let _cleanup = CleanDir(root.clone());

        let session_path = root.join("session.json");
        let bak_path = root.join("session.json.bak");
        let good_payload = r#"{"torrents":{"0":{"info_hash":"abcd"}}}"#;

        // 1. Valid session.json creates session.json.bak with no warning
        std::fs::write(&session_path, good_payload).unwrap();
        let warn = ensure_healthy_session_json(&root);
        assert!(warn.is_none());
        assert!(bak_path.exists());
        assert_eq!(std::fs::read_to_string(&bak_path).unwrap(), good_payload);

        // 2. Truncated/corrupt session.json is quarantined and restored from session.json.bak
        std::fs::write(&session_path, r#"{"torrents":{"0":{"info_ha"#).unwrap();
        let warn = ensure_healthy_session_json(&root);
        assert!(warn.is_some());
        assert!(warn.unwrap().contains("restored from session.json.bak"));
        assert_eq!(
            std::fs::read_to_string(&session_path).unwrap(),
            good_payload
        );
        let quarantined = std::fs::read_dir(&root)
            .unwrap()
            .filter_map(|e| e.ok())
            .any(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                name.starts_with("session.corrupt.") && name.ends_with(".json")
            });
        assert!(quarantined, "corrupt session.json must be quarantined");
    }

    #[test]
    fn ensure_healthy_session_json_corrupt_without_backup_leaves_no_broken_file() {
        struct CleanDir(PathBuf);
        impl Drop for CleanDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let unique = format!(
            "storm_session_nobak_{}_{}",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        );
        let root = std::env::temp_dir().join(unique);
        std::fs::create_dir_all(&root).unwrap();
        let _cleanup = CleanDir(root.clone());

        let session_path = root.join("session.json");
        std::fs::write(&session_path, "   \n  ").unwrap();
        let warn = ensure_healthy_session_json(&root);
        assert!(warn.is_some());
        assert!(!session_path.exists());
        let quarantined = std::fs::read_dir(&root)
            .unwrap()
            .filter_map(|e| e.ok())
            .any(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                name.starts_with("session.corrupt.") && name.ends_with(".json")
            });
        assert!(quarantined, "whitespace session.json must be quarantined");
    }

    #[test]
    fn resolve_boot_download_dir_falls_back_on_missing_drive() {
        // Pick a drive letter not currently mounted on this Windows host
        let unmounted = [
            'Q', 'X', 'Y', 'Z', 'W', 'V', 'U', 'T', 'S', 'R', 'P', 'O', 'N', 'M', 'K', 'J',
        ]
        .into_iter()
        .find(|d| !Path::new(&format!("{d}:\\")).exists())
        .expect("at least one drive letter should be unmounted");

        let missing = format!("{unmounted}:\\STORM_OFFLINE_NAS\\Downloads");
        let (resolved, warn) = resolve_boot_download_dir(&missing);
        assert!(warn.is_some(), "missing drive must produce fallback warning");
        assert_ne!(resolved, PathBuf::from(&missing));
        assert!(resolved.is_dir(), "fallback directory must exist and be accessible");
    }

    #[tokio::test]
    async fn pending_torrent_trackers_web_seeds_rename_and_force_start_crud() {
        struct CleanDir(PathBuf);
        impl Drop for CleanDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }

        let unique = format!(
            "storm_v2_crud_{}_{}",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        );
        let root = std::env::temp_dir().join(unique);
        let dl_dir = root.join("dl");
        std::fs::create_dir_all(&dl_dir).unwrap();
        let _cleanup = CleanDir(root);

        let settings = AppSettings {
            download_dir: dl_dir.to_string_lossy().to_string(),
            listen_port: 0,
            enable_dht: false,
            enable_lsd: false,
            enable_upnp: false,
            auto_boost_trackers: false,
            extra_trackers: Vec::new(),
            ..Default::default()
        };
        let _engine_lock = lock_and_reset_test_session().await;
        let engine = TorrentEngine::new(settings, EngineMetaStore::default())
            .await
            .unwrap();

        let raw = build_synthetic_multifile_torrent(
            "CrudSet",
            4,
            Some("v2 test"),
            Some("STORM"),
            Some(1_735_000_000),
        );
        let req = AddTorrentRequest {
            save_path: Some(dl_dir.to_string_lossy().to_string()),
            paused: true,
            web_seeds: vec!["https://seed1.example.org/files/".to_string()],
            ..Default::default()
        };
        let hash = engine.add_torrent_bytes(raw, req).await.unwrap();

        // Tracker edit & remove
        engine.add_trackers(&hash, &["udp://a.example.org:1337".to_string()]);
        engine
            .edit_tracker(
                &hash,
                "udp://a.example.org:1337",
                "udp://b.example.org:1337",
            )
            .unwrap();
        let d1 = engine.get_torrent_detail(&hash).unwrap();
        assert!(d1.trackers.iter().any(|t| t.url == "udp://b.example.org:1337"));
        assert!(!d1.trackers.iter().any(|t| t.url == "udp://a.example.org:1337"));

        engine
            .remove_tracker(&hash, "udp://b.example.org:1337")
            .unwrap();
        let d2 = engine.get_torrent_detail(&hash).unwrap();
        assert!(!d2.trackers.iter().any(|t| t.url == "udp://b.example.org:1337"));

        // Web Seeds CRUD
        engine
            .add_web_seed(&hash, "https://seed2.example.org/files/")
            .unwrap();
        let d3 = engine.get_torrent_detail(&hash).unwrap();
        assert_eq!(d3.web_seeds.len(), 2);
        assert_eq!(d3.torrent.web_seeds_count, 2);
        engine
            .remove_web_seed(&hash, "https://seed1.example.org/files/")
            .unwrap();
        let d4 = engine.get_torrent_detail(&hash).unwrap();
        assert_eq!(d4.web_seeds.len(), 1);
        assert_eq!(d4.web_seeds[0].url, "https://seed2.example.org/files/");

        // File rename by index
        engine
            .rename_file_by_index(&hash, 0, "renamed_dir/custom_rom.bin")
            .unwrap();
        let d5 = engine.get_torrent_detail(&hash).unwrap();
        assert_eq!(d5.files[0].relative_path, "renamed_dir/custom_rom.bin");
        assert_eq!(d5.files[0].name, "custom_rom.bin");

        // Force start sets flag and clears paused_by_queue
        engine.set_force_start(&[hash.clone()], true).await;
        let meta_forced = engine
            .meta
            .read()
            .unwrap()
            .torrents
            .get(&hash)
            .unwrap()
            .force_start;
        assert!(meta_forced);

        engine.delete(&[hash], false).await.unwrap();
    }

    #[tokio::test]
    async fn flat_storage_verifies_existing_files_directly_without_nested_subdirs() {
        let base_tmp = std::env::temp_dir().join(format!(
            "storm_flat_e2e_{}_{}",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let src_root = base_tmp.join("Minerva_Myrient");
        let nested_dir = src_root
            .join("No-Intro")
            .join("Sega - Mega Drive - Genesis");
        std::fs::create_dir_all(&nested_dir).unwrap();
        let data0 = vec![0x42u8; 32 * 1024];
        let data1 = vec![0x99u8; 32 * 1024];
        std::fs::write(nested_dir.join("10 Super Jogos (Brazil) (En).zip"), &data0).unwrap();
        std::fs::write(
            nested_dir.join("16t (Japan) (Game no Kanzume Vol. 2).zip"),
            &data1,
        )
        .unwrap();

        let spawner = librqbit::spawn_utils::BlockingSpawner::new(1);
        let created = librqbit::create_torrent(
            &src_root,
            librqbit::CreateTorrentOptions {
                name: Some("Minerva_Myrient"),
                piece_length: Some(16 * 1024),
                ..Default::default()
            },
            &spawner,
        )
        .await
        .unwrap();
        let torrent_bytes = created.as_bytes().unwrap().to_vec();

        // Target flat destination matching Q:\CONSOLES\Sega Genesis\DOWNLOADS\No-Intro
        let target_dir = base_tmp.join("DOWNLOADS").join("No-Intro");
        std::fs::create_dir_all(&target_dir).unwrap();
        std::fs::write(target_dir.join("10 Super Jogos (Brazil) (En).zip"), &data0).unwrap();

        let settings = AppSettings {
            download_dir: target_dir.to_string_lossy().to_string(),
            listen_port: 0,
            enable_dht: false,
            enable_lsd: false,
            enable_upnp: false,
            auto_boost_trackers: false,
            extra_trackers: Vec::new(),
            ..Default::default()
        };
        let _engine_lock = lock_and_reset_test_session().await;
        let engine = TorrentEngine::new(settings, EngineMetaStore::default())
            .await
            .unwrap();

        let req = AddTorrentRequest {
            save_path: Some(target_dir.to_string_lossy().to_string()),
            paused: false,
            only_files: Some(vec![0]),
            content_layout: Some("NoSubfolder".to_string()),
            flatten_files: true,
            ..Default::default()
        };
        let hash = engine
            .add_torrent_bytes(torrent_bytes, req)
            .await
            .unwrap();

        // Wait for background materialization + initial hash-check
        let mut verified = false;
        for _ in 0..80 {
            if let Some((_, handle)) = engine.find_handle(&hash) {
                let st = handle.stats();
                if st.progress_bytes >= data0.len() as u64 && st.finished {
                    verified = true;
                    break;
                }
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        assert!(
            verified,
            "Flat storage must verify existing file directly inside target_dir without nested subdirs"
        );
        assert!(
            !target_dir.join("No-Intro").exists(),
            "Must NOT create duplicate No-Intro/Sega - Mega Drive - Genesis directory"
        );
        assert!(
            !target_dir
                .join("16t (Japan) (Game no Kanzume Vol. 2).zip")
                .exists(),
            "Unselected file must NOT be created as 0-byte garbage on disk"
        );
        let detail = engine.get_torrent_detail(&hash).unwrap();
        assert_eq!(
            detail.files[0].relative_path,
            "10 Super Jogos (Brazil) (En).zip"
        );

        engine.delete(&[hash], false).await.unwrap();
        let _ = std::fs::remove_dir_all(&base_tmp);
    }

    #[test]
    fn migrate_categories_and_dedup_tags_registers_missing_and_strips_dups() {
        let mut meta = EngineMetaStore::default();
        meta.torrents.insert(
            "abc".to_string(),
            TorrentMeta {
                hash: "abc".to_string(),
                category: "Games".to_string(),
                save_path: "D:\\Games".to_string(),
                tags: vec!["games".to_string(), "favorite".to_string(), "GAMES".to_string()],
                ..Default::default()
            },
        );
        meta.torrents.insert(
            "def".to_string(),
            TorrentMeta {
                hash: "def".to_string(),
                category: "Linux".to_string(),
                save_path: "D:\\Linux".to_string(),
                tags: vec!["iso".to_string(), "Linux".to_string()],
                ..Default::default()
            },
        );

        assert!(migrate_categories_and_dedup_tags(&mut meta));
        assert!(meta.categories.contains_key("Games"));
        assert_eq!(meta.categories["Games"].save_path, "D:\\Games");
        assert!(meta.categories.contains_key("Linux"));
        assert_eq!(meta.torrents["abc"].tags, vec!["favorite".to_string()]);
        assert_eq!(meta.torrents["def"].tags, vec!["iso".to_string()]);
        assert!(!migrate_categories_and_dedup_tags(&mut meta));
    }

    #[test]
    fn union_categories_includes_torrent_categories_when_meta_empty() {
        let meta_cats = HashMap::new();
        let torrents = vec![
            TorrentView {
                hash: "1".to_string(),
                category: "Movies".to_string(),
                save_path: "E:\\Movies".to_string(),
                ..Default::default()
            },
            TorrentView {
                hash: "2".to_string(),
                category: "movies".to_string(),
                save_path: "E:\\Movies2".to_string(),
                ..Default::default()
            },
            TorrentView {
                hash: "3".to_string(),
                category: "Audio".to_string(),
                save_path: "E:\\Audio".to_string(),
                ..Default::default()
            },
        ];
        let merged = build_union_categories(&meta_cats, &torrents);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].name, "Audio");
        assert_eq!(merged[1].name, "Movies");
    }

    #[test]
    fn engine_inspect_create_source_rss_recommendations_and_widget_helpers() {
        let recs = TorrentEngine::rss_recommendations();
        assert!(recs.len() >= 8);
        assert_eq!(normalize_widget_size("compact"), "compact");
        assert_eq!(normalize_widget_size("EXPANDED"), "expanded");
        assert_eq!(normalize_widget_size("unknown"), "standard");
        assert_eq!(format_widget_eta(42), "42s");
        assert_eq!(format_widget_eta(125), "2m 05s");
        assert_eq!(format_widget_eta(3725), "1h 02m");
        assert_eq!(format_widget_eta(90061), "1d 1h");
        assert_eq!(format_disk_io(0, 1024), "0 B/s / 1 KiB/s");

        let tmp = std::env::temp_dir().join(format!(
            "storm_eng_inspect_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let file = tmp.join("demo.bin");
        std::fs::write(&file, vec![7u8; 32_768]).unwrap();
        let info = TorrentEngine::inspect_create_source(&file).expect("inspect source");
        assert_eq!(info.total_bytes, 32_768);
        assert_eq!(info.files_count, 1);
        assert!(info.default_output_path.ends_with("demo.bin.torrent"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn strip_single_file_extension_handles_single_multipart_and_numeric() {
        assert_eq!(
            strip_single_file_extension("Persona 3 Reload [040091c0232ee000][v262144].nup"),
            "Persona 3 Reload [040091c0232ee000][v262144]"
        );
        assert_eq!(strip_single_file_extension("Game v1.0.2"), "Game v1.0.2");
        assert_eq!(strip_single_file_extension("Archive.tar.gz"), "Archive");
        assert_eq!(strip_single_file_extension("Archive.tar.bz2"), "Archive");
        assert_eq!(strip_single_file_extension("Archive.tar.xz"), "Archive");
        assert_eq!(strip_single_file_extension("Archive.tar.zst"), "Archive");
        assert_eq!(strip_single_file_extension("Backup.part01.rar"), "Backup");
        assert_eq!(strip_single_file_extension("Split.0"), "Split.0");
        assert_eq!(strip_single_file_extension("Split.262144"), "Split.262144");
        assert_eq!(strip_single_file_extension(".nup"), ".nup");
        assert_eq!(strip_single_file_extension("Game.7z"), "Game");
    }

    #[test]
    fn resolve_effective_output_folder_strips_single_file_ext_and_honors_aliases() {
        let p_nup = resolve_effective_output_folder(
            r"D:\Downloads",
            None,
            Some("subfolder"),
            "Persona 3 Reload [040091c0232ee000][v262144].nup",
            1,
        );
        assert_eq!(
            p_nup,
            r"D:\Downloads\Persona 3 Reload [040091c0232ee000][v262144]"
        );

        let p_create = resolve_effective_output_folder(
            r"D:\Downloads",
            None,
            Some("CreateSubfolder"),
            "Archive.tar.gz",
            1,
        );
        assert_eq!(p_create, r"D:\Downloads\Archive");

        let p_multi_keep = resolve_effective_output_folder(
            r"D:\Downloads",
            None,
            Some("subfolder"),
            "Pack.v1.rom",
            3,
        );
        assert_eq!(p_multi_keep, r"D:\Downloads\Pack.v1.rom");

        let p_no_sub = resolve_effective_output_folder(
            r"D:\Downloads",
            None,
            Some("no_subfolder"),
            "Pack.nup",
            1,
        );
        assert_eq!(p_no_sub, r"D:\Downloads");

        let p_orig = resolve_effective_output_folder(
            r"D:\Downloads",
            None,
            Some("original"),
            "Single.nup",
            1,
        );
        assert_eq!(p_orig, r"D:\Downloads");
    }

    #[tokio::test]
    async fn add_torrent_bytes_honors_default_stop_condition_and_custom_renamed_folder() {
        struct CleanDir(PathBuf);
        impl Drop for CleanDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let base_tmp = std::env::temp_dir().join(format!(
            "storm_custom_folder_e2e_{}_{}",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let src_root = base_tmp.join("src");
        let target_dir = base_tmp.join("dl");
        std::fs::create_dir_all(&src_root).unwrap();
        std::fs::create_dir_all(&target_dir).unwrap();
        let _guard = CleanDir(base_tmp.clone());

        let payload = vec![0x5Au8; 32 * 1024];
        std::fs::write(src_root.join("original.bin"), &payload).unwrap();

        let spawner = librqbit::spawn_utils::BlockingSpawner::new(1);
        let created = librqbit::create_torrent(
            &src_root,
            librqbit::CreateTorrentOptions {
                name: Some("original.bin"),
                piece_length: Some(16 * 1024),
                ..Default::default()
            },
            &spawner,
        )
        .await
        .unwrap();
        let torrent_bytes = created.as_bytes().unwrap().to_vec();

        // Pre-place file in custom user-defined folder & filename to verify custom_paths routing
        let custom_rel = "Custom Folder/Renamed Sub/my_game.nup";
        let custom_disk_path = target_dir
            .join("Custom Folder")
            .join("Renamed Sub")
            .join("my_game.nup");
        std::fs::create_dir_all(custom_disk_path.parent().unwrap()).unwrap();
        std::fs::write(&custom_disk_path, &payload).unwrap();

        // Test 1: default_stop_condition="added" & default_content_layout="no_subfolder"
        let settings_paused = AppSettings {
            download_dir: target_dir.to_string_lossy().to_string(),
            listen_port: 0,
            enable_dht: false,
            enable_lsd: false,
            enable_upnp: false,
            auto_boost_trackers: false,
            extra_trackers: Vec::new(),
            default_stop_condition: "added".to_string(),
            default_content_layout: "no_subfolder".to_string(),
            ..Default::default()
        };
        let _engine_lock = lock_and_reset_test_session().await;
        let eng_paused = TorrentEngine::new(settings_paused, EngineMetaStore::default())
            .await
            .unwrap();
        let mut renamed = HashMap::new();
        renamed.insert(0usize, custom_rel.to_string());
        let h_paused = eng_paused
            .add_torrent_bytes(
                torrent_bytes.clone(),
                AddTorrentRequest {
                    save_path: Some(target_dir.to_string_lossy().to_string()),
                    renamed_files: renamed.clone(),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let list_p = eng_paused.get_torrents_view();
        assert_eq!(list_p[0].state, "pausedDL");
        let meta_p = eng_paused
            .meta
            .read()
            .unwrap()
            .torrents
            .get(&h_paused)
            .cloned()
            .unwrap();
        assert_eq!(meta_p.content_layout.as_deref(), Some("no_subfolder"));
        assert_eq!(meta_p.stop_condition.as_deref(), Some("added"));
        assert_eq!(
            meta_p.renamed_files.get("0").map(String::as_str),
            Some(custom_rel)
        );
        eng_paused.delete(&[h_paused], false).await.unwrap();

        // Test 2: default_stop_condition="metadata" pauses .torrent bytes immediately too
        let settings_meta = AppSettings {
            download_dir: target_dir.to_string_lossy().to_string(),
            listen_port: 0,
            enable_dht: false,
            enable_lsd: false,
            enable_upnp: false,
            auto_boost_trackers: false,
            extra_trackers: Vec::new(),
            default_stop_condition: "metadata".to_string(),
            default_content_layout: "no_subfolder".to_string(),
            ..Default::default()
        };
        let eng_meta = TorrentEngine::new(settings_meta, EngineMetaStore::default())
            .await
            .unwrap();
        let h_meta = eng_meta
            .add_torrent_bytes(
                torrent_bytes.clone(),
                AddTorrentRequest {
                    save_path: Some(target_dir.to_string_lossy().to_string()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(eng_meta.get_torrents_view()[0].state, "pausedDL");
        eng_meta.delete(&[h_meta], false).await.unwrap();

        // Test 3: active torrent with renamed_files verifies directly from custom folder on disk
        let settings_live = AppSettings {
            download_dir: target_dir.to_string_lossy().to_string(),
            listen_port: 0,
            enable_dht: false,
            enable_lsd: false,
            enable_upnp: false,
            auto_boost_trackers: false,
            extra_trackers: Vec::new(),
            default_stop_condition: "none".to_string(),
            default_content_layout: "no_subfolder".to_string(),
            ..Default::default()
        };
        let eng_live = TorrentEngine::new(settings_live, EngineMetaStore::default())
            .await
            .unwrap();
        let h_live = eng_live
            .add_torrent_bytes(
                torrent_bytes,
                AddTorrentRequest {
                    save_path: Some(target_dir.to_string_lossy().to_string()),
                    renamed_files: renamed,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let mut verified = false;
        for _ in 0..80 {
            if let Some((_, handle)) = eng_live.find_handle(&h_live) {
                let st = handle.stats();
                if st.progress_bytes >= payload.len() as u64 && st.finished {
                    verified = true;
                    break;
                }
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        assert!(
            verified,
            "Custom renamed_files folder must verify directly from disk"
        );
        assert!(!target_dir.join("original.bin").exists());
        let detail = eng_live.get_torrent_detail(&h_live).unwrap();
        assert_eq!(detail.files[0].relative_path, custom_rel);
        eng_live.delete(&[h_live], false).await.unwrap();
    }

    #[tokio::test]
    async fn fastresume_restart_trusts_bitv_without_disk_hash() {
        struct CleanDir(PathBuf);
        impl Drop for CleanDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let base_tmp = std::env::temp_dir().join(format!(
            "storm_fastresume_instant_{}_{}",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let src_root = base_tmp.join("src");
        let target_dir = base_tmp.join("dl");
        let session_dir = base_tmp.join("session");
        std::fs::create_dir_all(&src_root).unwrap();
        std::fs::create_dir_all(&target_dir).unwrap();
        std::fs::create_dir_all(&session_dir).unwrap();
        let _guard = CleanDir(base_tmp.clone());

        let payload = vec![0x3Cu8; 32 * 1024];
        std::fs::write(src_root.join("fast.bin"), &payload).unwrap();
        std::fs::write(target_dir.join("fast.bin"), &payload).unwrap();

        let spawner = librqbit::spawn_utils::BlockingSpawner::new(1);
        let created = librqbit::create_torrent(
            &src_root,
            librqbit::CreateTorrentOptions {
                name: Some("fast.bin"),
                piece_length: Some(16 * 1024),
                ..Default::default()
            },
            &spawner,
        )
        .await
        .unwrap();
        let torrent_bytes = created.as_bytes().unwrap().to_vec();

        let flat_reg = flat_storage::new_flat_registry();
        let prealloc = Arc::new(AtomicBool::new(false));
        let make_opts = || SessionOptions {
            fastresume: true,
            persistence: Some(SessionPersistenceConfig::Json {
                folder: Some(session_dir.clone()),
            }),
            dht: None,
            listen: None,
            disable_local_service_discovery: true,
            concurrent_init_limit: Some(8),
            default_storage_factory: Some(
                StormStorageFactory::new_with_preallocate(flat_reg.clone(), prealloc.clone())
                    .boxed(),
            ),
            ..Default::default()
        };

        let s1 = Session::new_with_opts(target_dir.clone(), make_opts())
            .await
            .unwrap();
        let added = s1
            .add_torrent(
                AddTorrent::from_bytes(torrent_bytes),
                Some(AddTorrentOptions {
                    paused: true,
                    overwrite: true,
                    output_folder: Some(target_dir.to_string_lossy().to_string()),
                    ..Default::default()
                }),
            )
            .await
            .unwrap();
        let h1 = added.into_handle().unwrap();
        h1.wait_until_initialized().await.unwrap();
        assert!(h1.stats().finished);
        drop(h1);
        drop(s1);

        // Remove the file on disk: if SHA-1 hashing ran on restart, finished would become false!
        std::fs::remove_file(target_dir.join("fast.bin")).unwrap();

        let t0 = Instant::now();
        let s2 = Session::new_with_opts(target_dir.clone(), make_opts())
            .await
            .unwrap();
        let handles = collect_session_handles(&s2);
        assert_eq!(handles.len(), 1);
        handles[0].wait_until_initialized().await.unwrap();
        let elapsed = t0.elapsed();
        assert!(
            elapsed < Duration::from_millis(2500),
            "fast-resume restart took too long: {elapsed:?}"
        );
        assert!(
            handles[0].stats().finished,
            "fast-resume must trust valid .bitv without SHA-1 disk hashing"
        );
        assert!(handles[0].is_paused());
        assert!(!target_dir.join("fast.bin").exists());
        drop(handles);
        drop(s2);
    }

    #[tokio::test]
    async fn pause_many_aborts_initializing_and_view_reports_paused_dl() {
        struct CleanDir(PathBuf);
        impl Drop for CleanDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let base_tmp = std::env::temp_dir().join(format!(
            "storm_pause_init_{}_{}",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let src_root = base_tmp.join("src");
        let target_dir = base_tmp.join("dl");
        let session_dir = base_tmp.join("session");
        std::fs::create_dir_all(&src_root).unwrap();
        std::fs::create_dir_all(&target_dir).unwrap();
        std::fs::create_dir_all(&session_dir).unwrap();
        let _guard = CleanDir(base_tmp.clone());

        let payload = vec![0x2Au8; 64 * 1024];
        std::fs::write(src_root.join("big.bin"), &payload).unwrap();

        let spawner = librqbit::spawn_utils::BlockingSpawner::new(1);
        let created = librqbit::create_torrent(
            &src_root,
            librqbit::CreateTorrentOptions {
                name: Some("big.bin"),
                piece_length: Some(16 * 1024),
                ..Default::default()
            },
            &spawner,
        )
        .await
        .unwrap();
        let torrent_bytes = created.as_bytes().unwrap().to_vec();

        let flat_reg = flat_storage::new_flat_registry();
        let prealloc = Arc::new(AtomicBool::new(false));
        let session = Session::new_with_opts(
            target_dir.clone(),
            SessionOptions {
                fastresume: true,
                persistence: Some(SessionPersistenceConfig::Json {
                    folder: Some(session_dir.clone()),
                }),
                dht: None,
                listen: None,
                disable_local_service_discovery: true,
                concurrent_init_limit: Some(1),
                default_storage_factory: Some(
                    StormStorageFactory::new_with_preallocate(flat_reg, prealloc).boxed(),
                ),
                ..Default::default()
            },
        )
        .await
        .unwrap();

        // Add torrent without file on disk and immediately pause it.
        let added = session
            .add_torrent(
                AddTorrent::from_bytes(torrent_bytes),
                Some(AddTorrentOptions {
                    paused: false,
                    overwrite: true,
                    output_folder: Some(target_dir.to_string_lossy().to_string()),
                    ..Default::default()
                }),
            )
            .await
            .unwrap();
        let handle = added.into_handle().unwrap();
        let errs = session.pause_many(std::slice::from_ref(&handle)).await;
        assert!(errs.is_empty(), "pause_many errors: {errs:?}");
        assert!(handle.is_paused());

        let api = Api::new(session.clone(), None);
        let meta = EngineMetaStore::default();
        let view_paused = build_torrent_view(handle.id(), &handle, &meta, &api, 0, false);
        assert_eq!(view_paused.state, "pausedDL");
        assert_eq!(view_paused.checking_progress, None);

        // If the handle is still Initializing and explicit_recheck is true, view reports checkingDL.
        if matches!(handle.stats().state, TorrentStatsState::Initializing { .. }) {
            let view_recheck = build_torrent_view(handle.id(), &handle, &meta, &api, 0, true);
            assert_eq!(view_recheck.state, "checkingDL");
            assert!(view_recheck.checking_progress.is_some());
        }

        // Lazy zero-prealloc: file was never created on disk.
        assert!(!target_dir.join("big.bin").exists());

        // Batch unpause works cleanly without errors.
        let resume_errs = session.unpause_many(std::slice::from_ref(&handle)).await;
        assert!(resume_errs.is_empty(), "unpause_many errors: {resume_errs:?}");
        assert!(!handle.is_paused());
        let pause_errs2 = session.pause_many(std::slice::from_ref(&handle)).await;
        assert!(pause_errs2.is_empty(), "second pause_many errors: {pause_errs2:?}");
        assert!(handle.is_paused());
        drop(handle);
        drop(session);
    }

    #[test]
    fn exact_piece_states_from_bitfield_matches_legacy_without_vec_bool() {
        let total = 100_037usize;
        let bit_at = |i: usize| (i % 7 == 0) || (i >= 50_000 && i < 65_000);
        let legacy: Vec<bool> = (0..total).map(bit_at).collect();
        let streaming =
            build_exact_piece_states_from_bitfield(bit_at, None, total, PIECE_MAP_BINS, true);
        let expected = build_exact_piece_states(&legacy, PIECE_MAP_BINS, true);
        assert_eq!(streaming.len(), PIECE_MAP_BINS);
        assert_eq!(streaming, expected);

        // Partial selection subset check
        let sel: Vec<usize> = (10_000..70_000).step_by(3).collect();
        let legacy_sel: Vec<bool> = sel.iter().map(|&idx| bit_at(idx)).collect();
        let streaming_sel = build_exact_piece_states_from_bitfield(
            bit_at,
            Some(&sel),
            total,
            PIECE_MAP_BINS,
            false,
        );
        let expected_sel = build_exact_piece_states(&legacy_sel, PIECE_MAP_BINS, false);
        assert_eq!(streaming_sel, expected_sel);
    }

    #[tokio::test]
    async fn get_torrent_detail_opts_omits_files_when_disabled() {
        struct CleanDir(PathBuf);
        impl Drop for CleanDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let base_tmp = std::env::temp_dir().join(format!(
            "storm_detail_opts_{}_{}",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let dl_dir = base_tmp.join("dl");
        std::fs::create_dir_all(&dl_dir).unwrap();
        let _guard = CleanDir(base_tmp.clone());

        let cfg = AppSettings {
            download_dir: dl_dir.to_string_lossy().to_string(),
            enable_dht: false,
            enable_upnp: false,
            enable_lsd: false,
            listen_port: 0,
            web_enabled: false,
            ..Default::default()
        };
        let _engine_lock = lock_and_reset_test_session().await;
        let eng = TorrentEngine::new(cfg, EngineMetaStore::default()).await.unwrap();
        let fake_hash = "0123456789abcdef0123456789abcdef01234567";
        eng.pending_torrents.write().unwrap().insert(
            fake_hash.to_string(),
            PendingTorrent {
                hash: fake_hash.to_string(),
                name: "Test Pending".to_string(),
                save_path: dl_dir.to_string_lossy().to_string(),
                total_bytes: 1024,
                files: vec![
                    InspectFileEntry {
                        index: 0,
                        name: "a.bin".to_string(),
                        relative_path: "a.bin".to_string(),
                        size_bytes: 512,
                    },
                    InspectFileEntry {
                        index: 1,
                        name: "b.bin".to_string(),
                        relative_path: "b.bin".to_string(),
                        size_bytes: 512,
                    },
                ],
                trackers: Vec::new(),
                source_bytes: None,
                source_url: None,
                req: AddTorrentRequest::default(),
                paused: true,
                materializing: false,
                error: None,
                piece_length: 16384,
                pieces_count: 1,
                comment: None,
                created_by: None,
                creation_date: None,
                private: false,
                added_on: 1700000000,
            },
        );
        let full = eng.get_torrent_detail_opts(fake_hash, true).unwrap();
        assert_eq!(full.files.len(), 2);
        assert!(!full.files_omitted);

        let slim = eng.get_torrent_detail_opts(fake_hash, false).unwrap();
        assert!(slim.files.is_empty());
        assert!(slim.files_omitted);
    }

    #[test]
    fn system_metrics_os_status_cache_avoids_repeated_probes() {
        storage::invalidate_os_status_cache();
        let a = storage::get_cached_os_status();
        let b = storage::get_cached_os_status();
        assert_eq!(a, b);
        storage::invalidate_os_status_cache();
        let c = storage::get_cached_os_status();
        assert_eq!(a, c);
    }

    #[test]
    fn sidebar_width_clamp_supports_up_to_560() {
        assert_eq!(150u32.clamp(224, 560), 224);
        assert_eq!(480u32.clamp(224, 560), 480);
        assert_eq!(900u32.clamp(224, 560), 560);
    }

    #[tokio::test]
    async fn pending_torrents_duplicate_add_is_deduplicated() {
        let dl_dir = std::env::temp_dir().join(format!(
            "storm_torrent_dedup_{}_{}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let _ = std::fs::create_dir_all(&dl_dir);
        let cfg = AppSettings {
            download_dir: dl_dir.to_string_lossy().to_string(),
            enable_dht: false,
            enable_upnp: false,
            enable_lsd: false,
            web_enabled: false,
            ..Default::default()
        };
        let _engine_lock = lock_and_reset_test_session().await;
        let eng = TorrentEngine::new(cfg, EngineMetaStore::default()).await.unwrap();
        let hash = "fedcba9876543210fedcba9876543210fedcba98";
        let magnet = format!("magnet:?xt=urn:btih:{hash}&dn=DedupTest");
        let h1 = eng
            .add_torrent_url(
                &magnet,
                AddTorrentRequest {
                    paused: true,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let h2 = eng
            .add_torrent_url(
                &magnet,
                AddTorrentRequest {
                    paused: false,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(h1, hash);
        assert_eq!(h2, hash);
        let guard = eng.pending_torrents.read().unwrap();
        assert_eq!(guard.len(), 1);
        assert!(guard.get(hash).unwrap().paused, "duplicate add must not overwrite active pending entry");
        drop(guard);
        let _ = std::fs::remove_dir_all(&dl_dir);
    }
}
