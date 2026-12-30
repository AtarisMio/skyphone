use std::io::IsTerminal;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use bytes::Bytes;
use futures_util::{stream::BoxStream, StreamExt};
use serde::Serialize;
use tokio::sync::{broadcast, mpsc, Mutex, Notify};
use webrtc::media::Sample;
use webrtc::peer_connection::peer_connection_state::RTCPeerConnectionState;
use webrtc::rtp_transceiver::rtp_codec::RTPCodecType;

use crate::adapter::AdapterFrame;
use crate::auth::{ensure_valid_credentials, DEFAULT_TOKEN_URL};
use crate::cli::IosVideo;
use crate::geometry::{GeometrySnapshot, GeometryTracker};
use crate::media::audio::{MicrophoneCapture, OpusVoipEncoder};
use crate::media::webrtc::{create_peer_and_offer_with_codec, RtcpStats};
use crate::scrcpy::VideoCodec;
use crate::skydive::cloud::{CloudRequest, SESSION_CREATED_TIMEOUT};
use crate::skydive::events::{
    build_command_results, build_input_text_append, unix_millis_f64, CommandResult,
    ComputerCommand, ServerEvent,
};
use crate::skydive::handshake::{create_session_with_config, SessionConfig, TargetDevice};
use crate::skydive::{
    desktop_voice_uplink, flush_data_channel_on_exit, preview_taps, ActionLogEntry, PeerGuard,
    PreviewPixels, PreviewTap, SessionObserver, SessionSummary,
};

use super::actions::{build_wda_swipe_actions, build_wda_tap_actions, IosActionExecutor};
use super::discovery::{infer_scale, png_dimensions, simulator_screenshot_bytes};
use super::geometry::{IosCoordMapper, IosScreenGeometry};
use super::video::{IosFrameSource, IosH264Encoder, IosStreamMetrics};
use super::wda::WdaClient;

pub struct IosSessionOptions {
    pub video: IosVideo,
    pub udid: String,
    pub is_simulator: bool,
    pub device_name: String,
    pub wda_url: String,
    /// Only for control of a physical USB target with no explicit endpoint.
    pub manage_wda: bool,
    pub mjpeg_url: Option<String>,
    pub max_long_edge: u32,
    pub fps: u32,
    pub bitrate: u32,
    pub platform: String,
    pub reasoning: String,
    pub speed: crate::cli::SpeedTier,
    pub model: Option<String>,
    pub text: Option<String>,
    pub voice: bool,
    pub interactive_stdin: bool,
    pub sd_url: String,
    pub auth_file: PathBuf,
    pub action_log: Option<Arc<Mutex<Vec<ActionLogEntry>>>>,
    pub once: bool,
    pub max_duration: Option<f64>,
    pub instruction_rx: Option<mpsc::UnboundedReceiver<String>>,
    pub stop_rx: Option<tokio::sync::watch::Receiver<bool>>,
    pub voice_rx: Option<tokio::sync::watch::Receiver<bool>>,
    pub observer: Option<Arc<dyn crate::skydive::SessionObserver>>,
}

impl IosSessionOptions {
    pub fn for_device(
        udid: impl Into<String>,
        is_simulator: bool,
        auth_file: PathBuf,
        sd_url: impl Into<String>,
    ) -> Self {
        Self {
            video: IosVideo::Wda,
            udid: udid.into(),
            is_simulator,
            device_name: "iPhone".to_owned(),
            wda_url: super::discovery::default_wda_url(),
            manage_wda: std::env::var_os("SKYPHONE_WDA_URL").is_none(),
            mjpeg_url: None,
            max_long_edge: 1056,
            fps: IosVideo::Wda.default_fps(),
            bitrate: 2_000_000,
            platform: "macos".to_owned(),
            reasoning: "low".to_owned(),
            speed: crate::cli::SpeedTier::Default,
            model: None,
            text: None,
            voice: false,
            interactive_stdin: false,
            sd_url: sd_url.into(),
            auth_file,
            action_log: None,
            once: true,
            max_duration: Some(15.0),
            instruction_rx: None,
            stop_rx: None,
            voice_rx: None,
            observer: None,
        }
    }
}

impl Clone for IosSessionOptions {
    fn clone(&self) -> Self {
        Self {
            video: self.video,
            udid: self.udid.clone(),
            is_simulator: self.is_simulator,
            device_name: self.device_name.clone(),
            wda_url: self.wda_url.clone(),
            manage_wda: self.manage_wda,
            mjpeg_url: self.mjpeg_url.clone(),
            max_long_edge: self.max_long_edge,
            fps: self.fps,
            bitrate: self.bitrate,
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
            once: self.once,
            max_duration: self.max_duration,
            instruction_rx: None,
            stop_rx: self.stop_rx.clone(),
            voice_rx: self.voice_rx.clone(),
            observer: self.observer.clone(),
        }
    }
}

impl std::fmt::Debug for IosSessionOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IosSessionOptions")
            .field("video", &self.video)
            .field("udid", &self.udid)
            .field("is_simulator", &self.is_simulator)
            .field("device_name", &self.device_name)
            .field("wda_url", &self.wda_url)
            .field("max_long_edge", &self.max_long_edge)
            .field("fps", &self.fps)
            .field("bitrate", &self.bitrate)
            .field("speed", &self.speed)
            .field("once", &self.once)
            .field("max_duration", &self.max_duration)
            .field("has_observer", &self.observer.is_some())
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct IosSessionSummary {
    #[serde(flatten)]
    pub base: SessionSummary,
    pub metrics: IosStreamMetrics,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct IosDryRunReport {
    pub udid: String,
    pub device_name: String,
    pub video_width: u32,
    pub video_height: u32,
    pub points_width: Option<f64>,
    pub points_height: Option<f64>,
    pub scale: Option<f64>,
    pub frames: u64,
    pub elapsed_secs: f64,
    pub fps: f64,
    pub avg_capture_ms: f64,
    pub avg_encode_ms: f64,
    pub source: String,
}

/// Resolves current screen geometry from WDA when reachable, otherwise from `simctl` PNG headers.
pub async fn probe_screen_geometry(
    wda: &WdaClient,
    udid: &str,
    is_simulator: bool,
) -> Result<IosScreenGeometry> {
    let wda_err = match wda.screen_metrics().await {
        Ok(geo) => return Ok(geo),
        Err(e) => e,
    };
    if is_simulator {
        let png = simulator_screenshot_bytes(udid).await?;
        if let Some((w, h)) = png_dimensions(&png) {
            let (pw, ph) = if w > h { (h, w) } else { (w, h) };
            let scale = infer_scale(pw, ph, "");
            let screen = IosScreenGeometry::portrait(pw, ph, scale);
            return Ok(if w > h {
                screen.with_orientation(super::IosOrientation::LandscapeLeft)
            } else {
                screen
            });
        }
    }
    Err(wda_err).with_context(|| {
        format!(
            "Cannot read screen geometry for {udid}. Check WebDriverAgent at {}",
            wda.base_url
        )
    })
}

struct VideoFrame {
    size: (u32, u32),
    data: Bytes,
    keyframe: bool,
    source: &'static str,
    capture: Duration,
    encode: Duration,
}

impl VideoFrame {
    fn record(&self, metrics: &mut IosStreamMetrics) {
        metrics.frames_captured += 1;
        metrics.frames_encoded += 1;
        metrics.last_capture_ms = self.capture.as_secs_f64() * 1000.0;
        metrics.last_encode_ms = self.encode.as_secs_f64() * 1000.0;
        metrics.total_capture_ms += metrics.last_capture_ms;
        metrics.total_encode_ms += metrics.last_encode_ms;
        metrics.source = self.source.to_owned();
    }
}

enum VideoInput {
    #[cfg(target_os = "macos")]
    Usb(super::usb::UsbStream),
    Wda {
        source: IosFrameSource,
        encoder: Option<Box<IosH264Encoder>>,
    },
}

impl VideoInput {
    fn start(opts: &IosSessionOptions, wda: &WdaClient) -> Result<Self> {
        match opts.video {
            #[cfg(target_os = "macos")]
            IosVideo::Usb => Ok(Self::Usb(super::usb::UsbStream::start(opts)?)),
            #[cfg(not(target_os = "macos"))]
            IosVideo::Usb => anyhow::bail!("USB iPhone screen capture requires macOS"),
            IosVideo::Wda => Ok(Self::Wda {
                source: IosFrameSource::new(&opts.udid, opts.is_simulator, wda.clone(), opts.fps),
                encoder: Some(Box::new(IosH264Encoder::new(
                    opts.max_long_edge,
                    opts.fps,
                    opts.bitrate,
                )?)),
            }),
        }
    }

    async fn next(
        &mut self,
        force_idr: bool,
        observer: Option<&dyn crate::skydive::SessionObserver>,
    ) -> Result<VideoFrame> {
        match self {
            #[cfg(target_os = "macos")]
            Self::Usb(stream) => {
                let started = Instant::now();
                let frame = stream
                    .next_frame(
                        force_idr || observer.is_some_and(|obs| obs.preview_needs_keyframe()),
                    )
                    .await?;
                let capture = started.elapsed();
                if let Some(obs) = observer {
                    obs.on_encoded_frame(crate::skydive::EncodedVideoFrame {
                        codec: VideoCodec::H264,
                        keyframe: frame.keyframe,
                        data: frame.data.clone(),
                    });
                }
                Ok(VideoFrame {
                    size: frame.size,
                    data: frame.data,
                    keyframe: frame.keyframe,
                    source: "usb_videotoolbox",
                    capture,
                    // The worker hands us encoded packets. No Rust re-encode.
                    encode: Duration::ZERO,
                })
            }
            Self::Wda { source, encoder } => loop {
                let (image, capture, name) = source.next_image().await?.context("iOS video EOF")?;
                if let Some(obs) = observer {
                    obs.on_preview_image(&image, image.starts_with(&[0xff, 0xd8]));
                }
                let started = Instant::now();
                let mut enc = encoder.take().unwrap();
                let (returned, events) = tokio::task::spawn_blocking(move || {
                    if force_idr {
                        enc.request_keyframe();
                    }
                    let events = enc.encode_image(&image);
                    (enc, events)
                })
                .await?;
                let size = returned.current_size();
                *encoder = Some(returned);
                for event in events? {
                    if let AdapterFrame::VideoFrame { keyframe, data, .. } = event {
                        return Ok(VideoFrame {
                            size: size.expect("encoded iOS frame without dimensions"),
                            keyframe,
                            data,
                            source: name,
                            capture,
                            encode: started.elapsed(),
                        });
                    }
                }
                // OpenH264 may skip frames to stay within its bitrate target.
            },
        }
    }
}

struct IosPipeline {
    frames: broadcast::Sender<(Bytes, bool)>,
    keyframe_requested: Arc<AtomicBool>,
    geometry: Arc<GeometryTracker>,
    metrics: Arc<Mutex<IosStreamMetrics>>,
    task: tokio::task::JoinHandle<Result<()>>,
}

impl Drop for IosPipeline {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl IosPipeline {
    async fn start(opts: &IosSessionOptions, wda: &WdaClient) -> Result<Self> {
        let mut input = VideoInput::start(opts, wda)?;
        let observer = opts.observer.clone();
        // No remote session or input until the selected phone produces video.
        let first = input.next(true, observer.as_deref()).await?;
        let geometry =
            GeometryTracker::new(GeometrySnapshot::passthrough(first.size.0, first.size.1));
        // Keep H.264 reference frames in order, with a bounded latency budget.
        let frames = broadcast::Sender::new(4);
        let keyframe_requested = Arc::new(AtomicBool::new(false));
        let metrics = Arc::new(Mutex::new(IosStreamMetrics::default()));
        let task = {
            let geometry = geometry.clone();
            let frames = frames.clone();
            let keyframe_requested = keyframe_requested.clone();
            let metrics = metrics.clone();
            tokio::spawn(async move {
                let mut frame = first;
                loop {
                    let (w, h) = frame.size;
                    let prev = geometry.load();
                    if (prev.video_w, prev.video_h) != (w, h) {
                        geometry.update_video_size(w, h);
                    }
                    frame.record(&mut *metrics.lock().await);
                    // No WebRTC subscriber during local preview or handshake.
                    let _ = frames.send((frame.data, frame.keyframe));
                    let idr = keyframe_requested.swap(false, Ordering::Relaxed);
                    frame = input.next(idr, observer.as_deref()).await?;
                }
            })
        };
        Ok(Self {
            frames,
            keyframe_requested,
            geometry,
            metrics,
            task,
        })
    }
}

/// Measure capture locally. USB needs neither a WDA session nor an account.
pub async fn dry_run_ios(opts: &IosSessionOptions, duration_secs: f64) -> Result<IosDryRunReport> {
    anyhow::ensure!(
        duration_secs.is_finite() && duration_secs > 0.0,
        "invalid iOS dry-run duration"
    );
    let wda = WdaClient::new(&opts.wda_url, opts.mjpeg_url.clone()).with_video_tuning(opts.fps, 40);
    let screen = match opts.video {
        IosVideo::Wda => Some(probe_screen_geometry(&wda, &opts.udid, opts.is_simulator).await?),
        IosVideo::Usb => None,
    };
    let mut input = VideoInput::start(opts, &wda)?;
    // Don't count the one-time camera permission prompt, discovery or warmup.
    let mut size = input.next(true, None).await?.size;
    let mut m = IosStreamMetrics::default();
    let started = tokio::time::Instant::now();
    let deadline = started + Duration::from_secs_f64(duration_secs.clamp(1.0, 30.0));
    while let Ok(result) = tokio::time::timeout_at(deadline, input.next(false, None)).await {
        let frame = result?;
        size = frame.size;
        frame.record(&mut m);
    }
    anyhow::ensure!(
        m.frames_encoded > 0,
        "no new frames received during iOS dry run"
    );
    let elapsed = started.elapsed().as_secs_f64();
    Ok(IosDryRunReport {
        udid: opts.udid.clone(),
        device_name: opts.device_name.clone(),
        video_width: size.0,
        video_height: size.1,
        points_width: screen.map(|s| s.oriented_points().0),
        points_height: screen.map(|s| s.oriented_points().1),
        scale: screen.map(|s| s.scale),
        frames: m.frames_encoded,
        elapsed_secs: elapsed,
        fps: m.frames_encoded as f64 / elapsed,
        avg_capture_ms: m.avg_capture_ms(),
        avg_encode_ms: m.avg_encode_ms(),
        source: m.source,
    })
}

enum IosPreviewOutcome {
    Stopped,
    Upgrade,
}

/// Streams local iOS preview frames to the observer without credentials or Skydive.
/// A desktop request borrows the preview and returns it when its cloud peer closes.
pub async fn run_local_ios_preview(mut opts: IosSessionOptions) -> Result<IosSessionSummary> {
    if let Some(obs) = &opts.observer {
        obs.on_phase(crate::skydive::SessionPhase::Connecting);
    }
    let wda = WdaClient::new(&opts.wda_url, opts.mjpeg_url.clone()).with_video_tuning(opts.fps, 40);
    let mut video = IosPipeline::start(&opts, &wda).await?;
    let retry = opts
        .observer
        .as_ref()
        .and_then(|obs| obs.on_local_preview())
        .context("local preview requires an observer")?;
    run_with_video(&mut opts, &wda, &mut video, IosControl::Preview(retry)).await
}

enum IosControl {
    Preview(tokio::sync::oneshot::Receiver<()>),
    Requested(crate::auth::AuthCredentials),
}

pub(super) struct ReadyControl {
    pub(super) wda: WdaClient,
    pub(super) screen: IosScreenGeometry,
    pub(super) epoch: u64,
}

// An interruption pauses injection. Only a freshly measured XCTest session can resume it.
pub(super) enum ControlChange {
    #[cfg(target_os = "macos")]
    Interrupted,
    #[cfg(target_os = "macos")]
    Restored(ReadyControl),
}

pub(super) type ControlUpdates = BoxStream<'static, Result<ControlChange>>;

async fn prepare_control(
    opts: &IosSessionOptions,
    wda: &WdaClient,
    geometry: &Arc<GeometryTracker>,
) -> Result<(ReadyControl, ControlUpdates)> {
    #[cfg(target_os = "macos")]
    if opts.manage_wda && opts.video == IosVideo::Usb && !opts.is_simulator {
        return super::managed_wda::prepare(&opts.udid, opts.observer.as_deref(), geometry.clone())
            .await;
    }
    let epoch = geometry.load().rotation_epoch;
    let screen = probe_screen_geometry(wda, &opts.udid, opts.is_simulator).await?;
    Ok((
        ReadyControl {
            wda: wda.clone(),
            screen,
            epoch,
        },
        futures_util::stream::pending().boxed(),
    ))
}

/// Signing and starting XCTest can outlive the screen the user acted on.
#[derive(Debug, thiserror::Error)]
#[error("iPhone control is ready. Try again.")]
pub struct PreviewTapExpired;

struct IosInput {
    executor: IosActionExecutor<SessionTransport>,
    screen_epoch: u64,
    changes: futures_util::stream::Peekable<ControlUpdates>,
    interrupted: bool,
}

impl IosInput {
    fn executor(
        opts: &IosSessionOptions,
        geometry: &Arc<GeometryTracker>,
        ready: ReadyControl,
    ) -> IosActionExecutor<SessionTransport> {
        let transport = Arc::new(SessionTransport {
            udid: opts.udid.clone(),
            is_simulator: opts.is_simulator,
            wda: ready.wda,
        });
        IosActionExecutor::new(&opts.udid, transport, Arc::clone(geometry), ready.screen)
    }

    async fn connect(
        opts: &IosSessionOptions,
        wda: &WdaClient,
        geometry: &Arc<GeometryTracker>,
    ) -> Result<Self> {
        let (ready, changes) = prepare_control(opts, wda, geometry).await?;
        Ok(Self {
            screen_epoch: ready.epoch,
            executor: Self::executor(opts, geometry, ready),
            changes: changes.peekable(),
            interrupted: false,
        })
    }

    #[cfg(target_os = "macos")]
    fn restore(&mut self, opts: &IosSessionOptions, ready: ReadyControl) {
        self.screen_epoch = ready.epoch;
        self.executor = Self::executor(opts, &self.executor.geometry, ready);
        self.interrupted = false;
    }

    async fn preview_input(
        &mut self,
        tap: &PreviewTap,
        epoch: u64,
        started: Instant,
    ) -> Result<()> {
        anyhow::ensure!(!self.interrupted, "iPhone control is reconnecting");
        tokio::select! {
            biased;
            Some(_) = std::pin::Pin::new(&mut self.changes).peek() => anyhow::bail!("iPhone control changed"),
            result = self.executor.preview_input(&mut self.screen_epoch, tap, epoch, started) => result,
        }
    }
}

impl IosActionExecutor<SessionTransport> {
    async fn preview_input(
        &mut self,
        screen_epoch: &mut u64,
        tap: &PreviewTap,
        epoch: u64,
        started: Instant,
    ) -> Result<()> {
        self.refresh_screen(screen_epoch).await?;
        self.transport.wda.ensure_session().await?;
        let snap = self.geometry.load();
        let pixels = tap.pixels(snap.video_w, snap.video_h)?;
        anyhow::ensure!(
            epoch == snap.rotation_epoch
                && self.screen.orientation.is_landscape() == (snap.video_w > snap.video_h),
            "Preview size changed"
        );
        anyhow::ensure!(
            started.elapsed() < Duration::from_secs(2),
            PreviewTapExpired
        );
        anyhow::ensure!(!tap.reply.is_closed(), "Preview input cancelled");
        // Map both endpoints against one frame without moving the cloud cursor.
        let mapper = IosCoordMapper::from_snapshot(self.screen, &snap);
        let point = |x: u32, y: u32| mapper.video_to_points(f64::from(x), f64::from(y));
        let actions = match pixels {
            PreviewPixels::Tap { x, y } => {
                let (x, y) = point(x, y);
                build_wda_tap_actions(x, y)
            }
            PreviewPixels::Swipe {
                x,
                y,
                to_x,
                to_y,
                duration_ms,
            } => {
                let (x, y) = point(x, y);
                let (to_x, to_y) = point(to_x, to_y);
                build_wda_swipe_actions(x, y, to_x, to_y, u64::from(duration_ms))
            }
            PreviewPixels::Key { key } => {
                return self
                    .transport
                    .wda
                    .preview_key(key, self.transport.is_simulator)
                    .await;
            }
        };
        self.transport.wda.preview_actions(actions).await
    }

    async fn refresh_screen(&mut self, screen_epoch: &mut u64) -> Result<()> {
        let snap = self.geometry.load();
        if *screen_epoch != snap.rotation_epoch
            || self.screen.orientation.is_landscape() != (snap.video_w > snap.video_h)
        {
            let t = &self.transport;
            let screen = probe_screen_geometry(&t.wda, &t.udid, t.is_simulator).await?;
            self.set_screen(screen);
            *screen_epoch = snap.rotation_epoch;
        }
        Ok(())
    }
}

// The enclosing select cancels both initial WDA setup and in-flight input
// on Stop, upgrade or USB loss. Telemetry and frames continue while Xcode runs.
async fn local_taps(
    opts: &IosSessionOptions,
    wda: &WdaClient,
    geometry: &Arc<GeometryTracker>,
    input: &mut Option<IosInput>,
) -> std::convert::Infallible {
    let mut taps = preview_taps(opts.observer.as_deref());
    loop {
        tokio::select! {
            biased;
            Some(update) = async {
                match input.as_mut() {
                    Some(link) => link.changes.next().await,
                    None => std::future::pending().await,
                }
            } => {
                taps = preview_taps(opts.observer.as_deref());
                match update {
                    #[cfg(target_os = "macos")]
                    Ok(ControlChange::Interrupted) => {
                        input.as_mut().unwrap().interrupted = true;
                        if let Some(observer) = &opts.observer {
                            observer.on_ios_control_progress("status.log.wdaRestoring");
                        }
                    }
                    #[cfg(target_os = "macos")]
                    Ok(ControlChange::Restored(ready)) => input.as_mut().unwrap().restore(opts, ready),
                    Err(error) => {
                        tracing::warn!("Lost preview control: {error}");
                        *input = None;
                    }
                }
            }
            tap = taps.recv() => {
                let Some(tap) = tap else {return std::future::pending().await;};
                if tap.reply.is_closed() {
                    continue;
                }
                let started = Instant::now();
                let epoch = geometry.load().rotation_epoch;
                if input.is_none() {
                    let prepared = IosInput::connect(opts, wda, geometry).await;
                    match prepared {
                        Ok(link) => *input = Some(link),
                        Err(error) => {
                            let _ = tap.reply.send(Err(error));
                            continue;
                        }
                    }
                }
                let result = input.as_mut().unwrap().preview_input(&tap, epoch, started).await;
                let _ = tap.reply.send(result);
            }
        }
    }
}

async fn stop_requested(mut stop: Option<tokio::sync::watch::Receiver<bool>>) {
    match stop.as_mut() {
        Some(rx) => {
            let _ = rx.wait_for(|s| *s).await;
        }
        None => std::future::pending::<()>().await,
    }
}

async fn stopped_summary(video: &IosPipeline) -> IosSessionSummary {
    let m = video.metrics.lock().await.clone();
    let snap = video.geometry.load();
    IosSessionSummary {
        base: SessionSummary {
            session_id: None,
            video_width: snap.video_w,
            video_height: snap.video_h,
            frames_received: m.frames_captured,
            actions_executed: 0,
            stop_reason: "stopped".to_owned(),
        },
        metrics: m,
    }
}

async fn run_with_video(
    opts: &mut IosSessionOptions,
    wda: &WdaClient,
    video: &mut IosPipeline,
    mut control: IosControl,
) -> Result<IosSessionSummary> {
    let mut input: Option<IosInput> = None;
    loop {
        let retry = match control {
            IosControl::Preview(retry) => retry,
            IosControl::Requested(creds) => {
                // Xcode can take a while on the first launch. Keep displaying
                // frames, but cancel immediately on Stop or camera disconnect.
                let shutdown = crate::signal::shutdown_future().await?;
                let prepared = tokio::select! {
                    biased;
                    _ = shutdown => return Ok(stopped_summary(video).await),
                    _ = stop_requested(opts.stop_rx.clone()) => return Ok(stopped_summary(video).await),
                    result = &mut video.task => {
                        result??;
                        anyhow::bail!("iOS video stream ended");
                    }
                    result = async {
                        match input.take().filter(|i| !i.interrupted) {
                            Some(link) => Ok(link),
                            None => IosInput::connect(opts, wda, &video.geometry).await,
                        }
                    } => result,
                };
                let error = match prepared {
                    Ok(mut link) => {
                        match run_ios_bridge(opts, &creds, video, &mut link, None).await {
                            Err(error)
                                if opts.video == IosVideo::Usb
                                    && error.is::<crate::skydive::handshake::SkydiveError>() =>
                            {
                                input = Some(link);
                                error
                            }
                            #[cfg(target_os = "macos")]
                            Err(error) if error.is::<super::SetupError>() => error,
                            result => return result,
                        }
                    }
                    Err(error) if opts.video == IosVideo::Usb => error,
                    Err(error) => return Err(error),
                };
                let Some(retry) = opts.observer.as_ref().and_then(|obs| {
                    match error.downcast_ref::<crate::skydive::handshake::SkydiveError>() {
                        Some(e) => obs.on_handshake_failed(e),
                        None => obs.on_ios_control_unavailable(&error),
                    }
                }) else {
                    return Err(error);
                };
                retry
            }
        };
        let outcome = tokio::select! {
            biased;
            result = &mut video.task => {
                result??;
                anyhow::bail!("iOS video stream ended");
            }
            result = wait_for_ios_local_preview(opts, &video.metrics, &video.geometry, retry) => result?,
            never = local_taps(opts, wda, &video.geometry, &mut input) => match never {},
        };
        match outcome {
            IosPreviewOutcome::Stopped => return Ok(stopped_summary(video).await),
            IosPreviewOutcome::Upgrade => {
                if let Some(obs) = &opts.observer {
                    obs.on_phase(crate::skydive::SessionPhase::Connecting);
                    if let Some(request) = obs.take_cloud_request() {
                        let result = tokio::select! {
                            biased;
                            _ = stop_requested(opts.stop_rx.clone()) => return Ok(stopped_summary(video).await),
                            result = run_desktop_request(opts, request, obs.as_ref(), wda, video, &mut input) => result,
                        };
                        // A failed video task ends the device session. Cloud failures
                        // only end this request and never replay it after reconnect.
                        if video.task.is_finished() {
                            result?;
                            anyhow::bail!("iOS video stream ended");
                        }
                        if let Err(e) = result {
                            obs.on_cloud_error(&e);
                        }
                        control = IosControl::Preview(
                            obs.on_local_preview()
                                .context("local preview requires an observer")?,
                        );
                        continue;
                    }
                }
                control = match ensure_valid_credentials(&opts.auth_file, DEFAULT_TOKEN_URL).await {
                    Ok(creds) => IosControl::Requested(creds),
                    Err(err) => {
                        let Some(retry) = opts.observer.as_ref().and_then(|obs| {
                            obs.on_handshake_failed(
                                &crate::skydive::handshake::SkydiveError::Unauthorized,
                            )
                        }) else {
                            return Err(err);
                        };
                        IosControl::Preview(retry)
                    }
                };
            }
        }
    }
}

/// The device stop signal stays with the preview. Only the temporary peer
/// observes the activation's microphone, instruction and cancellation channels.
async fn run_desktop_request(
    local: &IosSessionOptions,
    request: CloudRequest,
    observer: &dyn SessionObserver,
    wda: &WdaClient,
    video: &mut IosPipeline,
    input: &mut Option<IosInput>,
) -> Result<()> {
    let mut opts = IosSessionOptions {
        stop_rx: Some(request.stop_rx),
        voice_rx: Some(request.voice_rx),
        instruction_rx: Some(request.instruction_rx),
        speed: request.speed,
        reasoning: request.reasoning,
        text: None,
        interactive_stdin: false,
        voice: false,
        once: false,
        max_duration: None,
        ..local.clone()
    };
    let creds = tokio::select! {
        biased;
        _ = stop_requested(opts.stop_rx.clone()) => return Ok(()),
        result = &mut video.task => {
            result??;
            anyhow::bail!("iOS video stream ended");
        }
        result = async {
            let creds = ensure_valid_credentials(&opts.auth_file, DEFAULT_TOKEN_URL).await?;
            if input.is_none() {
                *input = Some(IosInput::connect(&opts, wda, &video.geometry).await?);
            }
            Ok::<_, anyhow::Error>(creds)
        } => result?,
    };
    let link = input.as_mut().unwrap();
    anyhow::ensure!(!link.interrupted, "iPhone control is reconnecting");
    // Keep the same WDA session, but a new peer must never continue a drag
    // that was interrupted when the previous peer stopped.
    link.executor = IosActionExecutor::new(
        &opts.udid,
        Arc::clone(&link.executor.transport),
        Arc::clone(&video.geometry),
        link.executor.screen,
    );
    let summary = run_ios_bridge(&mut opts, &creds, video, link, Some(observer)).await?;
    match summary.base.stop_reason.as_str() {
        "stopped" | "computer_hangup" | "server_closed" => Ok(()),
        reason => anyhow::bail!("iOS cloud session ended: {reason}"),
    }
}

async fn wait_for_ios_local_preview(
    opts: &IosSessionOptions,
    metrics: &Mutex<IosStreamMetrics>,
    geometry: &GeometryTracker,
    retry: tokio::sync::oneshot::Receiver<()>,
) -> Result<IosPreviewOutcome> {
    let stop = stop_requested(opts.stop_rx.clone());
    tokio::pin!(stop);
    let mut telemetry_tick = tokio::time::interval(Duration::from_secs(1));
    telemetry_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    telemetry_tick.tick().await;
    let initial_frames = metrics.lock().await.frames_captured;
    let started = Instant::now();
    tokio::pin!(retry);
    loop {
        tokio::select! {
            biased;
            _ = &mut stop => return Ok(IosPreviewOutcome::Stopped),
            res = &mut retry => {
                return if res.is_ok() {
                    Ok(IosPreviewOutcome::Upgrade)
                } else {
                    Ok(IosPreviewOutcome::Stopped)
                };
            }
            _ = telemetry_tick.tick() => {
                if let Some(obs) = &opts.observer {
                    let frames = metrics.lock().await.frames_captured;
                    let snap = geometry.load();
                    let elapsed = started.elapsed().as_secs_f64().max(0.001);
                    obs.on_telemetry(&crate::skydive::SessionTelemetry {
                        phase: crate::skydive::SessionPhase::Connecting,
                        device_name: opts.device_name.clone(),
                        fps: (frames - initial_frames) as f64 / elapsed,
                        bitrate_kbps: opts.bitrate / 1000,
                        rtt_ms: None,
                        width: snap.video_w,
                        height: snap.video_h,
                        actions_executed: 0,
                        frames_received: frames,
                    });
                }
            }
        }
    }
}

/// Runs a full Skydive WebRTC + `skydive_v1` DataChannel session against an iOS simulator or iPhone.
pub async fn run_ios_session(mut opts: IosSessionOptions) -> Result<IosSessionSummary> {
    if let Some(obs) = &opts.observer {
        obs.on_phase(crate::skydive::SessionPhase::Connecting);
    }
    let wda = WdaClient::new(&opts.wda_url, opts.mjpeg_url.clone()).with_video_tuning(opts.fps, 40);
    let creds = ensure_valid_credentials(&opts.auth_file, DEFAULT_TOKEN_URL).await?;
    let mut video = IosPipeline::start(&opts, &wda).await?;
    run_with_video(&mut opts, &wda, &mut video, IosControl::Requested(creds)).await
}

async fn run_ios_bridge(
    opts: &mut IosSessionOptions,
    creds: &crate::auth::AuthCredentials,
    video: &mut IosPipeline,
    input: &mut IosInput,
    desktop: Option<&dyn SessionObserver>,
) -> Result<IosSessionSummary> {
    let IosPipeline {
        frames,
        keyframe_requested,
        geometry,
        metrics,
        task,
    } = video;
    let sigterm = crate::signal::sigterm_future()
        .await
        .context("failed to install SIGTERM handler")?;
    tokio::pin!(sigterm);
    let mut stop = std::pin::pin!(stop_requested(opts.stop_rx.clone()));
    let mut voice_rx = opts.voice_rx.clone();
    let mut current_phase = crate::skydive::SessionPhase::Connecting;
    let set_phase = |phase: crate::skydive::SessionPhase,
                     current: &mut crate::skydive::SessionPhase| {
        if *current != phase {
            *current = phase;
            if let Some(obs) = &opts.observer {
                obs.on_phase(phase);
            }
        }
    };
    let http_client = crate::http::build_http_client()?;
    let actions_executed = AtomicU64::new(0);

    let (peer, offer_sdp) = tokio::select! {
        biased;
        _ = &mut stop => return Ok(stopped_summary(video).await),
        result = create_peer_and_offer_with_codec(VideoCodec::H264) => result?,
    };
    let peer_guard = PeerGuard::new(&peer.pc);
    let stop_notify = Arc::new(Notify::new());
    let (dc_msg_tx, mut dc_msg_rx) = mpsc::unbounded_channel();
    let control_epoch = Arc::new(AtomicU64::new(0));
    let receiver_epoch = Arc::clone(&control_epoch);

    peer.data_channel.on_message(Box::new(move |msg| {
        let epoch = receiver_epoch.load(Ordering::SeqCst);
        let dc_msg_tx = dc_msg_tx.clone();
        Box::pin(async move {
            if msg.is_string {
                if let Ok(text) = String::from_utf8(msg.data.to_vec()) {
                    let _ = dc_msg_tx.send((epoch, text));
                }
            }
        })
    }));
    if desktop.is_some() {
        let stop = Arc::clone(&stop_notify);
        peer.data_channel.on_close(Box::new(move || {
            stop.notify_one();
            Box::pin(async {})
        }));
    }
    peer.pc.on_peer_connection_state_change(Box::new({
        let stop_notify = Arc::clone(&stop_notify);
        move |state| {
            let stop_notify = Arc::clone(&stop_notify);
            Box::pin(async move {
                tracing::info!("iOS WebRTC peer state: {state}");
                if matches!(
                    state,
                    RTCPeerConnectionState::Failed | RTCPeerConnectionState::Closed
                ) {
                    stop_notify.notify_one();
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

    let session_model = crate::cli::resolve_model(opts.speed, opts.model.as_deref());
    let session_client = if let Some(observer) = &opts.observer {
        tokio::select! {
            biased;
            _ = &mut stop => return Ok(stopped_summary(video).await),
            client = observer.authorize_model(&opts.sd_url, &session_model, creds) => client?,
        }
    } else {
        None
    };
    let config = SessionConfig {
        platform: opts.platform.clone(),
        reasoning_effort: opts.reasoning.clone(),
        model: Some(session_model.clone()),
        target: TargetDevice::Ios,
    };
    let session = create_session_with_config(
        session_client.as_ref().unwrap_or(&http_client),
        &opts.sd_url,
        creds,
        &offer_sdp,
        &config,
    );
    let hs = tokio::select! {
        biased;
        _ = &mut stop => None,
        _ = tokio::signal::ctrl_c() => None,
        _ = &mut sigterm => None,
        // A cable loss must cancel an outstanding offer immediately, even
        // when the endpoint is still waiting to send its HTTP response.
        result = &mut *task => {
            peer_guard.close().await;
            result??;
            anyhow::bail!("iOS video stream ended");
        }
        result = session => Some(result),
    };
    let hs = match hs {
        Some(Ok(answer)) => answer,
        other => {
            peer_guard.close().await;
            if let Some(Err(error)) = other {
                return Err(error.into());
            }
            return Ok(stopped_summary(video).await);
        }
    };
    let session_id = hs.session.id.clone();
    println!(
        "Connected iOS session {session_id} (model={}, reasoning={}, codec=h264, {}kbps@{}fps)",
        session_model,
        opts.reasoning,
        opts.bitrate / 1000,
        opts.fps
    );
    tokio::select! {
        biased;
        _ = &mut stop => return Ok(stopped_summary(video).await),
        result = peer.apply_answer_with_codec(&hs.transport.sdp, VideoCodec::H264) => result?,
    }

    let rtcp_stats = Arc::new(Mutex::new(RtcpStats::default()));
    for sender in peer.pc.get_senders().await {
        if let Some(track) = sender.track().await {
            if track.kind() == RTPCodecType::Video {
                let request = Arc::clone(keyframe_requested);
                peer.spawn_rtcp_keyframe_listener(
                    sender,
                    move || {
                        request.store(true, Ordering::Relaxed);
                    },
                    Arc::clone(&rtcp_stats),
                );
            }
        }
    }

    let video_track = Arc::clone(&peer.video_track);
    let pc_for_video = Arc::clone(&peer.pc);
    let request = Arc::clone(keyframe_requested);
    let duration = Duration::from_secs_f64(1.0 / opts.fps.max(1) as f64);
    let mut frames = frames.subscribe();
    // Unlike detached JoinHandles, the set cancels both senders on a forced
    // desktop shutdown or an early return from the data channel.
    let mut senders = tokio::task::JoinSet::<Result<()>>::new();
    senders.spawn(async move {
        loop {
            while pc_for_video.connection_state() != RTCPeerConnectionState::Connected {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            // A P frame depends on earlier packets. Start a fresh GOP after
            // connecting or falling behind instead of replaying an old image.
            frames = frames.resubscribe();
            request.store(true, Ordering::Relaxed);
            let mut waiting_for_idr = true;
            while pc_for_video.connection_state() == RTCPeerConnectionState::Connected {
                let (data, keyframe) = match frames.recv().await {
                    Ok(frame) => frame,
                    Err(broadcast::error::RecvError::Lagged(_)) => break,
                    Err(broadcast::error::RecvError::Closed) => {
                        anyhow::bail!("iOS video stream closed")
                    }
                };
                if waiting_for_idr && !keyframe {
                    continue;
                }
                waiting_for_idr = false;
                video_track
                    .write_sample(&Sample {
                        data,
                        duration,
                        ..Default::default()
                    })
                    .await
                    .context("sending iOS video over WebRTC")?;
            }
        }
    });

    let (mic_pcm_tx, mut mic_pcm_rx) = mpsc::unbounded_channel::<Vec<i16>>();
    let (voice_active, mut voice_flag) = tokio::sync::watch::channel(false);
    let mut mic_capture = None;
    // Desktop mute must stop capture even mid-gesture. The desktop uplink
    // owns the microphone and sends no silence or stale PCM while muted.
    let desktop_voice = desktop.map(|_| {
        voice_rx
            .take()
            .expect("desktop activation owns a voice channel")
    });
    let want_voice = opts.voice || voice_rx.as_ref().is_some_and(|rx| *rx.borrow());
    if want_voice {
        match MicrophoneCapture::start_pcm(mic_pcm_tx.clone()) {
            Ok(mic) => {
                voice_active.send_replace(true);
                mic_capture = Some(mic);
            }
            Err(e) => tracing::warn!("microphone unavailable for iOS session: {e}"),
        }
    }
    let audio_track = Arc::clone(&peer.audio_track);
    senders.spawn(async move {
        if let Some(enabled) = desktop_voice {
            return desktop_voice_uplink(enabled, None, audio_track).await;
        }
        let mut encoder = OpusVoipEncoder::new().ok();
        let mut tick = tokio::time::interval(Duration::from_millis(20));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            let voice_enabled = *voice_flag.borrow();
            tokio::select! {
                biased;
                changed = voice_flag.changed() => {
                    if changed.is_err() { return Ok(()); }
                    if !*voice_flag.borrow() {
                        while mic_pcm_rx.try_recv().is_ok() {}
                        tick.reset_immediately();
                    }
                }
                Some(pcm) = mic_pcm_rx.recv(), if voice_enabled => {
                    if let Some(enc) = encoder.as_mut() {
                        if let Ok(pkt) = enc.encode_frame(&pcm) {
                            let _ = audio_track.write_sample(&Sample {
                                data: pkt,
                                duration: Duration::from_millis(20),
                                ..Default::default()
                            }).await;
                        }
                    }
                }
                _ = tick.tick(), if !voice_enabled => {
                    if let Some(enc) = encoder.as_mut() {
                        if let Ok(pkt) = enc.encode_silence() {
                            let _ = audio_track.write_sample(&Sample {
                                data: pkt,
                                duration: Duration::from_millis(20),
                                ..Default::default()
                            }).await;
                        }
                    }
                }
            }
        }
    });

    let stdin_task = if opts.interactive_stdin && !opts.once && std::io::stdin().is_terminal() {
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
                if rt_handle.block_on(dc.send_text(payload)).is_err() {
                    break;
                }
            }
        }))
    } else {
        None
    };

    let deadline_sleep = tokio::time::sleep(
        opts.max_duration
            .map(|s| Duration::from_secs_f64(s.max(0.1)))
            .unwrap_or(Duration::from_secs(365 * 24 * 3600)),
    );
    tokio::pin!(deadline_sleep);
    let mut taps = preview_taps(opts.observer.as_deref());
    let mut instruction_rx = opts.instruction_rx.take();
    let mut session_created = false;
    let created_deadline = tokio::time::sleep(SESSION_CREATED_TIMEOUT);
    tokio::pin!(created_deadline);
    let mut telemetry_tick = tokio::time::interval(Duration::from_secs(1));
    telemetry_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    telemetry_tick.tick().await;

    let outcome: Result<String> = async {
        let stop_reason: String = 'bridge: loop {
            tokio::select! {
                biased;
                _ = &mut stop => break 'bridge "stopped".to_owned(),
                _ = &mut created_deadline, if desktop.is_some() && !session_created => {
                    anyhow::bail!("Timed out waiting for Skydive session.created");
                }
                result = &mut *task => {
                    result??;
                    anyhow::bail!("iOS video stream ended");
                }
                Some(result) = senders.join_next() => {
                    result??;
                    anyhow::bail!("iOS media sender ended");
                }
                _ = tokio::signal::ctrl_c() => {
                    break 'bridge "sigint".to_owned();
                }
                _ = &mut sigterm => {
                    break 'bridge "sigterm".to_owned();
                }
                _ = &mut deadline_sleep => {
                    break 'bridge "max_duration".to_owned();
                }
                _ = stop_notify.notified() => {
                    break 'bridge "peer_closed".to_owned();
                }
                _ = async {
                    match voice_rx.as_mut() {
                        Some(rx) => {
                            if rx.changed().await.is_err() {
                                std::future::pending::<()>().await;
                            }
                        }
                        None => std::future::pending::<()>().await,
                    }
                } => {
                    let want = voice_rx.as_mut().is_some_and(|rx| *rx.borrow_and_update());
                    if want && mic_capture.is_none() {
                        match MicrophoneCapture::start_pcm(mic_pcm_tx.clone()) {
                            Ok(mic) => {
                                voice_active.send_replace(true);
                                mic_capture = Some(mic);
                            }
                            Err(e) => tracing::warn!("microphone unavailable for iOS session: {e}"),
                        }
                    } else if !want && mic_capture.is_some() {
                        mic_capture = None;
                        voice_active.send_replace(false);
                    }
                }
                maybe_instruction = async {
                    match instruction_rx.as_mut() {
                        Some(rx) => rx.recv().await,
                        None => std::future::pending().await,
                    }
                }, if session_created && current_phase != crate::skydive::SessionPhase::Reconnecting => {
                    match maybe_instruction {
                        Some(text) => {
                            peer.data_channel
                                .send_text(build_input_text_append(&text).to_string())
                                .await?;
                            set_phase(crate::skydive::SessionPhase::Controlling, &mut current_phase);
                        }
                        None => instruction_rx = None,
                    }
                }
                _ = telemetry_tick.tick() => {
                    if let Some(obs) = &opts.observer {
                        let m = metrics.lock().await.clone();
                        let snap = geometry.load();
                        let rtt_ms = rtcp_stats.lock().await.sample.rtt_ms;
                        obs.on_telemetry(&crate::skydive::SessionTelemetry {
                            phase: current_phase,
                            device_name: opts.device_name.clone(),
                            fps: if m.last_capture_ms > 0.0 { 1000.0 / m.last_capture_ms.max(1.0) } else { 0.0 },
                            bitrate_kbps: opts.bitrate / 1000,
                            rtt_ms,
                            width: snap.video_w,
                            height: snap.video_h,
                            actions_executed: actions_executed.load(Ordering::SeqCst),
                            frames_received: m.frames_encoded,
                        });
                    }
                }
                Some(update) = input.changes.next() => {
                    taps = preview_taps(opts.observer.as_deref());
                    // A batch accepted before or during a restart cannot run on
                    // the newly created XCTest session, even when both are ready.
                    control_epoch.fetch_add(1, Ordering::SeqCst);
                    if let Some(rx) = instruction_rx.as_mut() {
                        while rx.try_recv().is_ok() {}
                    }
                    match update {
                        #[cfg(target_os = "macos")]
                        Ok(ControlChange::Interrupted) => {
                            input.interrupted = true;
                            mic_capture = None;
                            voice_active.send_replace(false);
                            if desktop.is_some() {
                                // Keep the WDA recovery stream alive for manual input only.
                                anyhow::bail!("iPhone control interrupted");
                            }
                            set_phase(crate::skydive::SessionPhase::Reconnecting, &mut current_phase);
                            if let Some(obs) = &opts.observer {
                                obs.on_ios_control_progress("status.log.wdaRestoring");
                            }
                        }
                        #[cfg(target_os = "macos")]
                        Ok(ControlChange::Restored(ready)) => {
                            input.restore(opts, ready);
                            set_phase(crate::skydive::SessionPhase::Streaming, &mut current_phase);
                        }
                        Err(error) => return Err(error),
                    }
                }
                Some(tap) = taps.recv() => {
                    let result = tokio::select! {
                        biased;
                        _ = &mut stop => break 'bridge "stopped".to_owned(),
                        _ = stop_notify.notified() => break 'bridge "peer_closed".to_owned(),
                        result = &mut *task => {
                            result??;
                            anyhow::bail!("iOS video stream ended");
                        }
                        result = input.preview_input(&tap, geometry.load().rotation_epoch, Instant::now()) => result,
                    };
                    let _ = tap.reply.send(result);
                }
                maybe_msg = dc_msg_rx.recv() => {
                    let Some((received_epoch, raw)) = maybe_msg else {
                        break 'bridge "channel_closed".to_owned();
                    };
                    let event = ServerEvent::parse(&raw)?;
                    match event {
                        ServerEvent::SessionCreated(_) => {
                            if current_phase == crate::skydive::SessionPhase::Reconnecting {
                                continue;
                            }
                            set_phase(crate::skydive::SessionPhase::Streaming, &mut current_phase);
                            keyframe_requested.store(true, Ordering::Relaxed);
                            if !session_created {
                                session_created = true;
                                if let Some(prompt) = &opts.text {
                                    peer.data_channel
                                        .send_text(build_input_text_append(prompt).to_string())
                                        .await?;
                                    set_phase(crate::skydive::SessionPhase::Controlling, &mut current_phase);
                                    println!("Sent instruction: {prompt}");
                                }
                            }
                        }
                        ServerEvent::InputAccepted(_) | ServerEvent::SafetyStarted(_) => {
                            if let Some(obs) = desktop {
                                obs.on_cloud_task_started();
                            }
                        }
                        ServerEvent::ComputerCommands { updates, .. } => {
                            if current_phase == crate::skydive::SessionPhase::Reconnecting
                                || received_epoch != control_epoch.load(Ordering::SeqCst) {
                                // Never replay gestures received while XCTest was unavailable.
                                let failed = updates.iter().map(|u| CommandResult::failed(
                                    &u.command_id, unix_millis_f64(), "device_disconnected"
                                )).collect::<Vec<_>>();
                                peer.data_channel.send_text(build_command_results(failed, &[]).to_string()).await?;
                                continue;
                            }
                            let had_updates = !updates.is_empty();
                            if had_updates {
                                set_phase(crate::skydive::SessionPhase::Controlling, &mut current_phase);
                            }
                            let mut results = Vec::with_capacity(updates.len());
                            let mut task_complete = false;
                            let mut hangup_after_batch = false;
                            if let Some(obs) = desktop {
                                if updates.iter().any(|u| !matches!(u.command, ComputerCommand::Stop | ComputerCommand::Hangup)) {
                                    obs.on_cloud_task_started();
                                }
                            }
                            for u in updates {
                                let ts = unix_millis_f64();
                                if hangup_after_batch {
                                    results.push(CommandResult::failed(&u.command_id, ts, "session_hung_up"));
                                    continue;
                                }
                                if let Some(obs) = &opts.observer {
                                    obs.on_command_started(&u.command_id, &u.command, geometry.load(),
                                        Some(input.executor.cursor_video_pos()));
                                }
                                let execute = async {
                                    if matches!(u.command, ComputerCommand::Stop | ComputerCommand::Hangup) {
                                        return Ok(Ok(()));
                                    }
                                    if let Err(error) = input.executor.refresh_screen(&mut input.screen_epoch).await {
                                        if opts.manage_wda && opts.video == IosVideo::Usb {
                                            return Ok(Err("screen_metrics_failed".to_owned()));
                                        }
                                        return Err(error);
                                    }
                                    Ok(input.executor.execute(&u.command).await)
                                };
                                let outcome = tokio::select! {
                                    biased;
                                    _ = &mut stop => break 'bridge "stopped".to_owned(),
                                    _ = stop_notify.notified() => break 'bridge "peer_closed".to_owned(),
                                    result = &mut *task => {
                                        result??;
                                        anyhow::bail!("iOS video stream ended");
                                    }
                                    Some(_) = std::pin::Pin::new(&mut input.changes).peek() => Err("device_disconnected".to_owned()),
                                    result = execute => result?,
                                };
                                let entry = match outcome {
                                    Ok(()) => {
                                        actions_executed.fetch_add(1, Ordering::SeqCst);
                                        if matches!(u.command, ComputerCommand::Hangup) {
                                            hangup_after_batch = true;
                                        } else if matches!(u.command, ComputerCommand::Stop) {
                                            task_complete = true;
                                        }
                                        CommandResult::succeeded(&u.command_id, ts)
                                    }
                                    Err(code) => CommandResult::failed(&u.command_id, ts, code),
                                };
                                let log_entry = ActionLogEntry {
                                    command_id: u.command_id.clone(),
                                    command_type: format!("{:?}", u.command)
                                        .split(' ')
                                        .next()
                                        .unwrap_or("command")
                                        .trim_end_matches('{')
                                        .to_owned(),
                                    status: entry.status.clone(),
                                    timestamp_ms: ts,
                                };
                                if let Some(log) = &opts.action_log {
                                    log.lock().await.push(log_entry.clone());
                                }
                                if let Some(obs) = &opts.observer {
                                    obs.on_action(&log_entry);
                                }
                                results.push(entry);
                            }
                            if !results.is_empty() {
                                peer.data_channel
                                    .send_text(build_command_results(results, &[]).to_string())
                                    .await?;
                            }
                            if hangup_after_batch {
                                break 'bridge "computer_hangup".to_owned();
                            }
                            if task_complete {
                                if let Some(obs) = desktop {
                                    obs.on_cloud_task_complete();
                                } else if opts.once {
                                    tokio::time::sleep(Duration::from_millis(150)).await;
                                    break 'bridge "computer_stop".to_owned();
                                }
                            }
                            if had_updates {
                                // Input queued during a cloud gesture refers to an older screen.
                                if let Ok(tap) = taps.try_recv() {
                                    let _ = tap.reply.send(Err(PreviewTapExpired.into()));
                                }
                                set_phase(crate::skydive::SessionPhase::Streaming, &mut current_phase);
                            }
                        }
                        ServerEvent::Closed(_) => {
                            break 'bridge "server_closed".to_owned();
                        }
                        ServerEvent::Error { code, message, .. } => {
                            if code.as_deref() == Some("rate_limit_exceeded") {
                                break 'bridge "rate_limit_exceeded".to_owned();
                            }
                            if desktop.is_some() {
                                anyhow::bail!("iOS Skydive error: {code:?}");
                            }
                            tracing::warn!("Skydive error: {code:?} {message:?}");
                        }
                        _ => {}
                    }
                }
            }
        };

        Ok(stop_reason)
    }.await;
    if let Some(rx) = instruction_rx.as_mut() {
        while rx.try_recv().is_ok() {}
    }
    opts.instruction_rx = instruction_rx;
    drop(mic_capture);
    senders.shutdown().await;
    if let Some(t) = stdin_task {
        t.abort();
    }
    if desktop.is_some() {
        flush_data_channel_on_exit(&peer.data_channel, true).await;
    }
    peer_guard.close().await;
    let stop_reason = outcome?;
    let metrics = metrics.lock().await.clone();
    Ok(IosSessionSummary {
        base: SessionSummary {
            session_id: Some(session_id),
            video_width: geometry.load().video_w,
            video_height: geometry.load().video_h,
            frames_received: metrics.frames_encoded,
            actions_executed: actions_executed.load(Ordering::SeqCst),
            stop_reason,
        },
        metrics,
    })
}

struct SessionTransport {
    udid: String,
    is_simulator: bool,
    wda: WdaClient,
}

#[async_trait::async_trait]
impl super::IosTransport for SessionTransport {
    async fn screenshot_jpeg(&self, udid: &str) -> anyhow::Result<Vec<u8>> {
        self.screenshot_image(udid).await
    }

    async fn screenshot_image(&self, _udid: &str) -> anyhow::Result<Vec<u8>> {
        if self.is_simulator {
            if let Ok(png) = simulator_screenshot_bytes(&self.udid).await {
                return Ok(png);
            }
        }
        self.wda.screenshot_png().await
    }

    async fn wda_actions(&self, _udid: &str, actions: serde_json::Value) -> anyhow::Result<()> {
        self.wda.perform_actions(actions).await
    }

    async fn set_clipboard(&self, _udid: &str, text: &str) -> anyhow::Result<()> {
        self.wda.set_clipboard(text).await
    }

    async fn get_clipboard(&self, _udid: &str) -> anyhow::Result<Option<String>> {
        self.wda.get_clipboard().await
    }

    async fn send_keys(&self, _udid: &str, text: &str) -> anyhow::Result<()> {
        self.wda.send_keys(text).await
    }

    async fn homescreen(&self, _udid: &str) -> anyhow::Result<()> {
        self.wda.homescreen().await
    }

    async fn launch_app(&self, _udid: &str, bundle_id: &str) -> anyhow::Result<String> {
        if self.is_simulator {
            if let Ok(msg) = super::discovery::simulator_launch_app(&self.udid, bundle_id).await {
                return Ok(msg);
            }
        }
        self.wda.launch_app(bundle_id).await?;
        Ok(format!("Activated {bundle_id} on {}", self.udid))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::{save_credentials, AuthCredentials};
    use crate::skydive::{PreviewAction, PreviewKey, SessionObserver};
    use tokio::sync::{oneshot, watch};

    struct PreviewObserver(mpsc::UnboundedSender<oneshot::Sender<()>>);

    impl SessionObserver for PreviewObserver {
        fn on_ios_control_unavailable(
            &self,
            _err: &anyhow::Error,
        ) -> Option<oneshot::Receiver<()>> {
            let (tx, rx) = oneshot::channel();
            self.0.send(tx).unwrap();
            Some(rx)
        }
    }

    struct TapObserver(mpsc::UnboundedSender<mpsc::Sender<PreviewTap>>);

    impl SessionObserver for TapObserver {
        fn on_preview_taps(&self, tx: mpsc::Sender<PreviewTap>) {
            self.0.send(tx).unwrap();
        }
    }

    fn preview(
        width: u32,
        height: u32,
        action: PreviewAction,
    ) -> (PreviewTap, oneshot::Receiver<Result<()>>) {
        let (reply, response) = oneshot::channel();
        (
            PreviewTap {
                action,
                width,
                height,
                reply,
            },
            response,
        )
    }

    #[tokio::test]
    async fn local_preview_maps_taps_swipes_and_buttons_without_login() {
        use axum::{
            routing::{get, post},
            Json, Router,
        };
        use serde_json::{json, Value};
        let geometry = GeometryTracker::new(GeometrySnapshot::passthrough(480, 1056));
        let screen = geometry.clone();
        let (events, mut requests) = mpsc::unbounded_channel();
        let (actions, mut touches) = mpsc::unbounded_channel();
        let (presses, mut keys) = mpsc::unbounded_channel();
        let router = Router::new()
            .route(
                "/session/test/wda/screen",
                get(move || async move {
                    events.send(()).unwrap();
                    Json(json!({"value":{"scale":3,"screenSize":{"width":390,"height":844}}}))
                }),
            )
            .route(
                "/session/test/orientation",
                get(move || async move {
                    let orientation = if screen.load().video_w == 480 {
                        "PORTRAIT"
                    } else {
                        "LANDSCAPE"
                    };
                    Json(json!({"value":orientation}))
                }),
            )
            .route(
                "/session/test/actions",
                post(move |Json(body): Json<Value>| async move {
                    actions.send(body).unwrap();
                    Json(json!({"value":null}))
                }),
            )
            .route(
                "/session/test/wda/:command",
                post(
                    move |axum::extract::Path(command): axum::extract::Path<String>,
                          Json(body): Json<Value>| async move {
                        presses.send((command, body)).unwrap();
                        Json(json!({"value":null}))
                    },
                ),
            );
        let server = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let wda = WdaClient::new(format!("http://{}", server.local_addr().unwrap()), None)
            .with_session_id("test");
        let server = tokio::spawn(async move {
            axum::serve(server, router).await.unwrap();
        });
        let (buttons, mut input) = mpsc::unbounded_channel();
        let (stop, stop_rx) = watch::channel(false);
        let mut opts = IosSessionOptions {
            video: IosVideo::Usb,
            manage_wda: false,
            observer: Some(Arc::new(TapObserver(buttons))),
            stop_rx: Some(stop_rx),
            ..IosSessionOptions::for_device("usb-test", false, PathBuf::new(), "http://127.0.0.1:0")
        };
        let mut video = IosPipeline {
            frames: broadcast::Sender::new(4),
            keyframe_requested: Arc::new(AtomicBool::new(false)),
            geometry: geometry.clone(),
            metrics: Arc::new(Mutex::new(IosStreamMetrics::default())),
            task: tokio::spawn(std::future::pending()),
        };
        let (_retry, retry) = oneshot::channel();
        let session = run_with_video(&mut opts, &wda, &mut video, IosControl::Preview(retry));
        let user = async {
            let tx = input.recv().await.unwrap();
            let send = async |width, height, action| {
                let (request, done) = preview(width, height, action);
                tx.send(request).await.unwrap();
                done.await.unwrap()
            };
            assert!(requests.try_recv().is_err());
            let center = PreviewAction::Tap { x: 0.5, y: 0.5 };
            let swipe = PreviewAction::Swipe {
                x: 0.0,
                y: 0.5,
                to_x: 0.9999,
                to_y: 0.5,
                duration_ms: 327,
            };
            for _ in 0..2 {
                send(480, 1056, center).await.unwrap();
                assert_eq!(
                    touches.recv().await.unwrap(),
                    build_wda_tap_actions(195, 422)
                );
            }
            send(480, 1056, swipe).await.unwrap();
            assert_eq!(
                touches.recv().await.unwrap(),
                build_wda_swipe_actions(0, 422, 389, 422, 327)
            );
            requests.try_recv().unwrap();
            assert!(
                requests.try_recv().is_err(),
                "reuse measured WDA across preview actions"
            );
            geometry.update_video_size(1056, 480);
            for action in [
                center,
                swipe,
                PreviewAction::Key {
                    key: PreviewKey::Lock,
                },
            ] {
                assert!(send(480, 1056, action).await.is_err());
            }
            assert!(touches.try_recv().is_err());
            assert!(keys.try_recv().is_err());
            send(1056, 480, center).await.unwrap();
            assert_eq!(
                touches.recv().await.unwrap(),
                build_wda_tap_actions(422, 195)
            );
            send(1056, 480, swipe).await.unwrap();
            assert_eq!(
                touches.recv().await.unwrap(),
                build_wda_swipe_actions(0, 195, 843, 195, 327)
            );
            for (key, route, body) in [
                (PreviewKey::Home, "pressButton", json!({"name":"home"})),
                (
                    PreviewKey::VolumeUp,
                    "pressButton",
                    json!({"name":"volumeUp"}),
                ),
                (
                    PreviewKey::VolumeDown,
                    "pressButton",
                    json!({"name":"volumeDown"}),
                ),
                (PreviewKey::Lock, "lock", json!({})),
            ] {
                send(1056, 480, PreviewAction::Key { key }).await.unwrap();
                assert_eq!(keys.recv().await.unwrap(), (route.to_owned(), body));
            }
            assert!(touches.try_recv().is_err());
            assert!(keys.try_recv().is_err());
            requests.try_recv().unwrap();
            assert!(requests.try_recv().is_err());
            stop.send(true).unwrap();
        };
        let (summary, ()) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(session, user)
        })
        .await
        .unwrap();
        server.abort();
        assert_eq!(summary.unwrap().base.session_id, None);
    }

    #[tokio::test]
    async fn stale_cancelled_or_interrupted_preview_input_is_rejected_before_post() {
        let geometry = GeometryTracker::new(GeometrySnapshot::passthrough(480, 1056));
        let opts = IosSessionOptions::for_device("test", false, PathBuf::new(), "");
        let ready = ReadyControl {
            wda: WdaClient::new("http://127.0.0.1:0", None).with_session_id("test"),
            screen: IosScreenGeometry::portrait(1170, 2532, 3.0),
            epoch: 0,
        };
        let mut input = IosInput {
            executor: IosInput::executor(&opts, &geometry, ready),
            screen_epoch: 0,
            changes: futures_util::stream::pending().boxed().peekable(),
            interrupted: false,
        };
        for action in [
            PreviewAction::Tap { x: 0.5, y: 0.5 },
            PreviewAction::Swipe {
                x: 0.0,
                y: 0.5,
                to_x: 0.75,
                to_y: 0.5,
                duration_ms: 300,
            },
            PreviewAction::Key {
                key: PreviewKey::Lock,
            },
        ] {
            let (tap, rx) = preview(480, 1056, action);
            let err = input
                .preview_input(&tap, 0, Instant::now() - Duration::from_secs(3))
                .await
                .unwrap_err();
            assert!(err.is::<PreviewTapExpired>());
            input.interrupted = true;
            assert_eq!(
                input
                    .preview_input(&tap, 0, Instant::now())
                    .await
                    .unwrap_err()
                    .to_string(),
                "iPhone control is reconnecting"
            );
            input.interrupted = false;
            drop(rx);
            assert_eq!(
                input
                    .preview_input(&tap, 0, Instant::now())
                    .await
                    .unwrap_err()
                    .to_string(),
                "Preview input cancelled"
            );
        }
    }

    #[tokio::test]
    async fn missing_wda_keeps_usb_preview_on_retry_and_allows_stop() {
        let dir = tempfile::tempdir().unwrap();
        let auth = dir.path().join("auth.json");
        let creds = AuthCredentials {
            access_token: "test".into(),
            refresh_token: None,
            account_id: "test".into(),
            expires_at: 4_102_444_800,
            email: None,
            plan_type: None,
        };
        save_credentials(&auth, &creds).unwrap();
        let (retries, mut preview) = mpsc::unbounded_channel();
        let (stop, stop_rx) = watch::channel(false);
        let mut opts = IosSessionOptions {
            video: IosVideo::Usb,
            manage_wda: false,
            observer: Some(Arc::new(PreviewObserver(retries))),
            stop_rx: Some(stop_rx),
            ..IosSessionOptions::for_device("usb-test", false, auth, "http://127.0.0.1:0")
        };
        let wda = WdaClient::new("http://127.0.0.1:0", None);
        let mut video = IosPipeline {
            frames: broadcast::Sender::new(4),
            keyframe_requested: Arc::new(AtomicBool::new(false)),
            geometry: GeometryTracker::new(GeometrySnapshot::passthrough(480, 1056)),
            metrics: Arc::new(Mutex::new(IosStreamMetrics::default())),
            task: tokio::spawn(std::future::pending()),
        };
        let metrics = video.metrics.clone();
        let session = run_with_video(&mut opts, &wda, &mut video, IosControl::Requested(creds));
        let user = async {
            let retry = preview.recv().await.unwrap();
            metrics.lock().await.frames_captured = 12;
            retry.send(()).unwrap();
            let _retry = preview.recv().await.unwrap();
            metrics.lock().await.frames_captured = 24;
            stop.send(true).unwrap();
        };
        let (result, ()) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(session, user)
        })
        .await
        .unwrap();
        let summary = result.unwrap();
        assert_eq!(summary.base.frames_received, 24);
        assert_eq!(summary.base.actions_executed, 0);
        assert!(summary.base.session_id.is_none());
        assert_eq!(summary.base.stop_reason, "stopped");
    }
}
