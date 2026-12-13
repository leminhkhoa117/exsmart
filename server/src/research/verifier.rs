//! Kiem chung so lieu tom tat tu dong (tach tu pipeline.rs).

use std::collections::HashSet;

use serde_json::Value;

use crate::ai::jsonx;

use super::pipeline::STRUCTURAL_NUMBERS;

fn normalize_number(token: &str) -> String {
    token.replace(',', ".").trim_start_matches('+').to_string()
}

fn numeric_tokens_with_index(text: &str) -> Vec<(String, usize, usize)> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut out: Vec<(String, usize, usize)> = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        let (byte_idx, ch) = chars[i];
        if ch.is_ascii_digit() {
            let start = byte_idx;
            let mut token = String::new();
            token.push(ch);
            let mut j = i + 1;
            if j < chars.len() && (chars[j].1 == '.' || chars[j].1 == ',') {
                if j + 1 < chars.len() && chars[j + 1].1.is_ascii_digit() {
                    token.push(chars[j].1);
                    j += 1;
                    while j < chars.len() && chars[j].1.is_ascii_digit() {
                        token.push(chars[j].1);
                        j += 1;
                    }
                }
            } else {
                while j < chars.len() && chars[j].1.is_ascii_digit() {
                    token.push(chars[j].1);
                    j += 1;
                }
            }
            let end = if j < chars.len() {
                chars[j].0
            } else {
                text.len()
            };
            out.push((token, start, end));
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

fn is_year(token: &str) -> bool {
    token
        .parse::<i64>()
        .map(|v| (1800..=2200).contains(&v) && !token.contains('.'))
        .unwrap_or(false)
}

fn is_data_like(token: &str, context: &str) -> bool {
    if token.contains('.') {
        return true;
    }
    if STRUCTURAL_NUMBERS.contains(&token) {
        return false;
    }
    if is_year(token) {
        return false;
    }
    let lower = context.to_lowercase();
    let markers = [
        "%", "±", "sd", "ci", "ktc", "kg", "m/s", "lần", "rep", "người", "tuổi", "cm",
    ];
    if markers.iter().any(|m| lower.contains(m)) {
        return true;
    }
    let compact: String = lower.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.contains("p<")
        || compact.contains("p>")
        || compact.contains("p=")
        || compact.contains("d=")
    {
        return true;
    }
    token.len() >= 2
}

pub fn collect_numbers_from_text(text: &str) -> HashSet<String> {
    numeric_tokens_with_index(text)
        .into_iter()
        .map(|(token, _, _)| normalize_number(&token))
        .collect()
}

fn collect_numbers_from_value(v: &Value, out: &mut HashSet<String>) {
    match v {
        Value::String(text) => {
            for token in collect_numbers_from_text(text) {
                out.insert(token);
            }
        }
        Value::Array(arr) => {
            for item in arr {
                collect_numbers_from_value(item, out);
            }
        }
        Value::Object(obj) => {
            for value in obj.values() {
                collect_numbers_from_value(value, out);
            }
        }
        _ => {}
    }
}

fn strip_citation_brackets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '[' {
            let mut j = i + 1;
            let mut all_digits = true;
            while j < chars.len() && chars[j] != ']' {
                if !chars[j].is_ascii_digit() {
                    all_digits = false;
                }
                j += 1;
            }
            if all_digits && j < chars.len() && j > i + 1 {
                out.push(' ');
                i = j + 1;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

pub fn find_ungrounded_numbers(text: &str, source_texts: &[String]) -> Vec<String> {
    let mut allowed: HashSet<String> = HashSet::new();
    for source in source_texts {
        for token in collect_numbers_from_text(source) {
            allowed.insert(token);
        }
    }
    let cleaned = strip_citation_brackets(text);
    let mut unsupported: Vec<String> = Vec::new();
    for (raw_token, start, end) in numeric_tokens_with_index(&cleaned) {
        let token = normalize_number(&raw_token);
        let ctx_start = cleaned[..start]
            .chars()
            .rev()
            .take(16)
            .map(|c| c.len_utf8())
            .sum::<usize>();
        let ctx_start = start.saturating_sub(ctx_start);
        let ctx_end = cleaned[end..]
            .char_indices()
            .nth(16)
            .map(|(i, _)| end + i)
            .unwrap_or(cleaned.len());
        let context = &cleaned[ctx_start..ctx_end.min(cleaned.len())];
        if !is_data_like(&token, context) || is_year(&token) {
            continue;
        }
        if !allowed.contains(&token) && !unsupported.contains(&token) {
            unsupported.push(token);
        }
    }
    unsupported
}

fn walk_strings_with_path(value: &Value, path: &str, visit: &mut dyn FnMut(&str, &str)) {
    match value {
        Value::String(text) => visit(text, path),
        Value::Array(arr) => {
            for (i, item) in arr.iter().enumerate() {
                walk_strings_with_path(item, &format!("{path}[{i}]"), visit);
            }
        }
        Value::Object(obj) => {
            for (key, item) in obj {
                if ["metadata", "verification", "confidence", "glossary"].contains(&key.as_str()) {
                    continue;
                }
                let child_path = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                walk_strings_with_path(item, &child_path, visit);
            }
        }
        _ => {}
    }
}

#[derive(Debug, Clone)]
pub struct Verification {
    pub passed: bool,
    pub issues: Vec<String>,
}

fn push_issue(issues: &mut Vec<String>, issue: String) {
    if !issues.contains(&issue) {
        issues.push(issue);
    }
}

pub fn verify_summary(content: &Value, facts: &Value, source_text: &str) -> Verification {
    let mut issues: Vec<String> = Vec::new();
    let mut fact_numbers: HashSet<String> = HashSet::new();
    collect_numbers_from_value(facts, &mut fact_numbers);
    walk_strings_with_path(content, "", &mut |text, path| {
        for (raw_token, start, end) in numeric_tokens_with_index(text) {
            let token = normalize_number(&raw_token);
            let back_bytes: usize = text[..start]
                .chars()
                .rev()
                .take(16)
                .map(|c| c.len_utf8())
                .sum();
            let ctx_start = start - back_bytes;
            let ctx_end = text[end..]
                .char_indices()
                .nth(16)
                .map(|(i, _)| end + i)
                .unwrap_or(text.len());
            let context = &text[ctx_start..ctx_end];
            if !is_data_like(&token, context) || fact_numbers.contains(&token) || is_year(&token) {
                continue;
            }
            push_issue(
                &mut issues,
                format!("Số {token} ở {path} không khớp JSON dữ kiện."),
            );
        }
    });
    let source_lower = source_text.to_lowercase();
    let authors_conclusion = format!(
        "{} {}",
        jsonx::get_str(content, "authorsConclusion"),
        content
            .pointer("/authorsView/conclusion")
            .and_then(|v| v.as_str())
            .unwrap_or("")
    );
    if (source_lower.contains("conclusion") || source_lower.contains("in summary"))
        && authors_conclusion.trim().is_empty()
    {
        issues.push("Thiếu kết luận của tác giả dù bài có phần conclusion/summary.".to_string());
    }
    let has_limitations = content
        .get("limitations")
        .and_then(|v| v.as_array())
        .map(|a| !a.is_empty())
        .unwrap_or(false)
        || content
            .pointer("/limitationsStructured/authors")
            .and_then(|v| v.as_array())
            .map(|a| !a.is_empty())
            .unwrap_or(false)
        || content
            .pointer("/limitationsStructured/ai")
            .and_then(|v| v.as_array())
            .map(|a| !a.is_empty())
            .unwrap_or(false);
    if source_lower.contains("limitation") && !has_limitations {
        issues.push("Thiếu mục hạn chế dù bài có nêu limitations.".to_string());
    }
    // Kiem tra lap noi dung (nhung cau chuan hoa trung nhau).
    let mut seen_sentences: Vec<String> = Vec::new();
    let mut claim_texts: Vec<String> = Vec::new();
    if let Some(lines) = content
        .pointer("/quickRead/lines")
        .and_then(|v| v.as_array())
    {
        for line in lines {
            if let Some(s) = line.as_str() {
                claim_texts.push(s.to_string());
            }
        }
    }
    if let Some(results) = content.get("mainResults").and_then(|v| v.as_array()) {
        for item in results {
            claim_texts.push(jsonx::get_str(item, "finding").to_string());
            claim_texts.push(jsonx::get_str(item, "plainMeaning").to_string());
        }
    }
    for text in &claim_texts {
        let normalized: String = text
            .to_lowercase()
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c.is_whitespace() {
                    c
                } else {
                    ' '
                }
            })
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if normalized.chars().count() >= 25 {
            if seen_sentences.contains(&normalized) {
                issues.push("Nội dung bị lặp lại giữa các mục.".to_string());
                break;
            }
            seen_sentences.push(normalized);
        }
    }
    if jsonx::get_str(content, "tldr").trim().is_empty() {
        issues.push("Thiếu tldr.".to_string());
    }
    let main_empty = content
        .get("mainResults")
        .and_then(|v| v.as_array())
        .map(|a| a.is_empty())
        .unwrap_or(true);
    if main_empty {
        issues.push("Thiếu mainResults.".to_string());
    }
    Verification {
        passed: issues.is_empty(),
        issues,
    }
}

#[allow(dead_code)]
fn verify_qa_numbers(answer: &str, content: &Value, source_text: &str) -> Verification {
    let unsupported =
        find_ungrounded_numbers(answer, &[source_text.to_string(), content.to_string()]);
    Verification {
        passed: unsupported.is_empty(),
        issues: if unsupported.is_empty() {
            Vec::new()
        } else {
            vec![format!(
                "Số liệu không có trong bài: {}.",
                unsupported
                    .iter()
                    .take(8)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            )]
        },
    }
}

fn normalize_ws_lower(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub fn verify_facts_quotes(facts: &Value, source_text: &str) -> Vec<String> {
    let corpus = normalize_ws_lower(source_text);
    let mut warnings: Vec<String> = Vec::new();
    let mut quotes: Vec<String> = Vec::new();
    fn collect_quotes(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Object(obj) => {
                if let Some(q) = obj.get("quote").and_then(|x| x.as_str()) {
                    if !q.trim().is_empty() {
                        out.push(q.to_string());
                    }
                }
                for value in obj.values() {
                    collect_quotes(value, out);
                }
            }
            Value::Array(arr) => {
                for item in arr {
                    collect_quotes(item, out);
                }
            }
            _ => {}
        }
    }
    collect_quotes(facts, &mut quotes);
    for quote in quotes {
        let normalized = normalize_ws_lower(&quote);
        if !normalized.is_empty() && !corpus.contains(&normalized) {
            let short: String = quote.chars().take(80).collect();
            warnings.push(format!("Trích nguyên văn không khớp nguồn: \"{short}\""));
            if warnings.len() >= 10 {
                break;
            }
        }
    }
    warnings
}
