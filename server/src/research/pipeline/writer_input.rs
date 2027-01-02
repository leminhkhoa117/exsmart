use super::{json, jsonx, Map, Value};

// Giữ thông tin ở bảng và phần kết quả cùng nguồn riêng, không cộng n giữa các đoạn.
pub(super) fn collect_details(acc: &mut Map<String, Value>, next: &Value) {
    let Some(study) = next.get("study").and_then(Value::as_object) else {
        return;
    };
    let Some(rows) = acc
        .entry("studyDetails")
        .or_insert_with(|| json!([]))
        .as_array_mut()
    else {
        return;
    };
    for key in [
        "design",
        "participants",
        "duration",
        "intervention",
        "comparator",
        "measurement",
    ] {
        let Some(item) = study.get(key) else { continue };
        let reference = item.get("description").unwrap_or(item);
        if !jsonx::get_str(reference, "value").trim().is_empty() {
            let row = json!({"field":key,"ref":reference});
            if !rows.contains(&row) {
                rows.push(row);
            }
        }
    }
}

// Cắt theo bản ghi hoàn chỉnh; giữ các ước lượng gộp đã được đưa lên đầu.
pub(super) fn writer_facts(facts: &Value, budget: usize) -> String {
    let mut text = facts.to_string();
    if text.chars().count() <= budget {
        return text;
    }
    let mut data = facts.clone();
    for path in [
        "/glossaryCandidates",
        "/study/outcomes",
        "/results",
        "/authors/interpretations",
        "/studyDetails",
    ] {
        let Some(items) = data.pointer_mut(path).and_then(Value::as_array_mut) else {
            continue;
        };
        let mut size = text.chars().count();
        while size > budget && items.len() > 1 {
            if let Some(last) = items.pop() {
                size = size.saturating_sub(last.to_string().chars().count() + 1);
            }
        }
        text = data.to_string();
        if text.chars().count() <= budget {
            break;
        }
    }
    text
}

#[test]
fn writer_keeps_later_sample_details_and_complete_records() {
    let mut facts = json!({"results":[{"note":"gộp"},{"note":"x".repeat(2000)}]});
    for (page, value) in [(1, "Người lớn"), (5, "Đa số là nữ")] {
        super::merge_facts(
            &mut facts,
            &json!({"study":{"participants":{"description":{"page":page,"value":value}}}}),
        );
    }
    let output: Value = serde_json::from_str(&writer_facts(&facts, 800)).unwrap();
    assert_eq!(output["studyDetails"][1]["ref"]["page"], 5);
    assert_eq!(output["studyDetails"][1]["ref"]["value"], "Đa số là nữ");
    assert_eq!(output["results"], json!([{"note":"gộp"}]));
}
