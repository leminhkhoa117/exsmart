use bson::{DateTime, Document};
use mongodb::bson::{self, oid::ObjectId};
use serde::{Deserialize, Serialize};

use crate::contract::{AppliedActionDto, CurriculumProgressDto, FlashcardDto, NoteDto, TermDto};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppliedActionDoc {
    #[serde(rename = "actionType")]
    pub action_type: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub surface: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<DateTime>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payload: Option<serde_json::Value>,
}

impl AppliedActionDoc {
    pub fn to_dto(&self) -> AppliedActionDto {
        AppliedActionDto {
            action_type: self.action_type.clone(),
            label: self.label.clone(),
            surface: self.surface.clone(),
            at: self.at.as_ref().map(crate::auth::store::fmt_dt),
            payload: self.payload.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurriculumProgressDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    #[serde(rename = "lessonSlug")]
    pub lesson_slug: String,
    #[serde(default = "default_reading")]
    pub status: String,
    #[serde(rename = "quizBest", default)]
    pub quiz_best: i64,
    #[serde(rename = "quizAttempts", default)]
    pub quiz_attempts: i64,
    #[serde(rename = "lastQuizScore", default)]
    pub last_quiz_score: i64,
    #[serde(
        rename = "lastViewedAt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_viewed_at: Option<DateTime>,
    #[serde(
        rename = "completedAt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub completed_at: Option<DateTime>,
    #[serde(default)]
    pub mastery: i64,
    #[serde(rename = "appliedActions", default)]
    pub applied_actions: Vec<AppliedActionDoc>,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

fn default_reading() -> String {
    "reading".to_string()
}

impl CurriculumProgressDoc {
    pub fn to_dto(&self) -> CurriculumProgressDto {
        CurriculumProgressDto {
            id: self.id.to_hex(),
            user_id: self.user_id.to_hex(),
            lesson_slug: self.lesson_slug.clone(),
            status: self.status.clone(),
            quiz_best: self.quiz_best,
            quiz_attempts: self.quiz_attempts,
            last_quiz_score: self.last_quiz_score,
            last_viewed_at: self.last_viewed_at.as_ref().map(crate::auth::store::fmt_dt),
            completed_at: self.completed_at.as_ref().map(crate::auth::store::fmt_dt),
            mastery: self.mastery,
            applied_actions: self.applied_actions.iter().map(|a| a.to_dto()).collect(),
            created_at: self.created_at.as_ref().map(crate::auth::store::fmt_dt),
            updated_at: self.updated_at.as_ref().map(crate::auth::store::fmt_dt),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlashcardDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    #[serde(rename = "termId", default, skip_serializing_if = "Option::is_none")]
    pub term_id: Option<ObjectId>,
    pub front: String,
    pub back: String,
    #[serde(
        rename = "sourcePaperId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub source_paper_id: Option<ObjectId>,
    #[serde(default = "default_ease")]
    pub ease: f64,
    #[serde(rename = "intervalDays", default)]
    pub interval_days: i64,
    #[serde(rename = "dueDate")]
    pub due_date: DateTime,
    #[serde(default)]
    pub reps: i64,
    #[serde(default)]
    pub lapses: i64,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

fn default_ease() -> f64 {
    2.5
}

impl FlashcardDoc {
    pub fn to_dto(&self) -> FlashcardDto {
        FlashcardDto {
            id: self.id.to_hex(),
            user_id: self.user_id.to_hex(),
            term_id: self.term_id.map(|id| id.to_hex()),
            front: self.front.clone(),
            back: self.back.clone(),
            source_paper_id: self.source_paper_id.map(|id| id.to_hex()),
            ease: self.ease,
            interval_days: self.interval_days,
            due_date: crate::auth::store::fmt_dt(&self.due_date),
            reps: self.reps,
            lapses: self.lapses,
            created_at: self.created_at.as_ref().map(crate::auth::store::fmt_dt),
            updated_at: self.updated_at.as_ref().map(crate::auth::store::fmt_dt),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningEventDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    #[serde(rename = "type")]
    pub typ: String,
    #[serde(rename = "lessonSlug", default)]
    pub lesson_slug: String,
    #[serde(default)]
    pub surface: String,
    #[serde(
        rename = "contextKey",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub context_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    #[serde(rename = "paperId", default, skip_serializing_if = "Option::is_none")]
    pub paper_id: Option<ObjectId>,
    #[serde(rename = "summaryId", default, skip_serializing_if = "Option::is_none")]
    pub summary_id: Option<ObjectId>,
    pub text: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(
        rename = "appliedToProgramId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub applied_to_program_id: Option<ObjectId>,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

impl NoteDoc {
    pub fn to_dto(&self) -> NoteDto {
        NoteDto {
            id: self.id.to_hex(),
            user_id: self.user_id.to_hex(),
            paper_id: self.paper_id.map(|id| id.to_hex()),
            summary_id: self.summary_id.map(|id| id.to_hex()),
            text: self.text.clone(),
            tags: self.tags.clone(),
            applied_to_program_id: self.applied_to_program_id.map(|id| id.to_hex()),
            created_at: self.created_at.as_ref().map(crate::auth::store::fmt_dt),
            updated_at: self.updated_at.as_ref().map(crate::auth::store::fmt_dt),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TermDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    pub en: String,
    pub vi: String,
    #[serde(default)]
    pub explanation: String,
    #[serde(default)]
    pub example: String,
    #[serde(
        rename = "sourcePaperId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub source_paper_id: Option<ObjectId>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

impl TermDoc {
    pub fn to_dto(&self) -> TermDto {
        TermDto {
            id: self.id.to_hex(),
            user_id: self.user_id.to_hex(),
            en: self.en.clone(),
            vi: self.vi.clone(),
            explanation: self.explanation.clone(),
            example: self.example.clone(),
            source_paper_id: self.source_paper_id.map(|id| id.to_hex()),
            tags: self.tags.clone(),
            created_at: self.created_at.as_ref().map(crate::auth::store::fmt_dt),
            updated_at: self.updated_at.as_ref().map(crate::auth::store::fmt_dt),
        }
    }
}

pub fn progress_coll(db: &mongodb::Database) -> mongodb::Collection<CurriculumProgressDoc> {
    db.collection::<CurriculumProgressDoc>("curriculumprogresses")
}

pub fn flashcards_coll(db: &mongodb::Database) -> mongodb::Collection<FlashcardDoc> {
    db.collection::<FlashcardDoc>("flashcards")
}

pub fn events_coll(db: &mongodb::Database) -> mongodb::Collection<LearningEventDoc> {
    db.collection::<LearningEventDoc>("learningevents")
}

pub fn notes_coll(db: &mongodb::Database) -> mongodb::Collection<NoteDoc> {
    db.collection::<NoteDoc>("notes")
}

pub fn terms_coll(db: &mongodb::Database) -> mongodb::Collection<TermDoc> {
    db.collection::<TermDoc>("terms")
}

pub fn doc_coll(db: &mongodb::Database, name: &str) -> mongodb::Collection<Document> {
    db.collection::<Document>(name)
}
