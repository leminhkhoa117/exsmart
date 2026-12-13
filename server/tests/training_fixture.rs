//! Golden fixture cho training pure functions (planner/cardio/metrics/applyChanges).

use std::collections::HashMap;

use pt_brain_server::training::{
    cardio::estimate_cardio_calories,
    doc::{ProgramDayDoc, ProgramExerciseDoc, RepRangeDoc},
    metrics::{compute_program_metrics, MetricsDay, MetricsExercise, MetricsProgram},
    planner::{
        build_progression_suggestion, deload_status, round_to_step, suggest_split,
        volume_from_days, ProgressionSet, VolumeDayLike, VolumeExerciseLike,
    },
    service::apply_changes_to_days,
    validation::ValidatedChange,
};
use serde_json::{json, Value};

fn num(v: &Value) -> f64 {
    v.as_f64().expect("so")
}
fn apply(case: &Value) -> Result<Value, String> {
    let fname = case["function"].as_str().expect("function");
    let input = &case["input"];
    match fname {
        "suggestSplit" => Ok(json!(suggest_split(num(&input[0]) as i64))),
        "roundToStep" => {
            let step = input.get(1).and_then(|v| v.as_f64()).unwrap_or(2.5);
            Ok(json!(round_to_step(num(&input[0]), step)))
        }
        "buildProgressionSuggestion" => {
            let obj = &input[0];
            let sets: Vec<ProgressionSet> = obj["lastSets"]
                .as_array()
                .expect("lastSets")
                .iter()
                .map(|s| ProgressionSet {
                    weight_kg: s["weightKg"].as_f64().unwrap_or(0.0),
                    reps: s["reps"].as_f64().unwrap_or(0.0),
                    rir: s.get("rir").and_then(|v| v.as_f64()),
                })
                .collect();
            let rep_min = obj["repMin"].as_i64().unwrap_or(8);
            let rep_max = obj["repMax"].as_i64().unwrap_or(12);
            let target_rir = obj["targetRir"].as_f64().unwrap_or(2.0);
            Ok(serde_json::to_value(build_progression_suggestion(
                &sets, rep_min, rep_max, target_rir,
            ))
            .map_err(|e| e.to_string())?)
        }
        "deloadStatus" => {
            let obj = &input[0];
            let first_ms = obj
                .get("firstSessionDate")
                .and_then(|v| v.as_str())
                .map(|s| {
                    chrono::DateTime::parse_from_rfc3339(s)
                        .expect("first date")
                        .timestamp_millis()
                });
            let every = obj.get("deloadEveryWeeks").and_then(|v| v.as_i64());
            let now_ms = chrono::DateTime::parse_from_rfc3339(obj["now"].as_str().expect("now"))
                .expect("now parse")
                .timestamp_millis();
            Ok(match deload_status(first_ms, every, now_ms) {
                Some(v) => serde_json::to_value(v).map_err(|e| e.to_string())?,
                None => Value::Null,
            })
        }
        "volumeFromDays" => {
            let days = parse_days_like(&input[0]);
            Ok(Value::Object(volume_from_days(&days)))
        }
        "estimateCardioCalories" => {
            let obj = &input[0];
            let est = estimate_cardio_calories(
                obj["activity"].as_str().expect("activity"),
                num(&obj["durationMin"]),
                obj.get("distanceKm").and_then(|v| v.as_f64()),
                num(&obj["weightKg"]),
                obj.get("intensity")
                    .and_then(|v| v.as_str())
                    .unwrap_or("moderate"),
            )?;
            Ok(serde_json::to_value(est).map_err(|e| e.to_string())?)
        }
        "computeProgramMetrics" => {
            let prog = parse_metrics_program(&input[0]);
            let mut exercise_map: HashMap<String, bool> = HashMap::new();
            if let Some(m) = input[1].as_object() {
                for (k, v) in m {
                    exercise_map.insert(k.clone(), v.as_bool().unwrap_or(false));
                }
            }
            Ok(
                serde_json::to_value(compute_program_metrics(&prog, &exercise_map))
                    .map_err(|e| e.to_string())?,
            )
        }
        "applyChangesToDays" => {
            let mut days = parse_program_days(&input[0]);
            let changes: Vec<ValidatedChange> = input[1]
                .as_array()
                .expect("changes")
                .iter()
                .map(|c| ValidatedChange {
                    day_name: c["dayName"].as_str().expect("dayName").to_string(),
                    exercise_name: c["exerciseName"]
                        .as_str()
                        .expect("exerciseName")
                        .to_string(),
                    field: c["field"].as_str().expect("field").to_string(),
                    after: num(&c["after"]),
                    reason: c
                        .get("reason")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                })
                .collect();
            let (applied, skipped) = apply_changes_to_days(&mut days, &changes);
            Ok(json!({
                "applied": serde_json::to_value(&applied).map_err(|e| e.to_string())?,
                "skipped": serde_json::to_value(&skipped).map_err(|e| e.to_string())?,
                "daysAfter": serde_json::to_value(&days).map_err(|e| e.to_string())?,
            }))
        }
        _ => panic!("ham fixture chua ho tro: {fname}"),
    }
}

fn parse_days_like(v: &Value) -> Vec<VolumeDayLike> {
    v.as_array()
        .expect("days")
        .iter()
        .map(|d| VolumeDayLike {
            exercises: d["exercises"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .map(|e| VolumeExerciseLike {
                            muscle_group: e
                                .get("muscleGroup")
                                .and_then(|x| x.as_str())
                                .map(|x| x.to_string()),
                            sets: e.get("sets").and_then(|x| x.as_f64()).unwrap_or(0.0),
                        })
                        .collect()
                })
                .unwrap_or_default(),
        })
        .collect()
}

fn parse_program_days(v: &Value) -> Vec<ProgramDayDoc> {
    v.as_array()
        .expect("days")
        .iter()
        .map(|d| ProgramDayDoc {
            name: d["name"].as_str().unwrap_or("").to_string(),
            exercises: d["exercises"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .map(|e| ProgramExerciseDoc {
                            exercise_id: None,
                            name: e["name"].as_str().unwrap_or("").to_string(),
                            muscle_group: e
                                .get("muscleGroup")
                                .and_then(|x| x.as_str())
                                .unwrap_or("")
                                .to_string(),
                            sets: e["sets"].as_i64().unwrap_or(0),
                            rep_range: RepRangeDoc {
                                min: e["repRange"]["min"].as_i64().unwrap_or(8),
                                max: e["repRange"]["max"].as_i64().unwrap_or(12),
                            },
                            target_rir: e.get("targetRir").and_then(|x| x.as_f64()).unwrap_or(2.0),
                            rest_sec: e.get("restSec").and_then(|x| x.as_i64()).unwrap_or(120),
                        })
                        .collect()
                })
                .unwrap_or_default(),
            cardio: Vec::new(),
        })
        .collect()
}

fn parse_metrics_program(v: &Value) -> MetricsProgram {
    MetricsProgram {
        days: v["days"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .map(|d| MetricsDay {
                        exercises: d["exercises"]
                            .as_array()
                            .map(|ears| {
                                ears.iter()
                                    .map(|e| MetricsExercise {
                                        name: e["name"].as_str().unwrap_or("").to_string(),
                                        muscle_group: e["muscleGroup"]
                                            .as_str()
                                            .unwrap_or("")
                                            .to_string(),
                                        sets: e["sets"].as_f64().unwrap_or(0.0),
                                        target_rir: e.get("targetRir").and_then(|x| x.as_f64()),
                                        rep_range: e.get("repRange").map(|rr| {
                                            (
                                                rr["min"].as_f64().unwrap_or(0.0),
                                                rr["max"].as_f64().unwrap_or(0.0),
                                            )
                                        }),
                                    })
                                    .collect()
                            })
                            .unwrap_or_default(),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        days_per_week: v.get("daysPerWeek").and_then(|x| x.as_f64()),
        deload_every_weeks: v.get("deloadEveryWeeks").and_then(|x| x.as_f64()),
    }
}

fn assert_close(actual: &Value, expected: &Value, path: &str) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(b)) => {
            let (x, y) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            assert!((x - y).abs() <= 1e-9, "{path}: {x} != {y}");
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: do dai mang");
            for (i, (x, y)) in a.iter().zip(b.iter()).enumerate() {
                assert_close(x, y, &format!("{path}[{i}]"));
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            let mut ka: Vec<&String> = a.keys().collect();
            let mut kb: Vec<&String> = b.keys().collect();
            ka.sort();
            kb.sort();
            assert_eq!(ka, kb, "{path}: tap khoa");
            for (k, y) in b {
                assert_close(&a[k], y, &format!("{path}.{k}"));
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

#[test]
fn golden_training_fixture() {
    let path = format!(
        "{}/tests/fixtures/training.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("doc {path}: {e}"));
    let fixture: Value = serde_json::from_str(&text).expect("parse fixture");
    let cases = fixture["cases"].as_array().expect("cases");
    assert!(
        cases.len() >= 20,
        "fixture phai co nhieu case, thay {}",
        cases.len()
    );
    for case in cases {
        let name = case["name"].as_str().unwrap_or("?");
        let fname = case["function"].as_str().unwrap_or("");
        let result = apply(case);
        if case.get("error").and_then(|v| v.as_bool()) == Some(true) {
            let msg = result.expect_err(&format!("case {name} phai loi"));
            assert_eq!(msg, case["message"].as_str().unwrap_or(""), "case {name}");
        } else if fname == "applyChangesToDays" {
            let actual = result.unwrap_or_else(|e| panic!("case {name} loi: {e}"));
            assert_close(
                &actual["applied"],
                &case["expected"]["applied"],
                &format!("{name}.applied"),
            );
            assert_close(
                &actual["skipped"],
                &case["expected"]["skipped"],
                &format!("{name}.skipped"),
            );
            // daysAfter chi doi bat cac truong thay doi (sets/repRange/targetRir), bo qua truong mac dinh Rust them vao.
            let ex_actual = &actual["daysAfter"][0]["exercises"][0];
            let ex_expected = &case["expected"]["daysAfter"][0]["exercises"][0];
            assert_eq!(ex_actual["sets"], ex_expected["sets"], "sets sau apply");
            assert_eq!(
                ex_actual["repRange"], ex_expected["repRange"],
                "repRange sau apply"
            );
            assert_close(
                &ex_actual["targetRir"],
                &ex_expected["targetRir"],
                "targetRir sau apply",
            );
        } else {
            let actual = result.unwrap_or_else(|e| panic!("case {name} loi ngoai y: {e}"));
            assert_close(&actual, &case["expected"], name);
        }
    }
}
