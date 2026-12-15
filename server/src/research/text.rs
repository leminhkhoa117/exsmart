//! Tiện ích tìm kiếm văn bản ASCII trên chuỗi gốc (không dùng to_lowercase toàn chuỗi).

/// Tìm needle ASCII (không phân biệt hoa thường) trong haystack theo bytes.
///
/// Chỉ dùng cho các mẫu thuần ASCII (`<tag`, `</tag>`, `10.`): các byte này
/// không bao giờ xuất hiện bên trong ký tự UTF-8 nhiều byte nên chỉ số trả về
/// luôn là ranh giới ký tự. Tuyệt đối không dùng bản `to_lowercase()` của toàn
/// bộ chuỗi để tìm rồi áp chỉ số sang chuỗi gốc — lowercase có thể đổi độ dài
/// byte (vd 'İ' -> 'i̇') khiến việc cắt chuỗi lệch/panic.
pub(super) fn find_ascii_ci(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() || from > haystack.len() || haystack.len() - from < needle.len() {
        return None;
    }
    (from..=haystack.len() - needle.len())
        .find(|&i| haystack[i..i + needle.len()].eq_ignore_ascii_case(needle))
}

/// Toàn văn không dùng được làm nguồn tóm tắt: PDF thô bị decode lossy thành
/// chuỗi (bắt đầu bằng %PDF-) hoặc rác nhị phân với tỉ lệ ký tự thay thế
/// U+FFFD cao. Dùng để chặn các nhánh resolve và khi tái sử dụng source_text
/// đã lưu từ các lần chạy trước.
pub(super) fn looks_like_binary_garbage(text: &str) -> bool {
    if text.trim_start().starts_with("%PDF-") {
        return true;
    }
    let sample: Vec<char> = text.chars().take(4000).collect();
    if sample.is_empty() {
        return true;
    }
    let bad = sample.iter().filter(|c| **c == '\u{FFFD}').count();
    bad as f64 / sample.len() as f64 > 0.02
}

pub(super) fn tag_name(tag: &str) -> String {
    tag.trim_start_matches('/')
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == ':')
        .collect::<String>()
        .to_lowercase()
}
