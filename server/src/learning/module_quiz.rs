//! Quiz AI theo pham vi chuong/ca cuon giao trinh (tach tu curriculum.rs de giu file <600 dong).

use axum::{
    extract::{Path, State},
    response::IntoResponse,
    Json,
};
use serde_json::{json, Value};

use crate::{
    ai::quota,
    app::AppState,
    auth::{extract::AuthUser, validation::JsonBody},
    error::AppError,
};

use super::{
    ai::{generate_quiz, validate_quiz_count, QuizAiInput},
    curriculum::bundle_or_internal,
    data::{sorted_lessons, Lesson, CURRICULUM_MODULES},
};

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleQuizAiInput {
    #[serde(default)]
    pub count: Option<f64>,
    #[serde(default)]
    pub chapter: Option<f64>,
}

pub(super) fn validate_chapter_param(chapter: Option<f64>) -> Result<Option<i64>, AppError> {
    match chapter {
        None => Ok(None),
        Some(v) if v.is_finite() && v.fract() == 0.0 && v >= 1.0 => Ok(Some(v as i64)),
        Some(_) => Err(AppError::validation(vec![crate::contract::ErrorDetail {
            path: "chapter".to_string(),
            message: "chapter phải là số nguyên >= 1".to_string(),
        }])),
    }
}

fn take_chars(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

/// Ngữ cảnh quiz theo phạm vi chương/cả cuốn: lượt 1 phủ tiêu đề + mục tiêu +
/// đề mục + thuật ngữ của mọi bài (để câu hỏi phủ đều), lượt 2 bổ sung thân
/// bài theo vòng tròn cho tới ngân sách ký tự.
fn scope_quiz_content(lessons: &[&Lesson], scope_title: &str, blurb: &str) -> Value {
    const BUDGET: usize = 13500;
    let mut main_results = String::new();
    for lesson in lessons {
        let headings: Vec<&str> = lesson.sections.iter().map(|s| s.heading.as_str()).collect();
        let terms: Vec<String> = lesson
            .terms
            .iter()
            .map(|t| format!("{}: {}", t.en, t.def))
            .collect();
        main_results.push_str(&format!(
            "\n\n## Bài: {}\nChương {}: {}\nMục tiêu: {}\nĐề mục: {}\nThuật ngữ: {}",
            lesson.title,
            lesson.chapter,
            lesson.chapter_title,
            take_chars(&lesson.objectives.join("; "), 700),
            headings.join("; "),
            take_chars(&terms.join(" | "), 500),
        ));
    }
    let mut used = main_results.chars().count();
    let max_section_idx = lessons.iter().map(|l| l.sections.len()).max().unwrap_or(0);
    'outer: for section_idx in 0..max_section_idx {
        for lesson in lessons {
            if used >= BUDGET {
                break 'outer;
            }
            if let Some(section) = lesson.sections.get(section_idx) {
                let remaining = BUDGET - used;
                let chunk = take_chars(
                    &format!(
                        "\n\n### {} > {}\n{}",
                        lesson.title, section.heading, section.body
                    ),
                    remaining,
                );
                used += chunk.chars().count();
                main_results.push_str(&chunk);
            }
        }
    }
    let glossary: Vec<Value> = lessons
        .iter()
        .flat_map(|lesson| {
            lesson
                .terms
                .iter()
                .map(|t| json!({ "term": t.en, "definition": t.def }))
        })
        .collect();
    json!({
        "tldr": format!("{scope_title} — {blurb}"),
        "studyType": "Giáo trình Exsmart",
        "mainResults": main_results,
        "authorsConclusion": take_chars(
            &lessons
                .iter()
                .flat_map(|l| l.objectives.iter().cloned())
                .collect::<Vec<_>>()
                .join("; "),
            2500,
        ),
        "practicalTakeaways": take_chars(
            &lessons
                .iter()
                .map(|l| l.apply_box.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
            2500,
        ),
        "glossary": glossary,
    })
}

pub async fn module_quiz_ai(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(key): Path<String>,
    payload: JsonBody<ModuleQuizAiInput>,
) -> Result<impl IntoResponse, AppError> {
    let input = payload.0?;
    let count = validate_quiz_count(QuizAiInput { count: input.count }, 3, 10)?;
    let chapter = validate_chapter_param(input.chapter)?;
    let module_def = CURRICULUM_MODULES
        .iter()
        .find(|m| m.key == key)
        .ok_or_else(|| AppError::not_found("Không tìm thấy cuốn sách này"))?;
    let b = bundle_or_internal()?;
    let lessons: Vec<&Lesson> = sorted_lessons(b)
        .into_iter()
        .filter(|l| l.module_ == key)
        .filter(|l| chapter.is_none() || Some(l.chapter) == chapter)
        .collect();
    if lessons.is_empty() {
        return Err(AppError::validation(vec![crate::contract::ErrorDetail {
            path: "chapter".to_string(),
            message: format!(
                "Chương {} không tồn tại trong cuốn này",
                chapter.unwrap_or(0)
            ),
        }]));
    }
    let scope_title = match chapter {
        Some(no) => format!(
            "{} — Chương {}: {}",
            module_def.vi, no, lessons[0].chapter_title
        ),
        None => module_def.vi.to_string(),
    };
    quota::assert_quota(&state, auth.user_id, "quiz").await?;
    let content = scope_quiz_content(&lessons, &scope_title, module_def.blurb);
    let (quiz, usage, _model) = generate_quiz(&state, &content, count, &scope_title).await?;
    quota::record_call(&state, auth.user_id, "quiz", &usage).await?;
    Ok(Json(json!({ "data": {
        "moduleKey": key,
        "chapter": chapter,
        "scopeTitle": scope_title,
        "lessonCount": lessons.len(),
        "quiz": quiz,
        "quota": quota::usage_value(&state, auth.user_id).await?,
    }})))
}
