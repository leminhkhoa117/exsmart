use bson::oid::ObjectId;
use serde::Deserialize;
use serde_json::Value;

use crate::{contract::ErrorDetail, error::AppError};

pub(crate) fn detail(path: &str, message: impl Into<String>) -> ErrorDetail {
    ErrorDetail {
        path: path.to_string(),
        message: message.into(),
    }
}

pub(crate) fn validation(details: Vec<ErrorDetail>) -> AppError {
    AppError::validation(details)
}

pub(crate) fn check_str(
    details: &mut Vec<ErrorDetail>,
    path: &str,
    value: &str,
    min: usize,
    max: usize,
) {
    let n = value.trim().chars().count();
    if n < min {
        details.push(detail(path, format!("{path} tối thiểu {min} ký tự")));
    } else if n > max {
        details.push(detail(path, format!("{path} tối đa {max} ký tự")));
    }
}

pub fn parse_oid24(value: &str, path: &str, details: &mut Vec<ErrorDetail>) -> Option<ObjectId> {
    let valid = value.len() == 24 && value.chars().all(|c| c.is_ascii_hexdigit());
    if !valid {
        details.push(detail(path, "ID không hợp lệ"));
        return None;
    }
    ObjectId::parse_str(value).ok()
}

pub(crate) fn slug_valid(slug: &str) -> bool {
    let parts: Vec<&str> = slug.split('-').collect();
    parts.len() == 3
        && !parts[0].is_empty()
        && parts[0].chars().all(|c| c.is_ascii_lowercase())
        && !parts[1].is_empty()
        && parts[1].chars().all(|c| c.is_ascii_digit())
        && !parts[2].is_empty()
        && parts[2].chars().all(|c| c.is_ascii_digit())
}

/* Curriculum */

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgressInput {
    pub status: String,
}

pub fn validate_progress(input: ProgressInput) -> Result<String, AppError> {
    if input.status == "reading" || input.status == "completed" {
        Ok(input.status)
    } else {
        Err(validation(vec![detail("status", "status không hợp lệ")]))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuizSubmitInput {
    pub answers: Vec<Value>,
}

pub fn validate_quiz_answers(input: QuizSubmitInput) -> Result<Vec<i64>, AppError> {
    let mut details = Vec::new();
    if input.answers.is_empty() || input.answers.len() > 8 {
        details.push(detail("answers", "answers phải từ 1 đến 8 phần tử"));
    }
    let mut out = Vec::new();
    for (i, a) in input.answers.iter().enumerate() {
        match a.as_f64() {
            Some(v) if v.is_finite() && v.fract() == 0.0 && (0..=3).contains(&(v as i64)) => {
                out.push(v as i64)
            }
            _ => details.push(detail(
                &format!("answers[{i}]"),
                "Đáp án phải là số nguyên từ 0 đến 3",
            )),
        }
    }
    if details.is_empty() {
        Ok(out)
    } else {
        Err(validation(details))
    }
}

/* Flashcards */

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlashcardCreateInput {
    #[serde(rename = "termId", default)]
    pub term_id: Option<String>,
    #[serde(default)]
    pub front: Option<String>,
    #[serde(default)]
    pub back: Option<String>,
    #[serde(rename = "sourcePaperId", default)]
    pub source_paper_id: Option<String>,
}

pub struct ValidatedFlashcardCreate {
    pub term_id: Option<ObjectId>,
    pub front: Option<String>,
    pub back: Option<String>,
    pub source_paper_id: Option<ObjectId>,
}

pub fn validate_flashcard_create(
    input: FlashcardCreateInput,
) -> Result<ValidatedFlashcardCreate, AppError> {
    let mut details = Vec::new();
    let term_id = match &input.term_id {
        Some(s) => parse_oid24(s, "termId", &mut details),
        None => None,
    };
    if let Some(f) = &input.front {
        check_str(&mut details, "front", f, 1, 1000);
    }
    if let Some(b) = &input.back {
        check_str(&mut details, "back", b, 1, 5000);
    }
    let source_paper_id = match &input.source_paper_id {
        Some(s) => parse_oid24(s, "sourcePaperId", &mut details),
        None => None,
    };
    let has_pair = input
        .front
        .as_ref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false)
        && input
            .back
            .as_ref()
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false);
    if input.term_id.is_none() && !has_pair {
        details.push(detail("", "Cần termId hoặc đủ front/back"));
    }
    if details.is_empty() {
        Ok(ValidatedFlashcardCreate {
            term_id,
            front: input.front.map(|s| s.trim().to_string()),
            back: input.back.map(|s| s.trim().to_string()),
            source_paper_id,
        })
    } else {
        Err(validation(details))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlashcardUpdateInput {
    #[serde(default)]
    pub front: Option<String>,
    #[serde(default)]
    pub back: Option<String>,
    #[serde(rename = "sourcePaperId", default)]
    pub source_paper_id: Option<Option<String>>,
}

#[derive(Debug, Default)]
pub struct ValidatedFlashcardUpdate {
    pub front: Option<String>,
    pub back: Option<String>,
    pub source_paper_id: Option<Option<ObjectId>>,
}

pub fn validate_flashcard_update(
    input: FlashcardUpdateInput,
) -> Result<ValidatedFlashcardUpdate, AppError> {
    let mut details = Vec::new();
    if let Some(f) = &input.front {
        check_str(&mut details, "front", f, 1, 1000);
    }
    if let Some(b) = &input.back {
        check_str(&mut details, "back", b, 1, 5000);
    }
    let source_paper_id = match &input.source_paper_id {
        Some(Some(s)) => Some(parse_oid24(s, "sourcePaperId", &mut details)),
        Some(None) => Some(None),
        None => None,
    };
    if input.front.is_none() && input.back.is_none() && input.source_paper_id.is_none() {
        details.push(detail("", "Không có dữ liệu cần cập nhật"));
    }
    if details.is_empty() {
        Ok(ValidatedFlashcardUpdate {
            front: input.front.map(|s| s.trim().to_string()),
            back: input.back.map(|s| s.trim().to_string()),
            source_paper_id,
        })
    } else {
        Err(validation(details))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewInput {
    pub quality: f64,
}

pub fn validate_review(input: ReviewInput) -> Result<i64, AppError> {
    let v = input.quality;
    if !v.is_finite() || v.fract() != 0.0 || !(0.0..=5.0).contains(&v) {
        return Err(validation(vec![detail(
            "quality",
            "quality phải là số nguyên từ 0 đến 5",
        )]));
    }
    Ok(v as i64)
}

/* Notes */

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoteCreateInput {
    pub text: String,
    #[serde(rename = "summaryId", default)]
    pub summary_id: Option<String>,
    #[serde(rename = "paperId", default)]
    pub paper_id: Option<String>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
}

pub struct ValidatedNoteCreate {
    pub text: String,
    pub summary_id: Option<ObjectId>,
    pub paper_id: Option<ObjectId>,
    pub tags: Vec<String>,
}

fn validate_tags(details: &mut Vec<ErrorDetail>, path: &str, tags: &[String]) -> Vec<String> {
    if tags.len() > 20 {
        details.push(detail(path, "Tối đa 20 thẻ"));
    }
    let mut out = Vec::new();
    for (i, t) in tags.iter().enumerate() {
        if t.trim().chars().count() > 50 {
            details.push(detail(&format!("{path}[{i}]"), "Thẻ tối đa 50 ký tự"));
        }
        out.push(t.trim().to_string());
    }
    out
}

pub fn validate_note_create(input: NoteCreateInput) -> Result<ValidatedNoteCreate, AppError> {
    let mut details = Vec::new();
    check_str(&mut details, "text", &input.text, 1, 10000);
    let summary_id = match &input.summary_id {
        Some(s) => parse_oid24(s, "summaryId", &mut details),
        None => None,
    };
    let paper_id = match &input.paper_id {
        Some(s) => parse_oid24(s, "paperId", &mut details),
        None => None,
    };
    let tags = validate_tags(
        &mut details,
        "tags",
        &input.tags.clone().unwrap_or_default(),
    );
    if details.is_empty() {
        Ok(ValidatedNoteCreate {
            text: input.text.trim().to_string(),
            summary_id,
            paper_id,
            tags,
        })
    } else {
        Err(validation(details))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoteUpdateInput {
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(rename = "appliedToProgramId", default)]
    pub applied_to_program_id: Option<Option<String>>,
}

#[derive(Debug, Default)]
pub struct ValidatedNoteUpdate {
    pub text: Option<String>,
    pub tags: Option<Vec<String>>,
    pub applied_to_program_id: Option<Option<ObjectId>>,
}

pub fn validate_note_update(input: NoteUpdateInput) -> Result<ValidatedNoteUpdate, AppError> {
    let mut details = Vec::new();
    if let Some(text) = &input.text {
        check_str(&mut details, "text", text, 1, 10000);
    }
    let tags = input
        .tags
        .as_ref()
        .map(|t| validate_tags(&mut details, "tags", t));
    let applied = match &input.applied_to_program_id {
        Some(Some(s)) => Some(parse_oid24(s, "appliedToProgramId", &mut details)),
        Some(None) => Some(None),
        None => None,
    };
    if input.text.is_none() && input.tags.is_none() && input.applied_to_program_id.is_none() {
        details.push(detail("", "Không có dữ liệu cần cập nhật"));
    }
    if details.is_empty() {
        Ok(ValidatedNoteUpdate {
            text: input.text.map(|s| s.trim().to_string()),
            tags,
            applied_to_program_id: applied,
        })
    } else {
        Err(validation(details))
    }
}

/* Terms */

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TermCreateInput {
    pub en: String,
    pub vi: String,
    #[serde(default)]
    pub explanation: Option<String>,
    #[serde(default)]
    pub example: Option<String>,
    #[serde(rename = "sourcePaperId", default)]
    pub source_paper_id: Option<String>,
}

pub struct ValidatedTermCreate {
    pub en: String,
    pub vi: String,
    pub explanation: String,
    pub example: String,
    pub source_paper_id: Option<ObjectId>,
}

pub fn validate_term_create(input: TermCreateInput) -> Result<ValidatedTermCreate, AppError> {
    let mut details = Vec::new();
    check_str(&mut details, "en", &input.en, 1, 200);
    check_str(&mut details, "vi", &input.vi, 1, 200);
    let explanation = input.explanation.clone().unwrap_or_default();
    if explanation.trim().chars().count() > 2000 {
        details.push(detail("explanation", "explanation tối đa 2000 ký tự"));
    }
    let example = input.example.clone().unwrap_or_default();
    if example.trim().chars().count() > 2000 {
        details.push(detail("example", "example tối đa 2000 ký tự"));
    }
    let source_paper_id = match &input.source_paper_id {
        Some(s) => parse_oid24(s, "sourcePaperId", &mut details),
        None => None,
    };
    if details.is_empty() {
        Ok(ValidatedTermCreate {
            en: input.en.trim().to_string(),
            vi: input.vi.trim().to_string(),
            explanation: explanation.trim().to_string(),
            example: example.trim().to_string(),
            source_paper_id,
        })
    } else {
        Err(validation(details))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TermUpdateInput {
    #[serde(default)]
    pub en: Option<String>,
    #[serde(default)]
    pub vi: Option<String>,
    #[serde(default)]
    pub explanation: Option<String>,
    #[serde(default)]
    pub example: Option<String>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Default)]
pub struct ValidatedTermUpdate {
    pub en: Option<String>,
    pub vi: Option<String>,
    pub explanation: Option<String>,
    pub example: Option<String>,
    pub tags: Option<Vec<String>>,
}

pub fn validate_term_update(input: TermUpdateInput) -> Result<ValidatedTermUpdate, AppError> {
    let mut details = Vec::new();
    if let Some(v) = &input.en {
        check_str(&mut details, "en", v, 1, 200);
    }
    if let Some(v) = &input.vi {
        check_str(&mut details, "vi", v, 1, 200);
    }
    if let Some(v) = &input.explanation {
        if v.trim().chars().count() > 2000 {
            details.push(detail("explanation", "explanation tối đa 2000 ký tự"));
        }
    }
    if let Some(v) = &input.example {
        if v.trim().chars().count() > 2000 {
            details.push(detail("example", "example tối đa 2000 ký tự"));
        }
    }
    let tags = input
        .tags
        .as_ref()
        .map(|t| validate_tags(&mut details, "tags", t));
    if input.en.is_none()
        && input.vi.is_none()
        && input.explanation.is_none()
        && input.example.is_none()
        && input.tags.is_none()
    {
        details.push(detail("", "Không có dữ liệu cần cập nhật"));
    }
    if details.is_empty() {
        Ok(ValidatedTermUpdate {
            en: input.en.map(|s| s.trim().to_string()),
            vi: input.vi.map(|s| s.trim().to_string()),
            explanation: input.explanation.map(|s| s.trim().to_string()),
            example: input.example.map(|s| s.trim().to_string()),
            tags,
        })
    } else {
        Err(validation(details))
    }
}

/* Learning hub */

pub use super::validation_hub::{
    parse_recommendations_query, validate_apply_action, validate_dismiss, validate_track,
    ApplyActionInput, DismissInput, RecommendationsQuery, TrackInput, ValidatedApplyAction,
};
