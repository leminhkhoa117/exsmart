//! Ung vien OA tu OpenAlex/Unpaywall/Semantic Scholar (tach tu metadata.rs).

use serde_json::Value;

use crate::app::AppState;

use super::http::fetch_json_api;
use super::metadata::{normalize_doi, url_encode_component};
use super::pdf_fetch::PdfCandidate;

#[derive(Debug, Clone)]
pub struct OaCandidate {
    pub source: String,
    pub url: String,
    pub kind: String,
}

fn clean_candidate_url(value: &str) -> String {
    value.trim().replace("&amp;", "&")
}

fn add_candidate(
    out: &mut Vec<OaCandidate>,
    seen: &mut Vec<String>,
    url: &str,
    source: &str,
    kind: &str,
) {
    let clean = clean_candidate_url(url);
    if clean.is_empty()
        || seen.contains(&clean)
        || !(clean.to_lowercase().starts_with("http://")
            || clean.to_lowercase().starts_with("https://"))
    {
        return;
    }
    seen.push(clean.clone());
    out.push(OaCandidate {
        source: if source.is_empty() {
            "openalex".to_string()
        } else {
            source.to_string()
        },
        url: clean,
        kind: kind.to_string(),
    });
}

pub fn candidates_from_openalex(work: &Value) -> Vec<OaCandidate> {
    let mut out: Vec<OaCandidate> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let source_name = |loc: &Value| -> String {
        loc.pointer("/source/display_name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    };
    if let Some(best) = work.get("best_oa_location") {
        add_candidate(
            &mut out,
            &mut seen,
            best.get("pdf_url").and_then(|v| v.as_str()).unwrap_or(""),
            &source_name(best),
            "pdf",
        );
    }
    if let Some(locations) = work.get("locations").and_then(|v| v.as_array()) {
        for loc in locations {
            add_candidate(
                &mut out,
                &mut seen,
                loc.get("pdf_url").and_then(|v| v.as_str()).unwrap_or(""),
                &source_name(loc),
                "pdf",
            );
        }
    }
    if let Some(best) = work.get("best_oa_location") {
        add_candidate(
            &mut out,
            &mut seen,
            best.get("landing_page_url")
                .and_then(|v| v.as_str())
                .unwrap_or(""),
            &source_name(best),
            "landing",
        );
    }
    if let Some(locations) = work.get("locations").and_then(|v| v.as_array()) {
        for loc in locations {
            if loc.get("is_oa").and_then(|v| v.as_bool()).unwrap_or(false) {
                add_candidate(
                    &mut out,
                    &mut seen,
                    loc.get("landing_page_url")
                        .and_then(|v| v.as_str())
                        .unwrap_or(""),
                    &source_name(loc),
                    "landing",
                );
            }
        }
    }
    out
}

pub fn candidates_from_unpaywall(data: &Value) -> Vec<OaCandidate> {
    let mut out: Vec<OaCandidate> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let src = |loc: &Value| -> String {
        loc.get("host_type")
            .and_then(|v| v.as_str())
            .or_else(|| loc.get("version").and_then(|v| v.as_str()))
            .unwrap_or("")
            .to_string()
    };
    if let Some(best) = data.get("best_oa_location") {
        add_candidate(
            &mut out,
            &mut seen,
            best.get("url_for_pdf")
                .and_then(|v| v.as_str())
                .unwrap_or(""),
            &src(best),
            "pdf",
        );
        add_candidate(
            &mut out,
            &mut seen,
            best.get("url").and_then(|v| v.as_str()).unwrap_or(""),
            &src(best),
            "landing",
        );
    }
    if let Some(locations) = data.get("oa_locations").and_then(|v| v.as_array()) {
        for loc in locations {
            add_candidate(
                &mut out,
                &mut seen,
                loc.get("url_for_pdf")
                    .and_then(|v| v.as_str())
                    .unwrap_or(""),
                &src(loc),
                "pdf",
            );
            add_candidate(
                &mut out,
                &mut seen,
                loc.get("url").and_then(|v| v.as_str()).unwrap_or(""),
                &src(loc),
                "landing",
            );
        }
    }
    out
}

pub async fn semantic_scholar_candidates(state: &AppState, doi: &str) -> Vec<OaCandidate> {
    let normalized = normalize_doi(doi);
    if normalized.is_empty() {
        return Vec::new();
    }
    let url = format!(
        "{}/paper/DOI:{}?fields=openAccessPdf",
        state
            .config
            .semanticscholar_base_url
            .trim()
            .trim_end_matches('/'),
        url_encode_component(&normalized)
    );
    match fetch_json_api(state, &url, 15000).await {
        Ok(data) => {
            let pdf_url = data
                .pointer("/openAccessPdf/url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let mut out: Vec<OaCandidate> = Vec::new();
            let mut seen: Vec<String> = Vec::new();
            add_candidate(&mut out, &mut seen, pdf_url, "semantic_scholar", "pdf");
            out
        }
        Err(_) => Vec::new(),
    }
}

pub fn dedupe_candidates(candidates: Vec<OaCandidate>) -> Vec<PdfCandidate> {
    let mut seen: Vec<String> = Vec::new();
    let mut out: Vec<PdfCandidate> = Vec::new();
    for c in candidates {
        let url = clean_candidate_url(&c.url);
        if url.is_empty()
            || seen.contains(&url)
            || !(url.to_lowercase().starts_with("http://")
                || url.to_lowercase().starts_with("https://"))
        {
            continue;
        }
        seen.push(url.clone());
        let kind = if ["landing", "pmc", "pmc_xml"].contains(&c.kind.as_str()) {
            c.kind.clone()
        } else {
            "pdf".to_string()
        };
        out.push(PdfCandidate {
            source: if c.source.is_empty() {
                "source".to_string()
            } else {
                c.source.clone()
            },
            url,
            kind,
        });
    }
    out.sort_by_key(|c| if c.kind == "landing" { 1 } else { 0 });
    out
}
