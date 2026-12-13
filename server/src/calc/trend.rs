//! Volume tap luyen + xu huong can nang (tach tu engine de moi file duoi 600 dong).
//! Re-export qua calc::engine de cac import cu khong doi.

use serde::Serialize;

use super::engine::{err, round, CalcResult};

/* Thể tích tập */

#[derive(Debug, Clone, PartialEq)]
pub struct SetAmount {
    pub weight_kg: f64,
    pub reps: f64,
    pub muscle_group: Option<String>,
}

pub fn tonnage(sets: &[SetAmount]) -> CalcResult<f64> {
    let mut sum = 0.0f64;
    for s in sets {
        if s.weight_kg < 0.0 || s.reps < 0.0 {
            return Err(err("weightKg và reps không được âm"));
        }
        sum += s.weight_kg * s.reps;
    }
    Ok(round(sum, 0))
}

pub fn sets_by_muscle(sets: &[SetAmount]) -> serde_json::Map<String, serde_json::Value> {
    let mut map = serde_json::Map::new();
    for s in sets {
        if let Some(m) = &s.muscle_group {
            if !m.is_empty() {
                let entry = map.entry(m.clone()).or_insert(serde_json::Value::from(0));
                let cur = entry.as_i64().unwrap_or(0);
                *entry = serde_json::Value::from(cur + 1);
            }
        }
    }
    map
}

pub fn volume_by_muscle(
    sessions_sets: &[Vec<SetAmount>],
) -> serde_json::Map<String, serde_json::Value> {
    let mut total = serde_json::Map::new();
    for sets in sessions_sets {
        for (muscle, count) in sets_by_muscle(sets) {
            let cur = total.get(&muscle).and_then(|v| v.as_i64()).unwrap_or(0);
            total.insert(
                muscle,
                serde_json::Value::from(cur + count.as_i64().unwrap_or(0)),
            );
        }
    }
    total
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VolumeStatusRow {
    pub muscle: String,
    pub sets: f64,
    pub status: String,
}

pub fn volume_status(
    volume: &serde_json::Map<String, serde_json::Value>,
    target_min: f64,
    target_max: f64,
) -> Vec<VolumeStatusRow> {
    volume
        .iter()
        .map(|(muscle, v)| {
            let sets = v.as_f64().unwrap_or(0.0);
            VolumeStatusRow {
                muscle: muscle.clone(),
                sets,
                status: if sets < target_min {
                    "low".to_string()
                } else if sets > target_max {
                    "high".to_string()
                } else {
                    "ok".to_string()
                },
            }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct WeightPoint {
    pub date_key: String,
    pub weight_kg: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ma7Row {
    pub date_key: String,
    pub weight_kg: f64,
    pub ma7: f64,
}

pub fn moving_average_7(logs: &[WeightPoint]) -> CalcResult<Vec<Ma7Row>> {
    let mut sorted: Vec<&WeightPoint> = logs.iter().filter(|l| l.weight_kg.is_finite()).collect();
    sorted.sort_by(|a, b| a.date_key.cmp(&b.date_key));
    let mut out = Vec::new();
    for (index, log) in sorted.iter().enumerate() {
        let start = index.saturating_sub(6);
        let window = &sorted[start..=index];
        let average = window.iter().map(|l| l.weight_kg).sum::<f64>() / window.len() as f64;
        out.push(Ma7Row {
            date_key: log.date_key.clone(),
            weight_kg: log.weight_kg,
            ma7: round(average, 2),
        });
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeeklyRate {
    pub recent_avg: f64,
    pub previous_avg: f64,
    pub weekly_rate_pct: f64,
    pub weekly_rate_kg: f64,
}

pub fn weekly_weight_rate(logs: &[WeightPoint]) -> Option<WeeklyRate> {
    if logs.len() < 2 {
        return None;
    }
    let mut sorted: Vec<&WeightPoint> = logs.iter().filter(|l| l.weight_kg.is_finite()).collect();
    sorted.sort_by(|a, b| a.date_key.cmp(&b.date_key));
    let parse = |key: &str| chrono::NaiveDate::parse_from_str(key, "%Y-%m-%d").ok();
    let last_date = parse(&sorted.last()?.date_key)?;
    let diff_days = |key: &str| -> Option<i64> {
        let d = parse(key)?;
        Some((last_date - d).num_days())
    };
    let recent: Vec<&&WeightPoint> = sorted
        .iter()
        .filter(|l| diff_days(&l.date_key).map(|x| x <= 6).unwrap_or(false))
        .collect();
    let previous: Vec<&&WeightPoint> = sorted
        .iter()
        .filter(|l| {
            diff_days(&l.date_key)
                .map(|x| (7..=13).contains(&x))
                .unwrap_or(false)
        })
        .collect();
    if recent.is_empty() || previous.is_empty() {
        return None;
    }
    let avg =
        |arr: &[&&WeightPoint]| arr.iter().map(|l| l.weight_kg).sum::<f64>() / arr.len() as f64;
    let recent_avg = avg(&recent);
    let previous_avg = avg(&previous);
    if previous_avg == 0.0 {
        return None;
    }
    Some(WeeklyRate {
        recent_avg: round(recent_avg, 2),
        previous_avg: round(previous_avg, 2),
        weekly_rate_pct: round(((recent_avg - previous_avg) / previous_avg) * 100.0, 2),
        weekly_rate_kg: round(recent_avg - previous_avg, 2),
    })
}
