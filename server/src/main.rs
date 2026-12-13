use std::{process::ExitCode, sync::Arc};

use pt_brain_server::{
    app::{build_app, AppState},
    config::Config,
    db,
};
use tokio::net::TcpListener;
use tracing::{error, info};
use tracing_subscriber::{fmt, EnvFilter};

fn init_tracing(cfg: &Config) {
    let filter = std::env::var("RUST_LOG").unwrap_or_else(|_| {
        if cfg.log_level.is_empty() {
            "info".to_string()
        } else {
            cfg.log_level.clone()
        }
    });
    let env_filter = EnvFilter::try_new(filter).unwrap_or_else(|_| EnvFilter::new("info"));
    fmt()
        .json()
        .with_env_filter(env_filter)
        .with_current_span(true)
        .init();
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        let mut sig = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("dang ky SIGTERM");
        let _ = sig.recv().await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {}
        _ = terminate => {}
    }
    info!("Dang tat server (nhan tin hieu dung)...")
}

#[tokio::main]
async fn main() -> ExitCode {
    let cfg = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Bien moi truong khong hop le: {e}");
            return ExitCode::FAILURE;
        }
    };
    init_tracing(&cfg);

    if let Err(e) = pt_brain_server::muscles::init() {
        error!(error = %e, "Du lieu giai phau khong hop le");
        return ExitCode::FAILURE;
    }
    if let Err(e) = pt_brain_server::learning::data::init() {
        error!(error = %e, "Du lieu giao trinh khong hop le");
        return ExitCode::FAILURE;
    }

    let database = match db::connect(&cfg.mongo_uri).await {
        Ok(d) => d,
        Err(e) => {
            error!(error = %e, "Khong khoi dong duoc server");
            return ExitCode::FAILURE;
        }
    };
    if let Err(e) = db::ensure_indexes(&database).await {
        error!(error = %e, "Khong tao duoc index");
        return ExitCode::FAILURE;
    }
    if let Err(e) = db::apply_validators(&database).await {
        error!(error = %e, "Khong ap duoc validator");
        return ExitCode::FAILURE;
    }
    if let Err(e) = db::backfill_users(&database).await {
        error!(error = %e, "Backfill users that bai");
        return ExitCode::FAILURE;
    }

    let state = AppState::new(Arc::new(cfg.clone()), Some(database));
    match pt_brain_server::research::reader::resume_interrupted_summaries(&state).await {
        Ok((resumed, failed)) => info!(resumed, failed, "Da khoi phuc job tom tat dang do"),
        Err(e) => error!(error = %e, "Khong khoi phuc duoc job tom tat dang do"),
    }
    let app = build_app(state);

    let addr = format!("0.0.0.0:{}", cfg.port);
    let listener = match TcpListener::bind(&addr).await {
        Ok(l) => l,
        Err(e) => {
            error!(error = %e, "Khong bind duoc dia chi");
            return ExitCode::FAILURE;
        }
    };
    info!(
        "PT Brain API (Rust) dang chay tai http://localhost:{}",
        cfg.port
    );
    match axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            error!(error = %e, "Server dung loi");
            ExitCode::FAILURE
        }
    }
}
