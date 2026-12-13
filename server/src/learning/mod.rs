pub mod curriculum;
pub mod data;
pub mod data_validate;
pub mod doc;
pub mod learning_progress;
pub mod service;
pub mod sm2;
pub mod validation;
pub mod validation_hub;

use std::collections::HashMap;

use axum::{
    extract::{Json, Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, patch, post},
    Router,
};
use bson::{doc, oid::ObjectId};
use futures_util::StreamExt;
use serde_json::{json, Value};

use crate::{
    app::AppState,
    auth::{extract::AuthUser, service::db, store::now_dt, validation::JsonBody},
    error::AppError,
    training::service::escape_regex,
};

use doc::{flashcards_coll, notes_coll, terms_coll, FlashcardDoc, NoteDoc, TermDoc};
use service::as_array;
use sm2::{review_flashcard, Sm2Card};
use validation::{
    parse_recommendations_query, validate_apply_action, validate_dismiss,
    validate_flashcard_create, validate_flashcard_update, validate_note_create,
    validate_note_update, validate_review, validate_term_create, validate_term_update,
    validate_track, ApplyActionInput, DismissInput, FlashcardCreateInput, FlashcardUpdateInput,
    NoteCreateInput, NoteUpdateInput, ReviewInput, TermCreateInput, TermUpdateInput, TrackInput,
};

fn parse_id(id: &str) -> Result<ObjectId, AppError> {
    crate::training::service::parse_program_id(id)
}

/* Flashcards */

pub async fn create_card(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<FlashcardCreateInput>,
) -> Result<impl IntoResponse, AppError> {
    let v = validate_flashcard_create(payload.0?)?;
    let mut front = v.front.clone().unwrap_or_default();
    let mut back = v.back.clone().unwrap_or_default();
    let mut term_id: Option<ObjectId> = None;
    if let Some(tid) = v.term_id {
        let term = terms_coll(&db(&state)?)
            .find_one(doc! { "_id": tid, "userId": auth.user_id })
            .await?
            .ok_or_else(|| AppError::not_found("Không tìm thấy thuật ngữ"))?;
        front = term.en.clone();
        back = if term.explanation.trim().is_empty() {
            term.vi.clone()
        } else {
            format!("{} — {}", term.vi, term.explanation)
        };
        term_id = Some(term.id);
    }
    let now = now_dt();
    let doc = FlashcardDoc {
        id: ObjectId::new(),
        user_id: auth.user_id,
        term_id,
        front,
        back,
        source_paper_id: v.source_paper_id,
        ease: 2.5,
        interval_days: 0,
        due_date: now,
        reps: 0,
        lapses: 0,
        created_at: Some(now),
        updated_at: Some(now),
    };
    flashcards_coll(&db(&state)?).insert_one(&doc).await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "data": { "card": doc.to_dto() } })),
    ))
}

pub async fn list_cards(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let database = db(&state)?;
    let mut filter = doc! { "userId": auth.user_id };
    if query.get("due").map(|s| s.as_str()) == Some("true") {
        filter.insert("dueDate", doc! { "$lte": now_dt() });
    }
    let mut cursor = flashcards_coll(&database)
        .find(filter)
        .sort(doc! { "dueDate": 1 })
        .limit(100)
        .await?;
    let mut cards = Vec::new();
    while let Some(item) = cursor.next().await {
        cards.push(item?.to_dto());
    }
    let total = flashcards_coll(&database)
        .count_documents(doc! { "userId": auth.user_id })
        .await?;
    let due = flashcards_coll(&database)
        .count_documents(doc! { "userId": auth.user_id, "dueDate": { "$lte": now_dt() } })
        .await?;
    Ok(Json(
        json!({ "data": { "cards": cards, "stats": { "total": total, "due": due } } }),
    ))
}

async fn find_card(
    state: &AppState,
    user_id: ObjectId,
    id: &str,
) -> Result<FlashcardDoc, AppError> {
    let oid = parse_id(id)?;
    flashcards_coll(&db(state)?)
        .find_one(doc! { "_id": oid, "userId": user_id })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy flashcard"))
}

pub async fn update_card(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    payload: JsonBody<FlashcardUpdateInput>,
) -> Result<impl IntoResponse, AppError> {
    let v = validate_flashcard_update(payload.0?)?;
    let mut doc = find_card(&state, auth.user_id, &id).await?;
    if let Some(f) = &v.front {
        doc.front = f.clone();
    }
    if let Some(b) = &v.back {
        doc.back = b.clone();
    }
    if let Some(sp) = &v.source_paper_id {
        doc.source_paper_id = *sp;
    }
    doc.updated_at = Some(now_dt());
    flashcards_coll(&db(&state)?)
        .replace_one(doc! { "_id": doc.id, "userId": auth.user_id }, &doc)
        .await?;
    Ok(Json(json!({ "data": { "card": doc.to_dto() } })))
}

pub async fn remove_card(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let oid = parse_id(&id)?;
    let res = flashcards_coll(&db(&state)?)
        .delete_one(doc! { "_id": oid, "userId": auth.user_id })
        .await?;
    if res.deleted_count == 0 {
        return Err(AppError::not_found("Không tìm thấy flashcard"));
    }
    Ok(Json(json!({ "data": { "ok": true } })))
}

pub async fn review_card(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    payload: JsonBody<ReviewInput>,
) -> Result<impl IntoResponse, AppError> {
    let quality = validate_review(payload.0?)?;
    let mut doc = find_card(&state, auth.user_id, &id).await?;
    let next = review_flashcard(
        &Sm2Card {
            ease: doc.ease,
            interval_days: doc.interval_days,
            reps: doc.reps,
            lapses: doc.lapses,
        },
        quality,
        now_dt().timestamp_millis(),
    );
    doc.ease = next.ease;
    doc.interval_days = next.interval_days;
    doc.reps = next.reps;
    doc.lapses = next.lapses;
    doc.due_date = bson::DateTime::from_millis(next.due_ms);
    doc.updated_at = Some(now_dt());
    flashcards_coll(&db(&state)?)
        .replace_one(doc! { "_id": doc.id, "userId": auth.user_id }, &doc)
        .await?;
    let total = flashcards_coll(&db(&state)?)
        .count_documents(doc! { "userId": auth.user_id })
        .await?;
    let due = flashcards_coll(&db(&state)?)
        .count_documents(doc! { "userId": auth.user_id, "dueDate": { "$lte": now_dt() } })
        .await?;
    Ok(Json(json!({ "data": {
        "card": doc.to_dto(),
        "review": {
            "ease": next.ease,
            "intervalDays": next.interval_days,
            "reps": next.reps,
            "lapses": next.lapses,
            "dueDate": crate::auth::store::fmt_dt(&doc.due_date),
            "lastQuality": next.last_quality,
        },
        "stats": { "total": total, "due": due },
    }})))
}

/* Notes */

pub async fn create_note(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<NoteCreateInput>,
) -> Result<impl IntoResponse, AppError> {
    let v = validate_note_create(payload.0?)?;
    let now = now_dt();
    let doc = NoteDoc {
        id: ObjectId::new(),
        user_id: auth.user_id,
        paper_id: v.paper_id,
        summary_id: v.summary_id,
        text: v.text,
        tags: v.tags,
        applied_to_program_id: None,
        created_at: Some(now),
        updated_at: Some(now),
    };
    notes_coll(&db(&state)?).insert_one(&doc).await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "data": { "note": doc.to_dto() } })),
    ))
}

pub async fn list_notes(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let mut filter = doc! { "userId": auth.user_id };
    if let Some(q) = query.get("q").filter(|s| !s.is_empty()) {
        let safe: String = q.chars().take(100).collect();
        filter.insert(
            "text",
            doc! { "$regex": escape_regex(&safe), "$options": "i" },
        );
    }
    let mut cursor = notes_coll(&db(&state)?)
        .find(filter)
        .sort(doc! { "createdAt": -1 })
        .limit(100)
        .await?;
    let mut notes = Vec::new();
    while let Some(item) = cursor.next().await {
        notes.push(item?.to_dto());
    }
    Ok(Json(json!({ "data": { "notes": notes } })))
}

async fn find_note(state: &AppState, user_id: ObjectId, id: &str) -> Result<NoteDoc, AppError> {
    let oid = parse_id(id)?;
    notes_coll(&db(state)?)
        .find_one(doc! { "_id": oid, "userId": user_id })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy ghi chú"))
}

pub async fn update_note(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    payload: JsonBody<NoteUpdateInput>,
) -> Result<impl IntoResponse, AppError> {
    let v = validate_note_update(payload.0?)?;
    let mut doc = find_note(&state, auth.user_id, &id).await?;
    if let Some(t) = &v.text {
        doc.text = t.clone();
    }
    if let Some(tags) = &v.tags {
        doc.tags = tags.clone();
    }
    if let Some(applied) = &v.applied_to_program_id {
        doc.applied_to_program_id = *applied;
    }
    doc.updated_at = Some(now_dt());
    notes_coll(&db(&state)?)
        .replace_one(doc! { "_id": doc.id, "userId": auth.user_id }, &doc)
        .await?;
    Ok(Json(json!({ "data": { "note": doc.to_dto() } })))
}

pub async fn remove_note(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let oid = parse_id(&id)?;
    let res = notes_coll(&db(&state)?)
        .delete_one(doc! { "_id": oid, "userId": auth.user_id })
        .await?;
    if res.deleted_count == 0 {
        return Err(AppError::not_found("Không tìm thấy ghi chú"));
    }
    Ok(Json(json!({ "data": { "ok": true } })))
}

/* Terms */

pub async fn create_term(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<TermCreateInput>,
) -> Result<impl IntoResponse, AppError> {
    let v = validate_term_create(payload.0?)?;
    let database = db(&state)?;
    if let Some(mut existing) = terms_coll(&database)
        .find_one(doc! { "userId": auth.user_id, "en": v.en.clone() })
        .await?
    {
        existing.vi = v.vi.clone();
        existing.explanation = v.explanation.clone();
        existing.example = v.example.clone();
        if v.source_paper_id.is_some() {
            existing.source_paper_id = v.source_paper_id;
        }
        existing.updated_at = Some(now_dt());
        terms_coll(&database)
            .replace_one(
                doc! { "_id": existing.id, "userId": auth.user_id },
                &existing,
            )
            .await?;
        return Ok((
            StatusCode::OK,
            Json(json!({ "data": { "term": existing.to_dto(), "existed": true } })),
        ));
    }
    let now = now_dt();
    let doc = TermDoc {
        id: ObjectId::new(),
        user_id: auth.user_id,
        en: v.en,
        vi: v.vi,
        explanation: v.explanation,
        example: v.example,
        source_paper_id: v.source_paper_id,
        tags: Vec::new(),
        created_at: Some(now),
        updated_at: Some(now),
    };
    terms_coll(&database).insert_one(&doc).await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "data": { "term": doc.to_dto(), "existed": false } })),
    ))
}

pub async fn list_terms(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let mut cursor = terms_coll(&db(&state)?)
        .find(doc! { "userId": auth.user_id })
        .sort(doc! { "createdAt": -1 })
        .await?;
    let mut terms = Vec::new();
    while let Some(item) = cursor.next().await {
        terms.push(item?.to_dto());
    }
    Ok(Json(json!({ "data": { "terms": terms } })))
}

async fn find_term(state: &AppState, user_id: ObjectId, id: &str) -> Result<TermDoc, AppError> {
    let oid = parse_id(id)?;
    terms_coll(&db(state)?)
        .find_one(doc! { "_id": oid, "userId": user_id })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy thuật ngữ"))
}

pub async fn update_term(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    payload: JsonBody<TermUpdateInput>,
) -> Result<impl IntoResponse, AppError> {
    let v = validate_term_update(payload.0?)?;
    let mut doc = find_term(&state, auth.user_id, &id).await?;
    if let Some(x) = &v.en {
        doc.en = x.clone();
    }
    if let Some(x) = &v.vi {
        doc.vi = x.clone();
    }
    if let Some(x) = &v.explanation {
        doc.explanation = x.clone();
    }
    if let Some(x) = &v.example {
        doc.example = x.clone();
    }
    if let Some(x) = &v.tags {
        doc.tags = x.clone();
    }
    doc.updated_at = Some(now_dt());
    terms_coll(&db(&state)?)
        .replace_one(doc! { "_id": doc.id, "userId": auth.user_id }, &doc)
        .await?;
    Ok(Json(json!({ "data": { "term": doc.to_dto() } })))
}

pub async fn remove_term(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let oid = parse_id(&id)?;
    let res = terms_coll(&db(&state)?)
        .delete_one(doc! { "_id": oid, "userId": auth.user_id })
        .await?;
    if res.deleted_count == 0 {
        return Err(AppError::not_found("Không tìm thấy thuật ngữ"));
    }
    Ok(Json(json!({ "data": { "ok": true } })))
}

/* Learning hub */

fn require_lesson(slug: &str) -> Result<(), AppError> {
    let b = data::bundle().map_err(|_| AppError::internal())?;
    if data::get_lesson(b, slug).is_some() {
        Ok(())
    } else {
        Err(AppError::not_found("Không tìm thấy bài học này"))
    }
}

pub async fn recommendations(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let q = parse_recommendations_query(&query)?;
    let user = crate::auth::account::get_user(&state, auth.user_id).await?;
    let split_or_profile = |raw: &Option<String>, fallback: Vec<String>| -> Vec<String> {
        match raw {
            Some(s) => as_array(&Value::String(s.clone())),
            None => fallback,
        }
    };
    let ctx = service::LearningContext {
        goal: q
            .goal
            .clone()
            .or_else(|| user.profile.goal.clone())
            .unwrap_or_default(),
        experience: q
            .experience
            .clone()
            .or_else(|| user.profile.experience.clone())
            .unwrap_or_default(),
        conditions: split_or_profile(&q.conditions, user.profile.health_conditions.clone()),
        muscles: split_or_profile(&q.muscles, Vec::new()),
        exercises: split_or_profile(&q.exercises, Vec::new()),
        calculators: split_or_profile(&q.calculator, Vec::new()),
        groups: split_or_profile(&q.anatomy_group, Vec::new()),
        region: q.region.clone().unwrap_or_default(),
        query: q.query.clone().unwrap_or_default().trim().to_lowercase(),
    };
    let data =
        service::recommendations_for_user(&state, auth.user_id, &q.surface, &ctx, q.limit).await?;
    Ok(Json(
        json!({ "data": { "surface": q.surface, "recommendations": data } }),
    ))
}

pub async fn next_learning_handler(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let user = crate::auth::account::get_user(&state, auth.user_id).await?;
    let data = service::next_learning(
        &state,
        auth.user_id,
        user.profile.goal.clone(),
        user.profile.experience.clone(),
        user.profile.health_conditions.clone(),
    )
    .await?;
    Ok(Json(json!({ "data": data })))
}

pub async fn summary_handler(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let data = service::learning_summary(&state, auth.user_id).await?;
    Ok(Json(json!({ "data": data })))
}

pub async fn apply_action(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(slug): Path<String>,
    payload: JsonBody<ApplyActionInput>,
) -> Result<impl IntoResponse, AppError> {
    require_lesson(&slug)?;
    let v = validate_apply_action(payload.0?)?;
    let (progress, mastery) = service::apply_lesson_action(
        &state,
        auth.user_id,
        &slug,
        &v.action_type,
        &v.label,
        &v.surface,
        v.payload,
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "data": { "progress": progress.to_dto(), "mastery": mastery } })),
    ))
}

pub async fn dismiss_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<DismissInput>,
) -> Result<impl IntoResponse, AppError> {
    let (slug, surface) = validate_dismiss(payload.0?)?;
    require_lesson(&slug)?;
    service::dismiss_recommendation(&state, auth.user_id, &slug, &surface).await;
    Ok(Json(json!({ "data": { "ok": true } })))
}

pub async fn track_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<TrackInput>,
) -> Result<impl IntoResponse, AppError> {
    let (slug, surface) = validate_track(payload.0?)?;
    require_lesson(&slug)?;
    service::create_event(
        &state,
        auth.user_id,
        "recommend_click",
        &slug,
        &surface,
        None,
    )
    .await;
    Ok(Json(json!({ "data": { "ok": true } })))
}

pub async fn quizzes_deferred(_auth: AuthUser) -> Response {
    AppError::coded(
        StatusCode::NOT_IMPLEMENTED,
        "NOT_IMPLEMENTED",
        "Tính năng AI đang được chuyển sang bản Rust ở giai đoạn S6",
    )
    .into_response()
}

pub fn router() -> Router<AppState> {
    Router::new()
        .nest("/curriculum", curriculum::router())
        .route("/flashcards", get(list_cards).post(create_card))
        .route("/flashcards/{id}", patch(update_card).delete(remove_card))
        .route("/flashcards/{id}/review", post(review_card))
        .route("/notes", get(list_notes).post(create_note))
        .route("/notes/{id}", patch(update_note).delete(remove_note))
        .route("/terms", get(list_terms).post(create_term))
        .route("/terms/{id}", patch(update_term).delete(remove_term))
        .route("/learning/recommendations", get(recommendations))
        .route("/learning/next", get(next_learning_handler))
        .route("/learning/summary", get(summary_handler))
        .route("/learning/lessons/{slug}/apply", post(apply_action))
        .route("/learning/dismiss", post(dismiss_handler))
        .route("/learning/track", post(track_handler))
        .route("/quizzes", post(quizzes_deferred))
}
