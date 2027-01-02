use std::collections::HashSet;

use super::data::{Bundle, CURRICULUM_MODULES};

fn trimmed_len(s: &str) -> usize {
    s.trim().chars().count()
}

fn slug_valid(slug: &str) -> bool {
    let parts: Vec<&str> = slug.split('-').collect();
    parts.len() == 3
        && !parts[0].is_empty()
        && parts[0].chars().all(|c| c.is_ascii_lowercase())
        && !parts[1].is_empty()
        && parts[1].chars().all(|c| c.is_ascii_digit())
        && !parts[2].is_empty()
        && parts[2].chars().all(|c| c.is_ascii_digit())
}

fn image_file_valid(file: &str) -> bool {
    let Some((name, ext)) = file.rsplit_once('.') else {
        return false;
    };
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        && ["png", "jpg", "jpeg", "svg", "webp"].contains(&ext.to_lowercase().as_str())
}

fn url_like(s: &str) -> bool {
    (s.starts_with("http://") || s.starts_with("https://")) && s.len() <= 500
}

pub(crate) fn validate_bundle(bundle: &Bundle) -> Result<(), String> {
    let module_keys: Vec<&str> = CURRICULUM_MODULES.iter().map(|m| m.key).collect();
    let mut seen: HashSet<&str> = HashSet::new();
    for lesson in &bundle.lessons {
        let slug = &lesson.slug;
        if !slug_valid(slug) {
            return Err(format!("{slug}: slug không theo dạng module-chương-bài"));
        }
        if !seen.insert(slug.as_str()) {
            return Err(format!("Giáo trình có 2 bài trùng slug: {slug}"));
        }
        if !module_keys.contains(&lesson.module_.as_str()) {
            return Err(format!("{slug}: module không hợp lệ: {}", lesson.module_));
        }
        if !(1..=20).contains(&lesson.chapter) {
            return Err(format!("{slug}: chapter ngoài 1-20"));
        }
        if trimmed_len(&lesson.chapter_title) < 1 || trimmed_len(&lesson.chapter_title) > 160 {
            return Err(format!("{slug}: chapterTitle không hợp lệ"));
        }
        if !(0.0..=99.0).contains(&lesson.order) {
            return Err(format!("{slug}: order ngoài 0-99"));
        }
        if trimmed_len(&lesson.title) < 1 || trimmed_len(&lesson.title) > 200 {
            return Err(format!("{slug}: title không hợp lệ"));
        }
        if trimmed_len(&lesson.subtitle) < 1 || trimmed_len(&lesson.subtitle) > 300 {
            return Err(format!("{slug}: subtitle không hợp lệ"));
        }
        if !(2..=45).contains(&lesson.minutes) {
            return Err(format!("{slug}: minutes ngoài 2-45"));
        }
        if !(3..=6).contains(&lesson.objectives.len())
            || lesson
                .objectives
                .iter()
                .any(|o| !(4..=300).contains(&trimmed_len(o)))
        {
            return Err(format!("{slug}: objectives không hợp lệ"));
        }
        if !(2..=8).contains(&lesson.sections.len()) {
            return Err(format!("{slug}: sections phải từ 2 đến 8"));
        }
        for (i, section) in lesson.sections.iter().enumerate() {
            if trimmed_len(&section.heading) < 1 || trimmed_len(&section.heading) > 160 {
                return Err(format!("{slug}: section {} heading không hợp lệ", i + 1));
            }
            if trimmed_len(&section.body) < 40 {
                return Err(format!("{slug}: section {} body quá ngắn", i + 1));
            }
            if let Some(image) = &section.image {
                if !image_file_valid(image) {
                    return Err(format!("{slug}: section {} image không hợp lệ", i + 1));
                }
                if !lesson.images.iter().any(|img| &img.file == image) {
                    return Err(format!(
                        "{slug}: section {} dùng ảnh \"{image}\" chưa khai báo trong images[]",
                        i + 1
                    ));
                }
            }
        }
        if !(40..=3000).contains(&trimmed_len(&lesson.apply_box)) {
            return Err(format!("{slug}: applyBox không hợp lệ"));
        }
        if let Some(safety) = &lesson.safety_box {
            if !(20..=3000).contains(&trimmed_len(safety)) {
                return Err(format!("{slug}: safetyBox không hợp lệ"));
            }
        }
        if !(3..=16).contains(&lesson.terms.len())
            || lesson.terms.iter().any(|t| {
                trimmed_len(&t.en) < 1
                    || trimmed_len(&t.en) > 120
                    || trimmed_len(&t.vi) < 1
                    || trimmed_len(&t.vi) > 160
                    || !(5..=800).contains(&trimmed_len(&t.def))
                    || trimmed_len(&t.example) > 400
                    || t.aliases.len() > 8
                    || t.aliases
                        .iter()
                        .any(|a| !(1..=100).contains(&trimmed_len(a)))
            })
        {
            return Err(format!("{slug}: terms không hợp lệ"));
        }
        if lesson.images.len() > 8 {
            return Err(format!("{slug}: images quá nhiều"));
        }
        for img in &lesson.images {
            if !image_file_valid(&img.file)
                || trimmed_len(&img.caption) > 400
                || trimmed_len(&img.source) > 200
                || !url_like(&img.source_url)
                || trimmed_len(&img.license) > 120
            {
                return Err(format!("{slug}: image {} không hợp lệ", img.file));
            }
        }
        if !(4..=8).contains(&lesson.quiz.len()) {
            return Err(format!("{slug}: quiz phải từ 4 đến 8 câu"));
        }
        for q in &lesson.quiz {
            if !(8..=500).contains(&trimmed_len(&q.q))
                || q.choices.len() != 4
                || q.choices
                    .iter()
                    .any(|c| !(1..=300).contains(&trimmed_len(c)))
                || !(0..=3).contains(&q.answer)
                || !(10..=800).contains(&trimmed_len(&q.explain))
            {
                return Err(format!("{slug}: câu hỏi quiz không hợp lệ"));
            }
        }
        if !(1..=8).contains(&lesson.sources.len())
            || lesson.sources.iter().any(|src| {
                trimmed_len(&src.label) < 1
                    || trimmed_len(&src.label) > 200
                    || !url_like(&src.url)
                    || trimmed_len(&src.license) > 120
            })
        {
            return Err(format!("{slug}: sources không hợp lệ"));
        }
        for muscle in &lesson.related.muscles {
            if !bundle.muscle_slugs.contains(muscle) {
                return Err(format!(
                    "{slug}: related.muscles chứa cơ không tồn tại: {muscle}"
                ));
            }
        }
        for cond in &lesson.related.conditions {
            if !bundle.condition_keys.contains(cond) {
                return Err(format!(
                    "{slug}: related.conditions chứa key không tồn tại: {cond}"
                ));
            }
        }
        // Metadata học tập
        let meta = bundle
            .contexts
            .per_lesson
            .get(slug)
            .ok_or_else(|| format!("{slug}: thiếu learning metadata"))?;
        if meta.contexts.is_empty() {
            return Err(format!("{slug}: không có learning context nào"));
        }
        if meta.actions.is_empty() {
            return Err(format!("{slug}: không có apply action nào"));
        }
        for ctx in &meta.contexts {
            if !bundle.contexts.surfaces.contains_key(&ctx.surface) {
                return Err(format!("{slug}: surface không hợp lệ: {}", ctx.surface));
            }
        }
        for action in &meta.actions {
            let atype = action.get("type").and_then(|v| v.as_str()).unwrap_or("");
            if !bundle.contexts.action_types.contains_key(atype) {
                return Err(format!("{slug}: action không hợp lệ: {atype}"));
            }
            if atype == "open_calculator"
                && action
                    .get("key")
                    .and_then(|v| v.as_str())
                    .map(|s| s.is_empty())
                    .unwrap_or(true)
            {
                return Err(format!("{slug}: open_calculator thiếu key"));
            }
        }
    }
    if bundle.lessons.is_empty() {
        return Err("Giáo trình rỗng".to_string());
    }
    Ok(())
}
