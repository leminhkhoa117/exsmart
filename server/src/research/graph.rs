//! Citation graph tu OpenAlex (port graph.js cu).

use serde_json::{json, Value};

use crate::{app::AppState, error::AppError};

use super::http::fetch_json_api;
use super::metadata::{map_openalex_work, normalize_doi, url_encode_component};

const SELECT: &str = "id,doi,title,display_name,publication_year,type,cited_by_count,authorships,primary_location,open_access,best_oa_location,ids";
const TIMEOUT_MS: u64 = 15000;

fn short_id(value: &str) -> String {
    value.rsplit('/').next().unwrap_or(value).to_string()
}

fn works_base(state: &AppState) -> String {
    state
        .config
        .openalex_base_url
        .trim()
        .trim_end_matches('/')
        .to_string()
}

fn mailto_param(state: &AppState) -> String {
    format!(
        "mailto={}",
        url_encode_component(&state.config.contact_email)
    )
}

async fn resolve_openalex_id(state: &AppState, doi_or_id: &str) -> Result<String, AppError> {
    let value = doi_or_id.trim();
    if value.len() >= 2
        && value.to_lowercase().starts_with('w')
        && value[1..].chars().all(|c| c.is_ascii_digit())
    {
        return Ok(value.to_uppercase());
    }
    let doi = normalize_doi(value);
    if doi.is_empty() {
        return Ok(String::new());
    }
    let url = format!(
        "{}/doi:{}?select=id&{}",
        works_base(state),
        url_encode_component(&doi),
        mailto_param(state)
    );
    let data = fetch_json_api(state, &url, TIMEOUT_MS).await?;
    Ok(data
        .get("id")
        .and_then(|v| v.as_str())
        .map(short_id)
        .unwrap_or_default())
}

pub fn map_graph_work(work: &Value) -> Value {
    let mapped = map_openalex_work(work);
    let authors: Vec<String> = mapped.authors.iter().take(3).cloned().collect();
    json!({
        "title": mapped.title,
        "authors": authors,
        "year": mapped.year,
        "journal": mapped.journal,
        "doi": mapped.doi,
        "pmid": mapped.pmid,
        "url": if !mapped.url.is_empty() { mapped.url.clone() } else if mapped.doi.is_empty() { String::new() } else { format!("https://doi.org/{}", mapped.doi) },
        "citationCount": mapped.citation_count,
        "isOpenAccess": mapped.is_open_access,
        "oaStatus": mapped.oa_status,
        "isRetracted": mapped.is_retracted,
        "evidenceLevel": mapped.evidence_level,
    })
}

async fn get_works_by_ids(
    state: &AppState,
    ids: &[String],
    limit: usize,
) -> Result<Vec<Value>, AppError> {
    let mut clean: Vec<String> = Vec::new();
    for id in ids {
        let short = short_id(id);
        if short.len() >= 2
            && short.to_lowercase().starts_with('w')
            && short[1..].chars().all(|c| c.is_ascii_digit())
            && !clean.contains(&short)
        {
            clean.push(short);
        }
        if clean.len() >= limit {
            break;
        }
    }
    if clean.is_empty() {
        return Ok(Vec::new());
    }
    let mut by_id: std::collections::HashMap<String, Value> = std::collections::HashMap::new();
    for chunk in clean.chunks(50) {
        let url = format!(
            "{}?filter=openalex_id:{}&select={}&per-page={}&{}",
            works_base(state),
            url_encode_component(&chunk.join("|")),
            SELECT,
            chunk.len(),
            mailto_param(state)
        );
        let data = fetch_json_api(state, &url, TIMEOUT_MS).await?;
        if let Some(results) = data.get("results").and_then(|v| v.as_array()) {
            for work in results {
                if let Some(id) = work.get("id").and_then(|v| v.as_str()) {
                    by_id.insert(short_id(id), work.clone());
                }
            }
        }
    }
    Ok(clean
        .iter()
        .filter_map(|id| by_id.get(id))
        .map(map_graph_work)
        .collect())
}

pub async fn get_graph(
    state: &AppState,
    doi_or_id: &str,
    kind: &str,
    limit: usize,
) -> Result<Value, AppError> {
    let openalex_id = resolve_openalex_id(state, doi_or_id).await?;
    if openalex_id.is_empty() {
        return Ok(json!({
            "kind": kind,
            "doi": doi_or_id,
            "items": [],
            "error": "Không tìm thấy bài trên OpenAlex",
        }));
    }
    if kind == "citations" {
        let url = format!(
            "{}?filter=cites:{}&select={}&per-page={}&sort=cited_by_count:desc&{}",
            works_base(state),
            openalex_id,
            SELECT,
            limit.min(50),
            mailto_param(state)
        );
        let data = fetch_json_api(state, &url, TIMEOUT_MS).await?;
        let items: Vec<Value> = data
            .get("results")
            .and_then(|v| v.as_array())
            .map(|arr| arr.iter().map(map_graph_work).collect())
            .unwrap_or_default();
        return Ok(json!({ "kind": kind, "doi": doi_or_id, "items": items }));
    }
    let field = if kind == "related" {
        "related_works"
    } else {
        "referenced_works"
    };
    let url = format!(
        "{}/{}?select={}&{}",
        works_base(state),
        openalex_id,
        field,
        mailto_param(state)
    );
    let data = fetch_json_api(state, &url, TIMEOUT_MS).await?;
    let ids: Vec<String> = data
        .get(field)
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    let items = get_works_by_ids(state, &ids, limit).await?;
    Ok(json!({ "kind": kind, "doi": doi_or_id, "items": items }))
}
