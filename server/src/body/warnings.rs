use chrono::NaiveDate;

use crate::{
    calc::engine::{weekly_rate_limits, weekly_weight_rate, WeightPoint},
    contract::WarningDto,
};

use super::doc::BodyLogDoc;

fn diff_days(later_key: &str, earlier_key: &str) -> Option<i64> {
    let later = NaiveDate::parse_from_str(later_key, "%Y-%m-%d").ok()?;
    let earlier = NaiveDate::parse_from_str(earlier_key, "%Y-%m-%d").ok()?;
    Some((later - earlier).num_days())
}

/// Canh bao tu dong theo quy tac (port tu shared/analytics/warnings.js).
#[allow(clippy::collapsible_if)]
pub fn build_warnings(
    logs: &[BodyLogDoc],
    goal: Option<&str>,
    sex: Option<&str>,
    today_key: &str,
) -> Vec<WarningDto> {
    let mut warnings = Vec::new();
    if logs.is_empty() {
        warnings.push(WarningDto {
            code: "NO_DATA".to_string(),
            severity: "info".to_string(),
            message: "Chưa có dữ liệu cơ thể. Hãy nhập cân nặng hôm nay để bắt đầu theo dõi."
                .to_string(),
        });
        return warnings;
    }
    let mut sorted: Vec<&BodyLogDoc> = logs.iter().collect();
    sorted.sort_by(|a, b| a.date_key.cmp(&b.date_key));
    let latest = sorted.last().expect("khong rong");

    if let Some(missing) = diff_days(today_key, &latest.date_key) {
        if missing >= 3 {
            warnings.push(WarningDto {
                code: "MISSING_DATA".to_string(),
                severity: "info".to_string(),
                message: format!(
                    "Đã {missing} ngày chưa nhập dữ liệu. Thiếu dữ liệu làm biểu đồ xu hướng kém chính xác."
                ),
            });
        }
    }

    let points: Vec<WeightPoint> = sorted
        .iter()
        .map(|l| WeightPoint {
            date_key: l.date_key.clone(),
            weight_kg: l.weight_kg,
        })
        .collect();
    if let Some(rate) = weekly_weight_rate(&points) {
        if let Some(goal_str) = goal {
            if let Some((limit_min, limit_max)) = weekly_rate_limits(goal_str) {
                let r = rate.weekly_rate_pct;
                if r < limit_min {
                    warnings.push(WarningDto {
                        code: "WEIGHT_LOSS_TOO_FAST".to_string(),
                        severity: "danger".to_string(),
                        message: format!(
                            "Đang giảm {:.2}%/tuần, nhanh hơn ngưỡng an toàn ({}%/tuần) cho mục tiêu này. Nguy cơ mất cơ và giảm hiệu suất.",
                            r.abs(),
                            limit_min.abs()
                        ),
                    });
                } else if r > limit_max {
                    warnings.push(WarningDto {
                        code: "WEIGHT_GAIN_TOO_FAST".to_string(),
                        severity: "warning".to_string(),
                        message: format!(
                            "Đang tăng {r:.2}%/tuần, nhanh hơn ngưỡng khuyến nghị ({limit_max}%/tuần). Phần tăng thêm có thể là mỡ."
                        ),
                    });
                } else if goal_str == "cut" && r >= 0.0 {
                    warnings.push(WarningDto {
                        code: "WEIGHT_NOT_DECREASING".to_string(),
                        severity: "warning".to_string(),
                        message: "Mục tiêu là giảm cân nhưng cân nặng không giảm trong 1-2 tuần gần đây. Kiểm tra lại calo và vận động.".to_string(),
                    });
                } else if (goal_str == "lean_bulk" || goal_str == "bulk") && r <= 0.0 {
                    warnings.push(WarningDto {
                        code: "WEIGHT_NOT_INCREASING".to_string(),
                        severity: "warning".to_string(),
                        message: "Mục tiêu là tăng cân nhưng cân nặng chưa tăng. Có thể cần tăng calo thêm 5-10%.".to_string(),
                    });
                }
            }
        }
    }

    if sex.is_some() {
        if latest.weight_kg > 0.0 {
            let min_protein = 1.6 * latest.weight_kg;
            let recent: Vec<&&BodyLogDoc> = sorted.iter().rev().take(3).collect();
            if recent.len() == 3 {
                let all_low = recent.iter().all(|l| {
                    l.protein_g
                        .map(|p| p > 0.0 && p < min_protein)
                        .unwrap_or(false)
                });
                if all_low {
                    warnings.push(WarningDto {
                        code: "LOW_PROTEIN".to_string(),
                        severity: "warning".to_string(),
                        message: format!(
                            "3 ngày liên tiếp protein dưới {} g (1.6 g/kg). Nên bổ sung thêm nguồn protein.",
                            min_protein.round() as i64
                        ),
                    });
                }
            }
        }
    }

    let sleep_window: Vec<&&BodyLogDoc> = sorted.iter().rev().take(3).collect();
    if sleep_window.len() == 3
        && sleep_window
            .iter()
            .all(|l| l.sleep_hours.map(|s| s > 0.0 && s < 6.0).unwrap_or(false))
    {
        warnings.push(WarningDto {
            code: "LOW_SLEEP".to_string(),
            severity: "info".to_string(),
            message: "Ngủ dưới 6 giờ trong 3 ngày gần đây. Thiếu ngủ ảnh hưởng phục hồi và hiệu suất tập.".to_string(),
        });
    }

    warnings
}
