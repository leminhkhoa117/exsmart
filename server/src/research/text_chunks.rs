//! Chia van ban thanh cac doan <= gioi han (tach tu http.rs).

use super::http::normalize_text;

pub fn split_into_chunks(text: &str, max_chars: usize) -> Vec<String> {
    let value = normalize_text(text);
    if value.is_empty() {
        return Vec::new();
    }
    if value.chars().count() <= max_chars {
        return vec![value];
    }
    let mut chunks: Vec<String> = Vec::new();
    let mut current = String::new();
    for paragraph in value.split("\n\n") {
        let mut rest = paragraph.to_string();
        while !rest.is_empty() {
            let room = max_chars
                .saturating_sub(current.chars().count() + if current.is_empty() { 0 } else { 2 });
            if rest.chars().count() <= room {
                if !current.is_empty() {
                    current.push_str("\n\n");
                }
                current.push_str(&rest);
                rest = String::new();
            } else if current.is_empty() {
                let cut: String = rest.chars().take(max_chars).collect();
                let cut_len = cut.len();
                chunks.push(cut);
                rest = rest[cut_len..].to_string();
            } else {
                chunks.push(current.clone());
                current = String::new();
            }
        }
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}
