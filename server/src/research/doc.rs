//! Document MongoDB cho Research: Paper, Summary, SummaryJobLock, OaVerification.

use bson::{doc, oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

use crate::contract::{FigureHintDto, PaperDto, QaItemDto, SummaryDto, TranslationDto};

pub const PROMPT_VERSION: &str = "v10.3";

/// Metadata bai bao trung gian giua cac nguon (EuropePMC/OpenAlex/Crossref/Unpaywall) va Finder/Reader.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaperMeta {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub authors: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<i64>,
    #[serde(default)]
    pub journal: String,
    #[serde(default)]
    pub volume: String,
    #[serde(default)]
    pub issue: String,
    #[serde(default)]
    pub pages: String,
    #[serde(default)]
    pub doi: String,
    #[serde(default)]
    pub pmid: String,
    #[serde(default)]
    pub pmcid: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub full_text_url: String,
    #[serde(default)]
    pub pdf_url: String,
    #[serde(rename = "abstract", default)]
    pub abstract_text: String,
    #[serde(default)]
    pub publication_types: Vec<String>,
    #[serde(default = "default_evidence_level")]
    pub evidence_level: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_size: Option<i64>,
    #[serde(default)]
    pub citation_count: i64,
    #[serde(default)]
    pub is_open_access: bool,
    #[serde(default)]
    pub oa_status: String,
    #[serde(default)]
    pub license: String,
    #[serde(default)]
    pub is_retracted: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub journal_h_index: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub journal_impact_2yr: Option<f64>,
    #[serde(default)]
    pub source: String,
}

fn default_evidence_level() -> i64 {
    5
}

fn default_manual() -> String {
    "manual".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaperDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub authors: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<i64>,
    #[serde(default)]
    pub journal: String,
    #[serde(default)]
    pub volume: String,
    #[serde(default)]
    pub issue: String,
    #[serde(default)]
    pub pages: String,
    #[serde(default)]
    pub doi: String,
    #[serde(default)]
    pub pmid: String,
    #[serde(default)]
    pub pmcid: String,
    #[serde(default)]
    pub url: String,
    #[serde(rename = "fullTextUrl", default)]
    pub full_text_url: String,
    #[serde(rename = "pdfUrl", default)]
    pub pdf_url: String,
    #[serde(rename = "abstract", default)]
    pub abstract_text: String,
    #[serde(rename = "publicationTypes", default)]
    pub publication_types: Vec<String>,
    #[serde(rename = "evidenceLevel", default = "default_evidence_level")]
    pub evidence_level: i64,
    #[serde(
        rename = "sampleSize",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sample_size: Option<i64>,
    #[serde(rename = "citationCount", default)]
    pub citation_count: i64,
    #[serde(rename = "isOpenAccess", default)]
    pub is_open_access: bool,
    #[serde(rename = "oaStatus", default)]
    pub oa_status: String,
    #[serde(rename = "isRetracted", default)]
    pub is_retracted: bool,
    #[serde(
        rename = "journalHIndex",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub journal_h_index: Option<f64>,
    #[serde(
        rename = "journalImpact2yr",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub journal_impact_2yr: Option<f64>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default = "default_manual")]
    pub source: String,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

impl PaperDoc {
    pub fn to_meta(&self) -> PaperMeta {
        PaperMeta {
            title: self.title.clone(),
            authors: self.authors.clone(),
            year: self.year,
            journal: self.journal.clone(),
            volume: self.volume.clone(),
            issue: self.issue.clone(),
            pages: self.pages.clone(),
            doi: self.doi.clone(),
            pmid: self.pmid.clone(),
            pmcid: self.pmcid.clone(),
            url: self.url.clone(),
            full_text_url: self.full_text_url.clone(),
            pdf_url: self.pdf_url.clone(),
            abstract_text: self.abstract_text.clone(),
            publication_types: self.publication_types.clone(),
            evidence_level: self.evidence_level,
            sample_size: self.sample_size,
            citation_count: self.citation_count,
            is_open_access: self.is_open_access,
            oa_status: self.oa_status.clone(),
            license: String::new(),
            is_retracted: self.is_retracted,
            journal_h_index: self.journal_h_index,
            journal_impact_2yr: self.journal_impact_2yr,
            source: self.source.clone(),
        }
    }

    pub fn to_dto(&self) -> PaperDto {
        PaperDto {
            id: self.id.to_hex(),
            user_id: self.user_id.to_hex(),
            title: self.title.clone(),
            authors: self.authors.clone(),
            year: self.year,
            journal: self.journal.clone(),
            volume: self.volume.clone(),
            issue: self.issue.clone(),
            pages: self.pages.clone(),
            doi: self.doi.clone(),
            pmid: self.pmid.clone(),
            pmcid: self.pmcid.clone(),
            url: self.url.clone(),
            full_text_url: self.full_text_url.clone(),
            pdf_url: self.pdf_url.clone(),
            abstract_: self.abstract_text.clone(),
            publication_types: self.publication_types.clone(),
            evidence_level: self.evidence_level,
            sample_size: self.sample_size,
            citation_count: self.citation_count,
            is_open_access: self.is_open_access,
            oa_status: self.oa_status.clone(),
            is_retracted: self.is_retracted,
            journal_h_index: self.journal_h_index,
            journal_impact_2yr: self.journal_impact_2yr,
            tags: self.tags.clone(),
            source: self.source.clone(),
            created_at: self.created_at.as_ref().map(crate::auth::store::fmt_dt),
            updated_at: self.updated_at.as_ref().map(crate::auth::store::fmt_dt),
        }
    }
}

pub fn paper_doc_from_meta(user_id: ObjectId, meta: &PaperMeta, now: DateTime) -> PaperDoc {
    PaperDoc {
        id: ObjectId::new(),
        user_id,
        title: meta.title.clone(),
        authors: meta.authors.clone(),
        year: meta.year,
        journal: meta.journal.clone(),
        volume: meta.volume.clone(),
        issue: meta.issue.clone(),
        pages: meta.pages.clone(),
        doi: meta.doi.trim().to_lowercase(),
        pmid: meta.pmid.clone(),
        pmcid: meta.pmcid.clone(),
        url: meta.url.clone(),
        full_text_url: meta.full_text_url.clone(),
        pdf_url: meta.pdf_url.clone(),
        abstract_text: meta.abstract_text.clone(),
        publication_types: meta.publication_types.clone(),
        evidence_level: if meta.evidence_level == 0 {
            5
        } else {
            meta.evidence_level
        },
        sample_size: meta.sample_size,
        citation_count: meta.citation_count,
        is_open_access: meta.is_open_access,
        oa_status: meta.oa_status.clone(),
        is_retracted: meta.is_retracted,
        journal_h_index: meta.journal_h_index,
        journal_impact_2yr: meta.journal_impact_2yr,
        tags: Vec::new(),
        source: if meta.source.is_empty() {
            "manual".to_string()
        } else {
            meta.source.clone()
        },
        created_at: Some(now),
        updated_at: Some(now),
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FigureHintDoc {
    #[serde(default)]
    pub label: String,
    #[serde(default = "default_figure_kind")]
    pub kind: String,
    #[serde(default)]
    pub page: i64,
    #[serde(default)]
    pub caption: String,
}

fn default_figure_kind() -> String {
    "figure".to_string()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TranslationDoc {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub chars: i64,
    #[serde(default)]
    pub truncated: bool,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
}

impl TranslationDoc {
    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty()
    }

    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "text": self.text,
            "model": self.model,
            "chars": self.chars,
            "truncated": self.truncated,
            "createdAt": self.created_at.as_ref().map(crate::auth::store::fmt_dt),
        })
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QaDoc {
    #[serde(default)]
    pub question: String,
    #[serde(default)]
    pub answer: String,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
}

fn default_ready() -> String {
    "ready".to_string()
}

fn default_abstract() -> String {
    "abstract".to_string()
}

fn default_abstract_only() -> String {
    "abstract_only".to_string()
}

fn default_prompt_version() -> String {
    "v1".to_string()
}

fn default_language() -> String {
    "vi".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummaryDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    #[serde(rename = "paperId")]
    pub paper_id: ObjectId,
    #[serde(rename = "inputType", default = "default_abstract")]
    pub input_type: String,
    #[serde(rename = "basedOn", default = "default_abstract_only")]
    pub based_on: String,
    #[serde(default)]
    pub content: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facts: Option<serde_json::Value>,
    #[serde(default = "default_ready")]
    pub status: String,
    #[serde(default)]
    pub progress: String,
    #[serde(default)]
    pub error: String,
    #[serde(rename = "needsReview", default)]
    pub needs_review: bool,
    #[serde(
        rename = "reviewedAt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub reviewed_at: Option<DateTime>,
    #[serde(rename = "sourceText", default)]
    pub source_text: String,
    #[serde(rename = "sourceUrl", default)]
    pub source_url: String,
    #[serde(rename = "sourceKind", default = "default_abstract")]
    pub source_kind: String,
    #[serde(rename = "pdfHash", default)]
    pub pdf_hash: String,
    #[serde(rename = "pdfPages", default)]
    pub pdf_pages: i64,
    #[serde(rename = "figureHints", default)]
    pub figure_hints: Vec<FigureHintDoc>,
    #[serde(default)]
    pub translation: TranslationDoc,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(rename = "isFavorite", default)]
    pub is_favorite: bool,
    #[serde(rename = "savedAt", default, skip_serializing_if = "Option::is_none")]
    pub saved_at: Option<DateTime>,
    #[serde(default)]
    pub qa: Vec<QaDoc>,
    #[serde(default)]
    pub model: String,
    #[serde(rename = "promptVersion", default = "default_prompt_version")]
    pub prompt_version: String,
    #[serde(rename = "cacheKey", default, skip_serializing_if = "Option::is_none")]
    pub cache_key: Option<String>,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

impl SummaryDoc {
    /// needsReview hien thi cho client: co/khong qua kiem tra va chua duoc user xac nhan doi chieu.
    pub fn effective_needs_review(&self) -> bool {
        if self.reviewed_at.is_some() {
            return false;
        }
        if self.needs_review {
            return true;
        }
        self.content
            .get("verification")
            .and_then(|v| v.get("passed"))
            .and_then(|v| v.as_bool())
            == Some(false)
    }

    pub fn is_legacy(&self) -> bool {
        let version = if self.prompt_version.is_empty() {
            "v1"
        } else {
            self.prompt_version.as_str()
        };
        version != PROMPT_VERSION
    }

    pub fn to_dto(&self) -> SummaryDto {
        SummaryDto {
            id: self.id.to_hex(),
            user_id: self.user_id.to_hex(),
            paper_id: self.paper_id.to_hex(),
            input_type: self.input_type.clone(),
            based_on: self.based_on.clone(),
            content: self.content.clone(),
            status: if self.status.is_empty() {
                "ready".to_string()
            } else {
                self.status.clone()
            },
            progress: self.progress.clone(),
            error: self.error.clone(),
            needs_review: self.effective_needs_review(),
            reviewed_at: self.reviewed_at.as_ref().map(crate::auth::store::fmt_dt),
            source_text: self.source_text.clone(),
            source_url: self.source_url.clone(),
            source_kind: self.source_kind.clone(),
            pdf_hash: self.pdf_hash.clone(),
            pdf_pages: self.pdf_pages,
            figure_hints: self
                .figure_hints
                .iter()
                .map(|h| FigureHintDto {
                    label: h.label.clone(),
                    kind: h.kind.clone(),
                    page: h.page,
                    caption: h.caption.clone(),
                })
                .collect(),
            translation: if self.translation.is_empty() {
                None
            } else {
                Some(TranslationDto {
                    text: self.translation.text.clone(),
                    model: self.translation.model.clone(),
                    chars: self.translation.chars,
                    truncated: self.translation.truncated,
                    created_at: self
                        .translation
                        .created_at
                        .as_ref()
                        .map(crate::auth::store::fmt_dt),
                })
            },
            tags: self.tags.clone(),
            is_favorite: self.is_favorite,
            saved_at: self.saved_at.as_ref().map(crate::auth::store::fmt_dt),
            qa: self
                .qa
                .iter()
                .map(|q| QaItemDto {
                    question: q.question.clone(),
                    answer: q.answer.clone(),
                    created_at: q.created_at.as_ref().map(crate::auth::store::fmt_dt),
                })
                .collect(),
            model: self.model.clone(),
            prompt_version: self.prompt_version.clone(),
            cache_key: self.cache_key.clone().unwrap_or_default(),
            language: if self.language.is_empty() {
                "vi".to_string()
            } else {
                self.language.clone()
            },
            is_legacy: self.is_legacy(),
            created_at: self.created_at.as_ref().map(crate::auth::store::fmt_dt),
            updated_at: self.updated_at.as_ref().map(crate::auth::store::fmt_dt),
        }
    }

    /// Ban JSON tra cho client: DTO summary (khong kem facts) + paper/sourceText tuy handler them vao.
    pub fn to_view_value(&self) -> serde_json::Value {
        serde_json::to_value(self.to_dto()).unwrap_or(serde_json::Value::Null)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummaryJobLockDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    #[serde(rename = "cacheKey")]
    pub cache_key: String,
    #[serde(rename = "expiresAt")]
    pub expires_at: DateTime,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OaVerificationDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(default)]
    pub doi: String,
    #[serde(rename = "isOpenAccess", default)]
    pub is_open_access: bool,
    #[serde(rename = "oaStatus", default)]
    pub oa_status: String,
    #[serde(default)]
    pub license: String,
    #[serde(rename = "pdfUrl", default)]
    pub pdf_url: String,
    #[serde(rename = "fullTextUrl", default)]
    pub full_text_url: String,
    #[serde(default)]
    pub pmcid: String,
    #[serde(
        rename = "verifiedAt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub verified_at: Option<DateTime>,
    #[serde(rename = "expiresAt", default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime>,
}

pub fn papers_coll(db: &mongodb::Database) -> mongodb::Collection<PaperDoc> {
    db.collection::<PaperDoc>("papers")
}

pub fn summaries_coll(db: &mongodb::Database) -> mongodb::Collection<SummaryDoc> {
    db.collection::<SummaryDoc>("summaries")
}

pub fn summary_locks_coll(db: &mongodb::Database) -> mongodb::Collection<bson::Document> {
    db.collection::<bson::Document>("summaryjoblocks")
}

pub fn oa_verifications_coll(db: &mongodb::Database) -> mongodb::Collection<OaVerificationDoc> {
    db.collection::<OaVerificationDoc>("oaverifications")
}

pub fn parse_summary_id(id: &str) -> Result<ObjectId, crate::error::AppError> {
    ObjectId::parse_str(id)
        .map_err(|_| crate::error::AppError::not_found("Không tìm thấy bản tóm tắt"))
}

pub fn parse_paper_id(id: &str) -> Result<ObjectId, crate::error::AppError> {
    ObjectId::parse_str(id).map_err(|_| crate::error::AppError::not_found("Không tìm thấy bài báo"))
}

pub async fn find_paper_by_id(
    database: &mongodb::Database,
    id: ObjectId,
) -> Result<Option<PaperDoc>, crate::error::AppError> {
    Ok(papers_coll(database).find_one(doc! { "_id": id }).await?)
}
