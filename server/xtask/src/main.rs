use std::{fs, path::PathBuf};

use pt_brain_server::contract::{ErrorBody, ErrorDetail, HealthResponse, UserProfile};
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
    ] {
        let path = gen_dir.join(format!("{name}.ts"));
        fs::write(&path, content).expect("ghi file TS");
        println!("ts -> {}", path.display());
    }

    let barrel = root.join("client/src/api/generated/index.ts");
    if let Some(parent) = barrel.parent() {
        fs::create_dir_all(parent).expect("tạo thư mục generated");
    }
    fs::write(
        &barrel,
        "export * from './HealthResponse';\nexport * from './UserProfile';\nexport * from './ErrorBody';\nexport * from './ErrorDetail';\n",
    )
    .expect("ghi index.ts");
    println!("ts -> {}", barrel.display());
    println!("codegen xong. Kiểm tra freshness: git diff --exit-code -- contract client/src/api/generated");
}
