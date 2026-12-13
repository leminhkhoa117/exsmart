//! Document BodyAssessment trong MongoDB (giong model Mongoose cu).

use bson::{doc, oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

use crate::contract::{AssessmentImageDto, BodyAssessmentDto};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AssessmentImageDoc {
    #[serde(default)]
    pub filename: String,
    #[serde(default)]
    pub view: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BodyAssessmentDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    #[serde(rename = "dateKey")]
    pub date_key: String,
    #[serde(default = "default_goal")]
    pub goal: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub images: Vec<AssessmentImageDoc>,
    #[serde(default)]
    pub metrics: serde_json::Value,
    pub analysis: serde_json::Value,
    #[serde(default)]
    pub model: String,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

fn default_goal() -> String {
    "maintain".to_string()
}

impl BodyAssessmentDoc {
    pub fn to_dto(&self) -> BodyAssessmentDto {
        BodyAssessmentDto {
            id: self.id.to_hex(),
            user_id: self.user_id.to_hex(),
            date_key: self.date_key.clone(),
            goal: self.goal.clone(),
            notes: self.notes.clone(),
            images: self
                .images
                .iter()
                .map(|i| AssessmentImageDto {
                    filename: i.filename.clone(),
                    view: i.view.clone(),
                })
                .collect(),
            metrics: self.metrics.clone(),
            analysis: self.analysis.clone(),
            model: self.model.clone(),
            created_at: self.created_at.as_ref().map(crate::auth::store::fmt_dt),
            updated_at: self.updated_at.as_ref().map(crate::auth::store::fmt_dt),
        }
    }
}

pub fn assessments_coll(db: &mongodb::Database) -> mongodb::Collection<BodyAssessmentDoc> {
    db.collection::<BodyAssessmentDoc>("bodyassessments")
}

pub fn parse_id(id: &str) -> Result<ObjectId, crate::error::AppError> {
    ObjectId::parse_str(id)
        .map_err(|_| crate::error::AppError::not_found("Không tìm thấy đánh giá"))
}

pub async fn find_for_user(
    database: &mongodb::Database,
    user_id: ObjectId,
    id: ObjectId,
) -> Result<BodyAssessmentDoc, crate::error::AppError> {
    assessments_coll(database)
        .find_one(doc! { "_id": id, "userId": user_id })
        .await?
        .ok_or_else(|| crate::error::AppError::not_found("Không tìm thấy đánh giá"))
}
