use super::*;
use std::collections::BTreeSet;

pub(super) fn cosmetic(issue: &str) -> bool {
    issue.starts_with("Còn ký hiệu khoảng tin cậy") || issue.starts_with("Dùng I² thay")
}
pub(super) fn restore_conclusion(content: &mut Value) {
    let summary = jsonx::get_str(&content["conclusion"], "summary");
    if matches!(summary.trim(), "" | "Không nêu trong bài") {
        let line = jsonx::get_str(&content["quickRead"], "readyForPt").trim();
        if !line.is_empty() && content["conclusion"].is_object() {
            content["conclusion"]["summary"] = json!(line);
        }
    }
}
pub(super) fn classify(
    v: &mut crate::research::verifier::Verification,
    warnings: &mut Vec<String>,
) {
    v.issues.retain(|issue| {
        if cosmetic(issue) {
            warnings.push(format!("Trình bày: {issue}"));
            false
        } else {
            true
        }
    });
    v.passed = v.issues.is_empty();
}

// A repair may replace only entire top-level fields selected by the verifier.
// Fall back to a full rewrite for errors that span several unspecified fields.
pub(super) fn fields(issues: &[String]) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    for s in issues {
        if s.starts_with("Nội dung bị lặp lại") {
            keys.insert("mainResults".into());
            if !issues.iter().any(|s| s.starts_with("mainResults cần gộp")) {
                keys.insert("quickRead".into());
            }
        } else if s.contains("kết luận của tác giả") {
            keys.extend(["authorsConclusion".into(), "authorsView".into()]);
        } else if s.contains("Thiếu mục hạn chế") {
            keys.extend(["limitations".into(), "limitationsStructured".into()]);
        } else {
            let path = s.strip_prefix("Thiếu ").unwrap_or(s);
            let path = if path.starts_with("Số ") {
                path.split_once(" ở ").map(|(_, tail)| tail).unwrap_or(path)
            } else {
                path
            };
            let field = path.split([' ', '.', '[', ':']).next().unwrap_or("");
            if !matches!(
                field,
                "application"
                    | "practicalTakeaways"
                    | "quickRead"
                    | "selfCheck"
                    | "glossary"
                    | "mainResults"
                    | "secondaryResults"
                    | "tldr"
                    | "participants"
                    | "intervention"
                    | "design"
                    | "figures"
                    | "resultsOverview"
                    | "outcomes"
                    | "mechanism"
                    | "conclusion"
                    | "measurementNote"
                    | "studyType"
                    | "researchQuestion"
                    | "evidenceAxes"
                    | "limitations"
                    | "limitationsStructured"
            ) {
                return BTreeSet::new();
            }
            keys.insert(field.to_owned());
        }
    }
    keys
}
pub(super) fn instructions(
    prompt: &mut String,
    previous: Option<&Value>,
    issues: &[String],
    fields: &BTreeSet<String>,
) {
    let Some(old) = previous else { return };
    prompt.push_str(&format!("\n\nLỖI CẦN SỬA:\n- {}\n", issues.join("\n- ")));
    if fields.is_empty() {
        prompt.push_str("Viết lại đủ cấu trúc, giữ dữ kiện đã đúng. BẢN TRƯỚC:\n");
        prompt.push_str(&jsonx::truncate_chars(&old.to_string(), 16000));
    } else {
        let mut selected: Map<String, Value> = fields
            .iter()
            .map(|key| (key.clone(), old[key].clone()))
            .collect();
        if fields.contains("mainResults")
            && old["mainResults"].as_array().is_some_and(|rows| {
                rows.iter()
                    .all(|r| jsonx::get_str(r, "plainMeaning") == "Không nêu trong bài")
            })
        {
            selected.insert("mainResults".into(), json!([]));
            prompt.push_str("Chưa có mainResults hoàn chỉnh. Viết mới 3–6 mục từ results của dữ kiện, nhóm theo kết cục, mỗi mục có finding, numbers, plainMeaning, certainty, page, quote, claimType. Không lặp các dòng dữ kiện riêng lẻ.\n");
        }
        prompt.push_str(&format!("SỬA TỪNG TRƯỜNG: Chỉ trả JSON với các khóa sau: {fields:?}. Mỗi khóa phải là toàn bộ nội dung đã sửa, đủ số mục và đúng kiểu như mẫu. Không trả lại phần khác. Giá trị cũ:\n{}",Value::Object(selected)));
    }
}
pub(super) fn merge(previous: Option<&Value>, patch: Value, fields: &BTreeSet<String>) -> Value {
    let Some(old) = previous.filter(|_| !fields.is_empty()) else {
        return patch;
    };
    let mut merged = old.clone();
    for k in fields {
        if let Some(v) = patch.get(k).filter(|v| !v.is_null()) {
            merged[k] = v.clone();
        }
    }
    merged
}
pub(super) fn prefer(before: &[String], after: &[String]) -> bool {
    let cost = |issues: &[String]| {
        issues
            .iter()
            .map(|s| {
                if s.starts_with("Số ")
                    || s.contains("đơn vị của")
                    || s.contains("sai đơn vị")
                    || s.contains("dấu và cặp")
                    || s.contains("ngược với bài")
                    || s.contains("n = 0")
                    || s.starts_with("participants.")
                {
                    100
                } else {
                    1
                }
            })
            .sum::<usize>()
    };
    cost(after) < cost(before)
}
#[test]
fn repair_cannot_overwrite_valid_fields() {
    let keys = fields(&[
        "application thiếu supported".into(),
        "Thiếu mục hạn chế".into(),
        "Số 17 ở quickRead.lines[0] không khớp".into(),
    ]);
    assert_eq!(keys.len(), 4);
    let grouped = fields(&[
        "mainResults cần gộp theo kết cục".into(),
        "Nội dung bị lặp lại giữa các mục.".into(),
        "Thiếu kết luận của tác giả".into(),
    ]);
    assert_eq!(grouped.len(), 3);
    assert!(grouped.contains("mainResults"));
    let out = merge(
        Some(&json!({"tldr":"ok"})),
        json!({"application":{"supported":["a"]},"tldr":"wrong"}),
        &keys,
    );
    assert_eq!(out["tldr"], "ok");
    assert_eq!(out["application"]["supported"][0], "a");
    assert!(!prefer(
        &["application".into(), "selfCheck".into()],
        &["Số 37 ở tldr".into()]
    ));
}
