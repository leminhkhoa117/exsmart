//! Dinh dang trich dan BibTeX/RIS/APA (tach tu export.rs).

use super::doc::PaperDoc;

pub fn format_citation(paper: &PaperDoc, style: &str) -> String {
    let authors = paper.authors.join(", ");
    let year = paper.year.map(|y| y.to_string()).unwrap_or_default();
    let doi_display = super::metadata::format_doi_for_display(&paper.doi);
    match style {
        "ris" => {
            let mut out = String::from(
                "TY  - JOUR
",
            );
            if !paper.title.is_empty() {
                out.push_str(&format!(
                    "TI  - {}
",
                    paper.title
                ));
            }
            for author in &paper.authors {
                out.push_str(&format!(
                    "AU  - {author}
"
                ));
            }
            if !year.is_empty() {
                out.push_str(&format!(
                    "PY  - {year}
"
                ));
            }
            if !paper.journal.is_empty() {
                out.push_str(&format!(
                    "JO  - {}
",
                    paper.journal
                ));
            }
            if !paper.volume.is_empty() {
                out.push_str(&format!(
                    "VL  - {}
",
                    paper.volume
                ));
            }
            if !paper.issue.is_empty() {
                out.push_str(&format!(
                    "IS  - {}
",
                    paper.issue
                ));
            }
            if !paper.pages.is_empty() {
                out.push_str(&format!(
                    "SP  - {}
",
                    paper.pages
                ));
            }
            if !paper.doi.trim().is_empty() {
                out.push_str(&format!(
                    "DO  - {}
",
                    paper.doi
                ));
            }
            if !paper.url.trim().is_empty() {
                out.push_str(&format!(
                    "UR  - {}
",
                    paper.url
                ));
            }
            out.push_str(
                "ER  -
",
            );
            out
        }
        "apa" => {
            let mut parts: Vec<String> = Vec::new();
            if !authors.is_empty() {
                parts.push(authors);
            }
            if !year.is_empty() {
                parts.push(format!("({year})"));
            }
            if !paper.title.is_empty() {
                parts.push(format!("{}.", paper.title.trim_end_matches('.')));
            }
            let mut journal_part = paper.journal.clone();
            if !paper.volume.is_empty() {
                journal_part.push_str(&format!("{}, {}", paper.volume, paper.issue));
            }
            if !paper.pages.is_empty() {
                journal_part.push_str(&format!("{} pages.", paper.pages));
            }
            if !journal_part.trim().is_empty() {
                parts.push(journal_part.trim().to_string());
            }
            if !doi_display.trim().is_empty() {
                parts.push(format!(
                    "https://doi.org/{}",
                    doi_display.trim_end_matches('.')
                ));
            }
            parts.join(" ")
        }
        _ => {
            let key_year = if year.is_empty() {
                "nd".to_string()
            } else {
                year.clone()
            };
            let first_author = paper
                .authors
                .first()
                .map(|a| {
                    a.split_whitespace()
                        .last()
                        .unwrap_or("paper")
                        .to_lowercase()
                        .chars()
                        .filter(|c| c.is_ascii_alphanumeric())
                        .collect::<String>()
                })
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "paper".to_string());
            let mut out = format!(
                "@article{{{first_author}{key_year},
"
            );
            if !paper.title.is_empty() {
                out.push_str(&format!(
                    "  title = {{{}}},
",
                    paper.title
                ));
            }
            if !authors.is_empty() {
                out.push_str(&format!(
                    "  author = {{{authors}}},
"
                ));
            }
            if !paper.journal.is_empty() {
                out.push_str(&format!(
                    "  journal = {{{}}},
",
                    paper.journal
                ));
            }
            if !year.is_empty() {
                out.push_str(&format!(
                    "  year = {{{year}}},
"
                ));
            }
            if !paper.volume.is_empty() {
                out.push_str(&format!(
                    "  volume = {{{}}},
",
                    paper.volume
                ));
            }
            if !paper.issue.is_empty() {
                out.push_str(&format!(
                    "  number = {{{}}},
",
                    paper.issue
                ));
            }
            if !paper.pages.is_empty() {
                out.push_str(&format!(
                    "  pages = {{{}}},
",
                    paper.pages.replace('-', "--")
                ));
            }
            if !paper.doi.trim().is_empty() {
                out.push_str(&format!(
                    "  doi = {{{}}},
",
                    paper.doi
                ));
            }
            if !paper.url.trim().is_empty() {
                out.push_str(&format!(
                    "  url = {{{}}},
",
                    paper.url
                ));
            }
            out.push('}');
            out
        }
    }
}
