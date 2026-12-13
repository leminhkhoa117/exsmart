use futures_util::AsyncReadExt;
use futures_util::AsyncWriteExt;
use mongodb::options::GridFsBucketOptions;

use crate::{app::AppState, error::AppError};

/// Detect dinh dang anh qua magic bytes (port detectImageExt cu).
pub fn detect_image_ext(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() > 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        Some("jpg")
    } else if bytes.len() > 8 && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        Some("png")
    } else if bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

pub fn mime_for_filename(filename: &str) -> &'static str {
    match filename
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_lowercase()
        .as_str()
    {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        _ => "application/octet-stream",
    }
}

/// Luu anh: GridFS kind "images" khi STORAGE_DRIVER=mongo, nguoc lai ghi DB dia noi bo ( nhu fileStore cu).
pub async fn save_image(
    state: &AppState,
    bytes: &[u8],
    disk_subdir: &str,
    prefix: &str,
) -> Result<String, AppError> {
    let ext = detect_image_ext(bytes).ok_or_else(|| AppError::bad_request("Ảnh không hợp lệ"))?;
    let filename = format!("{prefix}-{}.{}", uuid::Uuid::new_v4().simple(), ext);
    if state.config.storage_driver == "mongo" {
        let database = crate::auth::service::db(state)?;
        let bucket = database.gridfs_bucket(
            GridFsBucketOptions::builder()
                .bucket_name("uploads".to_string())
                .build(),
        );
        let mut stream = bucket
            .open_upload_stream(format!("images/{filename}"))
            .await
            .map_err(|e| {
                tracing::error!(error = %e, "Mo GridFS upload stream that bai");
                AppError::internal()
            })?;
        stream.write_all(bytes).await.map_err(|e| {
            tracing::error!(error = %e, "Ghi anh len GridFS that bai");
            AppError::internal()
        })?;
        stream.close().await.map_err(|e| {
            tracing::error!(error = %e, "Dong GridFS upload stream that bai");
            AppError::internal()
        })?;
        return Ok(filename);
    }
    let dir = std::path::Path::new(&state.config.upload_dir).join(disk_subdir);
    tokio::fs::create_dir_all(&dir).await.map_err(|e| {
        tracing::error!(error = %e, "Tao thu muc upload that bai");
        AppError::internal()
    })?;
    tokio::fs::write(dir.join(&filename), bytes)
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "Ghi anh xuong dia that bai");
            AppError::internal()
        })?;
    Ok(filename)
}

pub async fn remove_image(state: &AppState, disk_subdir: &str, filename: &str) {
    if filename.is_empty() {
        return;
    }
    if state.config.storage_driver == "mongo" {
        if let Ok(database) = crate::auth::service::db(state) {
            let bucket = database.gridfs_bucket(
                GridFsBucketOptions::builder()
                    .bucket_name("uploads".to_string())
                    .build(),
            );
            let _ = bucket.delete_by_name(format!("images/{filename}")).await;
        }
        return;
    }
    let base = std::path::Path::new(filename)
        .file_name()
        .map(|s| s.to_string_lossy().to_string());
    if let Some(base) = base {
        let path = std::path::Path::new(&state.config.upload_dir)
            .join(disk_subdir)
            .join(base);
        let _ = tokio::fs::remove_file(path).await;
    }
}

/// Doc toan bo anh ve bo nho (anh toi da 8MB theo gioi han upload).
pub async fn read_image(
    state: &AppState,
    disk_subdir: &str,
    filename: &str,
) -> Result<Vec<u8>, AppError> {
    if state.config.storage_driver == "mongo" {
        let database = crate::auth::service::db(state)?;
        let bucket = database.gridfs_bucket(
            GridFsBucketOptions::builder()
                .bucket_name("uploads".to_string())
                .build(),
        );
        let mut stream = bucket
            .open_download_stream_by_name(format!("images/{filename}"))
            .await
            .map_err(|_| AppError::not_found("Không tìm thấy ảnh"))?;
        let mut data = Vec::new();
        stream
            .read_to_end(&mut data)
            .await
            .map_err(|_| AppError::internal())?;
        return Ok(data);
    }
    let base = std::path::Path::new(filename)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .ok_or_else(|| AppError::not_found("Không tìm thấy ảnh"))?;
    let path = std::path::Path::new(&state.config.upload_dir)
        .join(disk_subdir)
        .join(base);
    tokio::fs::read(&path).await.map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            AppError::not_found("Không tìm thấy ảnh")
        } else {
            AppError::internal()
        }
    })
}
