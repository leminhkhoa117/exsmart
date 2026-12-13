//! Dinh dang bang chung tham khao cho prompt AI (port formatEvidence cu).

pub fn format_evidence(ids: &[String]) -> String {
    let Ok(bundle) = crate::learning::data::bundle() else {
        return String::new();
    };
    let mut parts: Vec<String> = Vec::new();
    for id in ids {
        if let Some(item) = bundle.evidence.iter().find(|e| &e.id == id) {
            let c = &item.citation;
            let mut source = format!(
                "[{}] ({}, mức bằng chứng: {}) {}\nKhoảng thực hành: {}\nNguồn: {}. {}. {} {}. DOI: {}.",
                item.id,
                item.topic,
                item.strength,
                item.claim,
                item.practical_range,
                c.authors,
                c.title,
                c.journal,
                c.year,
                c.doi.clone().unwrap_or_default(),
            );
            if let Some(pmid) = &c.pmid {
                if !pmid.is_empty() {
                    source.push_str(&format!("; PMID: {pmid}."));
                }
            }
            parts.push(source);
        }
    }
    parts.join("\n\n")
}

/// Danh sach bang chung dang gia tri JSON (id/title/authors/journal/year/doi/pmid) nhu evidenceReferences cu.
pub fn evidence_refs_value(ids: &[String]) -> serde_json::Value {
    let Ok(bundle) = crate::learning::data::bundle() else {
        return serde_json::json!([]);
    };
    let refs = crate::learning::data::evidence_references(bundle, ids);
    serde_json::Value::Array(
        refs.iter()
            .map(|e| {
                serde_json::json!({
                    "id": e.id,
                    "title": e.title,
                    "authors": e.authors,
                    "journal": e.journal,
                    "year": e.year,
                    "doi": e.doi,
                    "pmid": e.pmid,
                })
            })
            .collect(),
    )
}
