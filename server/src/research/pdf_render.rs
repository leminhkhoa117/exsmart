//! Render PDF tieng Viet tu cac dong da phan loai (tach tu export.rs).

use printpdf::{Mm, PdfDocument};

use crate::error::AppError;

use super::doc::{PaperDoc, SummaryDoc};
use super::export::summary_to_markdown;

#[derive(Debug, Clone)]
pub enum PdfLine {
    Title(String),
    Heading(String),
    Body(String),
    Bullet(String),
    Blank,
}

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    if max_chars == 0 {
        return vec![text.to_string()];
    }
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let mut word = word.to_string();
        while word.chars().count() > max_chars {
            let cut: String = word.chars().take(max_chars).collect();
            let cut_len = cut.len();
            lines.push(cut);
            word = word[cut_len..].to_string();
        }
        if current.is_empty() {
            current = word;
        } else if current.chars().count() + 1 + word.chars().count() <= max_chars {
            current.push(' ');
            current.push_str(&word);
        } else {
            lines.push(current);
            current = word;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

const FONT_REGULAR: &[u8] = include_bytes!("../../assets/fonts/NotoSans-Regular.ttf");
const FONT_BOLD: &[u8] = include_bytes!("../../assets/fonts/NotoSans-Bold.ttf");

/// Render cac dong da phan loai thanh PDF A4 tieng Viet.
pub fn pdf_bytes_from_lines(lines: &[PdfLine]) -> Result<Vec<u8>, AppError> {
    let (doc, first_page, first_layer) =
        PdfDocument::new("PT Brain", Mm(210.0), Mm(297.0), "Layer 1");
    let font = doc
        .add_external_font(std::io::Cursor::new(FONT_REGULAR))
        .map_err(|e| {
            tracing::error!(error = %e, "Khong nap duoc font PDF");
            AppError::internal()
        })?;
    let font_bold = doc
        .add_external_font(std::io::Cursor::new(FONT_BOLD))
        .map_err(|e| {
            tracing::error!(error = %e, "Khong nap duoc font PDF dam");
            AppError::internal()
        })?;
    let mut page = first_page;
    let mut layer_index = first_layer;
    let mut y: f32 = 278.0;
    let draw = |doc: &printpdf::PdfDocumentReference,
                page: &mut printpdf::PdfPageIndex,
                layer_index: &mut printpdf::PdfLayerIndex,
                y: &mut f32,
                text: &str,
                size: f32,
                bold: bool|
     -> Result<(), AppError> {
        if *y < 16.0 {
            let (new_page, new_layer) = doc.add_page(Mm(210.0), Mm(297.0), "Layer 1");
            *page = new_page;
            *layer_index = new_layer;
            *y = 282.0;
        }
        let layer = doc.get_page(*page).get_layer(*layer_index);
        layer.use_text(
            text,
            size,
            Mm(15.0),
            Mm(*y),
            if bold { &font_bold } else { &font },
        );
        *y -= size * 0.45 + 1.6;
        Ok(())
    };
    for line in lines {
        match line {
            PdfLine::Blank => {
                y -= 4.0;
            }
            PdfLine::Title(text) => {
                y -= 2.0;
                for wrapped in wrap_text(text, 52) {
                    draw(
                        &doc,
                        &mut page,
                        &mut layer_index,
                        &mut y,
                        &wrapped,
                        17.0,
                        true,
                    )?;
                }
                y -= 2.0;
            }
            PdfLine::Heading(text) => {
                if y < 40.0 {
                    y = 16.0;
                } else {
                    y -= 6.0;
                }
                for wrapped in wrap_text(text, 74) {
                    draw(
                        &doc,
                        &mut page,
                        &mut layer_index,
                        &mut y,
                        &wrapped,
                        12.0,
                        true,
                    )?;
                }
                y -= 1.0;
            }
            PdfLine::Body(text) => {
                for wrapped in wrap_text(text, 94) {
                    draw(
                        &doc,
                        &mut page,
                        &mut layer_index,
                        &mut y,
                        &wrapped,
                        10.0,
                        false,
                    )?;
                }
            }
            PdfLine::Bullet(text) => {
                let prefixed = format!("•  {text}");
                for wrapped in wrap_text(&prefixed, 94) {
                    draw(
                        &doc,
                        &mut page,
                        &mut layer_index,
                        &mut y,
                        &wrapped,
                        10.0,
                        false,
                    )?;
                }
            }
        }
    }
    doc.save_to_bytes().map_err(|e| {
        tracing::error!(error = %e, "Khong tao duoc PDF");
        AppError::internal()
    })
}

pub fn markdown_to_pdf_lines(markdown: &str) -> Vec<PdfLine> {
    let mut out: Vec<PdfLine> = Vec::new();
    for raw in markdown.lines() {
        let line = raw.trim_end();
        if let Some(rest) = line.strip_prefix("# ") {
            out.push(PdfLine::Title(rest.trim().to_string()));
        } else if let Some(rest) = line.strip_prefix("## ") {
            out.push(PdfLine::Heading(rest.trim().to_string()));
        } else if let Some(rest) = line.strip_prefix("### ") {
            out.push(PdfLine::Heading(rest.trim().to_string()));
        } else if let Some(rest) = line.strip_prefix("- ") {
            out.push(PdfLine::Bullet(rest.trim().to_string()));
        } else if let Some(rest) = line.strip_prefix("> ") {
            out.push(PdfLine::Body(rest.trim().to_string()));
        } else if line.trim().is_empty() {
            out.push(PdfLine::Blank);
        } else {
            out.push(PdfLine::Body(line.trim().to_string()));
        }
    }
    out
}

pub fn summary_pdf_bytes(
    summary: &SummaryDoc,
    paper: Option<&PaperDoc>,
) -> Result<Vec<u8>, AppError> {
    let markdown = summary_to_markdown(summary, paper);
    let mut lines: Vec<PdfLine> = vec![
        PdfLine::Body("PT BRAIN · RESEARCH READER".to_string()),
        PdfLine::Blank,
    ];
    lines.extend(markdown_to_pdf_lines(&markdown));
    pdf_bytes_from_lines(&lines)
}
