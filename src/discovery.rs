use std::collections::{HashSet, VecDeque};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use rand::Rng;
use serde::{Deserialize, Serialize};
use tokio::net::UdpSocket;

use crate::engine::TorrentEngine;
use crate::models::{PairedDevice, PairedDeviceInfo, RemotePcProfile};
use crate::network_guard;
use crate::storage;
use crate::updater::{sha256_bytes, sha256_hex};

pub const DISCOVERY_PORT: u16 = 51414;
pub const DISCOVER_PROBE: &[u8] = b"STORM_TORRENT_DISCOVER_V1";
pub const PAIR_CODE_TTL_SECS: i64 = 300;
pub const MAX_PAIRED_DEVICES: usize = 32;
const MAX_BEACON_BYTES: usize = 4096;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct DiscoveredPc {
    pub app: String,
    pub version: String,
    pub host_name: String,
    pub lan_ip: String,
    pub web_port: u16,
    pub auth_required: bool,
    pub pairing_enabled: bool,
    pub instance_id: String,
    pub tailscale_ips: Vec<String>,
}

impl Default for DiscoveredPc {
    fn default() -> Self {
        Self {
            app: "STORM TORRENT".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            host_name: String::new(),
            lan_ip: String::new(),
            web_port: 18090,
            auth_required: false,
            pairing_enabled: false,
            instance_id: String::new(),
            tailscale_ips: Vec::new(),
        }
    }
}

pub fn detect_host_name() -> String {
    sysinfo::System::host_name()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            std::env::var("COMPUTERNAME")
                .or_else(|_| std::env::var("HOSTNAME"))
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_else(|| "STORM-PC".to_string())
}

pub(crate) fn is_cgnat_tailscale(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    o[0] == 100 && (o[1] & 0xC0) == 64
}

pub fn detect_tailscale_ips() -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let interfaces = network_guard::list_network_interfaces();

    // Prioritize Tailscale 100.64.0.0/10 addresses first.
    for iface in &interfaces {
        if !iface.is_up {
            continue;
        }
        for raw in &iface.ipv4 {
            if let Ok(v4) = raw.parse::<Ipv4Addr>() {
                if is_cgnat_tailscale(v4) && seen.insert(raw.clone()) {
                    out.push(raw.clone());
                }
            }
        }
    }

    // Also include other active VPN adapter IPv4 addresses.
    for iface in &interfaces {
        if !iface.is_up || !iface.is_vpn {
            continue;
        }
        for raw in &iface.ipv4 {
            if let Ok(v4) = raw.parse::<Ipv4Addr>() {
                if !v4.is_loopback() && !v4.is_unspecified() && seen.insert(raw.clone()) {
                    out.push(raw.clone());
                }
            }
        }
    }

    out
}

pub fn build_beacon(engine: &TorrentEngine) -> Option<DiscoveredPc> {
    let s = engine.settings.read().unwrap_or_else(|e| e.into_inner());
    if !s.web_enabled || !s.web_allow_lan {
        return None;
    }
    let auth_required = !s.web_password.is_empty() || !s.web_pin.is_empty();
    let lan_ip = storage::get_lan_ip().unwrap_or_else(|| "127.0.0.1".to_string());
    Some(DiscoveredPc {
        app: "STORM TORRENT".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        host_name: detect_host_name(),
        lan_ip,
        web_port: s.web_port,
        auth_required,
        pairing_enabled: true,
        instance_id: storage::get_or_create_instance_id(),
        tailscale_ips: detect_tailscale_ips(),
    })
}

pub fn encode_beacon(pc: &DiscoveredPc) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(pc)
}

pub fn decode_beacon(bytes: &[u8]) -> Option<DiscoveredPc> {
    if bytes.is_empty() || bytes.len() > MAX_BEACON_BYTES {
        return None;
    }
    let parsed = serde_json::from_slice::<DiscoveredPc>(bytes).ok()?;
    if parsed.app != "STORM TORRENT" || parsed.web_port == 0 || parsed.lan_ip.trim().is_empty() {
        return None;
    }
    Some(parsed)
}

pub fn spawn_lan_discovery_responder(engine: Arc<TorrentEngine>) {
    let task = async move {
        let bind_addr = SocketAddr::from(([0, 0, 0, 0], DISCOVERY_PORT));
        let socket = match UdpSocket::bind(bind_addr).await {
            Ok(sock) => sock,
            Err(err) => {
                engine.log(
                    "warn",
                    format!("LAN UDP discovery responder failed to bind {bind_addr}: {err}"),
                );
                return;
            }
        };
        let _ = socket.set_broadcast(true);
        engine.log(
            "info",
            format!("LAN UDP discovery responder listening on udp://{bind_addr}"),
        );

        let mut buf = [0u8; 512];
        let mut recent_peers: VecDeque<(IpAddr, Instant)> = VecDeque::with_capacity(64);

        loop {
            let Ok((len, src_addr)) = socket.recv_from(&mut buf).await else {
                tokio::time::sleep(Duration::from_millis(50)).await;
                continue;
            };
            let payload = buf[..len].trim_ascii();
            if payload != DISCOVER_PROBE {
                continue;
            }

            // Simple burst guard: at most 1 reply per peer IP every 200ms
            let now = Instant::now();
            while recent_peers
                .front()
                .is_some_and(|(_, ts)| now.duration_since(*ts) > Duration::from_secs(2))
            {
                recent_peers.pop_front();
            }
            if recent_peers
                .iter()
                .rev()
                .any(|(ip, ts)| *ip == src_addr.ip() && now.duration_since(*ts) < Duration::from_millis(200))
            {
                continue;
            }
            if recent_peers.len() >= 64 {
                recent_peers.pop_front();
            }
            recent_peers.push_back((src_addr.ip(), now));

            let Some(beacon) = build_beacon(&engine) else {
                continue;
            };
            if let Ok(bytes) = encode_beacon(&beacon) {
                let _ = socket.send_to(&bytes, src_addr).await;
            }
        }
    };

    if let Ok(handle) = tokio::runtime::Handle::try_current() {
        handle.spawn(task);
    } else {
        std::thread::Builder::new()
            .name("storm-lan-discovery".to_string())
            .spawn(move || {
                if let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                {
                    rt.block_on(task);
                }
            })
            .ok();
    }
}

pub async fn discover_lan_pcs(timeout_ms: u64) -> Vec<DiscoveredPc> {
    let wait_ms = timeout_ms.clamp(150, 10_000);
    let Ok(socket) = UdpSocket::bind(SocketAddr::from(([0, 0, 0, 0], 0))).await else {
        return Vec::new();
    };
    let _ = socket.set_broadcast(true);

    let mut targets: Vec<SocketAddr> = vec![
        SocketAddr::from(([255, 255, 255, 255], DISCOVERY_PORT)),
        SocketAddr::from(([127, 0, 0, 1], DISCOVERY_PORT)),
    ];
    if let Some(ip_str) = storage::get_lan_ip() {
        if let Ok(v4) = ip_str.parse::<Ipv4Addr>() {
            let o = v4.octets();
            let directed_bcast = Ipv4Addr::new(o[0], o[1], o[2], 255);
            let sa = SocketAddr::from((directed_bcast, DISCOVERY_PORT));
            if !targets.contains(&sa) {
                targets.push(sa);
            }
        }
    }

    for target in targets {
        let _ = socket.send_to(DISCOVER_PROBE, target).await;
    }

    let deadline = tokio::time::Instant::now() + Duration::from_millis(wait_ms);
    let mut results = Vec::new();
    let mut seen_keys = HashSet::new();
    let mut buf = [0u8; MAX_BEACON_BYTES];

    loop {
        let now = tokio::time::Instant::now();
        if now >= deadline {
            break;
        }
        let rem = deadline - now;
        match tokio::time::timeout(rem, socket.recv_from(&mut buf)).await {
            Ok(Ok((len, src_addr))) => {
                let Some(mut pc) = decode_beacon(&buf[..len]) else {
                    continue;
                };
                if !src_addr.ip().is_loopback()
                    && (pc.lan_ip.trim().is_empty()
                        || pc.lan_ip == "127.0.0.1"
                        || pc.lan_ip == "0.0.0.0")
                {
                    pc.lan_ip = src_addr.ip().to_string();
                }
                let dedup_key = if !pc.instance_id.trim().is_empty() {
                    pc.instance_id.clone()
                } else {
                    format!("{}:{}", pc.lan_ip, pc.web_port)
                };
                if seen_keys.insert(dedup_key) {
                    results.push(pc);
                }
            }
            Ok(Err(_)) => break,
            Err(_) => break,
        }
    }

    results
}

pub fn ct_eq_str(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[derive(Debug, Clone)]
pub struct ActivePairingCode {
    pub code: String,
    pub expires_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedPairingTarget {
    pub base_url: String,
    pub code: Option<String>,
    pub name: Option<String>,
}

pub fn normalize_http_base_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Empty URL".to_string());
    }
    let parsed = url::Url::parse(trimmed).map_err(|e| format!("Invalid URL: {e}"))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(format!("Unsupported URL scheme '{}'", parsed.scheme()));
    }
    let Some(host) = parsed.host_str() else {
        return Err("URL has no host".to_string());
    };
    let host_lower = host.trim().trim_start_matches('[').trim_end_matches(']').to_ascii_lowercase();
    if host_lower == "localhost" || host_lower.ends_with(".localhost") || host_lower == "0.0.0.0" {
        return Err("Blocked loopback or unspecified host".to_string());
    }
    if let Ok(ip) = host_lower.parse::<IpAddr>() {
        let blocked = match ip {
            IpAddr::V4(v4) => v4.is_loopback() || v4.is_unspecified() || v4.is_link_local(),
            IpAddr::V6(v6) => {
                let seg0 = v6.segments()[0];
                let is_link_local = (seg0 & 0xffc0) == 0xfe80;
                let mapped_blocked = v6
                    .to_ipv4_mapped()
                    .is_some_and(|v4| v4.is_loopback() || v4.is_unspecified() || v4.is_link_local());
                v6.is_loopback() || v6.is_unspecified() || is_link_local || mapped_blocked
            }
        };
        if blocked {
            return Err("Blocked loopback, unspecified, or link-local IP host".to_string());
        }
    }
    let mut out = format!("{}://{}", parsed.scheme(), host);
    if let Some(port) = parsed.port() {
        out.push(':');
        out.push_str(&port.to_string());
    }
    Ok(out)
}

pub fn build_pairing_uri(lan_ip: &str, web_port: u16, code: &str, host_name: &str) -> String {
    let target_url = format!("http://{lan_ip}:{web_port}");
    if let Ok(mut u) = url::Url::parse("stormtorrent://pair") {
        u.query_pairs_mut()
            .append_pair("url", &target_url)
            .append_pair("code", code)
            .append_pair("name", host_name);
        return u.to_string();
    }
    format!("stormtorrent://pair?url={target_url}&code={code}&name={host_name}")
}

pub fn build_browser_pair_url(lan_ip: &str, web_port: u16, code: &str) -> String {
    format!("http://{lan_ip}:{web_port}/#pair={code}")
}

pub fn parse_pairing_target(raw: &str) -> Result<ParsedPairingTarget, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Pairing target is empty".to_string());
    }

    if trimmed.to_ascii_lowercase().starts_with("stormtorrent://") {
        let parsed = url::Url::parse(trimmed).map_err(|e| format!("Invalid pairing URI: {e}"))?;
        let mut target_url = String::new();
        let mut code = None;
        let mut name = None;
        for (k, v) in parsed.query_pairs() {
            let val = v.trim().to_string();
            if val.is_empty() {
                continue;
            }
            match k.as_ref() {
                "url" => target_url = val,
                "code" => code = Some(val),
                "name" => name = Some(val),
                _ => {}
            }
        }
        let base_url = normalize_http_base_url(&target_url)?;
        return Ok(ParsedPairingTarget {
            base_url,
            code,
            name,
        });
    }

    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else if let Some((host_only, rest)) = trimmed.split_once('/') {
        if host_only.contains(':') || host_only.starts_with('[') {
            format!("http://{host_only}/{rest}")
        } else {
            format!("http://{host_only}:18090/{rest}")
        }
    } else if trimmed.contains(':') && !trimmed.ends_with(']') {
        format!("http://{trimmed}")
    } else {
        format!("http://{trimmed}:18090")
    };

    let parsed = url::Url::parse(&candidate).map_err(|e| format!("Invalid target URL: {e}"))?;
    let base_url = normalize_http_base_url(parsed.as_str())?;
    let mut code = None;

    for (k, v) in parsed.query_pairs() {
        if k == "pair" || k == "code" {
            let val = v.trim().to_string();
            if !val.is_empty() {
                code = Some(val);
            }
        }
    }
    if code.is_none() {
        if let Some(frag) = parsed.fragment() {
            for part in frag.split('&') {
                if let Some((k, v)) = part.split_once('=') {
                    if k.trim() == "pair" || k.trim() == "code" {
                        let val = v.trim().to_string();
                        if !val.is_empty() {
                            code = Some(val);
                            break;
                        }
                    }
                }
            }
        }
    }

    Ok(ParsedPairingTarget {
        base_url,
        code,
        name: None,
    })
}

pub struct PairingStore {
    active_code: Mutex<Option<ActivePairingCode>>,
    devices: RwLock<Vec<PairedDevice>>,
    remote_pcs: RwLock<Vec<RemotePcProfile>>,
    persist_to_disk: bool,
}

impl PairingStore {
    pub fn new_loaded() -> Self {
        Self {
            active_code: Mutex::new(None),
            devices: RwLock::new(storage::load_paired_devices()),
            remote_pcs: RwLock::new(storage::load_remote_pcs()),
            persist_to_disk: true,
        }
    }

    #[cfg(test)]
    pub fn new_in_memory() -> Self {
        Self {
            active_code: Mutex::new(None),
            devices: RwLock::new(Vec::new()),
            remote_pcs: RwLock::new(Vec::new()),
            persist_to_disk: false,
        }
    }

    pub fn generate_code(&self, now_ts: i64) -> (String, i64) {
        let num: u32 = rand::rng().random_range(0..1_000_000);
        let code = format!("{num:06}");
        let expires_at = now_ts.saturating_add(PAIR_CODE_TTL_SECS);
        let mut guard = self.active_code.lock().unwrap_or_else(|e| e.into_inner());
        *guard = Some(ActivePairingCode {
            code: code.clone(),
            expires_at,
        });
        (code, expires_at)
    }

    pub fn active_code(&self, now_ts: i64) -> Option<(String, i64)> {
        let mut guard = self.active_code.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(cur) = guard.as_ref() {
            if now_ts <= cur.expires_at {
                return Some((cur.code.clone(), cur.expires_at));
            }
            *guard = None;
        }
        None
    }

    pub fn redeem_code(&self, candidate: &str, now_ts: i64) -> bool {
        let clean = candidate.trim();
        if clean.is_empty() {
            return false;
        }
        let mut guard = self.active_code.lock().unwrap_or_else(|e| e.into_inner());
        let Some(cur) = guard.as_ref() else {
            return false;
        };
        if now_ts > cur.expires_at {
            *guard = None;
            return false;
        }
        if ct_eq_str(clean, &cur.code) {
            *guard = None;
            return true;
        }
        false
    }

    pub fn issue_device_token(
        &self,
        device_name: &str,
        now_ts: i64,
    ) -> Result<(String, PairedDevice), String> {
        let mut raw_token = [0u8; 32];
        rand::rng().fill(&mut raw_token);
        let token: String = raw_token.iter().map(|b| format!("{b:02x}")).collect();
        let token_hash = sha256_hex(&sha256_bytes(token.as_bytes()));

        let mut id_bytes = [0u8; 8];
        rand::rng().fill(&mut id_bytes);
        let id: String = id_bytes.iter().map(|b| format!("{b:02x}")).collect();

        let clean_name = device_name
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .take(64)
            .collect::<String>();
        let name = if clean_name.is_empty() {
            "Mobile Device".to_string()
        } else {
            clean_name
        };

        let device = PairedDevice {
            id,
            name,
            created_at: now_ts,
            last_used_at: now_ts,
            token_hash,
        };

        let (prev_snapshot, snapshot) = {
            let mut list = self.devices.write().unwrap_or_else(|e| e.into_inner());
            let prev = list.clone();
            while list.len() >= MAX_PAIRED_DEVICES {
                if let Some((idx, _)) = list
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, d)| (d.last_used_at, d.created_at))
                {
                    list.remove(idx);
                } else {
                    break;
                }
            }
            list.push(device.clone());
            (prev, list.clone())
        };

        if self.persist_to_disk {
            if let Err(err) = storage::save_paired_devices(&snapshot) {
                let mut list = self.devices.write().unwrap_or_else(|e| e.into_inner());
                *list = prev_snapshot;
                return Err(err);
            }
        }
        Ok((token, device))
    }

    pub fn verify_bearer_token(&self, token: &str, now_ts: i64) -> bool {
        let clean = token.trim();
        if clean.is_empty() {
            return false;
        }
        let candidate_hash = sha256_hex(&sha256_bytes(clean.as_bytes()));
        let mut matched_idx = None;
        {
            let list = self.devices.read().unwrap_or_else(|e| e.into_inner());
            for (idx, d) in list.iter().enumerate() {
                if ct_eq_str(&d.token_hash, &candidate_hash) {
                    matched_idx = Some((idx, d.last_used_at));
                }
            }
        }
        let Some((idx, prev_used)) = matched_idx else {
            return false;
        };
        if now_ts.saturating_sub(prev_used) >= 60 {
            let snapshot = {
                let mut list = self.devices.write().unwrap_or_else(|e| e.into_inner());
                if let Some(d) = list.get_mut(idx) {
                    if ct_eq_str(&d.token_hash, &candidate_hash) {
                        d.last_used_at = now_ts;
                    }
                }
                list.clone()
            };
            if self.persist_to_disk {
                if let Ok(handle) = tokio::runtime::Handle::try_current() {
                    handle.spawn_blocking(move || {
                        let _ = storage::save_paired_devices(&snapshot);
                    });
                } else {
                    let _ = storage::save_paired_devices(&snapshot);
                }
            }
        }
        true
    }

    pub fn list_devices_info(&self) -> Vec<PairedDeviceInfo> {
        let list = self.devices.read().unwrap_or_else(|e| e.into_inner());
        list.iter()
            .map(|d| PairedDeviceInfo {
                id: d.id.clone(),
                name: d.name.clone(),
                created_at: d.created_at,
                last_used_at: d.last_used_at,
            })
            .collect()
    }

    pub fn revoke_all_devices(&self) -> Result<usize, String> {
        let prev_code = {
            let mut code_guard = self.active_code.lock().unwrap_or_else(|e| e.into_inner());
            code_guard.take()
        };
        let (prev_list, count) = {
            let mut list = self.devices.write().unwrap_or_else(|e| e.into_inner());
            let prev = list.clone();
            let count = list.len();
            list.clear();
            (prev, count)
        };
        if self.persist_to_disk {
            if let Err(err) = storage::save_paired_devices(&[]) {
                let mut list = self.devices.write().unwrap_or_else(|e| e.into_inner());
                *list = prev_list;
                let mut code_guard = self.active_code.lock().unwrap_or_else(|e| e.into_inner());
                *code_guard = prev_code;
                return Err(err);
            }
        }
        Ok(count)
    }

    pub fn list_remote_pcs_redacted(&self) -> Vec<RemotePcProfile> {
        let list = self.remote_pcs.read().unwrap_or_else(|e| e.into_inner());
        list.iter().map(RemotePcProfile::redacted_for_ui).collect()
    }

    pub fn get_remote_pc(&self, id: &str) -> Option<RemotePcProfile> {
        let clean = id.trim();
        let list = self.remote_pcs.read().unwrap_or_else(|e| e.into_inner());
        list.iter().find(|p| p.id == clean).cloned()
    }

    pub fn upsert_remote_pc(&self, mut profile: RemotePcProfile) -> Result<RemotePcProfile, String> {
        profile.base_url = normalize_http_base_url(&profile.base_url)?;
        if profile.id.trim().is_empty() {
            let mut id_bytes = [0u8; 8];
            rand::rng().fill(&mut id_bytes);
            profile.id = id_bytes.iter().map(|b| format!("{b:02x}")).collect();
        }
        profile.has_token = !profile.token_enc.is_empty();
        profile.has_pin = !profile.pin_enc.is_empty();
        profile.has_password = !profile.password_enc.is_empty();

        let (prev_snapshot, saved, snapshot) = {
            let mut list = self.remote_pcs.write().unwrap_or_else(|e| e.into_inner());
            let prev_all = list.clone();
            let existing_idx = list.iter().position(|p| {
                p.id == profile.id
                    || (!profile.instance_id.is_empty() && p.instance_id == profile.instance_id)
                    || p.base_url.eq_ignore_ascii_case(&profile.base_url)
            });
            if let Some(idx) = existing_idx {
                let prev = &list[idx];
                if profile.created_at == 0 {
                    profile.created_at = prev.created_at;
                }
                if profile.token_enc.is_empty() && !prev.token_enc.is_empty() {
                    profile.token_enc = prev.token_enc.clone();
                    profile.has_token = true;
                }
                if profile.pin_enc.is_empty() && !prev.pin_enc.is_empty() {
                    profile.pin_enc = prev.pin_enc.clone();
                    profile.has_pin = true;
                }
                if profile.password_enc.is_empty() && !prev.password_enc.is_empty() {
                    profile.password_enc = prev.password_enc.clone();
                    profile.has_password = true;
                }
                if profile.id != prev.id && !prev.id.is_empty() {
                    profile.id = prev.id.clone();
                }
                list[idx] = profile.clone();
            } else {
                list.push(profile.clone());
            }
            (prev_all, profile.redacted_for_ui(), list.clone())
        };

        if self.persist_to_disk {
            if let Err(err) = storage::save_remote_pcs(&snapshot) {
                let mut list = self.remote_pcs.write().unwrap_or_else(|e| e.into_inner());
                *list = prev_snapshot;
                return Err(err);
            }
        }
        Ok(saved)
    }

    pub fn delete_remote_pc(&self, id: &str) -> Result<bool, String> {
        let clean = id.trim();
        let (prev_snapshot, removed, snapshot) = {
            let mut list = self.remote_pcs.write().unwrap_or_else(|e| e.into_inner());
            let prev = list.clone();
            let before = list.len();
            list.retain(|p| p.id != clean);
            (prev, list.len() < before, list.clone())
        };
        if removed && self.persist_to_disk {
            if let Err(err) = storage::save_remote_pcs(&snapshot) {
                let mut list = self.remote_pcs.write().unwrap_or_else(|e| e.into_inner());
                *list = prev_snapshot;
                return Err(err);
            }
        }
        Ok(removed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beacon_serialization_roundtrip_and_validation() {
        let pc = DiscoveredPc {
            app: "STORM TORRENT".to_string(),
            version: "3.0.0".to_string(),
            host_name: "DESKTOP-STORM".to_string(),
            lan_ip: "192.168.1.42".to_string(),
            web_port: 18090,
            auth_required: true,
            pairing_enabled: true,
            instance_id: "abcd1234".to_string(),
            tailscale_ips: vec!["100.64.0.10".to_string()],
        };
        let encoded = encode_beacon(&pc).expect("encode beacon");
        let raw_json = String::from_utf8_lossy(&encoded);
        assert!(!raw_json.contains("password"));
        assert!(!raw_json.contains("pin"));
        assert!(!raw_json.contains("token"));

        let decoded = decode_beacon(&encoded).expect("decode beacon");
        assert_eq!(decoded, pc);

        assert!(decode_beacon(b"").is_none());
        assert!(decode_beacon(b"{}").is_none());
        assert!(decode_beacon(br#"{"app":"OTHER","web_port":18090}"#).is_none());
        assert!(decode_beacon(br#"{"app":"STORM TORRENT","web_port":0}"#).is_none());
    }

    #[test]
    fn tailscale_cgnat_cidr_check() {
        assert!(is_cgnat_tailscale(Ipv4Addr::new(100, 64, 0, 1)));
        assert!(is_cgnat_tailscale(Ipv4Addr::new(100, 127, 255, 254)));
        assert!(!is_cgnat_tailscale(Ipv4Addr::new(100, 63, 255, 254)));
        assert!(!is_cgnat_tailscale(Ipv4Addr::new(100, 128, 0, 1)));
        assert!(!is_cgnat_tailscale(Ipv4Addr::new(192, 168, 1, 1)));
    }

    #[test]
    fn pairing_code_generate_redeem_expiry_and_revoke() {
        let store = PairingStore::new_in_memory();
        let t0 = 1_700_000_000i64;
        let (code, exp) = store.generate_code(t0);
        assert_eq!(code.len(), 6);
        assert!(code.chars().all(|c| c.is_ascii_digit()));
        assert_eq!(exp, t0 + PAIR_CODE_TTL_SECS);
        assert_eq!(store.active_code(t0 + 10), Some((code.clone(), exp)));

        // Wrong code must fail and not consume the active code
        assert!(!store.redeem_code("000000", t0 + 10));
        if code != "000000" {
            assert!(store.active_code(t0 + 11).is_some());
        }

        // Expired code must fail
        assert!(!store.redeem_code(&code, exp + 1));
        assert!(store.active_code(exp + 1).is_none());

        // Generate fresh code, redeem once, second redeem must fail (single-use)
        let (code2, _) = store.generate_code(t0 + 500);
        assert!(store.redeem_code(&code2, t0 + 520));
        assert!(!store.redeem_code(&code2, t0 + 521));

        // Device token issue, verify, and revoke
        let (tok, dev) = store.issue_device_token("Pixel 9", t0 + 520).expect("issue");
        assert_eq!(tok.len(), 64);
        assert_eq!(dev.name, "Pixel 9");
        assert!(store.verify_bearer_token(&tok, t0 + 530));
        assert!(!store.verify_bearer_token("wrong-token", t0 + 530));
        assert_eq!(store.list_devices_info().len(), 1);

        let revoked = store.revoke_all_devices().expect("revoke");
        assert_eq!(revoked, 1);
        assert!(!store.verify_bearer_token(&tok, t0 + 540));
        assert!(store.list_devices_info().is_empty());
    }

    #[test]
    fn parse_pairing_target_handles_all_formats() {
        let uri = build_pairing_uri("192.168.1.42", 18090, "654321", "MY-PC");
        let parsed = parse_pairing_target(&uri).expect("parse stormtorrent://");
        assert_eq!(parsed.base_url, "http://192.168.1.42:18090");
        assert_eq!(parsed.code.as_deref(), Some("654321"));
        assert_eq!(parsed.name.as_deref(), Some("MY-PC"));

        let browser = build_browser_pair_url("192.168.1.42", 18090, "112233");
        let parsed_b = parse_pairing_target(&browser).expect("parse browser #pair");
        assert_eq!(parsed_b.base_url, "http://192.168.1.42:18090");
        assert_eq!(parsed_b.code.as_deref(), Some("112233"));

        let parsed_ip = parse_pairing_target("100.64.0.9:19000").expect("parse bare IP:Port");
        assert_eq!(parsed_ip.base_url, "http://100.64.0.9:19000");
        assert_eq!(parsed_ip.code, None);

        let parsed_ts = parse_pairing_target("https://desktop.tailnet.ts.net").expect("parse https");
        assert_eq!(parsed_ts.base_url, "https://desktop.tailnet.ts.net");

        assert!(parse_pairing_target("file:///etc/passwd").is_err());
        assert!(parse_pairing_target("http://169.254.169.254/latest").is_err());
        assert!(parse_pairing_target("http://127.0.0.1:18090").is_err());
        assert!(parse_pairing_target("http://localhost:18090").is_err());
        assert!(parse_pairing_target("http://[::1]:18090").is_err());
        assert!(parse_pairing_target("http://0.0.0.0:18090").is_err());
        assert!(parse_pairing_target("http://[::ffff:127.0.0.1]:18090").is_err());
    }
}
