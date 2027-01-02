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
        if explanation.is_empty() {
            continue;
        }
        let mut aliases = match item.get("aliases") {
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
        let en = [en.as_str(), vi.as_str()]
            .into_iter()
            .find(|s| !s.is_empty())
            .or_else(|| aliases.first().map(String::as_str))
            .unwrap_or("")
            .to_owned();
        if en.is_empty() {
            continue;
        }
        let vi = if vi.is_empty() { en.clone() } else { vi };
        aliases.extend([en.clone(), vi.clone()]);
        let mut seen = std::collections::HashSet::new();
        aliases.retain(|s| s.chars().count() >= 3 && seen.insert(s.to_lowercase()));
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

pub(super) fn backfill_takeaways(
    raw: &Value,
    application: &Value,
    mut list: Vec<String>,
) -> Vec<String> {
    let sources = [
        application.get("supported").and_then(|v| v.as_array()),
        application.get("hypothesis").and_then(|v| v.as_array()),
        raw.pointer("/quickRead/lines").and_then(|v| v.as_array()),
    ];
    for arr in sources.into_iter().flatten() {
        for text in arr.iter().filter_map(|v| v.as_str()) {
            if list.len() >= 4 {
                break;
            }
            let t = text.trim();
            if !t.is_empty() && !list.iter().any(|x| x.trim().eq_ignore_ascii_case(t)) {
                list.push(t.to_string());
            }
        }
    }
    list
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

fn label_of(text: &str) -> &str {
    text.trim().trim_end_matches(['.', ':']).trim_end()
}

pub(super) fn has_caption(label: &str, text: &str) -> bool {
    let text = label_of(text);
    !text.is_empty() && text.to_lowercase() != label_of(label).to_lowercase()
}

pub(super) fn normalize_figures(v: Option<&Value>, hints: &[FigureHintDoc]) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    if let Some(arr) = v.and_then(|x| x.as_array()) {
        for item in arr {
            let label = label_of(jsonx::get_str(item, "label"));
            if label.is_empty()
                || !["title", "caption", "explanation"]
                    .iter()
                    .any(|key| has_caption(label, jsonx::get_str(item, key)))
                || !seen.insert(label.to_lowercase())
            {
                continue;
            }
            let kind_raw = jsonx::get_str(item, "kind");
            out.push(json!({
                "label": label,
                "kind": if kind_raw == "table" { "table" } else { "figure" },
                "title": jsonx::get_str(item, "title"),
                "caption": jsonx::get_str(item, "caption"),
                "explanation": jsonx::get_str(item, "explanation"),
                "whatToLookFor": jsonx::get_str(item, "whatToLookFor"),
                "page": jsonx::get_i64(item, "page").max(0),
            }));
            if out.len() == 12 {
                return out;
            }
        }
    }
    for hint in hints {
        let label = label_of(&hint.label);
        if !label.is_empty()
            && has_caption(label, &hint.caption)
            && seen.insert(label.to_lowercase())
        {
            out.push(json!({
                "label": label,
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
            "n": n.as_i64().filter(|n| *n>0),
            "description": "Không nêu trong bài",
        }),
        Some(Value::Object(obj)) => {
            let d = obj
                .get("description")
                .and_then(|x| x.as_str())
                .unwrap_or("");
            json!({
                "n": obj.get("n").and_then(|x| x.as_i64()).filter(|n| *n>0),
                "description": if d.trim().is_empty() { "Không nêu trong bài" } else { d },
            })
        }
        _ => json!({ "n": null, "description": "Không nêu trong bài" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_total_is_not_zero() {
        for p in [
            json!(0),
            json!({"n":-1}),
            json!(null),
            json!({"n":0,"description":"Người lớn"}),
        ] {
            assert!(participants_of(&json!({"participants":p}))["n"].is_null());
        }
        assert_eq!(participants_of(&json!({"participants":{"n":14}}))["n"], 14);
    }

    #[test]
    fn glossary_accepts_local_names_and_aliases() {
        let raw = json!([
            {"vi":"Khối nạc","aliases":["LBM","lbm","x"],"meaning":"Định nghĩa"},
            {"aliases":"DEXA; DXA","definition":"Phép đo"},
            {"en":"I²","vi":"Độ không đồng nhất","explanation":"Chỉ số"},
            {"en":"missing"}
        ]);
        let items = normalize_glossary(Some(&raw));
        assert_eq!(items.len(), 3);
        assert_eq!(items[0]["en"], "Khối nạc");
        assert_eq!(items[0]["aliases"], json!(["LBM", "Khối nạc"]));
        assert_eq!(items[1]["en"], "DEXA");
        assert_eq!(items[2]["en"], "I²");
    }

    #[test]
    fn skips_label_only_captions_and_duplicates() {
        let raw = json!([
            {"label":"Figure 1", "caption":"Figure 1."},
            {"label":"Figure 2.", "explanation":"So sánh giữa nhóm"},
            {"label":"Figure 2", "title":"So sánh"}
        ]);
        let hints = ["Figure 1.", "Figure 2.", "Table 1."].map(|label| FigureHintDoc {
            label: label.into(),
            caption: if label == "Figure 1." {
                label
            } else {
                "Mẫu nghiên cứu"
            }
            .into(),
            ..Default::default()
        });
        let items = normalize_figures(Some(&raw), &hints);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0]["label"], "Figure 2");
        assert_eq!(items[1]["label"], "Table 1");
    }
}
