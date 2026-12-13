//! Chuan hoa noi dung tom tat AI tra ve ve dung shape client can (port cac preprocess trong validation/summary.js cu).

use serde_json::{json, Map, Value};

use crate::ai::jsonx;

use super::doc::{FigureHintDoc, PaperMeta};

fn s(v: &Value, key: &str) -> String {
    jsonx::get_str(v, key).trim().to_string()
}

fn rating_of(v: Option<&Value>) -> String {
    let text = match v {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Object(obj)) => obj
            .get("rating")
            .and_then(|x| x.as_str())
            .or_else(|| obj.get("level").and_then(|x| x.as_str()))
            .unwrap_or("")
            .to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
    .to_lowercase();
    if ["cao", "high", "mạnh", "strong"]
        .iter()
        .any(|w| text.contains(w))
    {
        "cao".to_string()
    } else if ["thấp", "low", "yếu", "weak"]
        .iter()
        .any(|w| text.contains(w))
    {
        "thấp".to_string()
    } else {
        "vừa".to_string()
    }
}

fn axis_of(v: Option<&Value>) -> Value {
    let (rating, reason) = match v {
        Some(Value::String(text)) => (rating_of(v), text.clone()),
        Some(Value::Object(obj)) => (
            rating_of(v),
            obj.get("reason")
                .and_then(|x| x.as_str())
                .or_else(|| obj.get("explanation").and_then(|x| x.as_str()))
                .unwrap_or("")
                .to_string(),
        ),
        _ => ("vừa".to_string(), String::new()),
    };
    json!({ "rating": rating, "reason": reason })
}

fn certainty_of(v: Option<&Value>) -> Value {
    match v {
        Some(Value::Object(obj)) => json!({
            "rating": rating_of(v.or(Some(&Value::Object(obj.clone())))),
            "reason": obj.get("reason").and_then(|x| x.as_str()).unwrap_or(""),
        }),
        Some(Value::String(text)) => json!({ "rating": rating_of(v), "reason": text }),
        _ => json!({ "rating": "vừa", "reason": "" }),
    }
}

fn claim_type_of(v: &Value, key: &str) -> String {
    let text = jsonx::get_str(v, key).to_lowercase();
    if ["dữ kiện", "data", "fact", "measured", "kết quả đo"]
        .iter()
        .any(|w| text.contains(w))
    {
        "data".to_string()
    } else if ["tác giả", "author", "interpret", "diễn giải"]
        .iter()
        .any(|w| text.contains(w))
    {
        "author".to_string()
    } else if ["ai", "nhận xét", "suy luận"]
        .iter()
        .any(|w| text.contains(w))
    {
        "ai".to_string()
    } else {
        "data".to_string()
    }
}

fn normalize_result_item(item: &Value) -> Value {
    if let Value::String(text) = item {
        return json!({
            "finding": text,
            "numbers": "Không nêu trong bài",
            "plainMeaning": "Không nêu trong bài",
            "certainty": { "rating": "vừa", "reason": "" },
            "claimType": "data",
            "page": 0,
            "quote": "",
        });
    }
    let finding = ["finding", "result", "statement", "outcome", "note"]
        .iter()
        .find_map(|k| {
            let v = jsonx::get_str(item, k);
            if v.trim().is_empty() {
                None
            } else {
                Some(v.trim().to_string())
            }
        })
        .unwrap_or_else(|| "Không nêu trong bài".to_string());
    let numbers = ["numbers", "statistics", "p", "d", "ci"]
        .iter()
        .find_map(|k| {
            let v = jsonx::get_str(item, k);
            if v.trim().is_empty() {
                None
            } else {
                Some(v.trim().to_string())
            }
        })
        .unwrap_or_else(|| "Không nêu trong bài".to_string());
    let plain = ["plainMeaning", "meaning"]
        .iter()
        .find_map(|k| {
            let v = jsonx::get_str(item, k);
            if v.trim().is_empty() {
                None
            } else {
                Some(v.trim().to_string())
            }
        })
        .unwrap_or_else(|| "Không nêu trong bài".to_string());
    json!({
        "finding": finding,
        "numbers": numbers,
        "plainMeaning": plain,
        "certainty": certainty_of(item.get("certainty")),
        "claimType": claim_type_of(item, "claimType"),
        "page": jsonx::get_i64(item, "page").max(0),
        "quote": jsonx::get_str(item, "quote"),
    })
}

fn normalize_results(v: Option<&Value>) -> Vec<Value> {
    v.and_then(|x| x.as_array())
        .map(|arr| arr.iter().map(normalize_result_item).collect())
        .unwrap_or_default()
}

fn normalize_figures(v: Option<&Value>, hints: &[FigureHintDoc]) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    if let Some(arr) = v.and_then(|x| x.as_array()) {
        for item in arr.iter().take(12) {
            let kind_raw = jsonx::get_str(item, "kind");
            out.push(json!({
                "label": jsonx::get_str(item, "label"),
                "kind": if kind_raw == "table" { "table" } else { "figure" },
                "title": jsonx::get_str(item, "title"),
                "caption": jsonx::get_str(item, "caption"),
                "explanation": jsonx::get_str(item, "explanation"),
                "whatToLookFor": jsonx::get_str(item, "whatToLookFor"),
                "page": jsonx::get_i64(item, "page").max(0),
            }));
        }
    }
    for hint in hints {
        let exists = out.iter().any(|f| {
            jsonx::get_str(f, "label") == hint.label && jsonx::get_i64(f, "page") == hint.page
        });
        if !exists {
            out.push(json!({
                "label": hint.label,
                "kind": hint.kind,
                "title": "",
                "caption": hint.caption,
                "explanation": "",
                "whatToLookFor": "",
                "page": hint.page,
            }));
        }
        if out.len() >= 12 {
            break;
        }
    }
    out
}

use super::content_norm_extra::{normalize_glossary, normalize_self_check};

fn participants_of(raw: &Value) -> Value {
    match raw.get("participants") {
        Some(Value::Number(n)) => json!({
            "n": n.as_i64().unwrap_or(0),
            "description": "Không nêu trong bài",
        }),
        Some(Value::Object(obj)) => {
            let d = obj
                .get("description")
                .and_then(|x| x.as_str())
                .unwrap_or("");
            json!({
                "n": obj.get("n").and_then(|x| x.as_i64()).unwrap_or(0),
                "description": if d.trim().is_empty() { "Không nêu trong bài" } else { d },
            })
        }
        _ => json!({ "n": 0, "description": "Không nêu trong bài" }),
    }
}

fn evidence_level_of(raw: &Value) -> Value {
    let (level, explanation) = match raw.get("evidenceLevel") {
        Some(Value::Number(n)) => (n.as_i64().unwrap_or(5), String::new()),
        Some(Value::Object(obj)) => (
            obj.get("level").and_then(|x| x.as_i64()).unwrap_or(5),
            obj.get("explanation")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
        ),
        _ => (5, String::new()),
    };
    json!({ "level": level.clamp(1, 5), "explanation": explanation })
}

fn facts_fallback_results(facts: &Value) -> Vec<Value> {
    facts
        .get("results")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .map(|item| {
                    let finding = ["note", "outcome", "id"]
                        .iter()
                        .find_map(|k| {
                            let t = jsonx::get_str(item, k);
                            if t.trim().is_empty() { None } else { Some(t.trim().to_string()) }
                        })
                        .unwrap_or_else(|| "Không nêu trong bài".to_string());
                    let numbers = ["p", "d", "ci"]
                        .iter()
                        .filter_map(|k| {
                            let t = jsonx::get_str(item, k);
                            if t.trim().is_empty() { None } else { Some(t.to_string()) }
                        })
                        .collect::<Vec<_>>()
                        .join("; ");
                    json!({
                        "finding": finding,
                        "numbers": if numbers.is_empty() { "Không nêu trong bài".to_string() } else { numbers },
                        "plainMeaning": "Không nêu trong bài",
                        "certainty": { "rating": "vừa", "reason": "" },
                        "claimType": "data",
                        "page": jsonx::get_i64(item, "page").max(0),
                        "quote": jsonx::get_str(item, "quote"),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Chuan hoa ban tom tat tu AI: giu cac field thua cua raw, dien mac dinh cho field thieu nhu schema cu.
pub fn normalize_content(
    raw: &Value,
    paper: &PaperMeta,
    based_on: &str,
    figure_hints: &[FigureHintDoc],
    facts: &Value,
) -> Value {
    let mut out_obj: Map<String, Value> = raw.as_object().cloned().unwrap_or_default();
    let raw_meta = raw.get("metadata").cloned().unwrap_or(Value::Null);
    let raw_authors: Vec<String> = match raw_meta.get("authors") {
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.trim().to_string()))
            .filter(|x| !x.is_empty())
            .collect(),
        Some(Value::String(text)) => text
            .split([';', ','])
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        _ => Vec::new(),
    };
    let title_is_code = paper.title.trim().is_empty()
        || ["chưa có tiêu đề", "không rõ", "unknown"]
            .iter()
            .any(|m| paper.title.trim().to_lowercase().contains(m));
    let meta_title = if title_is_code {
        let t = jsonx::get_str(&raw_meta, "title").trim();
        if t.is_empty() {
            paper.title.clone()
        } else {
            t.to_string()
        }
    } else {
        paper.title.clone()
    };
    let metadata = json!({
        "title": meta_title,
        "authors": if !paper.authors.is_empty() { paper.authors.clone() } else { raw_authors },
        "year": paper.year.unwrap_or_else(|| jsonx::get_i64(&raw_meta, "year")),
        "journal": if !paper.journal.trim().is_empty() { paper.journal.clone() } else { jsonx::get_str(&raw_meta, "journal").to_string() },
        "volume": if !paper.volume.trim().is_empty() { paper.volume.clone() } else { jsonx::get_str(&raw_meta, "volume").to_string() },
        "issue": if !paper.issue.trim().is_empty() { paper.issue.clone() } else { jsonx::get_str(&raw_meta, "issue").to_string() },
        "pages": if !paper.pages.trim().is_empty() { paper.pages.clone() } else { jsonx::get_str(&raw_meta, "pages").to_string() },
        "doi": if !paper.doi.trim().is_empty() { paper.doi.clone() } else { jsonx::get_str(&raw_meta, "doi").to_string() },
    });
    out_obj.insert("metadata".to_string(), metadata);

    let tldr_raw = s(raw, "tldr");
    let tldr = if tldr_raw.is_empty() {
        "Không nêu trong bài".to_string()
    } else {
        tldr_raw
    };
    out_obj.insert("tldr".to_string(), Value::String(tldr.clone()));

    let axes_raw = raw.get("evidenceAxes").cloned().unwrap_or(Value::Null);
    out_obj.insert(
        "evidenceAxes".to_string(),
        json!({
            "design": axis_of(axes_raw.get("design")),
            "certainty": axis_of(axes_raw.get("certainty")),
            "relevance": axis_of(axes_raw.get("relevance")),
        }),
    );
    out_obj.insert("evidenceLevel".to_string(), evidence_level_of(raw));
    out_obj.insert("participants".to_string(), participants_of(raw));

    let with_default = |key: &str| -> String {
        let v = s(raw, key);
        if v.is_empty() {
            "Không nêu trong bài".to_string()
        } else {
            v
        }
    };
    out_obj.insert(
        "researchQuestion".to_string(),
        Value::String(with_default("researchQuestion")),
    );
    out_obj.insert(
        "studyType".to_string(),
        Value::String(with_default("studyType")),
    );
    out_obj.insert("design".to_string(), Value::String(with_default("design")));
    out_obj.insert(
        "intervention".to_string(),
        Value::String(with_default("intervention")),
    );
    out_obj.insert(
        "outcomes".to_string(),
        Value::String(with_default("outcomes")),
    );
    out_obj.insert(
        "measurementNote".to_string(),
        Value::String(s(raw, "measurementNote")),
    );
    out_obj.insert(
        "resultsOverview".to_string(),
        Value::String(s(raw, "resultsOverview")),
    );

    let mut main_results = normalize_results(raw.get("mainResults"));
    if main_results.is_empty() {
        main_results = facts_fallback_results(facts);
    }
    if main_results.is_empty() {
        main_results.push(json!({
            "finding": "Không nêu trong bài",
            "numbers": "Không nêu trong bài",
            "plainMeaning": "Không nêu trong bài",
            "certainty": { "rating": "vừa", "reason": "" },
            "claimType": "data",
            "page": 0,
            "quote": "",
        }));
    }
    out_obj.insert("mainResults".to_string(), Value::Array(main_results));
    out_obj.insert(
        "secondaryResults".to_string(),
        Value::Array(normalize_results(raw.get("secondaryResults"))),
    );
    out_obj.insert(
        "figures".to_string(),
        Value::Array(normalize_figures(raw.get("figures"), figure_hints)),
    );

    let quick_raw = raw.get("quickRead").cloned().unwrap_or(Value::Null);
    let quick_lines = jsonx::str_array(quick_raw.get("lines"));
    out_obj.insert(
        "quickRead".to_string(),
        json!({ "lines": quick_lines.clone(), "readyForPt": jsonx::get_str(&quick_raw, "readyForPt") }),
    );
    out_obj.insert("whyStudy".to_string(), Value::String(s(raw, "whyStudy")));

    let mech_raw = raw.get("mechanism").cloned().unwrap_or(Value::Null);
    out_obj.insert(
        "mechanism".to_string(),
        json!({
            "summary": jsonx::get_str(&mech_raw, "summary"),
            "steps": jsonx::str_array(mech_raw.get("steps")),
            "whyWeightStaysStill": jsonx::get_str(&mech_raw, "whyWeightStaysStill"),
            "analogy": jsonx::get_str(&mech_raw, "analogy"),
        }),
    );
    out_obj.insert(
        "authorsConclusion".to_string(),
        Value::String(with_default("authorsConclusion")),
    );
    let authors_view_raw = raw.get("authorsView").cloned().unwrap_or(Value::Null);
    out_obj.insert(
        "authorsView".to_string(),
        json!({
            "conclusion": jsonx::get_str(&authors_view_raw, "conclusion"),
            "interpretations": jsonx::str_array(authors_view_raw.get("interpretations")),
            "applications": jsonx::str_array(authors_view_raw.get("applications")),
        }),
    );

    let conclusion_raw = raw.get("conclusion").cloned().unwrap_or(Value::Null);
    let conclusion_summary = {
        let v = match &conclusion_raw {
            Value::String(text) => text.clone(),
            _ => jsonx::get_str(&conclusion_raw, "summary").to_string(),
        };
        if v.trim().is_empty() {
            tldr.clone()
        } else {
            v
        }
    };
    let mut conclusion_points = jsonx::str_array(conclusion_raw.get("points"));
    if conclusion_points.is_empty() {
        conclusion_points = quick_lines.iter().take(3).cloned().collect();
    }
    out_obj.insert(
        "conclusion".to_string(),
        json!({ "summary": conclusion_summary, "points": conclusion_points }),
    );

    let lim_struct_raw = raw
        .get("limitationsStructured")
        .cloned()
        .unwrap_or(Value::Null);
    let lim_authors = jsonx::str_array(lim_struct_raw.get("authors"));
    let lim_ai = jsonx::str_array(lim_struct_raw.get("ai"));
    out_obj.insert(
        "limitationsStructured".to_string(),
        json!({ "authors": lim_authors.clone(), "ai": lim_ai.clone() }),
    );
    let mut limitations = jsonx::str_array(raw.get("limitations"));
    if limitations.is_empty() {
        limitations = lim_authors.iter().chain(lim_ai.iter()).cloned().collect();
    }
    out_obj.insert(
        "limitations".to_string(),
        Value::Array(limitations.into_iter().map(Value::String).collect()),
    );
    out_obj.insert(
        "conflictOfInterest".to_string(),
        Value::String(with_default("conflictOfInterest")),
    );

    // benefitSignals: flag tu facts neu AI khong tra.
    let benefit_raw = raw.get("benefitSignals").cloned().unwrap_or(Value::Null);
    let mut flags: Vec<Value> = Vec::new();
    if let Some(arr) = benefit_raw.get("flags").and_then(|v| v.as_array()) {
        for flag in arr {
            match flag {
                Value::String(text) => flags.push(json!({ "text": text, "source": "", "page": 0 })),
                _ => {
                    let flag_text = ["text", "signal"]
                        .iter()
                        .find_map(|k| {
                            let v = jsonx::get_str(flag, k);
                            if v.is_empty() {
                                None
                            } else {
                                Some(v.to_string())
                            }
                        })
                        .unwrap_or_default();
                    let flag_source = ["source", "section"]
                        .iter()
                        .find_map(|k| {
                            let v = jsonx::get_str(flag, k);
                            if v.is_empty() {
                                None
                            } else {
                                Some(v.to_string())
                            }
                        })
                        .unwrap_or_default();
                    flags.push(json!({
                        "text": flag_text,
                        "source": flag_source,
                        "page": jsonx::get_i64(flag, "page"),
                    }))
                }
            }
        }
    }
    if flags.is_empty() {
        if let Some(arr) = facts
            .pointer("/authors/benefitSignals")
            .and_then(|v| v.as_array())
        {
            for item in arr {
                let text = item
                    .get("value")
                    .and_then(|v| v.as_str())
                    .or_else(|| item.get("text").and_then(|v| v.as_str()))
                    .unwrap_or("")
                    .trim();
                if !text.is_empty() {
                    flags.push(json!({
                        "text": text,
                        "source": item.get("source").and_then(|v| v.as_str()).unwrap_or(""),
                        "page": jsonx::get_i64(item, "page"),
                    }));
                }
            }
        }
    }
    let benefit_statement_raw = jsonx::get_str(&benefit_raw, "statement").trim().to_string();
    let benefit_statement = if benefit_statement_raw.is_empty()
        || benefit_statement_raw.eq_ignore_ascii_case("Không nêu trong bài")
    {
        if flags.is_empty() {
            "Không nêu trong bài".to_string()
        } else {
            "[Dữ kiện] Bài có dấu hiệu lợi ích/tài trợ; xem các cờ bên dưới.".to_string()
        }
    } else {
        benefit_statement_raw
    };
    out_obj.insert(
        "benefitSignals".to_string(),
        json!({ "statement": benefit_statement, "flags": flags }),
    );

    let app_raw = raw.get("application").cloned().unwrap_or(Value::Null);
    let application = json!({
        "supported": jsonx::str_array(app_raw.get("supported")),
        "hypothesis": jsonx::str_array(app_raw.get("hypothesis")),
        "notYet": jsonx::str_array(app_raw.get("notYet")),
        "unanswered": jsonx::str_array(app_raw.get("unanswered")),
        "notApplicableTo": jsonx::get_str(&app_raw, "notApplicableTo"),
    });
    out_obj.insert("application".to_string(), application.clone());

    let mut takeaways = jsonx::str_array(raw.get("practicalTakeaways"));
    if takeaways.is_empty() {
        if let Some(supported) = application.get("supported").and_then(|v| v.as_array()) {
            takeaways = supported
                .iter()
                .take(4)
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect();
        }
    }
    out_obj.insert(
        "practicalTakeaways".to_string(),
        Value::Array(takeaways.into_iter().map(Value::String).collect()),
    );

    let not_applicable_raw = s(raw, "whoItDoesNotApplyTo");
    let not_applicable_app = jsonx::get_str(&app_raw, "notApplicableTo")
        .trim()
        .to_string();
    let not_applicable = if not_applicable_raw.is_empty()
        || not_applicable_raw.eq_ignore_ascii_case("Không nêu trong bài")
    {
        if not_applicable_app.is_empty() {
            "Không nêu trong bài".to_string()
        } else {
            not_applicable_app
        }
    } else {
        not_applicable_raw
    };
    out_obj.insert(
        "whoItDoesNotApplyTo".to_string(),
        Value::String(not_applicable),
    );
    out_obj.insert(
        "selfCheck".to_string(),
        Value::Array(normalize_self_check(raw.get("selfCheck"))),
    );
    out_obj.insert(
        "glossary".to_string(),
        Value::Array(normalize_glossary(raw.get("glossary"))),
    );

    let confidence_raw = raw.get("confidence").cloned().unwrap_or(Value::Null);
    let mut missing_info: Vec<String> = jsonx::str_array(confidence_raw.get("missingInfo"))
        .into_iter()
        .filter(|item| !item.starts_with("Kiểm tra tự động còn"))
        .collect();
    if based_on == "abstract_only" && missing_info.is_empty() {
        missing_info.push(
            "Chỉ có abstract: thiết kế chi tiết, bảng số liệu và nhiều kết quả phụ có thể thiếu."
                .to_string(),
        );
    }
    out_obj.insert(
        "confidence".to_string(),
        json!({ "basedOn": based_on, "missingInfo": missing_info }),
    );

    let verification_raw = raw.get("verification").cloned().unwrap_or(Value::Null);
    out_obj.insert(
        "verification".to_string(),
        json!({
            "passed": verification_raw.get("passed").and_then(|v| v.as_bool()).unwrap_or(true),
            "issues": jsonx::str_array(verification_raw.get("issues")),
            "factsWarnings": jsonx::str_array(verification_raw.get("factsWarnings")),
            "rounds": jsonx::get_i64(&verification_raw, "rounds").max(0),
            "repairHistory": verification_raw.get("repairHistory").cloned().unwrap_or(json!([])),
        }),
    );
    Value::Object(out_obj)
}
