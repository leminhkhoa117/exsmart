//! Parse + validate query/body cho metrics (port tu validation/metrics.js + validation/date.js).

use std::collections::HashMap;

use serde_json::{Map, Value};

use crate::{contract::ErrorDetail, error::AppError};

use super::service::parse_date_key;

#[derive(Debug, Clone, Default)]
pub struct ParsedRange {
    pub from: Option<String>,
    pub to: Option<String>,
    pub days: Option<i64>,
}

fn detail(path: &str, message: impl Into<String>) -> ErrorDetail {
    ErrorDetail {
        path: path.to_string(),
        message: message.into(),
    }
}

pub fn parse_metrics_range(query: &HashMap<String, String>) -> Result<ParsedRange, AppError> {
    let mut details = Vec::new();
    let mut from = None;
    let mut to = None;
    let mut days = None;
    if let Some(v) = query.get("from") {
        match parse_date_key(v) {
            Ok(_) => from = Some(v.clone()),
            Err(e) => details.push(detail("from", e.message())),
        }
    }
    if let Some(v) = query.get("to") {
        match parse_date_key(v) {
            Ok(_) => to = Some(v.clone()),
            Err(e) => details.push(detail("to", e.message())),
        }
    }
    if let Some(v) = query.get("days") {
        match v.parse::<i64>() {
            Ok(n) if (1..=3650).contains(&n) => days = Some(n),
            _ => details.push(detail("days", "days phải là số nguyên từ 1 đến 3650")),
        }
    }
    if let (Some(f), Some(t)) = (&from, &to) {
        if f > t {
            details.push(detail("", "from phải nhỏ hơn hoặc bằng to"));
        }
    }
    if details.is_empty() {
        Ok(ParsedRange { from, to, days })
    } else {
        Err(AppError::validation(details))
    }
}

pub type MeasurementChanges = Vec<(String, Option<f64>)>;

#[derive(Debug, Clone, Default)]
pub struct ParsedBodyLog {
    pub weight_kg: f64,
    pub body_fat_pct: Option<Option<f64>>,
    pub resting_hr: Option<Option<f64>>,
    pub sleep_hours: Option<Option<f64>>,
    pub steps: Option<Option<i64>>,
    pub calories: Option<Option<f64>>,
    pub protein_g: Option<Option<f64>>,
    pub notes: Option<Option<String>>,
    /// None = khong gui; Some(None) = gui null (xoa het); Some(Some(changes)) = merge.
    pub measurements: Option<Option<MeasurementChanges>>,
}

const BODY_NUMERIC_FIELDS: &[(&str, f64, f64)] = &[
    ("bodyFatPct", 1.0, 70.0),
    ("restingHr", 25.0, 150.0),
    ("sleepHours", 0.0, 24.0),
    ("calories", 0.0, 15000.0),
    ("proteinG", 0.0, 1000.0),
];

const MEASUREMENT_RANGES: &[(&str, f64, f64)] = &[
    ("waistCm", 20.0, 250.0),
    ("neckCm", 15.0, 100.0),
    ("hipCm", 20.0, 250.0),
    ("chestCm", 30.0, 250.0),
    ("armCm", 10.0, 100.0),
    ("thighCm", 20.0, 150.0),
];

fn opt_num_field(
    map: &Map<String, Value>,
    field: &str,
    min: f64,
    max: f64,
    details: &mut Vec<ErrorDetail>,
) -> Option<Option<f64>> {
    match map.get(field) {
        None => None,
        Some(Value::Null) => Some(None),
        Some(Value::Number(n)) => {
            let v = n.as_f64().unwrap_or(f64::NAN);
            if !v.is_finite() || v < min || v > max {
                details.push(detail(field, format!("{field} phải từ {min} đến {max}")));
                Some(None)
            } else {
                Some(Some(v))
            }
        }
        Some(_) => {
            details.push(detail(field, format!("{field} phải là số")));
            Some(None)
        }
    }
}

pub fn parse_body_log(input: &Value) -> Result<ParsedBodyLog, AppError> {
    let map = input
        .as_object()
        .ok_or_else(|| AppError::validation(vec![detail("", "Dữ liệu phải là một đối tượng")]))?;
    let mut details = Vec::new();
    const ALLOWED: &[&str] = &[
        "weightKg",
        "measurements",
        "bodyFatPct",
        "restingHr",
        "sleepHours",
        "steps",
        "calories",
        "proteinG",
        "notes",
    ];
    for key in map.keys() {
        if !ALLOWED.contains(&key.as_str()) {
            details.push(detail(key, "Không được gửi trường này"));
        }
    }
    let weight_kg = match map.get("weightKg") {
        Some(Value::Number(n)) => {
            let v = n.as_f64().unwrap_or(f64::NAN);
            if !v.is_finite() || v < 20.0 {
                details.push(detail("weightKg", "Cân nặng tối thiểu 20 kg"));
                0.0
            } else if v > 400.0 {
                details.push(detail("weightKg", "Cân nặng tối đa 400 kg"));
                v
            } else {
                v
            }
        }
        _ => {
            details.push(detail("weightKg", "Thiếu trường weightKg"));
            0.0
        }
    };

    let mut parsed = ParsedBodyLog {
        weight_kg,
        ..Default::default()
    };
    for (field, min, max) in BODY_NUMERIC_FIELDS {
        let v = opt_num_field(map, field, *min, *max, &mut details);
        match *field {
            "bodyFatPct" => parsed.body_fat_pct = v,
            "restingHr" => parsed.resting_hr = v,
            "sleepHours" => parsed.sleep_hours = v,
            "calories" => parsed.calories = v,
            "proteinG" => parsed.protein_g = v,
            _ => {}
        }
    }
    if let Some(raw_steps) = map.get("steps") {
        parsed.steps = match raw_steps {
            Value::Null => Some(None),
            Value::Number(n) => match n.as_i64() {
                Some(i) if (0..=200000).contains(&i) => Some(Some(i)),
                _ => {
                    details.push(detail("steps", "steps phải là số nguyên từ 0 đến 200000"));
                    Some(None)
                }
            },
            _ => {
                details.push(detail("steps", "steps phải là số"));
                Some(None)
            }
        };
    }
    if let Some(raw_notes) = map.get("notes") {
        parsed.notes = match raw_notes {
            Value::Null => Some(None),
            Value::String(s) => {
                if s.chars().count() > 2000 {
                    details.push(detail("notes", "Ghi chú tối đa 2000 ký tự"));
                }
                Some(Some(s.clone()))
            }
            _ => {
                details.push(detail("notes", "notes phải là chuỗi"));
                Some(None)
            }
        };
    }
    if let Some(raw_m) = map.get("measurements") {
        parsed.measurements = match raw_m {
            Value::Null => Some(None),
            Value::Object(mmap) => {
                let mut changes: Vec<(String, Option<f64>)> = Vec::new();
                for (key, val) in mmap {
                    let Some(&(_, min, max)) = MEASUREMENT_RANGES.iter().find(|(f, _, _)| f == key)
                    else {
                        details.push(detail(
                            &format!("measurements.{key}"),
                            "Không được gửi trường này",
                        ));
                        continue;
                    };
                    match val {
                        Value::Null => changes.push((key.clone(), None)),
                        Value::Number(n) => {
                            let v = n.as_f64().unwrap_or(f64::NAN);
                            if !v.is_finite() || v < min || v > max {
                                details.push(detail(
                                    &format!("measurements.{key}"),
                                    format!("{key} phải từ {min} đến {max}"),
                                ));
                            } else {
                                changes.push((key.clone(), Some(v)));
                            }
                        }
                        _ => details.push(detail(
                            &format!("measurements.{key}"),
                            format!("{key} phải là số"),
                        )),
                    }
                }
                Some(Some(changes))
            }
            _ => {
                details.push(detail("measurements", "measurements phải là đối tượng"));
                Some(None)
            }
        };
    }

    if details.is_empty() {
        Ok(parsed)
    } else {
        Err(AppError::validation(details))
    }
}
