use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{json, Value};
use skyphone::adb::Adb;
use skyphone::auth::{refresh_credentials, save_credentials, AuthCredentials};

static ENV_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct EnvGuard(Vec<(&'static str, Option<String>)>);

impl EnvGuard {
    fn set(vars: &[(&'static str, String)]) -> Self {
        let saved = vars
            .iter()
            .map(|(k, _)| (*k, std::env::var(k).ok()))
            .collect();
        for (k, v) in vars {
            std::env::set_var(k, v);
        }
        Self(saved)
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        for (k, v) in self.0.drain(..) {
            match v {
                Some(val) => std::env::set_var(k, val),
                None => std::env::remove_var(k),
            }
        }
    }
}
use skyphone::scrcpy::ScrcpyConfig;
use skyphone::skydive::handshake::{create_session, SkydiveError};
use skyphone::skydive::{run_session, SessionOptions};
use tokio::sync::{mpsc, Mutex, Notify};
use webrtc::api::interceptor_registry::register_default_interceptors;
use webrtc::api::APIBuilder;
use webrtc::data_channel::RTCDataChannel;
use webrtc::interceptor::registry::Registry;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::rtp_transceiver::rtp_codec::RTPCodecType;

fn test_creds() -> AuthCredentials {
    AuthCredentials {
        access_token: "test-access-token".to_owned(),
        refresh_token: Some("test-refresh-token".to_owned()),
        account_id: "acct-test".to_owned(),
        expires_at: 4_102_444_800,
        plan_type: Some("promax".to_owned()),
    }
}

#[tokio::test]
async fn mock_sd_error_branches_and_header_contract() {
    let creds = test_creds();
    let app = Router::new()
        .route(
            "/forbidden",
            post(|| async { (StatusCode::FORBIDDEN, "forbidden") }),
        )
        .route(
            "/unauth",
            post(|| async { (StatusCode::UNAUTHORIZED, "unauthorized") }),
        )
        .route(
            "/boom",
            post(|| async { (StatusCode::INTERNAL_SERVER_ERROR, "boom") }),
        )
        .route(
            "/ok",
            post(|headers: HeaderMap, Json(body): Json<Value>| async move {
                assert_eq!(headers["authorization"], "Bearer test-access-token");
                assert_eq!(headers["chatgpt-account-id"], "acct-test");
                assert_eq!(headers["user-agent"], "Skydive/1.0 (macOS) SkydiveEvents/1");
                assert_eq!(headers["oai-client-version"], "26.1212.21740");
                assert_eq!(headers["x-skydive-preview"], "1");
                assert_eq!(body["session"]["type"], "skydive");
                assert_eq!(body["session"]["computer"]["platform"], "macos");
                assert_eq!(body["session"]["computer"]["reasoning_effort"], "low");
                assert_eq!(body["transport"]["type"], "webrtc");
                assert!(body["transport"]["sdp"].as_str().unwrap().contains("v=0"));
                (
                    StatusCode::CREATED,
                    Json(json!({"session":{"id":"sess-mock"},"transport":{"sdp":"v=0\r\n"}})),
                )
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let e403 = create_session(
        &client,
        &format!("{base}/forbidden"),
        &creds,
        "v=0",
        "macos",
        "low",
    )
    .await
    .unwrap_err();
    assert!(matches!(e403, SkydiveError::Forbidden(_)));
    assert!(e403.to_string().contains("Plus"));
    assert!(e403.to_string().contains("Pro"));

    let e401 = create_session(
        &client,
        &format!("{base}/unauth"),
        &creds,
        "v=0",
        "macos",
        "low",
    )
    .await
    .unwrap_err();
    assert!(matches!(e401, SkydiveError::Unauthorized));

    let e500 = create_session(
        &client,
        &format!("{base}/boom"),
        &creds,
        "v=0",
        "macos",
        "low",
    )
    .await
    .unwrap_err();
    assert!(matches!(e500, SkydiveError::Http { status: 500, .. }));

    let ok = create_session(
        &client,
        &format!("{base}/ok"),
        &creds,
        "v=0",
        "macos",
        "low",
    )
    .await
    .unwrap();
    assert_eq!(ok.session.id, "sess-mock");
}

const FAKE_ADB_SCRIPT: &str = r#"#!/usr/bin/env python3
import os, sys, time

state_dir = os.environ["FAKE_ADB_STATE_DIR"]
args = sys.argv[1:]
if args[0] == "-s":
    serial = args[1]
    args = args[2:]

def log(line):
    with open(os.path.join(state_dir, "events.log"), "a") as f:
        f.write(line + "\n")

if args[:2] == ["devices", "-l"]:
    print("List of devices attached")
    print("fake-serial\tdevice usb:1 product:test model:PHY110 device:emu")
elif args[0] == "shell" and "__BRAND__" in args[1]:
    print("__BRAND__\nOPPO\n__MODEL__\nPHY110\n__ANDROID__\n16\n__SIZE__\nPhysical size: 1440x3168\n__DENSITY__\nPhysical density: 640")
elif args[0] == "shell" and "getprop ro.product.brand" in args[1]:
    print("OPPO")
elif args[0] == "shell" and "__POWER__" in args[1]:
    print("__POWER__\nmWakefulness=Dozing\nDisplay Power: state=OFF\n__LOCK__\nisKeyguardShowing=false")
elif args[0] == "shell" and "__STAYAWAKE__" in args[1]:
    print("__STAYAWAKE__\n0\n__TIMEOUT__\n60000")
elif args[0] == "shell" and "settings put" in args[1]:
    log(f"restore_power {args[1]}")
elif args[0] == "shell" and "input keyevent 223" in args[1]:
    log("sleep_screen")
elif args[0] == "shell" and "wc -c" in args[1]:
    print("734514")
elif args[0] == "push":
    log("push")
elif args[0] == "forward" and args[1].startswith("tcp:"):
    with open(os.path.join(state_dir, "listener_port")) as f:
        port = f.read().strip()
    log(f"forward {port} {args[2]}")
    print(port)
elif args[:2] == ["forward", "--remove"]:
    log(f"remove {args[2]}")
elif args[0] == "shell" and "pidof app_process" in args[1]:
    log("kill_remote")
elif args[0] == "shell" and "scid=" in args[1] and "app_process" in args[1]:
    scid = [p for p in args[1].split() if p.startswith("scid=")][0]
    log(f"start {scid}")
    time.sleep(10)
"#;

fn spawn_fake_scrcpy_server(state_dir: &Path) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let state_dir = state_dir.to_path_buf();
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    std_listener.set_nonblocking(true).unwrap();
    let port = std_listener.local_addr().unwrap().port();
    std::fs::write(state_dir.join("listener_port"), port.to_string()).unwrap();
    tokio::spawn(async move {
        let listener = tokio::net::TcpListener::from_std(std_listener).unwrap();
        let Ok((mut video, _)) = listener.accept().await else {
            return;
        };
        let Ok((mut ctrl, _)) = listener.accept().await else {
            return;
        };
        let ctrl_dir = state_dir.clone();
        tokio::spawn(async move {
            let mut buf = vec![0u8; 4096];
            let mut all = Vec::new();
            while let Ok(n) = ctrl.read(&mut buf).await {
                if n == 0 {
                    break;
                }
                all.extend_from_slice(&buf[..n]);
            }
            let _ = std::fs::write(ctrl_dir.join("control.bin"), all);
        });
        let mut handshake = vec![0u8];
        let mut name = [0u8; 64];
        name[..9].copy_from_slice(b"FakePixel");
        handshake.extend_from_slice(&name);
        handshake.extend_from_slice(b"h264");
        if video.write_all(&handshake).await.is_err() {
            return;
        }
        let mut meta = Vec::new();
        meta.extend_from_slice(&((1u64 << 63) | 480).to_be_bytes());
        meta.extend_from_slice(&1056u32.to_be_bytes());
        let _ = video.write_all(&meta).await;
        let cfg = b"\x00\x00\x00\x01\x67\x42\x00\x1f\x00\x00\x00\x01\x68\xce\x06";
        let mut cfg_pkt = Vec::new();
        cfg_pkt.extend_from_slice(&(1u64 << 62).to_be_bytes());
        cfg_pkt.extend_from_slice(&(cfg.len() as u32).to_be_bytes());
        cfg_pkt.extend_from_slice(cfg);
        let _ = video.write_all(&cfg_pkt).await;
        let mut pts = 1000u64;
        for i in 0..400 {
            let is_idr = i % 10 == 0;
            let flags = if is_idr { (1u64 << 61) | pts } else { pts };
            let nal: &[u8] = if is_idr {
                b"\x00\x00\x00\x01\x65\x88\x84\x21"
            } else {
                b"\x00\x00\x00\x01\x41\x9a\x22"
            };
            let mut pkt = Vec::new();
            pkt.extend_from_slice(&flags.to_be_bytes());
            pkt.extend_from_slice(&(nal.len() as u32).to_be_bytes());
            pkt.extend_from_slice(nal);
            if video.write_all(&pkt).await.is_err() {
                return;
            }
            pts += 50_000;
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    });
}

fn write_fake_adb(dir: &Path) -> (Adb, PathBuf) {
    let state_dir = dir.join("state");
    std::fs::create_dir_all(&state_dir).unwrap();
    let script = dir.join("adb");
    std::fs::write(&script, FAKE_ADB_SCRIPT).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    (Adb::new(script), state_dir)
}

fn seed_scrcpy_cache(real_home: Option<&str>, dest: &Path) -> bool {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    let mut candidates = Vec::new();
    if let Ok(p) = std::env::var("SKYPHONE_SCRCPY_SERVER") {
        candidates.push(PathBuf::from(p));
    }
    if let Some(h) = real_home {
        candidates.push(PathBuf::from(h).join(".skyphone/bin/scrcpy-server-v5.1"));
    }
    candidates.push(PathBuf::from("/tmp/skydive-mumu/scrcpy-server"));
    for c in candidates {
        if let Ok(bytes) = std::fs::read(&c) {
            if skyphone::scrcpy::sha256_hex(&bytes) == skyphone::scrcpy::SCRCPY_SERVER_SHA256 {
                std::fs::write(dest, bytes).unwrap();
                return true;
            }
        }
    }
    false
}

#[tokio::test]
async fn handshake_failure_cleans_up_scrcpy_and_adb_forward() {
    let _serial = ENV_LOCK.lock().await;
    let real_home = std::env::var("HOME").ok();
    let tmp = tempfile::tempdir().unwrap();
    let (adb, state_dir) = write_fake_adb(tmp.path());
    let _env = EnvGuard::set(&[
        (
            "FAKE_ADB_STATE_DIR",
            state_dir.to_string_lossy().into_owned(),
        ),
        (
            "HOME",
            tmp.path().join("home").to_string_lossy().into_owned(),
        ),
        ("NO_PROXY", "127.0.0.1,localhost".to_owned()),
    ]);
    spawn_fake_scrcpy_server(&state_dir);

    let cached = tmp.path().join("home/.skyphone/bin/scrcpy-server-v5.1");
    if !seed_scrcpy_cache(real_home.as_deref(), &cached) {
        eprintln!("skipping cleanup integration test: no scrcpy-server binary cached");
        return;
    }

    let app = Router::new().route(
        "/realtime/sd",
        post(|| async { (StatusCode::FORBIDDEN, "forbidden") }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let sd_url = format!("http://{}/realtime/sd", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let auth_file = tmp.path().join("auth.json");
    save_credentials(&auth_file, &test_creds()).unwrap();

    let err = run_session(SessionOptions {
        adb,
        serial: "fake-serial".to_owned(),
        scrcpy: ScrcpyConfig::default(),
        platform: "macos".to_owned(),
        reasoning: "low".to_owned(),
        text: Some("tap".to_owned()),
        voice: false,
        interactive_stdin: false,
        sd_url,
        auth_file,
        action_log: None,
        secure_hint: true,
        restore_clipboard: true,
    })
    .await
    .unwrap_err();
    assert!(err.to_string().contains("403"), "unexpected error: {err}");

    tokio::time::sleep(Duration::from_millis(200)).await;
    let events = std::fs::read_to_string(state_dir.join("events.log")).unwrap();
    assert!(events.contains("forward "), "missing forward: {events}");
    assert!(
        events.contains("remove tcp:"),
        "missing forward removal: {events}"
    );
    assert!(
        events.contains("kill_remote"),
        "missing remote app_process kill: {events}"
    );
}

#[derive(Clone)]
struct LoopbackState {
    done: Arc<Notify>,
    received_ack: Arc<Mutex<Option<Value>>>,
    video_rtp_packets: Arc<Mutex<usize>>,
    audio_rtp_packets: Arc<Mutex<usize>>,
}

async fn webrtc_answerer(offer_sdp: String, state: LoopbackState) -> Result<String, String> {
    let mut m = skyphone::media::webrtc::configure_media_engine().map_err(|e| e.to_string())?;
    let mut reg = Registry::new();
    reg = register_default_interceptors(reg, &mut m).map_err(|e| e.to_string())?;
    let api = APIBuilder::new()
        .with_media_engine(m)
        .with_interceptor_registry(reg)
        .build();
    let pc = Arc::new(
        api.new_peer_connection(RTCConfiguration::default())
            .await
            .map_err(|e| e.to_string())?,
    );

    let (dc_tx, mut dc_rx) = mpsc::unbounded_channel::<Arc<RTCDataChannel>>();
    pc.on_data_channel(Box::new(move |dc| {
        assert_eq!(dc.label(), "skydive_v1");
        let dc_tx = dc_tx.clone();
        Box::pin(async move {
            let _ = dc_tx.send(dc);
        })
    }));

    let video_packets = Arc::clone(&state.video_rtp_packets);
    let audio_packets = Arc::clone(&state.audio_rtp_packets);
    pc.on_track(Box::new(move |track, _, _| {
        let video_packets = Arc::clone(&video_packets);
        let audio_packets = Arc::clone(&audio_packets);
        tokio::spawn(async move {
            let is_video = track.kind() == RTPCodecType::Video;
            let mut buf = vec![0u8; 1500];
            while track.read(&mut buf).await.is_ok() {
                if is_video {
                    *video_packets.lock().await += 1;
                } else {
                    *audio_packets.lock().await += 1;
                }
            }
        });
        Box::pin(async move {})
    }));

    pc.set_remote_description(
        webrtc::peer_connection::sdp::session_description::RTCSessionDescription::offer(offer_sdp)
            .map_err(|e| e.to_string())?,
    )
    .await
    .map_err(|e| e.to_string())?;
    let answer = pc.create_answer(None).await.map_err(|e| e.to_string())?;
    let mut gather = pc.gathering_complete_promise().await;
    pc.set_local_description(answer)
        .await
        .map_err(|e| e.to_string())?;
    let _ = tokio::time::timeout(Duration::from_secs(3), gather.recv()).await;
    let sdp = pc.local_description().await.unwrap().sdp;

    tokio::spawn(async move {
        let Some(dc) = dc_rx.recv().await else { return };
        let (open_tx, mut open_rx) = mpsc::unbounded_channel::<()>();
        dc.on_open(Box::new(move || {
            let open_tx = open_tx.clone();
            Box::pin(async move {
                let _ = open_tx.send(());
            })
        }));
        let (ack_tx, mut ack_rx) = mpsc::unbounded_channel::<Value>();
        let dc_for_cmds = Arc::clone(&dc);
        dc.on_message(Box::new(move |msg| {
            let ack_tx = ack_tx.clone();
            let dc = Arc::clone(&dc_for_cmds);
            Box::pin(async move {
                let v: Value = serde_json::from_slice(&msg.data).unwrap();
                match v["type"].as_str() {
                    Some("input.text.append") => {
                        assert_eq!(v["text"], "Tap the button");
                        assert_eq!(v["source"], "typed");
                        let cmd = json!({
                            "type": "computer.commands",
                            "batch_seq": 7,
                            "updates": [
                                {"op":"ready","command_id":"cmd_move","command":{"type":"computer.move","x":{"absolute":100},"y":{"absolute":200}}},
                                {"op":"ready","command_id":"cmd_click","command":{"type":"computer.click","button":"left"}}
                            ]
                        });
                        let _ = dc.send_text(cmd.to_string()).await;
                    }
                    Some("computer.command.results") => {
                        let _ = ack_tx.send(v);
                    }
                    _ => {}
                }
            })
        }));
        if open_rx.recv().await.is_some() {
            let _ = dc
                .send_text(
                    json!({"type":"session.created","session":{"id":"sess-loop"}}).to_string(),
                )
                .await;
        }
        if let Some(ack) = tokio::time::timeout(Duration::from_secs(8), ack_rx.recv())
            .await
            .ok()
            .flatten()
        {
            *state.received_ack.lock().await = Some(ack);
            tokio::time::sleep(Duration::from_millis(500)).await;
            let _ = dc.send_text(json!({"type":"closed"}).to_string()).await;
            tokio::time::sleep(Duration::from_millis(200)).await;
            state.done.notify_waiters();
        }
        let _ = pc.close().await;
    });
    Ok(sdp)
}

#[tokio::test]
async fn full_webrtc_loopback_streams_video_audio_and_acks_commands() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter("skyphone=info,webrtc=warn")
        .with_test_writer()
        .try_init();
    let _serial = ENV_LOCK.lock().await;
    let real_home = std::env::var("HOME").ok();
    let tmp = tempfile::tempdir().unwrap();
    let (adb, state_dir) = write_fake_adb(tmp.path());
    let _env = EnvGuard::set(&[
        (
            "FAKE_ADB_STATE_DIR",
            state_dir.to_string_lossy().into_owned(),
        ),
        (
            "HOME",
            tmp.path().join("home").to_string_lossy().into_owned(),
        ),
        ("NO_PROXY", "127.0.0.1,localhost".to_owned()),
    ]);
    spawn_fake_scrcpy_server(&state_dir);

    let cached = tmp.path().join("home/.skyphone/bin/scrcpy-server-v5.1");
    if !seed_scrcpy_cache(real_home.as_deref(), &cached) {
        eprintln!("skipping loopback integration test: no scrcpy-server binary cached");
        return;
    }

    let lb = LoopbackState {
        done: Arc::new(Notify::new()),
        received_ack: Arc::new(Mutex::new(None)),
        video_rtp_packets: Arc::new(Mutex::new(0)),
        audio_rtp_packets: Arc::new(Mutex::new(0)),
    };
    let app = Router::new().route(
        "/realtime/sd",
        post({
            let lb = lb.clone();
            move |Json(body): Json<Value>| {
                let lb = lb.clone();
                async move {
                    let offer = body["transport"]["sdp"].as_str().unwrap().to_owned();
                    assert!(offer.contains("H264/90000"));
                    assert!(offer.contains("packetization-mode=1"));
                    assert!(offer.contains("opus/48000/2"));
                    assert!(offer.contains("m=application"));
                    match webrtc_answerer(offer, lb).await {
                        Ok(sdp) => (
                            StatusCode::CREATED,
                            Json(json!({"session":{"id":"sess-loop"},"transport":{"sdp":sdp}})),
                        ),
                        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"err": e}))),
                    }
                }
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let sd_url = format!("http://{}/realtime/sd", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let auth_file = tmp.path().join("auth.json");
    save_credentials(&auth_file, &test_creds()).unwrap();

    let summary = tokio::time::timeout(
        Duration::from_secs(15),
        run_session(SessionOptions {
            adb,
            serial: "fake-serial".to_owned(),
            scrcpy: ScrcpyConfig::default(),
            platform: "macos".to_owned(),
            reasoning: "low".to_owned(),
            text: Some("Tap the button".to_owned()),
            voice: false,
            interactive_stdin: false,
            sd_url,
            auth_file,
            action_log: None,
            secure_hint: true,
            restore_clipboard: true,
        }),
    )
    .await
    .expect("loopback timed out")
    .expect("session failed");

    assert_eq!(summary.stop_reason, "server_closed");
    assert_eq!((summary.video_width, summary.video_height), (480, 1056));
    assert!(summary.actions_executed >= 2);
    let ack = lb
        .received_ack
        .lock()
        .await
        .clone()
        .expect("no ack received");
    assert_eq!(ack["type"], "computer.command.results");
    assert!(ack.get("batch_seq").is_none());
    let results = ack["results"].as_array().unwrap();
    assert_eq!(results.len(), 2);
    assert!(results[0]["timestamp"].is_number());
    assert!(results[0].get("timestamp_ms").is_none());
    assert!(
        *lb.video_rtp_packets.lock().await > 0,
        "no H.264 RTP packets received"
    );
    assert!(
        *lb.audio_rtp_packets.lock().await > 0,
        "no Opus RTP packets received"
    );

    let mut ctrl_bytes = Vec::new();
    for _ in 0..20 {
        if let Ok(b) = std::fs::read(state_dir.join("control.bin")) {
            if b.len() >= 64 {
                ctrl_bytes = b;
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(
        ctrl_bytes.len() >= 96,
        "expected wake + touch down/up + power-off packets"
    );
    let down = &ctrl_bytes[ctrl_bytes.len() - 66..ctrl_bytes.len() - 34];
    let up = &ctrl_bytes[ctrl_bytes.len() - 34..ctrl_bytes.len() - 2];
    assert_eq!((down[0], down[1]), (2, 0));
    assert_eq!((up[0], up[1]), (2, 1));

    assert_eq!(
        &ctrl_bytes[..2],
        &[0, 0],
        "first control packet should be KEYCODE_WAKEUP down"
    );
    assert_eq!(&ctrl_bytes[2..6], &224u32.to_be_bytes());
    assert_eq!(
        &ctrl_bytes[ctrl_bytes.len() - 2..],
        &[10, 0],
        "last control packet should restore display power off"
    );

    let events = std::fs::read_to_string(state_dir.join("events.log")).unwrap();
    assert!(events.contains("remove tcp:"));
    assert!(events.contains("kill_remote"));
    assert!(events.contains("restore_power"));
    assert!(events.contains("sleep_screen"));
}

#[tokio::test]
async fn oauth_refresh_against_mock_server() {
    let _serial = ENV_LOCK.lock().await;
    let _env = EnvGuard::set(&[("NO_PROXY", "127.0.0.1,localhost".to_owned())]);
    let app = Router::new().route(
        "/token",
        post(|body: String| async move {
            assert!(body.contains("client_id=app_EMoamEEZ73f0CkXaXp7hrann"));
            assert!(body.contains("grant_type=refresh_token"));
            assert!(body.contains("refresh_token=old-refresh"));
            let header = base64::Engine::encode(
                &base64::engine::general_purpose::URL_SAFE_NO_PAD,
                br#"{"alg":"RS256"}"#,
            );
            let payload = base64::Engine::encode(
                &base64::engine::general_purpose::URL_SAFE_NO_PAD,
                br#"{"https://api.openai.com/auth":{"chatgpt_account_id":"acct-oauth","chatgpt_plan_type":"pro"}}"#,
            );
            Json(json!({
                "access_token": format!("{header}.{payload}.sig"),
                "refresh_token": "new-refresh",
                "expires_in": 3600
            }))
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let tmp = tempfile::tempdir().unwrap();
    let auth_file = tmp.path().join("skyphone").join("auth.json");
    let creds = refresh_credentials(
        &auth_file,
        &AuthCredentials {
            access_token: "expired".to_owned(),
            refresh_token: Some("old-refresh".to_owned()),
            account_id: "acct-oauth".to_owned(),
            expires_at: 1,
            plan_type: None,
        },
        &format!("http://{addr}/token"),
    )
    .await
    .unwrap();
    assert_eq!(creds.account_id, "acct-oauth");
    assert_eq!(creds.plan_type.as_deref(), Some("pro"));
    assert_eq!(creds.refresh_token.as_deref(), Some("new-refresh"));
}
