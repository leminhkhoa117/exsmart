use serde_json::Value;

use super::access::{best_evidence_level, evidence_level_from_types};
use super::doc::PaperMeta;
use super::http::{decode_entities, normalize_text, strip_html};
use super::metadata::normalize_doi;

fn as_string_array(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.to_string()))
            .collect(),
        Some(Value::String(s)) if !s.is_empty() => vec![s.clone()],
        _ => Vec::new(),
    }
}

fn authors_from_europepmc(author_string: &str) -> Vec<String> {
    if author_string.trim().is_empty() {
        return Vec::new();
    }
    normalize_text(author_string)
        .trim_end_matches('.')
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .take(30)
        .collect()
}

fn authors_from_crossref(authors: Option<&Value>) -> Vec<String> {
    let Some(arr) = authors.and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    arr.iter()
        .take(30)
        .filter_map(|a| {
            let given = a.get("given").and_then(|v| v.as_str()).unwrap_or("");
            let family = a
                .get("family")
                .and_then(|v| v.as_str())
                .or_else(|| a.get("name").and_then(|v| v.as_str()))
                .unwrap_or("");
            let full = normalize_text(&format!("{given} {family}"));
            if full.is_empty() {
                None
            } else {
                Some(full)
            }
        })
        .collect()
}

fn year_from_crossref(message: &Value) -> Option<i64> {
    for key in ["published-print", "issued", "published-online"] {
        if let Some(year) = message
            .get(key)
            .and_then(|v| v.get("date-parts"))
            .and_then(|v| v.as_array())
            .and_then(|arr| arr.first())
            .and_then(|first| first.as_array())
            .and_then(|parts| parts.first())
            .and_then(|y| y.as_i64())
        {
            return Some(year);
        }
    }
    None
}

pub(super) fn first_string(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(|x| match x {
            Value::String(s) => Some(s.clone()),
            Value::Array(arr) => arr.first().and_then(|x| x.as_str()).map(|s| s.to_string()),
            _ => None,
        })
        .unwrap_or_default()
}

pub fn map_europepmc_result(result: &Value) -> PaperMeta {
    let types = as_string_array(result.get("pubTypeList").and_then(|v| v.get("pubType")));
    let title = normalize_text(result.get("title").and_then(|v| v.as_str()).unwrap_or(""));
    let evidence_level = best_evidence_level(&types, &title, 5);
    let full_urls = result
        .get("fullTextUrlList")
        .and_then(|v| v.get("fullTextUrl"))
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let find_url = |want_pdf: bool| -> String {
        full_urls
            .iter()
            .find(|item| {
                let availability = item
                    .get("availability")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let style = item
                    .get("documentStyle")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                availability.to_lowercase().contains("open access")
                    && style.to_lowercase().contains("pdf") == want_pdf
            })
            .and_then(|item| item.get("url"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    };
    let doi = normalize_doi(result.get("doi").and_then(|v| v.as_str()).unwrap_or(""));
    PaperMeta {
        title,
        authors: authors_from_europepmc(
            result
                .get("authorString")
                .and_then(|v| v.as_str())
                .unwrap_or(""),
        ),
        year: result
            .get("pubYear")
            .and_then(|v| v.as_i64())
            .or_else(|| {
                result
                    .get("journalInfo")
                    .and_then(|j| j.get("yearOfPublication"))
                    .and_then(|v| v.as_i64())
            })
            .filter(|y| *y != 0),
        journal: normalize_text(&format!(
            "{} {}",
            result
                .get("journalInfo")
                .and_then(|j| j.get("journal"))
                .and_then(|j| j.get("title"))
                .and_then(|v| v.as_str())
                .unwrap_or(""),
            result
                .get("journalTitle")
                .and_then(|v| v.as_str())
                .unwrap_or(""),
        ))
        .trim()
        .to_string(),
        volume: result
            .get("journalInfo")
            .and_then(|j| j.get("volume"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        issue: result
            .get("journalInfo")
            .and_then(|j| j.get("issue"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        pages: normalize_text(
            result
                .get("pageInfo")
                .and_then(|v| v.as_str())
                .unwrap_or(""),
        ),
        doi: doi.clone(),
        pmid: result
            .get("pmid")
            .and_then(|v| v.as_str().map(|s| s.to_string()))
            .unwrap_or_default(),
        pmcid: result
            .get("pmcid")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        url: if doi.is_empty() {
            String::new()
        } else {
            format!("https://doi.org/{doi}")
        },
        full_text_url: find_url(false),
        pdf_url: find_url(true),
        abstract_text: strip_html(
            result
                .get("abstractText")
                .and_then(|v| v.as_str())
                .unwrap_or(""),
        ),
        publication_types: types,
        evidence_level,
        citation_count: result
            .get("citedByCount")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        is_open_access: result.get("isOpenAccess").and_then(|v| v.as_str()) == Some("Y"),
        oa_status: String::new(),
        license: String::new(),
        is_retracted: false,
        journal_h_index: None,
        journal_impact_2yr: None,
        source: "europepmc".to_string(),
        sample_size: None,
    }
}

pub fn base_paper_from_crossref(message: &Value) -> PaperMeta {
    let types = as_string_array(Some(&Value::String(
        message
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
    )))
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>();
    let title = normalize_text(&decode_entities(
        &first_string(message, "title").replace(['<', '>'], " "),
    ));
    let doi = normalize_doi(message.get("DOI").and_then(|v| v.as_str()).unwrap_or(""));
    PaperMeta {
        title: title.clone(),
        authors: authors_from_crossref(message.get("author")),
        year: year_from_crossref(message),
        journal: normalize_text(&decode_entities(&first_string(message, "container-title"))),
        volume: message
            .get("volume")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        issue: message
            .get("issue")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        pages: normalize_text(message.get("page").and_then(|v| v.as_str()).unwrap_or("")),
        doi: doi.clone(),
        pmid: String::new(),
        pmcid: String::new(),
        url: if doi.is_empty() {
            first_string(message, "URL")
        } else {
            format!("https://doi.org/{doi}")
        },
        full_text_url: String::new(),
        pdf_url: String::new(),
        abstract_text: normalize_text(&decode_entities(
            &message
                .get("abstract")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .replace(['<', '>'], " "),
        )),
        publication_types: types.clone(),
        evidence_level: {
            let mut combined = types.clone();
            combined.push(title);
            evidence_level_from_types(&combined)
        },
        citation_count: message
            .get("is-referenced-by-count")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        is_open_access: false,
        oa_status: String::new(),
        license: String::new(),
        is_retracted: false,
        journal_h_index: None,
        journal_impact_2yr: None,
        source: "crossref".to_string(),
        sample_size: None,
    }
}

pub fn reconstruct_abstract(index: Option<&Value>) -> String {
    let Some(obj) = index.and_then(|v| v.as_object()) else {
        return String::new();
    };
    let mut words: Vec<(i64, String)> = Vec::new();
    for (word, positions) in obj {
        if let Some(arr) = positions.as_array() {
            for pos in arr {
                if let Some(p) = pos.as_i64() {
                    words.push((p, word.clone()));
                }
            }
        }
    }
    words.sort_by_key(|(p, _)| *p);
    normalize_text(
        &words
            .iter()
            .map(|(_, w)| w.as_str())
            .collect::<Vec<_>>()
            .join(" "),
    )
}

pub fn map_openalex_work(work: &Value) -> PaperMeta {
    let types: Vec<String> = work
        .get("type")
        .and_then(|v| v.as_str())
        .map(|s| vec![s.to_string()])
        .unwrap_or_default();
    let title = normalize_text(
        work.get("title")
            .and_then(|v| v.as_str())
            .or_else(|| work.get("display_name").and_then(|v| v.as_str()))
            .unwrap_or(""),
    );
    let strip_url = |value: &Value, marker: &str| -> String {
        let raw = value.as_str().unwrap_or("");
        let cleaned = raw
            .replace("https://pubmed.ncbi.nlm.nih.gov/", "")
            .replace("https://www.ncbi.nlm.nih.gov/pmc/articles/", "");
        let _ = marker;
        cleaned.trim_end_matches('/').to_string()
    };
    PaperMeta {
        title: title.clone(),
        authors: work
            .get("authorships")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .take(30)
                    .filter_map(|a| {
                        a.get("author")
                            .and_then(|au| au.get("display_name"))
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string())
                    })
                    .collect()
            })
            .unwrap_or_default(),
        year: work
            .get("publication_year")
            .and_then(|v| v.as_i64())
            .filter(|y| *y != 0),
        journal: normalize_text(
            work.pointer("/primary_location/source/display_name")
                .and_then(|v| v.as_str())
                .unwrap_or(""),
        ),
        volume: work
            .pointer("/biblio/volume")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        issue: work
            .pointer("/biblio/issue")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        pages: work
            .pointer("/biblio/first_page")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        doi: normalize_doi(work.get("doi").and_then(|v| v.as_str()).unwrap_or("")),
        pmid: work
            .get("ids")
            .and_then(|ids| ids.get("pmid"))
            .map(|v| strip_url(v, "pubmed"))
            .unwrap_or_default(),
        pmcid: work
            .get("ids")
            .and_then(|ids| ids.get("pmcid"))
            .map(|v| strip_url(v, "pmc"))
            .unwrap_or_default(),
        url: work
            .get("doi")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .or_else(|| {
                work.get("id")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            })
            .unwrap_or_default(),
        full_text_url: work
            .pointer("/open_access/oa_url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        pdf_url: work
            .pointer("/best_oa_location/pdf_url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        abstract_text: reconstruct_abstract(work.get("abstract_inverted_index")),
        publication_types: types.clone(),
        evidence_level: best_evidence_level(&types, &title, 5),
        citation_count: work
            .get("cited_by_count")
            .and_then(|v| v.as_i64())
            .unwrap_or(0),
        is_open_access: work
            .pointer("/open_access/is_oa")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        oa_status: work
            .pointer("/open_access/oa_status")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        license: work
            .pointer("/best_oa_location/license")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        is_retracted: work
            .get("is_retracted")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        journal_h_index: work
            .pointer("/primary_location/source/h_index")
            .and_then(|v| v.as_i64())
            .map(|n| n as f64),
        journal_impact_2yr: work
            .pointer("/primary_location/source/summary_stats/2yr_mean_citedness")
            .and_then(|v| v.as_f64()),
        source: "openalex".to_string(),
        sample_size: None,
    }
}
