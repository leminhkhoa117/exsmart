//! Du lieu giao trinh nhung san (sinh tu shared/ bang script dev, commit output JSON).
//! Validate fail-fast luc khoi dong nhu validateCurriculumLessons cu.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LessonSection {
    pub heading: String,
    pub body: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LessonImage {
    pub file: String,
    #[serde(default)]
    pub caption: String,
    #[serde(default)]
    pub source: String,
    #[serde(rename = "sourceUrl", default)]
    pub source_url: String,
    #[serde(default = "default_image_license")]
    pub license: String,
}

fn default_image_license() -> String {
    "Public domain".to_string()
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LessonTerm {
    pub en: String,
    pub vi: String,
    pub def: String,
    /// Vi du ngan, cu the trong phong tap (tuy chon, mac dinh rong).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub example: String,
    /// Cac cach viet khac xuat hien trong bai (viet tat, cum tieng Viet...).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct QuizQuestion {
    pub q: String,
    pub choices: Vec<String>,
    pub answer: i64,
    pub explain: String,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Related {
    #[serde(default)]
    pub muscles: Vec<String>,
    #[serde(default)]
    pub exercises: Vec<String>,
    #[serde(default)]
    pub calculators: Vec<String>,
    #[serde(default)]
    pub conditions: Vec<String>,
    #[serde(default)]
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LessonSource {
    pub label: String,
    pub url: String,
    #[serde(default = "default_source_license")]
    pub license: String,
}

fn default_source_license() -> String {
    "cite-only".to_string()
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Lesson {
    pub slug: String,
    #[serde(rename = "module")]
    pub module_: String,
    pub chapter: i64,
    #[serde(rename = "chapterTitle")]
    pub chapter_title: String,
    pub order: f64,
    pub title: String,
    pub subtitle: String,
    pub minutes: i64,
    pub objectives: Vec<String>,
    pub sections: Vec<LessonSection>,
    #[serde(rename = "applyBox")]
    pub apply_box: String,
    #[serde(rename = "safetyBox", default, skip_serializing_if = "Option::is_none")]
    pub safety_box: Option<String>,
    pub terms: Vec<LessonTerm>,
    #[serde(default)]
    pub images: Vec<LessonImage>,
    pub quiz: Vec<QuizQuestion>,
    #[serde(default)]
    pub related: Related,
    pub sources: Vec<LessonSource>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SurfaceInfo {
    pub vi: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ActionInfo {
    pub vi: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MatchSpec {
    #[serde(default)]
    pub goals: Option<Vec<String>>,
    #[serde(default)]
    pub experience: Option<Vec<String>>,
    #[serde(default)]
    pub conditions: Option<Vec<String>>,
    #[serde(default)]
    pub muscles: Option<Vec<String>>,
    #[serde(default)]
    pub exercises: Option<Vec<String>>,
    #[serde(default)]
    pub calculators: Option<Vec<String>>,
    #[serde(default)]
    pub groups: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MetaContext {
    pub surface: String,
    #[serde(default)]
    pub weight: Option<f64>,
    #[serde(rename = "match", default)]
    pub match_: Option<MatchSpec>,
    #[serde(default)]
    pub auto: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LessonMeta {
    pub slug: String,
    #[serde(rename = "module")]
    pub module_: String,
    pub title: String,
    pub minutes: i64,
    pub contexts: Vec<MetaContext>,
    pub actions: Vec<serde_json::Value>,
    #[serde(rename = "keyTakeaways", default)]
    pub key_takeaways: Vec<String>,
    #[serde(rename = "microQuiz", default)]
    pub micro_quiz: Vec<serde_json::Value>,
    #[serde(default)]
    pub concepts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ContextsBundle {
    pub surfaces: HashMap<String, SurfaceInfo>,
    #[serde(rename = "actionTypes")]
    pub action_types: HashMap<String, ActionInfo>,
    #[serde(rename = "anatomyGroupLessons")]
    pub anatomy_group_lessons: HashMap<String, Vec<String>>,
    #[serde(rename = "muscleGroupToSlug")]
    pub muscle_group_to_slug: HashMap<String, String>,
    #[serde(rename = "perLesson")]
    pub per_lesson: HashMap<String, LessonMeta>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct EvidenceCitation {
    pub title: String,
    pub authors: String,
    pub journal: String,
    pub year: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doi: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pmid: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct EvidenceEntry {
    pub id: String,
    pub topic: String,
    pub strength: String,
    pub level: i64,
    pub claim: String,
    #[serde(rename = "practicalRange")]
    pub practical_range: String,
    pub citation: EvidenceCitation,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct EvidenceReference {
    pub id: String,
    pub title: String,
    pub authors: String,
    pub journal: String,
    pub year: i64,
    pub doi: Option<String>,
    pub pmid: Option<String>,
}

#[derive(Debug, Deserialize)]
struct LessonsFile {
    lessons: Vec<Lesson>,
    #[serde(rename = "muscleSlugs")]
    muscle_slugs: Vec<String>,
    #[serde(rename = "conditionKeys")]
    condition_keys: Vec<String>,
}

pub struct CurriculumModule {
    pub key: &'static str,
    pub vi: &'static str,
    pub en: &'static str,
    pub blurb: &'static str,
}

pub const CURRICULUM_MODULES: &[CurriculumModule] = &[
    CurriculumModule { key: "anat", vi: "Giải phẫu cơ xương khớp", en: "Anatomy", blurb: "Thuật ngữ, cơ vân, xương, khớp và vận động học — nền tảng để đọc kỹ thuật, hiểu vì sao bài tập tác động lên cơ nào." },
    CurriculumModule { key: "phys", vi: "Sinh lý vận động & tập luyện", en: "Exercise Physiology", blurb: "Cơ co như thế nào, hệ năng lượng, tim mạch và thích ứng khi tập — giải thích vì sao giáo án của bạn có tác dụng." },
    CurriculumModule { key: "nutr", vi: "Dinh dưỡng", en: "Nutrition", blurb: "Năng lượng, macronutrient, nước, supplement và chiến lược giảm mỡ/tăng cơ dựa trên bằng chứng." },
    CurriculumModule { key: "fit", vi: "Yếu tố thể chất", en: "Fitness Components", blurb: "Sức mạnh, sức bền, uốn dẻo, thăng bằng và cách đánh giá thể chất khách bằng test chuẩn." },
    CurriculumModule { key: "rehab", vi: "Phục hồi chức năng & an toàn", en: "Rehab & Safety", blurb: "Lành thương, chấn thương thường gặp, khoa học về đau và ranh giới chuyển hướng khách sang chuyên gia y tế." },
    CurriculumModule { key: "case", vi: "Ứng dụng: cá nhân hoá ca cụ thể", en: "Applied Case Studies", blurb: "Ghép toàn bộ kiến thức 5 module thành giáo án tập + kế hoạch ăn cho từng ca khách thật — từ buổi đầu tới re-test." },
];

pub struct Bundle {
    pub lessons: Vec<Lesson>,
    pub muscle_slugs: HashSet<String>,
    pub condition_keys: HashSet<String>,
    pub contexts: ContextsBundle,
    pub evidence: Vec<EvidenceEntry>,
    pub by_slug: HashMap<String, usize>,
    pub module_order: HashMap<String, usize>,
}

static BUNDLE: OnceLock<Result<Bundle, String>> = OnceLock::new();

pub fn init() -> Result<(), String> {
    bundle().map(|_| ())
}

pub fn bundle() -> Result<&'static Bundle, String> {
    BUNDLE.get_or_init(load).as_ref().map_err(|e| e.clone())
}

fn load() -> Result<Bundle, String> {
    let lessons_file: LessonsFile = serde_json::from_str(include_str!("lessons.json"))
        .map_err(|e| format!("Parse lessons.json that bai: {e}"))?;
    let contexts: ContextsBundle = serde_json::from_str(include_str!("contexts.json"))
        .map_err(|e| format!("Parse contexts.json that bai: {e}"))?;
    let evidence: Vec<EvidenceEntry> = serde_json::from_str(include_str!("evidence.json"))
        .map_err(|e| format!("Parse evidence.json that bai: {e}"))?;

    let mut by_slug: HashMap<String, usize> = HashMap::new();
    let mut module_order: HashMap<String, usize> = HashMap::new();
    for (i, lesson) in lessons_file.lessons.iter().enumerate() {
        by_slug.insert(lesson.slug.clone(), i);
        let next_idx = module_order.len();
        module_order
            .entry(lesson.module_.clone())
            .or_insert(next_idx);
    }
    let bundle = Bundle {
        lessons: lessons_file.lessons,
        muscle_slugs: lessons_file.muscle_slugs.into_iter().collect(),
        condition_keys: lessons_file.condition_keys.into_iter().collect(),
        contexts,
        evidence,
        by_slug,
        module_order,
    };
    super::data_validate::validate_bundle(&bundle)?;
    Ok(bundle)
}

pub fn get_lesson<'a>(bundle: &'a Bundle, slug: &str) -> Option<&'a Lesson> {
    bundle.by_slug.get(slug).map(|&i| &bundle.lessons[i])
}

pub fn sorted_lessons(bundle: &Bundle) -> Vec<&Lesson> {
    let mut v: Vec<&Lesson> = bundle.lessons.iter().collect();
    v.sort_by(|a, b| {
        let ma = bundle
            .module_order
            .get(&a.module_)
            .copied()
            .unwrap_or(usize::MAX);
        let mb = bundle
            .module_order
            .get(&b.module_)
            .copied()
            .unwrap_or(usize::MAX);
        ma.cmp(&mb).then(a.chapter.cmp(&b.chapter)).then(
            a.order
                .partial_cmp(&b.order)
                .unwrap_or(std::cmp::Ordering::Equal),
        )
    });
    v
}

pub fn lesson_image_url(file: &str) -> String {
    format!("/curriculum/images/{file}")
}

#[derive(Debug, Clone, PartialEq)]
pub struct LessonMetaOut {
    pub slug: String,
    pub module_: String,
    pub chapter: i64,
    pub chapter_title: String,
    pub order: f64,
    pub title: String,
    pub subtitle: String,
    pub minutes: i64,
    pub quiz_count: i64,
    pub term_count: i64,
    pub search_text: String,
}

pub fn lesson_meta(lesson: &Lesson) -> LessonMetaOut {
    let mut search_parts: Vec<String> = vec![lesson.title.clone(), lesson.subtitle.clone()];
    search_parts.extend(lesson.objectives.clone());
    for term in &lesson.terms {
        search_parts.push(term.en.clone());
        search_parts.push(term.vi.clone());
    }
    search_parts.extend(lesson.sections.iter().map(|s| s.heading.clone()));
    search_parts.push(lesson.module_.clone());
    search_parts.push(lesson.chapter_title.clone());
    let search_text: String = search_parts.join(" ").chars().take(1600).collect();
    LessonMetaOut {
        slug: lesson.slug.clone(),
        module_: lesson.module_.clone(),
        chapter: lesson.chapter,
        chapter_title: lesson.chapter_title.clone(),
        order: lesson.order,
        title: lesson.title.clone(),
        subtitle: lesson.subtitle.clone(),
        minutes: lesson.minutes,
        quiz_count: lesson.quiz.len() as i64,
        term_count: lesson.terms.len() as i64,
        search_text,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct QuizResultItem {
    pub correct: bool,
    pub answer: i64,
    pub chosen: i64,
    pub explain: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GradedQuiz {
    pub results: Vec<QuizResultItem>,
    pub correct_count: i64,
    pub total: i64,
    pub score: i64,
}

pub fn grade_lesson_quiz(lesson: &Lesson, answers: &[i64]) -> Option<GradedQuiz> {
    if answers.len() != lesson.quiz.len() || answers.iter().any(|a| !(0..=3).contains(a)) {
        return None;
    }
    let results: Vec<QuizResultItem> = lesson
        .quiz
        .iter()
        .enumerate()
        .map(|(index, question)| QuizResultItem {
            correct: answers[index] == question.answer,
            answer: question.answer,
            chosen: answers[index],
            explain: question.explain.clone(),
        })
        .collect();
    let correct_count = results.iter().filter(|r| r.correct).count() as i64;
    let total = results.len() as i64;
    let score = ((correct_count as f64 / total as f64) * 100.0).round() as i64;
    Some(GradedQuiz {
        results,
        correct_count,
        total,
        score,
    })
}

pub fn evidence_references(bundle: &Bundle, ids: &[String]) -> Vec<EvidenceReference> {
    ids.iter()
        .filter_map(|id| bundle.evidence.iter().find(|e| &e.id == id))
        .map(|item| EvidenceReference {
            id: item.id.clone(),
            title: item.citation.title.clone(),
            authors: item.citation.authors.clone(),
            journal: item.citation.journal.clone(),
            year: item.citation.year,
            doi: item.citation.doi.clone(),
            pmid: item.citation.pmid.clone(),
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct ChapterNode {
    pub no: i64,
    pub title: String,
    pub lessons: Vec<LessonMetaOut>,
}

#[derive(Debug, Clone)]
pub struct ModuleNode {
    pub key: String,
    pub vi: String,
    pub en: String,
    pub blurb: String,
    pub lesson_count: i64,
    pub minutes_total: i64,
    pub chapters: Vec<ChapterNode>,
}

pub fn build_tree(lessons_sorted: &[&Lesson]) -> Vec<ModuleNode> {
    CURRICULUM_MODULES
        .iter()
        .map(|mod_def| {
            let mut module_lessons: Vec<&Lesson> = lessons_sorted
                .iter()
                .filter(|l| l.module_ == mod_def.key)
                .copied()
                .collect();
            module_lessons.sort_by(|a, b| {
                a.chapter.cmp(&b.chapter).then(
                    a.order
                        .partial_cmp(&b.order)
                        .unwrap_or(std::cmp::Ordering::Equal),
                )
            });
            let mut chapters: Vec<ChapterNode> = Vec::new();
            for lesson in &module_lessons {
                let pos = chapters.iter().position(|c| c.no == lesson.chapter);
                let idx = match pos {
                    Some(i) => i,
                    None => {
                        chapters.push(ChapterNode {
                            no: lesson.chapter,
                            title: lesson.chapter_title.clone(),
                            lessons: Vec::new(),
                        });
                        chapters.len() - 1
                    }
                };
                chapters[idx].lessons.push(lesson_meta(lesson));
            }
            ModuleNode {
                key: mod_def.key.to_string(),
                vi: mod_def.vi.to_string(),
                en: mod_def.en.to_string(),
                blurb: mod_def.blurb.to_string(),
                lesson_count: module_lessons.len() as i64,
                minutes_total: module_lessons.iter().map(|l| l.minutes).sum(),
                chapters,
            }
        })
        .collect()
}
