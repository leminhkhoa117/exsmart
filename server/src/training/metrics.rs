//! Chi so giao an (port tu programMetrics.js) - dung cho danh gia giao an o lat S6.

use std::collections::{HashMap, HashSet};

use serde::Serialize;

use super::planner::{volume_from_days, VolumeDayLike, VolumeExerciseLike};

#[derive(Debug, Clone)]
pub struct MetricsExercise {
    pub name: String,
    pub muscle_group: String,
    pub sets: f64,
    pub target_rir: Option<f64>,
    pub rep_range: Option<(f64, f64)>,
}

#[derive(Debug, Clone)]
pub struct MetricsDay {
    pub exercises: Vec<MetricsExercise>,
}

#[derive(Debug, Clone, Default)]
pub struct MetricsProgram {
    pub days: Vec<MetricsDay>,
    pub days_per_week: Option<f64>,
    pub deload_every_weeks: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MajorMuscle {
    pub muscle: String,
    pub sets: f64,
    pub frequency: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Subscore {
    pub key: String,
    pub label: String,
    pub score: i64,
    pub weight: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepRangeOut {
    pub min: i64,
    pub max: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgramMetrics {
    pub score: i64,
    pub grade: String,
    pub volume: serde_json::Map<String, serde_json::Value>,
    pub frequency: serde_json::Map<String, serde_json::Value>,
    pub total_sets: f64,
    pub exercise_count: i64,
    pub days: i64,
    pub days_per_week: f64,
    pub avg_rir: Option<f64>,
    pub avg_rep_range: Option<RepRangeOut>,
    pub compound_ratio: i64,
    pub push_pull_ratio: f64,
    pub upper_lower_ratio: f64,
    pub major_muscles: Vec<MajorMuscle>,
    pub subscores: Vec<Subscore>,
}

const MAJOR: [&str; 6] = [
    "chest",
    "back",
    "shoulders",
    "quads",
    "hamstrings",
    "glutes",
];

fn clamp100(n: f64) -> i64 {
    n.round().clamp(0.0, 100.0) as i64
}

fn ratio_score(value: f64, min: f64, max: f64, tolerance: f64) -> i64 {
    if !value.is_finite() || value <= 0.0 {
        return 0;
    }
    if value >= min && value <= max {
        return 100;
    }
    let diff = if value < min {
        min - value
    } else {
        value - max
    };
    clamp100(100.0 - (diff / tolerance) * 40.0)
}

pub fn grade_for_score(score: i64) -> &'static str {
    if score >= 90 {
        "A+"
    } else if score >= 80 {
        "A"
    } else if score >= 70 {
        "B"
    } else if score >= 60 {
        "C"
    } else {
        "D"
    }
}

/// Tinh chi so giao an tu du lieu thuan (exercise_map: name -> isCompound).
pub fn compute_program_metrics(
    program: &MetricsProgram,
    exercise_map: &HashMap<String, bool>,
) -> ProgramMetrics {
    let days_like: Vec<VolumeDayLike> = program
        .days
        .iter()
        .map(|d| VolumeDayLike {
            exercises: d
                .exercises
                .iter()
                .map(|e| VolumeExerciseLike {
                    muscle_group: Some(e.muscle_group.clone()),
                    sets: e.sets,
                })
                .collect(),
        })
        .collect();
    let volume = volume_from_days(&days_like);

    let mut frequency: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
    let (mut total_sets, mut rir_sum, mut rir_count) = (0.0f64, 0.0f64, 0i64);
    let (mut rep_min_sum, mut rep_max_sum, mut rep_count) = (0.0f64, 0.0f64, 0i64);
    let (mut compound, mut exercise_count) = (0i64, 0i64);
    let (mut push_sets, mut pull_sets, mut upper_sets, mut lower_sets) =
        (0.0f64, 0.0f64, 0.0f64, 0.0f64);

    for day in &program.days {
        let mut muscles_today: HashSet<&str> = HashSet::new();
        for ex in &day.exercises {
            let sets = ex.sets;
            total_sets += sets;
            exercise_count += 1;
            muscles_today.insert(ex.muscle_group.as_str());
            match ex.muscle_group.as_str() {
                "chest" | "shoulders" | "triceps" => push_sets += sets,
                _ => {}
            }
            match ex.muscle_group.as_str() {
                "back" | "biceps" => pull_sets += sets,
                _ => {}
            }
            match ex.muscle_group.as_str() {
                "chest" | "back" | "shoulders" | "biceps" | "triceps" => upper_sets += sets,
                "quads" | "hamstrings" | "glutes" | "calves" => lower_sets += sets,
                _ => {}
            }
            if let Some(rir) = ex.target_rir {
                rir_sum += rir;
                rir_count += 1;
            }
            if let Some((mn, mx)) = ex.rep_range {
                rep_min_sum += mn;
                rep_max_sum += mx;
                rep_count += 1;
            }
            if exercise_map.get(&ex.name).copied().unwrap_or(false) {
                compound += 1;
            }
        }
        for muscle in muscles_today {
            let cur = frequency.get(muscle).and_then(|v| v.as_i64()).unwrap_or(0);
            frequency.insert(muscle.to_string(), serde_json::Value::from(cur + 1));
        }
    }

    let avg_rir = if rir_count > 0 {
        Some(rir_sum / rir_count as f64)
    } else {
        None
    };
    let avg_rep_min = if rep_count > 0 {
        Some(rep_min_sum / rep_count as f64)
    } else {
        None
    };
    let avg_rep_max = if rep_count > 0 {
        Some(rep_max_sum / rep_count as f64)
    } else {
        None
    };
    let compound_ratio = if exercise_count > 0 {
        compound as f64 / exercise_count as f64
    } else {
        0.0
    };
    let push_pull_ratio = if pull_sets > 0.0 {
        push_sets / pull_sets
    } else if push_sets > 0.0 {
        2.0
    } else {
        1.0
    };
    let upper_lower_ratio = if lower_sets > 0.0 {
        upper_sets / lower_sets
    } else if upper_sets > 0.0 {
        2.0
    } else {
        1.0
    };

    let major_muscles: Vec<MajorMuscle> = MAJOR
        .iter()
        .map(|m| MajorMuscle {
            muscle: m.to_string(),
            sets: volume.get(*m).and_then(|v| v.as_f64()).unwrap_or(0.0),
            frequency: frequency.get(*m).and_then(|v| v.as_i64()).unwrap_or(0),
        })
        .collect();

    let volume_score = clamp100(
        major_muscles
            .iter()
            .map(|item| {
                if item.sets == 0.0 {
                    20.0
                } else if item.sets < 6.0 {
                    35.0
                } else if item.sets <= 20.0 {
                    100.0
                } else if item.sets <= 25.0 {
                    70.0
                } else {
                    40.0
                }
            })
            .sum::<f64>()
            / major_muscles.len() as f64,
    );
    let frequency_score = clamp100(
        major_muscles
            .iter()
            .map(|item| {
                if item.frequency >= 3 {
                    100.0
                } else if item.frequency == 2 {
                    90.0
                } else if item.frequency == 1 {
                    50.0
                } else {
                    0.0
                }
            })
            .sum::<f64>()
            / major_muscles.len() as f64,
    );
    let balance_score = clamp100(
        (ratio_score(push_pull_ratio, 0.8, 1.25, 0.35)
            + ratio_score(upper_lower_ratio, 0.8, 1.25, 0.35)) as f64
            / 2.0,
    );
    let effort_score = clamp100(match avg_rir {
        None => 50.0,
        Some(r) if (1.0..=3.0).contains(&r) => 100.0,
        Some(r) if r < 1.0 => 55.0,
        Some(_) => 70.0,
    });
    let days_per_week_num = program
        .days_per_week
        .filter(|v| *v != 0.0)
        .unwrap_or(program.days.len() as f64);
    let recovery_score = clamp100(
        (if days_per_week_num <= 6.0 { 70.0 } else { 30.0 })
            + match program.deload_every_weeks {
                Some(w) if (4.0..=8.0).contains(&w) => 30.0,
                _ => 10.0,
            },
    );
    let specificity_score = clamp100(
        (if compound_ratio >= 0.35 {
            50.0
        } else {
            compound_ratio * 100.0
        }) + match avg_rep_max {
            Some(mx) if (6.0..=15.0).contains(&mx) => 50.0,
            _ => 25.0,
        },
    );
    let all_have_ranges = program.days.iter().all(|d| {
        d.exercises
            .iter()
            .all(|e| e.rep_range.is_some() && e.target_rir.is_some())
    });
    let progression_score = clamp100(
        (if all_have_ranges { 70.0 } else { 30.0 })
            + if program.deload_every_weeks.is_some() {
                30.0
            } else {
                0.0
            },
    );

    let subscores = vec![
        Subscore {
            key: "volume".into(),
            label: "Volume".into(),
            score: volume_score,
            weight: 0.3,
        },
        Subscore {
            key: "frequency".into(),
            label: "Tần suất".into(),
            score: frequency_score,
            weight: 0.2,
        },
        Subscore {
            key: "balance".into(),
            label: "Cân bằng".into(),
            score: balance_score,
            weight: 0.15,
        },
        Subscore {
            key: "effort".into(),
            label: "Mức nỗ lực (RIR)".into(),
            score: effort_score,
            weight: 0.15,
        },
        Subscore {
            key: "recovery".into(),
            label: "Hồi phục & deload".into(),
            score: recovery_score,
            weight: 0.1,
        },
        Subscore {
            key: "specificity".into(),
            label: "Đặc hiệu mục tiêu".into(),
            score: specificity_score,
            weight: 0.1,
        },
        Subscore {
            key: "progression".into(),
            label: "Tiến bộ".into(),
            score: progression_score,
            weight: 0.1,
        },
    ];
    let weight_sum: f64 = subscores.iter().map(|s| s.weight).sum();
    let score = clamp100(
        subscores
            .iter()
            .map(|s| s.score as f64 * s.weight)
            .sum::<f64>()
            / weight_sum,
    );

    ProgramMetrics {
        score,
        grade: grade_for_score(score).to_string(),
        volume,
        frequency,
        total_sets,
        exercise_count,
        days: program.days.len() as i64,
        days_per_week: days_per_week_num,
        avg_rir: avg_rir.map(|v| (v * 10.0).round() / 10.0),
        avg_rep_range: match (avg_rep_min, avg_rep_max) {
            (Some(mn), Some(mx)) if mn != 0.0 && mx != 0.0 => Some(RepRangeOut {
                min: mn.round() as i64,
                max: mx.round() as i64,
            }),
            _ => None,
        },
        compound_ratio: (compound_ratio * 100.0).round() as i64,
        push_pull_ratio: (push_pull_ratio * 100.0).round() / 100.0,
        upper_lower_ratio: (upper_lower_ratio * 100.0).round() / 100.0,
        major_muscles,
        subscores,
    }
}
