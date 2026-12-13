//! DTO cho Research (Paper/Summary) va AI (BodyAssessment/AiQuiz) - tach tu contract.rs.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Bai bao khoa hoc cua user (Finder/Reader).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct PaperDto {
    #[serde(rename = "_id")]
    pub id: String,
    pub user_id: String,
    pub title: String,
    pub authors: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<i64>,
    pub journal: String,
    pub volume: String,
    pub issue: String,
    pub pages: String,
    pub doi: String,
    pub pmid: String,
    pub pmcid: String,
    pub url: String,
    pub full_text_url: String,
    pub pdf_url: String,
    #[serde(rename = "abstract")]
    pub abstract_: String,
    pub publication_types: Vec<String>,
    pub evidence_level: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_size: Option<i64>,
    pub citation_count: i64,
    pub is_open_access: bool,
    pub oa_status: String,
    pub is_retracted: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub journal_h_index: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub journal_impact_2yr: Option<f64>,
    pub tags: Vec<String>,
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct FigureHintDto {
    pub label: String,
    pub kind: String,
    pub page: i64,
    pub caption: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct TranslationDto {
    pub text: String,
    pub model: String,
    pub chars: i64,
    pub truncated: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct QaItemDto {
    pub question: String,
    pub answer: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
}

/// Ban tom tat bai bao (content la JSON tu do theo schema tom tat PT).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct SummaryDto {
    #[serde(rename = "_id")]
    pub id: String,
    pub user_id: String,
    pub paper_id: String,
    pub input_type: String,
    pub based_on: String,
    #[ts(type = "unknown")]
    pub content: serde_json::Value,
    pub status: String,
    pub progress: String,
    pub error: String,
    pub needs_review: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewed_at: Option<String>,
    pub source_text: String,
    pub source_url: String,
    pub source_kind: String,
    pub pdf_hash: String,
    pub pdf_pages: i64,
    pub figure_hints: Vec<FigureHintDto>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translation: Option<TranslationDto>,
    pub tags: Vec<String>,
    pub is_favorite: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saved_at: Option<String>,
    pub qa: Vec<QaItemDto>,
    pub model: String,
    pub prompt_version: String,
    pub cache_key: String,
    pub language: String,
    pub is_legacy: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct AssessmentImageDto {
    pub filename: String,
    pub view: String,
}

/// Danh gia anh co the bang vision AI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct BodyAssessmentDto {
    #[serde(rename = "_id")]
    pub id: String,
    pub user_id: String,
    pub date_key: String,
    pub goal: String,
    pub notes: String,
    pub images: Vec<AssessmentImageDto>,
    #[ts(type = "unknown")]
    pub metrics: serde_json::Value,
    #[ts(type = "unknown")]
    pub analysis: serde_json::Value,
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct AiQuizQuestionDto {
    pub question: String,
    pub options: Vec<String>,
    pub correct_index: i64,
    pub explanation: String,
}

/// Quiz AI sinh tu bai tom tat hoac bai giao trinh.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct AiQuizDto {
    pub title: String,
    pub questions: Vec<AiQuizQuestionDto>,
}
