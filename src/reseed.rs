use std::collections::BTreeSet;
use std::sync::OnceLock;
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use base64::Engine as _;
use regex::Regex;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

use crate::models::{ReseedMessageInput, SmtpConfig};

const SMTP_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_CONTACTS: usize = 8;

fn email_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)[a-z0-9._%+\-]{1,64}@[a-z0-9.\-]{1,253}\.[a-z]{2,24}")
            .expect("valid email regex")
    })
}

fn url_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"https?://[^\s<>"'\)\]]+"#).expect("valid url regex"))
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExtractedContacts {
    pub emails: Vec<String>,
    pub urls: Vec<String>,
}

/// Extracts unique author emails and HTTP(S) topic/tracker URLs from torrent metadata.
pub fn extract_reseed_contacts(
    comment: Option<&str>,
    created_by: Option<&str>,
    tracker_urls: &[String],
) -> ExtractedContacts {
    let mut emails = BTreeSet::new();
    let mut urls = BTreeSet::new();

    for source in [comment, created_by].into_iter().flatten() {
        for m in email_regex().find_iter(source) {
            let candidate = m.as_str().trim_matches('.').to_ascii_lowercase();
            if is_valid_email_addr(&candidate) && !candidate.ends_with(".local") {
                emails.insert(candidate);
                if emails.len() >= MAX_CONTACTS {
                    break;
                }
            }
        }
        for m in url_regex().find_iter(source) {
            let cleaned = m
                .as_str()
                .trim_end_matches(|c: char| matches!(c, '.' | ',' | ';' | ':' | '!' | '?' | ')'));
            if let Ok(parsed) = url::Url::parse(cleaned) {
                if matches!(parsed.scheme(), "http" | "https") && parsed.host_str().is_some() {
                    urls.insert(parsed.to_string());
                    if urls.len() >= MAX_CONTACTS {
                        break;
                    }
                }
            }
        }
    }

    if urls.len() < MAX_CONTACTS {
        for trk in tracker_urls {
            if let Ok(parsed) = url::Url::parse(trk.trim()) {
                if matches!(parsed.scheme(), "http" | "https") {
                    if let Some(host) = parsed.host_str() {
                        let host_lower = host.to_ascii_lowercase();
                        if !host_lower.is_empty()
                            && !host_lower.starts_with("127.")
                            && host_lower != "localhost"
                        {
                            let mut origin = format!("{}://{}", parsed.scheme(), host_lower);
                            if let Some(port) = parsed.port() {
                                let is_default = (parsed.scheme() == "http" && port == 80)
                                    || (parsed.scheme() == "https" && port == 443);
                                if !is_default {
                                    origin.push(':');
                                    origin.push_str(&port.to_string());
                                }
                            }
                            urls.insert(origin);
                            if urls.len() >= MAX_CONTACTS {
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    ExtractedContacts {
        emails: emails.into_iter().collect(),
        urls: urls.into_iter().collect(),
    }
}

/// Clamps displayed percentage to <= 99.9% whenever remaining bytes > 0 or not finished.
pub fn safe_progress_pct(downloaded_bytes: u64, size_bytes: u64, finished: bool) -> f64 {
    if size_bytes == 0 {
        return if finished { 100.0 } else { 0.0 };
    }
    let remaining = size_bytes.saturating_sub(downloaded_bytes);
    if finished && remaining == 0 {
        return 100.0;
    }
    let raw = (downloaded_bytes as f64 / size_bytes as f64) * 100.0;
    let clamped = raw.clamp(0.0, 100.0);
    if remaining > 0 && clamped >= 99.95 {
        99.9
    } else if !finished && clamped >= 99.95 {
        99.9
    } else {
        (clamped * 10.0).round() / 10.0
    }
}

pub fn format_bytes_human(bytes: u64, ru: bool) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    const TB: f64 = GB * 1024.0;
    let b = bytes as f64;
    if b >= TB {
        format!("{:.2} {}", b / TB, if ru { "ТБ" } else { "TB" })
    } else if b >= GB {
        format!("{:.2} {}", b / GB, if ru { "ГБ" } else { "GB" })
    } else if b >= MB {
        format!("{:.1} {}", b / MB, if ru { "МБ" } else { "MB" })
    } else if b >= KB {
        format!("{:.1} {}", b / KB, if ru { "КБ" } else { "KB" })
    } else {
        format!("{} {}", bytes, if ru { "Б" } else { "B" })
    }
}

pub fn build_reseed_message(input: &ReseedMessageInput) -> (String, String) {
    let ru = input.lang.trim().to_ascii_lowercase().starts_with("ru");
    let remaining = input.size_bytes.saturating_sub(input.downloaded_bytes);
    let pct = safe_progress_pct(input.downloaded_bytes, input.size_bytes, input.finished);
    let clean_name = sanitize_single_line(&input.name);

    let subject = if ru {
        format!(
            "Просьба о сидировании: {} ({:.1}%)",
            clean_name, pct
        )
    } else {
        format!(
            "Reseed request: {} ({:.1}%)",
            clean_name, pct
        )
    };

    let mut lines = Vec::new();
    if ru {
        lines.push("Здравствуйте!".to_string());
        lines.push(String::new());
        lines.push(format!(
            "Раздача \"{}\" не может завершиться из-за отсутствия активных сидов.",
            clean_name
        ));
        lines.push(format!("Info-hash: {}", input.hash));
        lines.push(format!(
            "Прогресс: {:.1}% (скачано {} из {}, осталось {})",
            pct,
            format_bytes_human(input.downloaded_bytes, true),
            format_bytes_human(input.size_bytes, true),
            format_bytes_human(remaining, true)
        ));
        lines.push(format!(
            "Сиды: {} ({}) | Пиры: {} ({})",
            input.seeds_connected, input.seeds_total, input.peers_connected, input.peers_total
        ));
        if !input.magnet_uri.trim().is_empty() {
            lines.push(format!("Magnet: {}", input.magnet_uri.trim()));
        }
        lines.push(String::new());
        lines.push(
            "Если у вас сохранились файлы этой раздачи, пожалуйста, вернитесь на сидирование хотя бы на время. Спасибо!"
                .to_string(),
        );
        lines.push("Отправлено через STORM TORRENT.".to_string());
    } else {
        lines.push("Hello!".to_string());
        lines.push(String::new());
        lines.push(format!(
            "The torrent \"{}\" is stalled with no active seeders.",
            clean_name
        ));
        lines.push(format!("Info-hash: {}", input.hash));
        lines.push(format!(
            "Progress: {:.1}% ({} of {} downloaded, {} remaining)",
            pct,
            format_bytes_human(input.downloaded_bytes, false),
            format_bytes_human(input.size_bytes, false),
            format_bytes_human(remaining, false)
        ));
        lines.push(format!(
            "Seeds: {} ({}) | Peers: {} ({})",
            input.seeds_connected, input.seeds_total, input.peers_connected, input.peers_total
        ));
        if !input.magnet_uri.trim().is_empty() {
            lines.push(format!("Magnet: {}", input.magnet_uri.trim()));
        }
        lines.push(String::new());
        lines.push(
            "If you still have these files, please consider reseeding for a while. Thank you!"
                .to_string(),
        );
        lines.push("Sent via STORM TORRENT.".to_string());
    }

    (subject, lines.join("\r\n"))
}

fn pct_encode_query_component(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 32);
    for b in raw.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn build_mailto_url(to: &str, subject: &str, body: &str) -> Result<String> {
    let clean_to = to.trim();
    if !clean_to.is_empty() && !is_valid_email_addr(clean_to) {
        return Err(anyhow!("Invalid recipient email address"));
    }
    let clean_subject = sanitize_single_line(subject);
    let url = format!(
        "mailto:{}?subject={}&body={}",
        clean_to,
        pct_encode_query_component(&clean_subject),
        pct_encode_query_component(body)
    );
    Ok(url)
}

pub fn validate_no_crlf(label: &str, value: &str) -> Result<()> {
    if value.contains('\r') || value.contains('\n') || value.contains('\0') {
        return Err(anyhow!("Invalid control characters in {label}"));
    }
    Ok(())
}

pub fn is_valid_email_addr(email: &str) -> bool {
    let e = email.trim();
    if e.is_empty() || e.len() > 254 {
        return false;
    }
    if e.contains('\r') || e.contains('\n') || e.contains('\0') || e.contains(' ') {
        return false;
    }
    let Some((local, domain)) = e.split_once('@') else {
        return false;
    };
    if local.is_empty() || local.len() > 64 || domain.is_empty() || domain.contains('@') {
        return false;
    }
    if !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.') {
        return false;
    }
    !e.contains('<') && !e.contains('>') && !e.contains(',') && !e.contains(';')
}

pub fn validate_smtp_host(host: &str) -> Result<String> {
    validate_no_crlf("SMTP host", host)?;
    let h = host.trim();
    if h.is_empty() || h.len() > 253 {
        return Err(anyhow!("SMTP host is empty or too long"));
    }
    if h.chars()
        .any(|c| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':')))
    {
        return Err(anyhow!("SMTP host contains invalid characters"));
    }
    Ok(h.to_string())
}

fn sanitize_single_line(s: &str) -> String {
    s.chars()
        .map(|c| if matches!(c, '\r' | '\n' | '\0') { ' ' } else { c })
        .collect::<String>()
        .trim()
        .to_string()
}

pub fn encode_mime_subject(subject: &str) -> String {
    let clean = sanitize_single_line(subject);
    let b64 = base64::engine::general_purpose::STANDARD.encode(clean.as_bytes());
    format!("=?UTF-8?B?{b64}?=")
}

pub fn format_mime_message(from: &str, to: &str, subject: &str, body: &str) -> Result<Vec<u8>> {
    validate_no_crlf("from", from)?;
    validate_no_crlf("to", to)?;
    validate_no_crlf("subject", subject)?;
    if !is_valid_email_addr(from) {
        return Err(anyhow!("Invalid sender email address"));
    }
    if !is_valid_email_addr(to) {
        return Err(anyhow!("Invalid recipient email address"));
    }

    let date_hdr = chrono::Utc::now().to_rfc2822();
    let msg_id = format!(
        "<{}.{}@storm-torrent.local>",
        chrono::Utc::now().timestamp_millis(),
        rand::random::<u32>()
    );
    let body_b64 = base64::engine::general_purpose::STANDARD.encode(body.as_bytes());
    let mut wrapped_body = String::with_capacity(body_b64.len() + body_b64.len() / 32 + 4);
    for chunk in body_b64.as_bytes().chunks(76) {
        wrapped_body.push_str(std::str::from_utf8(chunk).unwrap_or_default());
        wrapped_body.push_str("\r\n");
    }

    let mut msg = String::new();
    msg.push_str(&format!("From: <{}>\r\n", from.trim()));
    msg.push_str(&format!("To: <{}>\r\n", to.trim()));
    msg.push_str(&format!("Subject: {}\r\n", encode_mime_subject(subject)));
    msg.push_str(&format!("Date: {date_hdr}\r\n"));
    msg.push_str(&format!("Message-ID: {msg_id}\r\n"));
    msg.push_str("MIME-Version: 1.0\r\n");
    msg.push_str("Content-Type: text/plain; charset=UTF-8\r\n");
    msg.push_str("Content-Transfer-Encoding: base64\r\n");
    msg.push_str("X-Mailer: STORM TORRENT\r\n");
    msg.push_str("\r\n");
    msg.push_str(&wrapped_body);
    msg.push_str(".\r\n");
    Ok(msg.into_bytes())
}

async fn read_smtp_response<R: AsyncRead + Unpin>(reader: &mut BufReader<R>) -> Result<(u16, String)> {
    let mut full = String::new();
    let mut code = 0u16;
    loop {
        let mut line = String::new();
        let n = tokio::time::timeout(SMTP_TIMEOUT, reader.read_line(&mut line))
            .await
            .context("SMTP response timed out")?
            .context("SMTP read error")?;
        if n == 0 {
            return Err(anyhow!("SMTP server closed connection unexpectedly"));
        }
        let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
        if trimmed.len() >= 3 {
            if let Ok(parsed) = trimmed[..3].parse::<u16>() {
                code = parsed;
            }
        }
        if !full.is_empty() {
            full.push(' ');
        }
        full.push_str(trimmed);
        if trimmed.len() < 4 || trimmed.as_bytes()[3] == b' ' {
            break;
        }
    }
    Ok((code, full))
}

async fn smtp_cmd<S: AsyncRead + AsyncWrite + Unpin>(
    reader: &mut BufReader<S>,
    cmd: &str,
    expected_codes: &[u16],
    safe_label: &str,
) -> Result<(u16, String)> {
    tokio::time::timeout(SMTP_TIMEOUT, async {
        reader.get_mut().write_all(cmd.as_bytes()).await?;
        reader.get_mut().write_all(b"\r\n").await?;
        reader.get_mut().flush().await
    })
    .await
    .context("SMTP write timed out")?
    .with_context(|| format!("SMTP write failed for {safe_label}"))?;

    let (code, resp) = read_smtp_response(reader).await?;
    if !expected_codes.contains(&code) {
        return Err(anyhow!("SMTP {safe_label} rejected ({code}): {resp}"));
    }
    Ok((code, resp))
}

async fn run_smtp_session<S: AsyncRead + AsyncWrite + Unpin>(
    mut stream: S,
    cfg: &SmtpConfig,
    to: &str,
    subject: &str,
    body: &str,
    already_tls: bool,
) -> Result<()> {
    let from = if cfg.from.trim().is_empty() {
        cfg.username.trim()
    } else {
        cfg.from.trim()
    };
    let mime_bytes = format_mime_message(from, to, subject, body)?;

    let mut reader = BufReader::new(&mut stream);
    if !already_tls {
        let (code, resp) = read_smtp_response(&mut reader).await?;
        if code != 220 {
            return Err(anyhow!("SMTP greeting rejected ({code}): {resp}"));
        }
        smtp_cmd(&mut reader, "EHLO storm-torrent.local", &[250], "EHLO").await?;
    } else {
        let (code, resp) = read_smtp_response(&mut reader).await?;
        if code != 220 {
            return Err(anyhow!("SMTP TLS greeting rejected ({code}): {resp}"));
        }
        smtp_cmd(&mut reader, "EHLO storm-torrent.local", &[250], "EHLO").await?;
    }

    run_smtp_auth_and_send(&mut reader, cfg, from, to, &mime_bytes).await
}

async fn run_smtp_auth_and_send<S: AsyncRead + AsyncWrite + Unpin>(
    reader: &mut BufReader<S>,
    cfg: &SmtpConfig,
    from: &str,
    to: &str,
    mime_bytes: &[u8],
) -> Result<()> {
    if !cfg.username.trim().is_empty() {
        let user = cfg.username.trim();
        validate_no_crlf("SMTP username", user)?;
        let plain_token = format!("\0{}\0{}", user, cfg.password);
        let plain_b64 = base64::engine::general_purpose::STANDARD.encode(plain_token.as_bytes());
        let plain_cmd = format!("AUTH PLAIN {plain_b64}");
        let plain_res = smtp_cmd(reader, &plain_cmd, &[235], "AUTH PLAIN").await;
        if plain_res.is_err() {
            // Fallback to AUTH LOGIN for servers that require two-step auth
            smtp_cmd(reader, "AUTH LOGIN", &[334], "AUTH LOGIN").await?;
            let user_b64 = base64::engine::general_purpose::STANDARD.encode(user.as_bytes());
            smtp_cmd(reader, &user_b64, &[334], "AUTH LOGIN username").await?;
            let pass_b64 = base64::engine::general_purpose::STANDARD.encode(cfg.password.as_bytes());
            smtp_cmd(reader, &pass_b64, &[235], "AUTH LOGIN password").await?;
        }
    }

    smtp_cmd(reader, &format!("MAIL FROM:<{}>", from.trim()), &[250], "MAIL FROM").await?;
    smtp_cmd(reader, &format!("RCPT TO:<{}>", to.trim()), &[250, 251], "RCPT TO").await?;
    smtp_cmd(reader, "DATA", &[354], "DATA").await?;

    tokio::time::timeout(SMTP_TIMEOUT, async {
        reader.get_mut().write_all(mime_bytes).await?;
        reader.get_mut().flush().await
    })
    .await
    .context("SMTP DATA upload timed out")?
    .context("SMTP DATA write failed")?;

    let (code, resp) = read_smtp_response(reader).await?;
    if code != 250 {
        return Err(anyhow!("SMTP DATA rejected ({code}): {resp}"));
    }

    let _ = smtp_cmd(reader, "QUIT", &[221, 250], "QUIT").await;
    Ok(())
}

#[cfg(target_os = "windows")]
async fn upgrade_tls_tcp(tcp: TcpStream, host: &str) -> Result<tokio_native_tls::TlsStream<TcpStream>> {
    let connector = native_tls::TlsConnector::new().context("Failed to initialize TLS connector")?;
    let async_conn = tokio_native_tls::TlsConnector::from(connector);
    tokio::time::timeout(SMTP_TIMEOUT, async_conn.connect(host, tcp))
        .await
        .context("SMTP TLS handshake timed out")?
        .context("SMTP TLS handshake failed")
}

#[cfg(not(target_os = "windows"))]
async fn upgrade_tls_tcp(
    tcp: TcpStream,
    host: &str,
) -> Result<tokio_rustls::client::TlsStream<TcpStream>> {
    use std::sync::Arc;
    let mut root_store = rustls::RootCertStore::empty();
    root_store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let config = rustls::ClientConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .context("Failed to configure TLS versions")?
    .with_root_certificates(root_store)
    .with_no_client_auth();
    let connector = tokio_rustls::TlsConnector::from(Arc::new(config));
    let server_name = rustls_pki_types::ServerName::try_from(host.to_string())
        .map_err(|_| anyhow!("Invalid TLS server name: {host}"))?;
    tokio::time::timeout(SMTP_TIMEOUT, connector.connect(server_name, tcp))
        .await
        .context("SMTP TLS handshake timed out")?
        .context("SMTP TLS handshake failed")
}

pub async fn send_smtp_email(cfg: &SmtpConfig, to: &str, subject: &str, body: &str) -> Result<()> {
    let host = validate_smtp_host(&cfg.host)?;
    let port = if cfg.port == 0 {
        match cfg.tls_mode.trim().to_ascii_lowercase().as_str() {
            "smtps" => 465,
            "plain" => 25,
            _ => 587,
        }
    } else {
        cfg.port
    };
    let tls_mode = cfg.tls_mode.trim().to_ascii_lowercase();
    let from = if cfg.from.trim().is_empty() {
        cfg.username.trim()
    } else {
        cfg.from.trim()
    };
    let mime_bytes = format_mime_message(from, to, subject, body)?;

    let addr = format!("{host}:{port}");
    let tcp = tokio::time::timeout(SMTP_TIMEOUT, TcpStream::connect(&addr))
        .await
        .context("SMTP connection timed out")?
        .with_context(|| format!("SMTP failed to connect to {addr}"))?;

    match tls_mode.as_str() {
        "smtps" | "ssl" | "tls" => {
            let tls_stream = upgrade_tls_tcp(tcp, &host).await?;
            run_smtp_session(tls_stream, cfg, to, subject, body, true).await
        }
        "plain" | "none" => run_smtp_session(tcp, cfg, to, subject, body, false).await,
        _ => {
            // Default: STARTTLS
            let mut tcp = tcp;
            let mut reader = BufReader::new(&mut tcp);
            let (code, resp) = read_smtp_response(&mut reader).await?;
            if code != 220 {
                return Err(anyhow!("SMTP greeting rejected ({code}): {resp}"));
            }
            smtp_cmd(&mut reader, "EHLO storm-torrent.local", &[250], "EHLO").await?;
            smtp_cmd(&mut reader, "STARTTLS", &[220], "STARTTLS").await?;
            drop(reader);
            let mut tls_stream = upgrade_tls_tcp(tcp, &host).await?;
            let mut tls_reader = BufReader::new(&mut tls_stream);
            smtp_cmd(&mut tls_reader, "EHLO storm-torrent.local", &[250], "EHLO (TLS)").await?;
            run_smtp_auth_and_send(&mut tls_reader, cfg, from, to, &mime_bytes).await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_contacts_finds_emails_and_urls() {
        let comment = Some("Please report missing files to Seeder.Admin@Example.ORG or visit https://rutracker.org/forum/viewtopic.php?t=123456.");
        let created_by = Some("archive_bot <helper@redump.info>");
        let trackers = vec![
            "udp://tracker.opentrackr.org:1337/announce".to_string(),
            "https://bt.archive.org:443/announce".to_string(),
            "http://127.0.0.1:8080/announce".to_string(),
        ];
        let got = extract_reseed_contacts(comment, created_by, &trackers);
        assert!(got.emails.contains(&"seeder.admin@example.org".to_string()));
        assert!(got.emails.contains(&"helper@redump.info".to_string()));
        assert!(got
            .urls
            .contains(&"https://rutracker.org/forum/viewtopic.php?t=123456".to_string()));
        assert!(got.urls.contains(&"https://bt.archive.org".to_string()));
        assert!(!got.urls.iter().any(|u| u.contains("127.0.0.1")));
    }

    #[test]
    fn crlf_injection_rejected() {
        assert!(validate_no_crlf("subject", "ok\r\nBcc: evil@example.com").is_err());
        assert!(validate_smtp_host("smtp.gmail.com\r\n").is_err());
        assert!(!is_valid_email_addr("user@example.com\r\nBcc: a@b.com"));
        assert!(format_mime_message(
            "sender@example.com",
            "dest@example.com\nX-Evil: 1",
            "hi",
            "body"
        )
        .is_err());
    }

    #[test]
    fn incomplete_torrent_clamps_below_100_percent() {
        let total_1_13_tb: u64 = 1_242_448_000_000;
        let remaining_64_mb: u64 = 64 * 1024 * 1024;
        let downloaded = total_1_13_tb - remaining_64_mb;
        let pct = safe_progress_pct(downloaded, total_1_13_tb, false);
        assert_eq!(pct, 99.9);
        let pct_done = safe_progress_pct(total_1_13_tb, total_1_13_tb, true);
        assert_eq!(pct_done, 100.0);
    }

    #[test]
    fn mailto_and_mime_subject_encode_utf8() {
        let input = ReseedMessageInput {
            name: "Nintendo GameCube".to_string(),
            hash: "0123456789abcdef".to_string(),
            size_bytes: 1_242_448_000_000,
            downloaded_bytes: 1_242_448_000_000 - 64 * 1024 * 1024,
            finished: false,
            seeds_connected: 0,
            seeds_total: 0,
            peers_connected: 1,
            peers_total: 5,
            magnet_uri: "magnet:?xt=urn:btih:0123456789abcdef".to_string(),
            lang: "ru".to_string(),
        };
        let (subj, body) = build_reseed_message(&input);
        assert!(subj.contains("99.9%"));
        assert!(body.contains("0123456789abcdef"));
        let mailto = build_mailto_url("author@example.org", &subj, &body).unwrap();
        assert!(mailto.starts_with("mailto:author@example.org?subject="));
        assert!(!mailto.contains('\n') && !mailto.contains('\r'));
        let mime_subj = encode_mime_subject(&subj);
        assert!(mime_subj.starts_with("=?UTF-8?B?") && mime_subj.ends_with("?="));
    }
}
