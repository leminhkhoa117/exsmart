//! Lam giau tinh trang OA/full-text qua Unpaywall + cache (tach tu finder.rs).

use futures_util::StreamExt;

use crate::app::AppState;

use super::access::is_verified_open_access;
use super::doc::PaperMeta;
use super::http::fetch_json_api;
use super::metadata::{normalize_doi, url_encode_component};

pub(super) async fn enrich_fulltext_availability(
    state: &AppState,
    items: Vec<PaperMeta>,
) -> Vec<PaperMeta> {
    let database = crate::auth::service::db(state);
    let enriched: Vec<(usize, PaperMeta)> = futures_util::stream::iter(
        items.into_iter().enumerate().collect::<Vec<_>>(),
    )
    .map(|(index, mut item)| {
        let state = state.clone();
        async move {
            let doi = normalize_doi(&item.doi);
            if doi.is_empty() {
                return (index, item);
            }
            let doi_lower = doi.to_lowercase();
            // Cache OA verification (7 ngay neu OA, 1 ngay neu khong).
            if let Ok(database) = crate::auth::service::db(&state) {
                if let Ok(Some(row)) = super::doc::oa_verifications_coll(&database)
                    .find_one(bson::doc! { "doi": doi_lower.clone(), "expiresAt": { "$gt": crate::auth::store::now_dt() } })
                    .await
                {
                    if row.is_open_access {
                        item.is_open_access = true;
                    }
                    if item.oa_status.trim().is_empty() {
                        item.oa_status = row.oa_status.clone();
                    }
                    if item.license.trim().is_empty() {
                        item.license = row.license.clone();
                    }
                    if item.pdf_url.trim().is_empty() {
                        item.pdf_url = row.pdf_url.clone();
                    }
                    if item.full_text_url.trim().is_empty() {
                        item.full_text_url = row.full_text_url.clone();
                    }
                    if item.pmcid.trim().is_empty() {
                        item.pmcid = row.pmcid.clone();
                    }
                    return (index, item);
                }
            }
            let url = format!(
                "{}/{}?email={}",
                state.config.unpaywall_base_url.trim().trim_end_matches('/'),
                url_encode_component(&doi),
                url_encode_component(&state.config.contact_email)
            );
            if let Ok(data) = fetch_json_api(&state, &url, 10000).await {
                if data.get("is_oa").and_then(|v| v.as_bool()).unwrap_or(false) {
                    item.is_open_access = true;
                    if item.oa_status.trim().is_empty() {
                        item.oa_status = data
                            .get("oa_status")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                    }
                    let pdf_url = data
                        .pointer("/best_oa_location/url_for_pdf")
                        .and_then(|v| v.as_str())
                        .or_else(|| {
                            data.get("oa_locations")
                                .and_then(|v| v.as_array())
                                .and_then(|arr| {
                                    arr.iter().find_map(|loc| {
                                        loc.get("url_for_pdf").and_then(|v| v.as_str())
                                    })
                                })
                        })
                        .unwrap_or("")
                        .to_string();
                    let landing = data
                        .pointer("/best_oa_location/url")
                        .and_then(|v| v.as_str())
                        .or_else(|| {
                            data.get("oa_locations")
                                .and_then(|v| v.as_array())
                                .and_then(|arr| {
                                    arr.iter()
                                        .find_map(|loc| loc.get("url").and_then(|v| v.as_str()))
                                })
                        })
                        .unwrap_or("")
                        .to_string();
                    let license = data
                        .pointer("/best_oa_location/license")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    if item.pdf_url.trim().is_empty() {
                        item.pdf_url = pdf_url.clone();
                    }
                    if item.full_text_url.trim().is_empty() {
                        item.full_text_url = landing.clone();
                    }
                    if item.license.trim().is_empty() {
                        item.license = license.clone();
                    }
                }
            }
            // Ghi cache OA.
            if let Ok(database) = crate::auth::service::db(&state) {
                let verified = is_verified_open_access(item.is_open_access, &item.oa_status);
                let ttl_ms: i64 = if verified { 7 * 24 * 3600 * 1000 } else { 24 * 3600 * 1000 };
                let now = crate::auth::store::now_dt();
                let expires = bson::DateTime::from_millis(now.timestamp_millis() + ttl_ms);
                let row = super::doc::OaVerificationDoc {
                    id: bson::oid::ObjectId::new(),
                    doi: doi_lower.clone(),
                    is_open_access: item.is_open_access,
                    oa_status: item.oa_status.clone(),
                    license: item.license.clone(),
                    pdf_url: item.pdf_url.clone(),
                    full_text_url: item.full_text_url.clone(),
                    pmcid: item.pmcid.clone(),
                    verified_at: Some(now),
                    expires_at: Some(expires),
                };
                let coll = super::doc::oa_verifications_coll(&database);
                if let Ok(Some(existing)) = coll.find_one(bson::doc! { "doi": doi_lower.clone() }).await {
                    let mut updated = existing;
                    updated.is_open_access = row.is_open_access;
                    updated.oa_status = row.oa_status;
                    updated.license = row.license;
                    updated.pdf_url = row.pdf_url;
                    updated.full_text_url = row.full_text_url;
                    updated.pmcid = row.pmcid;
                    updated.verified_at = Some(now);
                    updated.expires_at = Some(expires);
                    let _ = coll
                        .replace_one(bson::doc! { "_id": updated.id }, &updated)
                        .await;
                } else {
                    let _ = coll.insert_one(&row).await;
                }
            }
            let _ = database;
            (index, item)
        }
    })
    .buffer_unordered(5)
    .collect::<Vec<_>>()
    .await;
    let mut sorted = enriched;
    sorted.sort_by_key(|(index, _)| *index);
    sorted.into_iter().map(|(_, item)| item).collect()
}
