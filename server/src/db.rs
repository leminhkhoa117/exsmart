use std::time::Duration;

use mongodb::{
    bson::{doc, Document},
    error::Error as MongoError,
    options::IndexOptions,
    Client, Database, IndexModel,
};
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

async fn existing_indexes(database: &Database, collection: &str) -> Result<Vec<Document>, String> {
    let reply = match database
        .run_command(doc! { "listIndexes": collection })
        .await
    {
        Ok(r) => r,
        Err(e) => {
            // Collection chua ton tai (DB moi) -> chua co index nao.
            if format!("{e}").contains("NamespaceNotFound") {
                return Ok(Vec::new());
            }
            return Err(format!("listIndexes {collection} that bai: {e}"));
        }
    };
    let cursor = reply.get_document("cursor").cloned().unwrap_or_default();
    let batch = cursor.get_array("firstBatch").cloned().unwrap_or_default();
    let mut out = Vec::new();
    for item in batch.iter() {
        if let Some(d) = item.as_document() {
            out.push(d.clone());
        }
    }
    Ok(out)
}

/// Dam bao co dung mot index voi keys + unique/sparse mong muon (du keu ten).
/// - Da co index cung keys va cung flags (bat ky ten nao) -> bo qua (truong hop DB cu cua Mongoose).
/// - Co index cung keys nhung khac flags -> Err drift, khoi dong fail-fast.
/// - Chua co -> tao moi voi ten chuan.
async fn ensure_one(
    database: &Database,
    collection_name: &str,
    keys: Document,
    name: &str,
    unique: bool,
    sparse: bool,
) -> Result<(), String> {
    let existing = existing_indexes(database, collection_name).await?;
    for idx in &existing {
        let same_keys = idx
            .get_document("key")
            .map(|k| {
                if keys.values().any(|v| v.as_str() == Some("text")) {
                    // Text index cua MongoDB: key chi co _fts/_ftsx, cac truong nam o "weights".
                    let weights_match = idx
                        .get_document("weights")
                        .map(|w| keys.iter().all(|(field, _)| w.contains_key(field)))
                        .unwrap_or(false);
                    weights_match || keys.iter().all(|(field, val)| k.get(field) == Some(val))
                } else {
                    k == &keys
                }
            })
            .unwrap_or(false);
        if same_keys {
            let is_unique = idx.get_bool("unique").unwrap_or(false);
            let is_sparse = idx.get_bool("sparse").unwrap_or(false);
            if is_unique == unique && is_sparse == sparse {
                info!(
                    collection = collection_name,
                    index = idx.get_str("name").unwrap_or("?"),
                    "Index da ton tai dung spec, giu nguyen"
                );
                return Ok(());
            }
            return Err(format!(
                "Index drift tren {collection_name} (keys={keys:?}): co index {} unique={is_unique} sparse={is_sparse}, can unique={unique} sparse={sparse}",
                idx.get_str("name").unwrap_or("?")
            ));
        }
    }
    let options = match (unique, sparse) {
        (true, true) => IndexOptions::builder()
            .name(name.to_string())
            .unique(true)
            .sparse(true)
            .build(),
        (true, false) => IndexOptions::builder()
            .name(name.to_string())
            .unique(true)
            .build(),
        (false, true) => IndexOptions::builder()
            .name(name.to_string())
            .sparse(true)
            .build(),
        (false, false) => IndexOptions::builder().name(name.to_string()).build(),
    };
    database
        .collection::<Document>(collection_name)
        .create_index(IndexModel::builder().keys(keys).options(options).build())
        .await
        .map_err(|e| format!("Tao index {name} tren {collection_name} that bai: {e}"))?;
    info!(
        collection = collection_name,
        index = name,
        "Da tao index moi"
    );
    Ok(())
}

// Tao TTL index cho learningevents (180 ngay nhu TTL cu).
async fn ensure_learning_events_ttl(database: &Database) -> Result<(), String> {
    let existing = existing_indexes(database, "learningevents").await?;
    let has_ttl = existing.iter().any(|idx| {
        idx.get("expireAfterSeconds")
            .and_then(|v| v.as_i64())
            .is_some()
            && idx
                .get_document("key")
                .map(|k| k.contains_key("createdAt"))
                .unwrap_or(false)
    });
    if has_ttl {
        return Ok(());
    }
    database
        .run_command(doc! {
            "createIndexes": "learningevents",
            "indexes": [{ "key": { "createdAt": 1 }, "name": "createdAt_1", "expireAfterSeconds": 15552000 }]
        })
        .await
        .map_err(|e| format!("Tao TTL index learningevents that bai: {e}"))?;
    Ok(())
}

async fn ensure_ttl_index(
    database: &Database,
    collection_name: &str,
    field: &str,
) -> Result<(), String> {
    let existing = existing_indexes(database, collection_name).await?;
    let has_ttl = existing.iter().any(|idx| {
        idx.get("expireAfterSeconds")
            .and_then(|v| v.as_i64())
            .is_some()
            && idx
                .get_document("key")
                .map(|k| k.contains_key(field))
                .unwrap_or(false)
    });
    if has_ttl {
        return Ok(());
    }
    let index_name = format!("{field}_1");
    database
        .run_command(doc! {
            "createIndexes": collection_name,
            "indexes": [{ "key": { field: 1 }, "name": index_name, "expireAfterSeconds": 0 }]
        })
        .await
        .map_err(|e| format!("Tao TTL index {collection_name}.{field} that bai: {e}"))?;
    Ok(())
}

pub async fn ensure_indexes(database: &Database) -> Result<(), String> {
    ensure_one(
        database,
        "users",
        doc! { "email": 1 },
        "email_unique",
        true,
        false,
    )
    .await?;
    ensure_one(
        database,
        "users",
        doc! { "googleId": 1 },
        "googleId_unique_sparse",
        true,
        true,
    )
    .await?;
    ensure_one(
        database,
        "sessions",
        doc! { "tokenHash": 1 },
        "tokenHash_unique",
        true,
        false,
    )
    .await?;
    ensure_one(
        database,
        "sessions",
        doc! { "userId": 1, "expiresAt": 1 },
        "user_expires",
        false,
        false,
    )
    .await?;
    ensure_one(
        database,
        "exercises",
        doc! { "slug": 1 },
        "slug_unique",
        true,
        false,
    )
    .await?;
    ensure_one(
        database,
        "exercises",
        doc! { "nameVi": "text", "nameEn": "text" },
        "text_search",
        false,
        false,
    )
    .await?;
    ensure_one(
        database,
        "workoutsessions",
        doc! { "userId": 1, "dateKey": 1 },
        "user_datekey",
        false,
        false,
    )
    .await?;

    ensure_one(
        database,
        "curriculumprogresses",
        doc! { "userId": 1, "lessonSlug": 1 },
        "user_lesson_unique",
        true,
        false,
    )
    .await?;
    ensure_one(
        database,
        "curriculumprogresses",
        doc! { "userId": 1, "lastViewedAt": 1 },
        "user_last_viewed",
        false,
        false,
    )
    .await?;
    ensure_one(
        database,
        "flashcards",
        doc! { "userId": 1, "dueDate": 1 },
        "user_due",
        false,
        false,
    )
    .await?;
    ensure_one(
        database,
        "learningevents",
        doc! { "userId": 1, "type": 1, "surface": 1, "lessonSlug": 1, "createdAt": -1 },
        "user_type_surface_lesson_created",
        false,
        false,
    )
    .await?;
    ensure_one(
        database,
        "learningevents",
        doc! { "userId": 1, "createdAt": 1 },
        "user_created",
        false,
        false,
    )
    .await?;
    ensure_one(
        database,
        "terms",
        doc! { "userId": 1, "en": 1 },
        "user_en_unique",
        true,
        false,
    )
    .await?;
    ensure_one(
        database,
        "notes",
        doc! { "userId": 1, "createdAt": -1 },
        "user_created_desc",
        false,
        false,
    )
    .await?;
    ensure_learning_events_ttl(database).await?;

    ensure_one(
        database,
        "foodcaches",
        doc! { "gtin": 1 },
        "gtin_unique",
        true,
        false,
    )
    .await?;
    ensure_one(
        database,
        "foodfavorites",
        doc! { "userId": 1, "name": 1, "portion": 1 },
        "user_name_portion_unique",
        true,
        false,
    )
    .await?;
    ensure_one(
        database,
        "meals",
        doc! { "userId": 1, "dateKey": 1 },
        "user_datekey",
        false,
        false,
    )
    .await?;
    ensure_one(
        database,
        "mealplans",
        doc! { "userId": 1, "status": 1, "createdAt": -1 },
        "user_status_created",
        false,
        false,
    )
    .await?;
    ensure_one(
        database,
        "mealplans",
        doc! { "userId": 1, "startDate": -1, "endDate": -1 },
        "user_start_end",
        false,
        false,
    )
    .await?;
    ensure_one(
        database,
        "mealplanreviews",
        doc! { "userId": 1, "planId": 1, "weekStart": 1 },
        "user_plan_week_unique",
        true,
        false,
    )
    .await?;

    ensure_one(
        database,
        "aiusages",
        doc! { "userId": 1, "dateKey": 1 },
        "user_datekey_unique",
        true,
        false,
    )
    .await?;
    ensure_one(
        database,
        "papers",
        doc! { "userId": 1, "doi": 1 },
        "user_doi_sparse",
        false,
        true,
    )
    .await?;
    ensure_one(
        database,
        "papers",
        doc! { "userId": 1, "pmid": 1 },
        "user_pmid_sparse",
        false,
        true,
    )
    .await?;
    ensure_one(
        database,
        "papers",
        doc! { "userId": 1, "tags": 1 },
        "user_tags",
        false,
        false,
    )
    .await?;
    ensure_one(
        database,
        "summaries",
        doc! { "userId": 1, "createdAt": -1 },
        "user_created",
        false,
        false,
    )
    .await?;
    ensure_one(
        database,
        "summaries",
        doc! { "userId": 1, "status": 1, "updatedAt": -1 },
        "user_status_updated",
        false,
        false,
    )
    .await?;
    ensure_one(
        database,
        "summaries",
        doc! { "userId": 1, "paperId": 1, "cacheKey": 1 },
        "user_paper_cache",
        false,
        false,
    )
    .await?;
    ensure_one(
        database,
        "summaryjoblocks",
        doc! { "userId": 1, "cacheKey": 1 },
        "user_cachekey_unique",
        true,
        false,
    )
    .await?;
    ensure_one(
        database,
        "oaverifications",
        doc! { "doi": 1 },
        "doi_unique",
        true,
        false,
    )
    .await?;
    ensure_one(
        database,
        "bodyassessments",
        doc! { "userId": 1, "createdAt": -1 },
        "user_created",
        false,
        false,
    )
    .await?;
    ensure_one(
        database,
        "bodyassessments",
        doc! { "userId": 1, "dateKey": -1 },
        "user_datekey_desc",
        false,
        false,
    )
    .await?;
    ensure_one(
        database,
        "planevaluations",
        doc! { "userId": 1, "programId": 1, "createdAt": -1 },
        "user_program_created",
        false,
        false,
    )
    .await?;
    ensure_ttl_index(database, "summaryjoblocks", "expiresAt").await?;
    ensure_ttl_index(database, "oaverifications", "expiresAt").await?;

    info!("Da dam bao index cho users, sessions");
    Ok(())
}

/// $jsonSchema validator cho collection chinh (bu phan nao khoi khong co FK/CHECK nhu quan he).
/// users dung validationAction=warn trong M0 de khong vo du lieu cu truoc khi audit o S1;
/// sessions dung error vi moi document ghi tu app moi deu tuan thu schema.
pub async fn apply_validators(database: &Database) -> Result<(), String> {
    let user_validator = doc! {
        "$jsonSchema": {
            "bsonType": "object",
            "required": ["email", "name"],
            "properties": {
                "email": { "bsonType": "string", "pattern": "^[^\\s@]+@[^\\s@]+\\.[^\\s@]+$" },
                "name": { "bsonType": "string" },
                "hasPassword": { "bsonType": "bool" },
                "googleLinked": { "bsonType": "bool" },
                "emailVerified": { "bsonType": "bool" },
            }
        }
    };
    database
        .run_command(doc! {
            "collMod": "users",
            "validator": user_validator,
            "validationLevel": "moderate",
            "validationAction": "warn"
        })
        .await
        .map_err(|e| format!("Ap validator users that bai: {e}"))?;

    let session_validator = doc! {
        "$jsonSchema": {
            "bsonType": "object",
            "required": ["userId", "tokenHash", "expiresAt"],
            "properties": {
                "tokenHash": { "bsonType": "string" },
                "remember": { "bsonType": "bool" },
                "authVersion": { "bsonType": ["int", "long", "double"] },
            }
        }
    };
    database
        .run_command(doc! {
            "collMod": "sessions",
            "validator": session_validator,
            "validationLevel": "moderate",
            "validationAction": "error"
        })
        .await
        .map_err(|e| format!("Ap validator sessions that bai: {e}"))?;

    info!("Da ap $jsonSchema validator cho users (warn) va sessions (error)");
    Ok(())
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
