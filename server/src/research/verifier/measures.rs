use super::*;
use regex::Regex;
use std::{
    collections::{BTreeSet, HashMap},
    sync::LazyLock,
};

// Compare the number *with* its unit. An isolated digit occurring elsewhere
// in the study (including a reference number) cannot validate a dose.
static UNIT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
    r"(?i)([0-9]+(?:[.,][0-9]+)?)\s*(cm\s*h[2₂]o|mmhg|mg|kg|mcg|µg|μg|nấc|đơn vị|units?|clicks?|settings?)\b"
).unwrap()
});
static SAMPLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bn\s*=\s*0\b").unwrap());
static STAT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"([0-9]+(?:[.,][0-9]+)?)\s*(?:±|\+/-)\s*([0-9]+(?:[.,][0-9]+)?)").unwrap()
});
static STRIDE_RATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bstrides?\s*(?:per\s+|/\s*)breath\b").unwrap());
static STEP_RATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bsteps?\s*(?:per\s+|/\s*)breath\b").unwrap());
static STEPS_AS_RATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:\d+(?:[.,]\d+)?(?:\s*:\s*\d+)?|hai|ba|bốn|số)\s+bước(?: chân)?\s*(?:/|cho|mỗi|trên|một|tương ứng|với)[^.;\n]{0,22}thở").unwrap()
});
fn unit(s: &str) -> String {
    match s.to_lowercase().as_str() {
        "nấc" | "đơn vị" | "unit" | "units" | "click" | "clicks" | "setting" | "settings" => {
            "nấc".into()
        }
        "µg" | "μg" | "mcg" => "mcg".into(),
        s => s.replace('₂', "2").replace(' ', ""),
    }
}
fn sign(text: &str, start: usize) -> bool {
    let left = text[..start].trim_end();
    left.strip_suffix(['−', '-', '–'])
        .is_some_and(|before| !before.trim_end().ends_with(|c: char| c.is_ascii_digit()))
}
fn pairs(text: &str) -> impl Iterator<Item = (String, String)> + '_ {
    UNIT.captures_iter(text)
        .map(|c| (normalize_number(&c[1]), unit(&c[2])))
}
fn stats(text: &str) -> impl Iterator<Item = (String, String, bool)> + '_ {
    STAT.captures_iter(text).map(|c| {
        (
            normalize_number(&c[1]),
            normalize_number(&c[2]),
            sign(text, c.get(1).unwrap().start()),
        )
    })
}
pub(super) fn check(content: &Value, facts: &Value, source: &str, issues: &mut Vec<String>) {
    let mut units: HashMap<String, BTreeSet<String>> = HashMap::new();
    let mut evidence = source.to_owned();
    if source.trim().is_empty() {
        evidence = facts.to_string();
    }
    for (n, u) in pairs(&evidence) {
        units.entry(n).or_default().insert(u);
    }
    let known: HashSet<_> = stats(&evidence).collect();
    let strides = STRIDE_RATE.is_match(&evidence);
    let mixed = strides && STEP_RATE.is_match(&evidence);
    let effects = |s: &str| {
        static EFFECT: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(
                r"(?i)\b(SMD|MD|Hedges.g|Cohen.s d)\s*[=:]?\s*([−–+-]?)\s*([0-9]+[.,][0-9]+)",
            )
            .unwrap()
        });
        EFFECT
            .captures_iter(s)
            .map(|c| {
                (
                    c[1].to_lowercase(),
                    normalize_number(&c[3]),
                    matches!(&c[2], "−" | "-" | "–"),
                )
            })
            .collect::<HashSet<_>>()
    };
    let signed = effects(&evidence);
    let technical = format!("{} {}", content["intervention"], content["design"]);
    static RELATIVE_LOAD: LazyLock<Regex> =
        LazyLock::new(|| regex::Regex::new(r"(?i)\d+\s*%\s*(?:of\s*)?1[- ]?rm\b").unwrap());
    let description = technical.to_lowercase();
    if RELATIVE_LOAD.is_match(&evidence)
        && !description.contains('%')
        && !description.contains("phần trăm")
        && ["không nêu", "chưa rõ", "không rõ"]
            .iter()
            .any(|s| description.contains(s))
    {
        push_issue(issues,"intervention: nguồn có tải theo % 1-RM. Xem sourceChecks, xác định tải thực tập, số hiệp, lần và thời gian nghỉ. Phân biệt với kiểm tra ban đầu.".into());
    }
    if evidence.contains("Day 1")
        && evidence.contains("Day 2")
        && description.contains("thứ tự")
        && (description.contains("không nêu") || description.contains("không rõ"))
    {
        push_issue(issues,"design: nguồn có Day 1 và Day 2. Đối chiếu sourceChecks để nêu thứ tự và khoảng cách giữa buổi nếu có, không suy ra ngẫu nhiên hóa.".into());
    }
    let tech_units: HashSet<_> = pairs(&technical).collect();
    let n = content["participants"]["n"].as_i64();
    if let (Some(n), Some(total)) = (n, facts["study"]["participants"]["n"].as_i64()) {
        if total > 0 && n != total {
            push_issue(issues,format!("participants.n = {n} khác tổng {total} trong dữ kiện; đối chiếu tổng mẫu với từng nhóm."));
        }
    }
    walk_strings_with_path(content, "", &mut |s, path| {
        if path.ends_with(".quote") || path.starts_with("figures[") {
            return;
        }
        if SAMPLE.is_match(s) {
            push_issue(
                issues,
                format!("{path}: không ghi n = 0 khi chưa rõ cỡ mẫu."),
            );
        }
        if strides && STEPS_AS_RATE.is_match(s) && !(mixed && s.to_lowercase().contains("sải")) {
            let reason = if mixed {
                "Bài có cả stride (chu kỳ sải) lẫn step (bước chân). Phân biệt hai đơn vị, ghi chỗ không nhất quán trong mục chi tiết; bỏ tỷ lệ trong lời khuyên."
            } else {
                "Nguồn ghi strides per breath, hãy dùng chu kỳ sải chạy trên một nhịp thở. Không đổi thành bước chân hay khuyên áp tỷ lệ quan sát được."
            };
            push_issue(issues, format!("{path}: sai đơn vị tỷ lệ. {reason}"));
        }
        let plain = path == "tldr"
            || path.starts_with("quickRead")
            || path.starts_with("practicalTakeaways");
        for (kind, num, negative) in effects(s) {
            if !signed.contains(&(kind.clone(), num.clone(), negative))
                && signed.contains(&(kind.clone(), num.clone(), !negative))
            {
                push_issue(
                    issues,
                    format!(
                        "{path}: dấu của {kind} {num} ngược với bài gốc. Kiểm tra thứ tự nhóm."
                    ),
                );
            }
        }
        for (number, u) in pairs(s) {
            let Some(available) = units.get(&number) else {
                continue;
            };
            let wrong_step = u == "nấc" && available.contains("cmh2o");
            let mismatch = plain
                && tech_units
                    .iter()
                    .any(|(n, other)| n == &number && other != &u && available.contains(other));
            if !available.contains(&u)
                && (wrong_step || mismatch || (u != "nấc" && available.len() == 1))
            {
                push_issue(issues,format!("{path}: kiểm tra đơn vị của {number} {u} với nguồn ({available:?}); giữ đúng đơn vị vật lý, không đổi thành nấc thiết bị."));
            }
        }
        for (mean, sd, neg) in stats(s) {
            if known.contains(&(mean.clone(), sd.clone(), neg)) {
                continue;
            }
            // Other rows often have the same SD. Only an exact pair with
            // reversed sign is evidence of a contradiction.
            if known.contains(&(mean.clone(), sd.clone(), !neg)) {
                push_issue(issues,format!("{path}: đối chiếu dấu và cặp {}{mean} ± {sd} với PDF. Nếu chưa xác minh, bỏ con số và nêu giới hạn.",if neg{"−"}else{""}));
            }
        }
    });
}

#[test]
fn respect_table_columns_and_stride_units() {
    use serde_json::json;
    let mut issues = Vec::new();
    let source = "3:1 strides per breath. Height 178.3 ± 4.77; pressure 15.16 4.77.";
    check(
        &json!({"tldr":"3 chu kỳ sải cho mỗi nhịp thở. 15.16 ± 4.77."}),
        &Value::Null,
        source,
        &mut issues,
    );
    assert!(issues.is_empty());
    for bad in [
        "3 bước chân cho 1 nhịp thở",
        "3:1 bước/thở",
        "số bước chân trên mỗi nhịp thở",
    ] {
        issues.clear();
        check(&json!({"tldr":bad}), &Value::Null, source, &mut issues);
        assert_eq!(issues.len(), 1);
    }
    let source = format!("{source} In discussion: 3:1 step per breath.");
    issues.clear();
    check(
        &json!({"mainResults":[{"numbers":"3:1 bước trên nhịp thở"}]}),
        &Value::Null,
        &source,
        &mut issues,
    );
    assert_eq!(issues.len(), 1);
}

#[test]
fn consistency_is_not_digit_membership() {
    use serde_json::json;
    let source = "After 10 cmH2O (1 unit) the result was −12.7 ± 4.5%. Other 21.2%.";
    let mut issues = Vec::new();
    let mut c = json!({"intervention":"10 cmH₂O (1 nấc)","tldr":"Tăng 10 đơn vị", "mainResults":[{"numbers":"12,7 ± 4,5%"}]});
    check(&c, &Value::Null, source, &mut issues);
    assert_eq!(issues.len(), 2);
    issues.clear();
    c["tldr"] = json!("Thêm 1 nấc.");
    c["mainResults"][0]["numbers"] = json!("−12,7 ± 4,5%");
    check(&c, &Value::Null, source, &mut issues);
    assert!(issues.is_empty());
    check(
        &json!({"mainResults":[{"numbers":"SMD = 0,31"}]}),
        &Value::Null,
        "SMD = −0.31",
        &mut issues,
    );
    assert_eq!(issues.len(), 1);
}
