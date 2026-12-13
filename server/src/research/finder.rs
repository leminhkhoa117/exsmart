//! Tim kiem nghien cuu da nguon + xep hang + probe toan van (port finder.js cu, rut gon).

use std::collections::HashSet;

use serde::Deserialize;
use serde_json::{json, Value};

use crate::{
    ai::{
        client::{chat_completion, ChatOptions, Usage},
        jsonx, quota,
    },
    app::AppState,
    contract::ErrorDetail,
    error::AppError,
};

use super::access::{assess_full_text, is_verified_open_access, RESEARCH_ACCESS_POLICY};
use super::doc::PaperMeta;
use super::finder_oa::enrich_fulltext_availability;
use super::finder_sources::collect_from_sources;
use super::http::{fetch_bytes, html_to_text, normalize_text};
use super::metadata::{candidates_from_openalex, candidates_from_unpaywall, reconstruct_abstract};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchConcept {
    pub label: String,
    pub terms: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchFilters {
    #[serde(rename = "yearFrom", default)]
    pub year_from: Option<i64>,
    #[serde(rename = "yearTo", default)]
    pub year_to: Option<i64>,
    #[serde(rename = "openAccessOnly", default)]
    pub open_access_only: Option<bool>,
    #[serde(rename = "fullTextOnly", default)]
    pub full_text_only: Option<bool>,
    #[serde(rename = "maxLevel", default)]
    pub max_level: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchRequest {
    pub question: String,
    #[serde(default)]
    pub queries: Option<Vec<String>>,
    #[serde(default)]
    pub concepts: Option<Vec<ResearchConcept>>,
    #[serde(default)]
    pub filters: Option<SearchFilters>,
}

#[derive(Debug, Clone)]
pub struct ValidatedSearch {
    pub question: String,
    pub queries: Vec<String>,
    pub concepts: Vec<ResearchConcept>,
    pub filters: SearchFilters,
}

pub fn validate_search(input: SearchRequest) -> Result<ValidatedSearch, AppError> {
    let mut details: Vec<ErrorDetail> = Vec::new();
    let mut push = |path: &str, message: String| {
        details.push(ErrorDetail {
            path: path.to_string(),
            message,
        });
    };
    let question = input.question.trim().to_string();
    if question.chars().count() < 5 {
        push("question", "Câu hỏi quá ngắn".to_string());
    } else if question.chars().count() > 1000 {
        push("question", "Câu hỏi quá dài".to_string());
    }
    let queries_in = input.queries.clone().unwrap_or_default();
    if queries_in.len() > 4 {
        push("queries", "Tối đa 4 truy vấn".to_string());
    }
    let mut queries: Vec<String> = Vec::new();
    for (i, q) in queries_in.iter().enumerate() {
        let q = q.trim().to_string();
        if q.chars().count() < 3 || q.chars().count() > 220 {
            push(
                &format!("queries[{i}]"),
                "Truy vấn phải từ 3 đến 220 ký tự".to_string(),
            );
        } else {
            queries.push(q);
        }
    }
    let concepts_in = input.concepts.clone().unwrap_or_default();
    if concepts_in.len() > 6 {
        push("concepts", "Tối đa 6 khái niệm".to_string());
    }
    for (i, concept) in concepts_in.iter().enumerate() {
        if concept.label.trim().chars().count() < 2 || concept.label.trim().chars().count() > 80 {
            push(
                &format!("concepts[{i}].label"),
                "Tên khái niệm phải từ 2 đến 80 ký tự".to_string(),
            );
        }
        if concept.terms.is_empty() || concept.terms.len() > 10 {
            push(
                &format!("concepts[{i}].terms"),
                "Khái niệm cần 1-10 thuật ngữ".to_string(),
            );
        }
        for (j, term) in concept.terms.iter().enumerate() {
            if term.trim().chars().count() < 2 || term.trim().chars().count() > 120 {
                push(
                    &format!("concepts[{i}].terms[{j}]"),
                    "Thuật ngữ phải từ 2 đến 120 ký tự".to_string(),
                );
            }
        }
    }
    let filters = input.filters.clone().unwrap_or_default();
    if let Some(y) = filters.year_from {
        if !(1900..=2100).contains(&y) {
            push("filters.yearFrom", "Năm phải từ 1900 đến 2100".to_string());
        }
    }
    if let Some(y) = filters.year_to {
        if !(1900..=2100).contains(&y) {
            push("filters.yearTo", "Năm phải từ 1900 đến 2100".to_string());
        }
    }
    if let (Some(from), Some(to)) = (filters.year_from, filters.year_to) {
        if from > to {
            push(
                "filters.yearFrom",
                "Năm bắt đầu phải nhỏ hơn hoặc bằng năm kết thúc".to_string(),
            );
        }
    }
    if let Some(level) = filters.max_level {
        if !(1..=5).contains(&level) {
            push("filters.maxLevel", "maxLevel phải từ 1 đến 5".to_string());
        }
    }
    if !details.is_empty() {
        return Err(AppError::validation(details));
    }
    Ok(ValidatedSearch {
        question,
        queries,
        concepts: concepts_in,
        filters,
    })
}

async fn translate_question(
    state: &AppState,
    question: &str,
) -> Result<(Vec<String>, Vec<Value>, Vec<String>, Usage, String), AppError> {
    let prompt = format!(
        "Bạn dịch câu hỏi nghiên cứu tiếng Việt sang các truy vấn tìm kiếm tiếng Anh cho PubMed/OpenAlex.\nQUERY_TRANSLATE\nCâu hỏi: {question}\n\nTrả về CHỈ JSON:\n{{\"queries\":[\"english query 1\",\"english query 2\"],\"concepts\":[{{\"label\":\"ten khia niem\",\"terms\":[\"term1\",\"term2\"]}}],\"mesh\":[\"MeSH term\"]}}\n- 2-4 queries ngắn gọn kiểu từ khóa, dùng thuật ngữ chuẩn.\n- concepts: tối đa 4 khái niệm cốt lõi kèm các thuật ngữ đồng nghĩa tiếng Anh."
    );
    let opts = ChatOptions {
        json: true,
        max_tokens: 2000,
        temperature: 0.2,
        ..Default::default()
    };
    let messages = json!([
        { "role": "system", "content": "Bạn là chuyên gia dịch câu hỏi nghiên cứu sang truy vấn tìm kiếm. Trả JSON hợp lệ." },
        { "role": "user", "content": prompt },
    ]);
    let response = chat_completion(state, messages, &opts).await?;
    let parsed = jsonx::parse_json_loose(&response.text);
    let (queries, concepts, mesh) = match parsed {
        Ok(v) => {
            let queries = jsonx::str_array(v.get("queries"))
                .into_iter()
                .filter(|q| q.trim().chars().count() >= 3)
                .take(4)
                .collect::<Vec<_>>();
            let mut concepts: Vec<Value> = Vec::new();
            if let Some(arr) = v.get("concepts").and_then(|x| x.as_array()) {
                for item in arr.iter().take(6) {
                    let label = jsonx::get_str(item, "label").trim().to_string();
                    let terms = jsonx::str_array(item.get("terms"));
                    if label.len() >= 2 && !terms.is_empty() {
                        concepts.push(json!({ "label": label, "terms": terms }));
                    }
                }
            }
            let mesh = jsonx::str_array(v.get("mesh"));
            (queries, concepts, mesh)
        }
        Err(_) => (Vec::new(), Vec::new(), Vec::new()),
    };
    let queries = if queries.is_empty() {
        vec![question.to_string()]
    } else {
        queries
    };
    Ok((queries, concepts, mesh, response.usage, response.model))
}

fn normalize_title_key(title: &str) -> String {
    title
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn dedupe_results(items: Vec<PaperMeta>) -> Vec<PaperMeta> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut out: Vec<PaperMeta> = Vec::new();
    for item in items {
        let key = if !item.doi.trim().is_empty() {
            format!("doi:{}", item.doi.trim().to_lowercase())
        } else if !item.pmid.trim().is_empty() {
            format!("pmid:{}", item.pmid.trim())
        } else {
            format!("title:{}", normalize_title_key(&item.title))
        };
        if seen.insert(key) {
            out.push(item);
        }
    }
    out
}

use super::finder_landscape::{build_landscape, meta_access_fields, rank_results, RankedItem};

pub async fn find_research(
    state: &AppState,
    user_id: bson::oid::ObjectId,
    input: ValidatedSearch,
) -> Result<Value, AppError> {
    quota::assert_quota(state, user_id, "search").await?;
    let provided_queries = !input.queries.is_empty();
    let (mut queries, mut concepts, mesh, mut usage, mut model) = if provided_queries {
        (
            input.queries.clone(),
            input
                .concepts
                .iter()
                .map(|c| json!({ "label": c.label, "terms": c.terms }))
                .collect::<Vec<_>>(),
            Vec::new(),
            Usage::default(),
            String::new(),
        )
    } else {
        let (q, c, m, u, model) = translate_question(state, &input.question).await?;
        (q, c, m, u, model)
    };
    if provided_queries && concepts.is_empty() && !input.concepts.is_empty() {
        concepts = input
            .concepts
            .iter()
            .map(|c| json!({ "label": c.label, "terms": c.terms }))
            .collect();
    }
    let (raw_results, failures, calls) =
        collect_from_sources(state, &queries, &input.filters).await?;
    let scanned_initial = raw_results.len();
    let deduped = dedupe_results(raw_results);
    let enriched = enrich_fulltext_availability(state, deduped).await;
    let concept_values: Vec<Value> = concepts.clone();
    let mut ranked = rank_results(
        &enriched,
        &input.filters,
        &input.question,
        &queries,
        &concept_values,
    );
    if ranked.is_empty() && !concept_values.is_empty() {
        ranked = rank_results(&enriched, &input.filters, &input.question, &queries, &[]);
    }
    let mut scanned = scanned_initial;
    let mut source_calls = calls;
    let mut source_failures = failures;
    let mut expanded = false;
    let mut expanded_queries: Vec<String> = Vec::new();
    if ranked.len() < 5 && !provided_queries && !concept_values.is_empty() {
        let mut fallback_queries: Vec<String> = Vec::new();
        for concept in &concept_values {
            let label = concept.get("label").and_then(|v| v.as_str()).unwrap_or("");
            let terms = jsonx::str_array(concept.get("terms"));
            if !terms.is_empty() {
                fallback_queries.push(terms.join(" "));
                if !label.is_empty() {
                    fallback_queries.push(format!("{label} {}", terms.join(" ")));
                }
            }
        }
        fallback_queries.retain(|q| q.trim().len() >= 3);
        fallback_queries.dedup();
        fallback_queries.truncate(4);
        if !fallback_queries.is_empty() {
            if let Ok((extra_results, extra_failures, extra_calls)) =
                collect_from_sources(state, &fallback_queries, &input.filters).await
            {
                let merged = dedupe_results(
                    enriched
                        .iter()
                        .cloned()
                        .chain(extra_results.iter().cloned())
                        .collect(),
                );
                let re_enriched = enrich_fulltext_availability(state, merged).await;
                let re_ranked = rank_results(
                    &re_enriched,
                    &input.filters,
                    &input.question,
                    &queries,
                    &concept_values,
                );
                if re_ranked.len() > ranked.len() {
                    ranked = re_ranked;
                    expanded = true;
                    expanded_queries = fallback_queries.clone();
                    scanned += extra_results.len();
                    source_calls += extra_calls;
                    source_failures += extra_failures;
                }
            }
        }
    }
    let pool: Vec<RankedItem> = ranked
        .iter()
        .filter(|item| {
            let assessed = assess_full_text(&item.meta);
            assessed.has_full_text || !item.meta.full_text_url.trim().is_empty()
        })
        .take(20)
        .cloned()
        .collect();
    let probed_checked = pool.len();
    let mut eligible: Vec<RankedItem> = Vec::new();
    for mut item in pool {
        let assessed = assess_full_text(&item.meta);
        if assessed.has_full_text {
            eligible.push(item);
            continue;
        }
        let url = item.meta.full_text_url.clone();
        if url.trim().is_empty() {
            continue;
        }
        match fetch_bytes(
            state,
            &url,
            6 * 1024 * 1024,
            "text/html,application/xhtml+xml,*/*;q=0.8",
            10000,
            None,
        )
        .await
        {
            Ok(page) => {
                let text = html_to_text(&String::from_utf8_lossy(&page.bytes));
                if text.chars().count() >= 5000 {
                    item.probed_fulltext = true;
                    eligible.push(item);
                }
            }
            Err(_) => continue,
        }
    }
    let landscape = build_landscape(&eligible);
    let not_oa = enriched
        .iter()
        .filter(|item| !is_verified_open_access(item.is_open_access, &item.oa_status))
        .count();
    let no_fulltext = enriched
        .iter()
        .filter(|item| {
            is_verified_open_access(item.is_open_access, &item.oa_status)
                && !assess_full_text(item).has_full_text
                && item.full_text_url.trim().is_empty()
                && item.pdf_url.trim().is_empty()
                && item.pmcid.trim().is_empty()
        })
        .count()
        + probed_checked.saturating_sub(eligible.len());
    let dropped = json!({
        "notOa": not_oa,
        "noFullText": no_fulltext,
        "retracted": enriched.iter().filter(|item| item.is_retracted).count(),
    });
    let probe_stats = json!({ "checked": probed_checked, "kept": eligible.len() });
    let filters_value = {
        let mut obj = serde_json::Map::new();
        if let Some(v) = input.filters.year_from {
            obj.insert("yearFrom".to_string(), json!(v));
        }
        if let Some(v) = input.filters.year_to {
            obj.insert("yearTo".to_string(), json!(v));
        }
        obj.insert("openAccessOnly".to_string(), json!(true));
        obj.insert("fullTextOnly".to_string(), json!(true));
        if let Some(v) = input.filters.max_level {
            obj.insert("maxLevel".to_string(), json!(v));
        }
        Value::Object(obj)
    };
    if eligible.is_empty() {
        return Ok(json!({
            "question": input.question,
            "queries": queries,
            "concepts": concepts,
            "mesh": mesh,
            "filters": filters_value,
            "policy": RESEARCH_ACCESS_POLICY,
            "dropped": dropped,
            "probe": probe_stats,
            "total": 0,
            "scanned": scanned,
            "results": [],
            "landscape": landscape,
            "synthesis": "",
            "usage": usage.to_value(),
            "model": model,
            "expanded": expanded,
            "expandedQueries": expanded_queries,
            "sources": { "calls": source_calls, "failures": source_failures },
        }));
    }
    let results: Vec<Value> = eligible
        .iter()
        .take(8)
        .enumerate()
        .map(|(index, item)| {
            let (assessed, has_full) = meta_access_fields(item);
            let mut value = serde_json::to_value(&item.meta).unwrap_or(Value::Null);
            if let Value::Object(obj) = &mut value {
                obj.insert("id".to_string(), json!(index + 1));
                obj.insert("score".to_string(), json!(item.score));
                obj.insert("hasFullText".to_string(), json!(has_full));
                obj.insert(
                    "hasFullTextLink".to_string(),
                    json!(assessed.has_full_text_link),
                );
                obj.insert(
                    "fullTextSource".to_string(),
                    Value::String(assessed.source.clone()),
                );
                obj.insert(
                    "fullTextLabel".to_string(),
                    Value::String(assessed.label.clone()),
                );
                obj.insert(
                    "access".to_string(),
                    json!({
                        "isOa": item.meta.is_open_access,
                        "oaStatus": item.meta.oa_status,
                        "license": item.meta.license,
                        "fullTextSource": assessed.source,
                        "pdfUrl": item.meta.pdf_url,
                        "landingUrl": item.meta.full_text_url,
                    }),
                );
            }
            value
        })
        .collect();
    quota::record_call(state, user_id, "search", &usage).await?;
    let _ = &mut queries;
    let _ = &mut usage;
    let _ = &mut model;
    Ok(json!({
        "question": input.question,
        "queries": queries,
        "concepts": concepts,
        "mesh": mesh,
        "filters": filters_value,
        "policy": RESEARCH_ACCESS_POLICY,
        "dropped": dropped,
        "probe": probe_stats,
        "total": eligible.len(),
        "scanned": scanned,
        "results": results,
        "landscape": landscape,
        "synthesis": "",
        "usage": usage.to_value(),
        "model": model,
        "expanded": expanded,
        "expandedQueries": expanded_queries,
        "sources": { "calls": source_calls, "failures": source_failures },
    }))
}

#[allow(dead_code)]
fn _keep_imports(_: fn(&str) -> String) -> String {
    let _ = normalize_text("");
    let _ = reconstruct_abstract(None);
    let _ = candidates_from_openalex(&Value::Null);
    let _ = candidates_from_unpaywall(&Value::Null);
    String::new()
}
