//! Xuat tom tat: markdown/PDF/dich/trich dan/PDF goc (tach tu summaries.rs).

use std::collections::HashMap;

use axum::{
    body::Bytes,
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
};

use crate::{app::AppState, auth::extract::AuthUser, error::AppError};

use super::export::{format_citation, slugify, summary_pdf_bytes, summary_to_markdown};
use super::pdf::read_pdf_buffer;
use super::reader::get_summary_for_user;

fn attachment_header(filename: &str) -> HeaderValue {
    HeaderValue::from_str(&format!("attachment; filename=\"{filename}\""))
        .unwrap_or(HeaderValue::from_static("attachment"))
}

pub async fn export_markdown_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let (summary, paper) = get_summary_for_user(&state, auth.user_id, &id).await?;
    let markdown = summary_to_markdown(&summary, paper.as_ref());
    let title = paper
        .as_ref()
        .map(|p| p.title.as_str())
        .unwrap_or("tom-tat");
    let slug = slugify(title, "summary");
    Ok((
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/markdown; charset=utf-8"),
            ),
            (
                header::CONTENT_DISPOSITION,
                attachment_header(&format!("pt-brain-{slug}.md")),
            ),
        ],
        markdown,
    ))
}

pub async fn export_pdf_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let (summary, paper) = get_summary_for_user(&state, auth.user_id, &id).await?;
    let pdf = summary_pdf_bytes(&summary, paper.as_ref())?;
    let title = paper
        .as_ref()
        .map(|p| p.title.as_str())
        .unwrap_or("tom-tat");
    let slug = slugify(title, "summary");
    Ok((
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/pdf"),
            ),
            (
                header::CONTENT_DISPOSITION,
                attachment_header(&format!("pt-brain-{slug}.pdf")),
            ),
        ],
        Bytes::from(pdf),
    ))
}

pub async fn export_translation_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let (summary, paper) = get_summary_for_user(&state, auth.user_id, &id).await?;
    if summary.translation.text.trim().is_empty() {
        return Err(AppError::coded(
            StatusCode::NOT_FOUND,
            "TRANSLATION_NOT_FOUND",
            "Bài này chưa có bản dịch tiếng Việt.",
        ));
    }
    let title = {
        let from_content = summary
            .content
            .pointer("/metadata/title")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if !from_content.trim().is_empty() {
            from_content.to_string()
        } else {
            paper
                .as_ref()
                .map(|p| p.title.clone())
                .unwrap_or_else(|| "Bản dịch bài nghiên cứu".to_string())
        }
    };
    let mut header_lines: Vec<String> = vec![
        title.clone(),
        "Bản dịch tiếng Việt — dịch tự động từ bài gốc".to_string(),
    ];
    if summary.translation.truncated {
        header_lines.push(
            "Lưu ý: chỉ dịch phần đầu của bài (giới hạn 40.000 ký tự); phần còn lại xem bản gốc."
                .to_string(),
        );
    }
    header_lines.push(String::new());
    let slug_title = paper
        .as_ref()
        .map(|p| p.title.clone())
        .filter(|t| !t.trim().is_empty())
        .unwrap_or(title);
    let slug = slugify(&slug_title, "ban-dich");
    let body = format!(
        "{}
{}
",
        header_lines.join(
            "
"
        ),
        summary.translation.text
    );
    Ok((
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/plain; charset=utf-8"),
            ),
            (
                header::CONTENT_DISPOSITION,
                attachment_header(&format!("pt-brain-{slug}-vi.txt")),
            ),
        ],
        body,
    ))
}

pub async fn citation_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let style = query
        .get("format")
        .cloned()
        .unwrap_or_else(|| "bibtex".to_string())
        .to_lowercase();
    if !["bibtex", "ris", "apa"].contains(&style.as_str()) {
        return Err(AppError::bad_request(
            "Định dạng trích dẫn không hợp lệ (bibtex, ris, apa)",
        ));
    }
    let (_summary, paper) = get_summary_for_user(&state, auth.user_id, &id).await?;
    let Some(paper) = paper else {
        return Err(AppError::not_found(
            "Không tìm thấy bài báo của bản tóm tắt này",
        ));
    };
    let text = format_citation(&paper, &style);
    let slug = slugify(&paper.title, "citation");
    let ext = match style.as_str() {
        "bibtex" => "bib",
        "ris" => "ris",
        _ => "txt",
    };
    Ok((
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/plain; charset=utf-8"),
            ),
            (
                header::CONTENT_DISPOSITION,
                attachment_header(&format!("pt-brain-{slug}.{ext}")),
            ),
        ],
        text,
    ))
}

fn parse_range_header(value: &str, total: usize) -> Option<(usize, usize)> {
    let spec = value.strip_prefix("bytes=")?;
    let (start_s, end_s) = spec.split_once('-')?;
    if start_s.is_empty() {
        let suffix: usize = end_s.trim().parse().ok()?;
        if suffix == 0 || total == 0 {
            return None;
        }
        let start = total.saturating_sub(suffix);
        return Some((start, total - 1));
    }
    let start: usize = start_s.trim().parse().ok()?;
    if start >= total {
        return None;
    }
    if end_s.trim().is_empty() {
        return Some((start, total - 1));
    }
    let end: usize = end_s.trim().parse().ok()?;
    if end < start {
        return None;
    }
    Some((start, end.min(total - 1)))
}

pub async fn source_pdf_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let (summary, _paper) = get_summary_for_user(&state, auth.user_id, &id).await?;
    if summary.source_kind != "user_pdf" || summary.pdf_hash.trim().is_empty() {
        return Err(AppError::coded(
            StatusCode::NOT_FOUND,
            "PDF_NOT_AVAILABLE",
            "Bài này không có PDF gốc được lưu. Hãy mở link bài báo để xem hình.",
        ));
    }
    let bytes = read_pdf_buffer(&state, &summary.pdf_hash).await?;
    let total = bytes.len();
    let range_value = headers
        .get(header::RANGE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    if let Some((start, end)) = parse_range_header(&range_value, total) {
        let slice = bytes[start..=end].to_vec();
        return Ok((
            StatusCode::PARTIAL_CONTENT,
            [
                (
                    header::CONTENT_TYPE,
                    HeaderValue::from_static("application/pdf"),
                ),
                (
                    header::CONTENT_DISPOSITION,
                    HeaderValue::from_static("inline; filename=\"paper.pdf\""),
                ),
                (
                    header::CACHE_CONTROL,
                    HeaderValue::from_static("private, max-age=3600"),
                ),
                (header::ACCEPT_RANGES, HeaderValue::from_static("bytes")),
                (
                    header::CONTENT_RANGE,
                    HeaderValue::from_str(&format!("bytes {start}-{end}/{total}"))
                        .unwrap_or(HeaderValue::from_static("bytes */0")),
                ),
            ],
            Bytes::from(slice),
        )
            .into_response());
    }
    Ok((
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/pdf"),
            ),
            (
                header::CONTENT_DISPOSITION,
                HeaderValue::from_static("inline; filename=\"paper.pdf\""),
            ),
            (
                header::CACHE_CONTROL,
                HeaderValue::from_static("private, max-age=3600"),
            ),
            (header::ACCEPT_RANGES, HeaderValue::from_static("bytes")),
        ],
        Bytes::from(bytes),
    )
        .into_response())
}
