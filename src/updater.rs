use std::path::PathBuf;
use std::time::Duration;

use chrono::Utc;
use serde_json::Value;

use crate::models::UpdateInfo;

const SGW_LATEST_URL: &str =
    "https://stormgamesworld.ru/api/programs/releases?repo=STORM_TORRENT&latest=1";
const GITHUB_LATEST_URL: &str =
    "https://api.github.com/repos/ReiKatari/STORM_TORRENT/releases/latest";
const MAX_DOWNLOAD_BYTES: u64 = 300 * 1024 * 1024;

pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub fn normalize_semver(raw: &str) -> Option<(u32, u32, u32)> {
    let cleaned = raw.trim().trim_start_matches(['v', 'V']);
    let core = cleaned
        .split(['-', '+', ' '])
        .next()
        .unwrap_or(cleaned)
        .trim();
    let mut parts = core.split('.').filter(|s| !s.is_empty());
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    Some((major, minor, patch))
}

pub fn is_newer_version(remote: &str, current: &str) -> bool {
    let Some(r) = normalize_semver(remote) else {
        return false;
    };
    let Some(c) = normalize_semver(current) else {
        return false;
    };
    r > c
}

fn rewrite_zero_host(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Ok(mut parsed) = url::Url::parse(trimmed) {
        if parsed.host_str() == Some("0.0.0.0") {
            let _ = parsed.set_scheme("https");
            let _ = parsed.set_host(Some("stormgamesworld.ru"));
            let _ = parsed.set_port(None);
            return parsed.to_string();
        }
    }
    trimmed.to_string()
}

fn find_setup_asset(assets: &[Value]) -> (String, String, u64) {
    let mut fallback = (String::new(), String::new(), 0u64);
    for a in assets {
        let name = a
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let raw_url = a
            .get("browser_download_url")
            .or_else(|| a.get("download_url"))
            .or_else(|| a.get("url"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        let url = rewrite_zero_host(raw_url);
        let size = a
            .get("size")
            .or_else(|| a.get("sizeBytes"))
            .or_else(|| a.get("size_bytes"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        if url.is_empty() || name.is_empty() {
            continue;
        }
        let lower = name.to_ascii_lowercase();
        #[cfg(target_os = "android")]
        {
            if lower.starts_with("storm_torrent_") && lower.ends_with(".apk") {
                return (name, url, size);
            }
            if fallback.0.is_empty() && lower.ends_with(".apk") {
                fallback = (name, url, size);
            }
        }
        #[cfg(not(target_os = "android"))]
        {
            if lower.ends_with("_setup.exe") || lower.ends_with("setup.exe") {
                return (name, url, size);
            }
            if fallback.0.is_empty() && lower.ends_with(".exe") {
                fallback = (name, url, size);
            }
        }
    }
    fallback
}

fn parse_release_json(json: &Value, source: &str) -> Option<UpdateInfo> {
    let rel = json.get("release").unwrap_or(json);
    let tag = rel
        .get("tag_name")
        .or_else(|| rel.get("version"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .trim_start_matches(['v', 'V'])
        .to_string();
    if tag.is_empty() {
        return None;
    }

    let current = current_version().to_string();
    let update_available = is_newer_version(&tag, &current);
    let title = rel
        .get("name")
        .or_else(|| rel.get("title"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| format!("STORM TORRENT {tag}"));
    let notes = rel
        .get("body")
        .or_else(|| rel.get("notes"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let published_at = rel
        .get("published_at")
        .or_else(|| rel.get("createdAt"))
        .or_else(|| rel.get("created_at"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let default_url = if source == "github" {
        format!("https://github.com/ReiKatari/STORM_TORRENT/releases/tag/{tag}")
    } else {
        "https://stormgamesworld.ru/programs?repo=STORM_TORRENT".to_string()
    };
    let release_url = rel
        .get("html_url")
        .or_else(|| rel.get("release_url"))
        .or_else(|| rel.get("url"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
        .map(|s| {
            if s.contains("0.0.0.0") {
                default_url.clone()
            } else {
                s.to_string()
            }
        })
        .unwrap_or(default_url);

    let assets = rel
        .get("assets")
        .and_then(|v| v.as_array())
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let (mut asset_name, mut download_url, asset_size) = find_setup_asset(assets);
    if download_url.is_empty() {
        if let Some(direct) = rel
            .get("download_url")
            .or_else(|| rel.get("asset_url"))
            .and_then(|v| v.as_str())
            .map(rewrite_zero_host)
            .filter(|s| !s.is_empty())
        {
            download_url = direct;
            if asset_name.is_empty() {
                #[cfg(target_os = "android")]
                {
                    asset_name = format!("STORM_TORRENT_{tag}.apk");
                }
                #[cfg(not(target_os = "android"))]
                {
                    asset_name = format!("STORM_TORRENT_{tag}_Setup.exe");
                }
            }
        }
    }

    let (sgw_download_url, sgw_asset_name, sgw_asset_size, sgw_release_url) =
        if source == "stormgamesworld" {
            (
                download_url.clone(),
                asset_name.clone(),
                asset_size,
                release_url.clone(),
            )
        } else {
            (String::new(), String::new(), 0, String::new())
        };
    let (github_download_url, github_asset_name, github_asset_size, github_release_url) =
        if source == "github" {
            (
                download_url.clone(),
                asset_name.clone(),
                asset_size,
                release_url.clone(),
            )
        } else {
            (String::new(), String::new(), 0, String::new())
        };

    Some(UpdateInfo {
        current_version: current,
        latest_version: Some(tag),
        update_available,
        release_url: Some(release_url),
        download_url: if download_url.is_empty() {
            None
        } else {
            Some(download_url)
        },
        notes: if notes.is_empty() { None } else { Some(notes) },
        checked_at: Some(Utc::now().timestamp()),
        error: None,
        title,
        source: source.to_string(),
        asset_name,
        asset_size,
        published_at,
        sgw_download_url,
        sgw_asset_name,
        sgw_asset_size,
        sgw_release_url,
        github_download_url,
        github_asset_name,
        github_asset_size,
        github_release_url,
    })
}

async fn fetch_mirror(client: &reqwest::Client, url: &str, source: &str) -> Option<UpdateInfo> {
    let mut req = client
        .get(url)
        .timeout(Duration::from_secs(7))
        .header("User-Agent", format!("STORM-TORRENT/{}", current_version()));
    if source == "github" {
        req = req.header("Accept", "application/vnd.github+json");
    }
    let resp = req.send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let json = resp.json::<Value>().await.ok()?;
    parse_release_json(&json, source)
}

pub async fn check_for_updates(client: &reqwest::Client) -> UpdateInfo {
    let cur = current_version().to_string();
    let (sgw_opt, gh_opt) = tokio::join!(
        fetch_mirror(client, SGW_LATEST_URL, "stormgamesworld"),
        fetch_mirror(client, GITHUB_LATEST_URL, "github")
    );

    let mut chosen = match (sgw_opt.as_ref(), gh_opt.as_ref()) {
        (Some(s), Some(g)) => {
            let sv = s
                .latest_version
                .as_deref()
                .and_then(normalize_semver)
                .unwrap_or((0, 0, 0));
            let gv = g
                .latest_version
                .as_deref()
                .and_then(normalize_semver)
                .unwrap_or((0, 0, 0));
            if gv > sv {
                g.clone()
            } else {
                s.clone()
            }
        }
        (Some(s), None) => s.clone(),
        (None, Some(g)) => g.clone(),
        (None, None) => {
            return UpdateInfo {
                current_version: cur.clone(),
                latest_version: Some(cur),
                update_available: false,
                release_url: None,
                download_url: None,
                notes: None,
                checked_at: Some(Utc::now().timestamp()),
                error: Some("Update servers unreachable".to_string()),
                title: String::new(),
                source: "error".to_string(),
                asset_name: String::new(),
                asset_size: 0,
                published_at: String::new(),
                sgw_download_url: String::new(),
                sgw_asset_name: String::new(),
                sgw_asset_size: 0,
                sgw_release_url: String::new(),
                github_download_url: String::new(),
                github_asset_name: String::new(),
                github_asset_size: 0,
                github_release_url: String::new(),
            };
        }
    };

    let chosen_ver = chosen.latest_version.as_deref().and_then(normalize_semver);
    if let Some(s) = sgw_opt {
        let same_ver = s.latest_version.as_deref().and_then(normalize_semver) == chosen_ver;
        if same_ver {
            chosen.sgw_download_url = s.download_url.unwrap_or_default();
            chosen.sgw_asset_name = s.asset_name;
            chosen.sgw_asset_size = s.asset_size;
            chosen.sgw_release_url = s.release_url.unwrap_or_default();
            if chosen.published_at.is_empty() {
                chosen.published_at = s.published_at;
            }
            if chosen.notes.as_ref().is_none_or(|n| n.is_empty()) {
                chosen.notes = s.notes;
            }
        }
    }
    if let Some(g) = gh_opt {
        let same_ver = g.latest_version.as_deref().and_then(normalize_semver) == chosen_ver;
        if same_ver {
            chosen.github_download_url = g.download_url.unwrap_or_default();
            chosen.github_asset_name = g.asset_name;
            chosen.github_asset_size = g.asset_size;
            chosen.github_release_url = g.release_url.unwrap_or_default();
            if chosen.published_at.is_empty() {
                chosen.published_at = g.published_at;
            }
            if chosen.notes.as_ref().is_none_or(|n| n.is_empty()) {
                chosen.notes = g.notes;
            }
        }
    }
    chosen
}

pub fn is_allowed_download_url(raw_url: &str) -> bool {
    let Ok(parsed) = url::Url::parse(raw_url.trim()) else {
        return false;
    };
    if parsed.scheme() != "https" {
        return false;
    }
    let Some(host) = parsed.host_str().map(|h| h.to_ascii_lowercase()) else {
        return false;
    };
    matches!(
        host.as_str(),
        "stormgamesworld.ru"
            | "github.com"
            | "api.github.com"
            | "objects.githubusercontent.com"
            | "release-assets.githubusercontent.com"
    )
}

pub fn extract_expected_sha256(notes: &str, asset_name: &str) -> Option<String> {
    let target = asset_name.trim().to_ascii_lowercase();
    for line in notes.lines() {
        let lower = line.to_ascii_lowercase();
        if !target.is_empty() && !lower.contains(&target) {
            continue;
        }
        // Require standalone 64-hex-digit token bounded by non-alphanumeric chars.
        let bytes = line.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i].is_ascii_hexdigit() {
                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_hexdigit() {
                    i += 1;
                }
                let end = i;
                let left_ok = start == 0 || !bytes[start - 1].is_ascii_alphanumeric();
                let right_ok = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
                if end - start == 64 && left_ok && right_ok {
                    return Some(line[start..end].to_ascii_lowercase());
                }
            } else {
                i += 1;
            }
        }
    }
    None
}

// ============================================================================
// Pure-Rust FIPS 180-4 SHA-256
// ============================================================================

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub struct Sha256 {
    state: [u32; 8],
    bit_len: u64,
    buf: [u8; 64],
    buf_len: usize,
}

impl Sha256 {
    pub fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
                0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
            ],
            bit_len: 0,
            buf: [0u8; 64],
            buf_len: 0,
        }
    }

    pub fn update(&mut self, data: &[u8]) {
        self.bit_len = self.bit_len.wrapping_add((data.len() as u64).wrapping_mul(8));
        let mut offset = 0usize;
        if self.buf_len > 0 {
            let take = (64 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            offset += take;
            if self.buf_len == 64 {
                let block = self.buf;
                self.compress(&block);
                self.buf_len = 0;
            }
        }
        while offset + 64 <= data.len() {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[offset..offset + 64]);
            self.compress(&block);
            offset += 64;
        }
        if offset < data.len() {
            let rem = data.len() - offset;
            self.buf[..rem].copy_from_slice(&data[offset..]);
            self.buf_len = rem;
        }
    }

    pub fn finalize(mut self) -> [u8; 32] {
        let total_bits = self.bit_len;
        self.buf[self.buf_len] = 0x80;
        self.buf_len += 1;
        if self.buf_len > 56 {
            self.buf[self.buf_len..64].fill(0);
            let block = self.buf;
            self.compress(&block);
            self.buf_len = 0;
        }
        self.buf[self.buf_len..56].fill(0);
        self.buf[56..64].copy_from_slice(&total_bits.to_be_bytes());
        let final_block = self.buf;
        self.compress(&final_block);

        let mut out = [0u8; 32];
        for (i, word) in self.state.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
        self.state[4] = self.state[4].wrapping_add(e);
        self.state[5] = self.state[5].wrapping_add(f);
        self.state[6] = self.state[6].wrapping_add(g);
        self.state[7] = self.state[7].wrapping_add(h);
    }
}

#[allow(dead_code)]
pub fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(data);
    h.finalize()
}

pub fn sha256_hex(digest: &[u8; 32]) -> String {
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

// ============================================================================
// Windows Authenticode Verification (direct wintrust FFI)
// ============================================================================

#[cfg(target_os = "windows")]
pub fn verify_authenticode(path: &std::path::Path) -> bool {
    use std::ffi::{c_void, OsStr};
    use std::os::windows::ffi::OsStrExt;

    #[repr(C)]
    #[allow(non_snake_case)]
    struct Guid {
        Data1: u32,
        Data2: u16,
        Data3: u16,
        Data4: [u8; 8],
    }

    #[repr(C)]
    #[allow(non_snake_case)]
    struct WinTrustFileInfo {
        cbStruct: u32,
        pcwszFilePath: *const u16,
        hFile: *mut c_void,
        pgKnownSubject: *mut Guid,
    }

    #[repr(C)]
    #[allow(non_snake_case)]
    struct WinTrustData {
        cbStruct: u32,
        pPolicyCallbackData: *mut c_void,
        pSIPClientData: *mut c_void,
        dwUIChoice: u32,
        fdwRevocationChecks: u32,
        dwUnionChoice: u32,
        pFile: *mut WinTrustFileInfo,
        dwStateAction: u32,
        hWVTStateData: *mut c_void,
        pwszURLReference: *mut u16,
        dwProvFlags: u32,
        dwUIContext: u32,
        pSignatureSettings: *mut c_void,
    }

    #[link(name = "wintrust")]
    extern "system" {
        fn WinVerifyTrust(
            hwnd: *mut c_void,
            pgActionID: *mut Guid,
            pWVTData: *mut c_void,
        ) -> i32;
    }

    const WTD_UI_NONE: u32 = 2;
    const WTD_REVOKE_NONE: u32 = 0;
    const WTD_CHOICE_FILE: u32 = 1;
    const WTD_STATEACTION_VERIFY: u32 = 1;
    const WTD_STATEACTION_CLOSE: u32 = 2;

    let wide: Vec<u16> = OsStr::new(path).encode_wide().chain(Some(0)).collect();
    let mut file_info = WinTrustFileInfo {
        cbStruct: std::mem::size_of::<WinTrustFileInfo>() as u32,
        pcwszFilePath: wide.as_ptr(),
        hFile: std::ptr::null_mut(),
        pgKnownSubject: std::ptr::null_mut(),
    };
    let mut action = Guid {
        Data1: 0x00AAC56B,
        Data2: 0xCD44,
        Data3: 0x11d0,
        Data4: [0x8C, 0xC2, 0x00, 0xC0, 0x4F, 0xC2, 0x95, 0xEE],
    };
    let mut trust_data = WinTrustData {
        cbStruct: std::mem::size_of::<WinTrustData>() as u32,
        pPolicyCallbackData: std::ptr::null_mut(),
        pSIPClientData: std::ptr::null_mut(),
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        pFile: &mut file_info,
        dwStateAction: WTD_STATEACTION_VERIFY,
        hWVTStateData: std::ptr::null_mut(),
        pwszURLReference: std::ptr::null_mut(),
        dwProvFlags: 0,
        dwUIContext: 0,
        pSignatureSettings: std::ptr::null_mut(),
    };

    let status = unsafe {
        WinVerifyTrust(
            std::ptr::null_mut(),
            &mut action,
            &mut trust_data as *mut _ as *mut c_void,
        )
    };
    trust_data.dwStateAction = WTD_STATEACTION_CLOSE;
    unsafe {
        let _ = WinVerifyTrust(
            std::ptr::null_mut(),
            &mut action,
            &mut trust_data as *mut _ as *mut c_void,
        );
    }
    status == 0
}

#[cfg(not(target_os = "windows"))]
pub fn verify_authenticode(path: &std::path::Path) -> bool {
    let Ok(mut f) = std::fs::File::open(path) else {
        return false;
    };
    let mut magic = [0u8; 4];
    if std::io::Read::read_exact(&mut f, &mut magic).is_err() {
        return false;
    }
    // Verify expected container header (APK/ZIP PK\x03\x04) in addition to mandatory SHA-256.
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext == "apk" || ext == "zip" {
        magic == [0x50, 0x4B, 0x03, 0x04]
    } else {
        false
    }
}

pub(crate) fn sanitize_update_asset_name(asset_name: &str) -> String {
    if asset_name.trim().is_empty() {
        return "STORM_TORRENT_Setup.exe".to_string();
    }
    let filtered: String = asset_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(*c, '_' | '-' | '.'))
        .collect();
    let trimmed = filtered.trim_matches('.');
    if trimmed.is_empty() || filtered == "." || filtered == ".." || filtered.contains("..") {
        "STORM_TORRENT_Setup.exe".to_string()
    } else {
        filtered
    }
}

pub async fn download_installer<F>(
    client: &reqwest::Client,
    url: &str,
    asset_name: &str,
    notes: &str,
    mut on_progress: F,
) -> Result<PathBuf, String>
where
    F: FnMut(u64, u64, u8),
{
    let clean_url = url.trim();
    if !is_allowed_download_url(clean_url) {
        return Err("Blocked untrusted update download URL".to_string());
    }
    let safe_name = sanitize_update_asset_name(asset_name);
    let dest = crate::storage::updates_dir().join(safe_name);

    let mut resp = client
        .get(clean_url)
        .timeout(Duration::from_secs(300))
        .header("User-Agent", format!("STORM-TORRENT/{}", current_version()))
        .send()
        .await
        .map_err(|e| format!("Download request failed: {e}"))?;

    if !is_allowed_download_url(resp.url().as_str()) {
        return Err("Blocked redirect to untrusted update host".to_string());
    }

    if !resp.status().is_success() {
        return Err(format!("Server returned HTTP {}", resp.status()));
    }

    let mut hasher = Sha256::new();
    let total = resp.content_length().unwrap_or(0);
    let mut file = tokio::fs::File::create(&dest)
        .await
        .map_err(|e| format!("Cannot create update file: {e}"))?;
    let mut downloaded: u64 = 0;
    let mut last_pct: u8 = 255;

    while let Some(chunk) = resp.chunk().await.map_err(|e| format!("Stream error: {e}"))? {
        if downloaded.saturating_add(chunk.len() as u64) > MAX_DOWNLOAD_BYTES {
            drop(file);
            let _ = tokio::fs::remove_file(&dest).await;
            return Err("Update package exceeds 300 MB safety cap".to_string());
        }
        hasher.update(&chunk);
        tokio::io::AsyncWriteExt::write_all(&mut file, &chunk)
            .await
            .map_err(|e| format!("Write error: {e}"))?;
        downloaded += chunk.len() as u64;
        let pct = if total > 0 {
            ((downloaded as f64 / total as f64) * 100.0).min(100.0) as u8
        } else {
            0
        };
        if pct != last_pct {
            last_pct = pct;
            on_progress(downloaded, total, pct);
        }
    }
    tokio::io::AsyncWriteExt::flush(&mut file)
        .await
        .map_err(|e| e.to_string())?;
    drop(file);

    let actual_hex = sha256_hex(&hasher.finalize());
    let Some(expected_hex) = extract_expected_sha256(notes, asset_name) else {
        let _ = tokio::fs::remove_file(&dest).await;
        return Err("Missing expected SHA-256 hash in release metadata (fail-closed)".to_string());
    };
    if actual_hex != expected_hex {
        let _ = tokio::fs::remove_file(&dest).await;
        return Err("SHA-256 verification failed for downloaded update".to_string());
    }
    let verify_path = dest.clone();
    let sig_ok = tokio::task::spawn_blocking(move || verify_authenticode(&verify_path))
        .await
        .unwrap_or(false);
    if !sig_ok {
        let _ = tokio::fs::remove_file(&dest).await;
        return Err("Authenticode signature verification failed for downloaded update".to_string());
    }

    on_progress(downloaded, total.max(downloaded), 100);
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_normalization_and_comparison() {
        assert_eq!(normalize_semver("2.4.0"), Some((2, 4, 0)));
        assert_eq!(normalize_semver("v2.4.0"), Some((2, 4, 0)));
        assert_eq!(normalize_semver("V2.4.0.0"), Some((2, 4, 0)));
        assert!(!is_newer_version("2.4.0", "2.4.0"));
        assert!(!is_newer_version("v2.4.0", "2.4.0"));
        assert!(!is_newer_version("2.3.1", "2.4.0"));
        assert!(is_newer_version("2.4.1", "2.4.0"));
        assert!(is_newer_version("v2.5.0", "2.4.0"));
        assert!(is_newer_version("3.0.0", "2.4.0"));
    }

    #[test]
    fn allowlist_and_sha256_extraction() {
        assert!(is_allowed_download_url(
            "https://stormgamesworld.ru/files/STORM_TORRENT_2.4.0_Setup.exe"
        ));
        assert!(is_allowed_download_url(
            "https://github.com/ReiKatari/STORM_TORRENT/releases/download/2.4.0/STORM_TORRENT_2.4.0_Setup.exe"
        ));
        assert!(is_allowed_download_url(
            "https://objects.githubusercontent.com/github-production-release-asset/123"
        ));
        assert!(is_allowed_download_url(
            "https://release-assets.githubusercontent.com/123"
        ));
        assert!(!is_allowed_download_url("http://github.com/a.exe"));
        assert!(!is_allowed_download_url(
            "https://evil.example/STORM_TORRENT_2.4.0_Setup.exe"
        ));

        let sha = "a".repeat(64);
        let notes = format!("- `STORM_TORRENT_2.4.0_Setup.exe`: `{sha}`\n");
        assert_eq!(
            extract_expected_sha256(&notes, "STORM_TORRENT_2.4.0_Setup.exe"),
            Some(sha)
        );
    }

    #[test]
    fn pure_rust_sha256_matches_fips_180_4_vectors() {
        assert_eq!(
            sha256_hex(&sha256_bytes(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(&sha256_bytes(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        let mut streaming = Sha256::new();
        streaming.update(b"abcdbcdecdefdefgefghfghighij");
        streaming.update(b"hijkijkljklmklmnlmnomnopnopq");
        assert_eq!(
            sha256_hex(&streaming.finalize()),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn parse_release_populates_dual_mirror_and_rewrites_zero_host() {
        let raw = serde_json::json!({
            "release": {
                "version": "9.9.9",
                "title": "STORM TORRENT 9.9.9",
                "notes": "Test release",
                "createdAt": "2026-12-25T00:00:00Z",
                "html_url": "https://0.0.0.0:4000/programs/STORM_TORRENT?tab=releases",
                "assets": [
                    {
                        "name": "STORM_TORRENT_9.9.9_Setup.exe",
                        "download_url": "https://0.0.0.0:4000/files/STORM_TORRENT_9.9.9_Setup.exe",
                        "sizeBytes": 64000000
                    }
                ]
            }
        });
        let info = parse_release_json(&raw, "stormgamesworld").expect("parsed");
        assert!(info.update_available);
        assert_eq!(info.latest_version.as_deref(), Some("9.9.9"));
        assert_eq!(info.published_at, "2026-12-25T00:00:00Z");
        assert_eq!(
            info.sgw_release_url,
            "https://stormgamesworld.ru/programs?repo=STORM_TORRENT"
        );
        assert_eq!(
            info.sgw_download_url,
            "https://stormgamesworld.ru/files/STORM_TORRENT_9.9.9_Setup.exe"
        );
        assert_eq!(info.sgw_asset_size, 64000000);
    }

    #[test]
    fn extract_expected_sha256_requires_exact_64_hex_boundary() {
        let valid_hash = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let line = format!("STORM_TORRENT_3.2.0_Setup.exe sha256:{valid_hash}");
        assert_eq!(
            extract_expected_sha256(&line, "STORM_TORRENT_3.2.0_Setup.exe").as_deref(),
            Some(valid_hash)
        );
        // Embedded inside a longer alphanumeric token must not match.
        let glued = format!("STORM_TORRENT_3.2.0_Setup.exe x{valid_hash}z");
        assert_eq!(
            extract_expected_sha256(&glued, "STORM_TORRENT_3.2.0_Setup.exe"),
            None
        );
        // Wrong asset line must not match.
        assert_eq!(
            extract_expected_sha256(&line, "OTHER_Setup.exe"),
            None
        );
    }

    #[test]
    fn sanitize_update_asset_name_rejects_traversal() {
        assert_eq!(sanitize_update_asset_name(""), "STORM_TORRENT_Setup.exe");
        assert_eq!(sanitize_update_asset_name("."), "STORM_TORRENT_Setup.exe");
        assert_eq!(sanitize_update_asset_name(".."), "STORM_TORRENT_Setup.exe");
        assert_eq!(
            sanitize_update_asset_name("../evil.exe"),
            "STORM_TORRENT_Setup.exe"
        );
        assert_eq!(
            sanitize_update_asset_name("STORM_TORRENT_3.2.0_Setup.exe"),
            "STORM_TORRENT_3.2.0_Setup.exe"
        );
    }
}
