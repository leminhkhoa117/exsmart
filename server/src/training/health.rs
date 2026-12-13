//! Benh nen/chinh thuong va danh sach bai can tranh (port tu shared/health/conditions.js, phan avoid).

pub struct ConditionInfo {
    pub key: &'static str,
    pub vi: &'static str,
    pub avoid_en: &'static [&'static str],
}

pub const CONDITIONS: &[ConditionInfo] = &[
    ConditionInfo {
        key: "herniated_disc",
        vi: "Thoát vị đĩa đệm",
        avoid_en: &[
            "barbell back squat",
            "front squat",
            "conventional deadlift",
            "stiff-leg deadlift",
            "rack pull",
            "barbell row",
            "t-bar row",
            "good morning",
            "cable crunch",
            "hanging leg raise",
        ],
    },
    ConditionInfo {
        key: "low_back_pain",
        vi: "Đau lưng dưới",
        avoid_en: &[
            "conventional deadlift",
            "stiff-leg deadlift",
            "rack pull",
            "barbell row",
            "t-bar row",
            "good morning",
            "cable crunch",
            "hanging leg raise",
        ],
    },
    ConditionInfo {
        key: "neck_pain",
        vi: "Đau cổ / thoát vị cổ",
        avoid_en: &["barbell back squat", "barbell shrug", "overhead press"],
    },
    ConditionInfo {
        key: "shoulder_pain",
        vi: "Đau vai / chấn thương vai",
        avoid_en: &["overhead press", "parallel bar dips", "arnold press"],
    },
    ConditionInfo {
        key: "knee_pain",
        vi: "Đau gối / chấn thương gối",
        avoid_en: &[],
    },
    ConditionInfo {
        key: "wrist_pain",
        vi: "Đau cổ tay",
        avoid_en: &[
            "push-up",
            "barbell bench press",
            "front squat",
            "ez-bar skull crusher",
        ],
    },
    ConditionInfo {
        key: "hypertension",
        vi: "Tăng huyết áp",
        avoid_en: &[],
    },
    ConditionInfo {
        key: "pregnancy",
        vi: "Mang thai",
        avoid_en: &[
            "cable crunch",
            "hanging leg raise",
            "conventional deadlift",
            "barbell back squat",
        ],
    },
    ConditionInfo {
        key: "other",
        vi: "Khác (ghi rõ bên dưới)",
        avoid_en: &[],
    },
];

pub fn condition_label(key: &str) -> &str {
    CONDITIONS
        .iter()
        .find(|c| c.key == key)
        .map(|c| c.vi)
        .unwrap_or(key)
}

pub fn is_exercise_avoided(name_en: &str, name_vi: &str, condition_keys: &[String]) -> bool {
    let haystack = format!("{name_en} {name_vi}").to_lowercase();
    condition_keys.iter().any(|key| {
        CONDITIONS
            .iter()
            .find(|c| c.key == key.as_str())
            .map(|c| c.avoid_en.iter().any(|frag| haystack.contains(frag)))
            .unwrap_or(false)
    })
}
