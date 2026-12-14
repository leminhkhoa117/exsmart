//! Index va $jsonSchema validator cho cac collection — tao idempotent luc khoi dong
//! (xem docs/REWRITE_RUST_PLAN.md muc 2.3). Tach tu db.rs o S7 de giu file < 600 dong.
use mongodb::{
    bson::{doc, Bson, Document},
    options::IndexOptions,
    Database, IndexModel,
};
use tracing::{info, warn};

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

fn index_is_ttl(idx: &Document) -> bool {
    // Mongo co the tra expireAfterSeconds dang Int32 hoac Int64 tuy phien ban.
    matches!(
        idx.get("expireAfterSeconds"),
        Some(Bson::Int32(_)) | Some(Bson::Int64(_))
    )
}

/// Drop cac index cung ten hoac cung key nhung chua co expireAfterSeconds
/// (DB cu cua Mongoose tao index nay bang createIndex thuong, khong phai TTL).
/// TTL khong doi duoc options cua index san co nen phai drop roi tao lai;
/// day chi la index TTL cua cache/lock nen viec nay khong mat du lieu.
async fn drop_non_ttl_conflicts(
    database: &Database,
    collection_name: &str,
    field: &str,
    index_name: &str,
) -> Result<(), String> {
    let existing = existing_indexes(database, collection_name).await?;
    for idx in &existing {
        let name = idx.get_str("name").unwrap_or("");
        let same_name = name == index_name;
        let same_key = idx
            .get_document("key")
            .map(|k| k.len() == 1 && k.contains_key(field))
            .unwrap_or(false);
        let is_ttl = index_is_ttl(idx);
        if (same_name || same_key) && !is_ttl && !name.is_empty() {
            database
                .collection::<Document>(collection_name)
                .drop_index(name)
                .await
                .map_err(|e| format!("Drop index drift {collection_name}.{name} that bai: {e}"))?;
            info!(
                collection = collection_name,
                index = name,
                "Drop index khong co TTL de tao lai dung TTL (DB cu)"
            );
        }
    }
    Ok(())
}

// Tao TTL index cho learningevents (180 ngay nhu TTL cu).
async fn ensure_learning_events_ttl(database: &Database) -> Result<(), String> {
    let existing = existing_indexes(database, "learningevents").await?;
    let has_ttl = existing.iter().any(|idx| {
        index_is_ttl(idx)
            && idx
                .get_document("key")
                .map(|k| k.contains_key("createdAt"))
                .unwrap_or(false)
    });
    if has_ttl {
        return Ok(());
    }
    drop_non_ttl_conflicts(database, "learningevents", "createdAt", "createdAt_1").await?;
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
        index_is_ttl(idx)
            && idx
                .get_document("key")
                .map(|k| k.contains_key(field))
                .unwrap_or(false)
    });
    if has_ttl {
        return Ok(());
    }
    let index_name = format!("{field}_1");
    drop_non_ttl_conflicts(database, collection_name, field, &index_name).await?;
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
fn collmod_permission_denied(error: &str) -> bool {
    error.contains("not allowed to do action [collMod]")
        || error.contains("code 13")
        || error.contains("Unauthorized")
        || error.contains("(AtlasError)")
        || error.contains("Error code 8000")
}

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
    let users_result = database
        .run_command(doc! {
            "collMod": "users",
            "validator": user_validator,
            "validationLevel": "moderate",
            "validationAction": "warn"
        })
        .await;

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
    let sessions_result = database
        .run_command(doc! {
            "collMod": "sessions",
            "validator": session_validator,
            "validationLevel": "moderate",
            "validationAction": "error"
        })
        .await;

    let mut applied = Vec::new();
    let mut skipped = Vec::new();
    for (name, result) in [("users", users_result), ("sessions", sessions_result)] {
        match result {
            Ok(_) => applied.push(name),
            Err(e) => {
                let msg = format!("{e}");
                if collmod_permission_denied(&msg) {
                    // Atlas user "Read and write to any database" khong co quyen collMod.
                    // Validator chi la lop phong thu bo sung: thieu quyen thi bo qua, khong chan khoi dong.
                    warn!(
                        collection = name,
                        "Bo qua $jsonSchema validator: user khong co quyen collMod (Atlas readWrite)"
                    );
                    skipped.push(name);
                } else {
                    return Err(format!("Ap validator {name} that bai: {msg}"));
                }
            }
        }
    }
    if !applied.is_empty() {
        info!(collections = ?applied, "Da ap $jsonSchema validator");
    }
    if !skipped.is_empty() {
        info!(
            collections = ?skipped,
            "Validator bi bo qua do thieu quyen collMod; du lieu van duoc bao ve boi unique index + code"
        );
    }
    Ok(())
}
