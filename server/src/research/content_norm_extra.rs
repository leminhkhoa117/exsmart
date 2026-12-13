//! Chuan hoa glossary + self-check cua ban tom tat (tach tu content_norm.rs).

use serde_json::{json, Value};

use crate::ai::jsonx;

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
