//! Boc JSON tu cau tra loi AI (port parseJsonLoose + repairTruncatedJson cu) va cac helper ep kieu linh hoat.

use serde_json::Value;

pub fn get_str<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(|x| x.as_str()).unwrap_or("")
}

pub fn get_f64(v: &Value, key: &str) -> f64 {
    match v.get(key) {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(s)) => s.trim().parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    }
}

pub fn get_i64(v: &Value, key: &str) -> i64 {
    match v.get(key) {
        Some(Value::Number(n)) => n
            .as_i64()
            .unwrap_or_else(|| n.as_f64().unwrap_or(0.0) as i64),
        Some(Value::String(s)) => s.trim().parse::<f64>().unwrap_or(0.0) as i64,
        _ => 0,
    }
}

/// Mang chuoi linh hoat nhu flexibleStringArray cu.
pub fn str_array(v: Option<&Value>) -> Vec<String> {
    match v {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::String(s)) => s
            .split('\n')
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|item| match item {
                Value::String(s) => {
                    let t = s.trim().to_string();
                    if t.is_empty() {
                        None
                    } else {
                        Some(t)
                    }
                }
                Value::Object(_) => {
                    let t = ["text", "claim", "value", "description", "finding"]
                        .iter()
                        .find_map(|k| item.get(*k).and_then(|x| x.as_str()))
                        .unwrap_or("");
                    if t.trim().is_empty() {
                        None
                    } else {
                        Some(t.trim().to_string())
                    }
                }
                _ => None,
            })
            .collect(),
        Some(other) => {
            let s = other.to_string();
            if s.is_empty() {
                Vec::new()
            } else {
                vec![s]
            }
        }
    }
}

/// Cat van ban theo so ky tu (dem theo char).
pub fn truncate_chars(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    let cut: String = text.chars().take(max_chars).collect();
    format!("{cut}\n\n[…văn bản đã được rút gọn do quá dài…]")
}

pub fn push_unique(list: &mut Vec<String>, item: impl Into<String>) {
    let item = item.into();
    if !item.trim().is_empty() && !list.iter().any(|x| x == &item) {
        list.push(item);
    }
}

/// Boc JSON khoi cau tra loi (ke ca khi model boc trong khoi code), sua JSON bi cat cut.
pub fn parse_json_loose(text: &str) -> Result<Value, String> {
    let fence = ['\u{60}', '\u{60}', '\u{60}'];
    let mut value = text.trim_start_matches('\u{feff}').trim().to_string();
    if let Some(rest) = value.strip_prefix(fence.as_slice()) {
        let rest = rest.strip_prefix("json").unwrap_or(rest);
        value = rest.trim().to_string();
    }
    if value.ends_with(fence.as_slice()) {
        value = value[..value.len() - 3].trim().to_string();
    }
    let start = value
        .find('{')
        .ok_or_else(|| "Không tìm thấy JSON trong câu trả lời".to_string())?;
    let end = value.rfind('}').unwrap_or(start);
    let body = if end > start {
        &value[start..=end]
    } else {
        &value[start..]
    };
    match serde_json::from_str::<Value>(body) {
        Ok(v) => Ok(v),
        Err(original) => {
            let repaired = repair_truncated_json(body);
            if !repaired.is_empty() {
                if let Ok(v) = serde_json::from_str::<Value>(&repaired) {
                    return Ok(v);
                }
            }
            Err(original.to_string())
        }
    }
}

pub fn repair_truncated_json(body: &str) -> String {
    let mut text = body.trim().to_string();
    if !text.starts_with('{') {
        return String::new();
    }
    let mut in_string = false;
    let mut escaped = false;
    let mut stack: Vec<char> = Vec::new();
    for ch in text.chars() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' | '[' => stack.push(ch),
            '}' | ']' => {
                stack.pop();
            }
            _ => {}
        }
    }
    if in_string {
        text.push('"');
    }
    let trimmed = text.trim_end().trim_end_matches(',').trim_end().to_string();
    if trimmed.ends_with(':') {
        text = format!("{trimmed}null");
    } else {
        text = trimmed;
    }
    while let Some(open) = stack.pop() {
        text.push(if open == '{' { '}' } else { ']' });
    }
    text
}
