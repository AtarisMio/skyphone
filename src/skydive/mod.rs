pub mod events;
pub mod handshake;

use std::io::IsTerminal;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use bytes::Bytes;
use serde::Serialize;
use tokio::sync::{mpsc, Mutex, Notify};
use webrtc::media::Sample;
use webrtc::peer_connection::peer_connection_state::RTCPeerConnectionState;
use webrtc::rtp_transceiver::rtp_codec::RTPCodecType;

use crate::adb::Adb;
use crate::auth::{ensure_valid_credentials, DEFAULT_TOKEN_URL};
use crate::geometry::{compute_stream_size, GeometrySnapshot, GeometryTracker};
use crate::media::audio::{MicrophoneCapture, OpusVoipEncoder};
use crate::media::h264::H264ConfigCache;
use crate::media::webrtc::create_peer_and_offer;
use crate::scrcpy::control::ActionExecutor;
use crate::scrcpy::protocol::{read_video_packet, VideoPacket};
use crate::scrcpy::{start_scrcpy, ScrcpyConfig, ScrcpySession};

use self::events::{
    build_command_results, build_input_text_append, unix_millis_f64, CommandResult,
    ComputerCommand, ServerEvent,
};
use self::handshake::create_session;

#[derive(Debug, Clone, Serialize)]
pub struct ActionLogEntry {
    pub command_id: String,
    pub command_type: String,
    pub status: String,
    pub timestamp_ms: f64,
}

#[derive(Debug, Clone)]
pub struct SessionOptions {
    pub adb: Adb,
    pub serial: String,
    pub scrcpy: ScrcpyConfig,
    pub platform: String,
    pub reasoning: String,
    pub text: Option<String>,
    pub voice: bool,
    pub interactive_stdin: bool,
    pub sd_url: String,
    pub auth_file: PathBuf,
    pub action_log: Option<Arc<Mutex<Vec<ActionLogEntry>>>>,
    pub secure_hint: bool,
    pub restore_clipboard: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SessionSummary {
    pub session_id: Option<String>,
    pub video_width: u32,
    pub video_height: u32,
    pub frames_received: u64,
    pub actions_executed: u64,
    pub stop_reason: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct DryRunReport {
    pub serial: String,
    pub device_name: String,
    pub video_width: u32,
    pub video_height: u32,
    pub frames: u64,
    pub elapsed_secs: f64,
    pub fps: f64,
    pub nudged_screen: bool,
}

struct VideoFeed {
    latest: Option<(Bytes, Duration)>,
    seq: u64,
    last_pts_us: Option<u64>,
    cache: H264ConfigCache,
    blank_detector: crate::adapt::BlankStreamDetector,
    frame_count: u64,
    keyframe_count: u64,
}

impl VideoFeed {
    fn new() -> Self {
        Self {
            latest: None,
            seq: 0,
            last_pts_us: None,
            cache: H264ConfigCache::default(),
            blank_detector: crate::adapt::BlankStreamDetector::default(),
            frame_count: 0,
            keyframe_count: 0,
        }
    }
}

struct SharedVideo {
    feed: Mutex<VideoFeed>,
    notify: Notify,
    eof: AtomicBool,
    force_seq: AtomicU64,
}

#[derive(Clone, Default)]
struct StopReason(Arc<std::sync::Mutex<Option<String>>>);

impl StopReason {
    fn set(&self, reason: impl Into<String>) {
        let mut guard = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if guard.is_none() {
            *guard = Some(reason.into());
        }
    }

    fn get(&self) -> String {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
            .unwrap_or_else(|| "shutdown".to_owned())
    }
}

fn spawn_video_reader(
    mut session_video: tokio::net::TcpStream,
    geometry: Arc<GeometryTracker>,
    fps: u32,
    secure_hint: bool,
) -> Arc<SharedVideo> {
    let shared = Arc::new(SharedVideo {
        feed: Mutex::new(VideoFeed::new()),
        notify: Notify::new(),
        eof: AtomicBool::new(false),
        force_seq: AtomicU64::new(0),
    });
    let shared_task = Arc::clone(&shared);
    let default_dur = Duration::from_secs_f64(1.0 / fps.max(1) as f64);
    tokio::spawn(async move {
        loop {
            match read_video_packet(&mut session_video).await {
                Ok(Some(VideoPacket::StreamMeta { width, height })) => {
                    tracing::info!("scrcpy stream metadata: {width}x{height}");
                    let prev = geometry.load();
                    let changed = prev.rotation_epoch > 0
                        && (prev.video_w != width || prev.video_h != height);
                    geometry.update_video_size(width, height);
                    let mut feed = shared_task.feed.lock().await;
                    if changed {
                        feed.cache.reset();
                        feed.last_pts_us = None;
                        feed.blank_detector.reset();
                    }
                    shared_task.notify.notify_waiters();
                }
                Ok(Some(VideoPacket::CodecConfig { data })) => {
                    tracing::debug!("scrcpy codec config: {} bytes", data.len());
                    let mut feed = shared_task.feed.lock().await;
                    feed.cache.set_config(data);
                }
                Ok(Some(VideoPacket::Frame {
                    keyframe,
                    pts_us,
                    data,
                })) => {
                    let mut feed = shared_task.feed.lock().await;
                    let dur = match feed.last_pts_us {
                        Some(prev) if pts_us > prev => Duration::from_micros(pts_us - prev),
                        _ => default_dur,
                    };
                    feed.last_pts_us = Some(pts_us);
                    if secure_hint {
                        if let Some(warn) = feed.blank_detector.observe(data.len(), keyframe) {
                            tracing::warn!("{warn}");
                            eprintln!("Warning: {warn}");
                        }
                    }
                    if feed.frame_count == 0 {
                        tracing::debug!(
                            "first scrcpy frame: keyframe={keyframe} bytes={} cache_ready={}",
                            data.len(),
                            feed.cache.ready()
                        );
                    }
                    if let Some(prepared) = feed.cache.prepare_frame(keyframe, &data) {
                        if keyframe {
                            feed.keyframe_count += 1;
                        }
                        feed.frame_count += 1;
                        feed.latest = Some((prepared, dur));
                        feed.seq += 1;
                        drop(feed);
                        shared_task.notify.notify_waiters();
                    }
                }
                Ok(None) => {
                    tracing::info!("scrcpy video stream reached EOF");
                    break;
                }
                Err(e) => {
                    tracing::warn!("scrcpy video reader error: {e}");
                    break;
                }
            }
        }
        shared_task.eof.store(true, Ordering::SeqCst);
        shared_task.notify.notify_waiters();
    });
    shared
}

pub async fn dry_run_device(
    adb: &Adb,
    serial: &str,
    scrcpy_cfg: ScrcpyConfig,
    duration_secs: f64,
) -> Result<DryRunReport> {
    let info = adb.device_info(serial, scrcpy_cfg.max_long_edge).await?;
    let (est_w, est_h) = info
        .size
        .effective()
        .map(|(w, h)| compute_stream_size(w, h, scrcpy_cfg.max_long_edge))
        .unwrap_or((480, 1056));
    let geometry = GeometryTracker::new(GeometrySnapshot::passthrough(est_w, est_h));
    let screen = adb
        .screen_state(serial)
        .await
        .unwrap_or(crate::adapt::ScreenState {
            wakefulness: crate::adapt::Wakefulness::Unknown,
            display_on: true,
            locked: false,
        });
    let power_snap = adb.power_settings_snapshot(serial).await.ok();
    let session = start_scrcpy(adb, serial, scrcpy_cfg).await?;
    let ScrcpySession {
        mut guard,
        handshake,
        video,
        control,
    } = session;
    guard.power_snapshot = power_snap;
    let mut executor = ActionExecutor::new(control.clone(), Arc::clone(&geometry));
    if !screen.is_awake() {
        println!("Screen was off; sending KEYCODE_WAKEUP(224).");
        guard.woke_display = true;
        let _ = executor.control_wake_screen();
    }
    if screen.locked {
        println!(
            "Notice: device lock screen is active. Please unlock your phone manually; skyphone never attempts to bypass lock screens."
        );
    }
    let shared_video = spawn_video_reader(video, Arc::clone(&geometry), scrcpy_cfg.fps, true);
    let mut sigterm = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .context("failed to install SIGTERM handler")?;

    let wait_first_frame = async {
        let mut woke_display = screen.is_awake();
        let last_wake = Instant::now();
        loop {
            let notified = shared_video.notify.notified();
            let has_frame = shared_video.feed.lock().await.frame_count >= 1;
            if has_frame && geometry.load().rotation_epoch > 0 {
                return Ok(true);
            }
            if !woke_display && last_wake.elapsed() >= Duration::from_millis(2500) {
                tracing::info!(
                    "no video frame yet; sending KEYCODE_WAKEUP(224) and requesting keyframe"
                );
                let _ = executor.control_wake_screen();
                woke_display = true;
            }
            if shared_video.eof.load(Ordering::SeqCst) {
                anyhow::bail!("scrcpy stream closed before delivering a video frame");
            }
            tokio::select! {
                _ = tokio::signal::ctrl_c() => return Ok(false),
                _ = sigterm.recv() => return Ok(false),
                _ = notified => {}
                _ = tokio::time::sleep(Duration::from_millis(200)) => {}
            }
        }
    };
    match tokio::time::timeout(Duration::from_secs(10), wait_first_frame).await {
        Ok(Ok(true)) => {}
        Ok(Ok(false)) => {
            guard.cleanup().await;
            anyhow::bail!("dry-run interrupted before first frame (cleaned up)");
        }
        Ok(Err(e)) => {
            guard.cleanup().await;
            return Err(e);
        }
        Err(_) => {
            guard.cleanup().await;
            anyhow::bail!("timed out waiting for scrcpy stream metadata and first frame");
        }
    }

    let snap = geometry.load();
    let (mut video_width, mut video_height) = (snap.video_w, snap.video_h);
    println!(
        "Connected to {serial} ({}): negotiated video {video_width}x{video_height}",
        handshake.device_name
    );

    let measure_secs = duration_secs.clamp(1.0, 30.0);
    let mut nudged = false;
    let mut measured_frames = 0u64;
    let mut elapsed = 0.0;
    let mut interrupted = false;

    for pass in 0..2 {
        let t0 = Instant::now();
        let start_frames = shared_video.feed.lock().await.frame_count;
        let sleep = tokio::time::sleep(Duration::from_secs_f64(measure_secs));
        tokio::pin!(sleep);
        let wait_window = async {
            loop {
                let notified = shared_video.notify.notified();
                if shared_video.eof.load(Ordering::SeqCst) {
                    return false;
                }
                tokio::select! {
                    _ = &mut sleep => return false,
                    _ = tokio::signal::ctrl_c() => return true,
                    _ = sigterm.recv() => return true,
                    _ = notified => {}
                }
            }
        };
        interrupted = wait_window.await;
        let secs = t0.elapsed().as_secs_f64();
        let end_frames = shared_video.feed.lock().await.frame_count;
        let frames_this_pass = end_frames.saturating_sub(start_frames);
        let fps = frames_this_pass as f64 / secs.max(0.001);
        measured_frames = frames_this_pass;
        elapsed = secs;
        if interrupted || fps >= 15.0 || pass == 1 {
            break;
        }
        if screen.locked {
            tracing::info!(
                "screen static ({fps:.1} fps) while locked; requesting keyframe without touching lock screen"
            );
            let _ = executor.request_keyframe();
            break;
        }
        tracing::info!(
            "screen static ({fps:.1} fps); pressing HOME and performing reversible swipe to measure live capture"
        );
        nudged = true;
        nudge_home_screen(&mut executor, &geometry).await;
    }

    let final_snap = geometry.load();
    video_width = final_snap.video_w;
    video_height = final_snap.video_h;
    guard.cleanup().await;
    let fps = measured_frames as f64 / elapsed.max(0.001);
    let report = DryRunReport {
        serial: serial.to_owned(),
        device_name: handshake.device_name,
        video_width,
        video_height,
        frames: measured_frames,
        elapsed_secs: elapsed,
        fps,
        nudged_screen: nudged,
    };
    println!(
        "Captured {} frames in {:.2}s ({:.2} fps) at {}x{}{}; cleaned up scrcpy and adb forward.",
        report.frames,
        report.elapsed_secs,
        report.fps,
        report.video_width,
        report.video_height,
        if interrupted { " (interrupted)" } else { "" }
    );
    Ok(report)
}

async fn nudge_home_screen(executor: &mut ActionExecutor, geometry: &GeometryTracker) {
    let _ = executor.control_wake_screen();
    tokio::time::sleep(Duration::from_millis(400)).await;
    let _ = executor.execute(&ComputerCommand::Press {
        key: Some("home".to_owned()),
        name: None,
    });
    tokio::time::sleep(Duration::from_millis(400)).await;
    let s = geometry.load();
    let y = s.wire_h as f64 * 0.85;
    let x_left = s.wire_w as f64 * 0.30;
    let x_right = s.wire_w as f64 * 0.42;
    let _ = executor.execute(&ComputerCommand::Move {
        x: events::Coord::Absolute { absolute: x_left },
        y: events::Coord::Absolute { absolute: y },
    });
    let _ = executor.execute(&ComputerCommand::Drag { x: None, y: None });
    for i in 1..=8 {
        let x = x_left + (x_right - x_left) * (i as f64 / 8.0);
        let _ = executor.execute(&ComputerCommand::Move {
            x: events::Coord::Absolute { absolute: x },
            y: events::Coord::Absolute { absolute: y },
        });
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    for i in 1..=8 {
        let x = x_right - (x_right - x_left) * (i as f64 / 8.0);
        let _ = executor.execute(&ComputerCommand::Move {
            x: events::Coord::Absolute { absolute: x },
            y: events::Coord::Absolute { absolute: y },
        });
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let _ = executor.execute(&ComputerCommand::Release);
    tokio::time::sleep(Duration::from_millis(250)).await;
}

pub async fn run_session(opts: SessionOptions) -> Result<SessionSummary> {
    let info = opts
        .adb
        .device_info(&opts.serial, opts.scrcpy.max_long_edge)
        .await?;
    let (est_w, est_h) = info
        .size
        .effective()
        .map(|(w, h)| compute_stream_size(w, h, opts.scrcpy.max_long_edge))
        .unwrap_or((480, 1056));
    let geometry = GeometryTracker::new(GeometrySnapshot::passthrough(est_w, est_h));

    let creds = ensure_valid_credentials(&opts.auth_file, DEFAULT_TOKEN_URL).await?;
    let screen = opts
        .adb
        .screen_state(&opts.serial)
        .await
        .unwrap_or(crate::adapt::ScreenState {
            wakefulness: crate::adapt::Wakefulness::Unknown,
            display_on: true,
            locked: false,
        });
    let power_snap = opts.adb.power_settings_snapshot(&opts.serial).await.ok();
    let session = start_scrcpy(&opts.adb, &opts.serial, opts.scrcpy).await?;
    let ScrcpySession {
        mut guard,
        handshake: _,
        video,
        control,
    } = session;
    guard.power_snapshot = power_snap;
    if !screen.is_awake() {
        println!("Screen was off; sending KEYCODE_WAKEUP(224).");
        guard.woke_display = true;
        let _ = control.wake_screen();
    }
    if screen.locked {
        println!(
            "Notice: device lock screen is active. Please unlock your phone manually; skyphone never attempts to bypass lock screens."
        );
    }
    let shared_video = spawn_video_reader(
        video,
        Arc::clone(&geometry),
        opts.scrcpy.fps,
        opts.secure_hint,
    );

    let result = run_bridge(
        &opts,
        &creds,
        &control,
        geometry,
        shared_video,
        &info.brand,
        screen.is_awake(),
    )
    .await;
    guard.cleanup().await;
    result
}

async fn run_bridge(
    opts: &SessionOptions,
    creds: &crate::auth::AuthCredentials,
    control: &crate::scrcpy::control::ControlHandle,
    geometry: Arc<GeometryTracker>,
    shared_video: Arc<SharedVideo>,
    brand: &str,
    screen_awake: bool,
) -> Result<SessionSummary> {
    let executor = ActionExecutor::with_options(
        control.clone(),
        Arc::clone(&geometry),
        opts.restore_clipboard,
    );
    executor.request_keyframe()?;
    {
        let wake_control = control.clone();
        let wake_video = Arc::clone(&shared_video);
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(2000)).await;
            if wake_video.feed.lock().await.frame_count == 0 {
                tracing::info!("no video frame after 2s; sending KEYCODE_WAKEUP(224)");
                let _ = wake_control.wake_screen();
            }
        });
    }
    let mut input_watchdog = crate::adapt::InputWatchdog::default();
    let mut watchdog_tick = tokio::time::interval(Duration::from_millis(500));
    watchdog_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    let (peer, offer_sdp) = create_peer_and_offer().await?;
    let dc_open = Arc::new(Notify::new());
    let session_created = Arc::new(Notify::new());
    let stop_notify = Arc::new(Notify::new());
    let stop_reason = StopReason::default();
    let actions_executed = Arc::new(AtomicU64::new(0));

    {
        let dc_open = Arc::clone(&dc_open);
        peer.data_channel.on_open(Box::new(move || {
            let dc_open = Arc::clone(&dc_open);
            Box::pin(async move {
                tracing::info!("skydive_v1 data channel open");
                dc_open.notify_waiters();
            })
        }));
    }

    let executor_handle = Arc::new(tokio::sync::Mutex::new(executor));
    {
        let stop_notify = Arc::clone(&stop_notify);
        let stop_reason = stop_reason.clone();
        peer.pc
            .on_peer_connection_state_change(Box::new(move |state| {
                let stop_notify = Arc::clone(&stop_notify);
                let stop_reason = stop_reason.clone();
                Box::pin(async move {
                    tracing::info!("WebRTC peer connection state: {state}");
                    if matches!(
                        state,
                        RTCPeerConnectionState::Failed | RTCPeerConnectionState::Closed
                    ) {
                        stop_reason.set(format!("peer_{state}"));
                        stop_notify.notify_waiters();
                    }
                })
            }));
    }

    peer.pc
        .on_track(Box::new(move |track, _receiver, _transceiver| {
            tokio::spawn(async move {
                let mut buf = vec![0u8; 1500];
                while track.read(&mut buf).await.is_ok() {}
            });
            Box::pin(async move {})
        }));

    let http_client = crate::http::build_http_client()?;
    let hs = match create_session(
        &http_client,
        &opts.sd_url,
        creds,
        &offer_sdp,
        &opts.platform,
        &opts.reasoning,
    )
    .await
    {
        Ok(hs) => hs,
        Err(e) => {
            let _ = peer.pc.close().await;
            return Err(anyhow::anyhow!("{e}"));
        }
    };
    let session_id = hs.session.id.clone();
    tracing::info!("Skydive session created: {session_id}");
    println!(
        "Connected to Skydive session {session_id} (reasoning={})",
        opts.reasoning
    );

    if let Err(e) = peer.apply_answer(&hs.transport.sdp).await {
        let _ = peer.pc.close().await;
        return Err(e);
    }

    for sender in peer.pc.get_senders().await {
        if let Some(track) = sender.track().await {
            if track.kind() == RTPCodecType::Video {
                let ex = Arc::clone(&executor_handle);
                peer.spawn_rtcp_keyframe_listener(sender, move || {
                    if let Ok(guard) = ex.try_lock() {
                        let _ = guard.request_keyframe();
                    }
                });
            }
        }
    }

    let (dc_msg_tx, mut dc_msg_rx) = mpsc::unbounded_channel::<String>();
    {
        let dc_msg_tx = dc_msg_tx.clone();
        peer.data_channel.on_message(Box::new(move |msg| {
            let dc_msg_tx = dc_msg_tx.clone();
            Box::pin(async move {
                if !msg.is_string {
                    return;
                }
                if let Ok(text) = String::from_utf8(msg.data.to_vec()) {
                    let _ = dc_msg_tx.send(text);
                }
            })
        }));
    }

    // Video sender + static-screen keepalive (~5 fps).
    let video_track = Arc::clone(&peer.video_track);
    let pc_for_video = Arc::clone(&peer.pc);
    let shared_video_sender = Arc::clone(&shared_video);
    let video_task = tokio::spawn(async move {
        let mut last_sent_seq = 0u64;
        let mut last_force = 0u64;
        loop {
            if pc_for_video.connection_state() != RTCPeerConnectionState::Connected {
                if shared_video_sender.eof.load(Ordering::SeqCst) {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
                continue;
            }
            let notified = shared_video_sender.notify.notified();
            let force = shared_video_sender.force_seq.load(Ordering::SeqCst);
            let next = {
                let feed = shared_video_sender.feed.lock().await;
                if feed.seq != last_sent_seq {
                    feed.latest.clone().map(|(data, dur)| (data, dur, feed.seq))
                } else if last_sent_seq > 0 && force != last_force {
                    feed.latest
                        .clone()
                        .map(|(data, _)| (data, Duration::from_millis(50), last_sent_seq))
                } else if last_sent_seq > 0 {
                    feed.latest
                        .clone()
                        .map(|(data, _)| (data, Duration::from_millis(200), last_sent_seq))
                } else {
                    None
                }
            };
            if let Some((data, dur, seq)) = next {
                let sample = Sample {
                    data,
                    duration: dur,
                    ..Default::default()
                };
                if let Err(e) = video_track.write_sample(&sample).await {
                    tracing::debug!("video write_sample: {e}");
                } else {
                    last_sent_seq = seq;
                    last_force = force;
                }
            }
            if shared_video_sender.eof.load(Ordering::SeqCst) {
                break;
            }
            let _ = tokio::time::timeout(Duration::from_millis(200), notified).await;
        }
    });

    // Audio track: microphone when requested, otherwise Opus silence.
    let (audio_tx, mut audio_rx) = mpsc::unbounded_channel::<Bytes>();
    let mut _mic = None;
    if opts.voice {
        match MicrophoneCapture::start(audio_tx.clone()) {
            Ok(mic) => {
                println!("Voice input active. Speak to control your phone (Ctrl+C to stop).");
                _mic = Some(mic);
            }
            Err(e) => {
                tracing::warn!("{e}");
                eprintln!("Warning: {e}");
                if opts.text.is_none() && !opts.interactive_stdin {
                    let _ = peer.pc.close().await;
                    video_task.abort();
                    return Err(e);
                }
            }
        }
    }
    let audio_track = Arc::clone(&peer.audio_track);
    let voice_enabled = _mic.is_some();
    let audio_task = tokio::spawn(async move {
        let mut encoder = match OpusVoipEncoder::new() {
            Ok(e) => Some(e),
            Err(e) => {
                tracing::warn!("failed to init Opus encoder in audio task: {e}");
                None
            }
        };
        let mut tick = tokio::time::interval(Duration::from_millis(20));
        loop {
            tokio::select! {
                Some(pkt) = audio_rx.recv(), if voice_enabled => {
                    let sample = Sample {
                        data: pkt,
                        duration: Duration::from_millis(20),
                        ..Default::default()
                    };
                    if let Err(e) = audio_track.write_sample(&sample).await {
                        tracing::debug!("audio write_sample: {e}");
                    }
                }
                _ = tick.tick(), if !voice_enabled => {
                    if let Some(enc) = encoder.as_mut() {
                        if let Ok(pkt) = enc.encode_silence() {
                            let sample = Sample {
                                data: pkt,
                                duration: Duration::from_millis(20),
                                ..Default::default()
                            };
                            if let Err(e) = audio_track.write_sample(&sample).await {
                                tracing::debug!("audio silence write_sample: {e}");
                            }
                        }
                    }
                }
            }
        }
    });

    // Optional interactive stdin text input.
    let dc_stdin = Arc::clone(&peer.data_channel);
    let rt_handle = tokio::runtime::Handle::current();
    let stdin_task = if opts.interactive_stdin && std::io::stdin().is_terminal() {
        println!("Type instructions and press Enter (Ctrl+C to stop).");
        Some(tokio::task::spawn_blocking(move || {
            use std::io::BufRead;
            let stdin = std::io::stdin();
            let rt = rt_handle;
            for line in stdin.lock().lines() {
                let Ok(line) = line else { break };
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let payload = build_input_text_append(trimmed).to_string();
                let dc = Arc::clone(&dc_stdin);
                if rt
                    .block_on(async move { dc.send_text(payload).await })
                    .is_err()
                {
                    break;
                }
            }
        }))
    } else {
        None
    };

    let mut sigterm = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .context("failed to install SIGTERM handler")?;
    let mut text_sent = false;
    let mut got_created = false;

    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                tracing::info!("received SIGINT; shutting down");
                stop_reason.set("sigint");
                break;
            }
            _ = sigterm.recv() => {
                tracing::info!("received SIGTERM; shutting down");
                stop_reason.set("sigterm");
                break;
            }
            _ = stop_notify.notified() => {
                break;
            }
            maybe_msg = dc_msg_rx.recv() => {
                let Some(raw) = maybe_msg else { break };
                let event = ServerEvent::parse(&raw)?;
                match event {
                    ServerEvent::SessionCreated(v) => {
                        got_created = true;
                        tracing::info!("event session.created: {}", summarize_session(&v));
                        session_created.notify_waiters();
                        let _ = executor_handle.lock().await.request_keyframe();
                        shared_video.force_seq.fetch_add(1, Ordering::SeqCst);
                        shared_video.notify.notify_waiters();
                        if !text_sent {
                            if let Some(prompt) = &opts.text {
                                let payload = build_input_text_append(prompt).to_string();
                                peer.data_channel.send_text(payload).await?;
                                text_sent = true;
                                println!("Sent instruction: {prompt}");
                            }
                        }
                    }
                    ServerEvent::InputAccepted(_) => {
                        tracing::info!("event input.accepted");
                    }
                    ServerEvent::ComputerCommands { batch_seq, updates } => {
                        tracing::debug!("event computer.commands batch_seq={batch_seq:?} count={}", updates.len());
                        let mut results = Vec::with_capacity(updates.len());
                        for u in updates {
                            let cmd_type = command_type_name(&u.command);
                            let ts = unix_millis_f64();
                            let status = {
                                let mut ex = executor_handle.lock().await;
                                ex.execute(&u.command)
                            };
                            let entry = match status {
                                Ok(()) => {
                                    if !matches!(u.command, ComputerCommand::Move { .. }) {
                                        println!("[action] {cmd_type}");
                                    }
                                    if matches!(
                                        u.command,
                                        ComputerCommand::Click { .. }
                                            | ComputerCommand::Drag { .. }
                                            | ComputerCommand::Release
                                            | ComputerCommand::Scroll { .. }
                                            | ComputerCommand::Press { .. }
                                            | ComputerCommand::Text { .. }
                                    ) {
                                        let seq = shared_video.feed.lock().await.seq;
                                        input_watchdog.record_action(seq);
                                    }
                                    actions_executed.fetch_add(1, Ordering::SeqCst);
                                    CommandResult::succeeded(&u.command_id, ts)
                                }
                                Err(code) => {
                                    tracing::warn!("command {} failed: {code}", u.command_id);
                                    CommandResult::failed(&u.command_id, ts, code)
                                }
                            };
                            if let Some(log) = &opts.action_log {
                                log.lock().await.push(ActionLogEntry {
                                    command_id: u.command_id.clone(),
                                    command_type: cmd_type.to_owned(),
                                    status: entry.status.clone(),
                                    timestamp_ms: ts,
                                });
                            }
                            results.push(entry);
                        }
                        if !results.is_empty() {
                            let ack = build_command_results(results).to_string();
                            peer.data_channel.send_text(ack).await?;
                        }
                        shared_video.force_seq.fetch_add(1, Ordering::SeqCst);
                        shared_video.notify.notify_waiters();
                    }
                    ServerEvent::SafetyStarted(_) => tracing::info!("event computer.safety.started"),
                    ServerEvent::SafetyFinished(_) => tracing::info!("event computer.safety.finished"),
                    ServerEvent::TelemetryReport(_) => tracing::debug!("event telemetry.report"),
                    ServerEvent::Error { code, message, .. } => {
                        tracing::warn!("Skydive error event: code={code:?} message={message:?}");
                        eprintln!("Skydive error: {} {}", code.as_deref().unwrap_or("unknown"), message.as_deref().unwrap_or(""));
                        if code.as_deref() == Some("rate_limit_exceeded") {
                            stop_reason.set("rate_limit_exceeded");
                            break;
                        }
                    }
                    ServerEvent::Closed(_) => {
                        tracing::info!("Skydive session closed by server");
                        stop_reason.set("server_closed");
                        break;
                    }
                    ServerEvent::Other { event_type, .. } => {
                        tracing::debug!("unhandled Skydive event '{event_type}'");
                    }
                }
            }
            _ = watchdog_tick.tick() => {
                let seq = shared_video.feed.lock().await.seq;
                if let Some(hint) = input_watchdog.poll(seq, screen_awake, brand) {
                    tracing::warn!("{hint}");
                    eprintln!("Warning: {hint}");
                }
            }
            _ = async {
                while !shared_video.eof.load(Ordering::SeqCst) {
                    tokio::time::sleep(Duration::from_millis(250)).await;
                }
            } => {
                stop_reason.set("video_eof");
                break;
            }
        }
    }

    let _ = got_created;
    video_task.abort();
    audio_task.abort();
    if let Some(t) = stdin_task {
        t.abort();
    }
    let _ = peer.pc.close().await;

    let (final_frames, final_keyframes) = {
        let feed = shared_video.feed.lock().await;
        (feed.frame_count, feed.keyframe_count)
    };
    let _ = final_keyframes;
    let snap = geometry.load();
    let reason = stop_reason.get();
    Ok(SessionSummary {
        session_id: Some(session_id),
        video_width: snap.video_w,
        video_height: snap.video_h,
        frames_received: final_frames,
        actions_executed: actions_executed.load(Ordering::SeqCst),
        stop_reason: reason,
    })
}

fn summarize_session(v: &serde_json::Value) -> String {
    let id = v
        .get("session")
        .and_then(|s| s.get("id"))
        .and_then(|x| x.as_str())
        .unwrap_or("unknown");
    let effort = v
        .get("session")
        .and_then(|s| s.get("computer"))
        .and_then(|c| c.get("reasoning_effort"))
        .and_then(|x| x.as_str())
        .unwrap_or("default");
    format!("id={id} reasoning_effort={effort}")
}

fn command_type_name(cmd: &ComputerCommand) -> &'static str {
    match cmd {
        ComputerCommand::Move { .. } => "computer.move",
        ComputerCommand::Click { .. } => "computer.click",
        ComputerCommand::Drag { .. } => "computer.drag",
        ComputerCommand::Release => "computer.release",
        ComputerCommand::Scroll { .. } => "computer.scroll",
        ComputerCommand::Sleep { .. } => "computer.sleep",
        ComputerCommand::Press { .. } => "computer.press",
        ComputerCommand::Text { .. } => "computer.text",
        ComputerCommand::Stop => "computer.stop",
        ComputerCommand::Wait => "computer.wait",
        ComputerCommand::Unknown => "computer.other",
    }
}
