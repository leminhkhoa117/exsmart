//! Chuan hoa glossary + self-check cua ban tom tat (tach tu content_norm.rs).

use serde_json::{json, Value};

use crate::ai::jsonx;

use super::doc::FigureHintDoc;

pub(super) fn normalize_glossary(v: Option<&Value>) -> Vec<Value> {
    let Some(arr) = v.and_then(|x| x.as_array()) else {
        return Vec::new();
    };
    let mut out: Vec<Value> = Vec::new();
    for item in arr {
        if !item.is_object() {
            continue;
        }
        let en = ["en", "term"]
            .iter()
            .find_map(|k| {
                let t = jsonx::get_str(item, k);
                if t.trim().is_empty() {
                    None
                } else {
                    Some(t.trim().to_string())
                }
            })
            .unwrap_or_default();
        let vi = ["vi", "termVi"]
            .iter()
            .find_map(|k| {
                let t = jsonx::get_str(item, k);
                if t.trim().is_empty() {
                    None
                } else {
                    Some(t.trim().to_string())
                }
            })
            .unwrap_or_default();
        let explanation = ["explanation", "meaning", "definition"]
            .iter()
            .find_map(|k| {
                let t = jsonx::get_str(item, k);
                if t.trim().is_empty() {
                    None
                } else {
                    Some(t.trim().to_string())
                }
            })
            .unwrap_or_default();
        if en.is_empty() || vi.is_empty() || explanation.is_empty() {
            continue;
        }
        let aliases = match item.get("aliases") {
            Some(Value::String(text)) => text
                .split([';', ','])
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect::<Vec<_>>(),
            Some(Value::Array(arr)) => arr
                .iter()
                .filter_map(|x| x.as_str().map(|s| s.trim().to_string()))
                .filter(|x| !x.is_empty())
                .collect(),
            _ => Vec::new(),
        };
        let example = ["example", "gymExample"]
            .iter()
            .find_map(|k| {
                let t = jsonx::get_str(item, k);
                if t.trim().is_empty() {
                    None
                } else {
                    Some(t.to_string())
                }
            })
            .unwrap_or_default();
        out.push(json!({
            "en": en,
            "vi": vi,
            "explanation": explanation,
            "example": example,
            "aliases": aliases,
        }));
    }
    out
}

pub(super) fn normalize_self_check(v: Option<&Value>) -> Vec<Value> {
    let Some(arr) = v.and_then(|x| x.as_array()) else {
        return Vec::new();
    };
    arr.iter()
        .map(|item| match item {
            Value::String(text) => json!({ "question": text, "answer": "" }),
            _ => json!({
                "question": jsonx::get_str(item, "question"),
                "answer": jsonx::get_str(item, "answer"),
            }),
        })
        .collect()
}

pub(super) fn normalize_figures(v: Option<&Value>, hints: &[FigureHintDoc]) -> Vec<Value> {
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

pub(super) fn participants_of(raw: &Value) -> Value {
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
