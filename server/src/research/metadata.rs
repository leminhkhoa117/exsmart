//! Metadata bai bao tu cac nguon mo (port services/research/metadata.js + openalex.js + crossref.js cu).

use serde_json::Value;

use crate::{app::AppState, error::AppError};

use super::http::{self, fetch_bytes, xml_to_text};
use super::text::find_ascii_ci;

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
    let bytes = value.as_bytes();
    let mut search_from = 0usize;
    while let Some(start) = find_ascii_ci(bytes, b"10.", search_from) {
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
        url_encode_component(&normalized),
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

pub use super::oa_candidates::{
    candidates_from_openalex, candidates_from_unpaywall, dedupe_candidates,
    semantic_scholar_candidates, OaCandidate,
};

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
