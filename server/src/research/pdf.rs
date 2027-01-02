//! Trich text PDF theo trang + luu tru PDF goc cua nguoi dung (port services/research/pdf.js cu).

use axum::http::StatusCode;
use futures_util::{AsyncReadExt, AsyncWriteExt};
use mongodb::options::GridFsBucketOptions;
use sha2::{Digest, Sha256};

use crate::{app::AppState, error::AppError};

use super::doc::FigureHintDoc;
use super::http::normalize_text;
mod symbols;

pub const MAX_PDF_PAGES: usize = 150;
pub(super) const BROWSER_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/123.0.0.0 Safari/537.36";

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
            // PDF tables can lose every space between columns. Never use the
            // next whitespace boundary as the end of the figure identifier.
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            if digits.len() > 4 {
                continue;
            }
            let tail = &rest[digits.len()..];
            let panel = match tail.as_bytes() {
                [c, next, ..] if c.is_ascii_alphabetic() && !next.is_ascii_alphanumeric() => {
                    &tail[..1]
                }
                [c] if c.is_ascii_alphabetic() => tail,
                _ => "",
            };
            let prefix = if kind == "table" { "Table" } else { "Figure" };
            let label = format!("{prefix} {digits}{panel}");
            let caption = tail[panel.len()..].trim_start_matches(['.', ':', ' ']);
            let caption = if caption.is_empty() {
                label.clone()
            } else {
                format!("{label} {}", caption.chars().take(280).collect::<String>())
            };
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
                caption,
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

#[test]
fn table_columns_are_not_part_of_the_label() {
    let hints = extract_figure_hints(
        "Table12Characteristics.Age65.9BMI28.3\nFig. 3a: Exercise\nFigure 3b. Control",
    );
    assert_eq!(hints[0].label, "Table 12");
    assert_eq!(hints[1].label, "Figure 3a");
    assert_eq!(hints[2].label, "Figure 3b");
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
    let mut corrected = None;
    if let Ok(mut doc) = lopdf::Document::load_mem(bytes) {
        let pages = doc.get_pages().len();
        if pages > MAX_PDF_PAGES {
            return Err(AppError::bad_request(format!(
                "PDF quá dài (tối đa {MAX_PDF_PAGES} trang)"
            )));
        }
        corrected = symbols::extraction_copy(&mut doc);
    }
    let page_texts =
        pdf_extract::extract_text_from_mem_by_pages(corrected.as_deref().unwrap_or(bytes))
            .map_err(|e| {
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

pub use super::pdf_fetch::{fetch_first_readable_pdf, PdfCandidate};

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
