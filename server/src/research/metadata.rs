//! Metadata bai bao tu cac nguon mo (port services/research/metadata.js + openalex.js + crossref.js cu).

use serde_json::Value;

use crate::{app::AppState, error::AppError};

use super::http::{self, fetch_bytes, xml_to_text};
use super::pdf::PdfCandidate;

pub fn url_encode_component(value: &str) -> String {
    let mut out = String::new();
    for b in value.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Chuan hoa DOI: bo URL/tien to "doi:", bo dau cau cuoi, bo version bioRxiv/medRxiv.
pub fn normalize_doi(value: &str) -> String {
    let mut cleaned = value.trim().to_string();
    let lower = cleaned.to_lowercase();
    for prefix in [
        "https://doi.org/",
        "http://doi.org/",
        "https://dx.doi.org/",
        "http://dx.doi.org/",
    ] {
        if lower.starts_with(prefix) {
            cleaned = cleaned[prefix.len()..].to_string();
            break;
        }
    }
    if cleaned.len() >= 4 && cleaned[..4].eq_ignore_ascii_case("doi:") {
        cleaned = cleaned[4..].trim_start().to_string();
    }
    let cleaned = cleaned
        .trim_end_matches(['.', ',', ';', ')', ']'])
        .to_string();
    if cleaned.len() >= 4
        && (cleaned.starts_with("10.1101/") || cleaned.to_lowercase().starts_with("10.64898/"))
    {
        // Bo hau to version v1, v2... o cuoi DOI bioRxiv/medRxiv.
        let bytes: Vec<char> = cleaned.chars().collect();
        let mut i = bytes.len();
        while i > 0 && bytes[i - 1].is_ascii_digit() {
            i -= 1;
        }
        if i > 0 && (bytes[i - 1] == 'v' || bytes[i - 1] == 'V') && bytes.len() - (i - 1) >= 2 {
            let cut = cleaned
                .char_indices()
                .nth(i - 1)
                .map(|(pos, _)| pos)
                .unwrap_or(cleaned.len());
            return cleaned[..cut].to_string();
        }
        return cleaned;
    }
    cleaned
}

fn is_doi_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_' | ';' | '(' | ')' | '/' | ':')
}

/// Tim DOI dau tien trong van ban hoac ten file.
pub fn extract_doi(value: &str) -> String {
    let lower = value.to_lowercase();
    let mut search_from = 0usize;
    while let Some(rel) = lower[search_from..].find("10.") {
        let start = search_from + rel;
        let after: String = value[start + 3..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if (4..=9).contains(&after.len()) {
            let slash_pos = start + 3 + after.len();
            if value[slash_pos..].starts_with('/') {
                let mut end = slash_pos + 1;
                for (idx, ch) in value[slash_pos + 1..].char_indices() {
                    if is_doi_char(ch) {
                        end = slash_pos + 1 + idx + ch.len_utf8();
                    } else {
                        break;
                    }
                }
                if end > slash_pos + 1 {
                    return normalize_doi(&value[start..end]);
                }
            }
        }
        search_from = start + 3;
    }
    String::new()
}

/// DOI co the nam trong ten file kieu "10.1519-JSC.0b013e3181e3482f.pdf".
pub fn doi_from_filename(filename: &str) -> String {
    let direct = extract_doi(filename);
    if !direct.is_empty() {
        return direct;
    }
    let without_ext = filename.strip_suffix(".pdf").unwrap_or(filename);
    let cleaned: String = without_ext
        .chars()
        .map(|c| {
            if c == '_' || c == '+' || c == '-' {
                '/'
            } else {
                c
            }
        })
        .collect();
    extract_doi(&cleaned)
}

pub fn format_doi_for_display(value: &str) -> String {
    let doi = normalize_doi(value);
    // 10.xxxx/abc123.def -> giu chu hoa ma publisher nhu ban cu.
    let Some(slash) = doi.find('/') else {
        return doi;
    };
    let (prefix, rest) = doi.split_at(slash + 1);
    let Some(dot) = rest.find('.') else {
        return doi;
    };
    let (code, tail) = rest.split_at(dot);
    if code.len() >= 2
        && code.len() <= 8
        && code.chars().all(|c| c.is_ascii_alphabetic())
        && !tail.is_empty()
    {
        format!("{}{}{}", prefix, code.to_uppercase(), tail)
    } else {
        doi
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Identifier {
    Doi(String),
    Pmcid(String),
    Pmid(String),
    Url(String),
    Unknown(String),
}

pub fn parse_identifier(raw: &str) -> Identifier {
    let value = raw.trim();
    let doi = extract_doi(value);
    if !doi.is_empty() {
        // extract_doi co the bat trong URL PMC/PubMed khong co DOI that; chi nhan khi co "10." o dau chuoi hoac sau doi.org/
        let lower = value.to_lowercase();
        if lower.starts_with("10.") || lower.contains("doi.org/") {
            return Identifier::Doi(doi);
        }
    }
    let upper = value.to_uppercase();
    if upper.starts_with("PMC") && upper[3..].chars().all(|c| c.is_ascii_digit()) && upper.len() > 3
    {
        return Identifier::Pmcid(upper);
    }
    if let Some(pos) = lower_find(&value.to_lowercase(), "/pmc") {
        let tail = &value[pos + 4..];
        let digits: String = tail.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            return Identifier::Pmcid(format!("PMC{digits}"));
        }
    }
    let lower = value.to_lowercase();
    if let Some(pos) = lower.find("pubmed") {
        let tail = &value[pos + 6..];
        let digits: String = tail
            .trim_start_matches(|c: char| !c.is_ascii_digit())
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if (4..=9).contains(&digits.len()) {
            return Identifier::Pmid(digits);
        }
    }
    for marker in ["term=", "id="] {
        if let Some(pos) = lower.find(marker) {
            let digits: String = value[pos + marker.len()..]
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            if digits.len() >= 4 && digits.len() <= 9 && value[..pos].contains('?') {
                return Identifier::Pmid(digits);
            }
        }
    }
    if value.chars().all(|c| c.is_ascii_digit()) && (4..=9).contains(&value.len()) {
        return Identifier::Pmid(value.to_string());
    }
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return Identifier::Url(value.to_string());
    }
    Identifier::Unknown(value.to_string())
}

fn lower_find(haystack: &str, needle: &str) -> Option<usize> {
    haystack.find(needle)
}

pub(super) const SEARCH_TIMEOUT_MS: u64 = 12000;

pub(super) async fn europe_pmc_search(
    state: &AppState,
    query: &str,
    page_size: usize,
) -> Result<Option<Value>, AppError> {
    let url = format!(
        "{}/search?query={}&format=json&resultType=core&pageSize={}",
        state.config.europepmc_base_url.trim().trim_end_matches('/'),
        url_encode_component(query),
        page_size
    );
    let data = http::fetch_json_api(state, &url, SEARCH_TIMEOUT_MS).await?;
    Ok(data
        .get("resultList")
        .and_then(|r| r.get("result"))
        .and_then(|r| r.as_array())
        .and_then(|arr| arr.first())
        .cloned())
}

pub(super) async fn crossref_by_doi(
    state: &AppState,
    doi: &str,
) -> Result<Option<Value>, AppError> {
    let url = format!(
        "{}/{}",
        state.config.crossref_base_url.trim().trim_end_matches('/'),
        url_encode_component(doi)
    );
    let data = http::fetch_json_api(state, &url, SEARCH_TIMEOUT_MS).await?;
    Ok(data.get("message").cloned())
}

pub(super) async fn unpaywall_by_doi(
    state: &AppState,
    doi: &str,
) -> Result<Option<Value>, AppError> {
    let url = format!(
        "{}/{}?email={}",
        state.config.unpaywall_base_url.trim().trim_end_matches('/'),
        url_encode_component(doi),
        url_encode_component(&state.config.contact_email)
    );
    Ok(Some(
        http::fetch_json_api(state, &url, SEARCH_TIMEOUT_MS).await?,
    ))
}

const OPENALEX_SELECT: &str = "id,doi,title,display_name,publication_year,type,cited_by_count,authorships,abstract_inverted_index,ids,is_retracted,open_access,primary_location,best_oa_location,locations";

pub(super) async fn openalex_by_doi(
    state: &AppState,
    doi: &str,
) -> Result<Option<Value>, AppError> {
    let normalized = normalize_doi(doi);
    let url = format!(
        "{}/doi:{}?select={}&mailto={}",
        state.config.openalex_base_url.trim().trim_end_matches('/'),
        normalized,
        OPENALEX_SELECT,
        url_encode_component(&state.config.contact_email)
    );
    Ok(Some(
        http::fetch_json_api(state, &url, SEARCH_TIMEOUT_MS).await?,
    ))
}

pub(super) async fn fetch_pmc_fulltext(
    state: &AppState,
    pmcid: &str,
) -> Result<Option<String>, AppError> {
    let url = format!(
        "{}/{}/fullTextXML",
        state.config.europepmc_base_url.trim().trim_end_matches('/'),
        pmcid
    );
    let fetched = fetch_bytes(
        state,
        &url,
        8 * 1024 * 1024,
        "application/xml,text/xml",
        15000,
        None,
    )
    .await?;
    let text = xml_to_text(&String::from_utf8_lossy(&fetched.bytes));
    Ok(if text.chars().count() > 500 {
        Some(text)
    } else {
        None
    })
}

pub use super::mapping::{
    base_paper_from_crossref, map_europepmc_result, map_openalex_work, reconstruct_abstract,
};

pub(super) fn pick_open_access_url(em: Option<&Value>, oa: Option<&Value>) -> (String, String) {
    let mut full = String::new();
    let mut pdf = String::new();
    if let Some(emv) = em {
        let urls = emv
            .get("fullTextUrlList")
            .and_then(|v| v.get("fullTextUrl"))
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        for item in &urls {
            let availability = item
                .get("availability")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if !availability.to_lowercase().contains("open access") {
                continue;
            }
            let style = item
                .get("documentStyle")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let url = item.get("url").and_then(|v| v.as_str()).unwrap_or("");
            if url.is_empty() {
                continue;
            }
            if style.to_lowercase().contains("pdf") {
                if pdf.is_empty() {
                    pdf = url.to_string();
                }
            } else if full.is_empty() {
                full = url.to_string();
            }
        }
    }
    if let Some(oav) = oa {
        if full.is_empty() {
            full = oav
                .pointer("/best_oa_location/url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
        }
        if pdf.is_empty() {
            pdf = oav
                .pointer("/best_oa_location/url_for_pdf")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
        }
    }
    (full, pdf)
}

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
    match http::fetch_json_api(state, &url, 15000).await {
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

pub use super::resolve::{
    resolve_work_by_doi, resolve_work_by_pmcid, resolve_work_by_pmid, resolve_work_by_url,
    ResolvedWork,
};

pub use super::enrich::{enrich_paper_metadata, legal_fulltext_candidates};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doi_helpers() {
        assert_eq!(
            normalize_doi("https://doi.org/10.1000/ABC.1."),
            "10.1000/ABC.1"
        );
        assert_eq!(
            normalize_doi("doi: 10.1101/2020.01.01.123456v3"),
            "10.1101/2020.01.01.123456"
        );
        assert_eq!(
            extract_doi("Xem 10.1519/JSC.0b013e3181e3482f today"),
            "10.1519/JSC.0b013e3181e3482f"
        );
        assert_eq!(
            doi_from_filename("10.1519-JSC.0b013e3181e3482f.pdf"),
            "10.1519/JSC.0b013e3181e3482f"
        );
        assert_eq!(
            format_doi_for_display("10.1519/jsc.0b013e3181e3482f"),
            "10.1519/JSC.0b013e3181e3482f"
        );
    }

    #[test]
    fn identifier_parsing() {
        assert!(matches!(
            parse_identifier("10.1000/xyz.1"),
            Identifier::Doi(_)
        ));
        assert!(matches!(parse_identifier("PMC12345"), Identifier::Pmcid(_)));
        assert!(matches!(
            parse_identifier("https://pubmed.ncbi.nlm.nih.gov/12345678/"),
            Identifier::Pmid(_)
        ));
        assert!(matches!(parse_identifier("12345678"), Identifier::Pmid(_)));
        assert!(matches!(
            parse_identifier("https://example.org/paper"),
            Identifier::Url(_)
        ));
    }
}
