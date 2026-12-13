//! Truy van cac nguon tim kiem (PubMed/Europe PMC/OpenAlex/Crossref).

use axum::http::StatusCode;

use crate::{app::AppState, error::AppError};

use super::doc::PaperMeta;

type SourceTask =
    std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<PaperMeta>, AppError>> + Send>>;
use super::finder::SearchFilters;
use super::http::fetch_json_api;
use super::metadata::{map_europepmc_result, map_openalex_work, url_encode_component};

fn to_plain_query(query: &str) -> String {
    query
        .replace(['"', '(', ')', '[', ']'], " ")
        .split_whitespace()
        .filter(|w| {
            let lower = w.to_lowercase();
            !["and", "or", "not"].contains(&lower.as_str())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

async fn search_pubmed(
    state: &AppState,
    query: &str,
    year_from: Option<i64>,
    year_to: Option<i64>,
) -> Result<Vec<PaperMeta>, AppError> {
    let mut url = format!(
        "{}/esearch.fcgi?db=pubmed&term={}&retmode=json&retmax=6&sort=relevance",
        state.config.pubmed_base_url.trim().trim_end_matches('/'),
        url_encode_component(&format!("({query}) AND \"free full text\"[sb]"))
    );
    if let Some(from) = year_from {
        url.push_str(&format!("&mindate={from}/01/01"));
    }
    if let Some(to) = year_to {
        url.push_str(&format!("&maxdate={to}/12/31"));
    }
    if year_from.is_some() || year_to.is_some() {
        url.push_str("&datetype=pdat");
    }
    let search = fetch_json_api(state, &url, 12000).await?;
    let ids: Vec<String> = search
        .pointer("/esearchresult/idlist")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let em_query = format!(
        "({}) AND SRC:MED",
        ids.iter()
            .map(|id| format!("EXT_ID:{id}"))
            .collect::<Vec<_>>()
            .join(" OR ")
    );
    search_europepmc(state, &em_query, ids.len(), None, None, false)
        .await
        .map(|items| {
            items
                .into_iter()
                .map(|mut item| {
                    item.source = "pubmed".to_string();
                    item
                })
                .collect()
        })
}

async fn search_europepmc(
    state: &AppState,
    query: &str,
    page_size: usize,
    year_from: Option<i64>,
    year_to: Option<i64>,
    oa_only: bool,
) -> Result<Vec<PaperMeta>, AppError> {
    let mut full_query = format!("({query})");
    if oa_only {
        full_query.push_str(" AND OPEN_ACCESS:Y");
    }
    if year_from.is_some() || year_to.is_some() {
        full_query.push_str(&format!(
            " AND PUB_YEAR:[{} TO {}]",
            year_from.unwrap_or(1900),
            year_to.unwrap_or(2100)
        ));
    }
    let url = format!(
        "{}/search?query={}&format=json&resultType=core&pageSize={}",
        state.config.europepmc_base_url.trim().trim_end_matches('/'),
        url_encode_component(&full_query),
        page_size
    );
    let data = fetch_json_api(state, &url, 12000).await?;
    Ok(data
        .pointer("/resultList/result")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().map(map_europepmc_result).collect())
        .unwrap_or_default())
}

async fn search_openalex(
    state: &AppState,
    query: &str,
    year_from: Option<i64>,
    year_to: Option<i64>,
) -> Result<Vec<PaperMeta>, AppError> {
    let mut filters: Vec<String> = vec!["open_access.is_oa:true".to_string()];
    if let Some(from) = year_from {
        filters.push(format!("from_publication_date:{from}-01-01"));
    }
    if let Some(to) = year_to {
        filters.push(format!("to_publication_date:{to}-12-31"));
    }
    let url = format!(
        "{}/works?search={}&per-page=6&sort=relevance_score:desc&filter={}&mailto={}",
        state.config.openalex_base_url.trim().trim_end_matches('/'),
        url_encode_component(query),
        url_encode_component(&filters.join(",")),
        url_encode_component(&state.config.contact_email)
    );
    let data = fetch_json_api(state, &url, 12000).await?;
    Ok(data
        .get("results")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().map(map_openalex_work).collect())
        .unwrap_or_default())
}

async fn search_crossref(
    state: &AppState,
    query: &str,
    year_from: Option<i64>,
    year_to: Option<i64>,
) -> Result<Vec<PaperMeta>, AppError> {
    if query.trim().len() < 8 {
        return Ok(Vec::new());
    }
    let mut filters: Vec<String> = vec!["type:journal-article".to_string()];
    if let Some(from) = year_from {
        filters.push(format!("from-pub-date:{from}-01-01"));
    }
    if let Some(to) = year_to {
        filters.push(format!("until-pub-date:{to}-12-31"));
    }
    let url = format!(
        "{}/works?query.bibliographic={}&rows=6&select=DOI,title,author,container-title,issued,published-print,published-online,volume,issue,page,type,abstract,is-referenced-by-count,URL&filter={}&mailto={}",
        state.config.crossref_base_url.trim().trim_end_matches('/'),
        url_encode_component(query),
        url_encode_component(&filters.join(",")),
        url_encode_component(&state.config.contact_email)
    );
    let data = fetch_json_api(state, &url, 12000).await?;
    Ok(data
        .pointer("/message/items")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .map(super::metadata::base_paper_from_crossref)
                .filter(|item| !item.title.trim().is_empty())
                .collect()
        })
        .unwrap_or_default())
}

pub(super) async fn collect_from_sources(
    state: &AppState,
    queries: &[String],
    filters: &SearchFilters,
) -> Result<(Vec<PaperMeta>, usize, usize), AppError> {
    let mut tasks: Vec<SourceTask> = Vec::new();
    for query in queries {
        let plain = to_plain_query(query);
        let s1 = state.clone();
        let q1 = query.clone();
        let (yf1, yt1) = (filters.year_from, filters.year_to);
        tasks.push(Box::pin(async move {
            match tokio::time::timeout(
                std::time::Duration::from_secs(30),
                search_pubmed(&s1, &q1, yf1, yt1),
            )
            .await
            {
                Ok(result) => result,
                Err(_) => Err(AppError::upstream("nguồn PubMed quá thời gian")),
            }
        }));
        let s2 = state.clone();
        let q2 = query.clone();
        let (yf2, yt2) = (filters.year_from, filters.year_to);
        tasks.push(Box::pin(async move {
            match tokio::time::timeout(
                std::time::Duration::from_secs(30),
                search_europepmc(&s2, &q2, 6, yf2, yt2, true),
            )
            .await
            {
                Ok(result) => result,
                Err(_) => Err(AppError::upstream("nguồn Europe PMC quá thời gian")),
            }
        }));
        let s3 = state.clone();
        let q3 = plain.clone();
        let (yf3, yt3) = (filters.year_from, filters.year_to);
        tasks.push(Box::pin(async move {
            match tokio::time::timeout(
                std::time::Duration::from_secs(30),
                search_openalex(&s3, &q3, yf3, yt3),
            )
            .await
            {
                Ok(result) => result,
                Err(_) => Err(AppError::upstream("nguồn OpenAlex quá thời gian")),
            }
        }));
        let s4 = state.clone();
        let q4 = plain.clone();
        let (yf4, yt4) = (filters.year_from, filters.year_to);
        tasks.push(Box::pin(async move {
            match tokio::time::timeout(
                std::time::Duration::from_secs(30),
                search_crossref(&s4, &q4, yf4, yt4),
            )
            .await
            {
                Ok(result) => result,
                Err(_) => Err(AppError::upstream("nguồn Crossref quá thời gian")),
            }
        }));
    }
    let total_calls = tasks.len();
    let settled = futures_util::future::join_all(tasks).await;
    let mut results: Vec<PaperMeta> = Vec::new();
    let mut failures = 0usize;
    for outcome in settled {
        match outcome {
            Ok(items) => results.extend(items),
            Err(_) => failures += 1,
        }
    }
    if results.is_empty() {
        return Err(AppError::coded(
            StatusCode::BAD_GATEWAY,
            "SEARCH_SOURCES_FAILED",
            "Không truy vấn được nguồn nghiên cứu nào. Thử lại sau hoặc đổi câu hỏi.",
        ));
    }
    Ok((results, failures, total_calls))
}
