use std::collections::{HashMap, HashSet};

use bson::{doc, oid::ObjectId};
use futures_util::StreamExt;
use serde_json::Value;

use crate::{
    app::AppState,
    auth::{service::db, store::now_dt},
    contract::RecommendationDto,
    error::AppError,
};

use super::{
    data::{bundle, Lesson, LessonMeta},
    doc::{events_coll, progress_coll, CurriculumProgressDoc, LearningEventDoc},
};

pub(crate) const DAY_MS: i64 = 24 * 60 * 60 * 1000;
const REVIEW_DAYS: i64 = 7;
const EVENT_RETENTION_DAYS: i64 = 30;

#[derive(Debug, Clone, Default)]
pub struct LearningContext {
    pub goal: String,
    pub experience: String,
    pub conditions: Vec<String>,
    pub muscles: Vec<String>,
    pub exercises: Vec<String>,
    pub calculators: Vec<String>,
    pub groups: Vec<String>,
    pub region: String,
    pub query: String,
}

pub fn as_array(value: &Value) -> Vec<String> {
    match value {
        Value::Array(arr) => arr
            .iter()
            .filter(|v| !v.is_null())
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect(),
        Value::Null => Vec::new(),
        other => other
            .as_str()
            .map(|s| {
                s.split(',')
                    .map(|i| i.trim().to_string())
                    .filter(|i| !i.is_empty())
                    .collect()
            })
            .unwrap_or_default(),
    }
}

fn intersects(left: Option<&Vec<String>>, right: &[String]) -> bool {
    match left {
        None => true,
        Some(list) => {
            if list.is_empty() {
                return true;
            }
            list.iter().any(|item| right.contains(item))
        }
    }
}

fn lesson_text(lesson: &Lesson) -> String {
    let mut parts: Vec<String> = vec![lesson.title.clone(), lesson.subtitle.clone()];
    parts.extend(lesson.objectives.clone());
    for term in &lesson.terms {
        parts.push(format!("{} {} {}", term.en, term.vi, term.def));
    }
    parts.join(" ").to_lowercase()
}

fn context_score(
    lesson: &Lesson,
    meta: &LessonMeta,
    surface: &str,
    ctx: &LearningContext,
) -> (i64, Vec<String>) {
    let mut score: i64 = 0;
    let mut reasons: Vec<String> = Vec::new();
    let goal_list: Vec<String> = if ctx.goal.is_empty() {
        Vec::new()
    } else {
        vec![ctx.goal.clone()]
    };
    let exp_list: Vec<String> = if ctx.experience.is_empty() {
        Vec::new()
    } else {
        vec![ctx.experience.clone()]
    };

    for context in &meta.contexts {
        if context.surface != surface {
            continue;
        }
        let m = &context.match_;
        let goals = m.as_ref().and_then(|x| x.goals.as_ref());
        let experience = m.as_ref().and_then(|x| x.experience.as_ref());
        let conditions = m.as_ref().and_then(|x| x.conditions.as_ref());
        let muscles = m.as_ref().and_then(|x| x.muscles.as_ref());
        let exercises = m.as_ref().and_then(|x| x.exercises.as_ref());
        let calculators = m.as_ref().and_then(|x| x.calculators.as_ref());
        let groups = m.as_ref().and_then(|x| x.groups.as_ref());

        if !intersects(goals, &goal_list) {
            continue;
        }
        if goals.map(|g| !g.is_empty()).unwrap_or(false) && ctx.goal.is_empty() {
            continue;
        }
        if !intersects(experience, &exp_list) {
            continue;
        }
        if !intersects(conditions, &ctx.conditions) {
            continue;
        }
        if !intersects(muscles, &ctx.muscles) {
            continue;
        }
        if !intersects(exercises, &ctx.exercises) {
            continue;
        }
        if !intersects(calculators, &ctx.calculators) {
            continue;
        }
        if !intersects(groups, &ctx.groups) {
            continue;
        }

        score += 10 * (context.weight.unwrap_or(1.0) as i64);
        if conditions.map(|c| !c.is_empty()).unwrap_or(false)
            && intersects(conditions, &ctx.conditions)
        {
            reasons.push("Phù hợp với bệnh nền / chấn thương trong hồ sơ".to_string());
        }
        if muscles.map(|c| !c.is_empty()).unwrap_or(false) && intersects(muscles, &ctx.muscles) {
            reasons.push("Liên quan trực tiếp tới cơ đang chọn".to_string());
        }
        if exercises.map(|c| !c.is_empty()).unwrap_or(false)
            && intersects(exercises, &ctx.exercises)
        {
            reasons.push("Liên quan tới bài tập đang log".to_string());
        }
        if calculators.map(|c| !c.is_empty()).unwrap_or(false)
            && intersects(calculators, &ctx.calculators)
        {
            reasons.push("Giải thích chỉ số bạn đang xem".to_string());
        }
    }

    if surface == "muscle.atlas" && !ctx.groups.is_empty() {
        if let Ok(b) = bundle() {
            let group_lessons = b
                .contexts
                .anatomy_group_lessons
                .get(&ctx.groups[0])
                .cloned()
                .unwrap_or_else(|| {
                    b.contexts
                        .anatomy_group_lessons
                        .get("lower-limb")
                        .cloned()
                        .unwrap_or_default()
                });
            if group_lessons.iter().any(|slug| slug == &lesson.slug) {
                score += 14;
                reasons.push("Bài nền tảng cho vùng giải phẫu đang chọn".to_string());
            }
        }
    }

    if surface == "research.reader" && !ctx.query.is_empty() {
        let words: Vec<String> = ctx
            .query
            .split_whitespace()
            .filter(|w| w.chars().count() >= 4)
            .take(8)
            .map(|s| s.to_string())
            .collect();
        let text = lesson_text(lesson);
        let hits = words.iter().filter(|w| text.contains(w.as_str())).count() as i64;
        if hits > 0 {
            let title_lower = lesson.title.to_lowercase();
            let title_hits = words
                .iter()
                .filter(|w| title_lower.contains(w.as_str()))
                .count() as i64;
            score += (hits * 3).min(12) + title_hits * 3;
            reasons.push("Cùng chủ đề với bài báo đang đọc".to_string());
        }
    }

    (score, reasons)
}

fn progress_adjustment(progress: Option<&CurriculumProgressDoc>) -> (i64, String) {
    let Some(progress) = progress else {
        return (4, "Bài chưa đọc".to_string());
    };
    let mut score = 0i64;
    if progress.status == "reading" {
        score += 3;
    }
    if progress.status == "completed" {
        score -= 4;
    }
    if progress.quiz_attempts > 0 && progress.quiz_best < 70 {
        score += 4;
        return (score, "Bạn làm quiz chưa cao — nên ôn lại".to_string());
    }
    if progress.mastery >= 80 {
        score -= 4;
    }
    let reason = if progress.status == "reading" {
        "Đang đọc dở".to_string()
    } else {
        String::new()
    };
    (score, reason)
}

pub(crate) async fn load_events_since(
    state: &AppState,
    user_id: ObjectId,
    since_ms: i64,
) -> Result<Vec<LearningEventDoc>, AppError> {
    let since = bson::DateTime::from_millis(since_ms);
    let mut cursor = events_coll(&db(state)?)
        .find(doc! { "userId": user_id, "createdAt": { "$gte": since } })
        .await?;
    let mut out = Vec::new();
    while let Some(item) = cursor.next().await {
        out.push(item?);
    }
    Ok(out)
}

pub(crate) async fn load_progress(
    state: &AppState,
    user_id: ObjectId,
) -> Result<HashMap<String, CurriculumProgressDoc>, AppError> {
    let mut cursor = progress_coll(&db(state)?)
        .find(doc! { "userId": user_id })
        .await?;
    let mut map = HashMap::new();
    while let Some(item) = cursor.next().await {
        let doc = item?;
        map.insert(doc.lesson_slug.clone(), doc);
    }
    Ok(map)
}

pub async fn recommendations_for_user(
    state: &AppState,
    user_id: ObjectId,
    surface: &str,
    ctx: &LearningContext,
    limit: i64,
) -> Result<Vec<RecommendationDto>, AppError> {
    let b = bundle().map_err(|e| {
        tracing::error!(error = %e, "Bundle giao trinh loi");
        AppError::internal()
    })?;
    let now_ms = now_dt().timestamp_millis();
    let since = now_ms - EVENT_RETENTION_DAYS * DAY_MS;
    let recent_since = now_ms - REVIEW_DAYS * DAY_MS;
    let progress_by = load_progress(state, user_id).await?;
    let events = load_events_since(state, user_id, since).await?;

    let dismissed: HashSet<String> = events
        .iter()
        .filter(|e| {
            e.typ == "dismiss"
                && e.surface == surface
                && e.created_at
                    .map(|t| t.timestamp_millis() >= recent_since)
                    .unwrap_or(false)
                && !e.lesson_slug.is_empty()
        })
        .map(|e| e.lesson_slug.clone())
        .collect();
    let viewed_recent: HashSet<String> = events
        .iter()
        .filter(|e| {
            e.typ == "view"
                && e.created_at
                    .map(|t| t.timestamp_millis() >= recent_since)
                    .unwrap_or(false)
        })
        .map(|e| e.lesson_slug.clone())
        .collect();
    let applied_recent: HashSet<String> = events
        .iter()
        .filter(|e| {
            e.typ == "apply"
                && e.created_at
                    .map(|t| t.timestamp_millis() >= recent_since)
                    .unwrap_or(false)
        })
        .map(|e| e.lesson_slug.clone())
        .collect();

    let mut scored: Vec<(i64, usize, RecommendationDto)> = Vec::new();
    for (order_index, lesson) in b.lessons.iter().enumerate() {
        if dismissed.contains(&lesson.slug) {
            continue;
        }
        let Some(meta) = b.contexts.per_lesson.get(&lesson.slug) else {
            continue;
        };
        let (context_points, reasons) = context_score(lesson, meta, surface, ctx);
        if context_points <= 0 {
            continue;
        }
        let progress = progress_by.get(&lesson.slug);
        let (adjustment_score, adjustment_reason) = progress_adjustment(progress);
        let mut score = context_points + adjustment_score;
        if viewed_recent.contains(&lesson.slug) {
            score -= 6;
        }
        if applied_recent.contains(&lesson.slug) {
            score -= 3;
        }
        if score <= 0 {
            continue;
        }
        let reason = if adjustment_reason.contains("ôn lại") {
            adjustment_reason.clone()
        } else if !reasons.is_empty() {
            reasons[0].clone()
        } else if !adjustment_reason.is_empty() {
            adjustment_reason.clone()
        } else {
            let label = b
                .contexts
                .surfaces
                .get(surface)
                .map(|s| s.vi.as_str())
                .unwrap_or("ngữ cảnh hiện tại");
            format!("Được chọn cho {label}")
        };
        scored.push((
            score,
            order_index,
            RecommendationDto {
                slug: lesson.slug.clone(),
                title: lesson.title.clone(),
                subtitle: lesson.subtitle.clone(),
                module_: lesson.module_.clone(),
                minutes: lesson.minutes,
                reason,
                status: progress
                    .map(|p| p.status.clone())
                    .unwrap_or_else(|| "new".to_string()),
                mastery: progress.map(|p| p.mastery).unwrap_or(0),
                quiz_best: progress.map(|p| p.quiz_best).unwrap_or(0),
                key_takeaways: meta.key_takeaways.clone(),
                micro_quiz: meta
                    .micro_quiz
                    .iter()
                    .filter_map(|v| serde_json::from_value(v.clone()).ok())
                    .collect(),
                actions: meta
                    .actions
                    .iter()
                    .filter_map(|v| serde_json::from_value(v.clone()).ok())
                    .collect(),
                score,
            },
        ));
    }
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let take = limit.clamp(1, 6) as usize;
    Ok(scored
        .into_iter()
        .take(take)
        .map(|(_, _, dto)| dto)
        .collect())
}

pub(crate) use super::learning_progress::create_event;
pub use super::learning_progress::{
    apply_lesson_action, dismiss_recommendation, learning_summary, mark_completed, next_learning,
    record_quiz_result, record_view,
};
