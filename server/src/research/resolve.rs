//! Resolve bai bao theo DOI/PMID/PMCID/URL (tach tu metadata.rs).

use axum::http::StatusCode;

use crate::{app::AppState, error::AppError};

use super::access::fulltext_required_error;
use super::doc::PaperMeta;
use super::http::{self, fetch_bytes, html_to_text};
use super::mapping::first_string;
use super::metadata::{
    base_paper_from_crossref, candidates_from_openalex, candidates_from_unpaywall, crossref_by_doi,
    dedupe_candidates, europe_pmc_search, fetch_pmc_fulltext, map_europepmc_result,
    map_openalex_work, normalize_doi, openalex_by_doi, parse_identifier, pick_open_access_url,
    semantic_scholar_candidates, unpaywall_by_doi, Identifier, OaCandidate,
};
use super::pdf::{fetch_first_readable_pdf, parse_pdf_async};
use super::text::looks_like_binary_garbage;

#[derive(Debug, Clone)]
pub struct ResolvedWork {
    pub paper: PaperMeta,
    pub text: String,
    pub based_on: String,
    pub source_kind: String,
    pub source_url: String,
}

pub async fn resolve_work_by_doi(
    state: &AppState,
    doi_input: &str,
) -> Result<ResolvedWork, AppError> {
    let doi = normalize_doi(doi_input.trim());
    if doi.len() < 4 || !doi.starts_with("10.") {
        return Err(AppError::bad_request("DOI không hợp lệ"));
    }
    let em = europe_pmc_search(state, &format!("DOI:\"{doi}\""), 1)
        .await
        .ok()
        .flatten();
    let openalex = openalex_by_doi(state, &doi).await.ok().flatten();
    let cross = if em.is_none() {
        crossref_by_doi(state, &doi).await.ok().flatten()
    } else {
        None
    };
    if em.is_none() && cross.is_none() && openalex.is_none() {
        return Err(AppError::coded(
            StatusCode::NOT_FOUND,
            "PAPER_NOT_FOUND",
            "Không tìm thấy bài báo với DOI này",
        ));
    }
    let oa = unpaywall_by_doi(state, &doi).await.ok().flatten();
    let mut paper: PaperMeta = if let Some(emv) = &em {
        map_europepmc_result(emv)
    } else if let Some(crossv) = &cross {
        base_paper_from_crossref(crossv)
    } else {
        let mut mapped = map_openalex_work(openalex.as_ref().unwrap());
        mapped.url = format!("https://doi.org/{doi}");
        mapped
    };
    paper.doi = doi.clone();
    if paper.title.trim().is_empty() {
        paper.title = cross
            .as_ref()
            .map(|c| first_string(c, "title"))
            .or_else(|| {
                openalex
                    .as_ref()
                    .and_then(|o| o.get("title"))
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            })
            .unwrap_or_default();
        if paper.title.trim().is_empty() {
            paper.title = doi.clone();
        }
    }
    if paper.url.trim().is_empty() {
        paper.url = format!("https://doi.org/{doi}");
    }
    let oa_is = oa
        .as_ref()
        .and_then(|o| o.get("is_oa"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let openalex_is = openalex
        .as_ref()
        .and_then(|o| o.pointer("/open_access/is_oa"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    paper.is_open_access = paper.is_open_access || oa_is || openalex_is;
    if paper.oa_status.trim().is_empty() {
        paper.oa_status = oa
            .as_ref()
            .and_then(|o| o.get("oa_status"))
            .and_then(|v| v.as_str())
            .or_else(|| {
                openalex
                    .as_ref()
                    .and_then(|o| o.pointer("/open_access/oa_status"))
                    .and_then(|v| v.as_str())
            })
            .unwrap_or("")
            .to_string();
    }
    paper.is_retracted = paper.is_retracted
        || openalex
            .as_ref()
            .and_then(|o| o.get("is_retracted"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
    paper.source = if em.is_some() {
        "europepmc".to_string()
    } else {
        "openalex".to_string()
    };
    if let Some(oav) = &openalex {
        if let Some(h) = oav
            .pointer("/primary_location/source/h_index")
            .and_then(|v| v.as_i64())
        {
            paper.journal_h_index = Some(h as f64);
        }
        if let Some(impact) = oav
            .pointer("/primary_location/source/summary_stats/2yr_mean_citedness")
            .and_then(|v| v.as_f64())
        {
            paper.journal_impact_2yr = Some(impact);
        }
    }
    let (oa_full, oa_pdf) = pick_open_access_url(em.as_ref(), oa.as_ref());
    if paper.full_text_url.trim().is_empty() {
        paper.full_text_url = if !oa_full.is_empty() {
            oa_full.clone()
        } else {
            openalex
                .as_ref()
                .and_then(|o| o.pointer("/best_oa_location/landing_page_url"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
    }
    if paper.pdf_url.trim().is_empty() {
        paper.pdf_url = if !oa_pdf.is_empty() {
            oa_pdf.clone()
        } else {
            openalex
                .as_ref()
                .and_then(|o| o.pointer("/best_oa_location/pdf_url"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
    }

    let mut text = String::new();
    let mut source_kind = "abstract".to_string();
    if !paper.pmcid.trim().is_empty() && paper.is_open_access {
        if let Ok(Some(full)) = fetch_pmc_fulltext(state, &paper.pmcid).await {
            text = full;
            source_kind = "open_access_fulltext".to_string();
        }
    }
    if text.is_empty() && !paper.full_text_url.trim().is_empty() {
        if let Ok(page) = fetch_bytes(
            state,
            &paper.full_text_url,
            6 * 1024 * 1024,
            "text/html,application/xhtml+xml",
            15000,
            None,
        )
        .await
        {
            // Landing có thể trả thẳng PDF (MDPI/Unpaywall hay gặp): khi đó
            // phải bóc text bằng pdf parser, tuyệt đối không lossy-decode
            // bytes PDF thành "toàn văn" — facts sẽ trích từ rác nhị phân.
            let looks_pdf = page.bytes[..page.bytes.len().min(1024)]
                .windows(5)
                .any(|w| w == b"%PDF-");
            let extracted = if looks_pdf {
                match parse_pdf_async(&page.bytes, "").await {
                    Ok(parsed) if parsed.text.chars().count() > 800 => parsed.text,
                    _ => String::new(),
                }
            } else {
                html_to_text(&String::from_utf8_lossy(&page.bytes))
            };
            let enough = if looks_pdf {
                extracted.chars().count() > 800
            } else {
                extracted.chars().count() >= 5000
            };
            if enough && !looks_like_binary_garbage(&extracted) {
                text = extracted;
                source_kind = "open_access_fulltext".to_string();
            }
        }
    }
    let max_pdf = (state.config.pdf_max_mb.min(30) * 1024 * 1024) as usize;
    if text.is_empty() && !paper.pdf_url.trim().is_empty() {
        if let Ok(pdf) = fetch_bytes(
            state,
            &paper.pdf_url,
            max_pdf,
            "application/pdf",
            15000,
            None,
        )
        .await
        {
            if let Ok(parsed) = parse_pdf_async(&pdf.bytes, "").await {
                if parsed.text.chars().count() > 800 {
                    text = parsed.text;
                    source_kind = "open_access_fulltext".to_string();
                }
            }
        }
    }
    if text.is_empty() {
        let mut base_candidates: Vec<OaCandidate> = Vec::new();
        if !paper.pdf_url.trim().is_empty() {
            base_candidates.push(OaCandidate {
                source: "paper".to_string(),
                url: paper.pdf_url.clone(),
                kind: "pdf".to_string(),
            });
        }
        if !paper.full_text_url.trim().is_empty() && paper.full_text_url != paper.pdf_url {
            base_candidates.push(OaCandidate {
                source: "paper".to_string(),
                url: paper.full_text_url.clone(),
                kind: "landing".to_string(),
            });
        }
        if let Some(oav) = &openalex {
            base_candidates.extend(candidates_from_openalex(oav));
        }
        if let Some(oav) = &oa {
            base_candidates.extend(candidates_from_unpaywall(oav));
        }
        let mut deduped = dedupe_candidates(base_candidates);
        if !deduped.iter().any(|c| c.kind == "pdf") {
            let s2 = semantic_scholar_candidates(state, &doi).await;
            let mut merged: Vec<OaCandidate> = deduped
                .iter()
                .map(|c| OaCandidate {
                    source: c.source.clone(),
                    url: c.url.clone(),
                    kind: c.kind.clone(),
                })
                .collect();
            merged.extend(s2);
            deduped = dedupe_candidates(merged);
        }
        if !deduped.is_empty() {
            let outcome = fetch_first_readable_pdf(state, &deduped, max_pdf).await;
            if outcome.ok {
                text = outcome.text;
                source_kind = "open_access_fulltext".to_string();
                if paper.pdf_url.trim().is_empty() {
                    paper.pdf_url = outcome.url.clone();
                }
            }
        }
    }
    if looks_like_binary_garbage(&text) {
        text.clear();
    }
    if text.chars().count() < 500 {
        return Err(fulltext_required_error(
            &paper.title,
            &paper.doi,
            &paper.url,
            &paper.oa_status,
            if !paper.full_text_url.is_empty() {
                &paper.full_text_url
            } else {
                &paper.pdf_url
            },
        ));
    }
    Ok(ResolvedWork {
        source_url: if !paper.url.is_empty() {
            paper.url.clone()
        } else if !paper.full_text_url.is_empty() {
            paper.full_text_url.clone()
        } else {
            paper.pdf_url.clone()
        },
        paper,
        text,
        based_on: "fulltext".to_string(),
        source_kind,
    })
}

pub async fn resolve_work_by_pmid(state: &AppState, pmid: &str) -> Result<ResolvedWork, AppError> {
    let em = europe_pmc_search(state, &format!("EXT_ID:{pmid} AND SRC:MED"), 1).await?;
    let Some(emv) = em else {
        return Err(AppError::coded(
            StatusCode::NOT_FOUND,
            "PAPER_NOT_FOUND",
            "Không tìm thấy bài báo với PMID này",
        ));
    };
    if let Some(doi) = emv
        .get("doi")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    {
        return resolve_work_by_doi(state, doi).await;
    }
    let mut paper = map_europepmc_result(&emv);
    paper.source = "pubmed".to_string();
    paper.url = format!("https://pubmed.ncbi.nlm.nih.gov/{pmid}/");
    let mut text = String::new();
    if !paper.pmcid.trim().is_empty() && paper.is_open_access {
        text = fetch_pmc_fulltext(state, &paper.pmcid)
            .await
            .ok()
            .flatten()
            .unwrap_or_default();
    }
    if text.chars().count() < 500 {
        return Err(fulltext_required_error(
            &paper.title,
            &paper.doi,
            &paper.url,
            &paper.oa_status,
            &paper.url,
        ));
    }
    Ok(ResolvedWork {
        source_url: paper.url.clone(),
        paper,
        text,
        based_on: "fulltext".to_string(),
        source_kind: "open_access_fulltext".to_string(),
    })
}

pub async fn resolve_work_by_pmcid(
    state: &AppState,
    pmcid: &str,
) -> Result<ResolvedWork, AppError> {
    let em = europe_pmc_search(state, &format!("PMCID:{pmcid}"), 1).await?;
    let Some(emv) = em else {
        return Err(AppError::coded(
            StatusCode::NOT_FOUND,
            "PAPER_NOT_FOUND",
            "Không tìm thấy bài báo với PMCID này",
        ));
    };
    if let Some(doi) = emv
        .get("doi")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    {
        return resolve_work_by_doi(state, doi).await;
    }
    let mut paper = map_europepmc_result(&emv);
    paper.source = "europepmc".to_string();
    paper.url = format!("https://www.ncbi.nlm.nih.gov/pmc/articles/{pmcid}/");
    let text = fetch_pmc_fulltext(state, pmcid).await.ok().flatten();
    let Some(text) = text else {
        return Err(fulltext_required_error(
            &paper.title,
            &paper.doi,
            &paper.url,
            &paper.oa_status,
            &paper.url,
        ));
    };
    Ok(ResolvedWork {
        source_url: paper.url.clone(),
        paper,
        text,
        based_on: "fulltext".to_string(),
        source_kind: "open_access_fulltext".to_string(),
    })
}

/// Link thuong: tai trang va trich noi dung chinh (SSRF + gioi han dung luong o tang http).
pub async fn resolve_work_by_url(state: &AppState, url: &str) -> Result<ResolvedWork, AppError> {
    match parse_identifier(url) {
        Identifier::Doi(doi) => return resolve_work_by_doi(state, &doi).await,
        Identifier::Pmid(pmid) => return resolve_work_by_pmid(state, &pmid).await,
        Identifier::Pmcid(pmcid) => return resolve_work_by_pmcid(state, &pmcid).await,
        _ => {}
    }
    let page = fetch_bytes(
        state,
        url,
        6 * 1024 * 1024,
        "text/html,application/xhtml+xml,application/pdf;q=0.9",
        15000,
        None,
    )
    .await?;
    let is_pdf = page.content_type.to_lowercase().contains("application/pdf")
        || page.bytes.windows(5).take(1024).any(|w| w == b"%PDF-");
    if is_pdf {
        let parsed = parse_pdf_async(&page.bytes, "").await?;
        if parsed.text.chars().count() < 500 {
            let title = if parsed.title.is_empty() {
                "Bài báo từ PDF".to_string()
            } else {
                parsed.title.clone()
            };
            return Err(fulltext_required_error(
                &title,
                "",
                &page.final_url,
                "",
                &page.final_url,
            ));
        }
        return Ok(ResolvedWork {
            paper: PaperMeta {
                title: if parsed.title.is_empty() {
                    "Bài báo từ PDF".to_string()
                } else {
                    parsed.title
                },
                url: page.final_url.clone(),
                source: "manual".to_string(),
                ..Default::default()
            },
            text: parsed.text,
            based_on: "fulltext".to_string(),
            source_kind: "user_pdf".to_string(),
            source_url: page.final_url,
        });
    }
    let html = String::from_utf8_lossy(&page.bytes).to_string();
    let text = html_to_text(&html);
    if text.chars().count() < 5000 {
        let title = http::extract_html_title(&html);
        let title = if title.is_empty() {
            page.final_url.clone()
        } else {
            title
        };
        return Err(fulltext_required_error(
            &title,
            "",
            &page.final_url,
            "",
            &page.final_url,
        ));
    }
    Ok(ResolvedWork {
        paper: PaperMeta {
            title: {
                let t = http::extract_html_title(&html);
                if t.is_empty() {
                    page.final_url.clone()
                } else {
                    t
                }
            },
            url: page.final_url.clone(),
            source: "manual".to_string(),
            ..Default::default()
        },
        text,
        based_on: "fulltext".to_string(),
        source_kind: "web_fulltext".to_string(),
        source_url: page.final_url,
    })
}
