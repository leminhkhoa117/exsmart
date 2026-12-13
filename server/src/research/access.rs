//! Chinh sach truy cap nghien cuu (port accessPolicy/fullText/evidence cu).

use axum::http::StatusCode;
use serde_json::json;

use crate::error::AppError;

use super::doc::PaperMeta;

pub const RESEARCH_ACCESS_POLICY: &str = "oa_fulltext";

const OA_STATUSES: [&str; 5] = ["gold", "hybrid", "green", "bronze", "diamond"];

pub fn is_verified_open_access(is_open_access: bool, oa_status: &str) -> bool {
    is_open_access || OA_STATUSES.contains(&oa_status.trim().to_lowercase().as_str())
}

#[derive(Debug, Clone, PartialEq)]
pub struct AssessedFullText {
    pub has_full_text: bool,
    pub has_full_text_link: bool,
    pub source: String,
    pub label: String,
}

pub fn assess_full_text(meta: &PaperMeta) -> AssessedFullText {
    let oa_status = meta.oa_status.trim().to_lowercase();
    if !meta.pmcid.trim().is_empty()
        && (meta.is_open_access || OA_STATUSES.contains(&oa_status.as_str()))
    {
        return AssessedFullText {
            has_full_text: true,
            has_full_text_link: false,
            source: "pmc_xml".to_string(),
            label: "Toàn văn PMC".to_string(),
        };
    }
    let pdf_url = meta.pdf_url.trim();
    if !pdf_url.is_empty() && (pdf_url.to_lowercase().contains(".pdf") || meta.is_open_access) {
        return AssessedFullText {
            has_full_text: true,
            has_full_text_link: false,
            source: "pdf".to_string(),
            label: "Có PDF".to_string(),
        };
    }
    if !meta.full_text_url.trim().is_empty() {
        return AssessedFullText {
            has_full_text: false,
            has_full_text_link: true,
            source: "landing".to_string(),
            label: "Có link toàn văn".to_string(),
        };
    }
    AssessedFullText {
        has_full_text: false,
        has_full_text_link: false,
        source: "abstract".to_string(),
        label: "Chỉ abstract".to_string(),
    }
}

pub fn is_eligible(meta: &PaperMeta) -> bool {
    is_verified_open_access(meta.is_open_access, &meta.oa_status)
        && assess_full_text(meta).has_full_text
}

pub fn drop_reason(meta: &PaperMeta) -> &'static str {
    if !is_verified_open_access(meta.is_open_access, &meta.oa_status) {
        return "notOa";
    }
    if !assess_full_text(meta).has_full_text {
        return "noFullText";
    }
    ""
}

/// Loi thong nhat khi khong co toan van: kem details de UI goi y nguon hop phap.
pub fn fulltext_required_error(
    title: &str,
    doi: &str,
    url: &str,
    oa_status: &str,
    fallback_url: &str,
) -> AppError {
    let doi = doi.trim();
    let publisher_url = if !url.trim().is_empty() {
        url.trim().to_string()
    } else if !doi.is_empty() {
        format!("https://doi.org/{doi}")
    } else {
        fallback_url.trim().to_string()
    };
    AppError::coded_with_details(
        StatusCode::UNPROCESSABLE_ENTITY,
        "FULLTEXT_REQUIRED",
        "Bài này không có toàn văn open access đọc được. Hệ thống không tóm tắt từ abstract. Hãy mở PDF/link OA hoặc tải PDF bạn có quyền truy cập.",
        json!({
            "doi": doi,
            "title": title,
            "publisherUrl": publisher_url,
            "oaStatus": oa_status,
        }),
    )
}

pub fn evidence_level_from_types(types: &[String]) -> i64 {
    level_from_text(&types.join(" "))
}

pub fn evidence_level_from_title(title: &str) -> i64 {
    level_from_text(title)
}

fn level_from_text(raw: &str) -> i64 {
    let text = raw.to_lowercase();
    if text.contains("meta-analysis")
        || text.contains("meta analysis")
        || text.contains("meta regressions")
        || text.contains("meta-regression")
        || text.contains("metaanalysis")
        || text.contains("systematic review")
    {
        return 1;
    }
    if text.contains("randomized controlled trial")
        || text.contains("randomised controlled trial")
        || text.contains("randomized trial")
        || text.contains("randomised trial")
        || text.contains("placebo-controlled")
        || text.contains("placebo controlled")
        || text.contains("double-blind")
        || text.contains("double blind")
        || text
            .split(|c: char| !c.is_ascii_alphanumeric())
            .any(|w| w == "rct")
    {
        return 2;
    }
    if text.contains("cohort")
        || text.contains("case-control")
        || text.contains("case control")
        || text.contains("cross-sectional")
        || text.contains("cross sectional")
        || text.contains("observational")
    {
        return 3;
    }
    if text.contains("case report")
        || text.contains("case series")
        || text.contains("clinical trial")
        || text.contains("non-randomized")
        || text.contains("non-randomised")
        || text.contains("nonrandomized")
    {
        return 4;
    }
    5
}

pub fn best_evidence_level(types: &[String], title: &str, stored: i64) -> i64 {
    let stored = if stored == 0 { 5 } else { stored };
    stored
        .min(evidence_level_from_types(types))
        .min(evidence_level_from_title(title))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(
        is_open_access: bool,
        oa_status: &str,
        pdf_url: &str,
        pmcid: &str,
        full_text_url: &str,
    ) -> PaperMeta {
        PaperMeta {
            is_open_access,
            oa_status: oa_status.to_string(),
            pdf_url: pdf_url.to_string(),
            pmcid: pmcid.to_string(),
            full_text_url: full_text_url.to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn verified_oa_rules() {
        assert!(is_verified_open_access(true, ""));
        assert!(is_verified_open_access(false, "gold"));
        assert!(!is_verified_open_access(false, ""));
        assert!(!is_verified_open_access(false, "closed"));
    }

    #[test]
    fn eligibility_and_drop_reason() {
        assert!(is_eligible(&meta(
            true,
            "",
            "https://repo.example/paper.pdf",
            "",
            ""
        )));
        assert!(is_eligible(&meta(true, "green", "", "PMC123", "")));
        assert!(!is_eligible(&meta(
            false,
            "",
            "https://repo.example/paper.pdf",
            "",
            ""
        )));
        assert!(!is_eligible(&meta(
            true,
            "",
            "",
            "",
            "https://publisher.example/article"
        )));
        assert_eq!(drop_reason(&meta(false, "", "", "", "")), "notOa");
        assert_eq!(
            drop_reason(&meta(true, "", "", "", "https://publisher.example/article")),
            "noFullText"
        );
        assert_eq!(
            drop_reason(&meta(true, "", "https://repo.example/paper.pdf", "", "")),
            ""
        );
    }

    #[test]
    fn evidence_levels() {
        assert_eq!(evidence_level_from_types(&["Meta-Analysis".to_string()]), 1);
        assert_eq!(
            evidence_level_from_types(&["Randomized Controlled Trial".to_string()]),
            2
        );
        assert_eq!(evidence_level_from_title("A cohort study of lifters"), 3);
        assert_eq!(evidence_level_from_title("Something else entirely"), 5);
    }
}
