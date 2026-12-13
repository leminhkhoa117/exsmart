//! Uoc tinh calo cardio (port tu shared/training/cardio.js). Cong thuc: MET x can nang(kg) x gio.

use serde::Serialize;

#[derive(Debug, Clone, Copy)]
pub struct CardioActivity {
    pub key: &'static str,
    pub label: &'static str,
    pub met_light: f64,
    pub met_moderate: f64,
    pub met_vigorous: f64,
    pub uses_distance: bool,
    pub distance_label: Option<&'static str>,
}

pub const CARDIO_ACTIVITIES: &[CardioActivity] = &[
    CardioActivity {
        key: "running",
        label: "Chạy bộ",
        met_light: 7.0,
        met_moderate: 9.8,
        met_vigorous: 12.0,
        uses_distance: true,
        distance_label: Some("Quãng đường (km)"),
    },
    CardioActivity {
        key: "walking",
        label: "Đi bộ",
        met_light: 3.0,
        met_moderate: 3.8,
        met_vigorous: 4.8,
        uses_distance: true,
        distance_label: Some("Quãng đường (km)"),
    },
    CardioActivity {
        key: "cycling",
        label: "Đạp xe",
        met_light: 4.0,
        met_moderate: 6.8,
        met_vigorous: 10.0,
        uses_distance: true,
        distance_label: Some("Quãng đường (km)"),
    },
    CardioActivity {
        key: "swimming",
        label: "Bơi lội",
        met_light: 5.0,
        met_moderate: 7.0,
        met_vigorous: 9.8,
        uses_distance: true,
        distance_label: Some("Quãng đường (km)"),
    },
    CardioActivity {
        key: "rowing",
        label: "Chèo thuyền / rowing",
        met_light: 4.5,
        met_moderate: 7.0,
        met_vigorous: 10.0,
        uses_distance: true,
        distance_label: Some("Quãng đường (km)"),
    },
    CardioActivity {
        key: "hiking",
        label: "Đi bộ đường dài",
        met_light: 4.5,
        met_moderate: 6.0,
        met_vigorous: 8.0,
        uses_distance: true,
        distance_label: Some("Quãng đường (km)"),
    },
    CardioActivity {
        key: "jump_rope",
        label: "Nhảy dây",
        met_light: 8.8,
        met_moderate: 11.0,
        met_vigorous: 12.3,
        uses_distance: false,
        distance_label: None,
    },
    CardioActivity {
        key: "elliptical",
        label: "Máy elliptical",
        met_light: 4.0,
        met_moderate: 5.0,
        met_vigorous: 7.0,
        uses_distance: false,
        distance_label: None,
    },
    CardioActivity {
        key: "yoga",
        label: "Yoga / giãn cơ",
        met_light: 2.0,
        met_moderate: 2.5,
        met_vigorous: 3.3,
        uses_distance: false,
        distance_label: None,
    },
    CardioActivity {
        key: "dancing",
        label: "Khiêu vũ / aerobic",
        met_light: 3.5,
        met_moderate: 5.0,
        met_vigorous: 7.0,
        uses_distance: false,
        distance_label: None,
    },
    CardioActivity {
        key: "other",
        label: "Vận động khác",
        met_light: 3.5,
        met_moderate: 5.0,
        met_vigorous: 7.0,
        uses_distance: false,
        distance_label: None,
    },
];

pub const CARDIO_KEYS: &[&str] = &[
    "running",
    "walking",
    "cycling",
    "swimming",
    "rowing",
    "hiking",
    "jump_rope",
    "elliptical",
    "yoga",
    "dancing",
    "other",
];

pub const CARDIO_INTENSITIES: &[&str] = &["light", "moderate", "vigorous"];

pub fn cardio_by_key(key: &str) -> Option<&'static CardioActivity> {
    CARDIO_ACTIVITIES.iter().find(|a| a.key == key)
}

fn running_met_from_pace(pace_min_per_km: f64) -> f64 {
    if pace_min_per_km <= 4.0 {
        14.0
    } else if pace_min_per_km <= 5.0 {
        12.5
    } else if pace_min_per_km <= 6.0 {
        11.0
    } else if pace_min_per_km <= 7.0 {
        9.8
    } else if pace_min_per_km <= 8.0 {
        8.3
    } else {
        7.0
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardioEstimate {
    pub activity_label: String,
    pub met: f64,
    pub pace_min_per_km: Option<f64>,
    pub calories: i64,
}

pub fn estimate_cardio_calories(
    activity: &str,
    duration_min: f64,
    distance_km: Option<f64>,
    weight_kg: f64,
    intensity: &str,
) -> Result<CardioEstimate, String> {
    let item =
        cardio_by_key(activity).ok_or_else(|| format!("Loại vận động không hợp lệ: {activity}"))?;
    if !duration_min.is_finite() || duration_min <= 0.0 {
        return Err("Thời gian vận động phải lớn hơn 0 phút".to_string());
    }
    if !weight_kg.is_finite() || weight_kg <= 0.0 {
        return Err("Cần cân nặng để ước tính calo".to_string());
    }
    let level = if CARDIO_INTENSITIES.contains(&intensity) {
        intensity
    } else {
        "moderate"
    };
    let pace = match distance_km {
        Some(d) if item.uses_distance && d.is_finite() && d > 0.0 => {
            Some((duration_min / d * 10.0).round() / 10.0)
        }
        _ => None,
    };
    let met = if activity == "running" {
        match pace {
            Some(p) => running_met_from_pace(p),
            None => item.met_moderate,
        }
    } else {
        match level {
            "light" => item.met_light,
            "vigorous" => item.met_vigorous,
            _ => item.met_moderate,
        }
    };
    Ok(CardioEstimate {
        activity_label: item.label.to_string(),
        met,
        pace_min_per_km: pace,
        calories: (met * weight_kg * (duration_min / 60.0)).round() as i64,
    })
}
