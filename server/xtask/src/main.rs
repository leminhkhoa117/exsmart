use std::{fs, path::PathBuf};

use pt_brain_server::contract::{
    AiUsageResponse, AuthUser, BodyLogDto, CalcHistoryItem, ErrorBody, ErrorDetail, HealthResponse,
    MetricsSummaryDto, SessionInfo, UserProfile,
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
    ] {
        let path = gen_dir.join(format!("{name}.ts"));
        fs::write(&path, content).expect("ghi file TS");
        println!("ts -> {}", path.display());
    }

    let barrel = root.join("client/src/api/generated/index.ts");
    fs::write(
        &barrel,
        "export * from './HealthResponse';\nexport * from './UserProfile';\nexport * from './ErrorBody';\nexport * from './ErrorDetail';\nexport * from './AuthUser';\nexport * from './SessionInfo';\nexport * from './AiUsageResponse';\nexport * from './BodyLog';\nexport * from './MetricsSummary';\nexport * from './CalcHistoryItem';\n",
    )
    .expect("ghi index.ts");
    println!("ts -> {}", barrel.display());
    println!("codegen xong. Kiểm tra freshness: git diff --exit-code -- contract client/src/api/generated");
}
