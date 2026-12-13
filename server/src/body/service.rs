use bson::{doc, oid::ObjectId, DateTime, Document};
use chrono::NaiveDate;
use futures_util::StreamExt;

use crate::{
    app::AppState,
    auth::{account::today_key_vn, service::db, store::UserDoc},
    calc::engine::{
        bmi as calc_bmi, bmr_mifflin_st_jeor, body_composition, ffmi as calc_ffmi, lean_body_mass,
        moving_average_7, tdee_from_bmr, weekly_weight_rate, WeightPoint,
    },
    contract::{MetricsSummaryDto, SummaryProfile, TrendPoint, WeeklyRateDto},
    error::AppError,
};

use super::{
    doc::{logs_coll, BodyLogDoc, ComputedDoc},
    warnings::build_warnings,
};

pub fn parse_date_key(key: &str) -> Result<DateTime, AppError> {
    let valid_format = key.len() == 10
        && key.chars().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                c == '-'
            } else {
                c.is_ascii_digit()
            }
        });
    if !valid_format {
        return Err(AppError::bad_request("Ngày phải có định dạng YYYY-MM-DD"));
    }
    let date = NaiveDate::parse_from_str(key, "%Y-%m-%d")
        .map_err(|_| AppError::bad_request("Ngày không tồn tại"))?;
    Ok(DateTime::from_millis(
        date.and_hms_opt(0, 0, 0)
            .map(|dt| dt.and_utc().timestamp_millis())
            .unwrap_or(0),
    ))
}

pub fn add_days_key(key: &str, days: i64) -> Result<String, AppError> {
    let date = NaiveDate::parse_from_str(key, "%Y-%m-%d")
        .map_err(|_| AppError::bad_request("Ngày không tồn tại"))?;
    let shifted = date + chrono::Duration::days(days);
    Ok(shifted.format("%Y-%m-%d").to_string())
}

/// Tinh cac chi so phai sinh tai thoi diem nhap, luu vao BodyLog.computed (port metricsService cu).
/// Luu y: khoa "normalized" cua ffmi() bi Mongoose schema cu bo qua khi luu (chi co ffmi/ffmiNormalized
/// trong schema, code cu gan normalized), nen ffmiNormalized thuc te khong bao gio co gia tri - giu nguyen.
pub fn compute_for_log(user: &UserDoc, log: &BodyLogDoc) -> ComputedDoc {
    let mut computed = ComputedDoc::default();
    let height = user.profile.height_cm;
    let weight = log.weight_kg;
    let (Some(height_cm), true) = (height, weight > 0.0) else {
        return computed;
    };
    if !height_cm.is_finite() || height_cm <= 0.0 {
        return computed;
    }
    if let Ok(b) = calc_bmi(weight, height_cm) {
        computed.bmi = Some(b.bmi);
    }
    let m = &log.measurements;
    if m.neck_cm.is_some() && m.waist_cm.is_some() {
        if let Ok(composed) = body_composition(
            user.profile.sex.as_deref(),
            height_cm,
            weight,
            m.neck_cm,
            m.waist_cm,
            m.hip_cm,
        ) {
            computed.bmi = composed.bmi.into();
            computed.body_fat_navy = composed.body_fat_navy;
            computed.lean_mass_kg = composed.lean_mass_kg;
            computed.ffmi = composed.ffmi;
        }
    }
    if let Some(pct) = log.body_fat_pct {
        if let Ok(lbm) = lean_body_mass(weight, pct) {
            computed.lean_mass_kg = Some(lbm);
            if let Ok(f) = calc_ffmi(lbm, height_cm) {
                computed.ffmi = Some(f.ffmi);
            }
        }
    }
    if let Some(age) = crate::auth::store::age_of(user) {
        if let Some(sex) = &user.profile.sex {
            if sex == "male" || sex == "female" {
                if let Ok(bmr) = bmr_mifflin_st_jeor(sex, weight, height_cm, age as f64) {
                    computed.bmr = Some(bmr);
                    let level = if user.profile.activity_level.is_empty() {
                        "moderate"
                    } else {
                        &user.profile.activity_level
                    };
                    if let Ok(tdee) = tdee_from_bmr(bmr, level) {
                        computed.tdee = Some(tdee);
                    }
                }
            }
        }
    }
    computed
}

fn apply_measurements(log: &mut BodyLogDoc, changes: &[(String, Option<f64>)]) {
    for (field, value) in changes {
        match field.as_str() {
            "waistCm" => log.measurements.waist_cm = *value,
            "neckCm" => log.measurements.neck_cm = *value,
            "hipCm" => log.measurements.hip_cm = *value,
            "chestCm" => log.measurements.chest_cm = *value,
            "armCm" => log.measurements.arm_cm = *value,
            "thighCm" => log.measurements.thigh_cm = *value,
            _ => {}
        }
    }
}

pub async fn upsert_body_log(
    state: &AppState,
    user: &UserDoc,
    date_key: &str,
    parsed: ParsedBodyLog,
) -> Result<BodyLogDoc, AppError> {
    let date = parse_date_key(date_key)?;
    let database = db(state)?;
    let coll = logs_coll(&database);
    let existing = coll
        .find_one(doc! { "userId": user.id, "dateKey": date_key })
        .await?;
    let now = crate::auth::store::now_dt();
    let mut log = match existing {
        Some(l) => l,
        None => BodyLogDoc {
            id: ObjectId::new(),
            user_id: user.id,
            date,
            date_key: date_key.to_string(),
            weight_kg: parsed.weight_kg,
            measurements: Default::default(),
            body_fat_pct: None,
            resting_hr: None,
            sleep_hours: None,
            steps: None,
            calories: None,
            protein_g: None,
            notes: None,
            photos: Vec::new(),
            computed: ComputedDoc::default(),
            created_at: Some(now),
            updated_at: Some(now),
        },
    };
    log.date = date;
    log.date_key = date_key.to_string();
    log.weight_kg = parsed.weight_kg;
    if let Some(v) = parsed.body_fat_pct {
        log.body_fat_pct = v;
    }
    if let Some(v) = parsed.resting_hr {
        log.resting_hr = v;
    }
    if let Some(v) = parsed.sleep_hours {
        log.sleep_hours = v;
    }
    if let Some(v) = parsed.steps {
        log.steps = v;
    }
    if let Some(v) = parsed.calories {
        log.calories = v;
    }
    if let Some(v) = parsed.protein_g {
        log.protein_g = v;
    }
    if let Some(v) = parsed.notes {
        log.notes = v;
    }
    if let Some(m) = &parsed.measurements {
        match m {
            None => log.measurements = Default::default(),
            Some(changes) => apply_measurements(&mut log, changes),
        }
    }
    log.computed = compute_for_log(user, &log);
    log.updated_at = Some(now);
    if log.created_at.is_none() {
        log.created_at = Some(now);
    }
    // Luguu bang replace/upsert dua tren _id de giu nguyen photos khong bi ghi de o cac lan khac.
    let filter = doc! { "_id": log.id, "userId": user.id };
    let exists = coll.find_one(filter.clone()).await?.is_some();
    if exists {
        coll.replace_one(filter, &log).await?;
    } else {
        coll.insert_one(&log).await.map_err(AppError::from)?;
    }
    Ok(log)
}

pub async fn get_body_log(
    state: &AppState,
    user_id: ObjectId,
    date_key: &str,
) -> Result<BodyLogDoc, AppError> {
    logs_coll(&db(state)?)
        .find_one(doc! { "userId": user_id, "dateKey": date_key })
        .await?
        .ok_or_else(|| AppError::not_found("Không có dữ liệu ngày này"))
}

pub async fn list_body_logs(
    state: &AppState,
    user_id: ObjectId,
    range: &ParsedRange,
) -> Result<Vec<BodyLogDoc>, AppError> {
    let mut filter = doc! { "userId": user_id };
    let mut date_filter = Document::new();
    if let Some(days) = range.days {
        let today = today_key_vn();
        let from = add_days_key(&today, -(days - 1))?;
        date_filter.insert("$gte", from);
        date_filter.insert("$lte", today);
    } else {
        if let Some(f) = &range.from {
            date_filter.insert("$gte", f.clone());
        }
        if let Some(t) = &range.to {
            date_filter.insert("$lte", t.clone());
        }
    }
    if !date_filter.is_empty() {
        filter.insert("dateKey", date_filter);
    }
    let mut cursor = logs_coll(&db(state)?)
        .find(filter)
        .sort(doc! { "dateKey": 1 })
        .await?;
    let mut out = Vec::new();
    while let Some(item) = cursor.next().await {
        out.push(item?);
    }
    Ok(out)
}

pub async fn get_summary(
    state: &AppState,
    user_id: ObjectId,
    days: Option<i64>,
) -> Result<MetricsSummaryDto, AppError> {
    let user = crate::auth::account::get_user(state, user_id).await?;
    let all_logs = list_body_logs(state, user_id, &ParsedRange::default()).await?;
    let today_key = today_key_vn();
    let effective_days = days.unwrap_or(90).max(14);
    let cutoff = add_days_key(&today_key, -(effective_days - 1))?;
    let points_all: Vec<WeightPoint> = all_logs
        .iter()
        .map(|l| WeightPoint {
            date_key: l.date_key.clone(),
            weight_kg: l.weight_kg,
        })
        .collect();
    let in_cutoff: Vec<WeightPoint> = points_all
        .iter()
        .filter(|p| p.date_key >= cutoff)
        .cloned()
        .collect();
    let trend: Vec<TrendPoint> = moving_average_7(&in_cutoff)
        .map_err(AppError::from)?
        .into_iter()
        .map(|r| TrendPoint {
            date_key: r.date_key,
            weight_kg: r.weight_kg,
            ma7: r.ma7,
        })
        .collect();
    let rate = weekly_weight_rate(&points_all).map(|r| WeeklyRateDto {
        recent_avg: r.recent_avg,
        previous_avg: r.previous_avg,
        weekly_rate_pct: r.weekly_rate_pct,
        weekly_rate_kg: r.weekly_rate_kg,
    });
    let warnings = build_warnings(
        &all_logs,
        user.profile.goal.as_deref(),
        user.profile.sex.as_deref(),
        &today_key,
    );
    let latest = all_logs.last().map(super::doc::to_dto);
    let previous = if all_logs.len() > 1 {
        all_logs.get(all_logs.len() - 2).map(super::doc::to_dto)
    } else {
        None
    };
    Ok(MetricsSummaryDto {
        latest: latest.map(Box::new),
        previous: previous.map(Box::new),
        trend,
        rate,
        warnings,
        count: all_logs.len() as i64,
        first_date: all_logs.first().map(|l| l.date_key.clone()),
        last_date: all_logs.last().map(|l| l.date_key.clone()),
        today_key,
        profile: SummaryProfile {
            goal: user.profile.goal.clone(),
            height_cm: user.profile.height_cm,
            sex: user.profile.sex.clone(),
            activity_level: if user.profile.activity_level.is_empty() {
                None
            } else {
                Some(user.profile.activity_level.clone())
            },
        },
    })
}

fn csv_escape(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') || value.contains('\r') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn fmt_opt_f64(v: Option<f64>) -> String {
    match v {
        Some(x) => format!("{x}"),
        None => String::new(),
    }
}

pub async fn export_csv(state: &AppState, user_id: ObjectId) -> Result<String, AppError> {
    let logs = list_body_logs(state, user_id, &ParsedRange::default()).await?;
    let header = [
        "Ngày",
        "Cân nặng (kg)",
        "% mỡ (nhập tay)",
        "% mỡ (Navy)",
        "Khối lượng nạc (kg)",
        "FFMI",
        "BMI",
        "Vòng bụng (cm)",
        "Vòng cổ (cm)",
        "Vòng mông (cm)",
        "Vòng ngực (cm)",
        "Vòng tay (cm)",
        "Vòng đùi (cm)",
        "Nhịp tim nghỉ",
        "Giấc ngủ (giờ)",
        "Số bước",
        "Calo (kcal)",
        "Protein (g)",
        "Ghi chú",
    ];
    let mut lines = vec![header
        .iter()
        .map(|h| csv_escape(h))
        .collect::<Vec<_>>()
        .join(",")];
    for log in &logs {
        let cells = [
            log.date_key.clone(),
            format!("{}", log.weight_kg),
            fmt_opt_f64(log.body_fat_pct),
            fmt_opt_f64(log.computed.body_fat_navy),
            fmt_opt_f64(log.computed.lean_mass_kg),
            fmt_opt_f64(log.computed.ffmi),
            fmt_opt_f64(log.computed.bmi),
            fmt_opt_f64(log.measurements.waist_cm),
            fmt_opt_f64(log.measurements.neck_cm),
            fmt_opt_f64(log.measurements.hip_cm),
            fmt_opt_f64(log.measurements.chest_cm),
            fmt_opt_f64(log.measurements.arm_cm),
            fmt_opt_f64(log.measurements.thigh_cm),
            fmt_opt_f64(log.resting_hr),
            fmt_opt_f64(log.sleep_hours),
            log.steps.map(|s| s.to_string()).unwrap_or_default(),
            fmt_opt_f64(log.calories),
            fmt_opt_f64(log.protein_g),
            log.notes.clone().unwrap_or_default(),
        ];
        lines.push(
            cells
                .iter()
                .map(|c| csv_escape(c))
                .collect::<Vec<_>>()
                .join(","),
        );
    }
    Ok(lines.join("\r\n"))
}

pub use super::parse::{parse_body_log, parse_metrics_range, ParsedBodyLog, ParsedRange};
