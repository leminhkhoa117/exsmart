//! Summary/next + ghi nhan tien do hoc (tach tu service.rs).

use std::collections::HashSet;

use bson::{doc, oid::ObjectId};
use serde_json::{json, Value};

use crate::{
    app::AppState,
    auth::{service::db, store::now_dt},
    contract::{
        AppliedLessonDto, ContinueLessonDto, LearningSummaryDto, LearningTotalsDto,
        LearningWeekDto, ReviewCandidateDto,
    },
    error::AppError,
};

use super::{
    data::bundle,
    doc::{events_coll, progress_coll, CurriculumProgressDoc, LearningEventDoc},
    service::{
        load_events_since, load_progress, recommendations_for_user, LearningContext, DAY_MS,
    },
};

fn review_candidates(rows: &[CurriculumProgressDoc], limit: usize) -> Vec<ReviewCandidateDto> {
    let b = match bundle() {
        Ok(b) => b,
        Err(_) => return Vec::new(),
    };
    let mut filtered: Vec<&CurriculumProgressDoc> = rows
        .iter()
        .filter(|r| r.quiz_attempts > 0 && r.quiz_best < 80)
        .collect();
    filtered.sort_by_key(|r| {
        r.last_viewed_at
            .or(r.updated_at)
            .map(|d| d.timestamp_millis())
            .unwrap_or(0)
    });
    filtered
        .into_iter()
        .take(limit)
        .filter_map(|row| {
            b.lessons
                .iter()
                .find(|l| l.slug == row.lesson_slug)
                .map(|lesson| ReviewCandidateDto {
                    slug: lesson.slug.clone(),
                    title: lesson.title.clone(),
                    minutes: lesson.minutes,
                    quiz_best: row.quiz_best,
                    mastery: row.mastery,
                    reason: "Điểm quiz dưới 80% — ôn lại để nhớ lâu".to_string(),
                })
        })
        .collect()
}

fn continue_lesson_dto(rows: &[CurriculumProgressDoc]) -> Option<ContinueLessonDto> {
    let b = bundle().ok()?;
    let mut reading: Vec<&CurriculumProgressDoc> =
        rows.iter().filter(|r| r.status == "reading").collect();
    reading.sort_by_key(|r| {
        std::cmp::Reverse(
            r.last_viewed_at
                .or(r.updated_at)
                .map(|d| d.timestamp_millis())
                .unwrap_or(0),
        )
    });
    let target = reading
        .first()
        .and_then(|row| b.lessons.iter().find(|l| l.slug == row.lesson_slug))
        .or_else(|| {
            b.lessons.iter().find(|l| {
                !rows
                    .iter()
                    .any(|r| r.lesson_slug == l.slug && r.status == "completed")
            })
        });
    target.map(|l| ContinueLessonDto {
        slug: l.slug.clone(),
        title: l.title.clone(),
        minutes: l.minutes,
    })
}

fn count_streak(events: &[LearningEventDoc]) -> i64 {
    let days: HashSet<String> = events
        .iter()
        .filter_map(|e| e.created_at)
        .map(|t| {
            chrono::DateTime::from_timestamp_millis(t.timestamp_millis())
                .map(|dt| dt.format("%Y-%m-%d").to_string())
                .unwrap_or_default()
        })
        .collect();
    let now_ms = now_dt().timestamp_millis();
    let mut streak = 0i64;
    for offset in 0..60 {
        let day_ms = now_ms - offset * DAY_MS;
        let Some(dt) = chrono::DateTime::from_timestamp_millis(day_ms) else {
            break;
        };
        let key = dt.format("%Y-%m-%d").to_string();
        if !days.contains(&key) {
            break;
        }
        streak += 1;
    }
    streak
}

pub async fn learning_summary(
    state: &AppState,
    user_id: ObjectId,
) -> Result<LearningSummaryDto, AppError> {
    let b = bundle().map_err(|_| AppError::internal())?;
    let now_ms = now_dt().timestamp_millis();
    let week_since = now_ms - 7 * DAY_MS;
    let month_since = now_ms - 30 * DAY_MS;
    let progress_by = load_progress(state, user_id).await?;
    let progress_rows: Vec<CurriculumProgressDoc> = progress_by.into_values().collect();
    let all_events = load_events_since(state, user_id, month_since).await?;
    let week_events: Vec<&LearningEventDoc> = all_events
        .iter()
        .filter(|e| {
            e.created_at
                .map(|t| t.timestamp_millis() >= week_since)
                .unwrap_or(false)
        })
        .collect();

    let applied: Vec<&&LearningEventDoc> =
        week_events.iter().filter(|e| e.typ == "apply").collect();
    let mut applied_slugs: Vec<String> = Vec::new();
    for e in &applied {
        if !e.lesson_slug.is_empty() && !applied_slugs.contains(&e.lesson_slug) {
            applied_slugs.push(e.lesson_slug.clone());
        }
    }
    let applied_lessons: Vec<AppliedLessonDto> = applied_slugs
        .iter()
        .filter_map(|slug| {
            b.lessons
                .iter()
                .find(|l| &l.slug == slug)
                .map(|lesson| AppliedLessonDto {
                    slug: slug.clone(),
                    title: lesson.title.clone(),
                    count: applied.iter().filter(|e| &e.lesson_slug == slug).count() as i64,
                })
        })
        .collect();
    let viewed_slugs: HashSet<&str> = week_events
        .iter()
        .filter(|e| e.typ == "view")
        .map(|e| e.lesson_slug.as_str())
        .collect();
    let completed = progress_rows
        .iter()
        .filter(|r| r.status == "completed")
        .count() as i64;
    let mastery_avg = if progress_rows.is_empty() {
        0
    } else {
        (progress_rows.iter().map(|r| r.mastery).sum::<i64>() as f64 / progress_rows.len() as f64)
            .round() as i64
    };

    Ok(LearningSummaryDto {
        continue_lesson: continue_lesson_dto(&progress_rows),
        review_due: review_candidates(&progress_rows, 3),
        totals: LearningTotalsDto {
            completed,
            total: b.lessons.len() as i64,
            mastery_avg,
            applied_actions: progress_rows
                .iter()
                .map(|r| r.applied_actions.len() as i64)
                .sum(),
        },
        week: LearningWeekDto {
            views: week_events.iter().filter(|e| e.typ == "view").count() as i64,
            quizzes: week_events.iter().filter(|e| e.typ == "quiz").count() as i64,
            applies: applied.len() as i64,
            unique_viewed: viewed_slugs.len() as i64,
            unique_applied: applied_slugs.len() as i64,
            applied_lessons,
        },
        streak_days: count_streak(&all_events),
    })
}

pub async fn next_learning(
    state: &AppState,
    user_id: ObjectId,
    goal: Option<String>,
    experience: Option<String>,
    conditions: Vec<String>,
) -> Result<Value, AppError> {
    let ctx = LearningContext {
        goal: goal.unwrap_or_default(),
        experience: experience.unwrap_or_default(),
        conditions,
        ..Default::default()
    };
    let recommendations = recommendations_for_user(state, user_id, "dashboard", &ctx, 2).await?;
    let summary = learning_summary(state, user_id).await?;
    let mut obj = serde_json::to_value(&summary).map_err(|_| AppError::internal())?;
    if let Value::Object(ref mut map) = obj {
        map.insert(
            "recommendations".to_string(),
            serde_json::to_value(&recommendations).map_err(|_| AppError::internal())?,
        );
    }
    Ok(obj)
}

pub(crate) async fn create_event(
    state: &AppState,
    user_id: ObjectId,
    typ: &str,
    lesson_slug: &str,
    surface: &str,
    metadata: Option<Value>,
) {
    let doc = LearningEventDoc {
        id: ObjectId::new(),
        user_id,
        typ: typ.to_string(),
        lesson_slug: lesson_slug.to_string(),
        surface: surface.to_string(),
        context_key: None,
        metadata,
        created_at: Some(now_dt()),
    };
    if let Err(e) = events_coll(&db(state).expect("db")).insert_one(&doc).await {
        tracing::warn!(error = %e, "Ghi learning event that bai");
    }
}

pub async fn record_view(state: &AppState, user_id: ObjectId, lesson_slug: &str, surface: &str) {
    let database = match db(state) {
        Ok(d) => d,
        Err(_) => return,
    };
    let now = now_dt();
    let _ = progress_coll(&database)
        .update_one(
            doc! { "userId": user_id, "lessonSlug": lesson_slug },
            doc! {
                "$set": { "lastViewedAt": now, "updatedAt": now },
                "$setOnInsert": {
                    "userId": user_id, "lessonSlug": lesson_slug,
                    "status": "reading", "createdAt": now,
                }
            },
        )
        .upsert(true)
        .await;
    let recent_since = bson::DateTime::from_millis(now.timestamp_millis() - 30 * 60 * 1000);
    let recent = events_coll(&database)
        .find_one(doc! {
            "userId": user_id, "type": "view", "lessonSlug": lesson_slug,
            "surface": surface, "createdAt": { "$gte": recent_since }
        })
        .await
        .ok()
        .flatten()
        .is_some();
    if !recent {
        create_event(state, user_id, "view", lesson_slug, surface, None).await;
    }
}

pub async fn record_quiz_result(
    state: &AppState,
    user_id: ObjectId,
    lesson_slug: &str,
    score: i64,
) -> Result<Option<i64>, AppError> {
    let database = db(state)?;
    let now = now_dt();
    progress_coll(&database)
        .update_one(
            doc! { "userId": user_id, "lessonSlug": lesson_slug },
            doc! { "$set": { "lastViewedAt": now, "updatedAt": now } },
        )
        .await?;
    let Some(doc) = progress_coll(&database)
        .find_one(doc! { "userId": user_id, "lessonSlug": lesson_slug })
        .await?
    else {
        return Ok(None);
    };
    let from_best = ((doc.quiz_best as f64) * 0.6).round() as i64;
    let from_score = ((score as f64) * 0.6).round() as i64;
    let mastery = from_best.max(from_score).min(100);
    let applied_bonus = ((doc.applied_actions.len() as i64) * 10).min(40);
    let next_mastery = (from_best + applied_bonus).max(mastery).min(100);
    progress_coll(&database)
        .update_one(
            doc! { "_id": doc.id },
            doc! { "$set": { "mastery": next_mastery } },
        )
        .await?;
    create_event(
        state,
        user_id,
        "quiz",
        lesson_slug,
        "",
        Some(json!({ "score": score })),
    )
    .await;
    Ok(Some(next_mastery))
}

pub async fn apply_lesson_action(
    state: &AppState,
    user_id: ObjectId,
    lesson_slug: &str,
    action_type: &str,
    label: &str,
    surface: &str,
    payload: Option<Value>,
) -> Result<(CurriculumProgressDoc, i64), AppError> {
    let database = db(state)?;
    let now = now_dt();
    let mut action_doc = doc! {
        "actionType": action_type,
        "label": label,
        "surface": surface,
        "at": now,
    };
    if let Some(p) = &payload {
        action_doc.insert(
            "payload",
            bson::to_bson(p).map_err(|_| AppError::internal())?,
        );
    }
    progress_coll(&database)
        .update_one(
            doc! { "userId": user_id, "lessonSlug": lesson_slug },
            doc! {
                "$set": { "lastViewedAt": now, "updatedAt": now },
                "$push": { "appliedActions": action_doc },
                "$setOnInsert": {
                    "userId": user_id, "lessonSlug": lesson_slug,
                    "status": "reading", "createdAt": now,
                }
            },
        )
        .upsert(true)
        .await?;
    let mut doc = progress_coll(&database)
        .find_one(doc! { "userId": user_id, "lessonSlug": lesson_slug })
        .await?
        .ok_or_else(AppError::internal)?;
    let applied_count = doc.applied_actions.len() as i64;
    let mastery =
        (((doc.quiz_best as f64) * 0.6).round() as i64 + (applied_count * 10).min(40)).min(100);
    if mastery != doc.mastery {
        progress_coll(&database)
            .update_one(
                doc! { "_id": doc.id },
                doc! { "$set": { "mastery": mastery } },
            )
            .await?;
        doc.mastery = mastery;
    }
    create_event(
        state,
        user_id,
        "apply",
        lesson_slug,
        surface,
        Some(json!({ "actionType": action_type, "label": label })),
    )
    .await;
    Ok((doc, mastery))
}

pub async fn dismiss_recommendation(
    state: &AppState,
    user_id: ObjectId,
    lesson_slug: &str,
    surface: &str,
) {
    create_event(state, user_id, "dismiss", lesson_slug, surface, None).await;
}

pub async fn mark_completed(state: &AppState, user_id: ObjectId, lesson_slug: &str) {
    create_event(state, user_id, "complete", lesson_slug, "", None).await;
}
