//! Tai PDF tu cac ung vien OA (landing -> citation_pdf_url -> PDF) (tach tu pdf.rs).

use std::time::{Duration, Instant};

use crate::app::AppState;

use super::http::{self};
use super::pdf::{parse_pdf_async, BROWSER_UA};
use super::text::find_ascii_ci;

fn absolute_url(value: &str, base: &str) -> String {
    match reqwest::Url::parse(base) {
        Ok(base_url) => base_url
            .join(value.trim())
            .map(|u| u.to_string())
            .unwrap_or_default(),
        Err(_) => value.trim().to_string(),
    }
}

fn attr_value(tag: &str, attr: &str) -> String {
    let lower = tag.to_lowercase();
    let Some(pos) = lower.find(attr) else {
        return String::new();
    };
    let after = tag[pos + attr.len()..].trim_start();
    let after = after.strip_prefix('=').unwrap_or(after).trim_start();
    let quote = after.chars().next().unwrap_or('"');
    if quote == '"' || quote == '\'' {
        let inner = &after[quote.len_utf8()..];
        let end = inner.find(quote).unwrap_or(inner.len());
        inner[..end].to_string()
    } else {
        after
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_end_matches('>')
            .to_string()
    }
}

/// Lay link PDF tu landing page theo chuan citation_pdf_url.
pub fn extract_citation_pdf_url(html: &str, base_url: &str) -> String {
    let bytes = html.as_bytes();
    let mut search_from = 0usize;
    while let Some(start) = find_ascii_ci(bytes, b"<meta", search_from) {
        let Some(end_rel) = bytes[start..].iter().position(|b| *b == b'>') else {
            break;
        };
        let tag = &html[start..=start + end_rel];
        if tag.to_lowercase().contains("citation_pdf_url") {
            let content = attr_value(tag, "content");
            if !content.is_empty() {
                return absolute_url(&content, base_url);
            }
        }
        search_from = start + end_rel + 1;
    }
    let mut search_from = 0usize;
    while let Some(start) = find_ascii_ci(bytes, b"<link", search_from) {
        let Some(end_rel) = bytes[start..].iter().position(|b| *b == b'>') else {
            break;
        };
        let tag = &html[start..=start + end_rel];
        let tag_lower = tag.to_lowercase();
        if tag_lower.contains("application/pdf") {
            let href = attr_value(tag, "href");
            if !href.is_empty() {
                return absolute_url(&href, base_url);
            }
        }
        search_from = start + end_rel + 1;
    }
    String::new()
}

#[derive(Debug, Clone)]
pub struct PdfCandidate {
    pub source: String,
    pub url: String,
    pub kind: String,
}

pub struct PdfFetchOutcome {
    pub ok: bool,
    pub text: String,
    pub url: String,
    pub attempts: Vec<serde_json::Value>,
}

fn looks_like_html(bytes: &[u8], content_type: &str) -> bool {
    if content_type.to_lowercase().contains("html") {
        return true;
    }
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(512)]).to_lowercase();
    let head = head.trim_start();
    head.starts_with("<!doctype html") || head.starts_with("<html") || head.contains("<head")
}

/// Thu lan luot cac candidate (PDF truc tiep + landing) cho toi khi doc duoc text.
pub async fn fetch_first_readable_pdf(
    state: &AppState,
    candidates: &[PdfCandidate],
    max_bytes: usize,
) -> PdfFetchOutcome {
    let mut attempts: Vec<serde_json::Value> = Vec::new();
    let started = Instant::now();
    for candidate in candidates.iter().take(5) {
        if started.elapsed() > Duration::from_millis(12000) {
            attempts.push(serde_json::json!({
                "source": candidate.source, "url": candidate.url, "result": "bỏ qua: hết ngân sách thời gian",
            }));
            break;
        }
        if candidate.url.trim().is_empty() {
            continue;
        }
        let base_attempt = |result: String| {
            serde_json::json!({
                "source": candidate.source,
                "url": candidate.url,
                "kind": candidate.kind,
                "result": result,
            })
        };
        let mut pdf_url = candidate.url.clone();
        if candidate.kind == "landing" {
            match http::fetch_bytes(
                state,
                &pdf_url,
                4 * 1024 * 1024,
                "text/html,application/xhtml+xml,*/*;q=0.8",
                7000,
                Some(BROWSER_UA),
            )
            .await
            {
                Ok(page) => {
                    let html = String::from_utf8_lossy(&page.bytes).to_string();
                    let found = extract_citation_pdf_url(&html, &page.final_url);
                    if found.is_empty() {
                        attempts.push(base_attempt(
                            "landing page không có citation_pdf_url".to_string(),
                        ));
                        continue;
                    }
                    pdf_url = found;
                }
                Err(e) => {
                    attempts.push(base_attempt(e.message()));
                    continue;
                }
            }
        }
        match http::fetch_bytes(
            state,
            &pdf_url,
            max_bytes,
            "application/pdf,text/html;q=0.9,*/*;q=0.8",
            7000,
            Some(BROWSER_UA),
        )
        .await
        {
            Ok(mut fetched) => {
                if looks_like_html(&fetched.bytes, &fetched.content_type) {
                    let html = String::from_utf8_lossy(&fetched.bytes).to_string();
                    let recovered = extract_citation_pdf_url(&html, &fetched.final_url);
                    if recovered.is_empty() || recovered == pdf_url {
                        attempts.push(base_attempt(
                            "nhận HTML thay vì PDF và không tìm thấy citation_pdf_url".to_string(),
                        ));
                        continue;
                    }
                    match http::fetch_bytes(
                        state,
                        &recovered,
                        max_bytes,
                        "application/pdf",
                        7000,
                        Some(BROWSER_UA),
                    )
                    .await
                    {
                        Ok(second) => fetched = second,
                        Err(e) => {
                            attempts.push(base_attempt(e.message()));
                            continue;
                        }
                    }
                }
                match parse_pdf_async(&fetched.bytes, "").await {
                    Ok(parsed) => {
                        if parsed.text.chars().count() < 800 {
                            attempts.push(base_attempt(
                                "PDF không có đủ text (có thể bản scan)".to_string(),
                            ));
                            continue;
                        }
                        attempts.push(base_attempt("ok".to_string()));
                        return PdfFetchOutcome {
                            ok: true,
                            text: parsed.text,
                            url: fetched.final_url.clone(),
                            attempts,
                        };
                    }
                    Err(e) => {
                        attempts.push(base_attempt(e.message()));
                        continue;
                    }
                }
            }
            Err(e) => {
                attempts.push(base_attempt(e.message()));
                continue;
            }
        }
    }
    PdfFetchOutcome {
        ok: false,
        text: String::new(),
        url: String::new(),
        attempts,
    }
}
