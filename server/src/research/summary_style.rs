//! Chuan hoa van phong ban tom tat (ky hieu thong ke, viet tat) va kiem tra chat luong dien dat.

use std::collections::HashSet;
use std::sync::OnceLock;

use regex::Regex;
use serde_json::{Map, Value};

struct Patterns {
    ci_symbols: Regex,
    ci_range: Regex,
    i2: Regex,
    ci_artifact: Regex,
    p_sci: Regex,
}

fn patterns() -> &'static Patterns {
    static PATTERNS: OnceLock<Patterns> = OnceLock::new();
    PATTERNS.get_or_init(|| Patterns {
        ci_symbols: Regex::new(r"(?i)(?:95\s*%\s*(?:IC|CI)\b|\b(?:IC|CI)\s*(?:95\s*%|95%))")
            .expect("ci_symbols regex"),
        ci_range: Regex::new(
            r"(?i)(KTC\s*95\s*%)(\s*[:=,]?\s*)([−+-]?\d+(?:[.,]\d+)?)\s*(?:a|to|đến|–|—|-)\s*([−+-]?\d+(?:[.,]\d+)?)",
        )
        .expect("ci_range regex"),
        i2: Regex::new(r"(?i)(?:\bI\s*\^\s*2\b|\bI2\b)").expect("i2 regex"),
        ci_artifact: Regex::new(
            r"(?i)(?:95\s*%\s*(?:IC|CI)\b|\b(?:IC|CI)\s*95\s*%|KTC\s*95%[^0-9]{0,8}\d+(?:[.,]\d+)?\s+a\s+\d)",
        )
        .expect("ci_artifact regex"),
        p_sci: Regex::new(r"(?i)\bp\s*[=≈<]\s*\d+(?:[.,]\d+)?\s*(?:×|x|X)\s*10")
            .expect("p_sci regex"),
    })
}

/// Chuan hoa cac ky hieu nguon hay bi chep nguyen (IC/CI, "a", I2).
pub fn normalize_text(text: &str) -> String {
    let p = patterns();
    let mut out = p.ci_symbols.replace_all(text, "KTC 95%").into_owned();
    out = p
        .ci_range
        .replace_all(&out, "${1}${2}${3}–${4}")
        .into_owned();
    p.i2.replace_all(&out, "I²").into_owned()
}

fn normalize_value(value: &mut Value, skip: &[&str]) {
    match value {
        Value::String(s) => {
            let next = normalize_text(s);
            if next != *s {
                *s = next;
            }
        }
        Value::Array(arr) => {
            for item in arr {
                normalize_value(item, skip);
            }
        }
        Value::Object(obj) => {
            for (key, item) in obj.iter_mut() {
                if key == "quote" || skip.contains(&key.as_str()) {
                    continue;
                }
                normalize_value(item, skip);
            }
        }
        _ => {}
    }
}

/// Chuan hoa value trong facts (khong sua quote/metadata de giu audit).
pub fn normalize_facts(facts: &mut Value) {
    normalize_value(facts, &["metadata"]);
}

/// Chuan hoa cac field prose cua content truoc khi kiem chung.
pub fn normalize_content(content: &mut Map<String, Value>) {
    for (key, value) in content.iter_mut() {
        if ["metadata", "verification", "confidence"].contains(&key.as_str()) {
            continue;
        }
        normalize_value(value, &[]);
    }
}

pub(crate) fn collect_rom_percents(value: &Value, out: &mut HashSet<String>) {
    static ROM_RE: OnceLock<Regex> = OnceLock::new();
    let re = ROM_RE.get_or_init(|| {
        Regex::new(
            r"(?i)\b(?:ROM|tỉ\s+số\s+trung\s+bình|ratio\s+of\s+means)\s*[:=]?\s*(\d+(?:[.,]\d+)?)",
        )
        .expect("rom regex")
    });
    match value {
        Value::String(text) => {
            for cap in re.captures_iter(text) {
                let Some(raw) = cap.get(1) else { continue };
                let Ok(ratio) = raw.as_str().replace(',', ".").parse::<f64>() else {
                    continue;
                };
                if ratio <= 0.0 {
                    continue;
                }
                let pct = ((ratio - 1.0) * 100.0).abs();
                let rounded = (pct * 10.0).round() / 10.0;
                if (rounded - rounded.round()).abs() < 1e-9 {
                    out.insert(format!("{:.0}", rounded.round()));
                } else {
                    out.insert(format!("{:.1}", rounded));
                }
            }
        }
        Value::Array(arr) => {
            for item in arr {
                collect_rom_percents(item, out);
            }
        }
        Value::Object(obj) => {
            for item in obj.values() {
                collect_rom_percents(item, out);
            }
        }
        _ => {}
    }
}

fn parse_p_value(text: &str) -> Option<f64> {
    static P_RE: OnceLock<Regex> = OnceLock::new();
    let re = P_RE.get_or_init(|| {
        Regex::new(r"(?i)(\d+(?:[.,]\d+)?)\s*(?:x\s*10\s*\^?\s*(-?\s*\d+))?").expect("p regex")
    });
    let cleaned: String = text
        .chars()
        .map(|c| match c {
            '−' | '–' | '—' | '⁻' => '-',
            '×' => 'x',
            '⁰' => '0',
            '¹' => '1',
            '²' => '2',
            '³' => '3',
            '⁴' => '4',
            '⁵' => '5',
            '⁶' => '6',
            '⁷' => '7',
            '⁸' => '8',
            '⁹' => '9',
            _ => c,
        })
        .collect();
    let cap = re.captures(&cleaned)?;
    let base = cap.get(1)?.as_str().replace(',', ".").parse::<f64>().ok()?;
    if let Some(exp_match) = cap.get(2) {
        let exp_clean: String = exp_match
            .as_str()
            .chars()
            .filter(|c| *c != ' ' && *c != '^')
            .collect();
        let exp = exp_clean.parse::<i32>().ok()?;
        Some(base * 10f64.powi(exp))
    } else {
        Some(base)
    }
}

fn collect_p_values(value: &Value, out: &mut Vec<f64>) {
    match value {
        Value::Object(obj) => {
            for (key, item) in obj {
                if key.eq_ignore_ascii_case("p")
                    || key.eq_ignore_ascii_case("pValue")
                    || key.eq_ignore_ascii_case("p_value")
                {
                    let text = item
                        .as_str()
                        .or_else(|| item.get("value").and_then(|v| v.as_str()));
                    if let Some(text) = text {
                        if let Some(parsed) = parse_p_value(text) {
                            out.push(parsed);
                        }
                    }
                }
                collect_p_values(item, out);
            }
        }
        Value::Array(arr) => {
            for item in arr {
                collect_p_values(item, out);
            }
        }
        _ => {}
    }
}

pub(crate) fn min_fact_p_value(facts: &Value) -> Option<f64> {
    let mut values = Vec::new();
    collect_p_values(facts, &mut values);
    values
        .into_iter()
        .filter(|v| v.is_finite() && *v >= 0.0 && *v <= 1.0)
        .fold(None, |acc: Option<f64>, v| {
            Some(acc.map_or(v, |current| current.min(v)))
        })
}

pub(crate) fn is_p_threshold_allowed(token: &str, context: &str, min_p: Option<f64>) -> bool {
    let Some(min_p) = min_p else { return false };
    let Ok(threshold) = token.parse::<f64>() else {
        return false;
    };
    if !(threshold > 0.0 && threshold <= 0.05) || min_p > threshold + 1e-12 {
        return false;
    }
    let lower = context.to_lowercase().replace(',', ".");
    let chars: Vec<char> = lower.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == 'p' && (i == 0 || !chars[i - 1].is_alphanumeric()) {
            let mut j = i + 1;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            if j < chars.len() && (chars[j] == '<' || chars[j] == '≤') {
                if chars[j] == '<' && j + 1 < chars.len() && chars[j + 1] == '=' {
                    j += 2;
                } else {
                    j += 1;
                }
                while j < chars.len() && chars[j].is_whitespace() {
                    j += 1;
                }
                let mut num = String::new();
                while j < chars.len() && (chars[j].is_ascii_digit() || chars[j] == '.') {
                    num.push(chars[j]);
                    j += 1;
                }
                if num
                    .parse::<f64>()
                    .map(|v| (v - threshold).abs() < 1e-12)
                    .unwrap_or(false)
                {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

const TLDR_ABBRS: [(&str, &str, &str); 11] = [
    ("PPS", r"\bPPS\b", "bổ sung đạm thực vật (PPS)"),
    ("WPS", r"\bWPS\b", "bổ sung đạm whey (WPS)"),
    ("LBM", r"\bLBM\b", "khối lượng nạc (LBM)"),
    ("BFM", r"\bBFM\b", "khối lượng mỡ cơ thể (BFM)"),
    (
        "DEXA",
        r"\bDEXA\b",
        "đo hấp thụ tia X năng lượng kép (DEXA)",
    ),
    ("KTC", r"\bKTC\b", "khoảng tin cậy 95% (KTC 95%)"),
    ("IMT", r"\bIMT\b", "huấn luyện cơ hít vào (IMT)"),
    ("MIP", r"\bMIP\b", "áp lực hít vào tối đa (MIP)"),
    ("ROM", r"\bROM\b", "tỉ số trung bình (ROM)"),
    (
        "VO2max",
        r"\bVO\s*2\s*max\b",
        "mức tiêu thụ oxy tối đa (VO2max)",
    ),
    ("PT", r"\bPT\b", "huấn luyện viên cá nhân (PT)"),
];

fn abbrev_defined(tldr: &str, pattern: &str) -> bool {
    if let Ok(re) = Regex::new(&format!(
        r"(?i)\([^()]{{0,90}}(?:{pattern})[^()]{{0,120}}\)"
    )) {
        if re.is_match(tldr) {
            return true;
        }
    }
    if let Ok(re) = Regex::new(&format!(r"(?i)(?:{pattern})\s*\(([^()]{{2,90}})\)")) {
        for cap in re.captures_iter(tldr) {
            if let Some(inner) = cap.get(1) {
                let letters = inner.as_str().chars().filter(|c| c.is_alphabetic()).count();
                if letters >= 3 {
                    return true;
                }
            }
        }
    }
    false
}

fn tldr_word_count(tldr: &str) -> usize {
    tldr.split_whitespace().count()
}

/// Cac loi chat luong dien dat can sua o vong verify/repair.
pub fn style_issues(content: &Value) -> Vec<String> {
    let mut issues: Vec<String> = Vec::new();
    let p = patterns();

    fn collect_prose<'a>(value: &'a Value, key: Option<&str>, out: &mut Vec<&'a str>) {
        match value {
            Value::String(s) => {
                if key != Some("quote") {
                    out.push(s);
                }
            }
            Value::Array(arr) => {
                for item in arr {
                    collect_prose(item, None, out);
                }
            }
            Value::Object(obj) => {
                for (k, v) in obj {
                    if ["metadata", "verification", "confidence", "glossary"].contains(&k.as_str())
                    {
                        continue;
                    }
                    collect_prose(v, Some(k.as_str()), out);
                }
            }
            _ => {}
        }
    }

    let mut strings: Vec<&str> = Vec::new();
    collect_prose(content, None, &mut strings);
    let quick = &content["quickRead"];
    let mut preview = Vec::new();
    collect_prose(quick, None, &mut preview);
    if preview
        .iter()
        .map(|s| s.split_whitespace().count())
        .sum::<usize>()
        > 110
        || preview
            .iter()
            .flat_map(|s| s.split_whitespace())
            .any(|word| {
                matches!(
                    word.trim_matches(|c: char| !c.is_alphanumeric()),
                    "SMD" | "KTC" | "I²" | "RCT" | "CI" | "GRADE"
                )
            })
    {
        issues.push("quickRead: viết 4 câu và một lời khuyên dưới 100 từ tổng cộng, không ký hiệu thống kê hoặc viết tắt.".into());
    }
    if let Some(terms) = content["glossary"].as_array() {
        for term in terms {
            collect_prose(term, None, &mut strings);
        }
    }
    if strings.iter().any(|s| {
        let lower = s.to_lowercase();
        [
            "chỉ nên hứa",
            "có thể hứa",
            "đảm bảo mọi học viên",
            "bảo đảm mọi học viên",
        ]
        .iter()
        .any(|phrase| {
            lower.match_indices(phrase).any(|(i, _)| {
                !["không", "chưa", "đừng"]
                    .iter()
                    .any(|neg| lower[..i].trim_end().ends_with(neg))
                    && !lower[i + phrase.len()..]
                        .trim_start()
                        .starts_with("theo dõi")
            })
        })
    }) {
        issues.push(
            "Không hứa kết quả cho cá nhân, kể cả lợi ích nhỏ; nêu điều có thể theo dõi.".into(),
        );
    }
    if strings.iter().any(|s| {
        let s = s.to_lowercase();
        [
            "quanh 0 nghĩa là hai nhóm tương đương",
            "gần 0 nghĩa là hai nhóm tương đương",
            "gần 0 cho thấy hai nhóm tương đương",
            "không có ý nghĩa thống kê nghĩa là hai nhóm tương đương",
        ]
        .iter()
        .any(|phrase| s.contains(phrase))
    }) {
        issues.push("Sửa cả chú giải: ước lượng gần 0 hoặc thiếu ý nghĩa thống kê không chứng minh tương đương.".into());
    }
    if strings.iter().any(|text| p.ci_artifact.is_match(text)) {
        issues.push(
            "Còn ký hiệu khoảng tin cậy chưa chuẩn hóa; dùng dạng 'KTC 95%' và gạch nối giữa hai đầu mút."
                .to_string(),
        );
    }
    if strings.iter().any(|text| p.i2.is_match(text)) {
        issues.push("Dùng I² thay cho I2.".to_string());
    }

    let tldr = content
        .get("tldr")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let words = tldr_word_count(tldr);
    if words > 480 {
        issues.push(format!(
            "tldr quá dài ({words} từ); viết 260–320 từ, 4 đoạn ngắn."
        ));
    } else if words < 240 {
        issues.push(format!(
            "tldr quá ngắn ({words} từ); cần 260–320 từ, 4 đoạn giải thích kết quả, giới hạn và ý nghĩa thực hành."
        ));
    }
    if p.p_sci.is_match(tldr) {
        issues.push(
            "tldr dùng p-value dạng lũy thừa quá chi tiết; viết p < 0.001 khi p rất nhỏ."
                .to_string(),
        );
    }
    let normalized = tldr.replace('₂', "2");
    for (abbr, pattern, hint) in TLDR_ABBRS {
        let used = Regex::new(&format!("(?i){pattern}"))
            .map(|re| re.is_match(&normalized))
            .unwrap_or(false);
        if used && !abbrev_defined(&normalized, pattern) {
            issues.push(format!(
                "tldr dùng viết tắt {abbr} nhưng chưa mở rộng ở lần đầu; viết '{hint}'."
            ));
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn checks_quick_read_and_glossary_without_rejecting_raw_results() {
        let mut c = json!({"tldr":"từ ".repeat(260),"quickRead":{"lines":["SMD = 0.21"]},
            "glossary":[{"explanation":"SMD quanh 0 nghĩa là hai nhóm tương đương."}],
            "mainResults":[{"numbers":"SMD = 0.21"}]});
        assert_eq!(style_issues(&c).len(), 2);
        c["quickRead"]["lines"] = json!(["Lợi ích trung bình nhỏ."]);
        c["glossary"][0]["explanation"] = json!("Chưa chứng minh hai nhóm tương đương.");
        assert!(style_issues(&c).is_empty());
    }

    #[test]
    fn normalize_ci_and_i2() {
        assert_eq!(normalize_text("95% CI: −1.1 to -0.3"), "KTC 95%: −1.1–-0.3");
        assert_eq!(
            normalize_text("ROM 1.28; 95% IC 1.16 a 1.42; I2 = 75.1%"),
            "ROM 1.28; KTC 95% 1.16–1.42; I² = 75.1%"
        );
        assert_eq!(normalize_text("IC 95%, 0.69 a 0.85"), "KTC 95%, 0.69–0.85");
        assert_eq!(normalize_text("KTC 95% 0.93–1.35"), "KTC 95% 0.93–1.35");
    }

    #[test]
    fn promise_to_monitor_is_not_an_outcome() {
        for (s, count) in [
            ("Chỉ nên hứa theo dõi phản ứng.", 0),
            ("Chưa có thể hứa kết quả.", 0),
            ("Chỉ nên hứa lợi ích nhỏ.", 1),
        ] {
            assert_eq!(
                style_issues(&json!({"tldr":"từ ".repeat(260),"quickRead":{"lines":[s]}})).len(),
                count
            );
        }
    }

    #[test]
    fn normalize_content_skips_quotes_and_verification() {
        let mut obj = Map::new();
        obj.insert("tldr".into(), json!("95% IC 1.16 a 1.42"));
        obj.insert("verification".into(), json!({ "issues": ["I2"] }));
        obj.insert(
            "mainResults".into(),
            json!([{ "numbers": "95% IC 1.16 a 1.42", "quote": "95% IC 1.16 a 1.42" }]),
        );
        normalize_content(&mut obj);
        assert_eq!(obj["tldr"], "KTC 95% 1.16–1.42");
        assert_eq!(obj["verification"]["issues"][0], "I2");
        assert_eq!(obj["mainResults"][0]["numbers"], "KTC 95% 1.16–1.42");
        assert_eq!(obj["mainResults"][0]["quote"], "95% IC 1.16 a 1.42");
    }

    #[test]
    fn style_flags_undefined_abbrev_and_p_sci() {
        let content = json!({
            "tldr": "Bài này cho thấy IMT giúp tăng MIP ở vận động viên. Kết quả gộp có ý nghĩa thống kê với p = 1.4 × 10−6. VO2max chưa rõ. ROM 1.28. Cần theo dõi thêm."
        });
        let issues = style_issues(&content);
        for abbr in ["IMT", "MIP", "VO2max", "ROM"] {
            assert!(
                issues.iter().any(|i| i.contains(abbr)),
                "missing {abbr}: {issues:?}"
            );
        }
        assert!(issues.iter().any(|i| i.contains("lũy thừa")), "{issues:?}");
    }

    #[test]
    fn style_accepts_defined_abbrevs() {
        let abbreviations = TLDR_ABBRS.map(|(_, _, hint)| hint).join("; ");
        let content = json!({"tldr": format!("{abbreviations}. {}", "kết quả ".repeat(120))});
        let issues = style_issues(&content);
        assert!(issues.is_empty(), "{issues:?}");
    }

    #[test]
    fn tldr_word_bounds_are_inclusive() {
        for n in [0, 239, 240, 480, 481] {
            let issues = style_issues(&json!({"tldr": "từ ".repeat(n)}));
            assert_eq!(issues.is_empty(), (240..=480).contains(&n), "{n}");
        }
    }

    #[test]
    fn derived_rom_percents_are_collected() {
        let facts = json!({
            "results": [{
                "arms": [{ "value": "ROM 1.28" }],
                "p": "1.4 x 10^-6",
                "note": "I2 = 75.1%"
            }]
        });
        let mut derived = HashSet::new();
        collect_rom_percents(&facts, &mut derived);
        assert!(derived.contains("28"), "derived={derived:?}");

        let facts2 = json!({ "results": [{ "note": "ROM 0.76; KTC 95% 0.69–0.85" }] });
        let mut derived2 = HashSet::new();
        collect_rom_percents(&facts2, &mut derived2);
        assert!(derived2.contains("24"), "derived={derived2:?}");
    }

    #[test]
    fn p_threshold_uses_fact_p_values() {
        let facts = json!({ "results": [{ "p": "1.4 x 10^-6" }, { "p": "0,22" }] });
        let min_p = min_fact_p_value(&facts);
        assert!(min_p.unwrap() < 0.001);
        assert!(is_p_threshold_allowed("0.001", "p < 0.001", min_p));
        assert!(is_p_threshold_allowed("0.001", "p < 0,001", min_p));
        let loose = json!({ "results": [{ "p": "0.03" }] });
        assert!(!is_p_threshold_allowed(
            "0.001",
            "p < 0.001",
            min_fact_p_value(&loose)
        ));
    }

    #[test]
    fn parse_p_value_handles_exponents_and_commas() {
        let parsed = parse_p_value("1.4 × 10−6").unwrap();
        assert!((parsed - 1.4e-6).abs() < 1e-12);
        let parsed2 = parse_p_value("<0,001").unwrap();
        assert!((parsed2 - 0.001).abs() < 1e-12);
    }
}
