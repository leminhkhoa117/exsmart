//! Trich text PDF theo trang + luu tru PDF goc cua nguoi dung (port services/research/pdf.js cu).

use std::time::{Duration, Instant};

use axum::http::StatusCode;
use futures_util::{AsyncReadExt, AsyncWriteExt};
use mongodb::options::GridFsBucketOptions;
use sha2::{Digest, Sha256};

use crate::{app::AppState, error::AppError};

use super::doc::FigureHintDoc;
use super::http::{self, normalize_text};

pub const MAX_PDF_PAGES: usize = 150;
const BROWSER_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/123.0.0.0 Safari/537.36";

#[derive(Debug, Clone)]
pub struct ParsedPdf {
    pub text: String,
    pub page_texts: Vec<String>,
    pub pages: i64,
    pub title: String,
    pub doi_from_filename: String,
    pub hash: String,
    pub figure_hints: Vec<FigureHintDoc>,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn valid_hash(hash: &str) -> bool {
    hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit())
}

fn clean_pdf_title(value: &str) -> String {
    let cleaned = normalize_text(value)
        .trim_end_matches(".pdf")
        .trim_end_matches(".PDF")
        .replace('_', " ");
    cleaned.chars().take(300).collect()
}

fn is_meaningful_title(value: &str) -> bool {
    let title = normalize_text(value);
    if title.chars().count() < 12 {
        return false;
    }
    let lower = title.to_lowercase();
    if [".indd", ".pdf", ".docx", ".doc", ".tex", ".qxd"]
        .iter()
        .any(|ext| lower.ends_with(ext))
    {
        return false;
    }
    if title.len() >= 3
        && title.len() <= 24
        && title
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
    {
        return false;
    }
    let letters: Vec<char> = lower.chars().filter(|c| c.is_ascii_alphabetic()).collect();
    letters.len() >= 3
}

fn infer_title_from_page(page_text: &str) -> String {
    let lines: Vec<&str> = page_text
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    let doi_index = lines
        .iter()
        .position(|l| l.to_lowercase().starts_with("doi"));
    let start = doi_index.map(|i| i + 1).unwrap_or(0);
    let mut parts: Vec<String> = Vec::new();
    for line in lines.iter().skip(start).take(10) {
        let lower = line.to_lowercase();
        if lower.contains('@')
            || lower.starts_with("doi")
            || lower.starts_with("http")
            || lower.starts_with("www.")
            || [
                "department",
                "university",
                "hospital",
                "institute",
                "college",
                "school",
                "correspondence",
                "e-mail",
                "email",
            ]
            .iter()
            .any(|w| lower.contains(w))
        {
            break;
        }
        if [
            "abstract",
            "summary",
            "introduction",
            "background",
            "keywords",
            "received",
            "accepted",
        ]
        .iter()
        .any(|w| lower.starts_with(w))
        {
            break;
        }
        if [
            "clinical section",
            "original paper",
            "research article",
            "review article",
        ]
        .contains(&lower.as_str())
        {
            continue;
        }
        if line.chars().count() > 140 {
            break;
        }
        parts.push((*line).to_string());
        if parts.join(" ").chars().count() > 200 {
            break;
        }
    }
    let title = normalize_text(&parts.join(" "));
    if title.chars().count() >= 12
        && title
            .to_lowercase()
            .chars()
            .any(|c| c.is_ascii_alphabetic())
    {
        title.chars().take(300).collect()
    } else {
        String::new()
    }
}

fn pdf_info_title(bytes: &[u8]) -> String {
    let Ok(doc) = lopdf::Document::load_mem(bytes) else {
        return String::new();
    };
    let Some(info_ref) = doc
        .trailer
        .get(b"Info")
        .ok()
        .and_then(|o| o.as_reference().ok())
    else {
        return String::new();
    };
    let Ok(info_obj) = doc.get_object(info_ref) else {
        return String::new();
    };
    let Ok(dict) = info_obj.as_dict() else {
        return String::new();
    };
    let Ok(title_obj) = dict.get(b"Title") else {
        return String::new();
    };
    let Ok(raw) = title_obj.as_str() else {
        return String::new();
    };
    String::from_utf8_lossy(raw)
        .trim_start_matches('\u{feff}')
        .to_string()
}

pub fn extract_figure_hints_from_pages(page_texts: &[String]) -> Vec<FigureHintDoc> {
    let mut out: Vec<FigureHintDoc> = Vec::new();
    for (index, page_text) in page_texts.iter().enumerate() {
        for line in page_text.lines() {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();
            let (kind, rest) = if lower.starts_with("figure") {
                ("figure", &trimmed["figure".len()..])
            } else if lower.starts_with("fig.") {
                ("figure", &trimmed["fig.".len()..])
            } else if lower.starts_with("fig ") {
                ("figure", &trimmed["fig ".len()..])
            } else if lower.starts_with("table") {
                ("table", &trimmed["table".len()..])
            } else {
                continue;
            };
            let rest = rest.trim_start_matches(['.', ':', ' ']);
            let Some(first) = rest.chars().next() else {
                continue;
            };
            if !first.is_ascii_digit() {
                continue;
            }
            let label_words: Vec<&str> = trimmed.split_whitespace().take(2).collect();
            let label = label_words.join(" ");
            if out
                .iter()
                .any(|h| h.label == label && h.page == (index + 1) as i64)
            {
                continue;
            }
            out.push(FigureHintDoc {
                label,
                kind: kind.to_string(),
                page: (index + 1) as i64,
                caption: trimmed.chars().take(300).collect(),
            });
            if out.len() >= 12 {
                return out;
            }
        }
    }
    out
}

pub fn extract_figure_hints(text: &str) -> Vec<FigureHintDoc> {
    extract_figure_hints_from_pages(&[text.to_string()])
}

/// Trich text tu PDF. PDF scan khong co text se tra loi ro rang (chua ho tro OCR).
pub fn parse_pdf_buffer(bytes: &[u8], filename: &str) -> Result<ParsedPdf, AppError> {
    if bytes.is_empty() {
        return Err(AppError::bad_request("File PDF rỗng"));
    }
    let head_len = bytes.len().min(1024);
    let head = &bytes[..head_len];
    if !head.windows(5).any(|w| w == b"%PDF-") {
        return Err(AppError::bad_request("File không phải PDF hợp lệ"));
    }
    if let Ok(doc) = lopdf::Document::load_mem(bytes) {
        let pages = doc.get_pages().len();
        if pages > MAX_PDF_PAGES {
            return Err(AppError::bad_request(format!(
                "PDF quá dài (tối đa {MAX_PDF_PAGES} trang)"
            )));
        }
    }
    let page_texts = pdf_extract::extract_text_from_mem_by_pages(bytes).map_err(|e| {
        AppError::coded(
            StatusCode::UNPROCESSABLE_ENTITY,
            "PDF_PARSE_FAILED",
            format!("Không đọc được PDF: {e}"),
        )
    })?;
    let page_texts: Vec<String> = if page_texts.is_empty() {
        vec![String::new()]
    } else {
        page_texts
    };
    let text = normalize_text(
        &page_texts
            .iter()
            .enumerate()
            .map(|(i, page_text)| format!("[[page {}]]\n{}", i + 1, page_text))
            .collect::<Vec<_>>()
            .join("\n\n"),
    );
    if text.chars().count() < 200 {
        return Err(AppError::coded(
            StatusCode::UNPROCESSABLE_ENTITY,
            "PDF_SCANNED",
            "PDF có thể là bản scan (không có lớp text). Hiện chưa hỗ trợ OCR — hãy upload bản PDF có text hoặc dán nội dung.",
        ));
    }
    let info_title_raw = pdf_info_title(bytes);
    let info_title = clean_pdf_title(&info_title_raw);
    let inferred = infer_title_from_page(page_texts.first().map(|s| s.as_str()).unwrap_or(""));
    let title = if is_meaningful_title(&info_title) {
        info_title
    } else {
        inferred
    };
    Ok(ParsedPdf {
        pages: page_texts.len() as i64,
        hash: sha256_hex(bytes),
        doi_from_filename: super::metadata::doi_from_filename(filename),
        figure_hints: extract_figure_hints_from_pages(&page_texts),
        text,
        page_texts,
        title,
    })
}

pub async fn parse_pdf_async(bytes: &[u8], filename: &str) -> Result<ParsedPdf, AppError> {
    let owned = bytes.to_vec();
    let name = filename.to_string();
    tokio::task::spawn_blocking(move || parse_pdf_buffer(&owned, &name))
        .await
        .map_err(|_| AppError::internal())?
}

fn pdf_filename(hash: &str) -> String {
    format!("{}.pdf", hash.to_lowercase())
}

pub async fn save_pdf_buffer(state: &AppState, bytes: &[u8], hash: &str) -> Result<(), AppError> {
    if !valid_hash(hash) {
        return Err(AppError::bad_request("Hash PDF không hợp lệ"));
    }
    let filename = pdf_filename(hash);
    if state.config.storage_driver == "mongo" {
        let database = crate::auth::service::db(state)?;
        let bucket = database.gridfs_bucket(
            GridFsBucketOptions::builder()
                .bucket_name("uploads".to_string())
                .build(),
        );
        let mut stream = bucket
            .open_upload_stream(format!("papers/{filename}"))
            .await
            .map_err(|_| AppError::internal())?;
        stream
            .write_all(bytes)
            .await
            .map_err(|_| AppError::internal())?;
        stream.close().await.map_err(|_| AppError::internal())?;
        return Ok(());
    }
    let dir = std::path::Path::new(&state.config.upload_dir).join("papers");
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|_| AppError::internal())?;
    tokio::fs::write(dir.join(&filename), bytes)
        .await
        .map_err(|_| AppError::internal())?;
    Ok(())
}

pub async fn read_pdf_buffer(state: &AppState, hash: &str) -> Result<Vec<u8>, AppError> {
    if !valid_hash(hash) {
        return Err(AppError::not_found(
            "File PDF gốc không còn trên máy chủ. Hãy tải lại PDF nếu muốn xem hình.",
        ));
    }
    let filename = pdf_filename(hash);
    if state.config.storage_driver == "mongo" {
        let database = crate::auth::service::db(state)?;
        let bucket = database.gridfs_bucket(
            GridFsBucketOptions::builder()
                .bucket_name("uploads".to_string())
                .build(),
        );
        let mut stream = bucket
            .open_download_stream_by_name(format!("papers/{filename}"))
            .await
            .map_err(|_| {
                AppError::not_found(
                    "File PDF gốc không còn trên máy chủ. Hãy tải lại PDF nếu muốn xem hình.",
                )
            })?;
        let mut data = Vec::new();
        stream
            .read_to_end(&mut data)
            .await
            .map_err(|_| AppError::internal())?;
        return Ok(data);
    }
    let path = std::path::Path::new(&state.config.upload_dir)
        .join("papers")
        .join(&filename);
    tokio::fs::read(&path).await.map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            AppError::not_found(
                "File PDF gốc không còn trên máy chủ. Hãy tải lại PDF nếu muốn xem hình.",
            )
        } else {
            AppError::internal()
        }
    })
}

pub async fn remove_pdf_file(state: &AppState, hash: &str) {
    if !valid_hash(hash) {
        return;
    }
    let filename = pdf_filename(hash);
    if state.config.storage_driver == "mongo" {
        if let Ok(database) = crate::auth::service::db(state) {
            let bucket = database.gridfs_bucket(
                GridFsBucketOptions::builder()
                    .bucket_name("uploads".to_string())
                    .build(),
            );
            let _ = bucket.delete_by_name(format!("papers/{filename}")).await;
        }
        return;
    }
    let path = std::path::Path::new(&state.config.upload_dir)
        .join("papers")
        .join(&filename);
    let _ = tokio::fs::remove_file(path).await;
}

pub async fn pdf_exists(state: &AppState, hash: &str) -> bool {
    if !valid_hash(hash) {
        return false;
    }
    let filename = pdf_filename(hash);
    if state.config.storage_driver == "mongo" {
        if let Ok(database) = crate::auth::service::db(state) {
            let bucket = database.gridfs_bucket(
                GridFsBucketOptions::builder()
                    .bucket_name("uploads".to_string())
                    .build(),
            );
            return bucket
                .open_download_stream_by_name(format!("papers/{filename}"))
                .await
                .is_ok();
        }
        return false;
    }
    let path = std::path::Path::new(&state.config.upload_dir)
        .join("papers")
        .join(&filename);
    tokio::fs::try_exists(path).await.unwrap_or(false)
}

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
    let lower = html.to_lowercase();
    let mut search_from = 0usize;
    while let Some(rel) = lower[search_from..].find("<meta") {
        let start = search_from + rel;
        let Some(end_rel) = lower[start..].find('>') else {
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
    while let Some(rel) = lower[search_from..].find("<link") {
        let start = search_from + rel;
        let Some(end_rel) = lower[start..].find('>') else {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn minimal_pdf(page_text: &str) -> Vec<u8> {
        let content = format!("BT /F1 12 Tf 50 750 Td ({page_text}) Tj ET");
        let mut objects: Vec<String> = Vec::new();
        objects.push("<< /Type /Catalog /Pages 2 0 R >>".to_string());
        objects.push("<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string());
        objects.push("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".to_string());
        objects.push(format!(
            "<< /Length {} >>\nstream\n{}\nendstream",
            content.len(),
            content
        ));
        objects.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string());
        let mut out = String::from("%PDF-1.4\n");
        let mut offsets: Vec<usize> = Vec::new();
        for (i, obj) in objects.iter().enumerate() {
            offsets.push(out.len());
            out.push_str(&format!("{} 0 obj\n{}\nendobj\n", i + 1, obj));
        }
        let xref_start = out.len();
        out.push_str(&format!("xref\n0 {}\n", objects.len() + 1));
        out.push_str("0000000000 65535 f \n");
        for offset in &offsets {
            out.push_str(&format!("{offset:010} 00000 n \n"));
        }
        out.push_str(&format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF",
            objects.len() + 1,
            xref_start
        ));
        out.into_bytes()
    }

    #[test]
    fn parses_minimal_pdf_text() {
        let long_text =
            "Hello metadata world this is a test page with enough text to pass checks. ".repeat(4);
        let bytes = minimal_pdf(&long_text);
        let parsed = parse_pdf_buffer(&bytes, "paper.pdf").expect("parse duoc PDF toi gian");
        assert!(
            parsed.text.contains("Hello metadata world"),
            "text: {}",
            parsed.text
        );
        assert_eq!(parsed.pages, 1);
    }

    #[test]
    fn rejects_non_pdf_and_scanned() {
        assert!(parse_pdf_buffer(b"not a pdf", "x.pdf").is_err());
        let scanned = parse_pdf_buffer(&minimal_pdf("hi"), "x.pdf");
        assert!(scanned.is_err());
    }
}
