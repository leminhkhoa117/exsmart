use std::time::Duration;

use mongodb::{
    bson::{doc, Document},
    error::Error as MongoError,
    Client, Database,
};

pub mod indexes;

pub use indexes::{apply_validators, ensure_indexes};
use tokio::time::timeout;
use tracing::info;

/// Ket noi MongoDB bang MONGO_URI hien tai (giu nguyen database/collections cu theo D1).
pub async fn connect(uri: &str) -> Result<Database, String> {
    let client = Client::with_uri_str(uri)
        .await
        .map_err(|e: MongoError| format!("Khong tao duoc Mongo client: {e}"))?;
    let database = client
        .default_database()
        .unwrap_or_else(|| client.database("pt-brain"));
    let ping = timeout(
        Duration::from_secs(10),
        database.run_command(doc! { "ping": 1 }),
    )
    .await
    .map_err(|_| "Ping MongoDB qua 10s o luc khoi dong".to_string())?
    .map_err(|e: MongoError| format!("Khong ket noi duoc MongoDB: {e}"))?;
    let _ = ping;
    Ok(database)
}

pub async fn ping_ok(database: &Database) -> bool {
    matches!(
        timeout(
            Duration::from_secs(2),
            database.run_command(doc! { "ping": 1 })
        )
        .await,
        Ok(Ok(_))
    )
}

/// Backfill nhe luc khoi dong nhu config/db.js cu (idempotent, chi update document con thieu).
pub async fn backfill_users(database: &Database) -> Result<(), String> {
    let users = database.collection::<Document>("users");
    let r1 = users
        .update_many(
            doc! { "passwordHash": { "$exists": true }, "hasPassword": { "$ne": true } },
            doc! { "$set": { "hasPassword": true } },
        )
        .await
        .map_err(|e| format!("Backfill hasPassword that bai: {e}"))?;
    let r2 = users
        .update_many(
            doc! { "googleId": { "$exists": true }, "googleLinked": { "$ne": true } },
            doc! { "$set": { "googleLinked": true } },
        )
        .await
        .map_err(|e| format!("Backfill googleLinked that bai: {e}"))?;
    if r1.modified_count > 0 || r2.modified_count > 0 {
        info!(
            has_password = r1.modified_count,
            google_linked = r2.modified_count,
            "Backfill users luc khoi dong"
        );
    }
    Ok(())
}
