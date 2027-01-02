//! Xuat ban tom tat: Markdown, trich dan, PDF tieng Viet (port utils/markdown + services/pdf/summaryPdf cu).

use crate::ai::jsonx;

use super::doc::{PaperDoc, SummaryDoc};

mod disclosures;

pub fn strip_diacritics(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        let mapped = match ch {
            'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ắ' | 'ằ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ấ' | 'ầ'
            | 'ẩ' | 'ẫ' | 'ậ' => 'a',
            'À' | 'Á' | 'Ả' | 'Ã' | 'Ạ' | 'Ă' | 'Ắ' | 'Ằ' | 'Ẳ' | 'Ẵ' | 'Ặ' | 'Â' | 'Ấ' | 'Ầ'
            | 'Ẩ' | 'Ẫ' | 'Ậ' => 'A',
            'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ế' | 'ề' | 'ể' | 'ễ' | 'ệ' => {
                'e'
            }
            'È' | 'É' | 'Ẻ' | 'Ẽ' | 'Ẹ' | 'Ê' | 'Ế' | 'Ề' | 'Ể' | 'Ễ' | 'Ệ' => {
                'E'
            }
            'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' => 'i',
            'Ì' | 'Í' | 'Ỉ' | 'Ĩ' | 'Ị' => 'I',
            'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ố' | 'ồ' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ớ' | 'ờ'
            | 'ở' | 'ỡ' | 'ợ' => 'o',
            'Ò' | 'Ó' | 'Ỏ' | 'Õ' | 'Ọ' | 'Ô' | 'Ố' | 'Ồ' | 'Ổ' | 'Ỗ' | 'Ộ' | 'Ơ' | 'Ớ' | 'Ờ'
            | 'Ở' | 'Ỡ' | 'Ợ' => 'O',
            'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ứ' | 'ừ' | 'ử' | 'ữ' | 'ự' => {
                'u'
            }
            'Ù' | 'Ú' | 'Ủ' | 'Ũ' | 'Ụ' | 'Ư' | 'Ứ' | 'Ừ' | 'Ử' | 'Ữ' | 'Ự' => {
                'U'
            }
            'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
            'Ỳ' | 'Ý' | 'Ỷ' | 'Ỹ' | 'Ỵ' => 'Y',
            'đ' => 'd',
            'Đ' => 'D',
            '\u{300}'..='\u{36f}' => {
                continue;
            }
            other => other,
        };
        out.push(mapped);
    }
    out
}

pub fn slugify(title: &str, fallback: &str) -> String {
    let stripped = strip_diacritics(title);
    let mut out = String::new();
    let mut last_dash = true;
    for ch in stripped.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_matches('-');
    let slug: String = trimmed
        .chars()
        .take(60)
        .collect::<String>()
        .trim_end_matches('-')
        .to_string();
    if slug.is_empty() {
        fallback.to_string()
    } else {
        slug
    }
}

fn push_line(lines: &mut Vec<String>, value: &str) {
    if !value.is_empty() {
        lines.push(value.to_string());
    }
}

fn bullets(lines: &mut Vec<String>, items: &[String]) {
    for item in items {
        if !item.trim().is_empty() {
            lines.push(format!("- {item}"));
        }
    }
}

/// Chuyen noi dung tom tat JSON thanh Markdown de tai ve.
pub fn summary_to_markdown(summary: &SummaryDoc, paper: Option<&PaperDoc>) -> String {
    let c = &summary.content;
    let meta = c
        .get("metadata")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    let title = {
        let t = jsonx::get_str(&meta, "title");
        if t.trim().is_empty() {
            paper
                .map(|p| p.title.as_str())
                .unwrap_or("Bản tóm tắt bài nghiên cứu")
        } else {
            t
        }
    };
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!("# {title}"));
    lines.push(String::new());
    let authors = {
        let from_meta = jsonx::str_array(meta.get("authors"));
        if !from_meta.is_empty() {
            from_meta.join(", ")
        } else {
            paper.map(|p| p.authors.join(", ")).unwrap_or_default()
        }
    };
    push_line(
        &mut lines,
        &format!(
            "**Tác giả:** {}",
            if authors.is_empty() {
                "Không nêu".to_string()
            } else {
                authors
            }
        ),
    );
    let journal = {
        let j = jsonx::get_str(&meta, "journal");
        if j.trim().is_empty() {
            paper.map(|p| p.journal.clone()).unwrap_or_default()
        } else {
            j.to_string()
        }
    };
    let year = {
        let y = jsonx::get_i64(&meta, "year");
        if y == 0 {
            paper.and_then(|p| p.year).unwrap_or(0)
        } else {
            y
        }
    };
    let volume = {
        let v = jsonx::get_str(&meta, "volume");
        if v.trim().is_empty() {
            paper.map(|p| p.volume.clone()).unwrap_or_default()
        } else {
            v.to_string()
        }
    };
    let issue = {
        let v = jsonx::get_str(&meta, "issue");
        if v.trim().is_empty() {
            paper.map(|p| p.issue.clone()).unwrap_or_default()
        } else {
            v.to_string()
        }
    };
    let pages = {
        let v = jsonx::get_str(&meta, "pages");
        if v.trim().is_empty() {
            paper.map(|p| p.pages.clone()).unwrap_or_default()
        } else {
            v.to_string()
        }
    };
    let doi = {
        let d = jsonx::get_str(&meta, "doi");
        if d.trim().is_empty() {
            paper.map(|p| p.doi.clone()).unwrap_or_default()
        } else {
            d.to_string()
        }
    };
    lines.push(format!(
        "**Tạp chí:** {} · **Năm:** {} · **Tập(số):** {}{} · **Trang:** {} · **DOI:** {}",
        if journal.is_empty() {
            "Không nêu"
        } else {
            &journal
        },
        year,
        if volume.is_empty() {
            "Không nêu"
        } else {
            &volume
        },
        if issue.is_empty() {
            String::new()
        } else {
            format!("({issue})")
        },
        if pages.is_empty() {
            "Không nêu"
        } else {
            &pages
        },
        if doi.is_empty() {
            "DOI không nêu".to_string()
        } else {
            super::metadata::format_doi_for_display(&doi)
        },
    ));
    if let Some(p) = paper {
        if !p.url.trim().is_empty() {
            lines.push(format!("**Link:** {}", p.url));
        }
    }
    lines.push(String::new());

    let mut evidence = Vec::new();
    if let Some(axes) = c.get("evidenceAxes").and_then(|v| v.as_object()) {
        let labels: [(&str, &str); 3] = [
            ("design", "Thiết kế"),
            ("certainty", "Độ chắc chắn"),
            ("relevance", "Liên quan tới PT"),
        ];
        let mut axis_lines: Vec<String> = Vec::new();
        for (key, label) in labels {
            if let Some(axis) = axes.get(key) {
                let reason = jsonx::get_str(axis, "reason");
                if !reason.trim().is_empty() {
                    axis_lines.push(format!(
                        "- **{label} — {}:** {reason}",
                        jsonx::get_str(axis, "rating")
                    ));
                }
            }
        }
        if !axis_lines.is_empty() {
            evidence.push("## Ba trục bằng chứng".to_string());
            evidence.extend(axis_lines);
            evidence.push(String::new());
        }
    }

    let quick_lines = jsonx::str_array(c.pointer("/quickRead/lines"));
    if !quick_lines.is_empty() {
        lines.push("## 30 giây".to_string());
        bullets(&mut lines, &quick_lines);
        let ready_pt = c
            .get("quickRead")
            .and_then(|v| v.get("readyForPt"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if !ready_pt.trim().is_empty() {
            push_line(
                &mut lines,
                &format!("**Dùng được cho PT chưa?** {ready_pt}"),
            );
        }
        lines.push(String::new());
    }
    let overview = jsonx::get_str(c, "tldr");
    if !overview.trim().is_empty() {
        lines.push("## Giải thích cho học viên".to_string());
        for paragraph in overview.lines() {
            lines.push(paragraph.to_owned());
        }
        lines.push(String::new());
    }
    lines.extend(evidence);

    let conclusion_summary = c
        .pointer("/conclusion/summary")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let conclusion_points = jsonx::str_array(c.pointer("/conclusion/points"));
    if !conclusion_summary.trim().is_empty() || !conclusion_points.is_empty() {
        lines.push("## Kết luận dễ hiểu".to_string());
        push_line(&mut lines, conclusion_summary);
        bullets(&mut lines, &conclusion_points);
        lines.push(String::new());
    }

    if !jsonx::get_str(c, "whyStudy").trim().is_empty() {
        lines.push("## Vì sao làm nghiên cứu".to_string());
        push_line(&mut lines, jsonx::get_str(c, "whyStudy"));
        lines.push(String::new());
    }

    lines.push("## Họ đã làm gì".to_string());
    if !jsonx::get_str(c, "studyType").trim().is_empty() {
        lines.push(format!(
            "- **Loại nghiên cứu:** {}",
            jsonx::get_str(c, "studyType")
        ));
    }
    if let Some(participants) = c.get("participants") {
        let n = jsonx::get_i64(participants, "n");
        let desc = jsonx::get_str(participants, "description");
        let count = if n > 0 {
            format!("n = {n}. ")
        } else if desc.starts_with("Chưa rõ tổng số người") {
            String::new()
        } else {
            "Chưa rõ tổng số người. ".into()
        };
        lines.push(format!("- **Người tham gia:** {count}{desc}"));
    }
    for (label, key) in [
        ("Thiết kế", "design"),
        ("Can thiệp", "intervention"),
        ("Chỉ số đo", "outcomes"),
        ("Nơi đo", "measurementNote"),
    ] {
        let v = jsonx::get_str(c, key);
        if !v.trim().is_empty() {
            lines.push(format!("- **{label}:** {v}"));
        }
    }
    lines.push(String::new());

    if let Some(mech) = c.get("mechanism") {
        let mech_summary = jsonx::get_str(mech, "summary");
        let steps = jsonx::str_array(mech.get("steps"));
        if !mech_summary.trim().is_empty() || !steps.is_empty() {
            lines.push("## Cơ chế can thiệp".to_string());
            push_line(&mut lines, mech_summary);
            for (i, step) in steps.iter().enumerate() {
                lines.push(format!("{}. {}", i + 1, step));
            }
            let why = jsonx::get_str(mech, "whyWeightStaysStill");
            if !why.trim().is_empty() {
                push_line(
                    &mut lines,
                    &format!("**Vì sao tạ đứng yên lúc đầu:** {why}"),
                );
            }
            let analogy = jsonx::get_str(mech, "analogy");
            if !analogy.trim().is_empty() {
                push_line(&mut lines, &format!("**So sánh đời thường:** {analogy}"));
            }
            lines.push(String::new());
        }
    }

    if let Some(results) = c.get("mainResults").and_then(|v| v.as_array()) {
        if !results.is_empty() {
            lines.push("## Kết quả".to_string());
            let overview = jsonx::get_str(c, "resultsOverview");
            if !overview.trim().is_empty() {
                lines.push(format!("> **Đọc nhanh:** {overview}"));
                lines.push(String::new());
            }
            for (index, item) in results.iter().enumerate() {
                lines.push(format!(
                    "### {}. {}",
                    index + 1,
                    jsonx::get_str(item, "finding")
                ));
                lines.push(format!(
                    "- **Số liệu gốc:** {}",
                    jsonx::get_str(item, "numbers")
                ));
                lines.push(format!(
                    "- **Nghĩa là gì trong phòng tập:** {}",
                    jsonx::get_str(item, "plainMeaning")
                ));
                if let Some(certainty) = item.get("certainty") {
                    let rating = jsonx::get_str(certainty, "rating");
                    let reason = jsonx::get_str(certainty, "reason");
                    if !rating.trim().is_empty() || !reason.trim().is_empty() {
                        lines.push(format!("- **Mức chắc chắn:** {rating} — {reason}"));
                    }
                }
                lines.push(String::new());
            }
        }
    }

    let authors_conclusion = jsonx::get_str(c, "authorsConclusion");
    let authors_view_conclusion = c
        .pointer("/authorsView/conclusion")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if !authors_view_conclusion.trim().is_empty() || !authors_conclusion.trim().is_empty() {
        lines.push("## Tác giả diễn giải".to_string());
        push_line(
            &mut lines,
            if !authors_view_conclusion.trim().is_empty() {
                authors_view_conclusion
            } else {
                authors_conclusion
            },
        );
        let interpretations = jsonx::str_array(c.pointer("/authorsView/interpretations"));
        if !interpretations.is_empty() {
            lines.push("**Cách tác giả giải thích:**".to_string());
            bullets(&mut lines, &interpretations);
        }
        let applications = jsonx::str_array(c.pointer("/authorsView/applications"));
        if !applications.is_empty() {
            lines.push("**Ứng dụng tác giả nêu:**".to_string());
            bullets(&mut lines, &applications);
        }
        lines.push(String::new());
    }

    let lim_authors = jsonx::str_array(c.pointer("/limitationsStructured/authors"));
    let lim_ai = jsonx::str_array(c.pointer("/limitationsStructured/ai"));
    if !lim_authors.is_empty() || !lim_ai.is_empty() {
        lines.push("## Hạn chế".to_string());
        if !lim_authors.is_empty() {
            lines.push("**Tác giả nêu:**".to_string());
            bullets(&mut lines, &lim_authors);
        }
        if !lim_ai.is_empty() {
            lines.push("**AI nhận thấy:**".to_string());
            bullets(&mut lines, &lim_ai);
        }
        lines.push(String::new());
    } else {
        let limitations = jsonx::str_array(c.get("limitations"));
        if !limitations.is_empty() {
            lines.push("## Hạn chế".to_string());
            bullets(&mut lines, &limitations);
            lines.push(String::new());
        }
    }

    if let Some(application) = c.get("application") {
        lines.push("## Áp dụng cho PT".to_string());
        for (key, label) in [
            ("supported", "Có cơ sở"),
            ("hypothesis", "Chỉ là giả thuyết"),
            ("notYet", "Chưa nên áp dụng"),
            ("unanswered", "Bài không trả lời"),
        ] {
            lines.push(format!("### {label}"));
            let items = jsonx::str_array(application.get(key));
            if items.is_empty() {
                lines.push("- Không có ý nào.".to_string());
            } else {
                bullets(&mut lines, &items);
            }
        }
        let not_applicable = jsonx::get_str(application, "notApplicableTo");
        let who_not = jsonx::get_str(c, "whoItDoesNotApplyTo");
        let chosen = if !not_applicable.trim().is_empty() {
            not_applicable
        } else {
            who_not
        };
        if !chosen.trim().is_empty() && !chosen.eq_ignore_ascii_case("Không nêu trong bài") {
            push_line(&mut lines, &format!("**Không áp dụng cho:** {chosen}"));
        }
        lines.push(String::new());
    } else {
        let takeaways = jsonx::str_array(c.get("practicalTakeaways"));
        if !takeaways.is_empty() {
            lines.push("## Ứng dụng thực tế".to_string());
            bullets(&mut lines, &takeaways);
            lines.push(String::new());
        }
    }

    let takeaways = jsonx::str_array(c.get("practicalTakeaways"));
    if !takeaways.is_empty() {
        lines.push("## Điểm nhớ nhanh".to_string());
        bullets(&mut lines, &takeaways);
        lines.push(String::new());
    }

    disclosures::append(&mut lines, c, &summary.source_text);

    if let Some(self_check) = c.get("selfCheck").and_then(|v| v.as_array()) {
        if !self_check.is_empty() {
            lines.push("## Tự kiểm tra".to_string());
            for item in self_check {
                if let Some(text) = item.as_str() {
                    lines.push(format!("- {text}"));
                } else {
                    let q = jsonx::get_str(item, "question");
                    let a = jsonx::get_str(item, "answer");
                    if !q.trim().is_empty() {
                        lines.push(format!("- **{q}** {a}"));
                    }
                }
            }
            lines.push(String::new());
        }
    }

    if let Some(glossary) = c.get("glossary").and_then(|v| v.as_array()) {
        if !glossary.is_empty() {
            lines.push("## Thuật ngữ".to_string());
            for item in glossary {
                let en = jsonx::get_str(item, "en");
                let vi = jsonx::get_str(item, "vi");
                let explanation = jsonx::get_str(item, "explanation");
                if !en.trim().is_empty() {
                    lines.push(format!("- **{en}** ({vi}): {explanation}"));
                }
            }
            lines.push(String::new());
        }
    }

    if let Some(facts) = &summary.facts {
        if let Some(results) = facts.get("results").and_then(|v| v.as_array()) {
            if !results.is_empty() {
                lines.push("## Phụ lục dữ kiện trích xuất".to_string());
                for item in results {
                    let note = jsonx::get_str(item, "note");
                    let page = jsonx::get_i64(item, "page");
                    let quote = jsonx::get_str(item, "quote");
                    let headline = if note.trim().is_empty() {
                        jsonx::get_str(item, "outcome")
                    } else {
                        note
                    };
                    if !headline.trim().is_empty() {
                        lines.push(format!(
                            "- (trang {}) {} {}",
                            page,
                            headline,
                            if quote.trim().is_empty() {
                                String::new()
                            } else {
                                format!("— “{quote}”")
                            }
                        ));
                    }
                }
                lines.push(String::new());
            }
        }
    }
    lines.join(
        "
",
    )
}

pub use super::citations::format_citation;
pub use super::pdf_render::{
    markdown_to_pdf_lines, pdf_bytes_from_lines, summary_pdf_bytes, PdfLine,
};
