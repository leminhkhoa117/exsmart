//! Fetch research co SSRF guard + tien ich text (port utils/http.js va utils/text.js cu).

use std::net::{IpAddr, Ipv4Addr};
use std::sync::OnceLock;
use std::time::Duration;

use futures_util::StreamExt;

use crate::{app::AppState, error::AppError};

pub fn normalize_text(value: &str) -> String {
    let replaced: String = value
        .chars()
        .filter(|c| !matches!(c, '\u{200b}' | '\u{200c}' | '\u{200d}' | '\u{feff}'))
        .map(|c| {
            if matches!(c, '\u{a0}' | '\u{2007}' | '\u{202f}') {
                ' '
            } else {
                c
            }
        })
        .collect();
    let mut lines: Vec<String> = Vec::new();
    for raw_line in replaced
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .split('\n')
    {
        let collapsed: String = raw_line.split_whitespace().collect::<Vec<_>>().join(" ");
        lines.push(collapsed);
    }
    // Gop cac dong trong lien tiep xuong con toi da 1 dong trong.
    let mut out: Vec<String> = Vec::new();
    for line in lines {
        if line.is_empty() {
            if !out.is_empty() && !out.last().map(|l| l.is_empty()).unwrap_or(false) {
                out.push(line);
            }
        } else {
            out.push(line);
        }
    }
    out.join("\n").trim().to_string()
}

fn named_entity(name: &str) -> Option<char> {
    Some(match name.to_lowercase().as_str() {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        "copy" => '©',
        "reg" => '®',
        "trade" => '™',
        "hellip" => '…',
        "mdash" => '—',
        "ndash" => '–',
        "lsquo" => '‘',
        "rsquo" => '’',
        "ldquo" => '“',
        "rdquo" => '”',
        "bull" => '•',
        "middot" => '·',
        "deg" => '°',
        "plusmn" => '±',
        "times" => '×',
        "divide" => '÷',
        "le" => '≤',
        "ge" => '≥',
        "alpha" => 'α',
        "beta" => 'β',
        "gamma" => 'γ',
        "delta" => 'δ',
        "mu" => 'μ',
        _ => return None,
    })
}

pub fn decode_entities(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let bytes: Vec<char> = value.chars().collect();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == '&' {
            if let Some(end) = bytes[i..].iter().position(|c| *c == ';') {
                if end > 1 && end <= 12 {
                    let name: String = bytes[i + 1..i + end].iter().collect();
                    let decoded: Option<String> = if let Some(hex) =
                        name.strip_prefix("#x").or_else(|| name.strip_prefix("#X"))
                    {
                        u32::from_str_radix(hex, 16)
                            .ok()
                            .and_then(char::from_u32)
                            .map(|c| c.to_string())
                    } else if let Some(dec) = name.strip_prefix('#') {
                        dec.parse::<u32>()
                            .ok()
                            .and_then(char::from_u32)
                            .map(|c| c.to_string())
                    } else {
                        named_entity(&name).map(|c| c.to_string())
                    };
                    if let Some(text) = decoded {
                        out.push_str(&text);
                        i += end + 1;
                        continue;
                    }
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

const SCRUB_TAGS: [&str; 11] = [
    "script", "style", "noscript", "svg", "iframe", "form", "nav", "footer", "header", "aside",
    "button",
];

fn tag_name(tag: &str) -> String {
    tag.trim_start_matches('/')
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == ':')
        .collect::<String>()
        .to_lowercase()
}

fn strip_markup(input: &str, scrub: &[&str]) -> String {
    let lower = input.to_lowercase();
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            let Some(close_rel) = lower[i..].find('>') else {
                break;
            };
            let tag_inner = &input[i + 1..i + close_rel];
            let closing = tag_inner.trim_start().starts_with('/');
            let name = tag_name(tag_inner);
            if !closing && scrub.contains(&name.as_str()) {
                let close_pat = format!("</{name}");
                if let Some(end_rel) = lower[i + close_rel..].find(&close_pat) {
                    if let Some(gt_rel) = lower[i + close_rel + end_rel..].find('>') {
                        i = i + close_rel + end_rel + gt_rel + 1;
                        continue;
                    }
                }
                break;
            }
            if name == "br"
                || closing
                    && [
                        "p",
                        "div",
                        "h1",
                        "h2",
                        "h3",
                        "h4",
                        "h5",
                        "h6",
                        "li",
                        "tr",
                        "blockquote",
                        "figcaption",
                        "caption",
                        "section",
                        "article",
                    ]
                    .contains(&name.as_str())
            {
                out.push('\n');
            }
            i += close_rel + 1;
        } else {
            let next = lower[i..].find('<').map(|p| i + p).unwrap_or(input.len());
            out.push_str(&input[i..next]);
            i = next;
        }
    }
    out
}

fn extract_section<'a>(html: &'a str, tag: &str) -> Option<&'a str> {
    let lower = html.to_lowercase();
    let open = lower.find(&format!("<{tag}"))?;
    let start = lower[open..].find('>')? + open + 1;
    let close = lower[start..]
        .find(&format!("</{tag}>"))
        .map(|p| start + p)
        .unwrap_or(html.len());
    Some(&html[start..close])
}

pub fn html_to_text(html: &str) -> String {
    if html.is_empty() {
        return String::new();
    }
    let content = extract_section(html, "article")
        .or_else(|| extract_section(html, "main"))
        .or_else(|| extract_section(html, "body"))
        .unwrap_or(html);
    normalize_text(&decode_entities(&strip_markup(content, &SCRUB_TAGS)))
}

pub fn strip_html(html: &str) -> String {
    if html.is_empty() {
        return String::new();
    }
    normalize_text(&decode_entities(&strip_markup(
        html,
        &["script", "style", "noscript", "svg", "iframe", "form"],
    )))
}

pub fn xml_to_text(xml: &str) -> String {
    if xml.is_empty() {
        return String::new();
    }
    let mut content = extract_section(xml, "body").unwrap_or(xml).to_string();
    for tag in ["ref-list", "back"] {
        loop {
            let lower = content.to_lowercase();
            let Some(open) = lower.find(&format!("<{tag}")) else {
                break;
            };
            let Some(close) = lower[open..].find(&format!("</{tag}>")) else {
                break;
            };
            let end = open + close + tag.len() + 3;
            content.replace_range(open..end.min(content.len()), " ");
        }
    }
    let mut out = String::with_capacity(content.len());
    let lower = content.to_lowercase();
    let bytes = content.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            let Some(close_rel) = lower[i..].find('>') else {
                break;
            };
            let raw_tag = &content[i + 1..i + close_rel];
            let name = tag_name(raw_tag);
            let closing = raw_tag.trim_start().starts_with('/');
            if name == "table-wrap" && !closing {
                out.push_str("\n[Bảng]\n");
            } else if (closing
                && [
                    "p",
                    "title",
                    "sec",
                    "td",
                    "th",
                    "tr",
                    "caption",
                    "list-item",
                    "label",
                    "article-title",
                    "table-wrap",
                ]
                .contains(&name.as_str()))
                || (!closing && name == "caption")
            {
                out.push('\n');
            } else {
                out.push(' ');
            }
            i += close_rel + 1;
        } else {
            let next = lower[i..].find('<').map(|p| i + p).unwrap_or(content.len());
            out.push_str(&content[i..next]);
            i = next;
        }
    }
    normalize_text(&decode_entities(&out))
}

pub fn extract_html_title(html: &str) -> String {
    let lower = html.to_lowercase();
    for marker in ["og:title", "twitter:title"] {
        if let Some(pos) = lower.find(marker) {
            let slice = &html[pos..];
            if let Some(content_pos) = slice.find("content=") {
                let after = &slice[content_pos + "content=".len()..];
                let after = after.trim_start_matches(['"', '\'', ' ']);
                let end = after.find(['"', '\'']).unwrap_or(after.len());
                let title = normalize_text(&decode_entities(&after[..end]));
                if !title.is_empty() {
                    return title;
                }
            }
        }
    }
    if let Some(title) = extract_section(html, "title") {
        let t = normalize_text(&decode_entities(&strip_markup(title, &[])));
        if !t.is_empty() {
            return t;
        }
    }
    if let Some(h1) = extract_section(html, "h1") {
        return normalize_text(&decode_entities(&strip_markup(h1, &[])));
    }
    String::new()
}

pub fn truncate_text(text: &str, max_chars: usize) -> String {
    let value = normalize_text(text);
    if value.chars().count() <= max_chars {
        return value;
    }
    let cut: String = value.chars().take(max_chars).collect();
    format!("{cut}\n\n[…văn bản đã được rút gọn do quá dài…]")
}

pub fn split_into_chunks(text: &str, max_chars: usize) -> Vec<String> {
    let value = normalize_text(text);
    if value.is_empty() {
        return Vec::new();
    }
    if value.chars().count() <= max_chars {
        return vec![value];
    }
    let mut chunks: Vec<String> = Vec::new();
    let mut current = String::new();
    for paragraph in value.split("\n\n") {
        let mut rest = paragraph.to_string();
        while !rest.is_empty() {
            let room = max_chars
                .saturating_sub(current.chars().count() + if current.is_empty() { 0 } else { 2 });
            if rest.chars().count() <= room {
                if !current.is_empty() {
                    current.push_str("\n\n");
                }
                current.push_str(&rest);
                rest = String::new();
            } else if current.is_empty() {
                let cut: String = rest.chars().take(max_chars).collect();
                let cut_len = cut.len();
                chunks.push(cut);
                rest = rest[cut_len..].to_string();
            } else {
                chunks.push(current.clone());
                current = String::new();
            }
        }
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

pub fn user_agent(state: &AppState) -> String {
    format!("PTBrain/0.2 (mailto:{})", state.config.contact_email)
}

fn ipv4_in(v4: u32, base: u32, prefix: u32) -> bool {
    if prefix == 0 {
        return true;
    }
    let mask = u32::MAX << (32 - prefix);
    (v4 & mask) == (base & mask)
}

fn ipv4_private(ip: Ipv4Addr) -> bool {
    let v = u32::from(ip);
    let blocks: [(u32, u32); 14] = [
        (0x0000_0000, 8),
        (0x0a00_0000, 8),
        (0x6440_0000, 10),
        (0x7f00_0000, 8),
        (0xa9fe_0000, 16),
        (0xac10_0000, 12),
        (0xc000_0000, 24),
        (0xc000_0200, 24),
        (0xc0a8_0000, 16),
        (0xc612_0000, 15),
        (0xc633_6400, 24),
        (0xcb00_7100, 24),
        (0xe000_0000, 4),
        (0xf000_0000, 4),
    ];
    blocks
        .iter()
        .any(|(base, prefix)| ipv4_in(v, *base, *prefix))
}

pub fn is_private_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => ipv4_private(v4),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return ipv4_private(v4);
            }
            let segs = v6.segments();
            v6.is_loopback()
                || v6.is_unspecified()
                || (segs[0] & 0xfe00) == 0xfc00
                || (segs[0] & 0xffc0) == 0xfe80
                || (segs[0] == 0x2001 && segs[1] == 0x0db8)
                || (segs[0] & 0xff00) == 0xff00
        }
    }
}

/// Chan SSRF: chi http/https toi host public (tru khi config cho phep dung trong test).
pub async fn assert_public_url(state: &AppState, raw: &str) -> Result<String, AppError> {
    let url = reqwest::Url::parse(raw).map_err(|_| AppError::bad_request("URL không hợp lệ"))?;
    if url.scheme() != "http" && url.scheme() != "https" {
        return Err(AppError::bad_request("URL không hợp lệ"));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(AppError::bad_request(
            "URL không được chứa thông tin đăng nhập",
        ));
    }
    if state.config.research_allow_private_urls {
        return Ok(url.to_string());
    }
    let host = url.host_str().unwrap_or("").to_lowercase();
    if host == "localhost" || host.ends_with(".local") || host.ends_with(".internal") {
        return Err(AppError::bad_request("Không cho phép URL nội bộ"));
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        if is_private_ip(ip) {
            return Err(AppError::bad_request("Không cho phép URL nội bộ"));
        }
        return Ok(url.to_string());
    }
    let port = url
        .port_or_known_default()
        .unwrap_or(if url.scheme() == "https" { 443 } else { 80 });
    let addresses: Vec<IpAddr> = match tokio::net::lookup_host((host.as_str(), port)).await {
        Ok(iter) => iter.map(|a| a.ip()).collect(),
        Err(_) => {
            return Err(AppError::coded(
                axum::http::StatusCode::BAD_GATEWAY,
                "DNS_FAILED",
                "Không phân giải được tên miền của URL",
            ));
        }
    };
    if addresses.is_empty() || addresses.iter().any(|ip| is_private_ip(*ip)) {
        return Err(AppError::bad_request("Không cho phép URL nội bộ"));
    }
    Ok(url.to_string())
}

pub struct FetchedBytes {
    pub bytes: Vec<u8>,
    pub content_type: String,
    pub final_url: String,
}

fn no_redirect_client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("tạo HTTP client không redirect")
    })
}

/// Tai noi dung co gioi han dung luong, kiem tra SSRF o tung redirect (cho URL do upstream/nguoi dung cap).
pub async fn fetch_bytes(
    state: &AppState,
    raw_url: &str,
    max_bytes: usize,
    accept: &str,
    timeout_ms: u64,
    extra_user_agent: Option<&str>,
) -> Result<FetchedBytes, AppError> {
    let mut current = raw_url.trim().to_string();
    for _hop in 0..=5 {
        let checked = assert_public_url(state, &current).await?;
        let mut request = no_redirect_client()
            .get(&checked)
            .header("Accept", accept)
            .header("User-Agent", extra_user_agent.unwrap_or(&user_agent(state)))
            .timeout(Duration::from_millis(timeout_ms));
        if extra_user_agent.is_some() {
            request = request.header("Accept-Language", "en-US,en;q=0.9");
        }
        let response = request
            .send()
            .await
            .map_err(|e| AppError::upstream(format!("Không tải được nội dung: {e}")))?;
        let status = response.status();
        if status.is_redirection() {
            let Some(location) = response
                .headers()
                .get(axum::http::header::LOCATION)
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string())
            else {
                return Err(AppError::upstream(format!("HTTP {}", status.as_u16())));
            };
            let base = reqwest::Url::parse(&checked)
                .map_err(|_| AppError::bad_request("URL không hợp lệ"))?;
            current = base
                .join(&location)
                .map_err(|_| AppError::bad_request("URL không hợp lệ"))?
                .to_string();
            continue;
        }
        if !status.is_success() {
            return Err(AppError::upstream(format!("HTTP {}", status.as_u16())));
        }
        let content_type = response
            .headers()
            .get(axum::http::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let mut stream = response.bytes_stream();
        let mut bytes: Vec<u8> = Vec::new();
        while let Some(chunk) = stream.next().await {
            let chunk =
                chunk.map_err(|e| AppError::upstream(format!("Không tải được nội dung: {e}")))?;
            bytes.extend_from_slice(&chunk);
            if bytes.len() > max_bytes {
                return Err(AppError::upstream("Nội dung quá lớn".to_string()));
            }
        }
        return Ok(FetchedBytes {
            bytes,
            content_type,
            final_url: checked,
        });
    }
    Err(AppError::upstream("Quá nhiều chuyển hướng".to_string()))
}

pub async fn fetch_text(
    state: &AppState,
    url: &str,
    max_bytes: usize,
    accept: &str,
    timeout_ms: u64,
) -> Result<String, AppError> {
    let fetched = fetch_bytes(state, url, max_bytes, accept, timeout_ms, None).await?;
    Ok(String::from_utf8_lossy(&fetched.bytes).to_string())
}

/// Goi API JSON theo base URL cau hinh (nguon tin cay tu config, khong ap SSRF gac lai).
pub async fn fetch_json_api(
    state: &AppState,
    url: &str,
    timeout_ms: u64,
) -> Result<serde_json::Value, AppError> {
    let response = state
        .http_client
        .get(url)
        .header("User-Agent", user_agent(state))
        .header("Accept", "application/json")
        .timeout(Duration::from_millis(timeout_ms))
        .send()
        .await
        .map_err(|e| AppError::upstream(format!("Không gọi được nguồn nghiên cứu: {e}")))?;
    if !response.status().is_success() {
        return Err(AppError::upstream(format!(
            "Nguồn nghiên cứu trả HTTP {}",
            response.status().as_u16()
        )));
    }
    response
        .json::<serde_json::Value>()
        .await
        .map_err(|e| AppError::upstream(format!("Nguồn nghiên cứu trả JSON không hợp lệ: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_ip_ranges_blocked() {
        assert!(is_private_ip("127.0.0.1".parse().unwrap()));
        assert!(is_private_ip("10.1.2.3".parse().unwrap()));
        assert!(is_private_ip("192.168.1.1".parse().unwrap()));
        assert!(is_private_ip("172.16.0.5".parse().unwrap()));
        assert!(is_private_ip("::1".parse().unwrap()));
        assert!(!is_private_ip("8.8.8.8".parse().unwrap()));
        assert!(!is_private_ip("93.184.216.34".parse().unwrap()));
    }

    #[test]
    fn text_utils_work() {
        assert_eq!(normalize_text("a  b\n\n\n\nc"), "a b\n\nc");
        assert_eq!(decode_entities("&amp; &#65; &#x42;"), "& A B");
        let xml = "<body><p>Hello <b>world</b></p><ref-list><p>ref</p></ref-list></body>";
        assert_eq!(xml_to_text(xml), "Hello world");
        let html = "<html><head><title>T</title><script>x()</script></head><body><article><p>Para one.</p><p>Para two.</p></article></body></html>";
        assert_eq!(html_to_text(html), "Para one.\nPara two.");
    }
}
