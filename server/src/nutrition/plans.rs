//! Meal plans: CRUD, targets, adherence, reviews (tach tu service.rs).

use bson::{doc, oid::ObjectId};
use futures_util::StreamExt;

use crate::{
    app::AppState,
    auth::{account::get_user, account::today_key_vn, service::db, store::now_dt},
    calc::engine::{bmr_mifflin_st_jeor, tdee_from_bmr},
    error::AppError,
};

use super::{
    doc::{
        meal_plan_reviews_coll, meal_plans_coll, meals_coll, MealPlanDoc, MealPlanReviewDoc,
        PlanDayDoc, PlanFoodDoc, PlanMealDoc, PreferencesDoc,
    },
    plan_logic::{
        compute_daily_targets, compute_meal_plan_adherence, meal_plan_week_windows, sum_foods,
        sum_meals, sum_totals_raw, validate_meal_plan_range, AdherenceMeal, AdherencePlan,
        AdherencePlanDay, AdherencePlanMeal, DailyTargets, FoodAmounts, Totals, WeekWindow,
    },
    service::EVIDENCE_IDS,
    validation::ValidatedMealPlanCreate,
    validation_plans::VPlanDay,
};

fn amounts_of(calories: f64, protein_g: f64, carbs_g: f64, fat_g: f64) -> FoodAmounts {
    FoodAmounts {
        calories,
        protein_g,
        carbs_g,
        fat_g,
    }
}

/* Meal plans */

fn build_cycle_days(raw_days: &[VPlanDay]) -> Vec<PlanDayDoc> {
    raw_days
        .iter()
        .enumerate()
        .map(|(day_index, day)| {
            let meals: Vec<PlanMealDoc> = day
                .meals
                .iter()
                .enumerate()
                .map(|(meal_index, meal)| {
                    let foods: Vec<PlanFoodDoc> = meal
                        .foods
                        .iter()
                        .map(|f| PlanFoodDoc {
                            name: f.name.clone(),
                            portion: f.portion.clone(),
                            calories: Some(crate::calc::engine::round(f.calories, 0)),
                            protein_g: Some(crate::calc::engine::round(f.protein_g, 1)),
                            carbs_g: Some(crate::calc::engine::round(f.carbs_g, 1)),
                            fat_g: Some(crate::calc::engine::round(f.fat_g, 1)),
                        })
                        .collect();
                    let totals = sum_foods(
                        &foods
                            .iter()
                            .map(|f| {
                                amounts_of(
                                    f.calories.unwrap_or(0.0),
                                    f.protein_g.unwrap_or(0.0),
                                    f.carbs_g.unwrap_or(0.0),
                                    f.fat_g.unwrap_or(0.0),
                                )
                            })
                            .collect::<Vec<_>>(),
                    );
                    PlanMealDoc {
                        typ: meal.typ.clone().unwrap_or_else(|| {
                            ["breakfast", "lunch", "dinner", "snack"]
                                .get(meal_index.min(3))
                                .unwrap_or(&"snack")
                                .to_string()
                        }),
                        name: meal.name.clone(),
                        foods,
                        totals,
                    }
                })
                .collect();
            let totals = sum_meals(
                &meals
                    .iter()
                    .map(|m| {
                        m.foods
                            .iter()
                            .map(|f| {
                                amounts_of(
                                    f.calories.unwrap_or(0.0),
                                    f.protein_g.unwrap_or(0.0),
                                    f.carbs_g.unwrap_or(0.0),
                                    f.fat_g.unwrap_or(0.0),
                                )
                            })
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>(),
            );
            PlanDayDoc {
                label: day
                    .label
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| format!("Ngày {}", day_index + 1)),
                meals,
                totals,
            }
        })
        .collect()
}

fn average_daily_targets(cycle_days: &[PlanDayDoc]) -> Totals {
    let n = cycle_days.len().max(1) as f64;
    let summed = sum_totals_raw(&cycle_days.iter().map(|d| d.totals).collect::<Vec<_>>());
    Totals {
        calories: (summed.calories / n).round(),
        protein_g: crate::calc::engine::round(summed.protein_g / n, 1),
        carbs_g: crate::calc::engine::round(summed.carbs_g / n, 1),
        fat_g: crate::calc::engine::round(summed.fat_g / n, 1),
    }
}

async fn latest_weight(state: &AppState, user_id: ObjectId) -> Result<Option<f64>, AppError> {
    let log = crate::body::doc::logs_coll(&db(state)?)
        .find_one(doc! { "userId": user_id })
        .sort(doc! { "dateKey": -1 })
        .await?;
    Ok(log.map(|l| l.weight_kg).filter(|w| *w > 0.0))
}

pub async fn targets_for_user(
    state: &AppState,
    user: &crate::auth::store::UserDoc,
    goal: &str,
) -> Result<DailyTargets, AppError> {
    let age = crate::auth::store::age_of(user);
    let sex = user.profile.sex.clone();
    let height = user.profile.height_cm;
    let (Some(sex), Some(height), Some(age)) = (sex, height, age) else {
        return Err(AppError::bad_request(
            "Cần cập nhật giới tính, ngày sinh và chiều cao trong hồ sơ trước khi tạo plan ăn uống.",
        ));
    };
    let weight = latest_weight(state, user.id).await?.ok_or_else(|| {
        AppError::bad_request(
            "Cần ít nhất một bản ghi cân nặng trong Body Log trước khi tạo plan ăn uống.",
        )
    })?;
    let bmr = bmr_mifflin_st_jeor(&sex, weight, height, age as f64)
        .map_err(|e| AppError::bad_request(e.0))?;
    let level = if user.profile.activity_level.is_empty() {
        "moderate"
    } else {
        &user.profile.activity_level
    };
    let tdee = tdee_from_bmr(bmr, level).map_err(|e| AppError::bad_request(e.0))?;
    compute_daily_targets(tdee, weight, goal).map_err(AppError::bad_request)
}

pub fn plan_to_dto(doc: &MealPlanDoc) -> crate::contract::MealPlanDto {
    let evidence = match crate::learning::data::bundle() {
        Ok(b) => {
            let ids: Vec<String> = doc
                .evidence_ids
                .iter()
                .filter(|id| EVIDENCE_IDS.contains(&id.as_str()))
                .cloned()
                .collect();
            crate::learning::data::evidence_references(b, &ids)
                .into_iter()
                .map(|e| crate::contract::EvidenceReferenceDto {
                    id: e.id,
                    title: e.title,
                    authors: e.authors,
                    journal: e.journal,
                    year: e.year,
                    doi: e.doi,
                    pmid: e.pmid,
                })
                .collect()
        }
        Err(_) => Vec::new(),
    };
    doc.to_dto(evidence)
}

pub async fn create_meal_plan(
    state: &AppState,
    user_id: ObjectId,
    data: ValidatedMealPlanCreate,
) -> Result<MealPlanDoc, AppError> {
    let range = validate_meal_plan_range(&data.start_date, &data.end_date)
        .map_err(AppError::bad_request)?;
    let cycle_days = build_cycle_days(&data.cycle_days);
    let daily_targets = if data.source == "manual" {
        average_daily_targets(&cycle_days)
    } else {
        let user = get_user(state, user_id).await?;
        let targets = targets_for_user(state, &user, &data.goal).await?;
        Totals {
            calories: targets.calories,
            protein_g: targets.protein_g,
            carbs_g: targets.carbs_g,
            fat_g: targets.fat_g,
        }
    };
    let now = now_dt();
    let doc = MealPlanDoc {
        id: ObjectId::new(),
        user_id,
        name: data.name.clone(),
        goal: data.goal.clone(),
        start_date: range.start_date.clone(),
        end_date: range.end_date.clone(),
        duration_days: range.duration_days,
        status: "active".to_string(),
        daily_targets,
        cycle_days,
        preferences: PreferencesDoc {
            meals_per_day: data.preferences.meals_per_day,
            diet_style: data.preferences.diet_style.clone(),
            allergies: data.preferences.allergies.clone(),
            dislikes: data.preferences.dislikes.clone(),
            budget: data.preferences.budget.clone(),
            cooking_minutes: data.preferences.cooking_minutes,
            notes: data.preferences.notes.clone(),
        },
        rationale: data.rationale.clone(),
        cautions: data.cautions.clone(),
        evidence_ids: data
            .evidence_ids
            .iter()
            .filter(|id| EVIDENCE_IDS.contains(&id.as_str()))
            .cloned()
            .collect(),
        source: data.source.clone(),
        model: data.model.clone(),
        created_at: Some(now),
        updated_at: Some(now),
    };
    meal_plans_coll(&db(state)?).insert_one(&doc).await?;
    meal_plans_coll(&db(state)?)
        .update_many(
            doc! { "userId": user_id, "_id": { "$ne": doc.id }, "status": "active" },
            doc! { "$set": { "status": "archived" } },
        )
        .await?;
    Ok(doc)
}

pub async fn get_meal_plan(
    state: &AppState,
    user_id: ObjectId,
    id_str: &str,
) -> Result<MealPlanDoc, AppError> {
    let oid = crate::training::service::parse_program_id(id_str)?;
    meal_plans_coll(&db(state)?)
        .find_one(doc! { "_id": oid, "userId": user_id })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy kế hoạch ăn uống"))
}

pub async fn update_meal_plan(
    state: &AppState,
    user_id: ObjectId,
    id_str: &str,
    data: ValidatedMealPlanCreate,
) -> Result<MealPlanDoc, AppError> {
    let mut doc = get_meal_plan(state, user_id, id_str).await?;
    if doc.source != "manual" {
        return Err(AppError::bad_request(
            "Chỉ kế hoạch do bạn tự tạo mới có thể chỉnh sửa.",
        ));
    }
    let range = validate_meal_plan_range(&data.start_date, &data.end_date)
        .map_err(AppError::bad_request)?;
    let cycle_days = build_cycle_days(&data.cycle_days);
    doc.name = data.name.clone();
    doc.goal = data.goal.clone();
    doc.start_date = range.start_date.clone();
    doc.end_date = range.end_date.clone();
    doc.duration_days = range.duration_days;
    doc.daily_targets = average_daily_targets(&cycle_days);
    doc.cycle_days = cycle_days;
    doc.preferences = PreferencesDoc {
        meals_per_day: data.preferences.meals_per_day,
        diet_style: data.preferences.diet_style.clone(),
        allergies: data.preferences.allergies.clone(),
        dislikes: data.preferences.dislikes.clone(),
        budget: data.preferences.budget.clone(),
        cooking_minutes: data.preferences.cooking_minutes,
        notes: data.preferences.notes.clone(),
    };
    doc.rationale = data.rationale.clone();
    doc.cautions = data.cautions.clone();
    doc.updated_at = Some(now_dt());
    meal_plans_coll(&db(state)?)
        .replace_one(doc! { "_id": doc.id, "userId": user_id }, &doc)
        .await?;
    Ok(doc)
}

pub async fn list_meal_plans(
    state: &AppState,
    user_id: ObjectId,
) -> Result<Vec<MealPlanDoc>, AppError> {
    let mut cursor = meal_plans_coll(&db(state)?)
        .find(doc! { "userId": user_id })
        .sort(doc! { "status": 1, "startDate": -1, "createdAt": -1 })
        .limit(30)
        .await?;
    let mut out = Vec::new();
    while let Some(item) = cursor.next().await {
        out.push(item?);
    }
    Ok(out)
}

pub async fn activate_meal_plan(
    state: &AppState,
    user_id: ObjectId,
    id_str: &str,
) -> Result<MealPlanDoc, AppError> {
    let mut doc = get_meal_plan(state, user_id, id_str).await?;
    let today = today_key_vn();
    if doc.end_date < today {
        return Err(AppError::bad_request(
            "Kế hoạch này đã kết thúc, hãy tạo hoặc chọn kế hoạch mới.",
        ));
    }
    meal_plans_coll(&db(state)?)
        .update_many(
            doc! { "userId": user_id, "_id": { "$ne": doc.id }, "status": "active" },
            doc! { "$set": { "status": "archived" } },
        )
        .await?;
    doc.status = "active".to_string();
    doc.updated_at = Some(now_dt());
    meal_plans_coll(&db(state)?)
        .replace_one(doc! { "_id": doc.id, "userId": user_id }, &doc)
        .await?;
    Ok(doc)
}

pub async fn delete_meal_plan(
    state: &AppState,
    user_id: ObjectId,
    id_str: &str,
) -> Result<(), AppError> {
    let doc = get_meal_plan(state, user_id, id_str).await?;
    meal_plans_coll(&db(state)?)
        .delete_one(doc! { "_id": doc.id, "userId": user_id })
        .await?;
    meal_plan_reviews_coll(&db(state)?)
        .delete_many(doc! { "userId": user_id, "planId": doc.id })
        .await?;
    Ok(())
}

pub fn find_week(plan: &MealPlanDoc, week_start: Option<&str>) -> Result<WeekWindow, AppError> {
    let weeks =
        meal_plan_week_windows(&plan.start_date, &plan.end_date).map_err(AppError::bad_request)?;
    match week_start.filter(|s| !s.is_empty()) {
        None => {
            let today = today_key_vn();
            let started: Vec<&WeekWindow> = weeks
                .iter()
                .filter(|w| w.start.as_str() <= today.as_str())
                .collect();
            Ok(started
                .last()
                .copied()
                .cloned()
                .unwrap_or_else(|| weeks[0].clone()))
        }
        Some(ws) => weeks
            .into_iter()
            .find(|w| w.start == ws)
            .ok_or_else(|| AppError::bad_request("Tuần đánh giá không thuộc kế hoạch này")),
    }
}

pub async fn adherence_for_plan(
    state: &AppState,
    plan: &MealPlanDoc,
    week: &WeekWindow,
) -> Result<crate::nutrition::plan_logic::AdherenceStats, AppError> {
    let mut cursor = meals_coll(&db(state)?)
        .find(doc! {
            "userId": plan.user_id,
            "dateKey": { "$gte": week.start.clone(), "$lte": week.end.clone() }
        })
        .await?;
    let mut meals = Vec::new();
    while let Some(item) = cursor.next().await {
        let m = item?;
        meals.push(AdherenceMeal {
            date_key: m.date_key.clone(),
            meal_type: m.meal_type.clone(),
            totals: m.analysis.totals,
        });
    }
    let adherence_plan = AdherencePlan {
        start_date: plan.start_date.clone(),
        end_date: plan.end_date.clone(),
        cycle_days: plan
            .cycle_days
            .iter()
            .map(|d| AdherencePlanDay {
                meals: d
                    .meals
                    .iter()
                    .map(|m| AdherencePlanMeal {
                        typ: m.typ.clone(),
                        totals: m.totals,
                    })
                    .collect(),
                totals: Some(d.totals),
            })
            .collect(),
    };
    compute_meal_plan_adherence(
        &adherence_plan,
        &meals,
        &week.start,
        &week.end,
        &today_key_vn(),
    )
    .map_err(AppError::bad_request)
}

pub async fn list_plan_reviews(
    state: &AppState,
    user_id: ObjectId,
    plan: &MealPlanDoc,
) -> Result<Vec<MealPlanReviewDoc>, AppError> {
    let mut cursor = meal_plan_reviews_coll(&db(state)?)
        .find(doc! { "userId": user_id, "planId": plan.id })
        .sort(doc! { "weekStart": 1 })
        .await?;
    let mut out = Vec::new();
    while let Some(item) = cursor.next().await {
        out.push(item?);
    }
    Ok(out)
}
