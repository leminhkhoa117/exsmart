use std::collections::HashMap;

use axum::{
    extract::{Json, Path, Query, State},
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use bson::{doc, oid::ObjectId};
use futures_util::StreamExt;
use serde_json::json;

use crate::{
    ai::{
        client::ChatOptions,
        quota,
        sse::{build_sse_response, spawn_chat_finalized},
    },
    app::AppState,
    auth::{extract::AuthUser, service::db, store::now_dt, validation::JsonBody},
    contract::{
        ChapterDto, CurriculumModuleDto, CurriculumOverallDto, CurriculumTreeDto,
        EvidenceReferenceDto, LessonContentDto, LessonImageDto, LessonMetaProgressDto,
        LessonProgressViewDto, LessonSectionDto, LessonSourceDto, LessonTermDto, QuizQuestionDto,
        RelatedDto,
    },
    error::AppError,
};

use super::{
    ai::{
        answer_lesson_question, build_lesson_messages, generate_quiz, validate_ask,
        validate_quiz_count, LessonAskInput, QuizAiInput,
    },
    data::{
        build_tree, bundle, evidence_references, get_lesson, grade_lesson_quiz, lesson_image_url,
        sorted_lessons, Lesson,
    },
    doc::{progress_coll, CurriculumProgressDoc},
    service::{mark_completed, record_quiz_result, record_view},
    validation::{validate_progress, validate_quiz_answers, ProgressInput, QuizSubmitInput},
};

pub(super) fn bundle_or_internal() -> Result<&'static super::data::Bundle, AppError> {
    bundle().map_err(|e| {
        tracing::error!(error = %e, "Bundle giao trinh loi");
        AppError::internal()
    })
}

fn get_lesson_or_404(slug: &str) -> Result<&'static Lesson, AppError> {
    let b = bundle_or_internal()?;
    get_lesson(b, slug)
        .ok_or_else(|| AppError::not_found("Không tìm thấy bài học này trong giáo trình"))
}

fn content_dto(lesson: &Lesson) -> LessonContentDto {
    LessonContentDto {
        slug: lesson.slug.clone(),
        module_: lesson.module_.clone(),
        chapter: lesson.chapter,
        chapter_title: lesson.chapter_title.clone(),
        order: lesson.order,
        title: lesson.title.clone(),
        subtitle: lesson.subtitle.clone(),
        minutes: lesson.minutes,
        objectives: lesson.objectives.clone(),
        sections: lesson
            .sections
            .iter()
            .map(|s| LessonSectionDto {
                heading: s.heading.clone(),
                body: s.body.clone(),
                image: s.image.clone(),
                image_url: s.image.as_ref().map(|f| lesson_image_url(f)),
            })
            .collect(),
        apply_box: lesson.apply_box.clone(),
        safety_box: lesson.safety_box.clone(),
        terms: lesson
            .terms
            .iter()
            .map(|t| LessonTermDto {
                en: t.en.clone(),
                vi: t.vi.clone(),
                def: t.def.clone(),
                example: if t.example.trim().is_empty() {
                    None
                } else {
                    Some(t.example.clone())
                },
                aliases: if t.aliases.is_empty() {
                    None
                } else {
                    Some(t.aliases.clone())
                },
            })
            .collect(),
        images: lesson
            .images
            .iter()
            .map(|img| LessonImageDto {
                file: img.file.clone(),
                caption: img.caption.clone(),
                source: img.source.clone(),
                source_url: img.source_url.clone(),
                license: img.license.clone(),
                url: lesson_image_url(&img.file),
            })
            .collect(),
        quiz: lesson
            .quiz
            .iter()
            .map(|q| QuizQuestionDto {
                q: q.q.clone(),
                choices: q.choices.clone(),
                answer: q.answer,
                explain: q.explain.clone(),
            })
            .collect(),
        related: RelatedDto {
            muscles: lesson.related.muscles.clone(),
            exercises: lesson.related.exercises.clone(),
            calculators: lesson.related.calculators.clone(),
            conditions: lesson.related.conditions.clone(),
            evidence: lesson.related.evidence.clone(),
        },
        sources: lesson
            .sources
            .iter()
            .map(|src| LessonSourceDto {
                label: src.label.clone(),
                url: src.url.clone(),
                license: src.license.clone(),
            })
            .collect(),
    }
}

async fn load_progress_map(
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

pub async fn tree(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let b = bundle_or_internal()?;
    let progress_map = load_progress_map(&state, auth.user_id).await?;
    let sorted = sorted_lessons(b);
    let modules: Vec<CurriculumModuleDto> = build_tree(&sorted)
        .into_iter()
        .map(|mod_node| {
            let completed = mod_node
                .chapters
                .iter()
                .flat_map(|c| c.lessons.iter())
                .filter(|l| {
                    progress_map
                        .get(&l.slug)
                        .map(|p| p.status == "completed")
                        .unwrap_or(false)
                })
                .count() as i64;
            CurriculumModuleDto {
                key: mod_node.key,
                vi: mod_node.vi,
                en: mod_node.en,
                blurb: mod_node.blurb,
                lesson_count: mod_node.lesson_count,
                minutes_total: mod_node.minutes_total,
                completed,
                chapters: mod_node
                    .chapters
                    .into_iter()
                    .map(|chapter| ChapterDto {
                        no: chapter.no,
                        title: chapter.title,
                        lessons: chapter
                            .lessons
                            .into_iter()
                            .map(|meta| {
                                let progress = progress_map.get(&meta.slug);
                                LessonMetaProgressDto {
                                    slug: meta.slug,
                                    module_: meta.module_,
                                    chapter: meta.chapter,
                                    chapter_title: meta.chapter_title,
                                    order: meta.order,
                                    title: meta.title,
                                    subtitle: meta.subtitle,
                                    minutes: meta.minutes,
                                    quiz_count: meta.quiz_count,
                                    term_count: meta.term_count,
                                    search_text: meta.search_text,
                                    status: progress
                                        .map(|p| p.status.clone())
                                        .unwrap_or_else(|| "new".to_string()),
                                    quiz_best: progress.map(|p| p.quiz_best).unwrap_or(0),
                                }
                            })
                            .collect(),
                    })
                    .collect(),
            }
        })
        .collect();

    let completed_count = progress_map
        .values()
        .filter(|row| row.status == "completed")
        .count() as i64;
    let total_lessons = b.lessons.len() as i64;

    let mut reading_rows: Vec<&CurriculumProgressDoc> = progress_map
        .values()
        .filter(|row| row.status == "reading")
        .collect();
    reading_rows.sort_by_key(|row| {
        std::cmp::Reverse(row.updated_at.map(|d| d.timestamp_millis()).unwrap_or(0))
    });
    let continue_lesson = if let Some(row) = reading_rows.first() {
        if b.by_slug.contains_key(&row.lesson_slug) {
            Some(row.lesson_slug.clone())
        } else {
            sorted
                .iter()
                .find(|l| {
                    progress_map
                        .get(&l.slug)
                        .map(|p| p.status != "completed")
                        .unwrap_or(true)
                })
                .map(|l| l.slug.clone())
        }
    } else {
        sorted
            .iter()
            .find(|l| {
                progress_map
                    .get(&l.slug)
                    .map(|p| p.status != "completed")
                    .unwrap_or(true)
            })
            .map(|l| l.slug.clone())
    };

    let last_activity_at = progress_map
        .values()
        .filter_map(|row| row.updated_at)
        .max()
        .map(|d| crate::auth::store::fmt_dt(&d));

    let dto = CurriculumTreeDto {
        modules,
        overall: CurriculumOverallDto {
            total_lessons,
            completed: completed_count,
            percent: ((completed_count as f64 / total_lessons.max(1) as f64) * 100.0).round() as i64,
        },
        continue_lesson,
        last_activity_at,
        disclaimer: "Nội dung giáo dục cho huấn luyện viên, không thay thế đào tạo chứng chỉ hành nghề và không phải tư vấn y tế.".to_string(),
    };
    Ok(Json(json!({ "data": dto })))
}

pub async fn lesson_detail(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(slug): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let lesson = get_lesson_or_404(&slug)?;
    let surface: String = query
        .get("surface")
        .map(|s| s.chars().take(60).collect())
        .unwrap_or_default();
    record_view(&state, auth.user_id, &slug, &surface).await;
    let progress = progress_coll(&db(&state)?)
        .find_one(doc! { "userId": auth.user_id, "lessonSlug": slug.clone() })
        .await?;
    let b = bundle_or_internal()?;
    let evidence: Vec<EvidenceReferenceDto> = evidence_references(b, &lesson.related.evidence)
        .into_iter()
        .map(|e| EvidenceReferenceDto {
            id: e.id,
            title: e.title,
            authors: e.authors,
            journal: e.journal,
            year: e.year,
            doi: e.doi,
            pmid: e.pmid,
        })
        .collect();
    let progress_view = match &progress {
        Some(p) => LessonProgressViewDto {
            status: p.status.clone(),
            quiz_best: p.quiz_best,
            quiz_attempts: p.quiz_attempts,
            last_quiz_score: p.last_quiz_score,
            mastery: p.mastery,
            last_viewed_at: p.last_viewed_at.as_ref().map(crate::auth::store::fmt_dt),
            applied_actions: p.applied_actions.iter().map(|a| a.to_dto()).collect(),
            completed_at: p.completed_at.as_ref().map(crate::auth::store::fmt_dt),
        },
        None => LessonProgressViewDto {
            status: "new".to_string(),
            quiz_best: 0,
            quiz_attempts: 0,
            last_quiz_score: 0,
            mastery: 0,
            last_viewed_at: None,
            applied_actions: Vec::new(),
            completed_at: None,
        },
    };
    Ok(Json(json!({ "data": {
        "lesson": content_dto(lesson),
        "evidence": evidence,
        "progress": progress_view,
    }})))
}

pub async fn mark_progress(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(slug): Path<String>,
    payload: JsonBody<ProgressInput>,
) -> Result<impl IntoResponse, AppError> {
    let lesson = get_lesson_or_404(&slug)?;
    let status = validate_progress(payload.0?)?;
    let now = now_dt();
    let completed_at: Option<bson::DateTime> = if status == "completed" {
        Some(now)
    } else {
        None
    };
    progress_coll(&db(&state)?)
        .update_one(
            doc! { "userId": auth.user_id, "lessonSlug": lesson.slug.clone() },
            doc! {
                "$set": {
                    "status": status.clone(),
                    "completedAt": completed_at,
                    "updatedAt": now,
                },
                "$setOnInsert": {
                    "userId": auth.user_id,
                    "lessonSlug": lesson.slug.clone(),
                    "createdAt": now,
                }
            },
        )
        .upsert(true)
        .await?;
    if status == "completed" {
        mark_completed(&state, auth.user_id, &lesson.slug).await;
    }
    let doc = progress_coll(&db(&state)?)
        .find_one(doc! { "userId": auth.user_id, "lessonSlug": lesson.slug.clone() })
        .await?
        .ok_or_else(AppError::internal)?;
    Ok(Json(json!({ "data": { "progress": doc.to_dto() } })))
}

pub async fn submit_quiz(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(slug): Path<String>,
    payload: JsonBody<QuizSubmitInput>,
) -> Result<impl IntoResponse, AppError> {
    let lesson = get_lesson_or_404(&slug)?;
    let answers = validate_quiz_answers(payload.0?)?;
    let graded = grade_lesson_quiz(lesson, &answers).ok_or_else(|| {
        AppError::bad_request(format!(
            "Bài này có {} câu; gửi đúng {} đáp án (0-3 mỗi câu).",
            lesson.quiz.len(),
            lesson.quiz.len()
        ))
    })?;
    let now = now_dt();
    progress_coll(&db(&state)?)
        .update_one(
            doc! { "userId": auth.user_id, "lessonSlug": lesson.slug.clone() },
            doc! {
                "$inc": { "quizAttempts": 1 },
                "$set": { "lastQuizScore": graded.score, "updatedAt": now },
                "$max": { "quizBest": graded.score },
                "$setOnInsert": {
                    "userId": auth.user_id,
                    "lessonSlug": lesson.slug.clone(),
                    "status": "reading",
                    "createdAt": now,
                }
            },
        )
        .upsert(true)
        .await?;
    let mastery = record_quiz_result(&state, auth.user_id, &lesson.slug, graded.score).await?;
    let doc = progress_coll(&db(&state)?)
        .find_one(doc! { "userId": auth.user_id, "lessonSlug": lesson.slug.clone() })
        .await?
        .ok_or_else(AppError::internal)?;
    Ok(Json(json!({ "data": {
        "results": graded
            .results
            .iter()
            .map(|r| json!({ "correct": r.correct, "answer": r.answer, "chosen": r.chosen, "explain": r.explain }))
            .collect::<Vec<_>>(),
        "score": graded.score,
        "correctCount": graded.correct_count,
        "total": graded.total,
        "quizBest": doc.quiz_best,
        "quizAttempts": doc.quiz_attempts,
        "mastery": mastery.unwrap_or(doc.mastery),
    }})))
}

pub async fn quiz_ai(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(slug): Path<String>,
    payload: JsonBody<QuizAiInput>,
) -> Result<impl IntoResponse, AppError> {
    let lesson = get_lesson_or_404(&slug)?;
    let count = validate_quiz_count(payload.0?, 3, 8)?;
    quota::assert_quota(&state, auth.user_id, "quiz").await?;
    let content = json!({
        "tldr": lesson.subtitle,
        "studyType": "Giáo trình Exsmart",
        "mainResults": lesson
            .sections
            .iter()
            .map(|sec| format!("{}: {}", sec.heading, sec.body))
            .collect::<Vec<_>>()
            .join("\n"),
        "authorsConclusion": lesson.objectives.join("; "),
        "practicalTakeaways": lesson.apply_box,
        "glossary": lesson
            .terms
            .iter()
            .map(|t| json!({ "term": t.en, "definition": t.def }))
            .collect::<Vec<_>>(),
    });
    let (quiz, usage, _model) = generate_quiz(&state, &content, count, &lesson.title).await?;
    quota::record_call(&state, auth.user_id, "quiz", &usage).await?;
    Ok(Json(json!({ "data": {
        "lessonSlug": lesson.slug,
        "quiz": quiz,
        "quota": quota::usage_value(&state, auth.user_id).await?,
    }})))
}

pub async fn ask(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(slug): Path<String>,
    payload: JsonBody<LessonAskInput>,
) -> Result<impl IntoResponse, AppError> {
    let lesson = get_lesson_or_404(&slug)?;
    let data = validate_ask(payload.0?)?;
    quota::assert_quota(&state, auth.user_id, "curriculum").await?;
    let response = answer_lesson_question(
        &state,
        lesson,
        &data.message,
        &data.history,
        &lesson.related.evidence,
    )
    .await?;
    quota::record_call(&state, auth.user_id, "curriculum", &response.usage).await?;
    Ok(Json(json!({ "data": {
        "answer": response.text.trim(),
        "model": response.model,
        "usage": response.usage.to_value(),
        "evidence": crate::ai::prompts::evidence_refs_value(&lesson.related.evidence),
        "quota": quota::usage_value(&state, auth.user_id).await?,
    }})))
}

pub async fn ask_stream(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(slug): Path<String>,
    payload: JsonBody<LessonAskInput>,
) -> Result<impl IntoResponse, AppError> {
    let lesson = get_lesson_or_404(&slug)?;
    let data = validate_ask(payload.0?)?;
    quota::assert_quota(&state, auth.user_id, "curriculum").await?;
    let messages = build_lesson_messages(
        lesson,
        &data.message,
        &data.history,
        &lesson.related.evidence,
    );
    let opts = ChatOptions {
        max_tokens: 4000,
        temperature: 0.35,
        reasoning_effort: Some("low".to_string()),
        ..Default::default()
    };
    let user_id = auth.user_id;
    let evidence_ids = lesson.related.evidence.clone();
    let finalize_state = state.clone();
    let finalize: crate::ai::sse::Finalizer = Box::new(
        move |resp: crate::ai::client::ChatResponse| -> crate::ai::sse::FinalizeFuture {
            let state = finalize_state.clone();
            let evidence_ids = evidence_ids.clone();
            Box::pin(async move {
                quota::record_call(&state, user_id, "curriculum", &resp.usage).await?;
                Ok(json!({
                    "answer": resp.text.trim(),
                    "model": resp.model,
                    "usage": resp.usage.to_value(),
                    "evidence": crate::ai::prompts::evidence_refs_value(&evidence_ids),
                    "quota": quota::usage_value(&state, user_id).await?,
                }))
            })
        },
    );
    let (delta_rx, done_rx) = spawn_chat_finalized(state.clone(), messages, opts, finalize);
    Ok(build_sse_response(delta_rx, done_rx))
}

pub fn router(state: AppState) -> Router<AppState> {
    let ai_layer =
        axum::middleware::from_fn_with_state(state.clone(), crate::auth::rate::ai_limiter_mw);
    Router::new()
        .route("/", get(tree))
        .route("/lessons/{slug}", get(lesson_detail))
        .route("/progress/{slug}", axum::routing::put(mark_progress))
        .route("/lessons/{slug}/quiz", post(submit_quiz))
        .route(
            "/lessons/{slug}/quiz-ai",
            post(quiz_ai).layer(ai_layer.clone()),
        )
        .route(
            "/modules/{key}/quiz-ai",
            post(super::module_quiz::module_quiz_ai).layer(ai_layer.clone()),
        )
        .route("/lessons/{slug}/ask", post(ask).layer(ai_layer.clone()))
        .route(
            "/lessons/{slug}/ask/stream",
            post(ask_stream).layer(ai_layer.clone()),
        )
        .route(
            "/modules/{key}/ask/stream",
            post(super::module_ask::module_ask_stream).layer(ai_layer),
        )
}
