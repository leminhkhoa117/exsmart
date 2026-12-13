//! Engine tinh toan thuan (port tu shared/calculators + shared/config/nutrition).
//! Khong I/O, khong DB. Loi nghiep vu la CalcError -> AppError ma INVALID_INPUT o tang registry.

use serde::Serialize;

#[derive(Debug, Clone)]
pub struct CalcError(pub String);

pub type CalcResult<T> = Result<T, CalcError>;

fn err(msg: impl Into<String>) -> CalcError {
    CalcError(msg.into())
}

impl From<CalcError> for crate::error::AppError {
    fn from(e: CalcError) -> Self {
        AppError::coded(axum::http::StatusCode::BAD_REQUEST, "INVALID_INPUT", e.0)
    }
}

use crate::error::AppError;

pub fn round(x: f64, digits: i32) -> f64 {
    let f = 10f64.powi(digits);
    (x * f).round() / f
}

fn is_positive(v: f64) -> bool {
    v.is_finite() && v > 0.0
}

fn assert_positive(entries: &[(&str, f64)]) -> CalcResult<()> {
    for (name, value) in entries {
        if !is_positive(*value) {
            return Err(err(format!("{name} phải là số dương")));
        }
    }
    Ok(())
}

pub fn activity_factor(level: &str) -> Option<f64> {
    Some(match level {
        "sedentary" => 1.2,
        "light" => 1.375,
        "moderate" => 1.55,
        "very_active" => 1.725,
        "extra_active" => 1.9,
        _ => return None,
    })
}

pub fn goal_adjustment(goal: &str) -> Option<(f64, f64)> {
    Some(match goal {
        "cut" => (-0.2, -0.1),
        "maintain" => (0.0, 0.0),
        "lean_bulk" => (0.05, 0.1),
        "bulk" => (0.1, 0.2),
        _ => return None,
    })
}

pub const MUSCLE_VOLUME_TARGET: (f64, f64) = (10.0, 20.0);

pub fn weekly_rate_limits(goal: &str) -> Option<(f64, f64)> {
    Some(match goal {
        "cut" => (-1.0, -0.25),
        "maintain" => (-0.5, 0.5),
        "lean_bulk" => (0.1, 0.5),
        "bulk" => (0.25, 1.0),
        _ => return None,
    })
}

/* 1RM */

pub fn epley_1rm(weight_kg: f64, reps: f64) -> CalcResult<f64> {
    assert_positive(&[("weightKg", weight_kg)])?;
    if !reps.is_finite() || !(1.0..=30.0).contains(&reps) {
        return Err(err("reps phải nằm trong khoảng 1-30"));
    }
    Ok(weight_kg * (1.0 + reps / 30.0))
}

pub fn brzycki_1rm(weight_kg: f64, reps: f64) -> CalcResult<f64> {
    assert_positive(&[("weightKg", weight_kg)])?;
    if !reps.is_finite() || !(1.0..=30.0).contains(&reps) {
        return Err(err("reps phải nằm trong khoảng 1-30"));
    }
    Ok(weight_kg * 36.0 / (37.0 - reps))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OneRepMaxEstimate {
    pub epley: f64,
    pub brzycki: f64,
    pub average: f64,
    pub reliable: bool,
    pub warning: Option<String>,
}

pub fn estimate_one_rep_max(weight_kg: f64, reps: f64) -> CalcResult<OneRepMaxEstimate> {
    let epley = epley_1rm(weight_kg, reps)?;
    let brzycki = brzycki_1rm(weight_kg, reps)?;
    let reliable = reps <= 10.0;
    Ok(OneRepMaxEstimate {
        epley: round(epley, 1),
        brzycki: round(brzycki, 1),
        average: round((epley + brzycki) / 2.0, 1),
        reliable,
        warning: if reliable {
            None
        } else {
            Some("Số rep > 10 nên 1RM ước tính kém chính xác, chỉ dùng để tham khảo.".to_string())
        },
    })
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PercentRow {
    pub percent: i64,
    pub weight_kg: f64,
    pub reps: i64,
    pub rir: i64,
}

const PERCENT_TABLE: [(i64, i64, i64); 11] = [
    (100, 1, 0),
    (95, 2, 0),
    (90, 4, 1),
    (85, 6, 1),
    (80, 8, 2),
    (75, 10, 2),
    (70, 12, 3),
    (65, 15, 3),
    (60, 18, 4),
    (55, 20, 4),
    (50, 25, 5),
];

pub fn percent_1rm_table(one_rep_max_kg: f64) -> CalcResult<Vec<PercentRow>> {
    assert_positive(&[("oneRepMaxKg", one_rep_max_kg)])?;
    Ok(PERCENT_TABLE
        .iter()
        .map(|(percent, reps, rir)| PercentRow {
            percent: *percent,
            weight_kg: round(one_rep_max_kg * (*percent as f64) / 100.0, 1),
            reps: *reps,
            rir: *rir,
        })
        .collect())
}

/* Nang luong */

pub fn bmr_mifflin_st_jeor(sex: &str, weight_kg: f64, height_cm: f64, age: f64) -> CalcResult<f64> {
    if sex != "male" && sex != "female" {
        return Err(err("sex phải là \"male\" hoặc \"female\""));
    }
    assert_positive(&[("weightKg", weight_kg), ("heightCm", height_cm)])?;
    if !age.is_finite() || !(14.0..=100.0).contains(&age) {
        return Err(err("age phải nằm trong khoảng 14-100"));
    }
    let base = 10.0 * weight_kg + 6.25 * height_cm - 5.0 * age;
    Ok(round(base + if sex == "male" { 5.0 } else { -161.0 }, 0))
}

pub fn tdee_from_bmr(bmr: f64, activity_level: &str) -> CalcResult<f64> {
    assert_positive(&[("bmr", bmr)])?;
    let factor = activity_factor(activity_level)
        .ok_or_else(|| err(format!("activityLevel không hợp lệ: {activity_level}")))?;
    Ok(round(bmr * factor, 0))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalorieTarget {
    pub goal: String,
    pub min: f64,
    pub max: f64,
    pub recommended: f64,
}

pub fn calorie_target(tdee: f64, goal: &str) -> CalcResult<CalorieTarget> {
    assert_positive(&[("tdee", tdee)])?;
    let (low, high) =
        goal_adjustment(goal).ok_or_else(|| err(format!("goal không hợp lệ: {goal}")))?;
    Ok(CalorieTarget {
        goal: goal.to_string(),
        min: round(tdee * (1.0 + low), 0),
        max: round(tdee * (1.0 + high), 0),
        recommended: round(tdee * (1.0 + (low + high) / 2.0), 0),
    })
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MacroSplit {
    pub protein_g: f64,
    pub fat_g: f64,
    pub carb_g: f64,
    pub calories_from_macros: f64,
    pub feasible: bool,
    pub note: Option<String>,
}

pub fn macro_split(
    weight_kg: f64,
    calories: f64,
    protein_per_kg: Option<f64>,
    fat_per_kg: Option<f64>,
) -> CalcResult<MacroSplit> {
    assert_positive(&[("weightKg", weight_kg), ("calories", calories)])?;
    let protein_per_kg = protein_per_kg.unwrap_or(1.8);
    let fat_per_kg = fat_per_kg.unwrap_or(0.8);
    if !(0.5..=4.0).contains(&protein_per_kg) {
        return Err(err("proteinPerKg phải trong khoảng 0.5-4"));
    }
    if !(0.2..=2.0).contains(&fat_per_kg) {
        return Err(err("fatPerKg phải trong khoảng 0.2-2"));
    }
    let protein_g = round(protein_per_kg * weight_kg, 0);
    let fat_g = round(fat_per_kg * weight_kg, 0);
    let remaining = calories - protein_g * 4.0 - fat_g * 9.0;
    let carb_g = if remaining > 0.0 {
        round(remaining / 4.0, 0)
    } else {
        0.0
    };
    Ok(MacroSplit {
        protein_g,
        fat_g,
        carb_g,
        calories_from_macros: round(protein_g * 4.0 + fat_g * 9.0 + carb_g * 4.0, 0),
        feasible: remaining > 0.0,
        note: if remaining > 0.0 {
            None
        } else {
            Some("Calo quá thấp so với protein + chất béo tối thiểu, hãy tăng calo.".to_string())
        },
    })
}

/* Thanh phan co the */

pub fn navy_body_fat(
    sex: &str,
    height_cm: f64,
    neck_cm: f64,
    waist_cm: f64,
    hip_cm: Option<f64>,
) -> CalcResult<f64> {
    if sex != "male" && sex != "female" {
        return Err(err("sex phải là \"male\" hoặc \"female\""));
    }
    assert_positive(&[
        ("heightCm", height_cm),
        ("neckCm", neck_cm),
        ("waistCm", waist_cm),
    ])?;
    let inner = if sex == "male" {
        if waist_cm <= neck_cm {
            return Err(err("Vòng bụng phải lớn hơn vòng cổ"));
        }
        1.0324 - 0.19077 * (waist_cm - neck_cm).log10() + 0.15456 * height_cm.log10()
    } else {
        let hip = hip_cm
            .filter(|v| is_positive(*v))
            .ok_or_else(|| err("Nữ cần nhập vòng mông (hipCm)"))?;
        if waist_cm + hip <= neck_cm {
            return Err(err("Vòng bụng + mông phải lớn hơn vòng cổ"));
        }
        1.29579 - 0.35004 * (waist_cm + hip - neck_cm).log10() + 0.221 * height_cm.log10()
    };
    let result = 495.0 / inner - 450.0;
    if !result.is_finite() || result <= 0.0 || result > 70.0 {
        return Err(err("Số đo không hợp lý, không tính được % mỡ"));
    }
    Ok(round(result, 1))
}

pub fn lean_body_mass(weight_kg: f64, body_fat_pct: f64) -> CalcResult<f64> {
    assert_positive(&[("weightKg", weight_kg)])?;
    if !body_fat_pct.is_finite() || body_fat_pct <= 0.0 || body_fat_pct >= 70.0 {
        return Err(err("bodyFatPct phải trong khoảng 0-70"));
    }
    Ok(round(weight_kg * (1.0 - body_fat_pct / 100.0), 1))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmiResult {
    pub ffmi: f64,
    pub normalized: f64,
}

pub fn ffmi(lbm_kg: f64, height_cm: f64) -> CalcResult<FfmiResult> {
    assert_positive(&[("lbmKg", lbm_kg), ("heightCm", height_cm)])?;
    let height_m = height_cm / 100.0;
    let raw = lbm_kg / height_m.powi(2);
    Ok(FfmiResult {
        ffmi: round(raw, 1),
        normalized: round(raw + 6.1 * (1.8 - height_m), 1),
    })
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BmiResult {
    pub bmi: f64,
    pub category: String,
}

pub fn bmi(weight_kg: f64, height_cm: f64) -> CalcResult<BmiResult> {
    assert_positive(&[("weightKg", weight_kg), ("heightCm", height_cm)])?;
    let value = weight_kg / (height_cm / 100.0).powi(2);
    let category = if value < 18.5 {
        "Thiếu cân"
    } else if value >= 30.0 {
        "Béo phì"
    } else if value >= 25.0 {
        "Thừa cân"
    } else {
        "Bình thường"
    };
    Ok(BmiResult {
        bmi: round(value, 1),
        category: category.to_string(),
    })
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BodyComposition {
    pub bmi: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_fat_navy: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lean_mass_kg: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ffmi: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub normalized: Option<f64>,
}

pub fn body_composition(
    sex: Option<&str>,
    height_cm: f64,
    weight_kg: f64,
    neck_cm: Option<f64>,
    waist_cm: Option<f64>,
    hip_cm: Option<f64>,
) -> CalcResult<BodyComposition> {
    let mut result = BodyComposition {
        bmi: bmi(weight_kg, height_cm)?.bmi,
        body_fat_navy: None,
        lean_mass_kg: None,
        ffmi: None,
        normalized: None,
    };
    let neck_ok = neck_cm.map(is_positive).unwrap_or(false);
    let waist_ok = waist_cm.map(is_positive).unwrap_or(false);
    let sex_ok = sex == Some("male") || hip_cm.map(is_positive).unwrap_or(false);
    if neck_ok && waist_ok && sex_ok {
        if let Ok(body_fat) = navy_body_fat(
            sex.unwrap_or(""),
            height_cm,
            neck_cm.unwrap(),
            waist_cm.unwrap(),
            hip_cm,
        ) {
            if let Ok(lbm) = lean_body_mass(weight_kg, body_fat) {
                result.body_fat_navy = Some(body_fat);
                result.lean_mass_kg = Some(lbm);
                if let Ok(f) = ffmi(lbm, height_cm) {
                    result.ffmi = Some(f.ffmi);
                    result.normalized = Some(f.normalized);
                }
            }
        }
    }
    Ok(result)
}

/* Nhịp tim */

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HrZone {
    pub zone: i64,
    pub name: String,
    pub percent: String,
    pub min_bpm: f64,
    pub max_bpm: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HrZones {
    pub max_hr: f64,
    pub method: String,
    pub formula: String,
    pub resting_hr: Option<f64>,
    pub zones: Vec<HrZone>,
}

const HR_ZONES: [(i64, &str, f64, f64); 5] = [
    (1, "Rất nhẹ", 50.0, 60.0),
    (2, "Nhẹ", 60.0, 70.0),
    (3, "Vừa", 70.0, 80.0),
    (4, "Nặng", 80.0, 90.0),
    (5, "Tối đa", 90.0, 100.0),
];

pub fn hr_zones(
    age: Option<f64>,
    max_hr: Option<f64>,
    resting_hr: Option<f64>,
) -> CalcResult<HrZones> {
    let (max, formula) = match max_hr.filter(|v| is_positive(*v)) {
        Some(m) => (m, "Nhập tay"),
        None => {
            let age_v = age.unwrap_or(f64::NAN);
            if !age_v.is_finite() || !(14.0..=100.0).contains(&age_v) {
                return Err(err("Cần age (14-100) hoặc maxHr"));
            }
            (208.0 - 0.7 * age_v, "Tanaka")
        }
    };
    if let Some(r) = resting_hr {
        if !is_positive(r) {
            return Err(err("restingHr phải là số dương"));
        }
        if r >= max {
            return Err(err("Nhịp tim nghỉ phải nhỏ hơn nhịp tim tối đa"));
        }
    }
    let use_karvonen = resting_hr.is_some();
    let zones = HR_ZONES
        .iter()
        .map(|(zone, name, min_pct, max_pct)| {
            let calc = |pct: f64| {
                if use_karvonen {
                    round(
                        (max - resting_hr.unwrap()) * (pct / 100.0) + resting_hr.unwrap(),
                        0,
                    )
                } else {
                    round(max * pct / 100.0, 0)
                }
            };
            HrZone {
                zone: *zone,
                name: name.to_string(),
                percent: format!("{min_pct}-{max_pct}%"),
                min_bpm: calc(*min_pct),
                max_bpm: calc(*max_pct),
            }
        })
        .collect();
    Ok(HrZones {
        max_hr: round(max, 0),
        method: if use_karvonen {
            "Karvonen"
        } else {
            "Phần trăm nhịp tim tối đa"
        }
        .to_string(),
        formula: formula.to_string(),
        resting_hr,
        zones,
    })
}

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
