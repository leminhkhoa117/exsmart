//! Xep hang phu + tong quan thu muc (landscape) cho finder (tach tu finder.rs).

use std::collections::HashSet;

use serde_json::{json, Value};

use super::doc::PaperMeta;
use super::finder::SearchFilters;

use super::access::{assess_full_text, is_verified_open_access, AssessedFullText};

#[derive(Debug, Clone)]
pub(super) struct RankedItem {
    pub(super) meta: PaperMeta,
    pub(super) score: f64,
    pub(super) probed_fulltext: bool,
}

fn tokenize(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| t.len() >= 3)
        .map(|s| s.to_string())
        .collect()
}

pub(super) fn rank_results(
    items: &[PaperMeta],
    filters: &SearchFilters,
    question: &str,
    queries: &[String],
    concepts: &[Value],
) -> Vec<RankedItem> {
    let mut terms: HashSet<String> = HashSet::new();
    for text in std::iter::once(&question.to_string()).chain(queries.iter()) {
        for token in tokenize(text) {
            terms.insert(token);
        }
    }
    for concept in concepts {
        if let Some(label) = concept.get("label").and_then(|v| v.as_str()) {
            for token in tokenize(label) {
                terms.insert(token);
            }
        }
        if let Some(arr) = concept.get("terms").and_then(|v| v.as_array()) {
            for item in arr {
                if let Some(s) = item.as_str() {
                    for token in tokenize(s) {
                        terms.insert(token);
                    }
                }
            }
        }
    }
    let mut ranked: Vec<RankedItem> = Vec::new();
    for item in items {
        if item.is_retracted {
            continue;
        }
        if let Some(from) = filters.year_from {
            if let Some(year) = item.year {
                if year < from {
                    continue;
                }
            }
        }
        if let Some(to) = filters.year_to {
            if let Some(year) = item.year {
                if year > to {
                    continue;
                }
            }
        }
        if let Some(max_level) = filters.max_level {
            if item.evidence_level > max_level {
                continue;
            }
        }
        if !is_verified_open_access(item.is_open_access, &item.oa_status) {
            continue;
        }
        let title_lower = item.title.to_lowercase();
        let abstract_lower = item.abstract_text.to_lowercase();
        let mut relevance = 0.0f64;
        for term in &terms {
            relevance += title_lower.matches(term.as_str()).count() as f64 * 3.0;
            relevance += abstract_lower.matches(term.as_str()).count() as f64;
        }
        let evidence_bonus = ((5 - item.evidence_level.min(5)).max(0)) as f64 * 2.0;
        let citation_bonus = (item.citation_count as f64 + 1.0).ln();
        let recency = item
            .year
            .map(|y| ((y - 2000) as f64 / 25.0).clamp(0.0, 1.0))
            .unwrap_or(0.0);
        let score = relevance + evidence_bonus + citation_bonus + recency;
        ranked.push(RankedItem {
            meta: item.clone(),
            score,
            probed_fulltext: false,
        });
    }
    ranked.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.meta.year.cmp(&a.meta.year))
            .then_with(|| b.meta.citation_count.cmp(&a.meta.citation_count))
    });
    ranked
}

pub(super) fn build_landscape(items: &[RankedItem]) -> Value {
    let to_ref = |item: &RankedItem| {
        json!({
            "title": item.meta.title,
            "authors": item.meta.authors.iter().take(3).cloned().collect::<Vec<_>>(),
            "year": item.meta.year,
            "journal": item.meta.journal,
            "doi": item.meta.doi,
            "citationCount": item.meta.citation_count,
        })
    };
    let current_year = chrono::Utc::now()
        .format("%Y")
        .to_string()
        .parse::<i64>()
        .unwrap_or(2026);
    let mut seminal: Vec<&RankedItem> = items
        .iter()
        .filter(|i| i.meta.year.map(|y| y <= current_year - 5).unwrap_or(false))
        .collect();
    seminal.sort_by(|a, b| {
        b.meta
            .citation_count
            .cmp(&a.meta.citation_count)
            .then_with(|| a.meta.year.cmp(&b.meta.year))
    });
    let mut recent: Vec<&RankedItem> = items
        .iter()
        .filter(|i| i.meta.year.map(|y| y >= current_year - 3).unwrap_or(false))
        .collect();
    recent.sort_by(|a, b| {
        b.meta
            .year
            .cmp(&a.meta.year)
            .then_with(|| b.meta.citation_count.cmp(&a.meta.citation_count))
    });
    let count_values = |values: Vec<String>| -> Vec<(String, i64)> {
        let mut counts: Vec<(String, i64)> = Vec::new();
        for value in values {
            let value = value.trim().to_string();
            if value.is_empty() {
                continue;
            }
            if let Some(entry) = counts.iter_mut().find(|(k, _)| *k == value) {
                entry.1 += 1;
            } else {
                counts.push((value, 1));
            }
        }
        counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        counts
    };
    json!({
        "seminal": seminal.iter().take(4).map(|i| to_ref(i)).collect::<Vec<_>>(),
        "recent": recent.iter().take(4).map(|i| to_ref(i)).collect::<Vec<_>>(),
        "venues": count_values(items.iter().map(|i| i.meta.journal.clone()).collect())
            .into_iter().take(4)
            .map(|(venue, count)| json!({ "venue": venue, "count": count }))
            .collect::<Vec<_>>(),
        "authors": count_values(
            items.iter().flat_map(|i| i.meta.authors.clone()).collect()
        )
        .into_iter().take(4)
        .map(|(author, count)| json!({ "author": author, "count": count }))
        .collect::<Vec<_>>(),
    })
}

pub(super) fn meta_access_fields(item: &RankedItem) -> (AssessedFullText, bool) {
    let mut assessed = assess_full_text(&item.meta);
    if item.probed_fulltext {
        assessed = AssessedFullText {
            has_full_text: true,
            has_full_text_link: false,
            source: "oa_html".to_string(),
            label: "Toàn văn HTML OA".to_string(),
        };
    }
    (assessed.clone(), assessed.has_full_text)
}
