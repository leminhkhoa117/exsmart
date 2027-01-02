pub mod access;
pub mod ask;
pub mod citations;
pub mod content_norm;
pub mod content_norm_extra;
pub mod doc;
pub mod enrich;
pub mod finder_oa;
pub mod finder_sources;
pub mod mapping;
pub mod pdf_render;
pub mod reader_jobs;
pub mod reader_resolve;
pub mod resolve;
pub mod summaries_apply;
pub mod summaries_ask;
pub mod summaries_export;
pub mod verifier;

pub mod export;
pub mod finder;
pub mod finder_landscape;
pub mod graph;
pub mod http;
pub mod metadata;
pub mod oa_candidates;
pub mod papers;
pub mod pdf;
pub mod pdf_fetch;
pub mod pipeline;
pub mod reader;
pub mod reader_admin;
pub mod research_api;
pub mod summaries;
pub mod summaries_list;
pub mod summaries_translate;
mod summary_prompt;
pub mod summary_style;
pub mod synthesize;
pub mod text;
pub mod text_chunks;

use axum::Router;

use crate::app::AppState;

pub fn router(state: AppState) -> Router<AppState> {
    Router::new()
        .merge(summaries::router(state.clone()))
        .merge(papers::router(state.clone()))
        .merge(research_api::router(state))
}
