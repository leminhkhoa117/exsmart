use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Metadata nhe cua mot bai hoc (dung trong cay giao trinh).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct LessonMetaDto {
    pub slug: String,
    #[serde(rename = "module")]
    pub module_: String,
    pub chapter: i64,
    pub chapter_title: String,
    pub order: f64,
    pub title: String,
    pub subtitle: String,
    pub minutes: i64,
    pub quiz_count: i64,
    pub term_count: i64,
    pub search_text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct LessonMetaProgressDto {
    pub slug: String,
    #[serde(rename = "module")]
    pub module_: String,
    pub chapter: i64,
    pub chapter_title: String,
    pub order: f64,
    pub title: String,
    pub subtitle: String,
    pub minutes: i64,
    pub quiz_count: i64,
    pub term_count: i64,
    pub search_text: String,
    pub status: String,
    pub quiz_best: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct ChapterDto {
    pub no: i64,
    pub title: String,
    pub lessons: Vec<LessonMetaProgressDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct CurriculumModuleDto {
    pub key: String,
    pub vi: String,
    pub en: String,
    pub blurb: String,
    pub lesson_count: i64,
    pub minutes_total: i64,
    pub completed: i64,
    pub chapters: Vec<ChapterDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct CurriculumOverallDto {
    pub total_lessons: i64,
    pub completed: i64,
    pub percent: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct CurriculumTreeDto {
    pub modules: Vec<CurriculumModuleDto>,
    pub overall: CurriculumOverallDto,
    pub continue_lesson: Option<String>,
    pub last_activity_at: Option<String>,
    pub disclaimer: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct LessonSectionDto {
    pub heading: String,
    pub body: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct LessonImageDto {
    pub file: String,
    pub caption: String,
    pub source: String,
    pub source_url: String,
    pub license: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct LessonTermDto {
    pub en: String,
    pub vi: String,
    pub def: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub example: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aliases: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct QuizQuestionDto {
    pub q: String,
    pub choices: Vec<String>,
    pub answer: i64,
    pub explain: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct LessonSourceDto {
    pub label: String,
    pub url: String,
    pub license: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct RelatedDto {
    pub muscles: Vec<String>,
    pub exercises: Vec<String>,
    pub calculators: Vec<String>,
    pub conditions: Vec<String>,
    pub evidence: Vec<String>,
}

/// Noi dung day du mot bai hoc.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct LessonContentDto {
    pub slug: String,
    #[serde(rename = "module")]
    pub module_: String,
    pub chapter: i64,
    pub chapter_title: String,
    pub order: f64,
    pub title: String,
    pub subtitle: String,
    pub minutes: i64,
    pub objectives: Vec<String>,
    pub sections: Vec<LessonSectionDto>,
    pub apply_box: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub safety_box: Option<String>,
    pub terms: Vec<LessonTermDto>,
    pub images: Vec<LessonImageDto>,
    pub quiz: Vec<QuizQuestionDto>,
    pub related: RelatedDto,
    pub sources: Vec<LessonSourceDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct EvidenceReferenceDto {
    pub id: String,
    pub title: String,
    pub authors: String,
    pub journal: String,
    pub year: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doi: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pmid: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct AppliedActionDto {
    pub action_type: String,
    pub label: String,
    pub surface: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "unknown")]
    pub payload: Option<serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct CurriculumProgressDto {
    #[serde(rename = "_id")]
    pub id: String,
    pub user_id: String,
    pub lesson_slug: String,
    pub status: String,
    pub quiz_best: i64,
    pub quiz_attempts: i64,
    pub last_quiz_score: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_viewed_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    pub mastery: i64,
    pub applied_actions: Vec<AppliedActionDto>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Tien do cua user trong mot bai (giong response cu cua GET lesson).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct LessonProgressViewDto {
    pub status: String,
    pub quiz_best: i64,
    pub quiz_attempts: i64,
    pub last_quiz_score: i64,
    pub mastery: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_viewed_at: Option<String>,
    pub applied_actions: Vec<AppliedActionDto>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct FlashcardDto {
    #[serde(rename = "_id")]
    pub id: String,
    pub user_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub term_id: Option<String>,
    pub front: String,
    pub back: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_paper_id: Option<String>,
    pub ease: f64,
    pub interval_days: i64,
    pub due_date: String,
    pub reps: i64,
    pub lapses: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct NoteDto {
    #[serde(rename = "_id")]
    pub id: String,
    pub user_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paper_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary_id: Option<String>,
    pub text: String,
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applied_to_program_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct TermDto {
    #[serde(rename = "_id")]
    pub id: String,
    pub user_id: String,
    pub en: String,
    pub vi: String,
    pub explanation: String,
    pub example: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_paper_id: Option<String>,
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct MicroQuizDto {
    pub q: String,
    pub choices: Vec<String>,
    pub answer: i64,
    pub explain: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct RecommendationActionDto {
    #[serde(rename = "type")]
    pub typ: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub muscle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tab: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct RecommendationDto {
    pub slug: String,
    pub title: String,
    pub subtitle: String,
    #[serde(rename = "module")]
    pub module_: String,
    pub minutes: i64,
    pub reason: String,
    pub status: String,
    pub mastery: i64,
    pub quiz_best: i64,
    pub key_takeaways: Vec<String>,
    pub micro_quiz: Vec<MicroQuizDto>,
    pub actions: Vec<RecommendationActionDto>,
    pub score: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct ReviewCandidateDto {
    pub slug: String,
    pub title: String,
    pub minutes: i64,
    pub quiz_best: i64,
    pub mastery: i64,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct ContinueLessonDto {
    pub slug: String,
    pub title: String,
    pub minutes: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct AppliedLessonDto {
    pub slug: String,
    pub title: String,
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct LearningWeekDto {
    pub views: i64,
    pub quizzes: i64,
    pub applies: i64,
    pub unique_viewed: i64,
    pub unique_applied: i64,
    pub applied_lessons: Vec<AppliedLessonDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct LearningTotalsDto {
    pub completed: i64,
    pub total: i64,
    pub mastery_avg: i64,
    pub applied_actions: i64,
}

/// Tong quan hoc tap cua user (GET /learning/summary).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct LearningSummaryDto {
    pub continue_lesson: Option<ContinueLessonDto>,
    pub review_due: Vec<ReviewCandidateDto>,
    pub totals: LearningTotalsDto,
    pub week: LearningWeekDto,
    pub streak_days: i64,
}
