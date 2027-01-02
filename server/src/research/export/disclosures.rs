use crate::ai::jsonx;
use serde_json::Value;

pub(super) fn append(lines: &mut Vec<String>, content: &Value, source: &str) {
    let signals = &content["benefitSignals"];
    let mut notes = Vec::new();
    for text in [
        jsonx::get_str(content, "conflictOfInterest"),
        jsonx::get_str(signals, "statement"),
    ] {
        let text = text.trim();
        if !matches!(text, "" | "Không nêu trong bài" | "...")
            && !text.starts_with("[Dữ kiện] Bài có dấu hiệu")
            && !notes.iter().any(|s| s == text)
        {
            notes.push(text.to_string());
        }
    }
    for flag in signals["flags"].as_array().into_iter().flatten() {
        let text = jsonx::get_str(flag, "text").trim();
        if text.is_empty() || notes.iter().any(|s| s == text) {
            continue;
        }
        let page = jsonx::get_i64(flag, "page");
        let note = if page > 0 {
            format!("(trang {page}) {text}")
        } else {
            text.to_string()
        };
        if !notes.contains(&note) {
            notes.push(note);
        }
    }
    if notes.is_empty() {
        for section in source.split("[[page ") {
            let Some((page, body)) = section.split_once("]]") else {
                continue;
            };
            let Ok(page) = page.parse::<usize>() else {
                continue;
            };
            let normalized = body
                .replace("-\n", "")
                .to_ascii_lowercase()
                .replace('ﬂ', "fl")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if [
                "conflict of interest",
                "conflicts of interest",
                "competing interests",
                "funding:",
            ]
            .iter()
            .any(|key| normalized.contains(key))
            {
                notes.push(format!(
                    "Chưa tóm tắt được công bố này. Xem trang {page} của PDF gốc."
                ));
                break;
            }
        }
    }
    if !notes.is_empty() {
        lines.push("## Xung đột lợi ích / tài trợ".into());
        lines.extend(notes.into_iter().map(|s| format!("- {s}")));
        lines.push(String::new());
    }
}

#[test]
fn use_page_backed_disclosures_instead_of_placeholder() {
    let mut lines = Vec::new();
    append(
        &mut lines,
        &serde_json::json!({"conflictOfInterest":"Không nêu trong bài","benefitSignals":{"flags":[{"page":4,"text":"Không có tài trợ."}]}}),
        "",
    );
    assert_eq!(lines[1], "- (trang 4) Không có tài trợ.");
    lines.clear();
    append(
        &mut lines,
        &Value::Null,
        "[[page 12]]\nConﬂicts of interest",
    );
    assert!(lines[1].contains("trang 12"));
}
