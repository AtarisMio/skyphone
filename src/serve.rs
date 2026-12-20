use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::adb::Adb;
use crate::cli::ServeArgs;
use crate::reconnect::{ConnectionKind, ReconnectPolicy, StreamTier};
use crate::scrcpy::ScrcpyConfig;
use crate::skydive::{run_session, ActionLogEntry, SessionOptions, SessionSummary};

#[derive(Clone)]
struct AppState {
    adb: Adb,
    serial: String,
    scrcpy: ScrcpyConfig,
    reasoning: String,
    sd_url: String,
    auth_file: PathBuf,
    secure_hint: bool,
    restore_clipboard: bool,
    lock: Arc<Mutex<()>>,
}

#[derive(Debug, Deserialize)]
struct TaskRequest {
    text: String,
    #[serde(default = "default_wait_ms")]
    wait_ms: u64,
}

fn default_wait_ms() -> u64 {
    30_000
}

#[derive(Debug, Serialize)]
struct TaskResponse {
    summary: Option<SessionSummary>,
    actions: Vec<ActionLogEntry>,
}

pub async fn serve(adb: Adb, args: ServeArgs, auth_file: PathBuf, sd_url: String) -> Result<()> {
    let serial = adb.select_serial(args.device.as_deref()).await?;
    let tier = StreamTier::default_for(ConnectionKind::from_serial(&serial));
    let state = AppState {
        adb,
        serial,
        scrcpy: ScrcpyConfig {
            max_long_edge: args.max_long_edge,
            fps: args.fps.unwrap_or(tier.fps),
            bitrate: args.bitrate.unwrap_or(tier.bitrate),
            display_id: args.display,
            video_codec: args.video_codec,
        },
        reasoning: args.reasoning.as_str().to_owned(),
        sd_url,
        auth_file,
        secure_hint: args.secure_hint,
        restore_clipboard: !args.no_clipboard_restore,
        lock: Arc::new(Mutex::new(())),
    };
    let app = Router::new()
        .route(
            "/healthz",
            get(|| async { Json(serde_json::json!({"ok": true})) }),
        )
        .route("/v1/tasks", post(handle_task))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind(args.addr).await?;
    println!(
        "skyphone serve listening on http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, app).await?;
    Ok(())
}

async fn handle_task(
    State(state): State<AppState>,
    Json(req): Json<TaskRequest>,
) -> std::result::Result<Json<TaskResponse>, (StatusCode, String)> {
    if req.text.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "`text` must not be empty".to_owned(),
        ));
    }
    let _guard = state.lock.lock().await;
    let log = Arc::new(Mutex::new(Vec::new()));
    let opts = SessionOptions {
        adb: state.adb.clone(),
        serial: state.serial.clone(),
        scrcpy: state.scrcpy,
        platform: "macos".to_owned(),
        reasoning: state.reasoning.clone(),
        text: Some(req.text),
        voice: false,
        interactive_stdin: false,
        sd_url: state.sd_url.clone(),
        auth_file: state.auth_file.clone(),
        action_log: Some(Arc::clone(&log)),
        secure_hint: state.secure_hint,
        restore_clipboard: state.restore_clipboard,
        once: true,
        max_duration: Some(req.wait_ms as f64 / 1000.0),
        reconnect_policy: ReconnectPolicy::ScrcpyOnly,
        max_retries: 3,
        adaptive_bitrate: true,
        codec_fallback: true,
    };
    let wait = Duration::from_millis(req.wait_ms.clamp(1_000, 300_000));
    let summary = tokio::time::timeout(wait, run_session(opts))
        .await
        .ok()
        .and_then(|r| r.ok());
    let actions = log.lock().await.clone();
    Ok(Json(TaskResponse { summary, actions }))
}
