use std::collections::HashSet;

use bson::{doc, oid::ObjectId, Document};
use futures_util::StreamExt;
use mongodb::{options::GridFsBucketOptions, Database};
use serde::Deserialize;

use crate::{app::AppState, error::AppError};

use super::{account::get_user, password::verify_password, store::users_coll};

const DELETE_COLLECTIONS: &[&str] = &[
    "bodylogs",
    "calchistories",
    "programs",
    "workoutsessions",
    "paper",
    "summaries",
    "terms",
    "flashcards",
    "notes",
    "bodyassessments",
    "meals",
    "mealplans",
    "mealplanreviews",
    "planevaluations",
    "curriculumprogresses",
    "learningevents",
    "aiusages",
    "foodfavorites",
    "summaryjoblocks",
    "sessions",
];

#[derive(Debug, Default, Deserialize)]
struct PhotoRef {
    #[serde(default)]
    filename: String,
}
#[derive(Debug, Default, Deserialize)]
struct LogPhotos {
    #[serde(default)]
    photos: Vec<PhotoRef>,
}
#[derive(Debug, Default, Deserialize)]
struct ImageRef {
    #[serde(default)]
    filename: Option<String>,
}
#[derive(Debug, Default, Deserialize)]
struct MealImageDoc {
    #[serde(default)]
    image: Option<ImageRef>,
}
#[derive(Debug, Default, Deserialize)]
struct AssessmentImages {
    #[serde(default)]
    images: Vec<ImageRef>,
}
#[derive(Debug, Default, Deserialize)]
struct SummaryHash {
    #[serde(rename = "pdfHash", default)]
    pdf_hash: String,
}

fn safe_basename(name: &str) -> Option<String> {
    let base = std::path::Path::new(name)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())?;
    if base.is_empty() || base == "." || base == ".." {
        None
    } else {
        Some(base)
    }
}

async fn remove_files(state: &AppState, disk_subdir: &str, filenames: &[String]) {
    let database = match super::service::db(state) {
        Ok(d) => d,
        Err(_) => return,
    };
    if state.config.storage_driver == "mongo" {
        let bucket = database.gridfs_bucket(
            GridFsBucketOptions::builder()
                .bucket_name("uploads".to_string())
                .build(),
        );
        for name in filenames {
            if let Some(base) = safe_basename(name) {
                if let Err(e) = bucket.delete_by_name(format!("images/{base}")).await {
                    tracing::warn!(error = %e, filename = %base, "Xoa file GridFS that bai");
                }
            }
        }
        return;
    }
    for name in filenames {
        if let Some(base) = safe_basename(name) {
            let path = std::path::Path::new(&state.config.upload_dir)
                .join(disk_subdir)
                .join(base);
            let _ = tokio::fs::remove_file(path).await;
        }
    }
}

pub async fn delete_account(
    state: &AppState,
    user_id: ObjectId,
    password: Option<String>,
) -> Result<(), AppError> {
    let user = get_user(state, user_id).await?;
    let has_password = user.has_password || user.password_hash.is_some();
    if has_password {
        let pw = password
            .filter(|p| !p.is_empty())
            .ok_or_else(|| AppError::bad_request("Nhập mật khẩu để xác nhận xóa tài khoản"))?;
        let ok = match &user.password_hash {
            Some(hash) => verify_password(pw, hash.clone()).await,
            None => false,
        };
        if !ok {
            return Err(AppError::bad_request("Mật khẩu xác nhận không đúng"));
        }
    }

    let database = super::service::db(state)?;
    let filter = doc! { "userId": user_id };

    async fn collect<T>(
        database: &Database,
        coll: &str,
        filter: Document,
    ) -> Result<Vec<T>, AppError>
    where
        T: serde::de::DeserializeOwned + Unpin + Send + Sync,
    {
        let mut cursor = database.collection::<T>(coll).find(filter).await?;
        let mut out = Vec::new();
        while let Some(item) = cursor.next().await {
            out.push(item?);
        }
        Ok(out)
    }

    let logs: Vec<LogPhotos> = collect(&database, "bodylogs", filter.clone()).await?;
    let meals: Vec<MealImageDoc> = collect(&database, "meals", filter.clone()).await?;
    let assessments: Vec<AssessmentImages> =
        collect(&database, "bodyassessments", filter.clone()).await?;
    let summaries: Vec<SummaryHash> = collect(&database, "summaries", filter.clone()).await?;

    for name in DELETE_COLLECTIONS {
        database
            .collection::<Document>(name)
            .delete_many(filter.clone())
            .await?;
    }

    let photo_files: Vec<String> = logs
        .iter()
        .flat_map(|l| l.photos.iter().map(|p| p.filename.clone()))
        .collect();
    let meal_files: Vec<String> = meals
        .iter()
        .filter_map(|m| m.image.as_ref().and_then(|i| i.filename.clone()))
        .collect();
    let assess_files: Vec<String> = assessments
        .iter()
        .flat_map(|a| a.images.iter().filter_map(|i| i.filename.clone()))
        .collect();
    remove_files(state, "photos", &photo_files).await;
    remove_files(state, "meals", &meal_files).await;
    remove_files(state, "assessments", &assess_files).await;

    // PDF dung chung theo hash: chi xoa khi khong con summary nao tham chieu.
    let hashes: HashSet<String> = summaries
        .into_iter()
        .map(|s| s.pdf_hash)
        .filter(|h| !h.is_empty())
        .collect();
    for hash in hashes {
        let remaining = match database
            .collection::<Document>("summaries")
            .count_documents(doc! { "pdfHash": hash.clone() })
            .await
        {
            Ok(n) => n,
            Err(e) => {
                // Fail-safe: khong chac con ai tham chieu thi giu lai file, khong xoa PDF cua nguoi khac.
                tracing::error!(error = %e, pdf_hash = %hash, "Dem summary tham chieu PDF that bai, giu lai file");
                continue;
            }
        };
        if remaining > 0 {
            continue;
        }
        let valid_hex = hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit());
        if !valid_hex {
            continue;
        }
        let filename = format!("{}.pdf", hash.to_lowercase());
        if state.config.storage_driver == "mongo" {
            let bucket = database.gridfs_bucket(
                GridFsBucketOptions::builder()
                    .bucket_name("uploads".to_string())
                    .build(),
            );
            let _ = bucket.delete_by_name(format!("papers/{filename}")).await;
        } else {
            let path = std::path::Path::new(&state.config.upload_dir)
                .join("papers")
                .join(&filename);
            let _ = tokio::fs::remove_file(path).await;
        }
    }

    users_coll(&database)
        .delete_one(doc! { "_id": user_id })
        .await?;
    Ok(())
}
