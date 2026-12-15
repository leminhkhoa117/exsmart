//! Resolve input tao tom tat tu PDF/DOI/URL/text (tach tu reader.rs).

use crate::{app::AppState, error::AppError};

use super::access::fulltext_required_error;
use super::doc::{PaperDoc, PaperMeta, SummaryDoc};
use super::http::normalize_text;
use super::metadata::{enrich_paper_metadata, resolve_work_by_doi, resolve_work_by_url};
use super::pdf::extract_figure_hints;
use super::reader::MANUAL_FULLTEXT_MIN_CHARS;
use super::reader::{CreateInput, ResolvedInput};

fn infer_title_from_text(text: &str) -> String {
    let normalized = normalize_text(text);
    let first = normalized
        .lines()
        .map(|line| line.trim_start_matches('#').trim().to_string())
        .find(|line| line.chars().count() > 10);
    first
        .unwrap_or_else(|| "Văn bản nghiên cứu".to_string())
        .chars()
        .take(240)
        .collect()
}

pub(super) async fn resolve_input(
    state: &AppState,
    input: CreateInput,
) -> Result<ResolvedInput, AppError> {
    match input {
        CreateInput::Pdf {
            title,
            parsed,
            bytes,
        } => {
            let paper = PaperMeta {
                title: title.clone().unwrap_or_else(|| parsed.title.clone()),
                doi: parsed.doi_from_filename.clone(),
                evidence_level: 5,
                source: "manual".to_string(),
                ..Default::default()
            };
            let enriched =
                enrich_paper_metadata(state, &paper, &parsed.text, "", title.is_some()).await;
            Ok(ResolvedInput {
                paper: enriched.clone(),
                text: parsed.text.clone(),
                based_on: "fulltext".to_string(),
                source_kind: "user_pdf".to_string(),
                source_url: enriched.url.clone(),
                pdf_hash: parsed.hash.clone(),
                pdf_pages: parsed.pages,
                figure_hints: parsed.figure_hints.clone(),
                input_type: "pdf".to_string(),
                pdf_bytes: Some(bytes),
            })
        }
        CreateInput::Doi { doi, title } => {
            let work = resolve_work_by_doi(state, &doi).await?;
            let mut resolved: ResolvedInput = work.into();
            if let Some(t) = title {
                if !t.trim().is_empty() {
                    resolved.paper.title = t;
                }
            }
            resolved.input_type = "doi".to_string();
            Ok(resolved)
        }
        CreateInput::Url { url, title } => {
            let work = resolve_work_by_url(state, &url).await?;
            let mut resolved: ResolvedInput = work.into();
            if let Some(t) = title {
                if !t.trim().is_empty() {
                    resolved.paper.title = t;
                }
            }
            resolved.input_type = "url".to_string();
            Ok(resolved)
        }
        CreateInput::Text { text, title } => {
            let normalized = normalize_text(&text);
            if normalized.chars().count() < MANUAL_FULLTEXT_MIN_CHARS {
                let paper_title = title
                    .clone()
                    .unwrap_or_else(|| infer_title_from_text(&normalized));
                return Err(fulltext_required_error(&paper_title, "", "", "", ""));
            }
            let paper = PaperMeta {
                title: title
                    .clone()
                    .unwrap_or_else(|| infer_title_from_text(&normalized)),
                evidence_level: 5,
                source: "manual".to_string(),
                ..Default::default()
            };
            let enriched =
                enrich_paper_metadata(state, &paper, &normalized, "", title.is_some()).await;
            Ok(ResolvedInput {
                paper: enriched,
                text: normalized,
                based_on: "fulltext".to_string(),
                source_kind: "user_text".to_string(),
                source_url: String::new(),
                pdf_hash: String::new(),
                pdf_pages: 0,
                figure_hints: Vec::new(),
                input_type: "text".to_string(),
                pdf_bytes: None,
            })
        }
    }
}

/// Nguồn toàn văn cho lượt chạy lại: khi bản đã lưu trống hoặc là PDF thô,
/// resolve lại từ DOI/URL của bài thay vì chạy lại trên rác/thiếu nguồn.
pub(super) async fn resolve_retry_source(
    state: &AppState,
    current: &SummaryDoc,
    paper_doc: &PaperDoc,
) -> Result<ResolvedInput, AppError> {
    let input = if !paper_doc.doi.trim().is_empty() {
        CreateInput::Doi {
            doi: paper_doc.doi.clone(),
            title: None,
        }
    } else {
        CreateInput::Url {
            url: current.source_url.clone(),
            title: None,
        }
    };
    resolve_input(state, input).await
}

pub(super) fn facts_have_results(facts: &Option<serde_json::Value>) -> bool {
    facts
        .as_ref()
        .and_then(|f| f.get("results"))
        .and_then(|r| r.as_array())
        .is_some_and(|a| !a.is_empty())
}

pub(super) fn resolved_from_stored(summary: &SummaryDoc, paper: &PaperDoc) -> ResolvedInput {
    ResolvedInput {
        paper: paper.to_meta(),
        text: summary.source_text.clone(),
        based_on: summary.based_on.clone(),
        source_kind: summary.source_kind.clone(),
        source_url: summary.source_url.clone(),
        pdf_hash: summary.pdf_hash.clone(),
        pdf_pages: summary.pdf_pages,
        figure_hints: if summary.figure_hints.is_empty() {
            extract_figure_hints(&summary.source_text)
        } else {
            summary.figure_hints.clone()
        },
        input_type: summary.input_type.clone(),
        pdf_bytes: None,
    }
}
