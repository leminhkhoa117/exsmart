//! Fallback nhan xet tuan theo quy tac khi AI loi (tach tu ai_plans.rs).

use serde_json::{json, Value};

use crate::ai::jsonx;

use super::plan_adherence::AdherenceStats;

pub(super) fn fallback_review(stats: &AdherenceStats) -> Value {
    let coverage = stats.coverage_pct;
    let actual = &stats.averages.actual;
    let planned = &stats.averages.planned;
    let mut wins: Vec<String> = Vec::new();
    let mut gaps: Vec<String> = Vec::new();
    if coverage >= 80 {
        wins.push(format!(
            "Bạn ghi bữa ăn {coverage}% số ngày trong tuần, dữ liệu đủ tốt để theo dõi."
        ));
    }
    if stats.logged_days > 0
        && planned.calories > 0.0
        && (actual.calories - planned.calories).abs() <= planned.calories * 0.1
    {
        wins.push("Calo trung bình bám sát mục tiêu của plan (trong ±10%).".to_string());
    }
    if stats.logged_days > 0
        && planned.protein_g > 0.0
        && actual.protein_g >= planned.protein_g * 0.9
    {
        wins.push("Protein trung bình đạt mục tiêu.".to_string());
    }
    if coverage < 80 {
        gaps.push(format!(
            "Chỉ ghi {}/{}, nên log đều để đánh giá chính xác hơn.",
            stats.logged_days, stats.counted_days
        ));
    }
    if stats.logged_days > 0 && planned.calories > 0.0 {
        let diff_pct = ((actual.calories - planned.calories) / planned.calories * 100.0).round();
        if diff_pct.abs() > 15.0 {
            gaps.push(format!(
                "Calo trung bình {} hơn plan {}%.",
                if diff_pct > 0.0 { "cao" } else { "thấp" },
                diff_pct.abs()
            ));
        }
    }
    if stats.logged_days > 0
        && planned.protein_g > 0.0
        && actual.protein_g < planned.protein_g * 0.9
    {
        gaps.push(format!(
            "Protein trung bình {} g, dưới mục tiêu {} g.",
            actual.protein_g.round(),
            planned.protein_g.round()
        ));
    }
    let mut suggestions: Vec<String> = Vec::new();
    if coverage < 80 {
        suggestions.push("Đặt nhắc log bữa ăn sau mỗi bữa chính, kể cả khi ăn ngoài.".to_string());
    }
    if gaps.iter().any(|g| g.contains("Calo")) {
        suggestions.push(
            "Điều chỉnh khẩu phần bữa lớn nhất trước, thay vì bỏ bữa hoặc cắt mạnh calo."
                .to_string(),
        );
    }
    if gaps.iter().any(|g| g.contains("Protein")) {
        suggestions.push(
            "Thêm 1 nguồn đạm dễ chuẩn bị vào bữa sáng hoặc bữa phụ (trứng, sữa chua Hy Lạp, ức gà)."
                .to_string(),
        );
    }
    if suggestions.is_empty() {
        suggestions.push(
            "Giữ nguyên cấu trúc bữa ăn tuần này và tiếp tục log đều để xác nhận xu hướng."
                .to_string(),
        );
    }
    let headline = if stats.score >= 85 {
        "Tuần này bạn bám plan rất tốt"
    } else if stats.score >= 70 {
        "Tuần này khá sát plan"
    } else if stats.score >= 50 {
        "Tuần này có vài điểm lệch plan"
    } else {
        "Tuần này dữ liệu còn thiếu hoặc lệch plan khá nhiều"
    };
    json!({
        "headline": headline,
        "summary": format!(
            "Bạn ghi {}/{} ngày. Calo trung bình {} kcal so với {} kcal của plan; protein {} g so với {} g.",
            stats.logged_days,
            stats.counted_days,
            actual.calories.round(),
            planned.calories.round(),
            actual.protein_g.round(),
            planned.protein_g.round(),
        ),
        "wins": wins,
        "gaps": gaps,
        "suggestions": suggestions,
        "caution": "Nhận xét này dựa trên dữ liệu bạn tự log, không phải đánh giá y tế.",
    })
}

pub(super) fn clip_str(v: &Value, key: &str, max_chars: usize) -> String {
    jsonx::get_str(v, key).chars().take(max_chars).collect()
}

pub(super) fn clip_arr(v: &Value, key: &str, max_items: usize, max_chars: usize) -> Vec<String> {
    jsonx::str_array(v.get(key))
        .into_iter()
        .take(max_items)
        .map(|s| s.chars().take(max_chars).collect())
        .collect()
}
