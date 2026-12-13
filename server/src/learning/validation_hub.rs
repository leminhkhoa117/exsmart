//! Validate learning hub (tach tu validation.rs).

use std::collections::HashMap;

use serde::Deserialize;
use serde_json::Value;

use crate::{contract::ErrorDetail, error::AppError};

use super::data::bundle;
use super::validation::{detail, slug_valid, validation};

pub const SURFACE_KEYS: &[&str] = &[
    "dashboard",
    "learn.home",
    "training.planner",
    "training.workout",
    "nutrition",
    "body.assessment",
    "muscle.atlas",
    "calculator.1rm",
    "calculator.calories",
    "calculator.body",
    "calculator.hr",
    "research.reader",
];

pub const ACTION_KEYS: &[&str] = &[
    "open_calculator",
    "open_atlas",
    "open_training",
    "open_workout",
    "open_nutrition",
    "open_body_log",
    "open_body_assessment",
    "open_research",
    "open_lesson",
    "create_flashcards",
];

#[derive(Debug, Clone, Default)]
pub struct RecommendationsQuery {
    pub surface: String,
    pub goal: Option<String>,
    pub experience: Option<String>,
    pub conditions: Option<String>,
    pub muscles: Option<String>,
    pub exercises: Option<String>,
    pub calculator: Option<String>,
    pub anatomy_group: Option<String>,
    pub region: Option<String>,
    pub query: Option<String>,
    pub limit: i64,
}

pub fn parse_recommendations_query(
    query: &HashMap<String, String>,
) -> Result<RecommendationsQuery, AppError> {
    let mut details = Vec::new();
    let mut out = RecommendationsQuery {
        surface: "dashboard".to_string(),
        limit: 3,
        ..Default::default()
    };
    if let Some(s) = query.get("surface") {
        if SURFACE_KEYS.contains(&s.as_str()) {
            out.surface = s.clone();
        } else {
            details.push(detail("surface", "surface không hợp lệ"));
        }
    }
    if let Some(g) = query.get("goal") {
        if ["cut", "maintain", "lean_bulk", "bulk"].contains(&g.as_str()) {
            out.goal = Some(g.clone());
        } else {
            details.push(detail("goal", "goal không hợp lệ"));
        }
    }
    if let Some(e) = query.get("experience") {
        if ["beginner", "intermediate", "advanced"].contains(&e.as_str()) {
            out.experience = Some(e.clone());
        } else {
            details.push(detail("experience", "experience không hợp lệ"));
        }
    }
    let opt_str = |name: &str, max: usize, details: &mut Vec<ErrorDetail>| -> Option<String> {
        match query.get(name) {
            Some(v) => {
                let t = v.trim().to_string();
                if t.chars().count() > max {
                    details.push(detail(name, format!("{name} tối đa {max} ký tự")));
                }
                Some(t)
            }
            None => None,
        }
    };
    out.conditions = opt_str("conditions", 300, &mut details);
    out.muscles = opt_str("muscles", 600, &mut details);
    out.exercises = opt_str("exercises", 600, &mut details);
    out.calculator = opt_str("calculator", 60, &mut details);
    out.anatomy_group = opt_str("anatomyGroup", 60, &mut details);
    out.region = opt_str("region", 60, &mut details);
    out.query = opt_str("query", 200, &mut details);
    if let Some(v) = query.get("limit") {
        match v.parse::<i64>() {
            Ok(n) if (1..=6).contains(&n) => out.limit = n,
            _ => details.push(detail("limit", "limit phải là số nguyên từ 1 đến 6")),
        }
    }
    if details.is_empty() {
        Ok(out)
    } else {
        Err(validation(details))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplyActionInput {
    #[serde(rename = "actionType")]
    pub action_type: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub surface: Option<String>,
    #[serde(default)]
    pub payload: Option<serde_json::Map<String, Value>>,
}

pub struct ValidatedApplyAction {
    pub action_type: String,
    pub label: String,
    pub surface: String,
    pub payload: Option<Value>,
}

pub fn validate_apply_action(input: ApplyActionInput) -> Result<ValidatedApplyAction, AppError> {
    let mut details = Vec::new();
    if !ACTION_KEYS.contains(&input.action_type.as_str()) {
        details.push(detail("actionType", "actionType không hợp lệ"));
    }
    let label = input.label.clone().unwrap_or_default();
    if label.trim().chars().count() > 200 {
        details.push(detail("label", "label tối đa 200 ký tự"));
    }
    let surface = input.surface.clone().unwrap_or_default();
    if surface.trim().chars().count() > 60 {
        details.push(detail("surface", "surface tối đa 60 ký tự"));
    }
    if details.is_empty() {
        Ok(ValidatedApplyAction {
            action_type: input.action_type,
            label: label.trim().to_string(),
            surface: surface.trim().to_string(),
            payload: input.payload.map(Value::Object),
        })
    } else {
        Err(validation(details))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DismissInput {
    #[serde(rename = "lessonSlug")]
    pub lesson_slug: String,
    pub surface: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrackInput {
    #[serde(rename = "type")]
    pub typ: String,
    #[serde(rename = "lessonSlug")]
    pub lesson_slug: String,
    pub surface: String,
}

fn validate_slug_surface(slug: &str, surface: &str, details: &mut Vec<ErrorDetail>) {
    if !slug_valid(slug) {
        details.push(detail("lessonSlug", "Slug bài học không hợp lệ"));
    }
    if !SURFACE_KEYS.contains(&surface) {
        details.push(detail("surface", "surface không hợp lệ"));
    }
}

pub fn validate_dismiss(input: DismissInput) -> Result<(String, String), AppError> {
    let mut details = Vec::new();
    validate_slug_surface(&input.lesson_slug, &input.surface, &mut details);
    if details.is_empty() {
        Ok((input.lesson_slug.trim().to_string(), input.surface))
    } else {
        Err(validation(details))
    }
}

pub fn validate_track(input: TrackInput) -> Result<(String, String), AppError> {
    let mut details = Vec::new();
    if input.typ != "recommend_click" {
        details.push(detail("type", "type không hợp lệ"));
    }
    validate_slug_surface(&input.lesson_slug, &input.surface, &mut details);
    if details.is_empty() {
        Ok((input.lesson_slug.trim().to_string(), input.surface))
    } else {
        Err(validation(details))
    }
}

// Dam bao bundle da khoi tao (surface keys trong bundle phai khop hang so tren).
pub fn bundle_surfaces_valid() -> bool {
    match bundle() {
        Ok(b) => SURFACE_KEYS
            .iter()
            .all(|k| b.contexts.surfaces.contains_key(*k)),
        Err(_) => false,
    }
}
