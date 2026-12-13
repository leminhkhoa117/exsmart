//! Quy tac luyen tap thuan (port tu shared/training/planner.js).

use serde::Serialize;

pub const MUSCLE_GROUPS: &[&str] = &[
    "chest",
    "back",
    "shoulders",
    "biceps",
    "triceps",
    "quads",
    "hamstrings",
    "glutes",
    "calves",
    "core",
];

pub fn muscle_label(key: &str) -> &'static str {
    match key {
        "chest" => "Ngực",
        "back" => "Lưng",
        "shoulders" => "Vai",
        "biceps" => "Tay trước",
        "triceps" => "Tay sau",
        "quads" => "Đùi trước",
        "hamstrings" => "Đùi sau",
        "glutes" => "Mông",
        "thigh-inner" => "Đùi trong",
        "calves" => "Bắp chân",
        "core" => "Core",
        _ => "Core",
    }
}

pub fn split_label(split: &str) -> &'static str {
    match split {
        "full_body" => "Full body",
        "upper_lower" => "Upper / Lower",
        "ppl" => "Push / Pull / Legs",
        _ => "Tự chỉnh",
    }
}

pub fn suggest_split(days_per_week: i64) -> &'static str {
    if days_per_week <= 3 {
        "full_body"
    } else if days_per_week == 4 {
        "upper_lower"
    } else {
        "ppl"
    }
}

pub fn round_to_step(value: f64, step: f64) -> f64 {
    (value / step).round() * step
}

fn fmt_num(x: f64) -> String {
    if x.is_finite() && x.fract() == 0.0 && x.abs() < 1e15 {
        format!("{}", x as i64)
    } else {
        format!("{x}")
    }
}

#[derive(Debug, Clone)]
pub struct ProgressionSet {
    pub weight_kg: f64,
    pub reps: f64,
    pub rir: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressionSuggestion {
    pub action: String,
    pub next_weight_kg: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delta_kg: Option<f64>,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub working_sets: Option<i64>,
}

pub fn build_progression_suggestion(
    last_sets: &[ProgressionSet],
    rep_min: i64,
    rep_max: i64,
    target_rir: f64,
) -> ProgressionSuggestion {
    if last_sets.is_empty() {
        return ProgressionSuggestion {
            action: "no_data".to_string(),
            next_weight_kg: None,
            delta_kg: None,
            message: format!(
                "Buổi đầu: chọn mức tạ có thể hoàn thành {rep_min}-{rep_max} rep với RIR {}.",
                fmt_num(target_rir)
            ),
            working_sets: None,
        };
    }

    let heaviest = last_sets
        .iter()
        .map(|s| {
            if s.weight_kg.is_finite() {
                s.weight_kg
            } else {
                0.0
            }
        })
        .fold(0.0f64, f64::max);
    let all_at_top = last_sets.iter().all(|s| s.reps >= rep_max as f64);
    let rir_known = last_sets.iter().all(|s| s.rir.is_some());
    let rir_on_target = rir_known
        && last_sets
            .iter()
            .all(|s| s.rir.map(|r| r <= target_rir).unwrap_or(false));
    let working_sets = last_sets.iter().filter(|s| s.reps > 0.0).count() as i64;

    if all_at_top && rir_on_target {
        if heaviest == 0.0 {
            return ProgressionSuggestion {
                action: "add_reps".to_string(),
                next_weight_kg: Some(0.0),
                delta_kg: Some(0.0),
                message: format!(
                    "Bài không dùng tạ đã đạt {rep_max} rep với RIR ≤ {}. Thêm 1-2 rep, tăng thời gian giữ, hoặc chuyển sang biến thể khó hơn.",
                    fmt_num(target_rir)
                ),
                working_sets: None,
            };
        }
        let mut next = round_to_step(heaviest * 1.025, 2.5);
        if next <= heaviest {
            next = heaviest + 2.5;
        }
        let next_r = (next * 10.0).round() / 10.0;
        let delta = ((next - heaviest) * 10.0).round() / 10.0;
        return ProgressionSuggestion {
            action: "increase".to_string(),
            next_weight_kg: Some(next_r),
            delta_kg: Some(delta),
            message: format!(
                "Tất cả set đạt {rep_max} rep với RIR ≤ {}. Tăng lên {} kg ở buổi sau.",
                fmt_num(target_rir),
                fmt_num(next_r)
            ),
            working_sets: None,
        };
    }

    let reason = if !all_at_top {
        format!("Chưa đạt {rep_max} rep ở mọi set")
    } else if !rir_known {
        "Chưa ghi RIR nên chưa thể xác nhận mức nỗ lực".to_string()
    } else {
        format!("RIR còn cao hơn mục tiêu {}", fmt_num(target_rir))
    };
    let keep = (heaviest * 10.0).round() / 10.0;
    ProgressionSuggestion {
        action: "add_reps".to_string(),
        next_weight_kg: Some(keep),
        delta_kg: Some(0.0),
        message: format!(
            "{reason}. Giữ {} kg và cố thêm rep ({rep_min}-{rep_max}) với RIR {} trước khi tăng tạ.",
            fmt_num(keep),
            fmt_num(target_rir)
        ),
        working_sets: Some(working_sets),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeloadStatus {
    pub suggested: bool,
    pub weeks: i64,
    pub message: String,
}

pub fn deload_status(
    first_session_ms: Option<i64>,
    deload_every_weeks: Option<i64>,
    now_ms: i64,
) -> Option<DeloadStatus> {
    let every = deload_every_weeks.filter(|w| *w != 0)?;
    let Some(first) = first_session_ms else {
        return Some(DeloadStatus {
            suggested: false,
            weeks: 0,
            message: format!("Chương trình nhắc deload mỗi {every} tuần. Chưa có buổi tập nào."),
        });
    };
    let weeks = (now_ms - first).div_euclid(7 * 86400000);
    if weeks >= every {
        Some(DeloadStatus {
            suggested: true,
            weeks,
            message: format!(
                "Đã {weeks} tuần tập liên tục. Cân nhắc deload 1 tuần: giảm 40-50% số set, giữ mức tạ."
            ),
        })
    } else {
        Some(DeloadStatus {
            suggested: false,
            weeks,
            message: format!(
                "Còn {} tuần nữa đến mốc deload (mỗi {every} tuần).",
                every - weeks
            ),
        })
    }
}

#[derive(Debug, Clone)]
pub struct VolumeDayLike {
    pub exercises: Vec<VolumeExerciseLike>,
}

#[derive(Debug, Clone)]
pub struct VolumeExerciseLike {
    pub muscle_group: Option<String>,
    pub sets: f64,
}

/// Cong so set theo nhom co tu cac ngay cua giao an (thu tu chen nhu JS).
pub fn volume_from_days(days: &[VolumeDayLike]) -> serde_json::Map<String, serde_json::Value> {
    let mut volume = serde_json::Map::new();
    for day in days {
        for exercise in &day.exercises {
            let Some(muscle) = &exercise.muscle_group else {
                continue;
            };
            if muscle.is_empty() {
                continue;
            }
            let cur = volume.get(muscle).and_then(|v| v.as_f64()).unwrap_or(0.0);
            volume.insert(muscle.clone(), serde_json::Value::from(cur + exercise.sets));
        }
    }
    volume
}
