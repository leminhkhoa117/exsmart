//! Lam giau metadata tu Crossref + danh sach duong doc hop phap (tach tu metadata.rs).

use serde_json::Value;

use crate::{app::AppState, error::AppError};

use super::doc::PaperMeta;
use super::http::{fetch_json_api, normalize_text};
use super::metadata::{
    base_paper_from_crossref, candidates_from_openalex, candidates_from_unpaywall, crossref_by_doi,
    doi_from_filename, europe_pmc_search, extract_doi, normalize_doi, openalex_by_doi,
    semantic_scholar_candidates, unpaywall_by_doi, url_encode_component, SEARCH_TIMEOUT_MS,
};

fn normalize_for_match(value: &str) -> String {
    let mut out = String::new();
    let mut last_was_space = true;
    for c in value.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
            last_was_space = false;
        } else if !last_was_space {
            out.push(' ');
            last_was_space = true;
        }
    }
    out.trim()
        .to_string()
        .chars()
        .filter(|c| {
            // Bo dau tieng Viet bang cach giu nguyen ky tu khong phai ASCII bi loai o tren:
            // normalize_for_match chi dung de so khop token ASCII nen chap nhan mat dau.
            !c.is_alphabetic() || c.is_ascii_alphabetic()
        })
        .collect()
}

const TITLE_STOPWORDS: [&str; 13] = [
    "the", "and", "for", "with", "from", "into", "during", "after", "before", "between", "among",
    "using", "effect",
];

fn title_tokens(value: &str) -> Vec<String> {
    normalize_for_match(value)
        .split_whitespace()
        .filter(|t| t.len() >= 3 && !TITLE_STOPWORDS.contains(t))
        .map(|s| s.to_string())
        .collect()
}

fn title_similarity(a: &str, b: &str) -> f64 {
    let left: std::collections::HashSet<String> = title_tokens(a).into_iter().collect();
    let right: std::collections::HashSet<String> = title_tokens(b).into_iter().collect();
    if left.is_empty() || right.is_empty() {
        return 0.0;
    }
    let overlap = left.intersection(&right).count() as f64;
    (2.0 * overlap) / ((left.len() + right.len()) as f64)
}

fn clean_title_for_query(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' })
        .collect();
    cleaned
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(220)
        .collect()
}

async fn crossref_search_items(state: &AppState, query: &str, rows: usize) -> Vec<Value> {
    if query.len() < 8 {
        return Vec::new();
    }
    let url = format!(
        "{}/works?query.bibliographic={}&rows={}&select=DOI,title,author,container-title,issued,published-print,published-online,volume,issue,page,type&mailto={}",
        state.config.crossref_base_url.trim().trim_end_matches('/'),
        url_encode_component(query),
        rows,
        url_encode_component(&state.config.contact_email)
    );
    match fetch_json_api(state, &url, SEARCH_TIMEOUT_MS).await {
        Ok(data) => data
            .pointer("/message/items")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

fn title_looks_like_code(paper: &PaperMeta) -> bool {
    let title = clean_title_for_query(&paper.title);
    if title.is_empty() {
        return true;
    }
    let word_count = title
        .split_whitespace()
        .filter(|w| w.chars().filter(|c| c.is_ascii_alphabetic()).count() >= 3)
        .count();
    title.len() <= 40 && !title.chars().any(|c| c.is_lowercase()) || word_count < 4
}

fn extract_bibliographic_hints(text: &str) -> (String, String, Option<i64>, String, String) {
    // Tra ve (journal, volume, year, pageStart, pageEnd) rut gon tu trang dau PDF.
    let head: String = text.chars().take(40000).collect();
    let upper = head.to_uppercase();
    let mut volume = String::new();
    let mut year: Option<i64> = None;
    if let Some(pos) = upper.find("VOLUME") {
        let tail = &head[pos..];
        let nums: Vec<&str> = tail
            .split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty())
            .collect();
        if let Some(first) = nums.first() {
            volume = (*first).to_string();
        }
        if let Some(y) = nums
            .iter()
            .find(|s| s.len() == 4 && s.starts_with(['1', '2']))
        {
            year = y.parse::<i64>().ok();
        }
    }
    let mut page_start = String::new();
    let mut page_end = String::new();
    let bytes: Vec<char> = head.chars().collect();
    let mut i = 0usize;
    while i + 1 < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            let first: String = bytes[start..i].iter().collect();
            if (3..=5).contains(&first.len()) {
                let mut j = i;
                while j < bytes.len()
                    && (bytes[j].is_whitespace() || bytes[j] == '-' || bytes[j] == '–')
                {
                    j += 1;
                }
                let end_start = j;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
                if j > end_start {
                    let second: String = bytes[end_start..j].iter().collect();
                    if (3..=5).contains(&second.len()) {
                        page_start = first;
                        page_end = second;
                        break;
                    }
                }
            }
            continue;
        }
        i += 1;
    }
    let mut journal = String::new();
    if let Some(pos) = head.find("Journal of ") {
        let tail = &head[pos..];
        let mut words: Vec<String> = Vec::new();
        for word in tail.split_whitespace() {
            words.push(
                word.trim_matches(|c: char| !c.is_ascii_alphabetic())
                    .to_string(),
            );
            if words.len() >= 8 {
                break;
            }
            if [
                "Research",
                "Medicine",
                "Science",
                "Sciences",
                "Review",
                "Reviews",
                "Nutrition",
                "Physiology",
            ]
            .contains(&word.trim_matches(|c: char| !c.is_ascii_alphabetic()))
            {
                break;
            }
        }
        journal = normalize_text(&words.join(" "));
    }
    (journal, volume, year, page_start, page_end)
}

/// Lam giau metadata tu Crossref bang DOI hoac tim theo thu muc (rut gon tu ban cu).
pub async fn enrich_paper_metadata(
    state: &AppState,
    paper: &PaperMeta,
    text: &str,
    filename: &str,
    keep_title: bool,
) -> PaperMeta {
    let head_text: String = text.chars().take(8000).collect();
    let doi = if !normalize_doi(&paper.doi).is_empty() {
        normalize_doi(&paper.doi)
    } else {
        let from_file = doi_from_filename(filename);
        if !from_file.is_empty() {
            from_file
        } else {
            extract_doi(&head_text)
        }
    };
    let (hint_journal, _hint_volume, hint_year, page_start, page_end) =
        extract_bibliographic_hints(text);
    let mut cross: Option<Value> = if !doi.is_empty() {
        crossref_by_doi(state, &doi).await.ok().flatten()
    } else {
        None
    };
    if cross.is_none() {
        let title = clean_title_for_query(&paper.title);
        let journal = normalize_text(if hint_journal.is_empty() {
            &paper.journal
        } else {
            &hint_journal
        });
        let year = hint_year
            .or(paper.year)
            .map(|y| y.to_string())
            .unwrap_or_default();
        let pages = [page_start.as_str(), page_end.as_str()]
            .iter()
            .filter(|s| !s.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        let mut queries: Vec<String> = vec![
            [journal.as_str(), year.as_str(), pages.as_str()]
                .iter()
                .filter(|s| !s.is_empty())
                .cloned()
                .collect::<Vec<_>>()
                .join(" "),
            [
                journal.as_str(),
                year.as_str(),
                pages.as_str(),
                title
                    .split_whitespace()
                    .take(10)
                    .collect::<Vec<_>>()
                    .join(" ")
                    .as_str(),
            ]
            .iter()
            .filter(|s| !s.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join(" "),
            [title.as_str(), journal.as_str(), year.as_str()]
                .iter()
                .filter(|s| !s.is_empty())
                .cloned()
                .collect::<Vec<_>>()
                .join(" "),
        ];
        if title_looks_like_code(paper) {
            queries.sort_by_key(|q| if q.contains(&journal) { 0 } else { 1 });
        }
        queries.retain(|q| q.trim().len() >= 8);
        queries.dedup();
        for query in queries {
            let items = crossref_search_items(state, query.trim(), 5).await;
            let mut best: Option<(f64, Value)> = None;
            for item in items {
                let candidate = base_paper_from_crossref(&item);
                if candidate.title.trim().len() < 8 {
                    continue;
                }
                let similarity = title_similarity(&paper.title, &candidate.title);
                let mut score = similarity;
                if !hint_journal.is_empty()
                    && candidate
                        .journal
                        .to_lowercase()
                        .contains(&hint_journal.to_lowercase())
                {
                    score += 0.15;
                }
                if let (Some(hint_y), Some(cand_y)) = (hint_year, candidate.year) {
                    if hint_y == cand_y {
                        score += 0.1;
                    }
                }
                if score > 0.45 && best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
                    best = Some((score, item));
                }
            }
            if let Some((_, item)) = best {
                cross = Some(item);
                break;
            }
        }
    }
    let mut out = paper.clone();
    out.doi = if !doi.is_empty() {
        doi
    } else {
        paper.doi.clone()
    };
    let Some(crossv) = cross else {
        return out;
    };
    let meta = base_paper_from_crossref(&crossv);
    let title_is_code = paper.title.trim().is_empty()
        || ["chưa có tiêu đề", "không rõ", "unknown"]
            .iter()
            .any(|m| paper.title.trim().to_lowercase().contains(m))
        || title_looks_like_code(paper);
    if (!keep_title || title_is_code) && !meta.title.trim().is_empty() {
        out.title = meta.title.clone();
    }
    if !meta.authors.is_empty() {
        out.authors = meta.authors.clone();
    }
    if out.year.is_none() {
        out.year = meta.year;
    }
    if out.journal.trim().is_empty() {
        out.journal = meta.journal.clone();
    }
    if out.volume.trim().is_empty() {
        out.volume = meta.volume.clone();
    }
    if out.issue.trim().is_empty() {
        out.issue = meta.issue.clone();
    }
    if out.pages.trim().is_empty() {
        out.pages = meta.pages.clone();
    }
    if out.doi.trim().is_empty() {
        out.doi = meta.doi.clone();
    }
    if out.url.trim().is_empty() {
        out.url = meta.url.clone();
    }
    if out.publication_types.is_empty() {
        out.publication_types = meta.publication_types.clone();
    }
    out
}

/// Thong tin cac duong doc hop phap cho mot DOI (khong tai PDF, khong Sci-Hub).
pub async fn legal_fulltext_candidates(
    state: &AppState,
    doi_input: &str,
) -> Result<Value, AppError> {
    let doi = normalize_doi(doi_input.trim());
    if doi.is_empty() {
        return Err(AppError::bad_request("DOI không hợp lệ"));
    }
    let em = europe_pmc_search(state, &format!("DOI:\"{doi}\""), 1)
        .await
        .ok()
        .flatten();
    let openalex = openalex_by_doi(state, &doi).await.ok().flatten();
    let oa = unpaywall_by_doi(state, &doi).await.ok().flatten();
    let mut candidates: Vec<Value> = Vec::new();
    let is_oa = em
        .as_ref()
        .and_then(|e| e.get("isOpenAccess"))
        .and_then(|v| v.as_str())
        == Some("Y")
        || openalex
            .as_ref()
            .and_then(|o| o.pointer("/open_access/is_oa"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        || oa
            .as_ref()
            .and_then(|o| o.get("is_oa"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
    if let Some(emv) = &em {
        let pmcid = emv.get("pmcid").and_then(|v| v.as_str()).unwrap_or("");
        if !pmcid.is_empty() && emv.get("isOpenAccess").and_then(|v| v.as_str()) == Some("Y") {
            candidates.push(serde_json::json!({
                "source": "europepmc",
                "kind": "pmc_xml",
                "url": format!("{}/{}/fullTextXML", state.config.europepmc_base_url.trim().trim_end_matches('/'), pmcid),
                "label": "Toàn văn PMC",
            }));
            candidates.push(serde_json::json!({
                "source": "europepmc",
                "kind": "pmc",
                "url": format!("https://www.ncbi.nlm.nih.gov/pmc/articles/{pmcid}/"),
                "label": "Trang PMC",
            }));
        }
    }
    let mut has_pdf = false;
    if let Some(work) = &openalex {
        for c in candidates_from_openalex(work) {
            if c.kind == "pdf" {
                has_pdf = true;
            }
            candidates.push(serde_json::json!({
                "source": c.source,
                "kind": c.kind,
                "url": c.url,
                "label": if c.kind == "pdf" { "PDF từ OpenAlex" } else { "Trang toàn văn OpenAlex" },
            }));
        }
    }
    if let Some(oav) = &oa {
        for c in candidates_from_unpaywall(oav) {
            if c.kind == "pdf" {
                has_pdf = true;
            }
            candidates.push(serde_json::json!({
                "source": c.source,
                "kind": c.kind,
                "url": c.url,
                "label": if c.kind == "pdf" { "PDF từ Unpaywall" } else { "Trang toàn văn Unpaywall" },
            }));
        }
    }
    if !has_pdf {
        for c in semantic_scholar_candidates(state, &doi).await {
            candidates.push(serde_json::json!({
                "source": c.source,
                "kind": c.kind,
                "url": c.url,
                "label": "PDF từ Semantic Scholar",
            }));
        }
    }
    candidates.push(serde_json::json!({
        "source": "publisher",
        "kind": "landing",
        "url": format!("https://doi.org/{doi}"),
        "label": "Trang nhà xuất bản (dùng quyền truy cập của bạn)",
    }));
    let mut seen: Vec<String> = Vec::new();
    let mut deduped: Vec<Value> = Vec::new();
    for c in candidates {
        let url = c
            .get("url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if url.is_empty() || seen.contains(&url) {
            continue;
        }
        seen.push(url);
        deduped.push(c);
    }
    deduped.truncate(12);
    let license = oa
        .as_ref()
        .and_then(|o| o.pointer("/best_oa_location/license"))
        .and_then(|v| v.as_str())
        .or_else(|| {
            openalex
                .as_ref()
                .and_then(|o| o.pointer("/best_oa_location/license"))
                .and_then(|v| v.as_str())
        })
        .unwrap_or("")
        .to_string();
    let oa_status = oa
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
    Ok(serde_json::json!({
        "doi": doi,
        "isOa": is_oa,
        "oaStatus": oa_status,
        "license": license,
        "candidates": deduped,
        "checkedAt": chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
    }))
}
