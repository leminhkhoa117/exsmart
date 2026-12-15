use bson::{DateTime, Document};
use mongodb::bson::{self, oid::ObjectId};
use serde::{Deserialize, Deserializer, Serialize};

use crate::contract::{BodyLogDto, ComputedDto, MeasurementsDto, PhotoDto};

fn de_opt_f64<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    let v = Option::<bson::Bson>::deserialize(deserializer)?;
    Ok(v.and_then(|b| crate::db::bson_to_f64(&b)))
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MeasurementsDoc {
    #[serde(
        rename = "waistCm",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub waist_cm: Option<f64>,
    #[serde(
        rename = "neckCm",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub neck_cm: Option<f64>,
    #[serde(
        rename = "hipCm",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub hip_cm: Option<f64>,
    #[serde(
        rename = "chestCm",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub chest_cm: Option<f64>,
    #[serde(
        rename = "armCm",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub arm_cm: Option<f64>,
    #[serde(
        rename = "thighCm",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub thigh_cm: Option<f64>,
}

impl MeasurementsDoc {
    pub fn to_dto(&self) -> MeasurementsDto {
        MeasurementsDto {
            waist_cm: self.waist_cm,
            neck_cm: self.neck_cm,
            hip_cm: self.hip_cm,
            chest_cm: self.chest_cm,
            arm_cm: self.arm_cm,
            thigh_cm: self.thigh_cm,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ComputedDoc {
    #[serde(
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub bmi: Option<f64>,
    #[serde(
        rename = "bodyFatNavy",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub body_fat_navy: Option<f64>,
    #[serde(
        rename = "leanMassKg",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub lean_mass_kg: Option<f64>,
    #[serde(
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub ffmi: Option<f64>,
    #[serde(
        rename = "ffmiNormalized",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub ffmi_normalized: Option<f64>,
    #[serde(
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub bmr: Option<f64>,
    #[serde(
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub tdee: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhotoDoc {
    pub filename: String,
    #[serde(default)]
    pub note: String,
    #[serde(
        rename = "uploadedAt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub uploaded_at: Option<DateTime>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BodyLogDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    pub date: DateTime,
    #[serde(rename = "dateKey")]
    pub date_key: String,
    #[serde(rename = "weightKg", deserialize_with = "de_opt_f64_required")]
    pub weight_kg: f64,
    #[serde(default)]
    pub measurements: MeasurementsDoc,
    #[serde(
        rename = "bodyFatPct",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub body_fat_pct: Option<f64>,
    #[serde(
        rename = "restingHr",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub resting_hr: Option<f64>,
    #[serde(
        rename = "sleepHours",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub sleep_hours: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<i64>,
    #[serde(
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub calories: Option<f64>,
    #[serde(
        rename = "proteinG",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub protein_g: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default)]
    pub photos: Vec<PhotoDoc>,
    #[serde(default)]
    pub computed: ComputedDoc,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

fn de_opt_f64_required<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    let v = bson::Bson::deserialize(deserializer)?;
    crate::db::bson_to_f64(&v)
        .ok_or_else(|| serde::de::Error::custom("weightKg phai la so"))
}

pub fn to_dto(log: &BodyLogDoc) -> BodyLogDto {
    BodyLogDto {
        id: log.id.to_hex(),
        user_id: log.user_id.to_hex(),
        date: crate::auth::store::fmt_dt(&log.date),
        date_key: log.date_key.clone(),
        weight_kg: log.weight_kg,
        measurements: log.measurements.to_dto(),
        body_fat_pct: log.body_fat_pct,
        resting_hr: log.resting_hr,
        sleep_hours: log.sleep_hours,
        steps: log.steps,
        calories: log.calories,
        protein_g: log.protein_g,
        notes: log.notes.clone(),
        photos: log
            .photos
            .iter()
            .map(|p| PhotoDto {
                filename: p.filename.clone(),
                note: p.note.clone(),
                uploaded_at: p.uploaded_at.as_ref().map(crate::auth::store::fmt_dt),
            })
            .collect(),
        computed: ComputedDto {
            bmi: log.computed.bmi,
            body_fat_navy: log.computed.body_fat_navy,
            lean_mass_kg: log.computed.lean_mass_kg,
            ffmi: log.computed.ffmi,
            ffmi_normalized: log.computed.ffmi_normalized,
            bmr: log.computed.bmr,
            tdee: log.computed.tdee,
        },
        created_at: log.created_at.as_ref().map(crate::auth::store::fmt_dt),
        updated_at: log.updated_at.as_ref().map(crate::auth::store::fmt_dt),
    }
}

pub type BodyLogsColl = mongodb::Collection<BodyLogDoc>;

pub fn logs_coll(db: &mongodb::Database) -> BodyLogsColl {
    db.collection::<BodyLogDoc>("bodylogs")
}

pub fn doc_coll(db: &mongodb::Database, name: &str) -> mongodb::Collection<Document> {
    db.collection::<Document>(name)
}
