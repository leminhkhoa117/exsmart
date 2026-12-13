//! Golden fixture: doi chieu engine Rust voi hanh vi JS cu (shared/calculators).

use pt_brain_server::calc::engine::*;
use serde_json::{json, Value};

fn num(v: &Value) -> f64 {
    v.as_f64().expect("so")
}
fn s(v: &Value) -> &str {
    v.as_str().expect("chuoi")
}
fn opt_num(obj: &Value, key: &str) -> Option<f64> {
    obj.get(key).and_then(|v| v.as_f64())
}

fn conv<T>(r: CalcResult<T>) -> Result<Value, String>
where
    T: serde::Serialize,
{
    r.and_then(|v| serde_json::to_value(v).map_err(|e| CalcError(e.to_string())))
        .map_err(|e| e.0)
}

fn apply(case: &Value) -> Result<Value, String> {
    let fname = case["function"].as_str().expect("function");
    let input = &case["input"];
    match fname {
        "epley1RM" => conv(epley_1rm(num(&input[0]), num(&input[1])).map(|v| json!(v))),
        "brzycki1RM" => conv(brzycki_1rm(num(&input[0]), num(&input[1])).map(|v| json!(v))),
        "estimateOneRepMax" => conv(estimate_one_rep_max(
            num(&input["weightKg"]),
            num(&input["reps"]),
        )),
        "percent1RMTable" => conv(percent_1rm_table(num(&input[0]))),
        "bmrMifflinStJeor" => conv(
            bmr_mifflin_st_jeor(
                s(&input["sex"]),
                num(&input["weightKg"]),
                num(&input["heightCm"]),
                num(&input["age"]),
            )
            .map(|v| json!(v)),
        ),
        "tdeeFromBmr" => conv(tdee_from_bmr(num(&input[0]), s(&input[1])).map(|v| json!(v))),
        "calorieTarget" => conv(calorie_target(num(&input[0]), s(&input[1]))),
        "macroSplit" => conv(macro_split(
            num(&input["weightKg"]),
            num(&input["calories"]),
            opt_num(input, "proteinPerKg"),
            opt_num(input, "fatPerKg"),
        )),
        "navyBodyFat" => conv(
            navy_body_fat(
                s(&input["sex"]),
                num(&input["heightCm"]),
                num(&input["neckCm"]),
                num(&input["waistCm"]),
                opt_num(input, "hipCm"),
            )
            .map(|v| json!(v)),
        ),
        "leanBodyMass" => conv(lean_body_mass(num(&input[0]), num(&input[1])).map(|v| json!(v))),
        "ffmi" => conv(ffmi(num(&input[0]), num(&input[1]))),
        "bmi" => conv(bmi(num(&input[0]), num(&input[1]))),
        "bodyComposition" => conv(body_composition(
            input.get("sex").and_then(|v| v.as_str()),
            num(&input["heightCm"]),
            num(&input["weightKg"]),
            opt_num(input, "neckCm"),
            opt_num(input, "waistCm"),
            opt_num(input, "hipCm"),
        )),
        "hrZones" => conv(hr_zones(
            opt_num(input, "age"),
            opt_num(input, "maxHr"),
            opt_num(input, "restingHr"),
        )),
        "tonnage" => conv(tonnage(&parse_sets(&input[0])).map(|v| json!(v))),
        "setsByMuscle" => Ok(json!(sets_by_muscle(&parse_sets(&input[0])))),
        "volumeStatus" => {
            let vol = input[0].as_object().expect("volume obj").clone();
            conv(Ok(volume_status(&vol, 10.0, 20.0)))
        }
        "movingAverage7" => conv(moving_average_7(&parse_points(&input[0]))),
        "weeklyWeightRate" => {
            let pts = parse_points(&input[0]);
            Ok(match weekly_weight_rate(&pts) {
                Some(v) => serde_json::to_value(v).map_err(|e| e.to_string())?,
                None => Value::Null,
            })
        }
        _ => panic!("ham fixture chua ho tro: {fname}"),
    }
}

fn parse_sets(v: &Value) -> Vec<SetAmount> {
    v.as_array()
        .expect("sets array")
        .iter()
        .map(|item| SetAmount {
            weight_kg: item.get("weightKg").and_then(|x| x.as_f64()).unwrap_or(0.0),
            reps: item.get("reps").and_then(|x| x.as_f64()).unwrap_or(0.0),
            muscle_group: item
                .get("muscleGroup")
                .and_then(|x| x.as_str())
                .map(|x| x.to_string()),
        })
        .collect()
}

fn parse_points(v: &Value) -> Vec<WeightPoint> {
    v.as_array()
        .expect("logs array")
        .iter()
        .map(|item| WeightPoint {
            date_key: item["dateKey"].as_str().expect("dateKey").to_string(),
            weight_kg: item["weightKg"].as_f64().expect("weightKg"),
        })
        .collect()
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
fn golden_calculators_fixture() {
    let path = format!(
        "{}/tests/fixtures/calculators.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("doc {path}: {e}"));
    let fixture: Value = serde_json::from_str(&text).expect("parse fixture");
    let cases = fixture["cases"].as_array().expect("cases");
    assert!(
        cases.len() >= 30,
        "fixture phai co nhieu case, thay {}",
        cases.len()
    );
    for case in cases {
        let name = case["name"].as_str().unwrap_or("?");
        let result = apply(case);
        if case.get("error").and_then(|v| v.as_bool()) == Some(true) {
            let msg = result.expect_err(&format!("case {name} phai loi"));
            assert_eq!(msg, case["message"].as_str().unwrap_or(""), "case {name}");
        } else {
            let actual = result.unwrap_or_else(|e| panic!("case {name} loi ngoai y: {e}"));
            assert_close(&actual, &case["expected"], name);
        }
    }
}
