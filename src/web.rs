use std::collections::{HashMap, HashSet};
use std::convert::Infallible;
use std::io::SeekFrom;
use std::net::{IpAddr, SocketAddr};
use std::path::Path;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::extract::{ConnectInfo, DefaultBodyLimit, Multipart, OriginalUri, Path as AxumPath, Query, State};
use axum::http::header::{
    HeaderName, ACCEPT_RANGES, AUTHORIZATION, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_RANGE,
    CONTENT_TYPE, COOKIE, RANGE, SET_COOKIE,
};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{any, delete, get, post};
use axum::{Json, Router};
use bytes::Bytes;
use chrono::Utc;
use futures_util::stream;
use rand::Rng;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio::sync::watch;
use tower_http::cors::{AllowOrigin, Any, CorsLayer};

use crate::discovery::{
    self, build_browser_pair_url, build_pairing_uri, ct_eq_str, detect_host_name,
    detect_tailscale_ips, normalize_http_base_url, parse_pairing_target,
};
use crate::engine::TorrentEngine;
use crate::models::{
    AddTorrentRequest, AppSettings, CategoryInfo, FullAppState, RemotePcProfile, ReseedRequest,
    SmtpTestRequest, TorrentView,
};
use crate::storage;
use crate::tasks_snapshot::{
    make_timestamped_snapshot_filename, TaskSnapshotExportOptions, TaskSnapshotRestoreOptions,
};

const MOBILE_HTML: &str = include_str!("../ui/mobile.html");
const MOBILE_CSS: &str = include_str!("../ui/mobile.css");
const MOBILE_JS: &str = include_str!("../ui/mobile.js");
const I18N_JS: &str = include_str!("../ui/i18n.js");
const UNIFORM_ICON_GRID_JS: &str = include_str!("../ui/storm_uniform_icon_grid.js");
const STORM_PRISM_CSS: &str = include_str!("../ui/storm_prism.css");
const STORM_PRISM_RUNTIME_JS: &str = include_str!("../ui/storm_prism_runtime.js");
const ICON_128_PNG: &[u8] = include_bytes!("../assets/icon_128.png");
const GUIDE_MAIN_PNG: &[u8] = include_bytes!("../assets/guide/main.png");
const GUIDE_ADD_PNG: &[u8] = include_bytes!("../assets/guide/add.png");
const GUIDE_STATS_PNG: &[u8] = include_bytes!("../assets/guide/stats.png");
const GUIDE_SETTINGS_PNG: &[u8] = include_bytes!("../assets/guide/settings.png");

mod embedded_guide {
    include!(concat!(env!("OUT_DIR"), "/embedded_guide.rs"));
}

const SESSION_TTL: Duration = Duration::from_secs(24 * 60 * 60);
const MAX_SESSIONS: usize = 128;
const LOGIN_RATE_LIMIT_MAX_FAILURES: u32 = 10;
const PAIR_RATE_LIMIT_MAX_FAILURES: u32 = 6;
const LOGIN_RATE_LIMIT_WINDOW: Duration = Duration::from_secs(60);
const LOGIN_RATE_LIMIT_PRUNE_THRESHOLD: usize = 1024;
const MAX_UPLOAD_BODY_BYTES: usize = 128 * 1024 * 1024;
const MAX_SNAPSHOT_UPLOAD_BYTES: usize = 64 * 1024 * 1024;
const STREAM_CHUNK_BYTES: usize = 64 * 1024;
const IPC_TOKEN_FILENAME: &str = "ipc_token";

fn ipc_token_cache() -> &'static RwLock<Option<String>> {
    static CACHE: std::sync::OnceLock<RwLock<Option<String>>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| RwLock::new(None))
}

fn is_valid_ipc_token(token: &str) -> bool {
    token.len() == 64 && token.bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(unix)]
fn restrict_ipc_token_permissions(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let perms = std::fs::Permissions::from_mode(0o600);
    if let Err(err) = std::fs::set_permissions(path, perms) {
        eprintln!("STORM TORRENT: failed to restrict ipc_token permissions: {err}");
    }
}

#[cfg(not(unix))]
fn restrict_ipc_token_permissions(_path: &Path) {}

/// Generates and persists a fresh 32-byte random hex IPC secret token in `app_data_dir()`.
/// Intended to be called once by the primary instance immediately after acquiring the instance lock.
pub fn init_ipc_token() -> String {
    let mut bytes = [0u8; 32];
    rand::rng().fill(&mut bytes);
    let generated: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let path = storage::app_data_dir().join(IPC_TOKEN_FILENAME);
    if let Err(err) = storage::write_bytes_atomic(&path, generated.as_bytes()) {
        eprintln!("STORM TORRENT: failed to persist ipc_token: {err}");
    } else {
        restrict_ipc_token_permissions(&path);
    }
    if let Ok(mut guard) = ipc_token_cache().write() {
        *guard = Some(generated.clone());
    }
    generated
}

/// Reads the local-only IPC secret token from disk without creating or overwriting it.
pub fn read_ipc_token() -> Option<String> {
    let path = storage::app_data_dir().join(IPC_TOKEN_FILENAME);
    let raw = std::fs::read_to_string(&path).ok()?;
    let trimmed = raw.trim().to_string();
    if is_valid_ipc_token(&trimmed) {
        Some(trimmed)
    } else {
        None
    }
}

/// Returns the cached IPC secret token, falling back to reading or generating one if unset.
pub fn get_or_create_ipc_token() -> String {
    if let Ok(guard) = ipc_token_cache().read() {
        if let Some(ref cached) = *guard {
            return cached.clone();
        }
    }
    if let Some(disk_tok) = read_ipc_token() {
        if let Ok(mut guard) = ipc_token_cache().write() {
            *guard = Some(disk_tok.clone());
        }
        return disk_tok;
    }
    init_ipc_token()
}

fn expected_ipc_token() -> Option<String> {
    if let Ok(guard) = ipc_token_cache().read() {
        if let Some(ref cached) = *guard {
            return Some(cached.clone());
        }
    }
    read_ipc_token()
}

struct SseHubInner {
    subscribers: usize,
    running: bool,
}

struct SseHub {
    tx: watch::Sender<Arc<str>>,
    inner: std::sync::Mutex<SseHubInner>,
}

struct SseSubscriberGuard {
    hub: Arc<SseHub>,
}

impl Drop for SseSubscriberGuard {
    fn drop(&mut self) {
        if let Ok(mut inner) = self.hub.inner.lock() {
            inner.subscribers = inner.subscribers.saturating_sub(1);
        }
    }
}

impl SseHub {
    fn new() -> Arc<Self> {
        let (tx, _rx) = watch::channel(Arc::<str>::from(""));
        Arc::new(Self {
            tx,
            inner: std::sync::Mutex::new(SseHubInner {
                subscribers: 0,
                running: false,
            }),
        })
    }

    fn subscribe(
        self: &Arc<Self>,
        engine: Arc<TorrentEngine>,
        shutdown_flag: Arc<std::sync::atomic::AtomicBool>,
    ) -> (watch::Receiver<Arc<str>>, SseSubscriberGuard) {
        let rx = self.tx.subscribe();
        let should_spawn = {
            let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            inner.subscribers = inner.subscribers.saturating_add(1);
            if !inner.running {
                inner.running = true;
                true
            } else {
                false
            }
        };
        if should_spawn {
            let hub = Arc::clone(self);
            tokio::spawn(async move {
                let mut iv = tokio::time::interval(Duration::from_secs(1));
                loop {
                    iv.tick().await;
                    if shutdown_flag.load(std::sync::atomic::Ordering::SeqCst) {
                        let mut inner = hub.inner.lock().unwrap_or_else(|e| e.into_inner());
                        inner.running = false;
                        break;
                    }
                    {
                        let mut inner = hub.inner.lock().unwrap_or_else(|e| e.into_inner());
                        if inner.subscribers == 0 {
                            inner.running = false;
                            break;
                        }
                    }
                    let eng = Arc::clone(&engine);
                    let json_res = tokio::task::spawn_blocking(move || {
                        let payload = compact_state_for_stream(eng.build_full_state());
                        serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string())
                    })
                    .await;
                    if let Ok(json) = json_res {
                        let _ = hub.tx.send(Arc::from(json));
                    }
                }
            });
        }
        (
            rx,
            SseSubscriberGuard {
                hub: Arc::clone(self),
            },
        )
    }
}

fn build_proxy_http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(30))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

#[derive(Clone)]
pub struct WebServerHandle {
    restart_tx: watch::Sender<u64>,
    shutdown_flag: Arc<std::sync::atomic::AtomicBool>,
}

impl WebServerHandle {
    #[allow(dead_code)]
    pub fn spawn(
        engine: Arc<TorrentEngine>,
        on_external_arg: Option<Arc<dyn Fn(String) + Send + Sync>>,
    ) -> Self {
        Self::spawn_with_callbacks(engine, on_external_arg, None)
    }

    pub fn spawn_with_callbacks(
        engine: Arc<TorrentEngine>,
        on_external_arg: Option<Arc<dyn Fn(String) + Send + Sync>>,
        on_settings_updated: Option<Arc<dyn Fn(&AppSettings) + Send + Sync>>,
    ) -> Self {
        let (restart_tx, mut restart_rx) = watch::channel(0u64);
        let shutdown_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let loop_shutdown_flag = shutdown_flag.clone();
        let _ = get_or_create_ipc_token();
        let state = Arc::new(WebState {
            engine: engine.clone(),
            sessions: RwLock::new(HashMap::new()),
            login_failures: RwLock::new(HashMap::new()),
            pair_failures: RwLock::new(HashMap::new()),
            local_token: None,
            proxy_client: build_proxy_http_client(),
            remote_sessions: RwLock::new(HashMap::new()),
            on_external_arg,
            on_settings_updated,
            restart_tx: restart_tx.clone(),
            sse_hub: SseHub::new(),
            shutdown_flag: shutdown_flag.clone(),
        });

        let run_loop = async move {
            let mut consecutive_bind_failures: u32 = 0;
            loop {
                if loop_shutdown_flag.load(std::sync::atomic::Ordering::SeqCst) {
                    break;
                }
                let (web_enabled, web_port, web_allow_lan) = {
                    let s = state.engine.settings.read().unwrap_or_else(|e| e.into_inner());
                    (s.web_enabled, s.web_port, s.web_allow_lan)
                };

                if !web_enabled {
                    consecutive_bind_failures = 0;
                    state.engine.log("info", "Web/Mobile HTTP server is disabled");
                    if restart_rx.changed().await.is_err() {
                        break;
                    }
                    continue;
                }

                let bind_ip = if web_allow_lan {
                    [0, 0, 0, 0]
                } else {
                    [127, 0, 0, 1]
                };
                let addr = SocketAddr::from((bind_ip, web_port));

                match tokio::net::TcpListener::bind(addr).await {
                    Ok(listener) => {
                        consecutive_bind_failures = 0;
                        state
                            .engine
                            .log("info", format!("Web/Mobile HTTP server listening on http://{addr}"));
                        let app = build_router(state.clone());
                        let mut shutdown_rx = restart_rx.clone();
                        let server = axum::serve(
                            listener,
                            app.into_make_service_with_connect_info::<SocketAddr>(),
                        )
                        .with_graceful_shutdown(async move {
                            let _ = shutdown_rx.changed().await;
                        });

                        if let Err(err) = server.await {
                            state
                                .engine
                                .log("error", format!("Web server error on {addr}: {err}"));
                        }
                        if loop_shutdown_flag.load(std::sync::atomic::Ordering::SeqCst) {
                            break;
                        }
                        if restart_rx.has_changed().unwrap_or(false) {
                            let _ = restart_rx.borrow_and_update();
                            continue;
                        }
                        // Channel closed or unexpected server exit
                        if restart_rx.changed().await.is_err() {
                            break;
                        }
                    }
                    Err(err) => {
                        consecutive_bind_failures = consecutive_bind_failures.saturating_add(1);
                        let is_wsa_acces = err.raw_os_error() == Some(10013)
                            || err.kind() == std::io::ErrorKind::PermissionDenied;
                        let retry_delay = if is_wsa_acces && consecutive_bind_failures >= 3 {
                            if consecutive_bind_failures == 3 || consecutive_bind_failures % 20 == 0 {
                                state.engine.log(
                                    "warn",
                                    format!(
                                        "Web/Mobile HTTP server port {web_port} on {addr} is blocked by Windows (WSAEACCES / os error 10013, likely Hyper-V/WinNAT excluded port range) after {consecutive_bind_failures} attempts; change Web UI port in Settings if this persists (retrying in background)"
                                    ),
                                );
                            }
                            Duration::from_secs(15)
                        } else {
                            state.engine.log(
                                "warn",
                                format!(
                                    "Failed to bind Web/Mobile HTTP server on {addr} (attempt {consecutive_bind_failures}): {err}"
                                ),
                            );
                            Duration::from_secs(5)
                        };
                        tokio::select! {
                            res = restart_rx.changed() => {
                                if res.is_err() {
                                    break;
                                }
                                consecutive_bind_failures = 0;
                            }
                            _ = tokio::time::sleep(retry_delay) => {}
                        }
                    }
                }
            }
        };

        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            handle.spawn(run_loop);
        } else {
            std::thread::Builder::new()
                .name("storm-web-server".to_string())
                .spawn(move || {
                    if let Ok(rt) = tokio::runtime::Builder::new_multi_thread()
                        .worker_threads(2)
                        .enable_all()
                        .build()
                    {
                        rt.block_on(run_loop);
                    }
                })
                .ok();
        }

        Self {
            restart_tx,
            shutdown_flag,
        }
    }

    pub fn restart(&self) {
        let next = self.restart_tx.borrow().wrapping_add(1);
        let _ = self.restart_tx.send(next);
    }

    pub fn shutdown(&self) {
        self.shutdown_flag
            .store(true, std::sync::atomic::Ordering::SeqCst);
        self.restart();
    }
}

#[allow(dead_code)]
pub async fn start_embedded_android_server(
    engine: Arc<TorrentEngine>,
    local_token: String,
) -> anyhow::Result<(u16, WebServerHandle)> {
    let listener = tokio::net::TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0))).await?;
    let port = listener.local_addr()?.port();
    let (restart_tx, mut restart_rx) = watch::channel(0u64);
    let shutdown_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let _ = get_or_create_ipc_token();
    let state = Arc::new(WebState {
        engine: engine.clone(),
        sessions: RwLock::new(HashMap::new()),
        login_failures: RwLock::new(HashMap::new()),
        pair_failures: RwLock::new(HashMap::new()),
        local_token: Some(local_token),
        proxy_client: build_proxy_http_client(),
        remote_sessions: RwLock::new(HashMap::new()),
        on_external_arg: None,
        on_settings_updated: None,
        restart_tx: restart_tx.clone(),
        sse_hub: SseHub::new(),
        shutdown_flag: shutdown_flag.clone(),
    });
    let app = build_router(state);
    tokio::spawn(async move {
        let _ = axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(async move {
            let _ = restart_rx.changed().await;
        })
        .await;
    });
    Ok((
        port,
        WebServerHandle {
            restart_tx,
            shutdown_flag,
        },
    ))
}

fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn check_login_rate_limit(
    map: &HashMap<IpAddr, (u32, Instant)>,
    ip: IpAddr,
    now: Instant,
) -> bool {
    if let Some(&(count, ts)) = map.get(&ip) {
        now.duration_since(ts) < LOGIN_RATE_LIMIT_WINDOW
            && count >= LOGIN_RATE_LIMIT_MAX_FAILURES
    } else {
        false
    }
}

fn record_login_failure_in(
    map: &mut HashMap<IpAddr, (u32, Instant)>,
    ip: IpAddr,
    now: Instant,
) {
    if map.len() > LOGIN_RATE_LIMIT_PRUNE_THRESHOLD {
        map.retain(|_, (_, ts)| now.duration_since(*ts) < LOGIN_RATE_LIMIT_WINDOW);
    }
    match map.get_mut(&ip) {
        Some((count, ts)) => {
            if now.duration_since(*ts) >= LOGIN_RATE_LIMIT_WINDOW {
                *count = 1;
                *ts = now;
            } else {
                *count = count.saturating_add(1);
                *ts = now;
            }
        }
        None => {
            map.insert(ip, (1, now));
        }
    }
}

fn reset_login_failures_in(map: &mut HashMap<IpAddr, (u32, Instant)>, ip: IpAddr) {
    map.remove(&ip);
}

fn insert_session_capped(map: &mut HashMap<String, Instant>, token: String, now: Instant) {
    map.retain(|_, t| now.duration_since(*t) < SESSION_TTL);
    while map.len() >= MAX_SESSIONS {
        let Some(oldest_key) = map
            .iter()
            .min_by_key(|(_, created)| *created)
            .map(|(k, _)| k.clone())
        else {
            break;
        };
        map.remove(&oldest_key);
    }
    map.insert(token, now);
}

fn is_allowed_cors_origin(origin: &str, minerva_host: Option<&str>) -> bool {
    let Ok(parsed) = url::Url::parse(origin.trim()) else {
        return false;
    };
    if !matches!(parsed.scheme(), "http" | "https") {
        return false;
    }
    match parsed.host() {
        Some(url::Host::Domain(domain)) => {
            let lower = domain.to_ascii_lowercase();
            if lower == "localhost"
                || lower == "storm.localhost"
                || lower == "stormgamesworld.ru"
                || lower.ends_with(".stormgamesworld.ru")
                || lower.ends_with(".ts.net")
            {
                return true;
            }
            if let Some(mh) = minerva_host {
                let mh_lower = mh.trim().to_ascii_lowercase();
                if !mh_lower.is_empty() && lower == mh_lower {
                    return true;
                }
            }
            false
        }
        Some(url::Host::Ipv4(ip)) => {
            ip.is_loopback() || ip.is_private() || crate::discovery::is_cgnat_tailscale(ip)
        }
        Some(url::Host::Ipv6(ip)) => {
            if ip.is_loopback() {
                return true;
            }
            if let Some(mh) = minerva_host {
                let mh_trimmed = mh.trim().trim_start_matches('[').trim_end_matches(']');
                if mh_trimmed.eq_ignore_ascii_case(&ip.to_string()) {
                    return true;
                }
            }
            false
        }
        None => false,
    }
}

fn validate_remote_settings_update(
    cur: &AppSettings,
    new_settings: &AppSettings,
    raw_body: &serde_json::Value,
) -> Result<(), &'static str> {
    if new_settings.post_download_cmd_enabled != cur.post_download_cmd_enabled
        || new_settings.post_download_cmd != cur.post_download_cmd
    {
        return Err("Remote clients cannot modify post-download command settings");
    }
    if new_settings.bind_interface != cur.bind_interface {
        return Err("Remote clients cannot modify bind_interface");
    }
    if new_settings.web_allow_lan != cur.web_allow_lan
        || new_settings.web_bypass_localhost != cur.web_bypass_localhost
        || new_settings.web_enabled != cur.web_enabled
        || new_settings.web_port != cur.web_port
        || new_settings.web_username != cur.web_username
        || new_settings.web_password != cur.web_password
        || new_settings.web_pin != cur.web_pin
    {
        return Err("Remote clients cannot modify web server or credential settings");
    }
    let smtp_pw_changed = new_settings.smtp_password_enc != cur.smtp_password_enc
        && !(new_settings.smtp_password_enc.is_empty()
            && new_settings.smtp_password_set == cur.smtp_password_set);
    if new_settings.start_with_windows != cur.start_with_windows
        || new_settings.minerva_url != cur.minerva_url
        || new_settings.auto_extract_archives != cur.auto_extract_archives
        || new_settings.download_dir != cur.download_dir
        || new_settings.temp_dir != cur.temp_dir
        || new_settings.watch_dir != cur.watch_dir
        || new_settings.proxy_enabled != cur.proxy_enabled
        || new_settings.proxy_type != cur.proxy_type
        || new_settings.proxy_host != cur.proxy_host
        || new_settings.proxy_port != cur.proxy_port
        || new_settings.proxy_username != cur.proxy_username
        || new_settings.proxy_password_enc != cur.proxy_password_enc
        || new_settings.smtp_host != cur.smtp_host
        || new_settings.smtp_port != cur.smtp_port
        || new_settings.smtp_username != cur.smtp_username
        || smtp_pw_changed
        || new_settings.smtp_from != cur.smtp_from
        || new_settings.smtp_tls_mode != cur.smtp_tls_mode
        || new_settings.reseed_auto_email != cur.reseed_auto_email
        || new_settings.reseed_default_email != cur.reseed_default_email
    {
        return Err("Remote clients cannot modify host filesystem, startup, proxy, SMTP, or extraction settings");
    }
    if (crate::network_guard::is_unc_path(&new_settings.ip_blocklist_url)
        && new_settings.ip_blocklist_url != cur.ip_blocklist_url)
        || (crate::network_guard::is_unc_path(&new_settings.download_dir)
            && new_settings.download_dir != cur.download_dir)
        || (crate::network_guard::is_unc_path(&new_settings.temp_dir)
            && new_settings.temp_dir != cur.temp_dir)
        || (crate::network_guard::is_unc_path(&new_settings.watch_dir)
            && new_settings.watch_dir != cur.watch_dir)
    {
        return Err("Remote clients cannot configure UNC paths");
    }
    if let Some(raw_snap_dir) = raw_body
        .get("auto_task_snapshot_dir")
        .and_then(|v| v.as_str())
    {
        let cur_snap_dir = serde_json::to_value(cur)
            .ok()
            .and_then(|v| {
                v.get("auto_task_snapshot_dir")
                    .and_then(|s| s.as_str())
                    .map(|s| s.to_string())
            })
            .unwrap_or_default();
        if crate::network_guard::is_unc_path(raw_snap_dir) && raw_snap_dir != cur_snap_dir {
            return Err("Remote clients cannot configure UNC paths");
        }
    }
    Ok(())
}

struct WebState {
    engine: Arc<TorrentEngine>,
    sessions: RwLock<HashMap<String, Instant>>,
    login_failures: RwLock<HashMap<IpAddr, (u32, Instant)>>,
    pair_failures: RwLock<HashMap<IpAddr, (u32, Instant)>>,
    local_token: Option<String>,
    proxy_client: reqwest::Client,
    remote_sessions: RwLock<HashMap<String, String>>,
    on_external_arg: Option<Arc<dyn Fn(String) + Send + Sync>>,
    on_settings_updated: Option<Arc<dyn Fn(&AppSettings) + Send + Sync>>,
    restart_tx: watch::Sender<u64>,
    sse_hub: Arc<SseHub>,
    shutdown_flag: Arc<std::sync::atomic::AtomicBool>,
}

impl WebState {
    fn trigger_restart(&self) {
        let next = self.restart_tx.borrow().wrapping_add(1);
        let _ = self.restart_tx.send(next);
    }

    fn auth_required_for(&self, peer_ip: SocketAddr) -> bool {
        if self.local_token.is_some() {
            return true;
        }
        let settings = self.engine.settings.read().unwrap_or_else(|e| e.into_inner());
        if settings.web_bypass_localhost && peer_ip.ip().is_loopback() {
            return false;
        }
        !settings.web_password.is_empty() || !settings.web_pin.is_empty()
    }

    fn is_valid_session_sid(&self, sid: &str) -> bool {
        let now = Instant::now();
        let mut valid = false;
        let mut expired = false;
        if let Ok(map) = self.sessions.read() {
            for (stored_token, created) in map.iter() {
                if ct_eq(stored_token.as_bytes(), sid.as_bytes()) {
                    if now.duration_since(*created) < SESSION_TTL {
                        valid = true;
                    } else {
                        expired = true;
                    }
                }
            }
        }
        if expired {
            if let Ok(mut map) = self.sessions.write() {
                map.retain(|_, t| now.duration_since(*t) < SESSION_TTL);
            }
        }
        valid
    }

    fn extract_bearer_token(headers: &HeaderMap) -> Option<&str> {
        let raw = headers.get(AUTHORIZATION)?.to_str().ok()?.trim();
        let prefix = "bearer ";
        if raw.len() > prefix.len() && raw[..prefix.len()].eq_ignore_ascii_case(prefix) {
            let tok = raw[prefix.len()..].trim();
            if !tok.is_empty() {
                return Some(tok);
            }
        }
        None
    }

    fn is_authorized(
        &self,
        peer_ip: SocketAddr,
        headers: &HeaderMap,
        query: Option<&HashMap<String, String>>,
    ) -> bool {
        if let Some(ref local_tok) = self.local_token {
            if let Some(bearer) = Self::extract_bearer_token(headers) {
                if ct_eq_str(bearer, local_tok) {
                    return true;
                }
            }
            if let Some(hdr_tok) = headers.get("x-storm-token").and_then(|v| v.to_str().ok()) {
                if ct_eq_str(hdr_tok.trim(), local_tok) {
                    return true;
                }
            }
            if let Some(q_tok) = query.and_then(|q| q.get("token")) {
                if ct_eq_str(q_tok.trim(), local_tok) {
                    return true;
                }
            }
            if let Some(sid) = extract_cookie(headers, "SID") {
                if self.is_valid_session_sid(&sid) {
                    return true;
                }
            }
            return false;
        }

        let settings = self.engine.settings.read().unwrap_or_else(|e| e.into_inner());
        if settings.web_bypass_localhost && peer_ip.ip().is_loopback() {
            return true;
        }
        if settings.web_password.is_empty() && settings.web_pin.is_empty() {
            return true;
        }

        if let Some(sid) = extract_cookie(headers, "SID") {
            if self.is_valid_session_sid(&sid) {
                return true;
            }
        }

        if !settings.web_pin.is_empty() {
            if let Some(pin_hdr) = headers.get("x-storm-pin").and_then(|v| v.to_str().ok()) {
                let now = Instant::now();
                let client_ip = peer_ip.ip();
                if !self.is_login_rate_limited(client_ip, now) {
                    if ct_eq(pin_hdr.as_bytes(), settings.web_pin.as_bytes()) {
                        self.reset_login_failures(client_ip);
                        return true;
                    } else {
                        self.record_login_failure(client_ip, now);
                    }
                }
            }
        }

        if let Some(bearer) = Self::extract_bearer_token(headers) {
            if self
                .engine
                .pairing
                .verify_bearer_token(bearer, Utc::now().timestamp())
            {
                return true;
            }
        }

        false
    }

    fn verify_login(&self, username: &str, password: &str, pin: &str) -> bool {
        let settings = self.engine.settings.read().unwrap_or_else(|e| e.into_inner());
        if settings.web_password.is_empty() && settings.web_pin.is_empty() {
            return true;
        }
        if !pin.is_empty()
            && !settings.web_pin.is_empty()
            && ct_eq(pin.as_bytes(), settings.web_pin.as_bytes())
        {
            return true;
        }
        if !settings.web_password.is_empty() && !password.is_empty() {
            let user_ok = settings.web_username.is_empty()
                || ct_eq(username.as_bytes(), settings.web_username.as_bytes());
            if user_ok && ct_eq(password.as_bytes(), settings.web_password.as_bytes()) {
                return true;
            }
        }
        false
    }

    fn is_login_rate_limited(&self, ip: IpAddr, now: Instant) -> bool {
        self.login_failures
            .read()
            .map(|map| check_login_rate_limit(&map, ip, now))
            .unwrap_or(false)
    }

    fn record_login_failure(&self, ip: IpAddr, now: Instant) {
        if let Ok(mut map) = self.login_failures.write() {
            record_login_failure_in(&mut map, ip, now);
        }
    }

    fn reset_login_failures(&self, ip: IpAddr) {
        if let Ok(mut map) = self.login_failures.write() {
            reset_login_failures_in(&mut map, ip);
        }
    }

    fn is_pair_rate_limited(&self, ip: IpAddr, now: Instant) -> bool {
        self.pair_failures
            .read()
            .map(|map| {
                map.get(&ip).is_some_and(|&(count, ts)| {
                    now.duration_since(ts) < LOGIN_RATE_LIMIT_WINDOW
                        && count >= PAIR_RATE_LIMIT_MAX_FAILURES
                })
            })
            .unwrap_or(false)
    }

    fn record_pair_failure(&self, ip: IpAddr, now: Instant) {
        if let Ok(mut map) = self.pair_failures.write() {
            record_login_failure_in(&mut map, ip, now);
        }
    }

    fn reset_pair_failures(&self, ip: IpAddr) {
        if let Ok(mut map) = self.pair_failures.write() {
            reset_login_failures_in(&mut map, ip);
        }
    }

    fn create_session(&self) -> String {
        let mut bytes = [0u8; 16];
        rand::rng().fill(&mut bytes);
        let token = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let now = Instant::now();
        if let Ok(mut map) = self.sessions.write() {
            insert_session_capped(&mut map, token.clone(), now);
        }
        token
    }

    fn remove_session(&self, sid: &str) {
        if let Ok(mut map) = self.sessions.write() {
            map.remove(sid);
        }
    }
}

fn is_allowed_request_host(host_header: &str) -> bool {
    let trimmed = host_header.trim();
    if trimmed.is_empty() {
        return true;
    }
    // Strip optional port while preserving bracketed IPv6 literals.
    let host_only = if trimmed.starts_with('[') {
        trimmed
            .split(']')
            .next()
            .unwrap_or("")
            .trim_start_matches('[')
    } else {
        trimmed.split(':').next().unwrap_or("")
    };
    let lower = host_only.to_ascii_lowercase();
    if lower == "localhost"
        || lower == "storm.localhost"
        || lower.ends_with(".local")
        || lower.ends_with(".lan")
        || lower.ends_with(".ts.net")
        || lower == "stormgamesworld.ru"
        || lower.ends_with(".stormgamesworld.ru")
    {
        return true;
    }
    if let Ok(ip) = lower.parse::<IpAddr>() {
        return match ip {
            IpAddr::V4(v4) => {
                v4.is_loopback() || v4.is_private() || crate::discovery::is_cgnat_tailscale(v4)
            }
            IpAddr::V6(v6) => v6.is_loopback() || (v6.segments()[0] & 0xfe00) == 0xfc00,
        };
    }
    false
}

async fn security_headers_middleware(
    req: axum::extract::Request,
    next: Next,
) -> Response {
    let path = req.uri().path();
    if path.starts_with("/api/") {
        if let Some(host_val) = req.headers().get(axum::http::header::HOST).and_then(|v| v.to_str().ok()) {
            if !is_allowed_request_host(host_val) {
                return (StatusCode::FORBIDDEN, "Blocked untrusted Host header").into_response();
            }
        }
        let is_mutating = matches!(
            *req.method(),
            Method::POST | Method::PUT | Method::DELETE | Method::PATCH
        );
        if is_mutating {
            if let Some(origin_val) = req.headers().get(axum::http::header::ORIGIN).and_then(|v| v.to_str().ok()) {
                if !is_allowed_cors_origin(origin_val, None) {
                    return (StatusCode::FORBIDDEN, "Blocked cross-origin API request").into_response();
                }
            }
            if let Some(sfs) = req.headers().get("sec-fetch-site").and_then(|v| v.to_str().ok()) {
                let has_explicit_auth = req.headers().contains_key(AUTHORIZATION)
                    || req.headers().contains_key("x-storm-token")
                    || req.headers().contains_key("x-storm-pin")
                    || (path == "/api/storm/open-arg" && req.headers().contains_key("x-storm-ipc-token"));
                if sfs.eq_ignore_ascii_case("cross-site") && !has_explicit_auth {
                    return (StatusCode::FORBIDDEN, "Blocked cross-site browser mutation").into_response();
                }
            }
        }
    }

    let mut resp = next.run(req).await;
    let headers = resp.headers_mut();
    headers.insert(
        HeaderName::from_static("x-content-type-options"),
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        HeaderName::from_static("x-frame-options"),
        HeaderValue::from_static("SAMEORIGIN"),
    );
    headers.insert(
        HeaderName::from_static("referrer-policy"),
        HeaderValue::from_static("no-referrer"),
    );
    // Keep 'unsafe-inline' until existing inline event/style attributes in ui/app.js and ui/mobile.js are refactored.
    headers.insert(
        HeaderName::from_static("content-security-policy"),
        HeaderValue::from_static(
            "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self' ws: wss:; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'self'; trusted-types storm-sovereign-safe default;",
        ),
    );
    resp
}

fn build_router(state: Arc<WebState>) -> Router {
    let cors_state = state.clone();
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::predicate(move |origin: &HeaderValue, _req_parts| {
            let Ok(origin_str) = origin.to_str() else {
                return false;
            };
            let minerva_host = cors_state
                .engine
                .settings
                .read()
                .ok()
                .and_then(|s| url::Url::parse(s.minerva_url.trim()).ok())
                .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()));
            is_allowed_cors_origin(origin_str, minerva_host.as_deref())
        }))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::DELETE,
            Method::PUT,
            Method::OPTIONS,
        ])
        .allow_headers(Any)
        .allow_credentials(false);

    Router::new()
        // Public static assets & PWA
        .route("/", get(serve_index))
        .route("/fonts.css", get(serve_fonts_css))
        .route("/fonts/{name}", get(serve_font_file))
        .route("/mobile.css", get(serve_css))
        .route("/mobile.js", get(serve_js))
        .route("/i18n.js", get(serve_i18n))
        .route("/guide.js", get(serve_guide_js))
        .route("/storm_uniform_icon_grid.js", get(serve_uniform_icon_grid_js))
        .route("/storm_prism.css", get(serve_storm_prism_css))
        .route("/storm_prism_runtime.js", get(serve_storm_prism_runtime_js))
        .route("/icon.png", get(serve_icon))
        .route("/guide/main.png", get(serve_guide_main))
        .route("/guide/add.png", get(serve_guide_add))
        .route("/guide/stats.png", get(serve_guide_stats))
        .route("/guide/settings.png", get(serve_guide_settings))
        .route("/manifest.json", get(serve_manifest))
        // Public STORM info & auth & local CLI argument bridge
        .route("/api/storm/info", get(storm_info))
        .route("/api/storm/open-arg", post(storm_open_arg))
        .route("/api/v2/auth/login", post(qbit_auth_login))
        .route("/api/v2/auth/logout", post(qbit_auth_logout))
        // qBittorrent WebUI v2 API
        .route("/api/v2/app/version", get(qbit_app_version))
        .route("/api/v2/app/webapiVersion", get(qbit_webapi_version))
        .route("/api/v2/app/defaultSavePath", get(qbit_default_save_path))
        .route("/api/v2/app/preferences", get(qbit_app_preferences))
        .route("/api/v2/app/setPreferences", post(qbit_set_preferences))
        .route("/api/v2/transfer/info", get(qbit_transfer_info))
        .route(
            "/api/v2/transfer/speedLimitsMode",
            get(qbit_speed_limits_mode),
        )
        .route(
            "/api/v2/transfer/toggleSpeedLimitsMode",
            post(qbit_toggle_speed_limits_mode),
        )
        .route(
            "/api/v2/transfer/setDownloadLimit",
            post(qbit_set_global_dl_limit),
        )
        .route(
            "/api/v2/transfer/setUploadLimit",
            post(qbit_set_global_ul_limit),
        )
        .route("/api/v2/torrents/info", get(qbit_torrents_info))
        .route("/api/v2/torrents/properties", get(qbit_torrents_properties))
        .route("/api/v2/torrents/files", get(qbit_torrents_files))
        .route("/api/v2/torrents/trackers", get(qbit_torrents_trackers))
        .route("/api/v2/torrents/peers", get(qbit_torrents_peers))
        .route(
            "/api/v2/torrents/pieceStates",
            get(qbit_torrents_piece_states),
        )
        .route("/api/v2/torrents/categories", get(qbit_torrents_categories))
        .route("/api/v2/torrents/tags", get(qbit_torrents_tags))
        .route("/api/v2/torrents/add", post(qbit_torrents_add))
        .route("/api/v2/torrents/stop", post(qbit_torrents_pause))
        .route("/api/v2/torrents/pause", post(qbit_torrents_pause))
        .route("/api/v2/torrents/start", post(qbit_torrents_resume))
        .route("/api/v2/torrents/resume", post(qbit_torrents_resume))
        .route("/api/v2/torrents/delete", post(qbit_torrents_delete))
        .route("/api/v2/torrents/recheck", post(qbit_torrents_recheck))
        .route("/api/v2/torrents/reannounce", post(qbit_torrents_reannounce))
        .route("/api/v2/torrents/rename", post(qbit_torrents_rename))
        .route("/api/v2/torrents/renameFile", post(qbit_torrents_rename_file))
        .route(
            "/api/v2/torrents/renameFolder",
            post(qbit_torrents_rename_folder),
        )
        .route("/api/v2/torrents/filePrio", post(qbit_torrents_file_prio))
        .route(
            "/api/v2/torrents/addTrackers",
            post(qbit_torrents_add_trackers),
        )
        .route(
            "/api/v2/torrents/setForceStart",
            post(qbit_torrents_set_force_start),
        )
        .route(
            "/api/v2/torrents/setLocation",
            post(qbit_torrents_set_location),
        )
        .route(
            "/api/v2/torrents/setCategory",
            post(qbit_torrents_set_category),
        )
        .route(
            "/api/v2/torrents/createCategory",
            post(qbit_torrents_create_category),
        )
        .route(
            "/api/v2/torrents/removeCategories",
            post(qbit_torrents_remove_categories),
        )
        .route("/api/v2/torrents/addTags", post(qbit_torrents_add_tags))
        .route("/api/v2/torrents/removeTags", post(qbit_torrents_remove_tags))
        .route("/api/v2/torrents/createTags", post(qbit_torrents_create_tags))
        .route("/api/v2/torrents/deleteTags", post(qbit_torrents_delete_tags))
        .route(
            "/api/v2/torrents/setDownloadLimit",
            post(qbit_torrents_set_dl_limit),
        )
        .route(
            "/api/v2/torrents/setUploadLimit",
            post(qbit_torrents_set_ul_limit),
        )
        .route("/api/v2/torrents/topPrio", post(qbit_torrents_top_prio))
        .route("/api/v2/torrents/bottomPrio", post(qbit_torrents_bottom_prio))
        .route(
            "/api/v2/torrents/increasePrio",
            post(qbit_torrents_increase_prio),
        )
        .route(
            "/api/v2/torrents/decreasePrio",
            post(qbit_torrents_decrease_prio),
        )
        .route(
            "/api/v2/torrents/toggleSequentialDownload",
            post(qbit_torrents_toggle_seq),
        )
        .route(
            "/api/v2/torrents/toggleFirstLastPiecePrio",
            post(qbit_torrents_toggle_flp),
        )
        // Native STORM Mobile/Web API
        .route("/api/storm/state", get(storm_state))
        .route("/api/storm/detail/{hash}", get(storm_detail))
        .route("/api/storm/stream", get(storm_stream))
        .route("/api/storm/add", post(storm_add))
        .route("/api/storm/inspect", post(storm_inspect))
        .route("/api/storm/action", post(storm_action))
        .route("/api/storm/settings", post(storm_settings))
        .route("/api/storm/reset-settings", post(storm_reset_settings))
        .route("/api/storm/disk-space", get(storm_disk_space))
        .route("/api/storm/minerva/sync", post(storm_minerva_sync))
        .route(
            "/api/storm/minerva/test",
            post(storm_minerva_test).get(storm_minerva_test),
        )
        .route("/api/storm/reseed/info/{hash}", get(storm_reseed_info))
        .route("/api/storm/reseed/request", post(storm_reseed_request))
        .route("/api/storm/reseed/test-smtp", post(storm_reseed_test_smtp))
        .route(
            "/api/storm/stream-file/{hash}/{file_idx}",
            get(storm_stream_file),
        )
        .route("/api/storm/stats", get(storm_stats))
        .route(
            "/api/storm/network/interfaces",
            get(storm_network_interfaces),
        )
        .route(
            "/api/storm/network/port-check",
            get(storm_network_port_check).post(storm_network_port_check),
        )
        .route("/api/storm/rss", get(storm_rss))
        .route("/api/storm/rss/recommendations", get(storm_rss_recommendations))
        .route(
            "/api/storm/tasks-snapshot/export",
            get(storm_tasks_snapshot_export),
        )
        .route(
            "/api/storm/tasks-snapshot/inspect",
            post(storm_tasks_snapshot_inspect),
        )
        .route(
            "/api/storm/tasks-snapshot/restore",
            post(storm_tasks_snapshot_restore),
        )
        // PC Pairing & LAN Info
        .route("/api/storm/pair/generate", post(storm_pair_generate))
        .route("/api/storm/pair/redeem", post(storm_pair_redeem))
        .route("/api/storm/lan-info", get(storm_lan_info))
        .route("/api/storm/pair/devices", delete(storm_pair_revoke_devices))
        // Remote-PC Hub & Secure Proxy
        .route(
            "/api/remote/profiles",
            get(remote_profiles_list).post(remote_profiles_save),
        )
        .route("/api/remote/profiles/{id}", delete(remote_profiles_delete))
        .route("/api/remote/discover", get(remote_discover))
        .route("/api/remote/connect", post(remote_connect))
        .route("/api/remote/proxy/{profile_id}", any(remote_proxy_root))
        .route(
            "/api/remote/proxy/{profile_id}/{*rest}",
            any(remote_proxy_rest),
        )
        .route("/api/remote/stream/{profile_id}", get(remote_stream))
        .layer(DefaultBodyLimit::max(MAX_UPLOAD_BODY_BYTES))
        .layer(cors)
        .layer(middleware::from_fn(security_headers_middleware))
        .with_state(state)
}

fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, "Forbidden").into_response()
}

fn check_auth(
    state: &WebState,
    peer_ip: SocketAddr,
    headers: &HeaderMap,
    query: Option<&HashMap<String, String>>,
) -> Result<(), Response> {
    if state.is_authorized(peer_ip, headers, query) {
        Ok(())
    } else {
        Err(forbidden())
    }
}

fn extract_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    for hv in headers.get_all(COOKIE) {
        let Ok(raw) = hv.to_str() else {
            continue;
        };
        for part in raw.split(';') {
            let trimmed = part.trim();
            if let Some((k, v)) = trimmed.split_once('=') {
                if k.trim() == name {
                    let val = v.trim();
                    if !val.is_empty() {
                        return Some(val.to_string());
                    }
                }
            }
        }
    }
    None
}

// ============================================================================
// Public Static & PWA Endpoints
// ============================================================================

fn fnv1a_64_etag(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("\"{}-{}-{h:016x}\"", env!("CARGO_PKG_VERSION"), bytes.len())
}

fn if_none_match_matches(headers: &HeaderMap, etag: &str) -> bool {
    let Some(raw) = headers
        .get(axum::http::header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
    else {
        return false;
    };
    raw.split(',').any(|cand| {
        let t = cand.trim();
        t == "*" || t == etag || t.strip_prefix("W/") == Some(etag)
    })
}

fn serve_embedded_bytes(
    headers: &HeaderMap,
    content_type: &'static str,
    cache_control: &'static str,
    bytes: &'static [u8],
) -> Response {
    let etag = fnv1a_64_etag(bytes);
    if if_none_match_matches(headers, &etag) {
        let mut resp = StatusCode::NOT_MODIFIED.into_response();
        if let Ok(hv) = HeaderValue::from_str(&etag) {
            resp.headers_mut().insert(axum::http::header::ETAG, hv);
        }
        resp.headers_mut().insert(
            axum::http::header::CACHE_CONTROL,
            HeaderValue::from_static(cache_control),
        );
        return resp;
    }
    let mut resp = (StatusCode::OK, bytes).into_response();
    resp.headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
    resp.headers_mut().insert(
        axum::http::header::CACHE_CONTROL,
        HeaderValue::from_static(cache_control),
    );
    if let Ok(hv) = HeaderValue::from_str(&etag) {
        resp.headers_mut().insert(axum::http::header::ETAG, hv);
    }
    resp
}

async fn serve_index(
    State(state): State<Arc<WebState>>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let setting_cookie = if let (Some(ref local_tok), Some(q_tok)) = (&state.local_token, q.get("token")) {
        if ct_eq_str(q_tok.trim(), local_tok) {
            Some(state.create_session())
        } else {
            None
        }
    } else {
        None
    };

    let etag = fnv1a_64_etag(MOBILE_HTML.as_bytes());
    if setting_cookie.is_none() && if_none_match_matches(&headers, &etag) {
        let mut resp = StatusCode::NOT_MODIFIED.into_response();
        if let Ok(hv) = HeaderValue::from_str(&etag) {
            resp.headers_mut().insert(axum::http::header::ETAG, hv);
        }
        resp.headers_mut().insert(
            axum::http::header::CACHE_CONTROL,
            HeaderValue::from_static("no-cache"),
        );
        return resp;
    }

    let mut resp = Html(MOBILE_HTML).into_response();
    resp.headers_mut().insert(
        axum::http::header::CACHE_CONTROL,
        HeaderValue::from_static("no-cache"),
    );
    if let Ok(hv) = HeaderValue::from_str(&etag) {
        resp.headers_mut().insert(axum::http::header::ETAG, hv);
    }
    if let Some(sid) = setting_cookie {
        let cookie = format!("SID={sid}; Path=/; HttpOnly; SameSite=Lax");
        if let Ok(hv) = HeaderValue::from_str(&cookie) {
            resp.headers_mut().insert(SET_COOKIE, hv);
        }
    }
    resp
}

async fn serve_fonts_css(headers: HeaderMap) -> Response {
    serve_embedded_bytes(
        &headers,
        "text/css; charset=utf-8",
        "public, max-age=31536000, immutable",
        crate::embedded_fonts::UI_FONTS_CSS.as_bytes(),
    )
}

async fn serve_font_file(headers: HeaderMap, AxumPath(name): AxumPath<String>) -> Response {
    let key = format!("/fonts/{name}");
    if let Some(bytes) = crate::embedded_fonts::get_font(&key) {
        serve_embedded_bytes(
            &headers,
            "font/woff2",
            "public, max-age=31536000, immutable",
            bytes,
        )
    } else {
        StatusCode::NOT_FOUND.into_response()
    }
}

async fn serve_css(headers: HeaderMap) -> Response {
    serve_embedded_bytes(
        &headers,
        "text/css; charset=utf-8",
        "public, max-age=3600, must-revalidate",
        MOBILE_CSS.as_bytes(),
    )
}

async fn serve_js(headers: HeaderMap) -> Response {
    serve_embedded_bytes(
        &headers,
        "application/javascript; charset=utf-8",
        "public, max-age=3600, must-revalidate",
        MOBILE_JS.as_bytes(),
    )
}

async fn serve_i18n(headers: HeaderMap) -> Response {
    serve_embedded_bytes(
        &headers,
        "application/javascript; charset=utf-8",
        "public, max-age=3600, must-revalidate",
        I18N_JS.as_bytes(),
    )
}

async fn serve_uniform_icon_grid_js(headers: HeaderMap) -> Response {
    serve_embedded_bytes(
        &headers,
        "application/javascript; charset=utf-8",
        "public, max-age=3600, must-revalidate",
        UNIFORM_ICON_GRID_JS.as_bytes(),
    )
}

async fn serve_guide_js(headers: HeaderMap) -> Response {
    serve_embedded_bytes(
        &headers,
        "application/javascript; charset=utf-8",
        "public, max-age=3600, must-revalidate",
        embedded_guide::UI_GUIDE_JS.as_bytes(),
    )
}

async fn serve_storm_prism_css(headers: HeaderMap) -> Response {
    serve_embedded_bytes(
        &headers,
        "text/css; charset=utf-8",
        "public, max-age=3600, must-revalidate",
        STORM_PRISM_CSS.as_bytes(),
    )
}

async fn serve_storm_prism_runtime_js(headers: HeaderMap) -> Response {
    serve_embedded_bytes(
        &headers,
        "application/javascript; charset=utf-8",
        "public, max-age=3600, must-revalidate",
        STORM_PRISM_RUNTIME_JS.as_bytes(),
    )
}

async fn serve_icon(headers: HeaderMap) -> Response {
    serve_embedded_bytes(
        &headers,
        "image/png",
        "public, max-age=3600, must-revalidate",
        ICON_128_PNG,
    )
}

async fn serve_guide_main(headers: HeaderMap) -> Response {
    serve_embedded_bytes(
        &headers,
        "image/png",
        "public, max-age=3600, must-revalidate",
        GUIDE_MAIN_PNG,
    )
}

async fn serve_guide_add(headers: HeaderMap) -> Response {
    serve_embedded_bytes(
        &headers,
        "image/png",
        "public, max-age=3600, must-revalidate",
        GUIDE_ADD_PNG,
    )
}

async fn serve_guide_stats(headers: HeaderMap) -> Response {
    serve_embedded_bytes(
        &headers,
        "image/png",
        "public, max-age=3600, must-revalidate",
        GUIDE_STATS_PNG,
    )
}

async fn serve_guide_settings(headers: HeaderMap) -> Response {
    serve_embedded_bytes(
        &headers,
        "image/png",
        "public, max-age=3600, must-revalidate",
        GUIDE_SETTINGS_PNG,
    )
}

async fn serve_manifest(headers: HeaderMap) -> Response {
    let manifest = serde_json::json!({
        "name": "STORM TORRENT",
        "short_name": "STORM",
        "description": "STORM TORRENT Remote & Mobile Control",
        "start_url": "/",
        "display": "standalone",
        "background_color": "#141026",
        "theme_color": "#8B5CF6",
        "icons": [
            {
                "src": "/icon.png",
                "sizes": "128x128",
                "type": "image/png",
                "purpose": "any maskable"
            }
        ]
    });
    let body = manifest.to_string();
    let etag = fnv1a_64_etag(body.as_bytes());
    if if_none_match_matches(&headers, &etag) {
        let mut resp = StatusCode::NOT_MODIFIED.into_response();
        if let Ok(hv) = HeaderValue::from_str(&etag) {
            resp.headers_mut().insert(axum::http::header::ETAG, hv);
        }
        resp.headers_mut().insert(
            axum::http::header::CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=3600, must-revalidate"),
        );
        return resp;
    }
    let mut resp = (StatusCode::OK, body).into_response();
    resp.headers_mut().insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/manifest+json; charset=utf-8"),
    );
    resp.headers_mut().insert(
        axum::http::header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=3600, must-revalidate"),
    );
    if let Ok(hv) = HeaderValue::from_str(&etag) {
        resp.headers_mut().insert(axum::http::header::ETAG, hv);
    }
    resp
}

fn record_web_activity(
    state: &WebState,
    peer_ip: SocketAddr,
    headers: &HeaderMap,
    endpoint: &str,
) {
    let origin_or_referer = headers
        .get(axum::http::header::ORIGIN)
        .or_else(|| headers.get(axum::http::header::REFERER))
        .and_then(|hv| hv.to_str().ok());
    let ua = headers
        .get(axum::http::header::USER_AGENT)
        .and_then(|hv| hv.to_str().ok());
    state
        .engine
        .record_web_api_activity(peer_ip.ip(), endpoint, origin_or_referer, ua);
}

async fn storm_info(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> impl IntoResponse {
    record_web_activity(&state, peer_ip, &headers, "storm_info");
    let auth_required =
        state.auth_required_for(peer_ip) && !state.is_authorized(peer_ip, &headers, None);
    let (web_port, pairing_enabled) = {
        let s = state.engine.settings.read().unwrap_or_else(|e| e.into_inner());
        (s.web_port, s.web_enabled && s.web_allow_lan)
    };
    let (host_name, lan_ip) = tokio::task::spawn_blocking(|| {
        (detect_host_name(), storage::get_lan_ip().unwrap_or_default())
    })
    .await
    .unwrap_or_else(|_| (String::new(), String::new()));
    Json(serde_json::json!({
        "app": "STORM TORRENT",
        "version": env!("CARGO_PKG_VERSION"),
        "qbit_api": "2.11.2",
        "engine": "librqbit",
        "minerva_compatible": true,
        "auth_required": auth_required,
        "host_name": host_name,
        "lan_ip": lan_ip,
        "web_port": web_port,
        "pairing_enabled": pairing_enabled
    }))
}

#[derive(Deserialize, Default)]
struct LoginForm {
    #[serde(default)]
    username: String,
    #[serde(default)]
    password: String,
    #[serde(default)]
    pin: String,
}

async fn qbit_auth_login(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let now = Instant::now();
    let client_ip = peer_ip.ip();
    if state.is_login_rate_limited(client_ip, now) {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            "Too many failed login attempts. Try again later.",
        )
            .into_response();
    }

    let form: LoginForm = if let Ok(parsed) = serde_json::from_slice::<LoginForm>(&body) {
        parsed
    } else {
        let map = parse_urlencoded_map(&body);
        LoginForm {
            username: map.get("username").cloned().unwrap_or_default(),
            password: map.get("password").cloned().unwrap_or_default(),
            pin: map.get("pin").cloned().unwrap_or_default(),
        }
    };

    if state.verify_login(&form.username, &form.password, &form.pin) {
        state.reset_login_failures(client_ip);
        record_web_activity(&state, peer_ip, &headers, "v2_login");
        let token = state.create_session();
        let cookie = format!("SID={token}; Path=/; HttpOnly; SameSite=Lax");
        let mut resp = (StatusCode::OK, "Ok.").into_response();
        if let Ok(hv) = HeaderValue::from_str(&cookie) {
            resp.headers_mut().insert(SET_COOKIE, hv);
        }
        resp
    } else {
        state.record_login_failure(client_ip, now);
        (StatusCode::OK, "Fails.").into_response()
    }
}

async fn qbit_auth_logout(
    State(state): State<Arc<WebState>>,
    headers: HeaderMap,
) -> Response {
    if let Some(sid) = extract_cookie(&headers, "SID") {
        state.remove_session(&sid);
    }
    let mut resp = (StatusCode::OK, "Ok.").into_response();
    resp.headers_mut().insert(
        SET_COOKIE,
        HeaderValue::from_static("SID=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax"),
    );
    resp
}

async fn storm_open_arg(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if !peer_ip.ip().is_loopback() {
        return forbidden();
    }
    let Some(expected_tok) = expected_ipc_token() else {
        return forbidden();
    };
    let provided_tok = headers
        .get("x-storm-ipc-token")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .unwrap_or("");
    if !is_valid_ipc_token(provided_tok) || !ct_eq_str(provided_tok, &expected_tok) {
        return forbidden();
    }

    let arg = if !body.is_empty() {
        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&body) {
            v.get("arg")
                .and_then(|x| x.as_str())
                .unwrap_or_default()
                .trim()
                .to_string()
        } else {
            let map = parse_urlencoded_map(&body);
            if let Some(a) = map.get("arg") {
                a.trim().to_string()
            } else {
                String::from_utf8_lossy(&body).trim().to_string()
            }
        }
    } else {
        query
            .get("arg")
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };

    if let Some(cb) = &state.on_external_arg {
        cb(arg.clone());
    }
    Json(serde_json::json!({
        "ok": true,
        "show": true,
        "has_arg": !arg.is_empty(),
    }))
    .into_response()
}

// ============================================================================
// qBittorrent WebUI v2 API (/api/v2/*)
// ============================================================================

async fn qbit_app_version(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    record_web_activity(&state, peer_ip, &headers, "v2_version");
    env!("CARGO_PKG_VERSION").into_response()
}

async fn qbit_webapi_version(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    "2.11.2".into_response()
}

async fn qbit_default_save_path(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let dir = state
        .engine
        .settings
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .download_dir
        .clone();
    dir.into_response()
}

async fn qbit_app_preferences(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let s = state
        .engine
        .settings
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    Json(serde_json::json!({
        "queueing_enabled": s.queueing_enabled,
        "max_active_downloads": s.max_active_downloads,
        "max_active_uploads": s.max_active_uploads,
        "max_active_torrents": s.max_active_torrents,
        "dl_limit": (s.dl_limit_kib as u64) * 1024,
        "up_limit": (s.up_limit_kib as u64) * 1024,
        "alt_dl_limit": (s.alt_dl_limit_kib as u64) * 1024,
        "alt_up_limit": (s.alt_up_limit_kib as u64) * 1024,
        "save_path": s.download_dir,
        "dht": s.enable_dht,
        "pex": s.enable_pex,
        "lsd": s.enable_lsd,
        "upnp": s.enable_upnp,
        "listen_port": s.listen_port
    }))
    .into_response()
}

async fn qbit_set_preferences(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }

    let form_map = parse_urlencoded_map(&body);
    let raw_json = if let Some(j) = form_map.get("json") {
        j.clone()
    } else {
        String::from_utf8_lossy(&body).to_string()
    };

    let Ok(patch) = serde_json::from_str::<serde_json::Value>(&raw_json) else {
        return (StatusCode::BAD_REQUEST, "Invalid preferences JSON").into_response();
    };

    let mut s = state
        .engine
        .settings
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let prev_port = s.web_port;
    let prev_lan = s.web_allow_lan;
    let prev_enabled = s.web_enabled;

    if let Some(v) = patch.get("queueing_enabled").and_then(|x| x.as_bool()) {
        s.queueing_enabled = v;
    }
    if let Some(v) = patch.get("max_active_downloads").and_then(|x| x.as_u64()) {
        s.max_active_downloads = v as u32;
    }
    if let Some(v) = patch.get("max_active_uploads").and_then(|x| x.as_u64()) {
        s.max_active_uploads = v as u32;
    }
    if let Some(v) = patch.get("max_active_torrents").and_then(|x| x.as_u64()) {
        s.max_active_torrents = v as u32;
    }
    if let Some(v) = patch.get("dl_limit").and_then(|x| x.as_u64()) {
        s.dl_limit_kib = bps_to_kib_nonzero(v);
    }
    if let Some(v) = patch.get("up_limit").and_then(|x| x.as_u64()) {
        s.up_limit_kib = bps_to_kib_nonzero(v);
    }
    if let Some(v) = patch.get("alt_dl_limit").and_then(|x| x.as_u64()) {
        s.alt_dl_limit_kib = bps_to_kib_nonzero(v);
    }
    if let Some(v) = patch.get("alt_up_limit").and_then(|x| x.as_u64()) {
        s.alt_up_limit_kib = bps_to_kib_nonzero(v);
    }
    if let Some(v) = patch.get("save_path").and_then(|x| x.as_str()) {
        let trimmed = v.trim();
        if !peer_ip.ip().is_loopback() {
            return forbidden();
        }
        if crate::network_guard::is_unc_path(trimmed) {
            return forbidden();
        }
        s.download_dir = trimmed.to_string();
    }
    if let Some(v) = patch.get("dht").and_then(|x| x.as_bool()) {
        s.enable_dht = v;
    }
    if let Some(v) = patch.get("pex").and_then(|x| x.as_bool()) {
        s.enable_pex = v;
    }
    if let Some(v) = patch.get("lsd").and_then(|x| x.as_bool()) {
        s.enable_lsd = v;
    }
    if let Some(v) = patch.get("upnp").and_then(|x| x.as_bool()) {
        s.enable_upnp = v;
    }
    if let Some(v) = patch.get("listen_port").and_then(|x| x.as_u64()) {
        s.listen_port = v.clamp(0, u16::MAX as u64) as u16;
    }

    let need_restart =
        s.web_port != prev_port || s.web_allow_lan != prev_lan || s.web_enabled != prev_enabled;
    if let Err(err) = state.engine.update_settings(s) {
        return (StatusCode::INTERNAL_SERVER_ERROR, format!("{err:#}")).into_response();
    }
    if need_restart {
        state.trigger_restart();
    }
    (StatusCode::OK, "").into_response()
}

fn bps_to_kib_nonzero(bps: u64) -> u32 {
    if bps == 0 {
        0
    } else {
        ((bps + 1023) / 1024).min(u32::MAX as u64) as u32
    }
}

async fn qbit_transfer_info(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let full = state.engine.build_full_state();
    let dl_limit_kib = if full.settings.alt_speed_enabled {
        full.settings.alt_dl_limit_kib
    } else {
        full.settings.dl_limit_kib
    };
    let up_limit_kib = if full.settings.alt_speed_enabled {
        full.settings.alt_up_limit_kib
    } else {
        full.settings.up_limit_kib
    };
    Json(serde_json::json!({
        "dl_info_speed": full.total_dl_bps,
        "dl_info_data": full.session_downloaded_bytes,
        "up_info_speed": full.total_up_bps,
        "up_info_data": full.session_uploaded_bytes,
        "dl_rate_limit": (dl_limit_kib as u64) * 1024,
        "up_rate_limit": (up_limit_kib as u64) * 1024,
        "dht_nodes": full.dht_nodes,
        "connection_status": "connected"
    }))
    .into_response()
}

async fn qbit_speed_limits_mode(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let alt = state
        .engine
        .settings
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .alt_speed_enabled;
    if alt { "1" } else { "0" }.into_response()
}

async fn qbit_toggle_speed_limits_mode(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let _ = state.engine.toggle_alt_speed();
    (StatusCode::OK, "").into_response()
}

async fn qbit_set_global_dl_limit(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let limit = form
        .get("limit")
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);
    state.engine.set_global_limits(Some(limit), None);
    (StatusCode::OK, "").into_response()
}

async fn qbit_set_global_ul_limit(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let limit = form
        .get("limit")
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);
    state.engine.set_global_limits(None, Some(limit));
    (StatusCode::OK, "").into_response()
}

#[derive(Serialize)]
struct QbitTorrentInfo {
    hash: String,
    name: String,
    size: u64,
    progress: f64,
    dlspeed: u64,
    upspeed: u64,
    eta: u64,
    state: String,
    save_path: String,
    num_seeds: u32,
    num_complete: u32,
    num_leechs: u32,
    num_incomplete: u32,
    ratio: f64,
    added_on: i64,
    completion_on: i64,
    downloaded: u64,
    uploaded: u64,
    priority: i32,
    category: String,
    tags: String,
    seq_dl: bool,
    f_l_piece_prio: bool,
    force_start: bool,
    dl_limit: u64,
    up_limit: u64,
}

impl From<&TorrentView> for QbitTorrentInfo {
    fn from(t: &TorrentView) -> Self {
        Self {
            hash: t.hash.clone(),
            name: t.name.clone(),
            size: t.size_bytes,
            progress: t.progress,
            dlspeed: t.dl_speed_bps,
            upspeed: t.up_speed_bps,
            eta: t.eta_secs.unwrap_or(8_640_000),
            state: t.state.clone(),
            save_path: t.save_path.clone(),
            num_seeds: t.seeds_connected,
            num_complete: t.seeds_total,
            num_leechs: t.peers_connected.saturating_sub(t.seeds_connected),
            num_incomplete: t.peers_total.saturating_sub(t.seeds_total),
            ratio: t.ratio,
            added_on: t.added_on,
            completion_on: t.completed_on,
            downloaded: t.downloaded_bytes,
            uploaded: t.uploaded_bytes,
            priority: t.priority,
            category: t.category.clone(),
            tags: t.tags.join(", "),
            seq_dl: t.sequential,
            f_l_piece_prio: t.first_last_piece,
            force_start: t.force_start,
            dl_limit: t.dl_limit_bps,
            up_limit: t.up_limit_bps,
        }
    }
}

fn matches_qbit_filter(t: &TorrentView, filter: &str) -> bool {
    match filter.trim().to_ascii_lowercase().as_str() {
        "" | "all" => true,
        "downloading" => matches!(
            t.state.as_str(),
            "downloading"
                | "forcedDL"
                | "stalledDL"
                | "metaDL"
                | "queuedDL"
                | "checking"
                | "checkingDL"
                | "checkingResumeData"
        ),
        "seeding" => matches!(t.state.as_str(), "uploading" | "forcedUP" | "stalledUP"),
        "completed" => t.progress >= 1.0 - f64::EPSILON || t.completed_on > 0,
        "paused" | "stopped" => matches!(t.state.as_str(), "pausedDL" | "pausedUP"),
        "active" => t.dl_speed_bps > 0 || t.up_speed_bps > 0,
        "inactive" => t.dl_speed_bps == 0 && t.up_speed_bps == 0,
        "resumed" => !matches!(t.state.as_str(), "pausedDL" | "pausedUP"),
        "stalled" => matches!(t.state.as_str(), "stalledDL" | "stalledUP"),
        "stalled_downloading" => t.state == "stalledDL",
        "stalled_uploading" => t.state == "stalledUP",
        "errored" | "error" => t.state == "error",
        _ => true,
    }
}

async fn qbit_torrents_info(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    record_web_activity(&state, peer_ip, &headers, "v2_torrents");

    let hash_filter: Option<HashSet<String>> = q.get("hashes").and_then(|raw| {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("all") {
            None
        } else {
            Some(
                trimmed
                    .split(['|', ','])
                    .map(|s| s.trim().to_ascii_lowercase())
                    .filter(|s| !s.is_empty())
                    .collect(),
            )
        }
    });
    let cat_filter = q.get("category").map(|s| s.as_str());
    let state_filter = q.get("filter").map(|s| s.as_str()).unwrap_or("all");

    let torrents = state.engine.get_torrents_view();
    let list: Vec<QbitTorrentInfo> = torrents
        .iter()
        .filter(|t| {
            if let Some(set) = &hash_filter {
                if !set.contains(&t.hash.to_ascii_lowercase()) {
                    return false;
                }
            }
            if let Some(cat) = cat_filter {
                if t.category != cat {
                    return false;
                }
            }
            matches_qbit_filter(t, state_filter)
        })
        .map(QbitTorrentInfo::from)
        .collect();

    Json(list).into_response()
}

async fn qbit_torrents_properties(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let Some(hash) = q.get("hash").map(|s| s.trim()).filter(|s| !s.is_empty()) else {
        return (StatusCode::BAD_REQUEST, "Missing hash").into_response();
    };
    let Some(detail) = state.engine.get_torrent_detail(hash) else {
        return (StatusCode::NOT_FOUND, "Torrent not found").into_response();
    };
    let t = &detail.torrent;
    let now = chrono::Utc::now().timestamp();
    let elapsed = if t.added_on > 0 {
        (now - t.added_on).max(0)
    } else {
        0
    };
    let max_peers = state
        .engine
        .settings
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .max_peers_per_torrent;

    Json(serde_json::json!({
        "save_path": t.save_path,
        "creation_date": detail.creation_date.unwrap_or(-1),
        "piece_size": t.piece_length,
        "comment": detail.comment.unwrap_or_default(),
        "total_wasted": 0,
        "total_uploaded": t.uploaded_bytes,
        "total_uploaded_session": t.uploaded_bytes,
        "total_downloaded": t.downloaded_bytes,
        "total_downloaded_session": t.downloaded_bytes,
        "up_limit": t.up_limit_bps,
        "dl_limit": t.dl_limit_bps,
        "time_elapsed": elapsed,
        "seeding_time": t.seed_time_secs,
        "nb_connections": t.peers_connected,
        "nb_connections_limit": max_peers,
        "share_ratio": t.ratio,
        "addition_date": t.added_on,
        "completion_date": if t.completed_on > 0 { t.completed_on } else { -1 },
        "created_by": detail.created_by.unwrap_or_default(),
        "dl_speed_avg": t.dl_speed_bps,
        "dl_speed": t.dl_speed_bps,
        "eta": t.eta_secs.unwrap_or(8_640_000),
        "last_seen": now,
        "peers": t.peers_connected,
        "peers_total": t.peers_total,
        "pieces_have": t.pieces_completed,
        "pieces_num": t.pieces_count,
        "reannounce": 0,
        "seeds": t.seeds_connected,
        "seeds_total": t.seeds_total,
        "total_size": t.size_bytes,
        "up_speed_avg": t.up_speed_bps,
        "up_speed": t.up_speed_bps,
        "is_private": detail.private
    }))
    .into_response()
}

async fn qbit_torrents_files(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let Some(hash) = q.get("hash").map(|s| s.trim()).filter(|s| !s.is_empty()) else {
        return (StatusCode::BAD_REQUEST, "Missing hash").into_response();
    };
    let Some(detail) = state.engine.get_torrent_detail(hash) else {
        return (StatusCode::NOT_FOUND, "Torrent not found").into_response();
    };
    let files: Vec<serde_json::Value> = detail
        .files
        .into_iter()
        .map(|f| {
            serde_json::json!({
                "index": f.index,
                "name": f.relative_path,
                "size": f.size_bytes,
                "progress": f.progress,
                "priority": f.priority,
                "is_seed": f.progress >= 1.0 - f64::EPSILON,
                "availability": f.progress
            })
        })
        .collect();
    Json(files).into_response()
}

async fn qbit_torrents_trackers(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let Some(hash) = q.get("hash").map(|s| s.trim()).filter(|s| !s.is_empty()) else {
        return (StatusCode::BAD_REQUEST, "Missing hash").into_response();
    };
    let Some(detail) = state.engine.get_torrent_detail(hash) else {
        return (StatusCode::NOT_FOUND, "Torrent not found").into_response();
    };
    let trackers: Vec<serde_json::Value> = detail
        .trackers
        .into_iter()
        .map(|tr| {
            let status_code = match tr.status.as_str() {
                "disabled" | "paused" => 0,
                "queued" => 1,
                "working" => 2,
                "updating" => 3,
                _ => 4,
            };
            serde_json::json!({
                "tier": tr.tier,
                "url": tr.url,
                "status": status_code,
                "msg": tr.error.unwrap_or(tr.message),
                "num_seeds": tr.seeds,
                "num_peers": tr.peers,
                "num_downloaded": 0
            })
        })
        .collect();
    Json(trackers).into_response()
}

async fn qbit_torrents_peers(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let Some(hash) = q.get("hash").map(|s| s.trim()).filter(|s| !s.is_empty()) else {
        return (StatusCode::BAD_REQUEST, "Missing hash").into_response();
    };
    let Some(detail) = state.engine.get_torrent_detail(hash) else {
        return (StatusCode::NOT_FOUND, "Torrent not found").into_response();
    };
    let mut peers_map = serde_json::Map::new();
    for p in detail.peers {
        let (ip, port) = split_ip_port(&p.address);
        peers_map.insert(
            p.address.clone(),
            serde_json::json!({
                "ip": ip,
                "port": port,
                "client": p.client,
                "country": p.country,
                "flags": p.flags,
                "progress": p.progress,
                "dl_speed": p.dl_speed_bps,
                "up_speed": p.up_speed_bps,
                "downloaded": p.downloaded_bytes,
                "uploaded": p.uploaded_bytes,
                "connection": p.state
            }),
        );
    }
    Json(serde_json::json!({
        "full_update": true,
        "peers": peers_map,
        "show_flags": true
    }))
    .into_response()
}

fn split_ip_port(addr: &str) -> (String, u16) {
    if let Ok(sock) = addr.parse::<SocketAddr>() {
        return (sock.ip().to_string(), sock.port());
    }
    if let Some((h, p)) = addr.rsplit_once(':') {
        return (h.to_string(), p.parse().unwrap_or(0));
    }
    (addr.to_string(), 0)
}

async fn qbit_torrents_piece_states(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let Some(hash) = q.get("hash").map(|s| s.trim()).filter(|s| !s.is_empty()) else {
        return (StatusCode::BAD_REQUEST, "Missing hash").into_response();
    };
    let pieces = state.engine.get_piece_states(hash);
    Json(pieces).into_response()
}

async fn qbit_torrents_categories(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let meta = state.engine.meta.read().unwrap_or_else(|e| e.into_inner());
    let mut map = serde_json::Map::new();
    for (name, cat) in &meta.categories {
        map.insert(
            name.clone(),
            serde_json::json!({
                "name": cat.name,
                "savePath": cat.save_path
            }),
        );
    }
    Json(serde_json::Value::Object(map)).into_response()
}

async fn qbit_torrents_tags(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let tags = state
        .engine
        .meta
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .tags
        .clone();
    Json(tags).into_response()
}

fn parse_bool_str(val: &str) -> bool {
    matches!(
        val.trim().to_ascii_lowercase().as_str(),
        "true" | "1" | "yes" | "on"
    )
}

fn build_qbit_add_req(fields: &HashMap<String, String>) -> (Vec<String>, AddTorrentRequest) {
    let urls: Vec<String> = fields
        .get("urls")
        .map(|raw| {
            raw.lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect()
        })
        .unwrap_or_default();

    let paused = fields.get("paused").is_some_and(|v| parse_bool_str(v))
        || fields.get("stopped").is_some_and(|v| parse_bool_str(v));

    let save_path = fields
        .get("savepath")
        .or_else(|| fields.get("save_path"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let rename = fields
        .get("rename")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let category = fields
        .get("category")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let tags: Vec<String> = fields
        .get("tags")
        .map(|raw| {
            raw.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();

    let sequential = fields
        .get("sequentialDownload")
        .or_else(|| fields.get("sequential"))
        .is_some_and(|v| parse_bool_str(v));

    let first_last_piece = fields
        .get("firstLastPiecePrio")
        .or_else(|| fields.get("first_last_piece"))
        .is_some_and(|v| parse_bool_str(v));

    let skip_checking = fields
        .get("skip_checking")
        .is_some_and(|v| parse_bool_str(v));

    let content_layout = fields
        .get("contentLayout")
        .or_else(|| fields.get("content_layout"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let flatten_files = fields
        .get("flatten_files")
        .or_else(|| fields.get("flattenFiles"))
        .is_some_and(|v| parse_bool_str(v))
        || content_layout
            .as_deref()
            .is_some_and(|s| s.eq_ignore_ascii_case("Flatten"));

    let stop_condition = fields
        .get("stopCondition")
        .or_else(|| fields.get("stop_condition"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let temp_path = fields
        .get("tempPath")
        .or_else(|| fields.get("temp_path"))
        .or_else(|| fields.get("downloadPath"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let add_to_top_of_queue = fields
        .get("addToTopOfQueue")
        .or_else(|| fields.get("add_to_top_of_queue"))
        .is_some_and(|v| parse_bool_str(v));

    let req = AddTorrentRequest {
        urls: urls.clone(),
        save_path,
        paused,
        rename,
        category,
        tags,
        only_files: None,
        sequential,
        first_last_piece,
        extra_trackers: Vec::new(),
        skip_checking,
        content_layout,
        stop_condition,
        temp_path,
        add_to_top_of_queue,
        renamed_files: HashMap::new(),
        file_priorities: HashMap::new(),
        web_seeds: Vec::new(),
        flatten_files,
    };
    (urls, req)
}

async fn qbit_torrents_add(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    req: axum::extract::Request,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }

    let content_type = headers
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();

    let mut fields: HashMap<String, String> = HashMap::new();
    let mut torrent_files: Vec<Vec<u8>> = Vec::new();

    if content_type.starts_with("multipart/form-data") {
        let Ok(mut mp) = <Multipart as axum::extract::FromRequest<Arc<WebState>>>::from_request(
            req, &state,
        )
        .await
        else {
            return (StatusCode::BAD_REQUEST, "Invalid multipart payload").into_response();
        };

        while let Ok(Some(field)) = mp.next_field().await {
            let name = field.name().unwrap_or_default().to_string();
            let has_filename = field.file_name().is_some();
            if name == "torrents" || name == "torrent" || name == "file" || has_filename {
                if let Ok(bytes) = field.bytes().await {
                    if !bytes.is_empty() {
                        torrent_files.push(bytes.to_vec());
                    }
                }
            } else if let Ok(text) = field.text().await {
                fields.insert(name, text);
            }
        }
    } else {
        let Ok(body) =
            <Bytes as axum::extract::FromRequest<Arc<WebState>>>::from_request(req, &state).await
        else {
            return (StatusCode::BAD_REQUEST, "Failed to read body").into_response();
        };
        fields = parse_urlencoded_map(&body);
    }

    let (urls, add_req) = build_qbit_add_req(&fields);
    if !peer_ip.ip().is_loopback()
        && (add_req
            .save_path
            .as_deref()
            .is_some_and(crate::network_guard::is_unc_path)
            || add_req
                .temp_path
                .as_deref()
                .is_some_and(crate::network_guard::is_unc_path))
    {
        return forbidden();
    }
    if urls.is_empty() && torrent_files.is_empty() {
        return (StatusCode::BAD_REQUEST, "Fails.").into_response();
    }

    for bytes in torrent_files {
        if let Err(err) = state.engine.add_torrent_bytes(bytes, add_req.clone()).await {
            state
                .engine
                .log("warn", format!("qBit /torrents/add bytes failed: {err:#}"));
        }
    }
    for url in urls {
        if let Err(err) = state.engine.add_torrent_url(&url, add_req.clone()).await {
            state
                .engine
                .log("warn", format!("qBit /torrents/add URL failed: {err:#}"));
        }
    }

    (StatusCode::OK, "Ok.").into_response()
}

fn parse_urlencoded_map(bytes: &[u8]) -> HashMap<String, String> {
    url::form_urlencoded::parse(bytes)
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect()
}

async fn read_form_map(
    q: HashMap<String, String>,
    body: Bytes,
) -> HashMap<String, String> {
    let mut map = q;
    for (k, v) in parse_urlencoded_map(&body) {
        map.insert(k, v);
    }
    map
}

fn resolve_qbit_hashes(engine: &TorrentEngine, raw: &str) -> Vec<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    if trimmed.eq_ignore_ascii_case("all") {
        return engine
            .get_torrents_view()
            .into_iter()
            .map(|t| t.hash)
            .collect();
    }
    trimmed
        .split(['|', ','])
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect()
}

async fn qbit_torrents_pause(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    let _ = state.engine.pause(&hashes).await;
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_resume(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    let _ = state.engine.resume(&hashes).await;
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_delete(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    let delete_files = form
        .get("deleteFiles")
        .is_some_and(|v| parse_bool_str(v));
    let _ = state.engine.delete(&hashes, delete_files).await;
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_recheck(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    let _ = state.engine.recheck(&hashes).await;
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_reannounce(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    let _ = state.engine.reannounce(&hashes).await;
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_rename(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hash = form
        .get("hash")
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let name = form.get("name").cloned().unwrap_or_default();
    let engine = Arc::clone(&state.engine);
    match tokio::task::spawn_blocking(move || engine.rename_torrent(&hash, &name)).await {
        Ok(Ok(())) => (StatusCode::OK, "").into_response(),
        Ok(Err(err)) => (StatusCode::NOT_FOUND, format!("{err:#}")).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, format!("{err}")).into_response(),
    }
}

async fn qbit_torrents_rename_file(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hash = form
        .get("hash")
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let old_path = form.get("oldPath").cloned().unwrap_or_default();
    let new_path = form.get("newPath").cloned().unwrap_or_default();
    let engine = Arc::clone(&state.engine);
    match tokio::task::spawn_blocking(move || engine.rename_file(&hash, &old_path, &new_path)).await
    {
        Ok(Ok(())) => (StatusCode::OK, "").into_response(),
        Ok(Err(err)) => (StatusCode::BAD_REQUEST, format!("{err:#}")).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, format!("{err}")).into_response(),
    }
}

async fn qbit_torrents_rename_folder(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hash = form
        .get("hash")
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let old_path = form.get("oldPath").cloned().unwrap_or_default();
    let new_path = form.get("newPath").cloned().unwrap_or_default();
    let engine = Arc::clone(&state.engine);
    match tokio::task::spawn_blocking(move || engine.rename_folder(&hash, &old_path, &new_path))
        .await
    {
        Ok(Ok(())) => (StatusCode::OK, "").into_response(),
        Ok(Err(err)) => (StatusCode::BAD_REQUEST, format!("{err:#}")).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, format!("{err}")).into_response(),
    }
}

async fn qbit_torrents_file_prio(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hash = form.get("hash").map(|s| s.trim()).unwrap_or_default();
    let ids: Vec<usize> = form
        .get("id")
        .map(|raw| {
            raw.split(['|', ','])
                .filter_map(|s| s.trim().parse::<usize>().ok())
                .collect()
        })
        .unwrap_or_default();
    let priority = form
        .get("priority")
        .and_then(|s| s.trim().parse::<u8>().ok())
        .unwrap_or(1);
    match state.engine.set_file_priorities(hash, &ids, priority).await {
        Ok(()) => (StatusCode::OK, "").into_response(),
        Err(err) => (StatusCode::BAD_REQUEST, format!("{err:#}")).into_response(),
    }
}

async fn qbit_torrents_add_trackers(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hash = form.get("hash").map(|s| s.trim()).unwrap_or_default();
    let urls: Vec<String> = form
        .get("urls")
        .map(|raw| {
            raw.lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect()
        })
        .unwrap_or_default();
    state.engine.add_trackers(hash, &urls);
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_set_force_start(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    let value = form.get("value").is_some_and(|v| parse_bool_str(v));
    state.engine.set_force_start(&hashes, value).await;
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_set_location(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    let location = form.get("location").cloned().unwrap_or_default();
    if !peer_ip.ip().is_loopback() && crate::network_guard::is_unc_path(&location) {
        return forbidden();
    }
    let engine = Arc::clone(&state.engine);
    match tokio::task::spawn_blocking(move || engine.set_location(&hashes, &location)).await {
        Ok(Ok(())) => (StatusCode::OK, "").into_response(),
        Ok(Err(err)) => (StatusCode::BAD_REQUEST, format!("{err:#}")).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, format!("{err}")).into_response(),
    }
}

async fn qbit_torrents_set_category(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    let category = form.get("category").map(|s| s.as_str()).unwrap_or_default();
    state.engine.set_category(&hashes, category);
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_create_category(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let category = form.get("category").map(|s| s.as_str()).unwrap_or_default();
    let save_path = form.get("savePath").map(|s| s.as_str()).unwrap_or_default();
    if !peer_ip.ip().is_loopback() && crate::network_guard::is_unc_path(save_path) {
        return forbidden();
    }
    state.engine.create_category(category, save_path);
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_remove_categories(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    if let Some(raw) = form.get("categories") {
        for cat in raw.lines().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            state.engine.delete_category(cat);
        }
    }
    (StatusCode::OK, "").into_response()
}

fn parse_comma_tags(raw: Option<&str>) -> Vec<String> {
    raw.unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

async fn qbit_torrents_add_tags(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    let tags = parse_comma_tags(form.get("tags").map(|s| s.as_str()));
    state.engine.add_tags(&hashes, &tags);
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_remove_tags(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    let tags = parse_comma_tags(form.get("tags").map(|s| s.as_str()));
    state.engine.remove_tags(&hashes, &tags);
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_create_tags(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let tags = parse_comma_tags(form.get("tags").map(|s| s.as_str()));
    state.engine.create_tags(&tags);
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_delete_tags(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let tags = parse_comma_tags(form.get("tags").map(|s| s.as_str()));
    state.engine.delete_tags(&tags);
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_set_dl_limit(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    let limit = form
        .get("limit")
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);
    state.engine.set_torrent_limits(&hashes, Some(limit), None);
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_set_ul_limit(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    let limit = form
        .get("limit")
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);
    state.engine.set_torrent_limits(&hashes, None, Some(limit));
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_top_prio(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    state.engine.queue_action(&hashes, "top");
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_bottom_prio(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    state.engine.queue_action(&hashes, "bottom");
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_increase_prio(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    state.engine.queue_action(&hashes, "up");
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_decrease_prio(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    state.engine.queue_action(&hashes, "down");
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_toggle_seq(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    let current: HashMap<String, bool> = state
        .engine
        .get_torrents_view()
        .into_iter()
        .map(|t| (t.hash, t.sequential))
        .collect();
    for h in hashes {
        let cur = current.get(&h).copied().unwrap_or(false);
        state.engine.set_sequential(&[h], !cur);
    }
    (StatusCode::OK, "").into_response()
}

async fn qbit_torrents_toggle_flp(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let form = read_form_map(q, body).await;
    let hashes = resolve_qbit_hashes(
        &state.engine,
        form.get("hashes").map(|s| s.as_str()).unwrap_or_default(),
    );
    let current: HashMap<String, bool> = state
        .engine
        .get_torrents_view()
        .into_iter()
        .map(|t| (t.hash, t.first_last_piece))
        .collect();
    for h in hashes {
        let cur = current.get(&h).copied().unwrap_or(false);
        state.engine.set_first_last_piece(&[h], !cur);
    }
    (StatusCode::OK, "").into_response()
}

// ============================================================================
// Native STORM Mobile/Web API (/api/storm/*)
// ============================================================================

fn compact_state_for_stream(mut full: FullAppState) -> FullAppState {
    full.app_icon_data_uri.clear();
    full.web_qr_svg = None;
    if full.logs.len() > 50 {
        let drop_n = full.logs.len() - 50;
        full.logs.drain(0..drop_n);
    }
    full
}

async fn storm_state(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let full = state.engine.build_full_state();
    Json(full).into_response()
}

async fn storm_detail(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    AxumPath(hash): AxumPath<String>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    match state.engine.get_torrent_detail(&hash) {
        Some(detail) => Json(detail).into_response(),
        None => (StatusCode::NOT_FOUND, "Torrent not found").into_response(),
    }
}

async fn storm_reseed_info(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    AxumPath(hash): AxumPath<String>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let lang = q.get("lang").map(|s| s.as_str()).unwrap_or("");
    match state.engine.get_reseed_info(&hash, lang) {
        Ok(info) => Json(info).into_response(),
        Err(err) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "ok": false, "error": format!("{err:#}") })),
        )
            .into_response(),
    }
}

async fn storm_reseed_request(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let req: ReseedRequest = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(err) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": format!("Invalid payload: {err}") })),
            )
                .into_response();
        }
    };
    match state.engine.request_reseed(req).await {
        Ok(res) => Json(res).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": format!("{err:#}") })),
        )
            .into_response(),
    }
}

async fn storm_reseed_test_smtp(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    if !peer_ip.ip().is_loopback() {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({ "ok": false, "error": "SMTP test is allowed from localhost only" })),
        )
            .into_response();
    }
    let req: SmtpTestRequest = serde_json::from_slice(&body).unwrap_or_default();
    match state.engine.test_smtp(req).await {
        Ok(message) => Json(serde_json::json!({ "ok": true, "message": message })).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": format!("{err:#}") })),
        )
            .into_response(),
    }
}

async fn storm_stream(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }

    let (rx, guard) = state
        .sse_hub
        .subscribe(Arc::clone(&state.engine), Arc::clone(&state.shutdown_flag));
    let stream = stream::unfold((rx, guard, false), |(mut rx, guard, sent_initial)| async move {
        if !sent_initial {
            let initial = rx.borrow_and_update().clone();
            if !initial.is_empty() {
                let event = Event::default().data(initial.as_ref());
                return Some((Ok::<Event, Infallible>(event), (rx, guard, true)));
            }
        }
        loop {
            if rx.changed().await.is_err() {
                return None;
            }
            let next = rx.borrow_and_update().clone();
            if !next.is_empty() {
                let event = Event::default().data(next.as_ref());
                return Some((Ok::<Event, Infallible>(event), (rx, guard, true)));
            }
        }
    });

    Sse::new(stream)
        .keep_alive(KeepAlive::new().interval(Duration::from_secs(15)))
        .into_response()
}

async fn storm_add(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    req: axum::extract::Request,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }

    let content_type = headers
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();

    let mut add_req = AddTorrentRequest::default();
    let mut torrent_files: Vec<Vec<u8>> = Vec::new();

    if content_type.starts_with("multipart/form-data") {
        let Ok(mut mp) = <Multipart as axum::extract::FromRequest<Arc<WebState>>>::from_request(
            req, &state,
        )
        .await
        else {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": "Invalid multipart data" })),
            )
                .into_response();
        };

        let mut fields: HashMap<String, String> = HashMap::new();
        while let Ok(Some(field)) = mp.next_field().await {
            let name = field.name().unwrap_or_default().to_string();
            let has_filename = field.file_name().is_some();
            if name == "file" || name == "torrent" || name == "torrents" || has_filename {
                if let Ok(bytes) = field.bytes().await {
                    if !bytes.is_empty() {
                        torrent_files.push(bytes.to_vec());
                    }
                }
            } else if let Ok(text) = field.text().await {
                fields.insert(name, text);
            }
        }

        if let Some(raw_urls) = fields.get("urls").or_else(|| fields.get("url")) {
            add_req.urls = raw_urls
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect();
        }
        add_req.save_path = fields
            .get("save_path")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        add_req.paused = fields.get("paused").is_some_and(|v| parse_bool_str(v));
        add_req.rename = fields
            .get("rename")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        add_req.category = fields
            .get("category")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        if let Some(raw_tags) = fields.get("tags") {
            add_req.tags = raw_tags
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }
        add_req.sequential = fields.get("sequential").is_some_and(|v| parse_bool_str(v));
        add_req.first_last_piece = fields
            .get("first_last_piece")
            .is_some_and(|v| parse_bool_str(v));
        add_req.skip_checking = fields
            .get("skip_checking")
            .is_some_and(|v| parse_bool_str(v));
        if let Some(raw_only) = fields.get("only_files") {
            let trimmed = raw_only.trim();
            if !trimmed.is_empty() {
                if let Ok(parsed) = serde_json::from_str::<Vec<usize>>(trimmed) {
                    add_req.only_files = Some(parsed);
                } else {
                    let parsed: Vec<usize> = trimmed
                        .split(',')
                        .filter_map(|s| s.trim().parse::<usize>().ok())
                        .collect();
                    add_req.only_files = Some(parsed);
                }
            }
        }
    } else {
        let Ok(body) =
            <Bytes as axum::extract::FromRequest<Arc<WebState>>>::from_request(req, &state).await
        else {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": "Failed to read body" })),
            )
                .into_response();
        };
        if let Ok(parsed) = serde_json::from_slice::<AddTorrentRequest>(&body) {
            add_req = parsed;
        } else if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&body) {
            if let Some(u) = v.get("url").and_then(|x| x.as_str()) {
                add_req.urls.push(u.trim().to_string());
            }
        } else {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": "Invalid JSON body" })),
            )
                .into_response();
        }
    }

    if !peer_ip.ip().is_loopback()
        && (add_req
            .save_path
            .as_deref()
            .is_some_and(crate::network_guard::is_unc_path)
            || add_req
                .temp_path
                .as_deref()
                .is_some_and(crate::network_guard::is_unc_path))
    {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({
                "ok": false,
                "error": "UNC paths are not allowed from remote clients"
            })),
        )
            .into_response();
    }

    let mut added_hashes = Vec::new();
    let mut errors = Vec::new();

    for bytes in torrent_files {
        match state.engine.add_torrent_bytes(bytes, add_req.clone()).await {
            Ok(h) => added_hashes.push(h),
            Err(e) => errors.push(format!("{e:#}")),
        }
    }
    for u in &add_req.urls {
        match state.engine.add_torrent_url(u, add_req.clone()).await {
            Ok(h) => added_hashes.push(h),
            Err(e) => errors.push(format!("{e:#}")),
        }
    }

    if added_hashes.is_empty() && !errors.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": errors.join("; ") })),
        )
            .into_response();
    }

    Json(serde_json::json!({
        "ok": true,
        "hashes": added_hashes,
        "errors": errors
    }))
    .into_response()
}

async fn storm_inspect(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    mut mp: Multipart,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }

    let mut bytes_opt: Option<Vec<u8>> = None;
    while let Ok(Some(field)) = mp.next_field().await {
        let name = field.name().unwrap_or_default().to_string();
        let has_filename = field.file_name().is_some();
        if name == "file" || name == "torrent" || name == "torrents" || has_filename {
            if let Ok(b) = field.bytes().await {
                if !b.is_empty() {
                    bytes_opt = Some(b.to_vec());
                    break;
                }
            }
        }
    }

    let Some(bytes) = bytes_opt else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": "Missing torrent file" })),
        )
            .into_response();
    };

    match TorrentEngine::inspect_torrent_bytes(&bytes) {
        Ok(preview) => Json(preview).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": format!("{err:#}") })),
        )
            .into_response(),
    }
}

#[derive(Deserialize)]
#[serde(default)]
struct StormActionPayload {
    action: String,
    hash: String,
    hashes: Vec<String>,
    delete_files: bool,
    file_ids: Vec<usize>,
    priority: u8,
    category: String,
    tags: Vec<String>,
    value: bool,
    queue_action: String,
    dl_limit_bps: Option<u64>,
    up_limit_bps: Option<u64>,
    name: String,
    location: String,
    urls: Vec<String>,
    old_name: String,
    save_path: String,
    presets: Vec<CategoryInfo>,
}

impl Default for StormActionPayload {
    fn default() -> Self {
        Self {
            action: String::new(),
            hash: String::new(),
            hashes: Vec::new(),
            delete_files: false,
            file_ids: Vec::new(),
            priority: 1,
            category: String::new(),
            tags: Vec::new(),
            value: false,
            queue_action: String::new(),
            dl_limit_bps: None,
            up_limit_bps: None,
            name: String::new(),
            location: String::new(),
            urls: Vec::new(),
            old_name: String::new(),
            save_path: String::new(),
            presets: Vec::new(),
        }
    }
}

async fn storm_action(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    Json(payload): Json<StormActionPayload>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }

    if !peer_ip.ip().is_loopback() {
        let unc_rejected = match payload.action.as_str() {
            "set_location" => crate::network_guard::is_unc_path(&payload.location),
            "create_category" | "update_category" => {
                crate::network_guard::is_unc_path(&payload.save_path)
            }
            "create_preset_categories" => payload
                .presets
                .iter()
                .any(|p| crate::network_guard::is_unc_path(&p.save_path)),
            _ => false,
        };
        if unc_rejected {
            return (
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({
                    "ok": false,
                    "error": "UNC paths are not allowed from remote clients"
                })),
            )
                .into_response();
        }
    }

    let mut hashes = payload.hashes.clone();
    if !payload.hash.trim().is_empty() && !hashes.iter().any(|h| h == &payload.hash) {
        hashes.push(payload.hash.trim().to_string());
    }

    let result: anyhow::Result<serde_json::Value> = match payload.action.as_str() {
        "pause" | "stop" => state
            .engine
            .pause(&hashes)
            .await
            .map(|_| serde_json::json!({ "ok": true })),
        "resume" | "start" => state
            .engine
            .resume(&hashes)
            .await
            .map(|_| serde_json::json!({ "ok": true })),
        "delete" | "remove" => state
            .engine
            .delete(&hashes, payload.delete_files)
            .await
            .map(|_| serde_json::json!({ "ok": true })),
        "recheck" => state
            .engine
            .recheck(&hashes)
            .await
            .map(|_| serde_json::json!({ "ok": true })),
        "reannounce" => state
            .engine
            .reannounce(&hashes)
            .await
            .map(|_| serde_json::json!({ "ok": true })),
        "boost_trackers" => {
            state.engine.boost_trackers(&hashes);
            Ok(serde_json::json!({ "ok": true }))
        }
        "toggle_alt_speed" => {
            let enabled = state.engine.toggle_alt_speed();
            Ok(serde_json::json!({ "ok": true, "alt_speed_enabled": enabled }))
        }
        "file_prio" => {
            let target = hashes.first().map(|s| s.as_str()).unwrap_or_default();
            state
                .engine
                .set_file_priorities(target, &payload.file_ids, payload.priority)
                .await
                .map(|_| serde_json::json!({ "ok": true }))
        }
        "set_category" => {
            state.engine.set_category(&hashes, &payload.category);
            Ok(serde_json::json!({ "ok": true }))
        }
        "create_category" => {
            state
                .engine
                .create_category(&payload.name, &payload.save_path);
            Ok(serde_json::json!({ "ok": true }))
        }
        "update_category" => {
            let old = if payload.old_name.trim().is_empty() {
                &payload.category
            } else {
                &payload.old_name
            };
            state
                .engine
                .update_category(old, &payload.name, &payload.save_path);
            Ok(serde_json::json!({ "ok": true }))
        }
        "delete_category" => {
            state.engine.delete_category(&payload.name);
            Ok(serde_json::json!({ "ok": true }))
        }
        "create_preset_categories" => {
            let pairs: Vec<(String, String)> = payload
                .presets
                .iter()
                .map(|c| (c.name.clone(), c.save_path.clone()))
                .collect();
            state.engine.create_preset_categories(&pairs);
            Ok(serde_json::json!({ "ok": true }))
        }
        "add_tags" => {
            state.engine.add_tags(&hashes, &payload.tags);
            Ok(serde_json::json!({ "ok": true }))
        }
        "remove_tags" => {
            state.engine.remove_tags(&hashes, &payload.tags);
            Ok(serde_json::json!({ "ok": true }))
        }
        "set_force_start" => {
            state.engine.set_force_start(&hashes, payload.value).await;
            Ok(serde_json::json!({ "ok": true }))
        }
        "set_sequential" => {
            state.engine.set_sequential(&hashes, payload.value);
            Ok(serde_json::json!({ "ok": true }))
        }
        "set_first_last_piece" => {
            state.engine.set_first_last_piece(&hashes, payload.value);
            Ok(serde_json::json!({ "ok": true }))
        }
        "queue" => {
            state.engine.queue_action(&hashes, &payload.queue_action);
            Ok(serde_json::json!({ "ok": true }))
        }
        "set_limits" => {
            state
                .engine
                .set_global_limits(payload.dl_limit_bps, payload.up_limit_bps);
            Ok(serde_json::json!({ "ok": true }))
        }
        "set_torrent_limits" => {
            state
                .engine
                .set_torrent_limits(&hashes, payload.dl_limit_bps, payload.up_limit_bps);
            Ok(serde_json::json!({ "ok": true }))
        }
        "rename" => {
            let target = hashes.first().map(|s| s.as_str()).unwrap_or_default();
            state
                .engine
                .rename_torrent(target, &payload.name)
                .map(|_| serde_json::json!({ "ok": true }))
        }
        "set_location" => state
            .engine
            .set_location(&hashes, &payload.location)
            .map(|_| serde_json::json!({ "ok": true })),
        "add_trackers" => {
            let target = hashes.first().map(|s| s.as_str()).unwrap_or_default();
            state.engine.add_trackers(target, &payload.urls);
            Ok(serde_json::json!({ "ok": true }))
        }
        other => Err(anyhow::anyhow!("Unknown action: {other}")),
    };

    match result {
        Ok(val) => Json(val).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": format!("{err:#}") })),
        )
            .into_response(),
    }
}

async fn storm_settings(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    Json(raw_body): Json<serde_json::Value>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }

    let mut new_settings: AppSettings = match serde_json::from_value(raw_body.clone()) {
        Ok(parsed) => parsed,
        Err(err) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": format!("Invalid settings payload: {err}") })),
            )
                .into_response();
        }
    };
    new_settings.theme = crate::models::normalize_theme_name(&new_settings.theme);
    new_settings.nav_structure = crate::models::normalize_nav_structure(&new_settings.nav_structure);
    new_settings.icon_pack = crate::models::normalize_icon_pack(&new_settings.icon_pack);
    new_settings.layout_view = crate::models::normalize_layout_view(&new_settings.layout_view);
    new_settings.glass_blur = new_settings.glass_blur.min(28);

    let (cur_snapshot, prev_port, prev_lan, prev_enabled) = {
        let cur = state.engine.settings.read().unwrap_or_else(|e| e.into_inner());
        (cur.clone(), cur.web_port, cur.web_allow_lan, cur.web_enabled)
    };
    if !peer_ip.ip().is_loopback() {
        if let Err(msg) = validate_remote_settings_update(&cur_snapshot, &new_settings, &raw_body) {
            return (
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({ "ok": false, "error": msg })),
            )
                .into_response();
        }
    }

    let need_restart = new_settings.web_port != prev_port
        || new_settings.web_allow_lan != prev_lan
        || new_settings.web_enabled != prev_enabled;

    match state.engine.update_settings(new_settings) {
        Ok(()) => {
            if need_restart {
                state.trigger_restart();
            }
            let updated_full = state
                .engine
                .settings
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .clone();
            if let Some(cb) = &state.on_settings_updated {
                cb(&updated_full);
            }
            let updated = updated_full.redacted_for_ui();
            Json(serde_json::json!({ "ok": true, "settings": updated })).into_response()
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": format!("{err:#}") })),
        )
            .into_response(),
    }
}

async fn storm_reset_settings(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    if !peer_ip.ip().is_loopback() {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({ "ok": false, "error": "Remote clients cannot reset all settings" })),
        )
            .into_response();
    }
    let mut defaults = AppSettings::default();
    defaults.download_dir = storage::default_download_dir().to_string_lossy().to_string();
    #[cfg(target_os = "android")]
    {
        defaults.write_cache_mib = 16;
        defaults.max_peers_per_torrent = 64;
        defaults.encryption_mode = "prefer".to_string();
    }
    match state.engine.update_settings(defaults) {
        Ok(()) => {
            let updated_full = state
                .engine
                .settings
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .clone();
            if let Some(cb) = &state.on_settings_updated {
                cb(&updated_full);
            }
            let updated = updated_full.redacted_for_ui();
            Json(serde_json::json!({ "ok": true, "settings": updated })).into_response()
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": format!("{err:#}") })),
        )
            .into_response(),
    }
}

async fn storm_disk_space(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }

    let requested = q.get("path").map(|s| s.trim()).unwrap_or_default();
    let target = if requested.is_empty() {
        state
            .engine
            .settings
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .download_dir
            .clone()
    } else {
        requested.to_string()
    };

    if !peer_ip.ip().is_loopback() && crate::network_guard::is_unc_path(&target) {
        return forbidden();
    }

    let (free_bytes, total_bytes) = tokio::task::spawn_blocking(move || {
        crate::storage::disk_free_for_target_path(&target)
    })
    .await
    .unwrap_or((0, 0));
    Json(serde_json::json!({
        "free_bytes": free_bytes,
        "total_bytes": total_bytes
    }))
    .into_response()
}

async fn storm_minerva_sync(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    _body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    match state.engine.sync_to_minerva().await {
        Ok(status) => Json(TorrentEngine::minerva_status_json(&status)).into_response(),
        Err(err) => {
            let mut status = state.engine.build_full_state().minerva;
            if status.error.is_none() {
                status.error = Some(format!("{err:#}"));
            }
            if status.error_code.is_empty() {
                status.error_code = "network_error".to_string();
            }
            (
                StatusCode::BAD_GATEWAY,
                Json(TorrentEngine::minerva_status_json(&status)),
            )
                .into_response()
        }
    }
}

async fn storm_minerva_test(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    method: Method,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    if method == Method::POST && peer_ip.ip().is_loopback() && !body.is_empty() {
        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&body) {
            let should_save = v.get("save").and_then(|b| b.as_bool()) == Some(true);
            let url_opt = v
                .get("url")
                .and_then(|u| u.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            if should_save {
                if let Some(url) = url_opt {
                    let mut settings = state
                        .engine
                        .settings
                        .read()
                        .unwrap_or_else(|e| e.into_inner())
                        .clone();
                    if settings.minerva_url != url {
                        settings.minerva_url = url;
                        let _ = state.engine.update_settings(settings);
                    }
                }
            }
        }
    }
    let status = state.engine.check_minerva_status().await;
    Json(TorrentEngine::minerva_status_json(&status)).into_response()
}

fn build_safe_stream_disposition(file_name: &str) -> String {
    let ext = Path::new(file_name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let force_attachment = matches!(
        ext.as_str(),
        "svg" | "svgz" | "html" | "htm" | "xhtml" | "xml" | "js" | "mjs" | "swf" | "mhtml"
    );
    let mode = if force_attachment { "attachment" } else { "inline" };
    format!("{mode}; filename=\"{}\"", sanitize_filename(file_name))
}

async fn storm_stream_file(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    AxumPath((hash, file_idx)): AxumPath<(String, usize)>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }

    let (mut stream, total_len, file_name) =
        match state.engine.open_file_stream(&hash, file_idx).await {
            Ok(res) => res,
            Err(err) => return (StatusCode::NOT_FOUND, format!("{err:#}")).into_response(),
        };

    let mime = guess_mime_type(&file_name);
    let disposition = build_safe_stream_disposition(&file_name);

    if total_len == 0 {
        return Response::builder()
            .status(StatusCode::OK)
            .header(CONTENT_TYPE, mime)
            .header(ACCEPT_RANGES, "bytes")
            .header(CONTENT_LENGTH, "0")
            .header(CONTENT_DISPOSITION, disposition)
            .body(Body::empty())
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
    }

    let range_hdr = headers.get(RANGE).and_then(|v| v.to_str().ok());
    let (status, start, end) = if let Some(raw_range) = range_hdr {
        match parse_http_range(raw_range, total_len) {
            Some((s, e)) => (StatusCode::PARTIAL_CONTENT, s, e),
            None => {
                return Response::builder()
                    .status(StatusCode::RANGE_NOT_SATISFIABLE)
                    .header(CONTENT_RANGE, format!("bytes */{total_len}"))
                    .body(Body::empty())
                    .unwrap_or_else(|_| StatusCode::RANGE_NOT_SATISFIABLE.into_response());
            }
        }
    } else {
        (StatusCode::OK, 0, total_len - 1)
    };

    if start > 0 {
        if let Err(err) = stream.seek(SeekFrom::Start(start)).await {
            return (StatusCode::INTERNAL_SERVER_ERROR, format!("Seek failed: {err}"))
                .into_response();
        }
    }

    let to_read = end - start + 1;
    let limited = stream.take(to_read);
    let body_stream = stream::unfold(limited, |mut reader| async move {
        let mut buf = vec![0u8; STREAM_CHUNK_BYTES];
        match reader.read(&mut buf).await {
            Ok(0) => None,
            Ok(n) => {
                buf.truncate(n);
                Some((Ok::<Bytes, std::io::Error>(Bytes::from(buf)), reader))
            }
            Err(err) => Some((Err(err), reader)),
        }
    });

    let mut builder = Response::builder()
        .status(status)
        .header(CONTENT_TYPE, mime)
        .header(ACCEPT_RANGES, "bytes")
        .header(CONTENT_LENGTH, to_read.to_string())
        .header(CONTENT_DISPOSITION, disposition);

    if status == StatusCode::PARTIAL_CONTENT {
        builder = builder.header(CONTENT_RANGE, format!("bytes {start}-{end}/{total_len}"));
    }

    builder
        .body(Body::from_stream(body_stream))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn parse_http_range(header: &str, total_len: u64) -> Option<(u64, u64)> {
    let spec = header.trim().strip_prefix("bytes=")?;
    let first = spec.split(',').next()?.trim();
    let (start_s, end_s) = first.split_once('-')?;

    if start_s.is_empty() {
        let suffix: u64 = end_s.trim().parse().ok()?;
        if suffix == 0 {
            return None;
        }
        let start = total_len.saturating_sub(suffix);
        return Some((start, total_len - 1));
    }

    let start: u64 = start_s.trim().parse().ok()?;
    if start >= total_len {
        return None;
    }

    let end = if end_s.trim().is_empty() {
        total_len - 1
    } else {
        let parsed_end: u64 = end_s.trim().parse().ok()?;
        if parsed_end < start {
            return None;
        }
        parsed_end.min(total_len - 1)
    };

    Some((start, end))
}

fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '"' | '\\' | '\r' | '\n' => '_',
            _ => c,
        })
        .collect()
}

fn guess_mime_type(file_name: &str) -> &'static str {
    let ext = Path::new(file_name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "mp4" | "m4v" => "video/mp4",
        "mkv" => "video/x-matroska",
        "webm" => "video/webm",
        "avi" => "video/x-msvideo",
        "mov" => "video/quicktime",
        "ts" | "m2ts" => "video/mp2t",
        "mp3" => "audio/mpeg",
        "flac" => "audio/flac",
        "ogg" | "oga" => "audio/ogg",
        "opus" => "audio/opus",
        "wav" => "audio/wav",
        "m4a" | "aac" => "audio/mp4",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "txt" | "nfo" | "log" | "srt" | "vtt" => "text/plain; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "zip" => "application/zip",
        "iso" => "application/x-iso9660-image",
        _ => "application/octet-stream",
    }
}

async fn storm_stats(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let stats = state.engine.get_lifetime_stats();
    let flags = state.engine.get_runtime_flags();
    Json(serde_json::json!({
        "ok": true,
        "lifetime_stats": stats,
        "runtime_flags": flags,
    }))
    .into_response()
}

async fn storm_network_interfaces(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let engine = Arc::clone(&state.engine);
    let interfaces = tokio::task::spawn_blocking(move || engine.list_network_interfaces())
        .await
        .unwrap_or_default();
    Json(serde_json::json!({
        "ok": true,
        "interfaces": interfaces,
    }))
    .into_response()
}

async fn storm_network_port_check(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let result = state.engine.diagnose_port().await;
    Json(serde_json::json!({
        "ok": true,
        "result": result,
    }))
    .into_response()
}

async fn storm_rss(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let store = state.engine.get_rss_store();
    Json(serde_json::json!({
        "ok": true,
        "rss": store,
    }))
    .into_response()
}

async fn storm_rss_recommendations(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let recommendations = crate::engine::TorrentEngine::rss_recommendations();
    Json(serde_json::json!({
        "ok": true,
        "recommendations": recommendations,
    }))
    .into_response()
}

async fn storm_tasks_snapshot_export(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let opts = TaskSnapshotExportOptions {
        include_bitv: q
            .get("include_bitv")
            .map(|v| parse_bool_str(v))
            .unwrap_or(true),
        include_categories_tags: q
            .get("include_categories_tags")
            .map(|v| parse_bool_str(v))
            .unwrap_or(true),
        selected_hashes: None,
    };
    let engine = Arc::clone(&state.engine);
    match tokio::task::spawn_blocking(move || engine.export_tasks_snapshot_bytes(&opts)).await {
        Ok(Ok((bytes, _res))) => {
            let filename = make_timestamped_snapshot_filename();
            let disposition = format!("attachment; filename=\"{filename}\"");
            let mut resp = (StatusCode::OK, bytes).into_response();
            resp.headers_mut().insert(
                CONTENT_TYPE,
                HeaderValue::from_static("application/octet-stream"),
            );
            if let Ok(hv) = HeaderValue::from_str(&disposition) {
                resp.headers_mut().insert(CONTENT_DISPOSITION, hv);
            }
            resp
        }
        Ok(Err(err)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": format!("{err:#}") })),
        )
            .into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": format!("{err}") })),
        )
            .into_response(),
    }
}

async fn storm_tasks_snapshot_inspect(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    req: axum::extract::Request,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }

    let content_type = headers
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();

    let mut bytes_opt: Option<Vec<u8>> = None;
    let mut source_path: Option<String> = None;

    if content_type.starts_with("multipart/form-data") {
        let Ok(mut mp) = <Multipart as axum::extract::FromRequest<Arc<WebState>>>::from_request(
            req, &state,
        )
        .await
        else {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": "Invalid multipart payload" })),
            )
                .into_response();
        };

        while let Ok(Some(field)) = mp.next_field().await {
            let name = field.name().unwrap_or_default().to_string();
            let file_name = field.file_name().map(|s| s.to_string());
            if name == "file" || file_name.is_some() {
                if let Ok(b) = field.bytes().await {
                    if b.len() > MAX_SNAPSHOT_UPLOAD_BYTES {
                        return (
                            StatusCode::PAYLOAD_TOO_LARGE,
                            Json(serde_json::json!({
                                "ok": false,
                                "error": "Snapshot file exceeds 64 MiB upload limit"
                            })),
                        )
                            .into_response();
                    }
                    if !b.is_empty() {
                        source_path = file_name;
                        bytes_opt = Some(b.to_vec());
                        break;
                    }
                }
            }
        }
    } else {
        let Ok(body) =
            <Bytes as axum::extract::FromRequest<Arc<WebState>>>::from_request(req, &state).await
        else {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": "Failed to read request body" })),
            )
                .into_response();
        };
        if body.len() > MAX_SNAPSHOT_UPLOAD_BYTES {
            return (
                StatusCode::PAYLOAD_TOO_LARGE,
                Json(serde_json::json!({
                    "ok": false,
                    "error": "Snapshot file exceeds 64 MiB upload limit"
                })),
            )
                .into_response();
        }
        if !body.is_empty() {
            bytes_opt = Some(body.to_vec());
        }
    }

    let Some(bytes) = bytes_opt else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": "Missing snapshot file" })),
        )
            .into_response();
    };

    let engine = Arc::clone(&state.engine);
    match tokio::task::spawn_blocking(move || engine.inspect_tasks_snapshot_bytes(&bytes, source_path))
        .await
    {
        Ok(Ok(preview)) => Json(preview).into_response(),
        Ok(Err(err)) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": format!("{err:#}") })),
        )
            .into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": format!("{err}") })),
        )
            .into_response(),
    }
}

async fn storm_tasks_snapshot_restore(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    req: axum::extract::Request,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }

    let content_type = headers
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();

    let mut bytes_opt: Option<Vec<u8>> = None;
    let mut options_raw: Option<String> = None;

    if content_type.starts_with("multipart/form-data") {
        let Ok(mut mp) = <Multipart as axum::extract::FromRequest<Arc<WebState>>>::from_request(
            req, &state,
        )
        .await
        else {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": "Invalid multipart payload" })),
            )
                .into_response();
        };

        while let Ok(Some(field)) = mp.next_field().await {
            let name = field.name().unwrap_or_default().to_string();
            let has_filename = field.file_name().is_some();
            if name == "file" || (has_filename && name != "options") {
                if let Ok(b) = field.bytes().await {
                    if b.len() > MAX_SNAPSHOT_UPLOAD_BYTES {
                        return (
                            StatusCode::PAYLOAD_TOO_LARGE,
                            Json(serde_json::json!({
                                "ok": false,
                                "error": "Snapshot file exceeds 64 MiB upload limit"
                            })),
                        )
                            .into_response();
                    }
                    if !b.is_empty() {
                        bytes_opt = Some(b.to_vec());
                    }
                }
            } else if name == "options" {
                if let Ok(text) = field.text().await {
                    let trimmed = text.trim().to_string();
                    if !trimmed.is_empty() {
                        options_raw = Some(trimmed);
                    }
                }
            }
        }
    } else {
        let Ok(body) =
            <Bytes as axum::extract::FromRequest<Arc<WebState>>>::from_request(req, &state).await
        else {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": "Failed to read request body" })),
            )
                .into_response();
        };
        if body.len() > MAX_SNAPSHOT_UPLOAD_BYTES {
            return (
                StatusCode::PAYLOAD_TOO_LARGE,
                Json(serde_json::json!({
                    "ok": false,
                    "error": "Snapshot file exceeds 64 MiB upload limit"
                })),
            )
                .into_response();
        }
        if !body.is_empty() {
            bytes_opt = Some(body.to_vec());
        }
    }

    let Some(bytes) = bytes_opt else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": "Missing snapshot file" })),
        )
            .into_response();
    };

    let opts: TaskSnapshotRestoreOptions = match options_raw {
        Some(raw) => match serde_json::from_str(&raw) {
            Ok(parsed) => parsed,
            Err(err) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({
                        "ok": false,
                        "error": format!("Invalid restore options JSON: {err}")
                    })),
                )
                    .into_response();
            }
        },
        None => TaskSnapshotRestoreOptions::default(),
    };

    if !peer_ip.ip().is_loopback()
        && opts
            .path_remaps
            .iter()
            .any(|r| crate::network_guard::is_unc_path(&r.to_prefix))
    {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({
                "ok": false,
                "error": "UNC paths are not allowed from remote clients"
            })),
        )
            .into_response();
    }

    match state.engine.restore_tasks_snapshot_bytes(&bytes, opts).await {
        Ok(result) => Json(result).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": format!("{err:#}") })),
        )
            .into_response(),
    }
}

// ============================================================================
// PC Pairing & Remote-PC Hub API
// ============================================================================

pub fn build_pair_generate_json(engine: &TorrentEngine) -> serde_json::Value {
    let now = Utc::now().timestamp();
    let (code, expires_at) = engine.pairing.generate_code(now);
    let host_name = detect_host_name();
    let lan_ip = storage::get_lan_ip().unwrap_or_else(|| "127.0.0.1".to_string());
    let web_port = engine
        .settings
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .web_port;
    let pairing_uri = build_pairing_uri(&lan_ip, web_port, &code, &host_name);
    let browser_url = build_browser_pair_url(&lan_ip, web_port, &code);
    let qr_svg = storage::generate_qr_svg(&pairing_uri);
    serde_json::json!({
        "ok": true,
        "code": code,
        "expires_at": expires_at,
        "pairing_uri": pairing_uri,
        "browser_url": browser_url,
        "qr_svg": qr_svg,
        "host_name": host_name,
        "lan_ip": lan_ip,
        "web_port": web_port
    })
}

pub fn build_lan_info_json(
    engine: &TorrentEngine,
    include_secret_code: bool,
) -> serde_json::Value {
    let now = Utc::now().timestamp();
    let host_name = detect_host_name();
    let lan_ip = storage::get_lan_ip().unwrap_or_else(|| "127.0.0.1".to_string());
    let tailscale_ips = detect_tailscale_ips();
    let (web_enabled, web_port, web_allow_lan) = {
        let s = engine.settings.read().unwrap_or_else(|e| e.into_inner());
        (s.web_enabled, s.web_port, s.web_allow_lan)
    };
    let paired_devices = engine.pairing.list_devices_info();
    let instance_id = storage::get_or_create_instance_id();

    let (active_code, expires_at, pairing_uri, browser_url, qr_svg) = if include_secret_code {
        if let Some((code, exp)) = engine.pairing.active_code(now) {
            let uri = build_pairing_uri(&lan_ip, web_port, &code, &host_name);
            let burl = build_browser_pair_url(&lan_ip, web_port, &code);
            let svg = storage::generate_qr_svg(&uri);
            (Some(code), Some(exp), Some(uri), Some(burl), Some(svg))
        } else {
            (None, None, None, None, None)
        }
    } else {
        (None, None, None, None, None)
    };

    serde_json::json!({
        "ok": true,
        "host_name": host_name,
        "lan_ip": lan_ip,
        "tailscale_ips": tailscale_ips,
        "web_enabled": web_enabled,
        "web_allow_lan": web_allow_lan,
        "lan_discovery_enabled": web_enabled && web_allow_lan,
        "web_port": web_port,
        "instance_id": instance_id,
        "active_code": active_code,
        "code": active_code,
        "pair_code": active_code,
        "expires_at": expires_at,
        "pairing_uri": pairing_uri,
        "browser_url": browser_url,
        "qr_svg": qr_svg,
        "paired_devices": paired_devices,
        "paired_devices_count": paired_devices.len()
    })
}

async fn storm_pair_generate(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    if !peer_ip.ip().is_loopback() {
        return forbidden();
    }
    if let Err(r) = check_auth(&state, peer_ip, &headers, None) {
        return r;
    }
    Json(build_pair_generate_json(&state.engine)).into_response()
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct PairRedeemPayload {
    code: String,
    pin: String,
    username: String,
    password: String,
    device_name: String,
}

async fn storm_pair_redeem(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    Json(payload): Json<PairRedeemPayload>,
) -> Response {
    let now_inst = Instant::now();
    let client_ip = peer_ip.ip();
    if state.is_pair_rate_limited(client_ip, now_inst) {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Json(serde_json::json!({
                "ok": false,
                "error": "Too many failed pairing attempts. Try again in 60 seconds."
            })),
        )
            .into_response();
    }

    let now_ts = Utc::now().timestamp();
    let code_trimmed = payload.code.trim();
    let authorized = if !code_trimmed.is_empty() {
        state.engine.pairing.redeem_code(code_trimmed, now_ts)
    } else {
        let (has_pw, has_pin) = {
            let s = state.engine.settings.read().unwrap_or_else(|e| e.into_inner());
            (!s.web_password.is_empty(), !s.web_pin.is_empty())
        };
        if !has_pw && !has_pin {
            // Security: require an active 6-digit pairing code to mint a permanent device token
            // when neither password nor PIN is configured.
            false
        } else if payload.pin.trim().is_empty() && payload.password.is_empty() {
            false
        } else {
            state.verify_login(&payload.username, &payload.password, payload.pin.trim())
        }
    };

    if !authorized {
        state.record_pair_failure(client_ip, now_inst);
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({
                "ok": false,
                "error": "Invalid or expired pairing code or credentials"
            })),
        )
            .into_response();
    }

    state.reset_pair_failures(client_ip);
    let dev_label = if payload.device_name.trim().is_empty() {
        format!("Remote ({client_ip})")
    } else {
        payload.device_name.clone()
    };

    match state.engine.pairing.issue_device_token(&dev_label, now_ts) {
        Ok((token, _device)) => {
            let web_port = state
                .engine
                .settings
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .web_port;
            Json(serde_json::json!({
                "ok": true,
                "token": token,
                "host_name": detect_host_name(),
                "version": env!("CARGO_PKG_VERSION"),
                "lan_ip": storage::get_lan_ip().unwrap_or_default(),
                "web_port": web_port,
                "instance_id": storage::get_or_create_instance_id()
            }))
            .into_response()
        }
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": err })),
        )
            .into_response(),
    }
}

async fn storm_lan_info(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let engine = Arc::clone(&state.engine);
    let include_secret = peer_ip.ip().is_loopback();
    match tokio::task::spawn_blocking(move || build_lan_info_json(&engine, include_secret)).await {
        Ok(val) => Json(val).into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": format!("{err}") })),
        )
            .into_response(),
    }
}

async fn storm_pair_revoke_devices(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    if !peer_ip.ip().is_loopback() {
        return forbidden();
    }
    if let Err(r) = check_auth(&state, peer_ip, &headers, None) {
        return r;
    }
    match state.engine.pairing.revoke_all_devices() {
        Ok(revoked) => Json(serde_json::json!({ "ok": true, "revoked": revoked })).into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": err })),
        )
            .into_response(),
    }
}

async fn remote_profiles_list(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let profiles = state.engine.pairing.list_remote_pcs_redacted();
    Json(serde_json::json!({ "ok": true, "profiles": profiles })).into_response()
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SaveRemoteProfilePayload {
    id: String,
    name: String,
    base_url: String,
    host_name: String,
    lan_ip: String,
    web_port: u16,
    instance_id: String,
    method: String,
    token: String,
    pin: String,
    username: String,
    password: String,
}

async fn remote_profiles_save(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    Json(payload): Json<SaveRemoteProfilePayload>,
) -> Response {
    if !peer_ip.ip().is_loopback() {
        return forbidden();
    }
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let base_url = match normalize_http_base_url(&payload.base_url) {
        Ok(u) => u,
        Err(err) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": err })),
            )
                .into_response();
        }
    };
    let parsed_url = url::Url::parse(&base_url).ok();
    let now = Utc::now().timestamp();
    let profile = RemotePcProfile {
        id: payload.id.trim().to_string(),
        name: if payload.name.trim().is_empty() {
            payload.host_name.trim().to_string()
        } else {
            payload.name.trim().to_string()
        },
        base_url: base_url.clone(),
        host_name: payload.host_name.trim().to_string(),
        lan_ip: if payload.lan_ip.trim().is_empty() {
            parsed_url
                .as_ref()
                .and_then(|u| u.host_str())
                .unwrap_or("")
                .to_string()
        } else {
            payload.lan_ip.trim().to_string()
        },
        web_port: if payload.web_port > 0 {
            payload.web_port
        } else {
            parsed_url
                .as_ref()
                .and_then(|u| u.port_or_known_default())
                .unwrap_or(18090)
        },
        instance_id: payload.instance_id.trim().to_string(),
        method: if payload.method.trim().is_empty() {
            "manual".to_string()
        } else {
            payload.method.trim().to_string()
        },
        token_enc: payload.token.trim().to_string(),
        pin_enc: payload.pin.trim().to_string(),
        username: payload.username.trim().to_string(),
        password_enc: payload.password,
        created_at: now,
        last_connected_at: now,
        ..Default::default()
    };

    match state.engine.pairing.upsert_remote_pc(profile) {
        Ok(saved) => Json(serde_json::json!({ "ok": true, "profile": saved })).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": err })),
        )
            .into_response(),
    }
}

async fn remote_profiles_delete(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    AxumPath(id): AxumPath<String>,
) -> Response {
    if !peer_ip.ip().is_loopback() {
        return forbidden();
    }
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    match state.engine.pairing.delete_remote_pc(&id) {
        Ok(deleted) => {
            if let Ok(mut map) = state.remote_sessions.write() {
                map.remove(id.trim());
            }
            Json(serde_json::json!({ "ok": true, "deleted": deleted })).into_response()
        }
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": err })),
        )
            .into_response(),
    }
}

async fn remote_discover(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let pcs = discovery::discover_lan_pcs(1500).await;
    Json(serde_json::json!({ "ok": true, "pcs": pcs })).into_response()
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RemoteConnectPayload {
    method: String,
    target: String,
    url: String,
    code: String,
    pin: String,
    username: String,
    password: String,
    name: String,
    device_name: String,
}

async fn remote_connect(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    Json(payload): Json<RemoteConnectPayload>,
) -> Response {
    if !peer_ip.ip().is_loopback() {
        return forbidden();
    }
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }

    let raw_target = if !payload.target.trim().is_empty() {
        payload.target.trim()
    } else {
        payload.url.trim()
    };
    let parsed = match parse_pairing_target(raw_target) {
        Ok(p) => p,
        Err(err) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": err })),
            )
                .into_response();
        }
    };

    let code = if !payload.code.trim().is_empty() {
        payload.code.trim().to_string()
    } else {
        parsed.code.unwrap_or_default()
    };
    let pin = payload.pin.trim().to_string();
    let username = payload.username.trim().to_string();
    let password = payload.password.clone();
    let device_name = if payload.device_name.trim().is_empty() {
        detect_host_name()
    } else {
        payload.device_name.trim().to_string()
    };

    let mut issued_token = String::new();
    let mut remote_sid = String::new();
    let mut redeemed_meta: Option<serde_json::Value> = None;

    if !code.is_empty() || !pin.is_empty() || !password.is_empty() {
        let redeem_url = format!("{}/api/storm/pair/redeem", parsed.base_url);
        let redeem_body = serde_json::json!({
            "code": code,
            "pin": pin,
            "username": username,
            "password": password,
            "device_name": device_name
        });
        match state
            .proxy_client
            .post(&redeem_url)
            .timeout(Duration::from_secs(8))
            .json(&redeem_body)
            .send()
            .await
        {
            Ok(resp) => {
                if resp.status().is_success() {
                    if let Ok(val) = resp.json::<serde_json::Value>().await {
                        if val.get("ok").and_then(|v| v.as_bool()) == Some(true) {
                            if let Some(tok) = val.get("token").and_then(|v| v.as_str()) {
                                issued_token = tok.to_string();
                            }
                            redeemed_meta = Some(val);
                        }
                    }
                } else if resp.status() == reqwest::StatusCode::NOT_FOUND
                    && (!pin.is_empty() || !password.is_empty())
                {
                    // Legacy PC fallback via /api/v2/auth/login
                    let login_url = format!("{}/api/v2/auth/login", parsed.base_url);
                    if let Ok(login_resp) = state
                        .proxy_client
                        .post(&login_url)
                        .timeout(Duration::from_secs(8))
                        .json(&serde_json::json!({
                            "username": username,
                            "password": password,
                            "pin": pin
                        }))
                        .send()
                        .await
                    {
                        if let Some(sid) = extract_sid_from_reqwest_headers(login_resp.headers()) {
                            remote_sid = sid;
                        }
                    }
                } else {
                    let status = resp.status();
                    let err_txt = resp
                        .json::<serde_json::Value>()
                        .await
                        .ok()
                        .and_then(|v| v.get("error").and_then(|e| e.as_str()).map(str::to_string))
                        .unwrap_or_else(|| format!("Pairing failed with HTTP {status}"));
                    return (
                        StatusCode::from_u16(status.as_u16()).unwrap_or(StatusCode::FORBIDDEN),
                        Json(serde_json::json!({ "ok": false, "error": err_txt })),
                    )
                        .into_response();
                }
            }
            Err(err) => {
                return (
                    StatusCode::BAD_GATEWAY,
                    Json(serde_json::json!({
                        "ok": false,
                        "error": format!("Failed to reach remote PC: {err}")
                    })),
                )
                    .into_response();
            }
        }
    }

    // Verify /api/storm/info
    let info_url = format!("{}/api/storm/info", parsed.base_url);
    let mut info_req = state
        .proxy_client
        .get(&info_url)
        .timeout(Duration::from_secs(8));
    if !issued_token.is_empty() {
        info_req = info_req.header("Authorization", format!("Bearer {issued_token}"));
    } else if !pin.is_empty() {
        info_req = info_req.header("x-storm-pin", &pin);
    } else if !remote_sid.is_empty() {
        info_req = info_req.header("Cookie", format!("SID={remote_sid}"));
    }

    let info_val = match info_req.send().await {
        Ok(resp) if resp.status().is_success() => match resp.json::<serde_json::Value>().await {
            Ok(v) => v,
            Err(err) => {
                return (
                    StatusCode::BAD_GATEWAY,
                    Json(serde_json::json!({
                        "ok": false,
                        "error": format!("Invalid /api/storm/info response: {err}")
                    })),
                )
                    .into_response();
            }
        },
        Ok(resp) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({
                    "ok": false,
                    "error": format!("Remote PC returned HTTP {} on /api/storm/info", resp.status())
                })),
            )
                .into_response();
        }
        Err(err) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({
                    "ok": false,
                    "error": format!("Remote PC unreachable: {err}")
                })),
            )
                .into_response();
        }
    };

    if info_val.get("auth_required").and_then(|v| v.as_bool()) == Some(true) {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({
                "ok": false,
                "auth_required": true,
                "error": "Remote PC requires pairing code, PIN, or password"
            })),
        )
            .into_response();
    }

    let host_name = redeemed_meta
        .as_ref()
        .and_then(|v| v.get("host_name").and_then(|s| s.as_str()))
        .or_else(|| info_val.get("host_name").and_then(|s| s.as_str()))
        .or(parsed.name.as_deref())
        .unwrap_or("")
        .trim()
        .to_string();
    let lan_ip = redeemed_meta
        .as_ref()
        .and_then(|v| v.get("lan_ip").and_then(|s| s.as_str()))
        .or_else(|| info_val.get("lan_ip").and_then(|s| s.as_str()))
        .unwrap_or("")
        .trim()
        .to_string();
    let instance_id = redeemed_meta
        .as_ref()
        .and_then(|v| v.get("instance_id").and_then(|s| s.as_str()))
        .or_else(|| info_val.get("instance_id").and_then(|s| s.as_str()))
        .unwrap_or("")
        .trim()
        .to_string();
    let web_port = redeemed_meta
        .as_ref()
        .and_then(|v| v.get("web_port").and_then(|n| n.as_u64()))
        .or_else(|| info_val.get("web_port").and_then(|n| n.as_u64()))
        .map(|n| n as u16)
        .unwrap_or_else(|| {
            url::Url::parse(&parsed.base_url)
                .ok()
                .and_then(|u| u.port_or_known_default())
                .unwrap_or(18090)
        });

    let profile_name = if !payload.name.trim().is_empty() {
        payload.name.trim().to_string()
    } else if !host_name.is_empty() {
        host_name.clone()
    } else {
        parsed.base_url.clone()
    };

    let now = Utc::now().timestamp();
    let profile = RemotePcProfile {
        name: profile_name,
        base_url: parsed.base_url.clone(),
        host_name,
        lan_ip,
        web_port,
        instance_id,
        method: if payload.method.trim().is_empty() {
            "manual".to_string()
        } else {
            payload.method.trim().to_string()
        },
        token_enc: issued_token,
        pin_enc: if !pin.is_empty() { pin } else { String::new() },
        username,
        password_enc: password,
        created_at: now,
        last_connected_at: now,
        ..Default::default()
    };

    match state.engine.pairing.upsert_remote_pc(profile) {
        Ok(saved) => {
            if !remote_sid.is_empty() {
                if let Ok(mut map) = state.remote_sessions.write() {
                    map.insert(saved.id.clone(), remote_sid);
                }
            }
            Json(serde_json::json!({
                "ok": true,
                "profile": saved,
                "info": info_val
            }))
            .into_response()
        }
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": err })),
        )
            .into_response(),
    }
}

fn extract_sid_from_reqwest_headers(headers: &reqwest::header::HeaderMap) -> Option<String> {
    for val in headers.get_all(reqwest::header::SET_COOKIE) {
        let Ok(raw) = val.to_str() else {
            continue;
        };
        if let Some(first) = raw.split(';').next() {
            if let Some((k, v)) = first.split_once('=') {
                if k.trim() == "SID" && !v.trim().is_empty() {
                    return Some(v.trim().to_string());
                }
            }
        }
    }
    None
}

fn build_safe_remote_target_url(
    base_url_raw: &str,
    subpath: &str,
    query: Option<&str>,
) -> Result<url::Url, &'static str> {
    let clean_base = normalize_http_base_url(base_url_raw).map_err(|_| "Invalid profile URL")?;
    let base_url = url::Url::parse(&clean_base).map_err(|_| "Invalid profile URL")?;

    let trimmed = subpath.trim_start_matches('/');
    if trimmed.contains("..")
        || trimmed.contains('\\')
        || trimmed.contains('@')
        || trimmed.contains("://")
        || trimmed.chars().any(|c| c.is_control())
    {
        return Err("Invalid proxy target path");
    }

    let mut full = if trimmed.is_empty() {
        clean_base
    } else {
        format!("{clean_base}/{trimmed}")
    };
    if let Some(q) = query {
        if !q.is_empty() {
            full.push('?');
            full.push_str(q);
        }
    }

    let target = url::Url::parse(&full).map_err(|_| "Malformed proxy target URL")?;
    if target.origin() != base_url.origin() {
        return Err("Proxy target origin mismatch");
    }
    Ok(target)
}

async fn login_remote_sid(state: &WebState, profile: &RemotePcProfile) -> Option<String> {
    if profile.password_enc.is_empty() && profile.pin_enc.is_empty() {
        return None;
    }
    let login_url = format!("{}/api/v2/auth/login", profile.base_url);
    let resp = state
        .proxy_client
        .post(&login_url)
        .timeout(Duration::from_secs(8))
        .json(&serde_json::json!({
            "username": profile.username,
            "password": profile.password_enc,
            "pin": profile.pin_enc
        }))
        .send()
        .await
        .ok()?;
    let sid = extract_sid_from_reqwest_headers(resp.headers())?;
    if let Ok(mut map) = state.remote_sessions.write() {
        map.insert(profile.id.clone(), sid.clone());
    }
    Some(sid)
}

async fn attach_remote_auth(
    state: &WebState,
    profile: &RemotePcProfile,
    mut req: reqwest::RequestBuilder,
) -> reqwest::RequestBuilder {
    if !profile.token_enc.is_empty() {
        req = req.header("Authorization", format!("Bearer {}", profile.token_enc));
    } else if !profile.pin_enc.is_empty() {
        req = req.header("x-storm-pin", &profile.pin_enc);
    } else if !profile.password_enc.is_empty() {
        let cached_sid = state
            .remote_sessions
            .read()
            .ok()
            .and_then(|m| m.get(&profile.id).cloned());
        let sid = match cached_sid {
            Some(s) => s,
            None => login_remote_sid(state, profile).await.unwrap_or_default(),
        };
        if !sid.is_empty() {
            req = req.header("Cookie", format!("SID={sid}"));
        }
    }
    req
}

async fn remote_proxy_root(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    AxumPath(profile_id): AxumPath<String>,
    OriginalUri(orig_uri): OriginalUri,
    req: axum::extract::Request,
) -> Response {
    handle_remote_proxy(state, peer_ip, profile_id, String::new(), orig_uri, req).await
}

async fn remote_proxy_rest(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    AxumPath((profile_id, rest)): AxumPath<(String, String)>,
    OriginalUri(orig_uri): OriginalUri,
    req: axum::extract::Request,
) -> Response {
    handle_remote_proxy(state, peer_ip, profile_id, rest, orig_uri, req).await
}

async fn handle_remote_proxy(
    state: Arc<WebState>,
    peer_ip: SocketAddr,
    profile_id: String,
    rest: String,
    orig_uri: axum::http::Uri,
    req: axum::extract::Request,
) -> Response {
    let query_map: HashMap<String, String> = orig_uri
        .query()
        .map(|q| {
            url::form_urlencoded::parse(q.as_bytes())
                .into_owned()
                .collect()
        })
        .unwrap_or_default();

    if let Err(r) = check_auth(&state, peer_ip, req.headers(), Some(&query_map)) {
        return r;
    }

    let Some(profile) = state.engine.pairing.get_remote_pc(&profile_id) else {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "ok": false, "error": "Remote PC profile not found" })),
        )
            .into_response();
    };

    let target_url = match build_safe_remote_target_url(&profile.base_url, &rest, orig_uri.query())
    {
        Ok(u) => u,
        Err(err) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": err })),
            )
                .into_response();
        }
    };

    let Ok(req_method) = reqwest::Method::from_bytes(req.method().as_str().as_bytes()) else {
        return (StatusCode::METHOD_NOT_ALLOWED, "Unsupported method").into_response();
    };
    let inbound_ct = req
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let inbound_range = req
        .headers()
        .get(RANGE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);

    let body_bytes = match axum::body::to_bytes(req.into_body(), MAX_UPLOAD_BODY_BYTES).await {
        Ok(b) => b,
        Err(_) => {
            return (
                StatusCode::PAYLOAD_TOO_LARGE,
                Json(serde_json::json!({ "ok": false, "error": "Request body too large" })),
            )
                .into_response();
        }
    };

    let build_outbound = |sid_override: Option<String>| {
        let mut builder = state
            .proxy_client
            .request(req_method.clone(), target_url.clone());
        if let Some(ref ct) = inbound_ct {
            builder = builder.header("Content-Type", ct);
        }
        if let Some(ref rng) = inbound_range {
            builder = builder.header("Range", rng);
        }
        if !body_bytes.is_empty() {
            builder = builder.body(body_bytes.clone());
        }
        if let Some(sid) = sid_override {
            builder = builder.header("Cookie", format!("SID={sid}"));
        }
        builder
    };

    let outbound = attach_remote_auth(&state, &profile, build_outbound(None)).await;
    let mut upstream_resp = match outbound.send().await {
        Ok(r) => r,
        Err(err) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({
                    "ok": false,
                    "error": format!("Remote PC request failed: {err}")
                })),
            )
                .into_response();
        }
    };

    if upstream_resp.status() == reqwest::StatusCode::FORBIDDEN
        && profile.token_enc.is_empty()
        && profile.pin_enc.is_empty()
        && !profile.password_enc.is_empty()
    {
        if let Some(fresh_sid) = login_remote_sid(&state, &profile).await {
            if let Ok(retried) = build_outbound(Some(fresh_sid)).send().await {
                upstream_resp = retried;
            }
        }
    }

    let status = StatusCode::from_u16(upstream_resp.status().as_u16())
        .unwrap_or(StatusCode::BAD_GATEWAY);
    let mut resp_builder = Response::builder().status(status);
    let mut forced_download = false;
    if let Some(ct_val) = upstream_resp.headers().get("content-type").and_then(|v| v.to_str().ok()) {
        let ct_low = ct_val.trim().to_ascii_lowercase();
        let is_active_script_or_markup = ct_low.starts_with("text/html")
            || ct_low.starts_with("application/xhtml")
            || ct_low.starts_with("image/svg")
            || ct_low.starts_with("text/javascript")
            || ct_low.starts_with("application/javascript")
            || ct_low.starts_with("text/xml")
            || ct_low.starts_with("application/xml");
        if is_active_script_or_markup {
            forced_download = true;
            resp_builder = resp_builder.header(
                axum::http::header::CONTENT_TYPE,
                HeaderValue::from_static("application/octet-stream"),
            );
        } else if let Ok(hv) = HeaderValue::from_str(ct_val) {
            resp_builder = resp_builder.header(axum::http::header::CONTENT_TYPE, hv);
        }
    }
    if forced_download {
        resp_builder = resp_builder.header(
            axum::http::header::CONTENT_DISPOSITION,
            HeaderValue::from_static("attachment"),
        );
    } else if let Some(cd_val) = upstream_resp.headers().get("content-disposition").and_then(|v| v.to_str().ok()) {
        let clean_cd: String = cd_val.chars().filter(|c| !c.is_control()).collect();
        if let Ok(hv) = HeaderValue::from_str(&clean_cd) {
            resp_builder = resp_builder.header(axum::http::header::CONTENT_DISPOSITION, hv);
        }
    }
    for hdr_name in ["accept-ranges", "content-range", "content-length"] {
        if let Some(val) = upstream_resp.headers().get(hdr_name) {
            if let (Ok(hn), Ok(hv)) = (
                HeaderName::from_bytes(hdr_name.as_bytes()),
                HeaderValue::from_bytes(val.as_bytes()),
            ) {
                resp_builder = resp_builder.header(hn, hv);
            }
        }
    }

    let stream = reqwest_chunk_stream(upstream_resp);
    resp_builder
        .body(Body::from_stream(stream))
        .unwrap_or_else(|_| (StatusCode::BAD_GATEWAY, "Proxy response error").into_response())
}

fn reqwest_chunk_stream(
    resp: reqwest::Response,
) -> impl futures_util::Stream<Item = Result<Bytes, std::io::Error>> + Send {
    futures_util::stream::unfold(resp, |mut r| async move {
        match r.chunk().await {
            Ok(Some(chunk)) => Some((Ok(chunk), r)),
            Ok(None) => None,
            Err(err) => Some((Err(std::io::Error::other(err)), r)),
        }
    })
}

async fn remote_stream(
    State(state): State<Arc<WebState>>,
    ConnectInfo(peer_ip): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    AxumPath(profile_id): AxumPath<String>,
) -> Response {
    if let Err(r) = check_auth(&state, peer_ip, &headers, Some(&q)) {
        return r;
    }
    let Some(profile) = state.engine.pairing.get_remote_pc(&profile_id) else {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "ok": false, "error": "Remote PC profile not found" })),
        )
            .into_response();
    };
    let target_url = match build_safe_remote_target_url(&profile.base_url, "api/storm/stream", None)
    {
        Ok(u) => u,
        Err(err) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": err })),
            )
                .into_response();
        }
    };

    let req = state
        .proxy_client
        .get(target_url)
        .timeout(Duration::from_secs(3600));
    let req = attach_remote_auth(&state, &profile, req).await;
    let resp = match req.send().await {
        Ok(r) if r.status().is_success() => r,
        Ok(r) => {
            let status = StatusCode::from_u16(r.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
            return (status, "Remote SSE stream rejected").into_response();
        }
        Err(err) => {
            return (
                StatusCode::BAD_GATEWAY,
                format!("Remote SSE stream unreachable: {err}"),
            )
                .into_response();
        }
    };

    Response::builder()
        .status(StatusCode::OK)
        .header(CONTENT_TYPE, "text/event-stream; charset=utf-8")
        .header("cache-control", "no-cache")
        .body(Body::from_stream(reqwest_chunk_stream(resp)))
        .unwrap_or_else(|_| (StatusCode::BAD_GATEWAY, "Stream error").into_response())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{MinervaStatus, SystemMetrics, UpdateInfo};

    #[test]
    fn ct_eq_checks_exact_bytes_and_lengths() {
        assert!(ct_eq(b"", b""));
        assert!(ct_eq(b"secret-pin-1234", b"secret-pin-1234"));
        assert!(!ct_eq(b"secret-pin-1234", b"secret-pin-1235"));
        assert!(!ct_eq(b"short", b"longer"));
        assert!(!ct_eq(b"longer", b"short"));
    }

    #[test]
    fn is_allowed_cors_origin_allows_local_rfc1918_and_minerva() {
        assert!(is_allowed_cors_origin("http://localhost:18090", None));
        assert!(is_allowed_cors_origin("https://localhost", None));
        assert!(is_allowed_cors_origin("http://127.0.0.1:8080", None));
        assert!(is_allowed_cors_origin("http://[::1]:18090", None));
        assert!(is_allowed_cors_origin("http://192.168.1.42:18090", None));
        assert!(is_allowed_cors_origin("http://10.0.0.5:3800", None));
        assert!(is_allowed_cors_origin("http://172.16.0.1:3800", None));
        assert!(is_allowed_cors_origin("http://172.31.255.254:3800", None));
        assert!(is_allowed_cors_origin("https://stormgamesworld.ru", None));
        assert!(is_allowed_cors_origin("https://minerva.custom.local:3800", Some("minerva.custom.local")));

        assert!(!is_allowed_cors_origin("http://172.15.0.1:3800", None));
        assert!(!is_allowed_cors_origin("http://172.32.0.1:3800", None));
        assert!(!is_allowed_cors_origin("https://evil.example.com", None));
        assert!(!is_allowed_cors_origin("http://localhost.evil.com", None));
        assert!(!is_allowed_cors_origin("ftp://localhost:21", None));
        assert!(!is_allowed_cors_origin("not-a-url", None));
    }

    #[test]
    fn login_rate_limiter_locks_and_resets() {
        let mut map: HashMap<IpAddr, (u32, Instant)> = HashMap::new();
        let ip: IpAddr = "192.168.1.50".parse().unwrap();
        let base = Instant::now();

        for i in 0..9 {
            record_login_failure_in(&mut map, ip, base + Duration::from_secs(i));
            assert!(!check_login_rate_limit(
                &map,
                ip,
                base + Duration::from_secs(i)
            ));
        }
        record_login_failure_in(&mut map, ip, base + Duration::from_secs(10));
        assert!(check_login_rate_limit(
            &map,
            ip,
            base + Duration::from_secs(20)
        ));
        assert!(!check_login_rate_limit(
            &map,
            ip,
            base + Duration::from_secs(75)
        ));

        reset_login_failures_in(&mut map, ip);
        assert!(!check_login_rate_limit(
            &map,
            ip,
            base + Duration::from_secs(20)
        ));
    }

    #[test]
    fn session_cap_evicts_oldest_at_128() {
        let mut map = HashMap::new();
        let base = Instant::now();
        for i in 0..150u64 {
            insert_session_capped(
                &mut map,
                format!("tok_{i}"),
                base + Duration::from_millis(i),
            );
        }
        assert_eq!(map.len(), MAX_SESSIONS);
        assert!(!map.contains_key("tok_0"));
        assert!(!map.contains_key("tok_21"));
        assert!(map.contains_key("tok_149"));
    }

    #[test]
    fn validate_remote_settings_rejects_rce_and_unc_allows_normal_pwa() {
        let cur = AppSettings::default();
        let mut ok_update = cur.clone();
        ok_update.theme = "day".to_string();
        ok_update.dl_limit_kib = 2048;
        assert!(validate_remote_settings_update(&cur, &ok_update, &serde_json::json!({})).is_ok());

        let mut bad_cmd_flag = cur.clone();
        bad_cmd_flag.post_download_cmd_enabled = true;
        assert!(
            validate_remote_settings_update(&cur, &bad_cmd_flag, &serde_json::json!({})).is_err()
        );

        let mut bad_cmd = cur.clone();
        bad_cmd.post_download_cmd = "cmd.exe /c calc".to_string();
        assert!(validate_remote_settings_update(&cur, &bad_cmd, &serde_json::json!({})).is_err());

        let mut bad_bind = cur.clone();
        bad_bind.bind_interface = "Ethernet".to_string();
        assert!(validate_remote_settings_update(&cur, &bad_bind, &serde_json::json!({})).is_err());

        let mut bad_lan = cur.clone();
        bad_lan.web_bypass_localhost = false;
        assert!(validate_remote_settings_update(&cur, &bad_lan, &serde_json::json!({})).is_err());

        let mut bad_unc = cur.clone();
        bad_unc.download_dir = r"\\evil\share\dl".to_string();
        assert!(validate_remote_settings_update(&cur, &bad_unc, &serde_json::json!({})).is_err());

        assert!(validate_remote_settings_update(
            &cur,
            &cur,
            &serde_json::json!({ "auto_task_snapshot_dir": r"\\evil\share\snaps" })
        )
        .is_err());
    }

    #[test]
    fn parse_comma_tags_splits_and_trims() {
        assert_eq!(
            parse_comma_tags(Some(" verify, , games ,action ")),
            vec!["verify".to_string(), "games".to_string(), "action".to_string()]
        );
        assert!(parse_comma_tags(None).is_empty());
    }

    #[test]
    fn compact_state_for_stream_strips_qr_and_icon_only() {
        let state = FullAppState {
            version: env!("CARGO_PKG_VERSION").to_string(),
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
            listen_port: 51413,
            external_ip: None,
            lan_ip: None,
            web_url: Some("http://127.0.0.1:18090".to_string()),
            web_qr_svg: Some("<svg>qr</svg>".to_string()),
            magnet_associated: false,
            torrent_associated: false,
            minerva: MinervaStatus::default(),
            minerva_error_code: String::new(),
            update_info: UpdateInfo::default(),
            system: SystemMetrics::default(),
            logs: Vec::new(),
            app_icon_data_uri: "data:image/png;base64,AAA".to_string(),
            completed_event_seq: 0,
            last_completed_name: None,
            ..Default::default()
        };
        assert!(state.web_qr_svg.is_some());
        let compacted = compact_state_for_stream(state);
        assert!(compacted.web_qr_svg.is_none());
        assert!(compacted.app_icon_data_uri.is_empty());
    }

    #[tokio::test]
    async fn storm_minerva_sync_consumes_non_empty_json_body() {
        fn assert_post_handler<H, T>(_handler: H)
        where
            H: axum::handler::Handler<T, Arc<WebState>>,
            T: 'static,
        {
        }
        assert_post_handler(storm_minerva_sync);

        let req = axum::http::Request::builder()
            .method(Method::POST)
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"source":"test"}"#))
            .unwrap();
        let extracted = <Bytes as axum::extract::FromRequest<()>>::from_request(req, &())
            .await
            .unwrap();
        assert_eq!(extracted.as_ref(), br#"{"source":"test"}"#);
    }

    #[test]
    fn remote_proxy_url_builder_prevents_traversal_and_origin_escape() {
        let ok = build_safe_remote_target_url(
            "http://192.168.1.25:18090",
            "api/storm/state",
            Some("filter=all"),
        )
        .expect("valid proxy url");
        assert_eq!(ok.as_str(), "http://192.168.1.25:18090/api/storm/state?filter=all");

        assert!(build_safe_remote_target_url("http://192.168.1.25:18090", "../etc/passwd", None).is_err());
        assert!(build_safe_remote_target_url("http://192.168.1.25:18090", "api@evil.com/x", None).is_err());
        assert!(build_safe_remote_target_url("http://192.168.1.25:18090", "http://evil.com/x", None).is_err());
        assert!(build_safe_remote_target_url("ftp://192.168.1.25:21", "api/storm/state", None).is_err());
        assert!(build_safe_remote_target_url("http://169.254.169.254", "latest/meta-data", None).is_err());
    }

    #[test]
    fn remote_pc_profile_redaction_clears_all_secrets() {
        let p = RemotePcProfile {
            id: "pc1".to_string(),
            name: "Home PC".to_string(),
            base_url: "http://192.168.1.10:18090".to_string(),
            token_enc: "tok_secret".to_string(),
            pin_enc: "4242".to_string(),
            password_enc: "pw_secret".to_string(),
            ..Default::default()
        };
        let red = p.redacted_for_ui();
        assert!(red.token_enc.is_empty());
        assert!(red.pin_enc.is_empty());
        assert!(red.password_enc.is_empty());
        assert!(red.has_token);
        assert!(red.has_pin);
        assert!(red.has_password);
    }

    #[test]
    fn security_hardening_host_cors_and_stream_disposition() {
        assert!(is_allowed_request_host("127.0.0.1:18090"));
        assert!(is_allowed_request_host("localhost:18090"));
        assert!(is_allowed_request_host("192.168.1.10:18090"));
        assert!(is_allowed_request_host("100.64.12.34:18090"));
        assert!(is_allowed_request_host("my-pc.tail123.ts.net:18090"));
        assert!(!is_allowed_request_host("evil.attacker.com:18090"));

        assert!(is_allowed_cors_origin("http://100.64.12.34:18090", None));
        assert!(is_allowed_cors_origin("https://my-pc.tail123.ts.net", None));
        assert!(!is_allowed_cors_origin("https://evil.example.com", None));

        assert!(build_safe_stream_disposition("banner.svg").starts_with("attachment;"));
        assert!(build_safe_stream_disposition("index.html").starts_with("attachment;"));
        assert!(build_safe_stream_disposition("movie.mp4").starts_with("inline;"));

        let cur = AppSettings::default();
        let mut bad_pw = cur.clone();
        bad_pw.web_password = "newpw".to_string();
        assert!(validate_remote_settings_update(&cur, &bad_pw, &serde_json::json!({})).is_err());

        let mut bad_dl = cur.clone();
        bad_dl.download_dir = "C:\\Temp".to_string();
        assert!(validate_remote_settings_update(&cur, &bad_dl, &serde_json::json!({})).is_err());
    }

    #[test]
    fn etag_and_ipc_token_validation_work() {
        let etag = fnv1a_64_etag(b"storm-prism");
        assert!(etag.starts_with('"') && etag.ends_with('"'));
        let mut headers = HeaderMap::new();
        headers.insert(
            axum::http::header::IF_NONE_MATCH,
            HeaderValue::from_str(&etag).expect("valid etag header"),
        );
        assert!(if_none_match_matches(&headers, &etag));
        assert!(!if_none_match_matches(&headers, "\"other-etag\""));

        let good_tok = "0123456789abcdef".repeat(4);
        assert!(is_valid_ipc_token(&good_tok));
        assert!(!is_valid_ipc_token("short"));
        assert!(!is_valid_ipc_token(&"z".repeat(64)));
    }

    #[test]
    fn storm_info_omits_instance_id_and_unc_is_detected() {
        assert!(crate::network_guard::is_unc_path("\\\\server\\share\\file"));
        assert!(crate::network_guard::is_unc_path("//server/share"));
        assert!(!crate::network_guard::is_unc_path("C:\\Downloads"));
        // Verify storm_info source no longer embeds instance_id in its public JSON response.
        let src = include_str!("web.rs");
        let start = src.find("async fn storm_info(").expect("storm_info fn exists");
        let body = &src[start..start + 1200];
        assert!(
            !body.contains("\"instance_id\""),
            "storm_info must not expose instance_id publicly"
        );
    }
}
