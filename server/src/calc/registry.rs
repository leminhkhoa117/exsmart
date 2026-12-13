use serde_json::{json, Map, Value};

use crate::{contract::ErrorDetail, error::AppError};

use super::engine::{
    activity_factor, bmi, bmr_mifflin_st_jeor, brzycki_1rm, calorie_target, epley_1rm,
    estimate_one_rep_max, ffmi, goal_adjustment, hr_zones, lean_body_mass, macro_split,
    navy_body_fat, percent_1rm_table, round, sets_by_muscle, tonnage, volume_by_muscle,
    volume_status, SetAmount, MUSCLE_VOLUME_TARGET,
};

fn detail(path: &str, message: impl Into<String>) -> ErrorDetail {
    ErrorDetail {
        path: path.to_string(),
        message: message.into(),
    }
}

fn validation(details: Vec<ErrorDetail>) -> AppError {
    AppError::validation(details)
}

fn as_obj(input: &Value) -> Result<&Map<String, Value>, AppError> {
    input
        .as_object()
        .ok_or_else(|| validation(vec![detail("", "Dữ liệu phải là một đối tượng")]))
}

fn req_f64(map: &Map<String, Value>, field: &str) -> Result<f64, AppError> {
    match map.get(field) {
        None => Err(validation(vec![detail(
            field,
            format!("Thiếu trường {field}"),
        )])),
        Some(Value::Number(n)) => Ok(n.as_f64().unwrap_or(f64::NAN)),
        Some(_) => Err(validation(vec![detail(
            field,
            format!("{field} phải là số"),
        )])),
    }
}

fn req_positive(map: &Map<String, Value>, field: &str) -> Result<f64, AppError> {
    let v = req_f64(map, field)?;
    if !v.is_finite() || v <= 0.0 {
        return Err(validation(vec![detail(
            field,
            format!("{field} phải là số dương"),
        )]));
    }
    Ok(v)
}

fn opt_positive(map: &Map<String, Value>, field: &str) -> Result<Option<f64>, AppError> {
    match map.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n)) => {
            let v = n.as_f64().unwrap_or(f64::NAN);
            if !v.is_finite() || v <= 0.0 {
                return Err(validation(vec![detail(
                    field,
                    format!("{field} phải là số dương"),
                )]));
            }
            Ok(Some(v))
        }
        Some(_) => Err(validation(vec![detail(
            field,
            format!("{field} phải là số"),
        )])),
    }
}

fn req_int_range(
    map: &Map<String, Value>,
    field: &str,
    min: f64,
    max: f64,
) -> Result<f64, AppError> {
    let v = req_f64(map, field)?;
    if !v.is_finite() || v.fract() != 0.0 || v < min || v > max {
        return Err(validation(vec![detail(
            field,
            format!("{field} phải là số nguyên từ {min} đến {max}"),
        )]));
    }
    Ok(v)
}

fn req_range(map: &Map<String, Value>, field: &str, min: f64, max: f64) -> Result<f64, AppError> {
    let v = req_f64(map, field)?;
    if !v.is_finite() || v < min || v > max {
        return Err(validation(vec![detail(
            field,
            format!("{field} phải từ {min} đến {max}"),
        )]));
    }
    Ok(v)
}

fn req_enum<'a>(
    map: &'a Map<String, Value>,
    field: &str,
    allowed: &[&str],
) -> Result<&'a str, AppError> {
    match map.get(field) {
        Some(Value::String(s)) if allowed.contains(&s.as_str()) => Ok(s.as_str()),
        _ => Err(validation(vec![detail(
            field,
            format!("{field} không hợp lệ"),
        )])),
    }
}

fn parse_sets(value: &Value) -> Result<Vec<SetAmount>, AppError> {
    let arr = value
        .as_array()
        .ok_or_else(|| validation(vec![detail("sets", "sets phải là mảng")]))?;
    if arr.len() > 200 {
        return Err(validation(vec![detail("sets", "Tối đa 200 sets")]));
    }
    let mut out = Vec::new();
    for item in arr {
        let m = item
            .as_object()
            .ok_or_else(|| validation(vec![detail("sets", "Mỗi set phải là một đối tượng")]))?;
        let weight = req_range(m, "weightKg", 0.0, 1000.0)?;
        let reps = req_int_range(m, "reps", 0.0, 200.0)?;
        let muscle = match m.get("muscleGroup") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) => {
                if s.chars().count() > 60 {
                    return Err(validation(vec![detail(
                        "muscleGroup",
                        "muscleGroup tối đa 60 ký tự",
                    )]));
                }
                Some(s.clone())
            }
            Some(_) => {
                return Err(validation(vec![detail(
                    "muscleGroup",
                    "muscleGroup phải là chuỗi",
                )]))
            }
        };
        out.push(SetAmount {
            weight_kg: weight,
            reps,
            muscle_group: muscle,
        });
    }
    Ok(out)
}

pub fn run_calculator(typ: &str, input: &Value) -> Result<Value, AppError> {
    let map = as_obj(input)?;
    match typ {
        "one-rep-max" => {
            let w = req_positive(map, "weightKg")?;
            let reps = req_int_range(map, "reps", 1.0, 30.0)?;
            let est = estimate_one_rep_max(w, reps)?;
            let mut v = serde_json::to_value(est)?;
            if let Value::Object(ref mut o) = v {
                o.insert(
                    "epleyFormula".into(),
                    Value::String("w × (1 + reps/30)".into()),
                );
                o.insert(
                    "brzyckiFormula".into(),
                    Value::String("w × 36 / (37 − reps)".into()),
                );
            }
            Ok(v)
        }
        "percent-1rm" => {
            let orm = req_positive(map, "oneRepMaxKg")?;
            Ok(json!({ "table": percent_1rm_table(orm)? }))
        }
        "bmr" => {
            let sex = req_enum(map, "sex", &["male", "female"])?.to_string();
            let w = req_positive(map, "weightKg")?;
            let h = req_positive(map, "heightCm")?;
            let age = req_range(map, "age", 14.0, 100.0)?;
            Ok(
                json!({ "bmr": bmr_mifflin_st_jeor(&sex, w, h, age)?, "formula": "Mifflin-St Jeor" }),
            )
        }
        "tdee" => {
            let level = req_enum(
                map,
                "activityLevel",
                &[
                    "sedentary",
                    "light",
                    "moderate",
                    "very_active",
                    "extra_active",
                ],
            )?
            .to_string();
            let bmr = match opt_positive(map, "bmr")? {
                Some(v) => v,
                None => {
                    let sex = req_enum(map, "sex", &["male", "female"])?.to_string();
                    let w = req_positive(map, "weightKg")?;
                    let h = req_positive(map, "heightCm")?;
                    let age = req_range(map, "age", 14.0, 100.0)?;
                    bmr_mifflin_st_jeor(&sex, w, h, age)?
                }
            };
            let factor = activity_factor(&level).unwrap_or(1.55);
            Ok(json!({
                "bmr": bmr,
                "tdee": crate::calc::engine::tdee_from_bmr(bmr, &level)?,
                "activityFactor": factor,
            }))
        }
        "calories" => {
            let tdee = req_positive(map, "tdee")?;
            let goal =
                req_enum(map, "goal", &["cut", "maintain", "lean_bulk", "bulk"])?.to_string();
            let _ = goal_adjustment(&goal);
            Ok(serde_json::to_value(calorie_target(tdee, &goal)?)?)
        }
        "macro" => {
            let w = req_positive(map, "weightKg")?;
            let cal = req_positive(map, "calories")?;
            let protein = match map.get("proteinPerKg") {
                None | Some(Value::Null) => None,
                Some(_) => Some(req_range(map, "proteinPerKg", 0.5, 4.0)?),
            };
            let fat = match map.get("fatPerKg") {
                None | Some(Value::Null) => None,
                Some(_) => Some(req_range(map, "fatPerKg", 0.2, 2.0)?),
            };
            Ok(serde_json::to_value(macro_split(w, cal, protein, fat)?)?)
        }
        "navy-body-fat" => {
            let sex = req_enum(map, "sex", &["male", "female"])?.to_string();
            let h = req_positive(map, "heightCm")?;
            let neck = req_positive(map, "neckCm")?;
            let waist = req_positive(map, "waistCm")?;
            let hip = opt_positive(map, "hipCm")?;
            if sex == "female" && hip.is_none() {
                return Err(validation(vec![detail(
                    "hipCm",
                    "Nữ cần nhập vòng mông (hipCm)",
                )]));
            }
            Ok(json!({ "bodyFatPct": navy_body_fat(&sex, h, neck, waist, hip)? }))
        }
        "lbm" => {
            let w = req_positive(map, "weightKg")?;
            let pct = req_f64(map, "bodyFatPct")?;
            if !(pct > 0.0 && pct < 70.0) {
                return Err(validation(vec![detail(
                    "bodyFatPct",
                    "bodyFatPct phải trong khoảng 0-70",
                )]));
            }
            Ok(json!({
                "leanMassKg": lean_body_mass(w, pct)?,
                "fatMassKg": round(w * pct / 100.0, 1),
            }))
        }
        "ffmi" => {
            let lean = req_positive(map, "leanMassKg")?;
            let h = req_positive(map, "heightCm")?;
            Ok(serde_json::to_value(ffmi(lean, h)?)?)
        }
        "bmi" => {
            let w = req_positive(map, "weightKg")?;
            let h = req_positive(map, "heightCm")?;
            Ok(serde_json::to_value(bmi(w, h)?)?)
        }
        "hr-zones" => {
            let age = match map.get("age") {
                None | Some(Value::Null) => None,
                Some(_) => Some(req_range(map, "age", 14.0, 100.0)?),
            };
            let max_hr = opt_positive(map, "maxHr")?;
            let resting = opt_positive(map, "restingHr")?;
            if max_hr.is_none() && age.is_none() {
                return Err(validation(vec![detail("age", "Cần age hoặc maxHr")]));
            }
            Ok(serde_json::to_value(hr_zones(age, max_hr, resting)?)?)
        }
        "tonnage" => {
            let sets_value = map.get("sets").cloned().unwrap_or(Value::Null);
            let sets = parse_sets(&sets_value)?;
            let by_muscle = sets_by_muscle(&sets);
            Ok(json!({
                "tonnage": tonnage(&sets)?,
                "setsByMuscle": by_muscle,
                "totalSets": sets.len(),
            }))
        }
        "volume" => {
            let sessions_value = map.get("sessions").cloned().unwrap_or(Value::Null);
            let arr = sessions_value
                .as_array()
                .ok_or_else(|| validation(vec![detail("sessions", "sessions phải là mảng")]))?;
            if arr.len() > 60 {
                return Err(validation(vec![detail("sessions", "Tối đa 60 buổi tập")]));
            }
            let mut sessions_sets: Vec<Vec<SetAmount>> = Vec::new();
            for session in arr {
                let smap = session.as_object().ok_or_else(|| {
                    validation(vec![detail("sessions", "Mỗi buổi phải là một đối tượng")])
                })?;
                let sets_value = smap.get("sets").cloned().unwrap_or(Value::Null);
                sessions_sets.push(parse_sets(&sets_value)?);
            }
            let (target_min, target_max) = match map.get("target") {
                None | Some(Value::Null) => MUSCLE_VOLUME_TARGET,
                Some(t) => {
                    let tm = t.as_object().ok_or_else(|| {
                        validation(vec![detail("target", "target phải là một đối tượng")])
                    })?;
                    let mn = req_range(tm, "min", 0.0, f64::MAX)?;
                    let mx_raw = req_f64(tm, "max")?;
                    if mx_raw < 1.0 {
                        return Err(validation(vec![detail("max", "max phải từ 1 trở lên")]));
                    }
                    (mn, mx_raw)
                }
            };
            let volume = volume_by_muscle(&sessions_sets);

            Ok(json!({
                "volume": volume,
                "status": volume_status(&volume, target_min, target_max),
                "target": { "min": target_min, "max": target_max },
            }))
        }
        "one-rep-max-formulas" => {
            let w = req_positive(map, "weightKg")?;
            let reps = req_int_range(map, "reps", 1.0, 30.0)?;
            Ok(json!({
                "epley": round(epley_1rm(w, reps)?, 1),
                "brzycki": round(brzycki_1rm(w, reps)?, 1),
            }))
        }
        _ => Err(AppError::not_found(format!(
            "Không có máy tính loại \"{typ}\""
        ))),
    }
}
