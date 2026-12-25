use std::collections::HashSet;
#[cfg(target_os = "windows")]
use std::ffi::c_void;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
#[cfg(target_os = "windows")]
use std::net::Ipv6Addr;
use std::path::{Path, PathBuf};
#[cfg(target_os = "windows")]
use std::ptr;
use std::time::Duration;

use chrono::Utc;
use serde::Deserialize;
use tokio::net::TcpStream;
use url::Url;
#[cfg(target_os = "windows")]
use windows_sys::Win32::Foundation::{ERROR_BUFFER_OVERFLOW, ERROR_SUCCESS};
#[cfg(target_os = "windows")]
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GAA_FLAG_INCLUDE_PREFIX, IF_TYPE_SOFTWARE_LOOPBACK, IP_ADAPTER_UNICAST_ADDRESS_LH,
};
#[cfg(target_os = "windows")]
use windows_sys::Win32::Networking::WinSock::{
    AF_INET, AF_INET6, AF_UNSPEC, SOCKADDR_IN, SOCKADDR_IN6, SOCKET_ADDRESS,
};

use crate::models::{AppSettings, NetworkInterfaceInfo, PortCheckResult};

#[cfg(target_os = "windows")]
const IF_OPER_STATUS_UP_VAL: i32 = 1;
const MAX_TRACKERS_PER_LIST: usize = 200;
const MAX_TRACKER_LIST_BYTES: usize = 5 * 1024 * 1024;
const MAX_LOCAL_BLOCKLIST_BYTES: u64 = 128 * 1024 * 1024;

const VPN_KEYWORDS: &[&str] = &[
    "vpn",
    "wireguard",
    "wintun",
    "tap",
    "tun",
    "openvpn",
    "nord",
    "mullvad",
    "proton",
    "tailscale",
    "zerotier",
    "cloudflare",
    "warp",
    "amnezia",
    "outline",
    "v2ray",
    "sing-box",
    "clash",
    "nekobox",
];

#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy)]
union AdapterAddressesHeader {
    alignment: u64,
    _fields: AdapterLengthIndex,
}

#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy)]
struct AdapterLengthIndex {
    length: u32,
    if_index: u32,
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct IpAdapterAddressesLhPrefix {
    header: AdapterAddressesHeader,
    next: *mut IpAdapterAddressesLhPrefix,
    adapter_name: *mut u8,
    first_unicast_address: *mut IP_ADAPTER_UNICAST_ADDRESS_LH,
    first_anycast_address: *mut c_void,
    first_multicast_address: *mut c_void,
    first_dns_server_address: *mut c_void,
    dns_suffix: *mut u16,
    description: *mut u16,
    friendly_name: *mut u16,
    physical_address: [u8; 8],
    physical_address_length: u32,
    flags: u32,
    mtu: u32,
    if_type: u32,
    oper_status: i32,
}

#[cfg(target_os = "windows")]
#[link(name = "iphlpapi")]
extern "system" {
    fn GetAdaptersAddresses(
        family: u32,
        flags: u32,
        reserved: *const c_void,
        adapter_addresses: *mut IpAdapterAddressesLhPrefix,
        size_pointer: *mut u32,
    ) -> u32;
}

/// Converts a null-terminated UTF-16 pointer into a Rust `String`.
///
/// # Safety
/// `ptr` must either be null or point to a valid null-terminated UTF-16 buffer
/// whose lifetime covers this call.
#[cfg(target_os = "windows")]
unsafe fn pwstr_to_string(ptr: *const u16) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    // Cap scan length to guard against malformed non-terminated buffers.
    while len < 4096 && *ptr.add(len) != 0 {
        len += 1;
    }
    let slice = std::slice::from_raw_parts(ptr, len);
    String::from_utf16_lossy(slice).trim().to_string()
}

/// Extracts an IPv4 or IPv6 address string from a WinSock `SOCKET_ADDRESS`.
///
/// # Safety
/// `addr.lpSockaddr` must either be null or point to valid socket address memory
/// of at least `addr.iSockaddrLength` bytes.
#[cfg(target_os = "windows")]
unsafe fn parse_socket_address(addr: &SOCKET_ADDRESS) -> Option<IpAddr> {
    if addr.lpSockaddr.is_null() || addr.iSockaddrLength <= 0 {
        return None;
    }
    let len = addr.iSockaddrLength as usize;
    let family = (*addr.lpSockaddr).sa_family;

    if family == AF_INET && len >= std::mem::size_of::<SOCKADDR_IN>() {
        let sin = &*(addr.lpSockaddr as *const SOCKADDR_IN);
        let b = sin.sin_addr.S_un.S_un_b;
        return Some(IpAddr::V4(Ipv4Addr::new(b.s_b1, b.s_b2, b.s_b3, b.s_b4)));
    }

    if family == AF_INET6 && len >= std::mem::size_of::<SOCKADDR_IN6>() {
        let sin6 = &*(addr.lpSockaddr as *const SOCKADDR_IN6);
        let bytes = sin6.sin6_addr.u.Byte;
        return Some(IpAddr::V6(Ipv6Addr::from(bytes)));
    }

    None
}

fn is_vpn_adapter(name: &str, description: &str) -> bool {
    let name_lower = name.to_ascii_lowercase();
    let desc_lower = description.to_ascii_lowercase();
    VPN_KEYWORDS
        .iter()
        .any(|kw| name_lower.contains(kw) || desc_lower.contains(kw))
}

/// Enumerates non-loopback Windows network adapters via `GetAdaptersAddresses`.
///
/// Sorted with VPN interfaces first, then Up interfaces, then alphabetically.
#[cfg(target_os = "windows")]
pub fn list_network_interfaces() -> Vec<NetworkInterfaceInfo> {
    let mut buf_bytes: u32 = 16 * 1024;
    let mut aligned_buf: Vec<u64> = Vec::new();
    let mut success = false;

    for _ in 0..4 {
        let u64_len = (buf_bytes as usize).div_ceil(std::mem::size_of::<u64>()).max(1);
        aligned_buf.resize(u64_len, 0);
        let ptr = aligned_buf.as_mut_ptr() as *mut IpAdapterAddressesLhPrefix;

        // SAFETY: `ptr` points to an 8-byte aligned buffer of size `u64_len * 8` bytes,
        // which is at least `buf_bytes`. `GetAdaptersAddresses` writes within `buf_bytes`
        // or returns `ERROR_BUFFER_OVERFLOW` and updates `buf_bytes`.
        let status = unsafe {
            GetAdaptersAddresses(
                AF_UNSPEC as u32,
                GAA_FLAG_INCLUDE_PREFIX,
                ptr::null(),
                ptr,
                &mut buf_bytes,
            )
        };

        if status == ERROR_SUCCESS {
            success = true;
            break;
        }
        if status != ERROR_BUFFER_OVERFLOW || buf_bytes == 0 {
            return Vec::new();
        }
    }

    if !success || aligned_buf.is_empty() {
        return Vec::new();
    }

    let mut interfaces = Vec::new();
    let mut current = aligned_buf.as_ptr() as *const IpAdapterAddressesLhPrefix;

    while !current.is_null() {
        // SAFETY: Every `next` pointer returned by `GetAdaptersAddresses` points to a
        // valid `IP_ADAPTER_ADDRESSES_LH` record inside `aligned_buf`.
        let adapter = unsafe { &*current };
        let next_ptr = adapter.next as *const IpAdapterAddressesLhPrefix;

        if adapter.if_type != IF_TYPE_SOFTWARE_LOOPBACK {
            let name = unsafe { pwstr_to_string(adapter.friendly_name) };
            let description = unsafe { pwstr_to_string(adapter.description) };
            let is_up = adapter.oper_status == IF_OPER_STATUS_UP_VAL;
            let is_vpn = is_vpn_adapter(&name, &description);

            let mut ipv4 = Vec::new();
            let mut ipv6 = Vec::new();

            let mut unicast = adapter.first_unicast_address as *const IP_ADAPTER_UNICAST_ADDRESS_LH;
            while !unicast.is_null() {
                // SAFETY: `unicast` nodes belong to `aligned_buf` populated by Win32.
                let u = unsafe { &*unicast };
                if let Some(ip) = unsafe { parse_socket_address(&u.Address) } {
                    match ip {
                        IpAddr::V4(v4) => {
                            let s = v4.to_string();
                            if !ipv4.contains(&s) {
                                ipv4.push(s);
                            }
                        }
                        IpAddr::V6(v6) => {
                            let s = v6.to_string();
                            if !ipv6.contains(&s) {
                                ipv6.push(s);
                            }
                        }
                    }
                }
                unicast = u.Next as *const IP_ADAPTER_UNICAST_ADDRESS_LH;
            }

            if !name.is_empty() || !description.is_empty() {
                interfaces.push(NetworkInterfaceInfo {
                    name,
                    description,
                    ipv4,
                    ipv6,
                    is_up,
                    is_vpn,
                });
            }
        }

        current = next_ptr;
    }

    interfaces.sort_by(|a, b| {
        b.is_vpn
            .cmp(&a.is_vpn)
            .then_with(|| b.is_up.cmp(&a.is_up))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.description.to_lowercase().cmp(&b.description.to_lowercase()))
    });

    interfaces
}

#[cfg(not(target_os = "windows"))]
pub fn list_network_interfaces() -> Vec<NetworkInterfaceInfo> {
    use std::collections::BTreeMap;
    let Ok(ifas) = local_ip_address::list_afinet_netifas() else {
        return Vec::new();
    };
    let mut grouped: BTreeMap<String, (Vec<String>, Vec<String>)> = BTreeMap::new();
    for (name, ip) in ifas {
        if ip.is_loopback() {
            continue;
        }
        let entry = grouped.entry(name).or_default();
        match ip {
            IpAddr::V4(v4) => {
                let s = v4.to_string();
                if !entry.0.contains(&s) {
                    entry.0.push(s);
                }
            }
            IpAddr::V6(v6) => {
                let s = v6.to_string();
                if !entry.1.contains(&s) {
                    entry.1.push(s);
                }
            }
        }
    }
    let mut interfaces: Vec<NetworkInterfaceInfo> = grouped
        .into_iter()
        .map(|(name, (ipv4, ipv6))| {
            let is_vpn = is_vpn_adapter(&name, &name);
            let is_up = !ipv4.is_empty() || !ipv6.is_empty();
            NetworkInterfaceInfo {
                description: name.clone(),
                name,
                ipv4,
                ipv6,
                is_up,
                is_vpn,
            }
        })
        .collect();
    interfaces.sort_by(|a, b| {
        b.is_vpn
            .cmp(&a.is_vpn)
            .then_with(|| b.is_up.cmp(&a.is_up))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| {
                a.description
                    .to_lowercase()
                    .cmp(&b.description.to_lowercase())
            })
    });
    interfaces
}

fn find_matching_interface<'a>(
    interfaces: &'a [NetworkInterfaceInfo],
    bind_interface: &str,
) -> Option<&'a NetworkInterfaceInfo> {
    let target = bind_interface.trim();
    if target.is_empty() {
        return None;
    }
    let target_lower = target.to_lowercase();
    interfaces.iter().find(|iface| {
        iface.name.to_lowercase() == target_lower || iface.description.to_lowercase() == target_lower
    })
}

/// Checks whether a configured network interface is currently up and has at least one IP.
/// Returns `(true, "")` when `bind_interface` is blank.
pub fn check_bound_interface(bind_interface: &str) -> (bool, String) {
    if bind_interface.trim().is_empty() {
        return (true, String::new());
    }

    let interfaces = list_network_interfaces();
    let Some(iface) = find_matching_interface(&interfaces, bind_interface) else {
        return (false, String::new());
    };

    let first_ip = iface
        .ipv4
        .first()
        .cloned()
        .or_else(|| iface.ipv6.first().cloned())
        .unwrap_or_default();

    let healthy = iface.is_up && (!iface.ipv4.is_empty() || !iface.ipv6.is_empty());
    (healthy, first_ip)
}

/// Resolves the primary IPv4 address of an active bound interface for socket-level binding.
pub fn resolve_bind_ipv4(bind_interface: &str) -> Option<Ipv4Addr> {
    if bind_interface.trim().is_empty() {
        return None;
    }

    let interfaces = list_network_interfaces();
    let iface = find_matching_interface(&interfaces, bind_interface)?;
    if !iface.is_up {
        return None;
    }

    iface
        .ipv4
        .iter()
        .find_map(|raw| raw.parse::<Ipv4Addr>().ok())
        .filter(|ip| !ip.is_unspecified())
}

fn percent_encode_userinfo(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        let is_unreserved = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~');
        if is_unreserved {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push(char::from_digit((byte >> 4) as u32, 16).unwrap_or('0').to_ascii_uppercase());
            out.push(char::from_digit((byte & 0x0f) as u32, 16).unwrap_or('0').to_ascii_uppercase());
        }
    }
    out
}

/// Builds a proxy URL (`socks5h://[user:pass@]host:port` or `http://[user:pass@]host:port`)
/// from `AppSettings` and the decrypted password.
pub fn build_proxy_url(settings: &AppSettings, decrypted_password: &str) -> Option<String> {
    if !settings.proxy_enabled || settings.proxy_port == 0 {
        return None;
    }

    let host_raw = settings.proxy_host.trim();
    if host_raw.is_empty()
        || host_raw.chars().any(|c| c.is_whitespace() || c.is_control())
        || host_raw.contains('@')
        || host_raw.contains('/')
    {
        return None;
    }

    let scheme = match settings.proxy_type.trim().to_ascii_lowercase().as_str() {
        "socks5" | "socks5h" => "socks5h",
        "http" => "http",
        _ => return None,
    };

    let formatted_host = if host_raw.contains(':') && !host_raw.starts_with('[') {
        format!("[{host_raw}]")
    } else {
        host_raw.to_string()
    };

    let user = settings.proxy_username.trim();
    let has_user = !user.is_empty();
    let has_pass = !decrypted_password.is_empty();

    let auth = match (has_user, has_pass) {
        (true, true) => format!(
            "{}:{}@",
            percent_encode_userinfo(user),
            percent_encode_userinfo(decrypted_password)
        ),
        (true, false) => format!("{}@", percent_encode_userinfo(user)),
        (false, true) => format!(":{}@", percent_encode_userinfo(decrypted_password)),
        (false, false) => String::new(),
    };

    Some(format!("{scheme}://{auth}{formatted_host}:{}", settings.proxy_port))
}

/// Returns a SOCKS5 proxy URL for `librqbit` `ConnectionOptions.proxy_url`, or `None`
/// when proxy is disabled or configured as HTTP.
pub fn build_librqbit_proxy_url(settings: &AppSettings, decrypted_password: &str) -> Option<String> {
    if !settings
        .proxy_type
        .trim()
        .to_ascii_lowercase()
        .starts_with("socks5")
    {
        return None;
    }
    build_proxy_url(settings, decrypted_password)
}

/// Normalizes an `http://`, `https://`, `file://`, or Windows local filesystem path
/// into a URL suitable for `librqbit` `SessionOptions.blocklist_url`.
pub fn normalize_blocklist_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return Url::parse(trimmed).ok().map(|u| u.to_string());
    }

    if lower.starts_with("file://") {
        if let Ok(u) = Url::parse(trimmed) {
            return Some(u.to_string());
        }
        let remainder = trimmed[7..].trim_start_matches('/');
        let normalized_path = remainder.replace('\\', "/");
        return Some(format!("file:///{normalized_path}"));
    }

    let path = Path::new(trimmed);
    let abs_path: PathBuf = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().ok()?.join(path)
    };

    Url::from_file_path(abs_path).ok().map(|u| u.to_string())
}

/// Returns `true` if `path` refers to a Windows UNC or NT UNC namespace path.
pub fn is_unc_path(path: &str) -> bool {
    let trimmed = path.trim();
    if trimmed.starts_with("\\\\") || trimmed.starts_with("//") {
        return true;
    }
    let lower = trimmed.to_ascii_lowercase();
    lower.starts_with(r"\??\unc\")
        || lower.starts_with(r"\\?\unc\")
        || lower.starts_with("/??/unc/")
        || lower.starts_with("//?/unc/")
}

/// Counts non-empty, non-comment entries in a local blocklist file for UI display.
pub fn count_local_blocklist_entries(raw: &str) -> Option<usize> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || is_unc_path(trimmed) {
        return None;
    }

    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return None;
    }

    let path = if lower.starts_with("file://") {
        Url::parse(trimmed).ok()?.to_file_path().ok()?
    } else {
        PathBuf::from(trimmed)
    };

    if path.to_str().map(is_unc_path).unwrap_or(false) {
        return None;
    }

    let file = File::open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.len() > MAX_LOCAL_BLOCKLIST_BYTES {
        return None;
    }

    let mut reader = BufReader::new(file);
    let mut line = String::new();
    let mut count = 0usize;

    loop {
        line.clear();
        let bytes = reader.read_line(&mut line).ok()?;
        if bytes == 0 {
            break;
        }
        let s = line.trim();
        if !s.is_empty() && !s.starts_with('#') && !s.starts_with(';') && !s.starts_with("//") {
            count += 1;
        }
    }

    Some(count)
}

#[derive(Debug, Deserialize)]
struct IfconfigPortResponse {
    #[serde(default)]
    reachable: bool,
}

async fn fetch_external_ip(client: &reqwest::Client) -> Option<IpAddr> {
    const ENDPOINTS: &[&str] = &["https://api.ipify.org", "https://ifconfig.me/ip"];

    for endpoint in ENDPOINTS {
        let Ok(resp) = client
            .get(*endpoint)
            .timeout(Duration::from_secs(3))
            .send()
            .await
        else {
            continue;
        };
        if !resp.status().is_success() {
            continue;
        }
        let Ok(text) = resp.text().await else {
            continue;
        };
        if let Ok(ip) = text.trim().parse::<IpAddr>() {
            return Some(ip);
        }
    }

    None
}

async fn check_ifconfig_co_port(client: &reqwest::Client, listen_port: u16) -> Option<bool> {
    let url = format!("https://ifconfig.co/port/{listen_port}");
    let resp = client
        .get(&url)
        .header("Accept", "application/json")
        .timeout(Duration::from_secs(4))
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let parsed = resp.json::<IfconfigPortResponse>().await.ok()?;
    Some(parsed.reachable)
}

/// Diagnoses local listening status, public IP address, and external reachability
/// for the configured BitTorrent `listen_port`.
pub async fn diagnose_incoming_port(
    client: &reqwest::Client,
    listen_port: u16,
    bind_interface: &str,
) -> PortCheckResult {
    let checked_at = Utc::now().timestamp();

    if listen_port == 0 {
        return PortCheckResult {
            checked_at,
            listen_port,
            local_listening: false,
            external_ip: String::new(),
            port_open: Some(false),
            status: "not_listening".to_string(),
            message: "Listen port is set to 0 and not accepting incoming connections.".to_string(),
        };
    }

    let local_ip = resolve_bind_ipv4(bind_interface).unwrap_or(Ipv4Addr::LOCALHOST);
    let local_addr = SocketAddr::new(IpAddr::V4(local_ip), listen_port);
    let local_listening = matches!(
        tokio::time::timeout(Duration::from_millis(800), TcpStream::connect(local_addr)).await,
        Ok(Ok(_))
    );

    let ext_ip = fetch_external_ip(client).await;
    let external_ip = ext_ip.map(|ip| ip.to_string()).unwrap_or_default();

    if !local_listening {
        return PortCheckResult {
            checked_at,
            listen_port,
            local_listening: false,
            external_ip,
            port_open: Some(false),
            status: "not_listening".to_string(),
            message: format!("Local port {listen_port} on {local_ip} is not accepting connections."),
        };
    }

    let Some(ext_ip) = ext_ip else {
        return PortCheckResult {
            checked_at,
            listen_port,
            local_listening: true,
            external_ip,
            port_open: None,
            status: "offline".to_string(),
            message: "Local port is listening, but external IP check failed (offline or blocked).".to_string(),
        };
    };

    if let Some(reachable) = check_ifconfig_co_port(client, listen_port).await {
        if reachable {
            return PortCheckResult {
                checked_at,
                listen_port,
                local_listening: true,
                external_ip: external_ip.clone(),
                port_open: Some(true),
                status: "open".to_string(),
                message: format!("Port {listen_port} is open and reachable on {external_ip}."),
            };
        }

        // Verify with a direct TCP probe in case the external service cannot reach a VPN exit.
        let ext_addr = SocketAddr::new(ext_ip, listen_port);
        let direct_open = matches!(
            tokio::time::timeout(Duration::from_millis(1800), TcpStream::connect(ext_addr)).await,
            Ok(Ok(_))
        );
        if direct_open {
            return PortCheckResult {
                checked_at,
                listen_port,
                local_listening: true,
                external_ip: external_ip.clone(),
                port_open: Some(true),
                status: "open".to_string(),
                message: format!("Port {listen_port} is open on {external_ip}."),
            };
        }

        return PortCheckResult {
            checked_at,
            listen_port,
            local_listening: true,
            external_ip: external_ip.clone(),
            port_open: Some(false),
            status: "firewalled".to_string(),
            message: format!(
                "Port {listen_port} is listening locally, but unreachable from {external_ip} (check NAT/UPnP/firewall)."
            ),
        };
    }

    let ext_addr = SocketAddr::new(ext_ip, listen_port);
    let direct_open = matches!(
        tokio::time::timeout(Duration::from_millis(1800), TcpStream::connect(ext_addr)).await,
        Ok(Ok(_))
    );

    if direct_open {
        PortCheckResult {
            checked_at,
            listen_port,
            local_listening: true,
            external_ip: external_ip.clone(),
            port_open: Some(true),
            status: "open".to_string(),
            message: format!("Port {listen_port} is open on {external_ip}."),
        }
    } else {
        PortCheckResult {
            checked_at,
            listen_port,
            local_listening: true,
            external_ip: external_ip.clone(),
            port_open: None,
            status: "nat_unknown".to_string(),
            message: format!(
                "Local port {listen_port} is listening ({external_ip}), but external reachability could not be verified."
            ),
        }
    }
}

/// Parses raw tracker list text, keeping valid `udp`/`http`/`https`/`ws`/`wss` announce URLs,
/// deduplicating in order, and capping at 200 entries.
pub fn parse_tracker_list_text(text: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut trackers = Vec::new();

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.chars().any(char::is_whitespace) {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        let valid_scheme = lower.starts_with("udp://")
            || lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("ws://")
            || lower.starts_with("wss://");
        if !valid_scheme {
            continue;
        }
        if seen.insert(line.to_string()) {
            trackers.push(line.to_string());
            if trackers.len() >= MAX_TRACKERS_PER_LIST {
                break;
            }
        }
    }

    trackers
}

/// Downloads and parses a remote public tracker list (e.g. `ngosang/trackerslist`).
pub async fn fetch_tracker_list(client: &reqwest::Client, url: &str) -> anyhow::Result<Vec<String>> {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        anyhow::bail!("Tracker list URL must use http:// or https://");
    }

    let mut response = client
        .get(trimmed)
        .timeout(Duration::from_secs(15))
        .send()
        .await?
        .error_for_status()?;

    if let Some(len) = response.content_length() {
        if len > MAX_TRACKER_LIST_BYTES as u64 {
            anyhow::bail!("Tracker list exceeds maximum size limit ({len} bytes)");
        }
    }

    let prealloc = response
        .content_length()
        .map(|n| (n as usize).min(MAX_TRACKER_LIST_BYTES).min(256 * 1024))
        .unwrap_or(0);
    let mut buf = Vec::with_capacity(prealloc);
    while let Some(chunk) = response.chunk().await? {
        if buf.len().saturating_add(chunk.len()) > MAX_TRACKER_LIST_BYTES {
            anyhow::bail!(
                "Tracker list exceeds maximum size limit ({MAX_TRACKER_LIST_BYTES} bytes)"
            );
        }
        buf.extend_from_slice(&chunk);
    }

    let body = String::from_utf8_lossy(&buf);
    Ok(parse_tracker_list_text(&body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_network_interfaces_no_crash() {
        let interfaces = list_network_interfaces();
        // Loopback adapters must be excluded.
        assert!(!interfaces
            .iter()
            .any(|i| i.name.eq_ignore_ascii_case("Loopback Pseudo-Interface 1")));
        // Check deterministic sort order: VPN first, then Up, then alphabetical.
        for pair in interfaces.windows(2) {
            let a = &pair[0];
            let b = &pair[1];
            let ord = b
                .is_vpn
                .cmp(&a.is_vpn)
                .then_with(|| b.is_up.cmp(&a.is_up))
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                .then_with(|| a.description.to_lowercase().cmp(&b.description.to_lowercase()));
            assert!(ord != std::cmp::Ordering::Greater);
        }
    }

    #[test]
    fn test_check_bound_interface_empty() {
        assert_eq!(check_bound_interface(""), (true, String::new()));
        assert_eq!(check_bound_interface("   "), (true, String::new()));
        assert_eq!(resolve_bind_ipv4(""), None);
    }

    #[test]
    fn test_build_proxy_url_variants() {
        let mut s = AppSettings::default();
        assert_eq!(build_proxy_url(&s, "secret"), None);

        s.proxy_enabled = true;
        s.proxy_host = "127.0.0.1".to_string();
        s.proxy_port = 1080;
        s.proxy_type = "socks5".to_string();
        assert_eq!(
            build_proxy_url(&s, ""),
            Some("socks5h://127.0.0.1:1080".to_string())
        );
        assert_eq!(
            build_librqbit_proxy_url(&s, ""),
            Some("socks5h://127.0.0.1:1080".to_string())
        );

        s.proxy_type = "socks5h".to_string();
        s.proxy_username = "user@domain".to_string();
        assert_eq!(
            build_proxy_url(&s, "p@ss:1/2?%"),
            Some("socks5h://user%40domain:p%40ss%3A1%2F2%3F%25@127.0.0.1:1080".to_string())
        );

        s.proxy_type = "http".to_string();
        s.proxy_port = 8080;
        s.proxy_username.clear();
        assert_eq!(
            build_proxy_url(&s, ""),
            Some("http://127.0.0.1:8080".to_string())
        );
        assert_eq!(build_librqbit_proxy_url(&s, ""), None);

        s.proxy_host = "::1".to_string();
        assert_eq!(
            build_proxy_url(&s, ""),
            Some("http://[::1]:8080".to_string())
        );

        s.proxy_port = 0;
        assert_eq!(build_proxy_url(&s, ""), None);
    }

    #[test]
    fn test_normalize_blocklist_url() {
        assert_eq!(normalize_blocklist_url("   "), None);
        assert_eq!(
            normalize_blocklist_url("https://example.com/list.p2p"),
            Some("https://example.com/list.p2p".to_string())
        );
        assert_eq!(
            normalize_blocklist_url("http://example.com/list.txt"),
            Some("http://example.com/list.txt".to_string())
        );
        assert_eq!(
            normalize_blocklist_url(r"C:\blocklists\my list.p2p"),
            Some("file:///C:/blocklists/my%20list.p2p".to_string())
        );
        assert_eq!(
            normalize_blocklist_url("file:///C:/blocklists/list.p2p"),
            Some("file:///C:/blocklists/list.p2p".to_string())
        );
    }

    #[test]
    fn test_count_local_blocklist_entries() {
        assert_eq!(
            count_local_blocklist_entries("https://example.com/list.p2p"),
            None
        );
        let temp_path = std::env::temp_dir().join("storm_torrent_test_blocklist.txt");
        std::fs::write(
            &temp_path,
            "# comment\n; semicolon\n// slash\n\n1.2.3.4-1.2.3.5\n10.0.0.0/8\n",
        )
        .expect("write temp blocklist");
        let count = count_local_blocklist_entries(&temp_path.to_string_lossy());
        let _ = std::fs::remove_file(&temp_path);
        assert_eq!(count, Some(2));
    }

    #[test]
    fn test_parse_tracker_list_text() {
        let mut input = String::from(
            "\n# header\n  udp://tracker.opentrackr.org:1337/announce  \n\
             ftp://invalid.example/announce\n\
             udp://tracker.opentrackr.org:1337/announce\n\
             https://tracker.tamersunion.org:443/announce\n\
             wss://tracker.openwebtorrent.com\n\
             http://bad tracker/announce\n",
        );
        for i in 0..250 {
            input.push_str(&format!("udp://t{i}.example.org:6969/announce\n"));
        }
        let parsed = parse_tracker_list_text(&input);
        assert_eq!(parsed.len(), 200);
        assert_eq!(parsed[0], "udp://tracker.opentrackr.org:1337/announce");
        assert_eq!(parsed[1], "https://tracker.tamersunion.org:443/announce");
        assert_eq!(parsed[2], "wss://tracker.openwebtorrent.com");
    }

    #[test]
    fn test_is_vpn_adapter_heuristic() {
        assert!(is_vpn_adapter("WireGuard Tunnel", "Wintun Userspace Tunnel"));
        assert!(is_vpn_adapter("Ethernet 2", "TAP-Windows Adapter V9"));
        assert!(is_vpn_adapter("Mullvad", "Mullvad Tunnel"));
        assert!(is_vpn_adapter("Tailscale", "Tailscale Tunnel"));
        assert!(is_vpn_adapter("AmneziaVPN", "tun0"));
        assert!(is_vpn_adapter("nekobox-tun", "sing-box"));
        assert!(!is_vpn_adapter("Ethernet", "Intel(R) Ethernet Controller I225-V"));
        assert!(!is_vpn_adapter("Wi-Fi", "Intel(R) Wi-Fi 6E AX211 160MHz"));
    }

    #[test]
    fn test_diagnose_port_zero_and_tracker_url_validation() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        let client = reqwest::Client::new();

        let res = rt.block_on(diagnose_incoming_port(&client, 0, ""));
        assert_eq!(res.status, "not_listening");
        assert!(!res.local_listening);
        assert_eq!(res.port_open, Some(false));

        let err = rt.block_on(fetch_tracker_list(&client, "ftp://example.com/trackers.txt"));
        assert!(err.is_err());
    }

    #[test]
    fn test_is_unc_path() {
        assert!(is_unc_path(r"\\server\share\list.txt"));
        assert!(is_unc_path("//server/share/list.txt"));
        assert!(is_unc_path(r"\??\UNC\server\share\list.txt"));
        assert!(is_unc_path(r"\\?\UNC\server\share\list.txt"));
        assert!(!is_unc_path(r"C:\blocklists\list.p2p"));
        assert!(!is_unc_path("file:///C:/blocklists/list.p2p"));
        assert_eq!(count_local_blocklist_entries(r"\\server\share\list.txt"), None);
    }
}
