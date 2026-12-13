use std::{fs, path::PathBuf};

use pt_brain_server::contract::{
    AiQuizDto, AiUsageResponse, AuthUser, BarcodeProductDto, BodyAssessmentDto, BodyLogDto,
    CalcHistoryItem, CurriculumTreeDto, ErrorBody, ErrorDetail, ExerciseDto, FlashcardDto,
    FoodFavoriteDto, HealthResponse, LearningSummaryDto, LessonContentDto, MealDto,
    MealPlanAdherenceDto, MealPlanDto, MetricsSummaryDto, NoteDto, PaperDto, PlanEvaluationDto,
    ProgramDto, ProgramVolumeDto, RecommendationDto, SessionInfo, SummaryDto, TermDto, UserProfile,
    WorkoutDto,
};
use schemars::schema_for;
use ts_rs::TS;

fn write_schema(root: &PathBuf, file: &str, schema: serde_json::Value) {
    let dir = root.join("contract").join("schemas");
    fs::create_dir_all(&dir).expect("tạo thư mục contract/schemas");
    let path = dir.join(file);
    let text = serde_json::to_string_pretty(&schema).expect("serialize schema") + "\n";
    fs::write(&path, text).expect("ghi schema");
    println!("schema -> {}", path.display());
}

fn main() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")); // server/xtask
    let server_dir = manifest.parent().expect("server dir").to_path_buf();
    let root = server_dir.parent().expect("repo root").to_path_buf();
    let _ = server_dir;

    write_schema(
        &root,
        "health-response.schema.json",
        schema_for!(HealthResponse).to_value(),
    );
    write_schema(
        &root,
        "user-profile.schema.json",
        schema_for!(UserProfile).to_value(),
    );
    write_schema(
        &root,
        "error-body.schema.json",
        schema_for!(ErrorBody).to_value(),
    );
    write_schema(
        &root,
        "error-detail.schema.json",
        schema_for!(ErrorDetail).to_value(),
    );
    write_schema(
        &root,
        "auth-user.schema.json",
        schema_for!(AuthUser).to_value(),
    );
    write_schema(
        &root,
        "session-info.schema.json",
        schema_for!(SessionInfo).to_value(),
    );
    write_schema(
        &root,
        "ai-usage-response.schema.json",
        schema_for!(AiUsageResponse).to_value(),
    );
    write_schema(
        &root,
        "body-log.schema.json",
        schema_for!(BodyLogDto).to_value(),
    );
    write_schema(
        &root,
        "metrics-summary.schema.json",
        schema_for!(MetricsSummaryDto).to_value(),
    );
    write_schema(
        &root,
        "calc-history-item.schema.json",
        schema_for!(CalcHistoryItem).to_value(),
    );
    write_schema(
        &root,
        "exercise.schema.json",
        schema_for!(ExerciseDto).to_value(),
    );
    write_schema(
        &root,
        "program.schema.json",
        schema_for!(ProgramDto).to_value(),
    );
    write_schema(
        &root,
        "workout.schema.json",
        schema_for!(WorkoutDto).to_value(),
    );
    write_schema(
        &root,
        "program-volume.schema.json",
        schema_for!(ProgramVolumeDto).to_value(),
    );
    write_schema(
        &root,
        "plan-evaluation.schema.json",
        schema_for!(PlanEvaluationDto).to_value(),
    );

    write_schema(
        &root,
        "curriculum-tree.schema.json",
        schema_for!(CurriculumTreeDto).to_value(),
    );
    write_schema(
        &root,
        "lesson-content.schema.json",
        schema_for!(LessonContentDto).to_value(),
    );
    write_schema(
        &root,
        "flashcard.schema.json",
        schema_for!(FlashcardDto).to_value(),
    );
    write_schema(&root, "note.schema.json", schema_for!(NoteDto).to_value());
    write_schema(&root, "term.schema.json", schema_for!(TermDto).to_value());
    write_schema(
        &root,
        "learning-summary.schema.json",
        schema_for!(LearningSummaryDto).to_value(),
    );
    write_schema(
        &root,
        "recommendation.schema.json",
        schema_for!(RecommendationDto).to_value(),
    );
    write_schema(&root, "meal.schema.json", schema_for!(MealDto).to_value());
    write_schema(
        &root,
        "meal-plan.schema.json",
        schema_for!(MealPlanDto).to_value(),
    );
    write_schema(
        &root,
        "food-favorite.schema.json",
        schema_for!(FoodFavoriteDto).to_value(),
    );
    write_schema(
        &root,
        "barcode-product.schema.json",
        schema_for!(BarcodeProductDto).to_value(),
    );
    write_schema(
        &root,
        "meal-plan-adherence.schema.json",
        schema_for!(MealPlanAdherenceDto).to_value(),
    );
    write_schema(&root, "paper.schema.json", schema_for!(PaperDto).to_value());
    write_schema(
        &root,
        "summary.schema.json",
        schema_for!(SummaryDto).to_value(),
    );
    write_schema(
        &root,
        "body-assessment.schema.json",
        schema_for!(BodyAssessmentDto).to_value(),
    );
    write_schema(
        &root,
        "ai-quiz.schema.json",
        schema_for!(AiQuizDto).to_value(),
    );
    let ts_cfg = ts_rs::Config::default();
    let gen_dir = root.join("client/src/api/generated");
    fs::create_dir_all(&gen_dir).expect("tạo thư mục generated");
    for (name, content) in [
        (
            "HealthResponse",
            HealthResponse::export_to_string(&ts_cfg).expect("export HealthResponse"),
        ),
        (
            "UserProfile",
            UserProfile::export_to_string(&ts_cfg).expect("export UserProfile"),
        ),
        (
            "ErrorBody",
            ErrorBody::export_to_string(&ts_cfg).expect("export ErrorBody"),
        ),
        (
            "ErrorDetail",
            ErrorDetail::export_to_string(&ts_cfg).expect("export ErrorDetail"),
        ),
        (
            "AuthUser",
            AuthUser::export_to_string(&ts_cfg).expect("export AuthUser"),
        ),
        (
            "SessionInfo",
            SessionInfo::export_to_string(&ts_cfg).expect("export SessionInfo"),
        ),
        (
            "AiUsageResponse",
            AiUsageResponse::export_to_string(&ts_cfg).expect("export AiUsageResponse"),
        ),
        (
            "BodyLog",
            BodyLogDto::export_to_string(&ts_cfg).expect("export BodyLog"),
        ),
        (
            "MetricsSummary",
            MetricsSummaryDto::export_to_string(&ts_cfg).expect("export MetricsSummary"),
        ),
        (
            "CalcHistoryItem",
            CalcHistoryItem::export_to_string(&ts_cfg).expect("export CalcHistoryItem"),
        ),
        (
            "Exercise",
            ExerciseDto::export_to_string(&ts_cfg).expect("export Exercise"),
        ),
        (
            "Program",
            ProgramDto::export_to_string(&ts_cfg).expect("export Program"),
        ),
        (
            "Workout",
            WorkoutDto::export_to_string(&ts_cfg).expect("export Workout"),
        ),
        (
            "ProgramVolume",
            ProgramVolumeDto::export_to_string(&ts_cfg).expect("export ProgramVolume"),
        ),
        (
            "PlanEvaluation",
            PlanEvaluationDto::export_to_string(&ts_cfg).expect("export PlanEvaluation"),
        ),
    ] {
        let path = gen_dir.join(format!("{name}.ts"));
        fs::write(&path, content).expect("ghi file TS");
        println!("ts -> {}", path.display());
    }

    for (name, content) in [
        (
            "CurriculumTree",
            CurriculumTreeDto::export_to_string(&ts_cfg).expect("export CurriculumTree"),
        ),
        (
            "LessonContent",
            LessonContentDto::export_to_string(&ts_cfg).expect("export LessonContent"),
        ),
        (
            "Flashcard",
            FlashcardDto::export_to_string(&ts_cfg).expect("export Flashcard"),
        ),
        (
            "Note",
            NoteDto::export_to_string(&ts_cfg).expect("export Note"),
        ),
        (
            "Term",
            TermDto::export_to_string(&ts_cfg).expect("export Term"),
        ),
        (
            "LearningSummary",
            LearningSummaryDto::export_to_string(&ts_cfg).expect("export LearningSummary"),
        ),
        (
            "Recommendation",
            RecommendationDto::export_to_string(&ts_cfg).expect("export Recommendation"),
        ),
    ] {
        let path = gen_dir.join(format!("{name}.ts"));
        fs::write(&path, content).expect("ghi file TS");
        println!("ts -> {}", path.display());
    }

    for (name, content) in [
        (
            "Meal",
            MealDto::export_to_string(&ts_cfg).expect("export Meal"),
        ),
        (
            "MealPlan",
            MealPlanDto::export_to_string(&ts_cfg).expect("export MealPlan"),
        ),
        (
            "FoodFavorite",
            FoodFavoriteDto::export_to_string(&ts_cfg).expect("export FoodFavorite"),
        ),
        (
            "BarcodeProduct",
            BarcodeProductDto::export_to_string(&ts_cfg).expect("export BarcodeProduct"),
        ),
        (
            "MealPlanAdherence",
            MealPlanAdherenceDto::export_to_string(&ts_cfg).expect("export MealPlanAdherence"),
        ),
        (
            "Paper",
            PaperDto::export_to_string(&ts_cfg).expect("export Paper"),
        ),
        (
            "Summary",
            SummaryDto::export_to_string(&ts_cfg).expect("export Summary"),
        ),
        (
            "BodyAssessment",
            BodyAssessmentDto::export_to_string(&ts_cfg).expect("export BodyAssessment"),
        ),
        (
            "AiQuiz",
            AiQuizDto::export_to_string(&ts_cfg).expect("export AiQuiz"),
        ),
    ] {
        let path = gen_dir.join(format!("{name}.ts"));
        fs::write(&path, content).expect("ghi file TS");
        println!("ts -> {}", path.display());
    }

    let barrel = root.join("client/src/api/generated/index.ts");
    fs::write(
        &barrel,
        "export * from './HealthResponse';\nexport * from './UserProfile';\nexport * from './ErrorBody';\nexport * from './ErrorDetail';\nexport * from './AuthUser';\nexport * from './SessionInfo';\nexport * from './AiUsageResponse';\nexport * from './BodyLog';\nexport * from './MetricsSummary';\nexport * from './CalcHistoryItem';\nexport * from './Exercise';\nexport * from './Program';\nexport * from './Workout';\nexport * from './ProgramVolume';\nexport * from './PlanEvaluation';\nexport * from './CurriculumTree';\nexport * from './LessonContent';\nexport * from './Flashcard';\nexport * from './Note';\nexport * from './Term';\nexport * from './LearningSummary';\nexport * from './Recommendation';\nexport * from './Meal';\nexport * from './MealPlan';\nexport * from './FoodFavorite';\nexport * from './BarcodeProduct';\nexport * from './MealPlanAdherence';\nexport * from './Paper';\nexport * from './Summary';\nexport * from './BodyAssessment';\nexport * from './AiQuiz';\n",
    )
    .expect("ghi index.ts");
    println!("ts -> {}", barrel.display());
    println!("codegen xong. Kiểm tra freshness: git diff --exit-code -- contract client/src/api/generated");
}
