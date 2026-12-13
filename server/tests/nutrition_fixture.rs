//! Golden fixture: doi chieu engine nutrition Rust voi JS cu (gtin + mealPlan thuong).

use pt_brain_server::nutrition::{
    gtin::{
        is_valid_gtin_checksum, normalize_gtin, normalize_open_food_facts_product, parse_quantity,
        parse_serving, validate_gtin,
    },
    plan_logic::{
        add_days_to_key, compute_daily_targets, compute_meal_plan_adherence, cycle_index_for_date,
        days_between_keys, meal_plan_end_date, meal_plan_phase, meal_plan_week_windows, sum_foods,
        sum_meals, validate_meal_plan_range, AdherenceMeal, AdherencePlan, AdherencePlanDay,
        AdherencePlanMeal, FoodAmounts, Totals,
    },
};
use serde_json::{json, Value};

fn num(v: &Value) -> f64 {
    v.as_f64().expect("so")
}
fn s(v: &Value) -> &str {
    v.as_str().expect("chuoi")
}

fn totals_from(v: &Value) -> Totals {
    Totals {
        calories: v.get("calories").and_then(|x| x.as_f64()).unwrap_or(0.0),
        protein_g: v.get("proteinG").and_then(|x| x.as_f64()).unwrap_or(0.0),
        carbs_g: v.get("carbsG").and_then(|x| x.as_f64()).unwrap_or(0.0),
        fat_g: v.get("fatG").and_then(|x| x.as_f64()).unwrap_or(0.0),
    }
}

fn amounts_from(v: &Value) -> FoodAmounts {
    let t = totals_from(v);
    FoodAmounts {
        calories: t.calories,
        protein_g: t.protein_g,
        carbs_g: t.carbs_g,
        fat_g: t.fat_g,
    }
}

fn apply(case: &Value) -> Result<Value, String> {
    let fname = case["function"].as_str().expect("function");
    let input = &case["input"];
    match fname {
        "normalizeGtin" => Ok(json!(normalize_gtin(s(&input[0])))),
        "isValidGtinChecksum" => Ok(json!(is_valid_gtin_checksum(s(&input[0])))),
        "validateGtin" => {
            let v = validate_gtin(s(&input[0]));
            Ok(json!({ "ok": v.ok, "code": v.code, "message": v.message }))
        }
        "parseQuantity" => {
            Ok(serde_json::to_value(parse_quantity(s(&input[0]))).map_err(|e| e.to_string())?)
        }
        "parseServing" => {
            Ok(serde_json::to_value(parse_serving(&input[0])).map_err(|e| e.to_string())?)
        }
        "normalizeOpenFoodFactsProduct" => Ok(
            match normalize_open_food_facts_product(&input[0], s(&input[1])) {
                Some(p) => serde_json::to_value(p).map_err(|e| e.to_string())?,
                None => Value::Null,
            },
        ),
        "validateMealPlanRange" => validate_meal_plan_range(s(&input[0]), s(&input[1]))
            .map(|v| serde_json::to_value(v).map_err(|e| e.to_string()).unwrap()),
        "addDaysToKey" => add_days_to_key(s(&input[0]), num(&input[1]) as i64).map(|v| json!(v)),
        "daysBetweenKeys" => days_between_keys(s(&input[0]), s(&input[1])).map(|v| json!(v)),
        "mealPlanEndDate" => {
            meal_plan_end_date(s(&input[0]), num(&input[1]) as i64).map(|v| json!(v))
        }
        "cycleIndexForDate" => {
            cycle_index_for_date(s(&input[0]), s(&input[1]), 7).map(|v| json!(v))
        }
        "mealPlanPhase" => meal_plan_phase(s(&input[0]), s(&input[1]), s(&input[2]))
            .map(|v| serde_json::to_value(v).map_err(|e| e.to_string()).unwrap()),
        "sumFoods" => {
            let foods: Vec<FoodAmounts> = input[0]
                .as_array()
                .expect("foods")
                .iter()
                .map(amounts_from)
                .collect();
            Ok(serde_json::to_value(sum_foods(&foods)).map_err(|e| e.to_string())?)
        }
        "sumMeals" => {
            let meals: Vec<Vec<FoodAmounts>> = input[0]
                .as_array()
                .expect("meals")
                .iter()
                .map(|m| {
                    m["foods"]
                        .as_array()
                        .expect("foods")
                        .iter()
                        .map(amounts_from)
                        .collect()
                })
                .collect();
            Ok(serde_json::to_value(sum_meals(&meals)).map_err(|e| e.to_string())?)
        }
        "computeDailyTargets" => {
            let o = &input[0];
            compute_daily_targets(num(&o["tdee"]), num(&o["weightKg"]), s(&o["goal"]))
                .map(|v| serde_json::to_value(v).map_err(|e| e.to_string()).unwrap())
        }
        "computeMealPlanAdherence" => {
            let o = &input[0];
            let plan_json = &o["plan"];
            let cycle_days: Vec<AdherencePlanDay> = plan_json["cycleDays"]
                .as_array()
                .expect("cycleDays")
                .iter()
                .map(|d| AdherencePlanDay {
                    meals: d["meals"]
                        .as_array()
                        .map(|arr| {
                            arr.iter()
                                .map(|m| AdherencePlanMeal {
                                    typ: m["type"].as_str().unwrap_or("lunch").to_string(),
                                    totals: totals_from(&m["totals"]),
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                    totals: d.get("totals").map(totals_from),
                })
                .collect();
            let plan = AdherencePlan {
                start_date: plan_json["startDate"]
                    .as_str()
                    .expect("startDate")
                    .to_string(),
                end_date: plan_json["endDate"].as_str().expect("endDate").to_string(),
                cycle_days,
            };
            let meals: Vec<AdherenceMeal> = o["meals"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .map(|m| AdherenceMeal {
                            date_key: m["dateKey"].as_str().unwrap_or("").to_string(),
                            meal_type: m["mealType"].as_str().unwrap_or("lunch").to_string(),
                            totals: totals_from(&m["analysis"]["totals"]),
                        })
                        .collect()
                })
                .unwrap_or_default();
            compute_meal_plan_adherence(
                &plan,
                &meals,
                s(&o["weekStart"]),
                s(&o["weekEnd"]),
                s(&o["todayKey"]),
            )
            .map(|v| serde_json::to_value(v).map_err(|e| e.to_string()).unwrap())
        }
        "mealPlanWeekWindows" => meal_plan_week_windows(s(&input[0]), s(&input[1]))
            .map(|v| serde_json::to_value(v).map_err(|e| e.to_string()).unwrap()),
        _ => panic!("ham fixture chua ho tro: {fname}"),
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
fn golden_nutrition_fixture() {
    let path = format!(
        "{}/tests/fixtures/nutrition.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("doc {path}: {e}"));
    let fixture: Value = serde_json::from_str(&text).expect("parse fixture");
    let cases = fixture["cases"].as_array().expect("cases");
    assert!(
        cases.len() >= 35,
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
