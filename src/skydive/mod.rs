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

use crate::adb::{active_display_id, Adb};
use crate::auth::{ensure_valid_credentials, DEFAULT_TOKEN_URL};
use crate::geometry::{compute_stream_size, GeometrySnapshot, GeometryTracker};
use crate::media::audio::{MicrophoneCapture, OpusVoipEncoder};
use crate::media::h264::H264ConfigCache;
use crate::media::hevc::{is_hevc_keyframe, HevcConfigCache};
use crate::media::webrtc::{create_peer_and_offer_with_codec, RtcpStats};
use crate::reconnect::{
    AdaptiveBitrate, BitrateAdjustment, ConnectionKind, DisconnectKind, ReconnectDecision,
    ReconnectMachine, ReconnectPolicy, StreamTier,
};
use crate::scrcpy::control::{ActionExecutor, ControlHandle};
use crate::scrcpy::protocol::{read_video_packet, VideoPacket};
use crate::scrcpy::{start_scrcpy, ScrcpyConfig, ScrcpyGuard, ScrcpySession, VideoCodec};

use self::events::{
    build_command_results, build_input_text_append, unix_millis_f64, CommandResult,
    ComputerCommand, ServerEvent,
};
use self::handshake::create_session_with_model;

#[derive(Debug, Clone, Serialize)]
pub struct ActionLogEntry {
    pub command_id: String,
    pub command_type: String,
    pub status: String,
    pub timestamp_ms: f64,
}

#[derive(Debug)]
pub struct SessionOptions {
    pub adb: Adb,
    pub serial: String,
    pub scrcpy: ScrcpyConfig,
    pub platform: String,
    pub reasoning: String,
    pub speed: crate::cli::SpeedMode,
    pub model: Option<String>,
    pub text: Option<String>,
    pub voice: bool,
    pub interactive_stdin: bool,
    pub sd_url: String,
    pub auth_file: PathBuf,
    pub action_log: Option<Arc<Mutex<Vec<ActionLogEntry>>>>,
    pub secure_hint: bool,
    pub restore_clipboard: bool,
    pub once: bool,
    pub max_duration: Option<f64>,
    pub reconnect_policy: ReconnectPolicy,
    pub max_retries: u32,
    pub adaptive_bitrate: bool,
    pub codec_fallback: bool,
    pub uiautomator: bool,
    pub phone_audio: bool,
    pub instruction_rx: Option<mpsc::UnboundedReceiver<String>>,
    pub stop_rx: Option<tokio::sync::watch::Receiver<bool>>,
    pub shared_control: Option<tokio::sync::watch::Sender<Option<ControlHandle>>>,
    pub shared_geometry: Option<Arc<GeometryTracker>>,
}

impl SessionOptions {
    pub fn for_device(
        adb: Adb,
        serial: impl Into<String>,
        scrcpy: ScrcpyConfig,
        auth_file: PathBuf,
        sd_url: impl Into<String>,
    ) -> Self {
        Self {
            adb,
            serial: serial.into(),
            scrcpy,
            platform: "macos".to_owned(),
            reasoning: "low".to_owned(),
            speed: crate::cli::SpeedMode::Default,
            model: None,
            text: None,
            voice: false,
            interactive_stdin: false,
            sd_url: sd_url.into(),
            auth_file,
            action_log: None,
            secure_hint: true,
            restore_clipboard: true,
            once: true,
            max_duration: Some(15.0),
            reconnect_policy: ReconnectPolicy::Never,
            max_retries: 2,
            adaptive_bitrate: true,
            codec_fallback: true,
            uiautomator: false,
            phone_audio: false,
            instruction_rx: None,
            stop_rx: None,
            shared_control: None,
            shared_geometry: None,
        }
    }

    pub fn effective_model(&self) -> String {
        self.model
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| self.speed.model_slug().to_owned())
    }
}

impl Clone for SessionOptions {
    fn clone(&self) -> Self {
        Self {
            adb: self.adb.clone(),
            serial: self.serial.clone(),
            scrcpy: self.scrcpy,
            platform: self.platform.clone(),
            reasoning: self.reasoning.clone(),
            speed: self.speed,
            model: self.model.clone(),
            text: self.text.clone(),
            voice: self.voice,
            interactive_stdin: self.interactive_stdin,
            sd_url: self.sd_url.clone(),
            auth_file: self.auth_file.clone(),
            action_log: self.action_log.clone(),
            secure_hint: self.secure_hint,
            restore_clipboard: self.restore_clipboard,
            once: self.once,
            max_duration: self.max_duration,
            reconnect_policy: self.reconnect_policy,
            max_retries: self.max_retries,
            adaptive_bitrate: self.adaptive_bitrate,
            codec_fallback: self.codec_fallback,
            uiautomator: self.uiautomator,
            phone_audio: self.phone_audio,
            instruction_rx: None,
            stop_rx: self.stop_rx.clone(),
            shared_control: self.shared_control.clone(),
            shared_geometry: self.shared_geometry.clone(),
        }
    }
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
    last_idr: Option<Bytes>,
    seq: u64,
    last_pts_us: Option<u64>,
    h264_cache: H264ConfigCache,
    hevc_cache: HevcConfigCache,
    blank_detector: crate::adapt::BlankStreamDetector,
    frame_count: u64,
    session_frames: u64,
    keyframe_count: u64,
}

impl VideoFeed {
    fn new() -> Self {
        Self {
            latest: None,
            last_idr: None,
            seq: 0,
            last_pts_us: None,
            h264_cache: H264ConfigCache::default(),
            hevc_cache: HevcConfigCache::default(),
            blank_detector: crate::adapt::BlankStreamDetector::default(),
            frame_count: 0,
            session_frames: 0,
            keyframe_count: 0,
        }
    }

    fn reset_encoder(&mut self) {
        self.h264_cache.reset();
        self.hevc_cache.reset();
        self.blank_detector.reset();
        self.last_pts_us = None;
        self.last_idr = None;
        self.session_frames = 0;
    }

    fn config_ready(&self, codec: VideoCodec) -> bool {
        match codec {
            VideoCodec::H264 => self.h264_cache.ready(),
            VideoCodec::H265 => self.hevc_cache.ready(),
        }
    }
}

pub struct SharedVideo {
    feed: Mutex<VideoFeed>,
    notify: Notify,
    eof: AtomicBool,
    force_seq: AtomicU64,
    reader_gen: AtomicU64,
}

impl SharedVideo {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            feed: Mutex::new(VideoFeed::new()),
            notify: Notify::new(),
            eof: AtomicBool::new(false),
            force_seq: AtomicU64::new(0),
            reader_gen: AtomicU64::new(0),
        })
    }

    pub fn is_eof(&self) -> bool {
        self.eof.load(Ordering::SeqCst)
    }

    pub async fn attach(
        self: &Arc<Self>,
        video: tokio::net::TcpStream,
        geometry: Arc<GeometryTracker>,
        cfg: ScrcpyConfig,
        secure_hint: bool,
    ) {
        self.eof.store(false, Ordering::SeqCst);
        {
            let mut feed = self.feed.lock().await;
            feed.reset_encoder();
        }
        let gen = self.reader_gen.fetch_add(1, Ordering::SeqCst) + 1;
        spawn_video_reader(video, Arc::clone(self), gen, geometry, cfg, secure_hint);
        self.notify.notify_waiters();
    }
}

fn spawn_video_reader(
    mut session_video: tokio::net::TcpStream,
    shared: Arc<SharedVideo>,
    gen: u64,
    geometry: Arc<GeometryTracker>,
    cfg: ScrcpyConfig,
    secure_hint: bool,
) {
    let default_dur = Duration::from_secs_f64(1.0 / cfg.fps.max(1) as f64);
    tokio::spawn(async move {
        loop {
            if shared.reader_gen.load(Ordering::SeqCst) != gen {
                return;
            }
            match read_video_packet(&mut session_video).await {
                Ok(Some(VideoPacket::StreamMeta { width, height })) => {
                    let prev = geometry.load();
                    let changed =
                        prev.rotation_epoch == 0 || prev.video_w != width || prev.video_h != height;
                    if changed {
                        tracing::info!("scrcpy stream metadata: {width}x{height}");
                    } else {
                        tracing::trace!("scrcpy stream metadata unchanged: {width}x{height}");
                    }
                    geometry.update_video_size(width, height);
                    let mut feed = shared.feed.lock().await;
                    if prev.rotation_epoch > 0 && (prev.video_w != width || prev.video_h != height)
                    {
                        feed.reset_encoder();
                    }
                    shared.notify.notify_waiters();
                }
                Ok(Some(VideoPacket::CodecConfig { data })) => {
                    tracing::debug!("scrcpy codec config: {} bytes", data.len());
                    let mut feed = shared.feed.lock().await;
                    match cfg.video_codec {
                        VideoCodec::H264 => feed.h264_cache.set_config(data),
                        VideoCodec::H265 => {
                            feed.hevc_cache.set_config(data.clone());
                            feed.latest = Some((data, default_dur));
                            feed.seq += 1;
                        }
                    }
                    drop(feed);
                    shared.notify.notify_waiters();
                }
                Ok(Some(VideoPacket::Frame {
                    keyframe,
                    pts_us,
                    data,
                })) => {
                    let mut feed = shared.feed.lock().await;
                    let dur = match feed.last_pts_us {
                        Some(prev) if pts_us > prev => Duration::from_micros(pts_us - prev),
                        _ => default_dur,
                    }
                    .min(Duration::from_millis(500));
                    feed.last_pts_us = Some(pts_us);
                    let is_key = match cfg.video_codec {
                        VideoCodec::H264 => keyframe,
                        VideoCodec::H265 => keyframe || is_hevc_keyframe(&data),
                    };
                    if secure_hint {
                        if let Some(warn) = feed.blank_detector.observe(data.len(), is_key) {
                            tracing::warn!("{warn}");
                            eprintln!("Warning: {warn}");
                        }
                    }
                    if feed.session_frames == 0 {
                        tracing::debug!(
                            "first scrcpy frame: keyframe={is_key} bytes={} cache_ready={}",
                            data.len(),
                            feed.config_ready(cfg.video_codec)
                        );
                    }
                    let prepared = match cfg.video_codec {
                        VideoCodec::H264 => feed.h264_cache.prepare_frame(is_key, &data),
                        VideoCodec::H265 => feed.hevc_cache.prepare_frame(is_key, &data),
                    };
                    if let Some(prepared) = prepared {
                        if is_key {
                            feed.keyframe_count += 1;
                            feed.last_idr = Some(prepared.clone());
                        }
                        feed.frame_count += 1;
                        feed.session_frames += 1;
                        feed.latest = Some((prepared, dur));
                        feed.seq += 1;
                        drop(feed);
                        shared.notify.notify_waiters();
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
        if shared.reader_gen.load(Ordering::SeqCst) == gen {
            shared.eof.store(true, Ordering::SeqCst);
            shared.notify.notify_waiters();
        }
    });
}

struct DeviceStream {
    guard: ScrcpyGuard,
    control: ControlHandle,
    audio: Option<tokio::net::TcpStream>,
    display_id: Option<u32>,
    started_at: Instant,
}

pub async fn preflight_wake_and_lock(
    adb: &Adb,
    serial: &str,
    control: &ControlHandle,
    guard: &mut ScrcpyGuard,
) -> crate::adapt::ScreenState {
    let screen = adb
        .screen_state(serial)
        .await
        .unwrap_or(crate::adapt::ScreenState {
            wakefulness: crate::adapt::Wakefulness::Unknown,
            display_on: true,
            locked: false,
        });
    if !screen.is_awake() {
        println!("Screen was off; sending KEYCODE_WAKEUP(224).");
        guard.woke_display = true;
        let _ = control.wake_screen();
    }
    if screen.locked {
        tracing::info!("device is currently on lock screen; streaming and input remain enabled");
    }
    screen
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
    let power_snap = adb.power_settings_snapshot(serial).await.ok();
    let session = start_scrcpy(adb, serial, scrcpy_cfg).await?;
    let ScrcpySession {
        mut guard,
        handshake,
        video,
        audio: _,
        control,
    } = session;
    guard.power_snapshot = power_snap;
    let screen = preflight_wake_and_lock(adb, serial, &control, &mut guard).await;
    let mut executor = ActionExecutor::new(control.clone(), Arc::clone(&geometry));
    let shared_video = SharedVideo::new();
    shared_video
        .attach(video, Arc::clone(&geometry), scrcpy_cfg, true)
        .await;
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
        "Connected to {serial} ({}): negotiated video {video_width}x{video_height} ({})",
        handshake.device_name,
        scrcpy_cfg.video_codec.as_str()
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

/// Runs a one-shot navigation gesture / key command (`skyphone nav ...`).
pub async fn run_nav_action(
    adb: &Adb,
    serial: &str,
    display_id: Option<u32>,
    action: crate::cli::NavAction,
    use_gesture: bool,
) -> Result<()> {
    let kind = ConnectionKind::from_serial(serial);
    let tier = StreamTier::default_for(kind);
    let cfg = ScrcpyConfig {
        max_long_edge: 1056,
        fps: tier.fps,
        bitrate: tier.bitrate,
        display_id,
        video_codec: VideoCodec::H264,
        phone_audio: false,
    };
    let info = adb.device_info(serial, cfg.max_long_edge).await?;
    let (est_w, est_h) = info
        .size
        .effective()
        .map(|(w, h)| compute_stream_size(w, h, cfg.max_long_edge))
        .unwrap_or((480, 1056));
    let geometry = GeometryTracker::new(GeometrySnapshot::passthrough(est_w, est_h));
    let power_snap = adb.power_settings_snapshot(serial).await.ok();
    let session = start_scrcpy(adb, serial, cfg).await?;
    let ScrcpySession {
        mut guard,
        handshake: _,
        video,
        audio: _,
        control,
    } = session;
    guard.power_snapshot = power_snap;
    let _screen = preflight_wake_and_lock(adb, serial, &control, &mut guard).await;
    let shared = SharedVideo::new();
    shared
        .attach(video, Arc::clone(&geometry), cfg, false)
        .await;
    let wait_meta = async {
        loop {
            let notified = shared.notify.notified();
            if geometry.load().rotation_epoch > 0 && shared.feed.lock().await.session_frames >= 1 {
                return Ok(());
            }
            if shared.eof.load(Ordering::SeqCst) {
                anyhow::bail!("scrcpy stream closed before stream metadata");
            }
            notified.await;
        }
    };
    match tokio::time::timeout(Duration::from_secs(8), wait_meta).await {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            guard.cleanup().await;
            return Err(e);
        }
        Err(_) => {
            guard.cleanup().await;
            anyhow::bail!("timed out waiting for scrcpy stream metadata");
        }
    }
    let snap = geometry.load();
    match action {
        crate::cli::NavAction::Back if !use_gesture => {
            control.press_key_sync(4).await?;
        }
        crate::cli::NavAction::Home if !use_gesture => {
            control.press_key_sync(3).await?;
        }
        crate::cli::NavAction::Recents if !use_gesture => {
            control.press_key_sync(187).await?;
        }
        _ => {
            let steps = match action {
                crate::cli::NavAction::Back => crate::gestures::system_gesture(
                    crate::gestures::SystemGesture::BackRight,
                    &snap,
                ),
                crate::cli::NavAction::Home => {
                    crate::gestures::system_gesture(crate::gestures::SystemGesture::Home, &snap)
                }
                crate::cli::NavAction::Recents => {
                    crate::gestures::system_gesture(crate::gestures::SystemGesture::Recents, &snap)
                }
                crate::cli::NavAction::Notifications => crate::gestures::system_gesture(
                    crate::gestures::SystemGesture::Notifications,
                    &snap,
                ),
                crate::cli::NavAction::Pinch => crate::gestures::pinch_steps(
                    snap.wire_w as f64 * 0.5,
                    snap.wire_h as f64 * 0.5,
                    snap.wire_w as f64 * 0.25,
                    snap.wire_w as f64 * 0.65,
                    240,
                    &snap,
                ),
                crate::cli::NavAction::Fling => crate::gestures::fling_steps(
                    snap.wire_w as f64 * 0.5,
                    snap.wire_h as f64 * 0.8,
                    0.0,
                    -(snap.wire_h as f64 * 0.5),
                    180,
                    &snap,
                ),
            };
            control
                .run_gesture_sequence(steps, snap.video_w, snap.video_h)
                .await?;
        }
    }
    println!(
        "Executed nav {:?} on {} ({}x{}, display={})",
        action,
        serial,
        snap.video_w,
        snap.video_h,
        display_id
            .map(|d| d.to_string())
            .unwrap_or_else(|| "default".to_owned())
    );
    guard.cleanup().await;
    Ok(())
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
    let geometry = opts
        .shared_geometry
        .clone()
        .unwrap_or_else(|| GeometryTracker::new(GeometrySnapshot::passthrough(est_w, est_h)));
    let physical_size = info.size.effective().unwrap_or((1440, 3168));
    let rom = opts.adb.rom_family(&opts.serial).await.unwrap_or_else(|_| {
        crate::adapt::detect_rom_family(&[("ro.product.brand".to_owned(), info.brand.clone())])
    });
    let rom_hint = crate::adapt::rom_input_hint_for(rom);

    let creds = ensure_valid_credentials(&opts.auth_file, DEFAULT_TOKEN_URL).await?;
    let shared_video = SharedVideo::new();
    let auto_display = opts.scrcpy.display_id.is_none();
    let mut cfg = opts.scrcpy;
    let (mut stream, initial_screen) = open_stream_attached(
        &opts.adb,
        &opts.serial,
        &mut cfg,
        auto_display,
        opts.codec_fallback,
        &geometry,
        &shared_video,
        opts.secure_hint,
    )
    .await?;

    let mut reconnect = ReconnectMachine::new(opts.reconnect_policy, opts.max_retries);
    let mut adaptive = AdaptiveBitrate::new(
        StreamTier {
            bitrate: cfg.bitrate,
            fps: cfg.fps,
        },
        opts.adaptive_bitrate,
    );
    let mut opts = opts;
    let result = run_session_supervisor(
        &mut opts,
        &creds,
        &mut stream,
        &mut cfg,
        auto_display,
        &geometry,
        &shared_video,
        &rom_hint,
        initial_screen,
        &mut reconnect,
        &mut adaptive,
        physical_size,
    )
    .await;
    stream.guard.cleanup().await;
    result
}

#[allow(clippy::too_many_arguments)]
async fn open_stream_attached(
    adb: &Adb,
    serial: &str,
    cfg: &mut ScrcpyConfig,
    auto_display: bool,
    codec_fallback: bool,
    geometry: &Arc<GeometryTracker>,
    shared: &Arc<SharedVideo>,
    secure_hint: bool,
) -> Result<(DeviceStream, crate::adapt::ScreenState)> {
    let power_snap = adb.power_settings_snapshot(serial).await.ok();
    if auto_display {
        if let Ok(displays) = adb.list_displays(serial).await {
            if let Some(id) = active_display_id(&displays) {
                cfg.display_id = Some(id);
            }
        }
    }
    let mut session = match start_scrcpy(adb, serial, *cfg).await {
        Ok(s) => s,
        Err(e) if cfg.video_codec == VideoCodec::H264 && codec_fallback => {
            tracing::warn!("H.264 scrcpy startup failed ({e}); falling back to H.265");
            eprintln!("Warning: H.264 encoder failed ({e}); trying H.265 fallback...");
            cfg.video_codec = VideoCodec::H265;
            start_scrcpy(adb, serial, *cfg).await.map_err(|e2| {
                anyhow::anyhow!("H.264 failed ({e}); H.265 fallback also failed: {e2}")
            })?
        }
        Err(e) => return Err(e),
    };
    if &session.handshake.codec_id != cfg.video_codec.codec_id() {
        session.guard.cleanup().await;
        if cfg.video_codec == VideoCodec::H264 && codec_fallback {
            cfg.video_codec = VideoCodec::H265;
            session = start_scrcpy(adb, serial, *cfg).await?;
        } else {
            anyhow::bail!(
                "scrcpy negotiated unexpected codec {:?}",
                String::from_utf8_lossy(&session.handshake.codec_id)
            );
        }
    }
    let ScrcpySession {
        mut guard,
        handshake: _,
        video,
        audio,
        control,
    } = session;
    guard.power_snapshot = power_snap;
    let screen = preflight_wake_and_lock(adb, serial, &control, &mut guard).await;
    shared
        .attach(video, Arc::clone(geometry), *cfg, secure_hint)
        .await;
    Ok((
        DeviceStream {
            guard,
            control,
            audio,
            display_id: cfg.display_id,
            started_at: Instant::now(),
        },
        screen,
    ))
}

async fn reopen_scrcpy_preserving_session(
    opts: &SessionOptions,
    stream: &mut DeviceStream,
    cfg: &mut ScrcpyConfig,
    auto_display: bool,
    executor: &Arc<Mutex<ActionExecutor>>,
    geometry: &Arc<GeometryTracker>,
    shared_video: &Arc<SharedVideo>,
) -> Result<crate::adapt::ScreenState> {
    stream.guard.cleanup().await;
    let (new_stream, screen) = open_stream_attached(
        &opts.adb,
        &opts.serial,
        cfg,
        auto_display,
        opts.codec_fallback,
        geometry,
        shared_video,
        opts.secure_hint,
    )
    .await?;
    *stream = new_stream;
    executor.lock().await.set_control(stream.control.clone());
    if let Some(tx) = &opts.shared_control {
        let _ = tx.send(Some(stream.control.clone()));
    }
    Ok(screen)
}

async fn enrich_instruction(
    opts: &SessionOptions,
    geometry: &GeometryTracker,
    physical_size: (u32, u32),
    raw: &str,
) -> String {
    let mut text = raw.to_owned();
    if opts.uiautomator {
        let dump = tokio::time::timeout(
            Duration::from_secs(3),
            crate::uiautomator::dump_elements(
                &opts.adb,
                &opts.serial,
                physical_size.0,
                physical_size.1,
            ),
        )
        .await;
        if let Ok(Ok(elements)) = dump {
            let snap = geometry.load();
            let ctx = crate::uiautomator::format_clickable_context(
                &elements,
                physical_size.0,
                physical_size.1,
                &snap,
                40,
            );
            if !ctx.is_empty() {
                text.push_str(&ctx);
            }
        } else {
            tracing::debug!("uiautomator dump unavailable; sending instruction without UI tree");
        }
    }
    text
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

#[allow(clippy::too_many_arguments)]
async fn run_session_supervisor(
    opts: &mut SessionOptions,
    creds: &crate::auth::AuthCredentials,
    stream: &mut DeviceStream,
    cfg: &mut ScrcpyConfig,
    auto_display: bool,
    geometry: &Arc<GeometryTracker>,
    shared_video: &Arc<SharedVideo>,
    rom_hint: &str,
    mut screen: crate::adapt::ScreenState,
    reconnect: &mut ReconnectMachine,
    adaptive: &mut AdaptiveBitrate,
    physical_size: (u32, u32),
) -> Result<SessionSummary> {
    if let Some(tx) = &opts.shared_control {
        let _ = tx.send(Some(stream.control.clone()));
    }
    let mut phone_audio_stream = stream.audio.take();
    let mut instruction_rx = opts.instruction_rx.take();
    let mut stop_rx = opts.stop_rx.take();
    let executor = Arc::new(Mutex::new(ActionExecutor::with_options(
        stream.control.clone(),
        Arc::clone(geometry),
        opts.restore_clipboard,
    )));
    let mut input_watchdog = crate::adapt::InputWatchdog::default();
    let mut sigterm = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .context("failed to install SIGTERM handler")?;
    let http_client = crate::http::build_http_client()?;
    let started_at = tokio::time::Instant::now();
    let actions_executed = AtomicU64::new(0);
    let mut last_session_id: Option<String> = None;
    let mut initial_prompt_sent = false;
    let stop_reason = StopReason::default();

    'session: loop {
        if let Some(max_secs) = opts.max_duration {
            if started_at.elapsed().as_secs_f64() >= max_secs.max(0.1) {
                stop_reason.set("max_duration");
                break 'session;
            }
        }

        let (peer, offer_sdp) = create_peer_and_offer_with_codec(cfg.video_codec).await?;
        let stop_notify = Arc::new(Notify::new());
        let (dc_msg_tx, mut dc_msg_rx) = mpsc::unbounded_channel::<String>();

        peer.data_channel.on_open(Box::new(move || {
            Box::pin(async move {
                tracing::info!("skydive_v1 data channel open");
            })
        }));
        peer.data_channel.on_message(Box::new({
            let dc_msg_tx = dc_msg_tx.clone();
            move |msg| {
                let dc_msg_tx = dc_msg_tx.clone();
                Box::pin(async move {
                    if msg.is_string {
                        if let Ok(text) = String::from_utf8(msg.data.to_vec()) {
                            let _ = dc_msg_tx.send(text);
                        }
                    }
                })
            }
        }));
        peer.pc.on_peer_connection_state_change(Box::new({
            let stop_notify = Arc::clone(&stop_notify);
            move |state| {
                let stop_notify = Arc::clone(&stop_notify);
                Box::pin(async move {
                    tracing::info!("WebRTC peer connection state: {state}");
                    if matches!(
                        state,
                        RTCPeerConnectionState::Failed | RTCPeerConnectionState::Closed
                    ) {
                        stop_notify.notify_waiters();
                    }
                })
            }
        }));
        peer.pc
            .on_track(Box::new(move |track, _receiver, _transceiver| {
                tokio::spawn(async move {
                    let mut buf = vec![0u8; 1500];
                    while track.read(&mut buf).await.is_ok() {}
                });
                Box::pin(async move {})
            }));

        let session_model = opts.effective_model();
        let hs = match create_session_with_model(
            &http_client,
            &opts.sd_url,
            creds,
            &offer_sdp,
            &opts.platform,
            &opts.reasoning,
            Some(&session_model),
        )
        .await
        {
            Ok(hs) => hs,
            Err(e) => {
                let _ = peer.pc.close().await;
                match reconnect.on_disconnect(DisconnectKind::HandshakeFailed) {
                    ReconnectDecision::RetryFullSession { delay, attempt } => {
                        tracing::warn!(
                            "Skydive handshake failed ({e}); retrying full session in {delay:?} (attempt {attempt})"
                        );
                        tokio::time::sleep(delay).await;
                        continue 'session;
                    }
                    _ => return Err(anyhow::anyhow!("{e}")),
                }
            }
        };
        let session_id = hs.session.id.clone();
        tracing::info!("Skydive session created: {session_id}");
        println!(
            "Connected to Skydive session {session_id} (model={}, reasoning={}, codec={}, {}kbps@{}fps)",
            session_model,
            opts.reasoning,
            cfg.video_codec.as_str(),
            cfg.bitrate / 1000,
            cfg.fps
        );
        last_session_id = Some(session_id);

        if let Err(e) = peer
            .apply_answer_with_codec(&hs.transport.sdp, cfg.video_codec)
            .await
        {
            let _ = peer.pc.close().await;
            return Err(e);
        }

        let rtcp_stats = Arc::new(Mutex::new(RtcpStats::default()));
        for sender in peer.pc.get_senders().await {
            if let Some(track) = sender.track().await {
                if track.kind() == RTPCodecType::Video {
                    let ex = Arc::clone(&executor);
                    peer.spawn_rtcp_keyframe_listener(
                        sender,
                        move || {
                            if let Ok(guard) = ex.try_lock() {
                                let _ = guard.request_keyframe();
                            }
                        },
                        Arc::clone(&rtcp_stats),
                    );
                }
            }
        }

        // Video sender + standalone-decodable IDR keepalive (~5 fps on static screens).
        let video_track = Arc::clone(&peer.video_track);
        let pc_for_video = Arc::clone(&peer.pc);
        let sv = Arc::clone(shared_video);
        let video_task = tokio::spawn(async move {
            let mut last_sent_seq = 0u64;
            let mut last_force = 0u64;
            loop {
                if pc_for_video.connection_state() != RTCPeerConnectionState::Connected {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                    continue;
                }
                let notified = sv.notify.notified();
                let force = sv.force_seq.load(Ordering::SeqCst);
                let next = {
                    let feed = sv.feed.lock().await;
                    if feed.seq != last_sent_seq {
                        feed.latest.clone().map(|(data, dur)| (data, dur, feed.seq))
                    } else if last_sent_seq > 0 && force != last_force {
                        feed.latest
                            .clone()
                            .map(|(data, _)| (data, Duration::from_millis(50), last_sent_seq))
                    } else if last_sent_seq > 0 {
                        feed.last_idr
                            .clone()
                            .or_else(|| feed.latest.clone().map(|(d, _)| d))
                            .map(|data| (data, Duration::from_millis(200), last_sent_seq))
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
                let _ = tokio::time::timeout(Duration::from_millis(200), notified).await;
            }
        });

        let (mic_pcm_tx, mut mic_pcm_rx) = mpsc::unbounded_channel::<Vec<i16>>();
        let mut _mic = None;
        if opts.voice {
            match MicrophoneCapture::start_pcm(mic_pcm_tx) {
                Ok(mic) => {
                    println!("Voice input active. Speak to control your phone (Ctrl+C to stop).");
                    _mic = Some(mic);
                }
                Err(e) => {
                    tracing::warn!("{e}");
                    eprintln!("Warning: {e}");
                    if opts.text.is_none() && !opts.interactive_stdin && !opts.phone_audio {
                        let _ = peer.pc.close().await;
                        video_task.abort();
                        return Err(e);
                    }
                }
            }
        }

        let (phone_pcm_tx, mut phone_pcm_rx) = mpsc::unbounded_channel::<Vec<i16>>();
        let phone_audio_task = phone_audio_stream.take().map(|mut audio_stream| {
            tokio::spawn(async move {
                use crate::media::audio::PhoneAudioDecoder;
                use crate::scrcpy::audio::{is_opus_head, read_audio_packet, AudioPacket};
                let mut decoder = match PhoneAudioDecoder::new() {
                    Ok(d) => d,
                    Err(e) => {
                        tracing::warn!("phone audio decoder init failed: {e}");
                        return;
                    }
                };
                while let Ok(Some(pkt)) = read_audio_packet(&mut audio_stream).await {
                    match pkt {
                        AudioPacket::Config { data } => {
                            tracing::debug!(
                                "phone audio config packet ({} bytes, opus_head={})",
                                data.len(),
                                is_opus_head(&data)
                            );
                        }
                        AudioPacket::Frame { data, .. } => {
                            if let Ok(frames) = decoder.decode_to_mono_frames(&data) {
                                for frame in frames {
                                    let _ = phone_pcm_tx.send(frame);
                                }
                            }
                        }
                    }
                }
            })
        });
        let phone_audio_enabled = phone_audio_task.is_some();
        if phone_audio_enabled {
            println!("Phone audio capture active (48kHz Opus -> WebRTC uplink).");
        }

        let audio_track = Arc::clone(&peer.audio_track);
        let voice_enabled = _mic.is_some();
        let audio_task = tokio::spawn(async move {
            use crate::media::audio::mix_pcm_i16;
            let mut encoder = match OpusVoipEncoder::new() {
                Ok(e) => Some(e),
                Err(e) => {
                    tracing::warn!("failed to init Opus encoder in audio task: {e}");
                    None
                }
            };
            let mut tick = tokio::time::interval(Duration::from_millis(20));
            let mut latest_phone: Option<Vec<i16>> = None;
            loop {
                tokio::select! {
                    Some(mic_frame) = mic_pcm_rx.recv(), if voice_enabled => {
                        if let Some(enc) = encoder.as_mut() {
                            let pcm = mix_pcm_i16(Some(&mic_frame), latest_phone.as_deref());
                            if let Ok(pkt) = enc.encode_frame(&pcm) {
                                let sample = Sample {
                                    data: pkt,
                                    duration: Duration::from_millis(20),
                                    ..Default::default()
                                };
                                if let Err(e) = audio_track.write_sample(&sample).await {
                                    tracing::debug!("audio write_sample: {e}");
                                }
                            }
                        }
                    }
                    Some(phone_frame) = phone_pcm_rx.recv(), if phone_audio_enabled => {
                        latest_phone = Some(phone_frame);
                        if !voice_enabled {
                            if let Some(enc) = encoder.as_mut() {
                                if let Some(ref pcm) = latest_phone {
                                    if let Ok(pkt) = enc.encode_frame(pcm) {
                                        let sample = Sample {
                                            data: pkt,
                                            duration: Duration::from_millis(20),
                                            ..Default::default()
                                        };
                                        if let Err(e) = audio_track.write_sample(&sample).await {
                                            tracing::debug!("phone audio write_sample: {e}");
                                        }
                                    }
                                }
                            }
                        }
                    }
                    _ = tick.tick(), if !voice_enabled && !phone_audio_enabled => {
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

        let stdin_task = if opts.interactive_stdin && !opts.once && std::io::stdin().is_terminal() {
            println!("Type instructions and press Enter (Ctrl+C to stop).");
            let dc_stdin = Arc::clone(&peer.data_channel);
            let rt_handle = tokio::runtime::Handle::current();
            Some(tokio::task::spawn_blocking(move || {
                use std::io::BufRead;
                let stdin = std::io::stdin();
                for line in stdin.lock().lines() {
                    let Ok(line) = line else { break };
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let payload = build_input_text_append(trimmed).to_string();
                    let dc = Arc::clone(&dc_stdin);
                    if rt_handle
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

        let mut watchdog_tick = tokio::time::interval(Duration::from_millis(500));
        watchdog_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut adaptive_tick = tokio::time::interval(Duration::from_secs(4));
        adaptive_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut tick_count = 0u32;
        let deadline_sleep = tokio::time::sleep(
            opts.max_duration
                .map(|s| Duration::from_secs_f64(s.max(0.1)))
                .unwrap_or(Duration::from_secs(365 * 24 * 3600)),
        );
        tokio::pin!(deadline_sleep);
        let mut exit_all = false;
        let mut reconnect_session = false;

        'bridge: loop {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {
                    tracing::info!("received SIGINT; shutting down");
                    stop_reason.set("sigint");
                    exit_all = true;
                    break 'bridge;
                }
                _ = sigterm.recv() => {
                    tracing::info!("received SIGTERM; shutting down");
                    stop_reason.set("sigterm");
                    exit_all = true;
                    break 'bridge;
                }
                _ = &mut deadline_sleep => {
                    tracing::info!("max-duration reached; shutting down");
                    stop_reason.set("max_duration");
                    exit_all = true;
                    break 'bridge;
                }
                _ = async {
                    match stop_rx.as_mut() {
                        Some(rx) => {
                            loop {
                                if *rx.borrow_and_update() {
                                    return;
                                }
                                if rx.changed().await.is_err() {
                                    std::future::pending::<()>().await;
                                }
                            }
                        }
                        None => std::future::pending::<()>().await,
                    }
                } => {
                    tracing::info!("stop requested; shutting down");
                    stop_reason.set("stopped");
                    exit_all = true;
                    break 'bridge;
                }
                maybe_instruction = async {
                    match instruction_rx.as_mut() {
                        Some(rx) => rx.recv().await,
                        None => std::future::pending().await,
                    }
                } => {
                    match maybe_instruction {
                        Some(text) => {
                            let enriched = enrich_instruction(opts, geometry, physical_size, &text).await;
                            let payload = build_input_text_append(&enriched).to_string();
                            peer.data_channel.send_text(payload).await?;
                            println!("Sent instruction: {text}");
                        }
                        None => {
                            instruction_rx = None;
                        }
                    }
                }
                _ = stop_notify.notified() => {
                    tracing::warn!("WebRTC peer connection dropped");
                    reconnect_session = true;
                    break 'bridge;
                }
                maybe_msg = dc_msg_rx.recv() => {
                    let Some(raw) = maybe_msg else {
                        reconnect_session = true;
                        break 'bridge;
                    };
                    let event = ServerEvent::parse(&raw)?;
                    match event {
                        ServerEvent::SessionCreated(v) => {
                            reconnect.on_connected();
                            tracing::info!("event session.created: {}", summarize_session(&v));
                            let _ = executor.lock().await.request_keyframe();
                            shared_video.force_seq.fetch_add(1, Ordering::SeqCst);
                            shared_video.notify.notify_waiters();
                            if !initial_prompt_sent {
                                if let Some(prompt) = &opts.text {
                                    let enriched = enrich_instruction(opts, geometry, physical_size, prompt).await;
                                    let payload = build_input_text_append(&enriched).to_string();
                                    peer.data_channel.send_text(payload).await?;
                                    initial_prompt_sent = true;
                                    println!("Sent instruction: {prompt}");
                                }
                            }
                        }
                        ServerEvent::InputAccepted(_) => {
                            tracing::info!("event input.accepted");
                        }
                        ServerEvent::ComputerCommands { batch_seq, updates } => {
                            tracing::debug!("event computer.commands batch_seq={batch_seq:?} count={}", updates.len());
                            if screen.locked {
                                tracing::info!("executing commands on lock screen");
                            }
                            let mut results = Vec::with_capacity(updates.len());
                            let mut stop_after_batch = false;
                            for u in updates {
                                let cmd_type = command_type_name(&u.command);
                                let ts = unix_millis_f64();
                                let outcome = match &u.command {
                                    ComputerCommand::LaunchApp { app } => {
                                        crate::apps::launch_app(&opts.adb, &opts.serial, app)
                                            .await
                                            .map(|msg| println!("[action] {msg}"))
                                            .map_err(|e| e.to_string())
                                    }
                                    ComputerCommand::TapText { text } => {
                                        let res = async {
                                            let els = crate::uiautomator::dump_elements(
                                                &opts.adb,
                                                &opts.serial,
                                                physical_size.0,
                                                physical_size.1,
                                            )
                                            .await?;
                                            let el = crate::uiautomator::find_element(&els, text)
                                                .ok_or_else(|| anyhow::anyhow!("element_not_found"))?;
                                            let snap = geometry.load();
                                            let (wx, wy) = el.center_wire(physical_size.0, physical_size.1, &snap);
                                            let (vx, vy) = snap.map_point(wx as f64, wy as f64);
                                            let ctrl = executor.lock().await.control_handle();
                                            ctrl.tap_pixel(vx, vy, snap.video_w, snap.video_h).await
                                        }
                                        .await;
                                        res.map_err(|e| e.to_string())
                                    }
                                    _ => {
                                        let mut ex = executor.lock().await;
                                        ex.execute(&u.command)
                                    }
                                };
                                let entry = match outcome {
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
                                        if matches!(u.command, ComputerCommand::Stop) && opts.once {
                                            stop_after_batch = true;
                                        }
                                        CommandResult::succeeded(&u.command_id, ts)
                                    }
                                    Err(code) => {
                                        tracing::warn!("command {} rejected/failed: {code}", u.command_id);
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
                            if stop_after_batch {
                                tracing::info!("computer.stop received (--once); exiting cleanly");
                                stop_reason.set("computer_stop");
                                exit_all = true;
                                break 'bridge;
                            }
                        }
                        ServerEvent::SafetyStarted(_) => tracing::info!("event computer.safety.started"),
                        ServerEvent::SafetyFinished(_) => tracing::info!("event computer.safety.finished"),
                        ServerEvent::TelemetryReport(_) => tracing::debug!("event telemetry.report"),
                        ServerEvent::Error { code, message, .. } => {
                            tracing::warn!("Skydive error event: code={code:?} message={message:?}");
                            eprintln!("Skydive error: {} {}", code.as_deref().unwrap_or("unknown"), message.as_deref().unwrap_or(""));
                            if code.as_deref() == Some("rate_limit_exceeded") {
                                stop_reason.set("rate_limit_exceeded");
                                exit_all = true;
                                break 'bridge;
                            }
                        }
                        ServerEvent::Closed(_) => {
                            tracing::info!("Skydive session closed by server");
                            if opts.once {
                                stop_reason.set("server_closed");
                                exit_all = true;
                            } else {
                                reconnect_session = true;
                            }
                            break 'bridge;
                        }
                        ServerEvent::Other { event_type, .. } => {
                            tracing::debug!("unhandled Skydive event '{event_type}'");
                        }
                    }
                }
                _ = watchdog_tick.tick() => {
                    tick_count += 1;
                    let (seq, session_frames) = {
                        let f = shared_video.feed.lock().await;
                        (f.seq, f.session_frames)
                    };
                    if let Some(hint) = input_watchdog.poll(seq, screen.is_awake(), rom_hint) {
                        tracing::warn!("{hint}");
                        eprintln!("Warning: {hint}");
                    }

                    if cfg.video_codec == VideoCodec::H264
                        && opts.codec_fallback
                        && screen.is_awake()
                        && session_frames == 0
                        && stream.started_at.elapsed() >= Duration::from_secs(6)
                    {
                        tracing::warn!("H.264 produced 0 frames for 6s; falling back to H.265");
                        eprintln!("Warning: H.264 produced no frames for 6s; switching to H.265 fallback...");
                        cfg.video_codec = VideoCodec::H265;
                        if reopen_scrcpy_preserving_session(opts, stream, cfg, auto_display, &executor, geometry, shared_video).await.is_ok() {
                            reconnect_session = true;
                            break 'bridge;
                        }
                    }

                    if tick_count % 4 == 0 {
                        // Detect silent forward removal / ADB offline even when TCP has not sent FIN yet.
                        if !shared_video.eof.load(Ordering::SeqCst) {
                            if let Some(port) = stream.guard.port() {
                                if let Ok(fwds) = opts.adb.output(&["-s", &opts.serial, "forward", "--list"]).await {
                                    let needle = format!("tcp:{port}");
                                    let present = fwds.lines().any(|l| l.split_whitespace().any(|c| c == needle));
                                    if !present {
                                        println!("adb forward {needle} lost; reconnecting scrcpy...");
                                        if let Ok(sc) = reopen_scrcpy_preserving_session(opts, stream, cfg, auto_display, &executor, geometry, shared_video).await {
                                            screen = sc;
                                            reconnect.on_connected();
                                            println!("scrcpy stream reconnected (WebRTC session preserved).");
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if tick_count % 6 == 0 {
                        if let Ok(sc) = opts.adb.screen_state(&opts.serial).await {
                            if sc.locked && !screen.locked {
                                tracing::info!("device entered lock screen; streaming and input remain enabled");
                            }
                            screen = sc;
                        }
                        if auto_display {
                            if let Ok(displays) = opts.adb.list_displays(&opts.serial).await {
                                if let Some(active) = active_display_id(&displays) {
                                    if Some(active) != stream.display_id {
                                        println!("Fold/display switch detected: display {:?} -> {active}; following active screen...", stream.display_id);
                                        if reopen_scrcpy_preserving_session(opts, stream, cfg, auto_display, &executor, geometry, shared_video).await.is_ok() {
                                            reconnect.on_connected();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                _ = adaptive_tick.tick() => {
                    let sample = rtcp_stats.lock().await.sample;
                    match adaptive.observe(sample) {
                        BitrateAdjustment::Hold => {}
                        BitrateAdjustment::Decrease(tier) | BitrateAdjustment::Increase(tier) => {
                            tracing::info!(
                                "adaptive bitrate: loss={:.2}% rtt={:?}ms -> {}kbps@{}fps",
                                sample.fraction_lost * 100.0,
                                sample.rtt_ms.map(|v| v.round() as u64),
                                tier.bitrate / 1000,
                                tier.fps
                            );
                            cfg.bitrate = tier.bitrate;
                            cfg.fps = tier.fps;
                            if reopen_scrcpy_preserving_session(opts, stream, cfg, auto_display, &executor, geometry, shared_video).await.is_ok() {
                                reconnect.on_connected();
                            }
                        }
                    }
                }
                _ = async {
                    while !shared_video.eof.load(Ordering::SeqCst) {
                        shared_video.notify.notified().await;
                    }
                } => {
                    match reconnect.on_disconnect(DisconnectKind::ScrcpyEof) {
                        ReconnectDecision::RetryScrcpy { delay, attempt } => {
                            println!(
                                "scrcpy stream lost; reconnecting in {:.1}s (attempt {}/{})...",
                                delay.as_secs_f64(),
                                attempt,
                                reconnect.max_attempts
                            );
                            tokio::time::sleep(delay).await;
                            if ConnectionKind::from_serial(&opts.serial) == ConnectionKind::Wireless {
                                let state = opts.adb.get_state(&opts.serial).await.unwrap_or_default();
                                if state != "device" {
                                    let _ = opts.adb.connect(&opts.serial).await;
                                }
                            }
                            match reopen_scrcpy_preserving_session(opts, stream, cfg, auto_display, &executor, geometry, shared_video).await {
                                Ok(sc) => {
                                    screen = sc;
                                    reconnect.on_connected();
                                    println!("scrcpy stream reconnected (WebRTC session preserved).");
                                }
                                Err(e) => {
                                    tracing::warn!("scrcpy reconnect attempt failed: {e}");
                                }
                            }
                        }
                        _ => {
                            stop_reason.set("video_eof");
                            exit_all = true;
                            break 'bridge;
                        }
                    }
                }
            }
        }

        video_task.abort();
        audio_task.abort();
        if let Some(t) = phone_audio_task {
            t.abort();
        }
        if let Some(t) = stdin_task {
            t.abort();
        }
        let _ = peer.pc.close().await;

        if exit_all {
            break 'session;
        }
        if reconnect_session {
            match reconnect.on_disconnect(DisconnectKind::SessionClosed) {
                ReconnectDecision::RetryFullSession { delay, attempt } => {
                    println!(
                        "Skydive session disconnected; rebuilding in {:.1}s (attempt {}/{})...",
                        delay.as_secs_f64(),
                        attempt,
                        reconnect.max_attempts
                    );
                    tokio::time::sleep(delay).await;
                    continue 'session;
                }
                _ => {
                    stop_reason.set("session_closed");
                    break 'session;
                }
            }
        }
    }

    let final_frames = shared_video.feed.lock().await.frame_count;
    let snap = geometry.load();
    Ok(SessionSummary {
        session_id: last_session_id,
        video_width: snap.video_w,
        video_height: snap.video_h,
        frames_received: final_frames,
        actions_executed: actions_executed.load(Ordering::SeqCst),
        stop_reason: stop_reason.get(),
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
        ComputerCommand::Fling { .. } => "computer.fling",
        ComputerCommand::Pinch { .. } => "computer.pinch",
        ComputerCommand::LongPress { .. } => "computer.long_press",
        ComputerCommand::Gesture { .. } => "computer.gesture",
        ComputerCommand::LaunchApp { .. } => "computer.launch_app",
        ComputerCommand::TapText { .. } => "computer.tap_text",
        ComputerCommand::Unknown => "computer.other",
    }
}

#[cfg(test)]
mod model_selection_tests {
    use super::*;
    use crate::cli::SpeedMode;

    #[test]
    fn effective_model_maps_speed_and_honors_explicit_override() {
        let mut opts = SessionOptions::for_device(
            Adb::new(PathBuf::from("/bin/true")),
            "fake",
            ScrcpyConfig::default(),
            PathBuf::from("/tmp/auth.json"),
            "http://127.0.0.1:1",
        );
        assert_eq!(opts.effective_model(), "sd-fast");

        opts.speed = SpeedMode::Ultrafast;
        assert_eq!(opts.effective_model(), "sd-ultrafast");

        opts.model = Some("  sd-custom-2  ".to_owned());
        assert_eq!(opts.effective_model(), "sd-custom-2");

        opts.model = Some("   ".to_owned());
        assert_eq!(opts.effective_model(), "sd-ultrafast");
    }
}
