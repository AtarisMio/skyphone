use std::sync::{Arc, Mutex};
use std::time::Duration;

use skyphone::adb::Adb;
use skyphone::auth::{
    begin_browser_login, default_auth_file, default_codex_auth_file, import_codex,
    logout_credentials, skyphone_auth_dir, OAuthConfig,
};
use skyphone::cli::{MicSource, SpeedTier};
use skyphone::geometry::{GeometrySnapshot, GeometryTracker};
use skyphone::i18n::LocaleBundle;
use skyphone::reconnect::{ConnectionKind, ReconnectPolicy, StreamTier};
use skyphone::scrcpy::{ensure_server_binary, ScrcpyConfig, VideoCodec};
use skyphone::skydive::{
    preview_taps, run_local_preview, run_session, ActionLogEntry, EncodedVideoFrame, PreviewAction,
    PreviewTap, SessionObserver, SessionOptions, SessionPhase, SessionTelemetry,
};
use tauri::{AppHandle, Emitter};
use tokio::sync::{mpsc, watch};

use crate::config::Preferences;
use crate::devices::DevicePoller;
use crate::error::AppError;
use crate::preview::{spawn_preview_worker, PreviewMailbox};
#[cfg(target_os = "macos")]
use crate::recording::{Operation, Phase as RecordingPhase, Recorder};
use crate::state::{AppCore, AppPhase, AppSnapshot, DeviceSummary};
use crate::tray;
use crate::view::DesktopState;

pub const STATE_EVENT: &str = "skyphone://state";

struct SessionHandle {
    input: Arc<Mutex<PreviewInput>>,
    stop_tx: watch::Sender<bool>,
    instruction_tx: mpsc::UnboundedSender<String>,
    voice_tx: watch::Sender<bool>,
    join: tauri::async_runtime::JoinHandle<()>,
}

/// Shared only by one session's decoder, input receiver and command handler.
#[derive(Default)]
struct PreviewInput {
    frame: Option<(u32, u32)>,
    taps: Option<mpsc::Sender<PreviewTap>>,
    #[cfg(target_os = "macos")]
    last_image: Option<Arc<[u8]>>,
    #[cfg(target_os = "macos")]
    recorder: Option<Recorder>,
}

#[cfg(target_os = "macos")]
pub struct RecordedOperation {
    input: std::sync::Weak<Mutex<PreviewInput>>,
    operation: Operation,
}

#[cfg(target_os = "macos")]
impl RecordedOperation {
    pub fn complete(self, succeeded: bool) {
        if let Some(input) = self.input.upgrade() {
            if let Some(recorder) = input.lock().unwrap().recorder.as_mut() {
                recorder.complete(self.operation, succeeded);
            }
        }
    }
}

impl PreviewInput {
    fn send(&self, snapshot: &AppSnapshot, device: &str, tap: PreviewTap) -> Result<(), AppError> {
        snapshot.require_public()?;
        if !matches!(
            snapshot.phase,
            AppPhase::PreviewOnly | AppPhase::Streaming | AppPhase::Controlling
        ) || !snapshot
            .active_device
            .as_ref()
            .is_some_and(|d| d.id == device && d.is_online())
            || self.frame != Some((tap.width, tap.height))
            || tap.action.validate().is_err()
        {
            return Err(AppError::new("preview_tap_failed"));
        }
        self.taps
            .as_ref()
            .ok_or_else(|| AppError::new("not_connected"))?
            .try_send(tap)
            .map_err(|_| AppError::new("preview_tap_failed"))
    }
}

struct PreviewRetry {
    signal: tokio::sync::oneshot::Sender<()>,
    speed: SpeedTier,
    url: String,
    grant: Arc<Mutex<Option<crate::fastest::Grant>>>,
}

pub struct AppController {
    #[cfg(target_os = "macos")]
    privacy: Mutex<Option<crate::private_input::Pause>>,
    tapping: tokio::sync::Mutex<()>,
    core: Mutex<AppCore>,
    transition: tokio::sync::Mutex<()>,
    session: tokio::sync::Mutex<Option<SessionHandle>>,
    oauth_task: tokio::sync::Mutex<Option<tauri::async_runtime::JoinHandle<()>>>,
    retry: Mutex<Option<PreviewRetry>>,
    polling: std::sync::Once,
    frame_channel: Mutex<Option<tauri::ipc::Channel>>,
    poller: tokio::sync::Mutex<DevicePoller>,
    app: AppHandle,
}

impl AppController {
    pub fn new(app: AppHandle) -> anyhow::Result<Arc<Self>> {
        let auth_file = default_auth_file()?;
        let core = AppCore::new(auth_file);
        let initial = core.desktop_state();
        let controller = Arc::new(Self {
            #[cfg(target_os = "macos")]
            privacy: Mutex::new(None),
            tapping: tokio::sync::Mutex::new(()),
            core: Mutex::new(core),
            transition: tokio::sync::Mutex::new(()),
            session: tokio::sync::Mutex::new(None),
            oauth_task: tokio::sync::Mutex::new(None),
            retry: Mutex::new(None),
            polling: std::sync::Once::new(),
            frame_channel: Mutex::new(None),
            poller: tokio::sync::Mutex::new(DevicePoller::new()),
            app,
        });
        controller.publish(&initial);
        controller.start_polling();
        Ok(controller)
    }

    pub fn snapshot(&self) -> AppSnapshot {
        self.core
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .snapshot()
    }

    pub fn i18n(&self) -> LocaleBundle {
        self.core
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .bundle()
            .clone()
    }

    pub fn desktop_state(&self) -> DesktopState {
        self.core
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .desktop_state()
    }

    fn publish(&self, state: &DesktopState) {
        tray::sync_tray(&self.app, state);
        let _ = self.app.emit(STATE_EVENT, state);
    }

    fn update<F>(&self, f: F) -> DesktopState
    where
        F: FnOnce(&mut AppCore),
    {
        let state = {
            let mut core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            f(&mut core);
            core.desktop_state()
        };
        self.publish(&state);
        state
    }

    pub fn subscribe_frames(self: &Arc<Self>, channel: tauri::ipc::Channel) {
        *self.frame_channel.lock().unwrap_or_else(|e| e.into_inner()) = Some(channel);
        self.start_polling();
    }

    pub async fn refresh_devices_manual(self: &Arc<Self>) {
        self.update(|core| core.set_refreshing(true));
        self.poll_devices_now().await;
        self.update(|core| core.set_refreshing(false));
    }

    pub async fn poll_devices_now(self: &Arc<Self>) {
        let Ok(mut poller) = self.poller.try_lock() else {
            return;
        };
        let outcome = poll_core_devices(
            &self.core,
            crate::SHUTTING_DOWN.load(std::sync::atomic::Ordering::SeqCst),
            || poller.poll(),
        )
        .await;
        let Some(devices) = outcome else {
            return;
        };
        // Do not queue an auto-start across a manual stop or device switch.
        // Compute and consume the decision in the same transition.
        let _transition = self.transition.lock().await;
        if crate::SHUTTING_DOWN.load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let (auto_target, state) = {
            let mut core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            if !core.snapshot().can_scan_devices() {
                return;
            }
            (core.apply_devices(devices), core.desktop_state())
        };
        self.publish(&state);
        if let Some(missing) = state.snapshot.disconnected_by_poll() {
            self.stop_session_internal(Some(
                AppError::new("device_disconnected").with_param("name", missing.name.clone()),
            ))
            .await;
        } else if let Some(dev) = auto_target {
            let _ = self.start_device(dev).await;
        } else {
            self.check_idle_plan();
        }
    }

    fn check_idle_plan(self: &Arc<Self>) {
        let pending = self
            .core
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .begin_plan_check();
        if let Some((generation, creds)) = pending {
            let ctrl = Arc::clone(self);
            tauri::async_runtime::spawn(async move {
                let plan = crate::fastest::lookup(&creds).await;
                ctrl.update(|core| core.finish_plan_check(generation, plan));
            });
        }
    }

    pub fn start_polling(self: &Arc<Self>) {
        self.polling.call_once(|| {
            let ctrl = Arc::clone(self);
            tauri::async_runtime::spawn(async move {
                ctrl.poll_devices_now().await;
                while !crate::SHUTTING_DOWN.load(std::sync::atomic::Ordering::SeqCst) {
                    tokio::time::sleep(crate::devices::POLL_INTERVAL).await;
                    ctrl.poll_devices_now().await;
                }
            });
        });
    }

    pub async fn start_oauth(self: &Arc<Self>) -> Result<String, AppError> {
        if self.snapshot().auth.oauth_waiting {
            return Ok("already_waiting".to_owned());
        }
        if let Some(existing) = self.oauth_task.lock().await.take() {
            existing.abort();
        }
        let pending = begin_browser_login(&OAuthConfig::default())
            .await
            .map_err(|_| AppError::new("oauth_failed"))?;
        let url = pending.url().to_owned();
        tauri_plugin_opener::open_url(&url, None::<&str>)
            .map_err(|_| AppError::new("browser_open_failed"))?;

        let auth_file = {
            let core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            core.auth_file().to_path_buf()
        };
        self.update(|core| core.set_oauth_waiting(true));
        let ctrl = Arc::clone(self);
        let task = tauri::async_runtime::spawn(async move {
            let res = pending.complete(&auth_file, Duration::from_secs(180)).await;
            match res {
                Ok(_) => {
                    ctrl.update(|core| {
                        core.set_oauth_waiting(false);
                        core.refresh_auth();
                    });
                    ctrl.poll_devices_now().await;
                }
                Err(err) => {
                    let msg = format!("{err:#}");
                    if !msg.contains("cancelled") {
                        tracing::warn!("OAuth sign-in failed: {msg}");
                    }
                    ctrl.update(|core| {
                        core.set_oauth_waiting(false);
                        core.refresh_auth();
                    });
                }
            }
        });
        *self.oauth_task.lock().await = Some(task);
        Ok(url)
    }

    pub async fn cancel_oauth(&self) {
        if let Some(task) = self.oauth_task.lock().await.take() {
            task.abort();
        }
        self.update(|core| core.set_oauth_waiting(false));
    }

    pub async fn import_codex_credentials(self: &Arc<Self>) -> Result<(), AppError> {
        let auth_file = {
            let core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            core.auth_file().to_path_buf()
        };
        let src = default_codex_auth_file();
        import_codex(Some(&src), &auth_file)
            .await
            .map_err(|e| AppError::from_raw(&format!("{e:#}")))?;
        self.update(|core| core.refresh_auth());
        self.poll_devices_now().await;
        Ok(())
    }

    pub async fn logout(self: &Arc<Self>) -> Result<(), AppError> {
        self.cancel_oauth().await;
        let _transition = self.transition.lock().await;
        self.stop_session_internal(None).await;
        let (auth_file, dir) = {
            let core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            let file = core.auth_file().to_path_buf();
            let dir = skyphone_auth_dir().map_err(|e| AppError::from_raw(&format!("{e:#}")))?;
            (file, dir)
        };
        logout_credentials(&auth_file, &dir).map_err(|e| AppError::from_raw(&format!("{e:#}")))?;
        self.update(|core| core.signed_out());
        Ok(())
    }

    pub async fn connect_device(
        self: &Arc<Self>,
        device_id: Option<String>,
    ) -> Result<(), AppError> {
        let _transition = self.transition.lock().await;
        self.connect_device_locked(device_id, self.snapshot()).await
    }

    async fn connect_device_locked(
        self: &Arc<Self>,
        device_id: Option<String>,
        current: AppSnapshot,
    ) -> Result<(), AppError> {
        current.require_public()?;
        let device = {
            let want = device_id.as_ref().or(current.selected_device.as_ref());
            match want {
                Some(id) => current
                    .devices
                    .iter()
                    .find(|d| &d.id == id)
                    .cloned()
                    .ok_or_else(|| AppError::new("device_not_found"))?,
                None if current.devices.len() == 1 => current.devices[0].clone(),
                None => return Err(AppError::new("no_device_selected")),
            }
        };
        if current
            .active_device
            .as_ref()
            .is_some_and(|d| d.id == device.id)
        {
            if current.phase == AppPhase::PreviewOnly {
                if !current.auth.signed_in {
                    return Err(AppError::new("auth_required"));
                }
                let pending = self.retry.lock().unwrap_or_else(|e| e.into_inner()).take();
                if let Some(retry) = pending {
                    // Keep the local stream running until the remote upgrade is authorized.
                    let speed =
                        SpeedTier::parse_opt(&current.preferences.speed).unwrap_or_default();
                    let grant = if speed == SpeedTier::Ultrafast {
                        let path = self
                            .core
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .auth_file()
                            .to_owned();
                        match crate::fastest::preflight(&path, &retry.url).await {
                            Ok(grant) => Some(grant),
                            Err(err) => {
                                *self.retry.lock().unwrap_or_else(|e| e.into_inner()) = Some(retry);
                                self.update(|core| core.preview_only(err));
                                return Ok(());
                            }
                        }
                    } else {
                        None
                    };
                    if speed != retry.speed {
                        return self.start_with_grant(device, grant).await;
                    }
                    *retry.grant.lock().unwrap_or_else(|e| e.into_inner()) = grant;
                    retry
                        .signal
                        .send(())
                        .map_err(|_| AppError::new("preview_ended"))?;
                }
            }
            return Ok(());
        }
        self.start_device(device).await
    }

    async fn start_device(self: &Arc<Self>, device: DeviceSummary) -> Result<(), AppError> {
        self.start_with_grant(device, None).await
    }

    async fn start_with_grant(
        self: &Arc<Self>,
        device: DeviceSummary,
        grant: Option<crate::fastest::Grant>,
    ) -> Result<(), AppError> {
        if self.session.lock().await.is_some() {
            self.stop_session_internal(None).await;
        }
        let begin_result = {
            let mut core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            let res = core.begin_connect(&device);
            let state = core.desktop_state();
            (res, state)
        };
        self.publish(&begin_result.1);
        begin_result.0?;

        let (stop_tx, stop_rx) = watch::channel(false);
        let (instruction_tx, instruction_rx) = mpsc::unbounded_channel();
        let (voice_tx, _) = watch::channel(false);
        let input = Arc::new(Mutex::new(PreviewInput::default()));
        let task_input = Arc::clone(&input);
        let task_voice = voice_tx.clone();
        let ctrl = Arc::clone(self);
        let dev_for_task = device.clone();
        let mut session = self.session.lock().await;
        if crate::SHUTTING_DOWN.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(AppError::new("app_closing"));
        }
        let join = tauri::async_runtime::spawn(async move {
            let err = ctrl
                .run_session_task(
                    dev_for_task,
                    instruction_rx,
                    stop_rx,
                    task_voice,
                    grant,
                    task_input,
                )
                .await
                .err()
                .map(|e| {
                    e.downcast::<AppError>()
                        .unwrap_or_else(|e| clean_error(&format!("{e:#}")))
                });
            let mut slot = ctrl.session.lock().await;
            if let Some(_ended) = slot.take() {
                #[cfg(target_os = "macos")]
                ctrl.finish_recording(&_ended.input, "disconnect").await;
                *ctrl.retry.lock().unwrap_or_else(|e| e.into_inner()) = None;
                ctrl.update(|core| core.on_session_ended(err));
            }
        });
        *session = Some(SessionHandle {
            input,
            stop_tx,
            instruction_tx,
            voice_tx,
            join,
        });
        Ok(())
    }

    #[cfg(target_os = "macos")]
    async fn wait_for_iphone_unlock(&self, udid: &str) {
        // Opening a locked USB screen can repeatedly reset the phone's USB
        // interfaces without delivering a single frame. Wait before capture.
        let mut waiting = false;
        loop {
            match crate::devices::iphone_locked(udid).await {
                Ok(false) => break,
                Ok(true) if !waiting => {
                    self.update(|core| core.set_waiting_for_unlock(true));
                    waiting = true;
                }
                Ok(true) => {}
                Err(err) => {
                    // Older Xcode and preview-only setups may lack lockState.
                    // Once locked, only a confirmed unlock should start capture.
                    tracing::debug!("iPhone lock state unavailable: {err}");
                    if !waiting {
                        return;
                    }
                }
            }
            tokio::time::sleep(crate::devices::POLL_INTERVAL).await;
        }
        if waiting {
            self.update(|core| core.set_waiting_for_unlock(false));
        }
    }

    async fn run_session_task(
        self: &Arc<Self>,
        device: DeviceSummary,
        instruction_rx: mpsc::UnboundedReceiver<String>,
        stop_rx: watch::Receiver<bool>,
        voice_tx: watch::Sender<bool>,
        grant: Option<crate::fastest::Grant>,
        input: Arc<Mutex<PreviewInput>>,
    ) -> anyhow::Result<()> {
        let (auth_file, prefs, signed_in) = {
            let core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            let snap = core.snapshot();
            (
                core.auth_file().to_path_buf(),
                snap.preferences,
                snap.auth.signed_in,
            )
        };
        let sd_url = std::env::var("SKYPHONE_SD_URL")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| crate::fastest::REMOTE.to_owned());
        let platform = if cfg!(target_os = "windows") {
            "windows".to_owned()
        } else {
            "macos".to_owned()
        };
        let speed = SpeedTier::parse_opt(&prefs.speed).unwrap_or_default();
        let grant = if grant.is_none() && signed_in && speed == SpeedTier::Ultrafast {
            Some(crate::fastest::preflight(&auth_file, &sd_url).await?)
        } else {
            grant
        };
        let voice_rx = voice_tx.subscribe();
        let observer = Arc::new(DesktopObserver {
            #[cfg(target_os = "macos")]
            _access: skyphone::privacy::session().map_err(|_| AppError::new("privacy_active"))?,
            voice_tx,
            controller: Arc::clone(self),
            mailbox: self.start_preview_mailbox(Arc::clone(&input)),
            input,
            grant: Arc::new(Mutex::new(grant)),
            speed,
            url: sd_url.clone(),
        });
        let mic = if !signed_in {
            MicSource::Computer
        } else {
            match resolve_device_mic(&prefs, &device) {
                Ok(m) => m,
                Err(e) => {
                    tracing::warn!("{e}");
                    MicSource::Computer
                }
            }
        };

        if device.platform == "ios" {
            #[cfg(target_os = "macos")]
            {
                // Use the confirmed transport. A second devicectl scan can
                // briefly report stale network metadata after reconnecting.
                let mut opts = skyphone::ios::session::IosSessionOptions::for_device(
                    &device.id,
                    device.is_simulator,
                    auth_file,
                    sd_url,
                );
                opts.device_name = device.name.clone();
                opts.video = skyphone::ios::select_video_source(
                    device.is_simulator,
                    &device.connection,
                    None,
                    &opts.wda_url,
                )?;
                if device.usb_id.is_some() && opts.video == skyphone::cli::IosVideo::Usb {
                    let mut stop = stop_rx.clone();
                    tokio::select! {
                        biased;
                        _ = stop.wait_for(|requested| *requested) => return Ok(()),
                        _ = self.wait_for_iphone_unlock(&device.id) => {}
                    }
                }
                opts.fps = opts.video.default_fps();
                opts.max_long_edge = 1056;
                opts.bitrate = 2_000_000;
                opts.platform = platform;
                opts.reasoning = prefs.reasoning;
                opts.speed = speed;
                opts.once = false;
                opts.max_duration = None;
                opts.instruction_rx = Some(instruction_rx);
                opts.stop_rx = Some(stop_rx);
                opts.voice_rx = Some(voice_rx);
                opts.observer = Some(observer);
                if signed_in {
                    skyphone::ios::session::run_ios_session(opts).await?;
                } else {
                    skyphone::ios::session::run_local_ios_preview(opts).await?;
                }
                return Ok(());
            }
            #[cfg(not(target_os = "macos"))]
            {
                anyhow::bail!("iOS devices are supported on macOS only.");
            }
        }

        let adb = Adb::discover(None)?;
        ensure_server_binary().await?;
        let tier = StreamTier::default_for(ConnectionKind::from_serial(&device.id));
        let scrcpy = ScrcpyConfig {
            max_long_edge: 1056,
            fps: tier.fps,
            bitrate: tier.bitrate,
            display_id: None,
            video_codec: VideoCodec::H264,
            phone_audio: false,
            phone_mic: signed_in && mic == MicSource::Phone,
        };
        let mut opts =
            SessionOptions::for_device(adb, device.id.clone(), scrcpy, auth_file, sd_url);
        opts.platform = platform;
        opts.restore_display_sleep = false;
        // The local preview decoder only supports H.264.
        opts.codec_fallback = false;
        opts.reasoning = prefs.reasoning;
        opts.speed = speed;
        opts.voice = false;
        opts.mic = mic;
        opts.once = false;
        opts.max_duration = None;
        opts.reconnect_policy = ReconnectPolicy::ScrcpyOnly;
        opts.max_retries = 3;
        opts.instruction_rx = Some(instruction_rx);
        opts.stop_rx = Some(stop_rx);
        opts.voice_rx = Some(voice_rx);
        let mut taps = preview_taps(Some(observer.as_ref()));
        let geometry =
            GeometryTracker::new(GeometrySnapshot::passthrough(device.width, device.height));
        let (control, current) = watch::channel(None);
        opts.shared_geometry = Some(Arc::clone(&geometry));
        opts.shared_control = Some(control);
        opts.observer = Some(observer);
        // The control handle follows scrcpy reconnects. Stop polling input when the stream ends.
        let session = async {
            if signed_in {
                run_session(opts).await
            } else {
                run_local_preview(opts).await
            }
        };
        tokio::pin!(session);
        loop {
            tokio::select! {
                biased;
                result = &mut session => return result.map(|_| ()),
                Some(tap) = taps.recv() => {
                    if tap.reply.is_closed() { continue; }
                    let handle = current.borrow().clone();
                    let frame = geometry.load();
                    let send = async {
                        let input = tap.pixels(frame.video_w, frame.video_h)?;
                        let control = handle.ok_or_else(|| anyhow::anyhow!("scrcpy disconnected"))?;
                        control.preview_input(input, frame.video_w, frame.video_h).await
                    };
                    // Keep driving the live stream and disconnect signal during a swipe.
                    let result = tokio::select! {
                        biased;
                        result = &mut session => return result.map(|_| ()),
                        result = send => result,
                    };
                    let _ = tap.reply.send(result);
                }
            }
        }
    }

    fn start_preview_mailbox(self: &Arc<Self>, input: Arc<Mutex<PreviewInput>>) -> PreviewMailbox {
        let controller = Arc::downgrade(self);
        let mut last_dims = (0u32, 0u32);
        spawn_preview_worker(move |preview| {
            let dims = (preview.width, preview.height);
            {
                let mut stream = input.lock().unwrap_or_else(|e| e.into_inner());
                stream.frame = Some(dims);
                #[cfg(target_os = "macos")]
                {
                    // Seed new recordings with the visible screen even when a
                    // static phone is not sending additional video packets.
                    let jpeg: Arc<[u8]> = Arc::from(preview.jpeg.as_slice());
                    if let Some(rec) = stream.recorder.as_mut() {
                        rec.frame(jpeg.clone(), dims);
                    }
                    stream.last_image = Some(jpeg);
                }
            }
            if dims != last_dims {
                tracing::debug!("preview stream size: {}x{}", preview.width, preview.height);
                last_dims = dims;
            }
            let channel = controller.upgrade().and_then(|ctrl| {
                ctrl.frame_channel
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .clone()
            });
            if let Some(ch) = channel {
                let _ = ch.send(tauri::ipc::InvokeResponseBody::Raw(preview.jpeg));
            }
        })
    }

    pub async fn preview_input(
        &self,
        device: &str,
        action: PreviewAction,
        width: u32,
        height: u32,
    ) -> Result<(), AppError> {
        let failed = || AppError::new("preview_tap_failed");
        let _busy = self.tapping.try_lock().map_err(|_| failed())?;
        let (reply, result) = tokio::sync::oneshot::channel();
        #[cfg(target_os = "macos")]
        let recorded;
        {
            let guard = self.session.lock().await;
            let handle = guard
                .as_ref()
                .ok_or_else(|| AppError::new("not_connected"))?;
            let input = handle.input.lock().unwrap_or_else(|e| e.into_inner());
            input.send(
                &self.snapshot(),
                device,
                PreviewTap {
                    action,
                    width,
                    height,
                    reply,
                },
            )?;
            #[cfg(target_os = "macos")]
            {
                let mut input = input;
                recorded = input.recorder.as_mut().map(|rec| RecordedOperation {
                    input: Arc::downgrade(&handle.input),
                    operation: rec.preview(action),
                });
            }
        }
        // First use of XCTest can involve building and signing WDA.
        let outcome = tokio::time::timeout(Duration::from_secs(120), result).await;
        #[cfg(target_os = "macos")]
        if let Some(op) = recorded {
            op.complete(matches!(&outcome, Ok(Ok(Ok(())))));
        }
        outcome
            .map_err(|_| failed())?
            .map_err(|_| AppError::new("preview_ended"))?
            .map_err(|err| {
                #[cfg(target_os = "macos")]
                if err.is::<skyphone::ios::session::PreviewTapExpired>() {
                    return AppError::new("preview_tap_expired");
                } else if err.is::<skyphone::ios::SetupError>() {
                    return ios_control_error(&err);
                }
                tracing::warn!("preview input failed: {err}");
                failed()
            })
    }

    pub async fn send_instruction(&self, text: String) -> Result<(), AppError> {
        let guard = self.session.lock().await;
        let snap = self.snapshot();
        snap.require_public()?;
        if !snap.auth.signed_in {
            return Err(AppError::new("auth_required"));
        }
        if snap.phase == AppPhase::PreviewOnly
            || (snap
                .active_device
                .as_ref()
                .is_some_and(|d| d.platform == "ios")
                && !snap.can_control_remote())
        {
            return Err(AppError::new("remote_unavailable"));
        }
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err(AppError::new("instruction_empty"));
        }
        let handle = guard
            .as_ref()
            .ok_or_else(|| AppError::new("not_connected"))?;
        handle
            .instruction_tx
            .send(trimmed.to_owned())
            .map_err(|_| AppError::new("session_closing"))?;
        #[cfg(target_os = "macos")]
        if let Some(rec) = handle.input.lock().unwrap().recorder.as_mut() {
            rec.event("user", "instruction");
        }
        drop(guard);
        self.update(|core| core.set_instruction(Some(trimmed.to_owned())));
        Ok(())
    }

    pub async fn set_voice(&self, enabled: bool) -> Result<(), AppError> {
        let guard = self.session.lock().await;
        let snap = self.snapshot();
        snap.require_public()?;
        if enabled && !snap.auth.signed_in {
            return Err(AppError::new("auth_required"));
        }
        if enabled
            && (snap.phase == AppPhase::PreviewOnly
                || (snap
                    .active_device
                    .as_ref()
                    .is_some_and(|d| d.platform == "ios")
                    && !snap.can_control_remote()))
        {
            return Err(AppError::new("remote_unavailable"));
        }
        if let Some(handle) = guard.as_ref() {
            handle.voice_tx.send_replace(enabled);
            #[cfg(target_os = "macos")]
            if let Some(rec) = handle.input.lock().unwrap().recorder.as_mut() {
                rec.event("user", if enabled { "voice_on" } else { "voice_off" });
            }
        }
        drop(guard);
        self.update(|core| core.set_voice(enabled));
        Ok(())
    }

    pub async fn select_device(self: &Arc<Self>, id: Option<String>) {
        let _transition = self.transition.lock().await;
        let target = {
            let mut core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            if core.snapshot().private_input.is_some() {
                return;
            }
            core.select_device(id.clone());
            explicit_preview_target(&core.snapshot(), id.as_deref())
        };
        self.publish(&self.desktop_state());
        if let Some(dev) = target {
            let current = self.snapshot();
            if !current.auth.signed_in
                && !current.phase.is_session_active()
                && current.selected_device.as_deref() == Some(dev.id.as_str())
            {
                let _ = self.start_device(dev).await;
            }
        }
    }

    pub fn set_onboarding_completed(&self, completed: bool) -> Result<DesktopState, AppError> {
        let state = {
            let mut core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            core.set_onboarding_completed(completed)?;
            core.desktop_state()
        };
        self.publish(&state);
        Ok(state)
    }

    pub async fn update_preferences(
        self: &Arc<Self>,
        prefs: Preferences,
    ) -> Result<DesktopState, AppError> {
        let _transition = self.transition.lock().await;
        let (mic_changed, active_android, was_voice, state) = {
            let mut core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            let before = core.effective_mic();
            core.set_preferences(prefs)?;
            let after = core.effective_mic();
            let snap = core.snapshot();
            let active_android = snap
                .active_device
                .as_ref()
                .filter(|d| !d.platform.eq_ignore_ascii_case("ios"))
                .cloned();
            (
                before != after,
                active_android,
                snap.voice_enabled,
                core.desktop_state(),
            )
        };
        self.publish(&state);
        self.check_idle_plan();
        if mic_changed {
            if let Some(device) = active_android {
                self.start_device(device).await?;
                if was_voice {
                    self.set_voice(true).await?;
                }
            }
        }
        Ok(self.desktop_state())
    }

    #[cfg(target_os = "macos")]
    pub async fn enter_privacy(&self, id: &str) -> Result<(), AppError> {
        use crate::private_input::{Pause, Request};
        use crate::state::PrivateInput;
        let _transition = self.transition.lock().await;
        let _input = self
            .tapping
            .try_lock()
            .map_err(|_| AppError::new("private_device"))?;
        let (req, state) = {
            let mut core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            let req = Request::new(&core.snapshot(), id, core.bundle().locale == "zh")?;
            core.suppress_autoconnect_current();
            core.set_private_input(Some(PrivateInput::Stopping));
            (req, core.desktop_state())
        };
        self.publish(&state);
        // Don't arm the helper after a timeout, panic or incomplete disconnect.
        let stage = if self.stop_session_internal(None).await {
            match Pause::acquire(req).await {
                Ok(pause) => {
                    *self.privacy.lock().unwrap() = Some(pause);
                    PrivateInput::Ready
                }
                Err(_) => PrivateInput::Busy,
            }
        } else {
            PrivateInput::Busy
        };
        self.update(|core| core.set_private_input(Some(stage)));
        Ok(())
    }

    #[cfg(target_os = "macos")]
    pub async fn input_password(&self) -> Result<(), AppError> {
        use crate::state::PrivateInput;
        let worker = {
            let _transition = self.transition.lock().await;
            if self.snapshot().private_input != Some(PrivateInput::Ready) {
                return Err(AppError::new("privacy_active"));
            }
            let worker = self
                .privacy
                .lock()
                .unwrap()
                .as_ref()
                .expect("ready requires a privacy lease")
                .worker()
                .map_err(|_| AppError::new("private_device"))?;
            self.update(|core| core.set_private_input(Some(PrivateInput::Entering)));
            worker
        };
        // No queuing/retries. Calls to resume during entry must be rejected.
        let stage = crate::private_input::run(worker).await;
        self.update(|core| core.set_private_input(Some(stage)));
        Ok(())
    }

    #[cfg(target_os = "macos")]
    pub async fn exit_privacy(&self) -> Result<(), AppError> {
        let _transition = self
            .transition
            .try_lock()
            .map_err(|_| AppError::new("privacy_active"))?;
        if !self
            .snapshot()
            .private_input
            .is_some_and(crate::state::PrivateInput::can_exit)
        {
            return Err(AppError::new("privacy_active"));
        }
        self.privacy.lock().unwrap().take();
        // Stay disconnected. Reopening the preview is a separate user action.
        self.update(|core| core.set_private_input(None));
        Ok(())
    }

    pub async fn disconnect(&self) {
        let _transition = self.transition.lock().await;
        self.update(|core| core.suppress_autoconnect_current());
        self.stop_session_internal(None).await;
    }

    async fn stop_session_internal(&self, reason: Option<AppError>) -> bool {
        let handle = self.session.lock().await.take();
        let mut clean = true;
        if let Some(mut h) = handle {
            h.voice_tx.send_replace(false);
            h.stop_tx.send_replace(true);
            #[cfg(target_os = "macos")]
            {
                let reason = if self.snapshot().private_input.is_some() {
                    "privacy"
                } else if crate::SHUTTING_DOWN.load(std::sync::atomic::Ordering::SeqCst) {
                    "quit"
                } else {
                    "disconnect"
                };
                self.finish_recording(&h.input, reason).await;
            }
            match tokio::time::timeout(Duration::from_secs(6), &mut h.join).await {
                Ok(Ok(())) => {}
                Ok(Err(_)) => {
                    tracing::warn!("session task failed during shutdown");
                    clean = false;
                }
                Err(_) => {
                    tracing::warn!("session cleanup timed out; aborting task");
                    h.join.abort();
                    let _ = h.join.await;
                    clean = false;
                }
            }
        }
        *self.retry.lock().unwrap_or_else(|e| e.into_inner()) = None;
        self.update(|core| core.on_session_ended(reason));
        clean
    }

    pub async fn shutdown(&self) {
        if let Some(task) = self.oauth_task.lock().await.take() {
            task.abort();
        }
        let _transition = self.transition.lock().await;
        self.stop_session_internal(None).await;
    }
}

#[cfg(target_os = "macos")]
impl AppController {
    fn recording_root(&self) -> Result<std::path::PathBuf, AppError> {
        use tauri::Manager;
        self.app
            .path()
            .video_dir()
            .map(|dir| dir.join("Skyphone"))
            .map_err(|_| AppError::new("recording_failed"))
    }

    pub async fn start_recording(self: &Arc<Self>, id: &str) -> Result<(), AppError> {
        let _transition = self.transition.lock().await;
        let current = self.session.lock().await;
        let snapshot = self.snapshot();
        snapshot.require_public()?;
        let unavailable = || AppError::new("recording_unavailable");
        let handle = current.as_ref().ok_or_else(unavailable)?;
        let device = snapshot
            .active_device
            .as_ref()
            .filter(|d| d.id == id && d.is_online())
            .ok_or_else(unavailable)?;
        if !matches!(
            snapshot.phase,
            AppPhase::PreviewOnly | AppPhase::Streaming | AppPhase::Controlling
        ) {
            return Err(unavailable());
        }
        let platform = match device.platform.as_str() {
            "android" => "android",
            "ios" => "ios",
            _ => return Err(unavailable()),
        };
        let mut input = handle.input.lock().unwrap();
        if input.recorder.is_some() {
            return Err(unavailable());
        }
        let image = input.last_image.clone().ok_or_else(unavailable)?;
        let dimensions = input.frame.expect("preview image has dimensions");
        let controller = Arc::downgrade(self);
        let source = Arc::downgrade(&handle.input);
        let mut recorder = Recorder::start(
            &self.recording_root()?,
            platform,
            dimensions,
            image,
            move |name| {
                // A failed write must clear the red indicator even for a static phone.
                if let (Some(source), Some(controller)) = (source.upgrade(), controller.upgrade()) {
                    let mut input = source.lock().unwrap();
                    if input
                        .recorder
                        .as_ref()
                        .is_some_and(|r| r.status.name == name)
                    {
                        let mut status = input.recorder.take().unwrap().status;
                        status.phase = RecordingPhase::Failed;
                        controller.update(|core| core.set_recording(status));
                    }
                }
            },
        )
        .map_err(|_| AppError::new("recording_failed"))?;
        if snapshot.voice_enabled {
            recorder.event("user", "voice_on");
        }
        let status = recorder.status.clone();
        input.recorder = Some(recorder);
        self.update(|core| core.set_recording(status));
        Ok(())
    }

    async fn finish_recording(&self, input: &Mutex<PreviewInput>, reason: &'static str) -> bool {
        let Some(recorder) = input.lock().unwrap().recorder.take() else {
            return false;
        };
        let mut status = recorder.status.clone();
        status.phase = RecordingPhase::Saving;
        self.update(|core| core.set_recording(status.clone()));
        status.phase = match recorder.finish(reason).await {
            Ok(()) => RecordingPhase::Saved,
            Err(_) => RecordingPhase::Failed,
        };
        self.update(|core| core.set_recording(status));
        true
    }

    pub async fn stop_recording(&self) -> Result<(), AppError> {
        let _transition = self.transition.lock().await;
        let current = self.session.lock().await;
        if let Some(handle) = current.as_ref() {
            if self.finish_recording(&handle.input, "stop").await {
                return Ok(());
            }
        }
        Err(AppError::new("recording_unavailable"))
    }

    pub fn show_recording(&self) -> Result<(), AppError> {
        use tauri_plugin_opener::OpenerExt;
        let snapshot = self.snapshot();
        snapshot.require_public()?;
        let saved = snapshot
            .recording
            .filter(|s| s.phase == RecordingPhase::Saved)
            .ok_or_else(|| AppError::new("recording_unavailable"))?;
        // No path or URL from the webview is ever passed to the system opener.
        self.app
            .opener()
            .reveal_item_in_dir(self.recording_root()?.join(saved.name).join("replay.html"))
            .map_err(|_| AppError::new("recording_failed"))
    }

    pub async fn record_apk(&self, id: &str) -> Option<RecordedOperation> {
        let current = self.session.lock().await;
        let input = &current.as_ref()?.input;
        if self.snapshot().active_device?.id != id {
            return None;
        }
        let operation = input.lock().unwrap().recorder.as_mut()?.install();
        Some(RecordedOperation {
            input: Arc::downgrade(input),
            operation,
        })
    }
}

struct DesktopObserver {
    // Held through the last stream callback, including asynchronous teardown.
    #[cfg(target_os = "macos")]
    _access: std::fs::File,
    input: Arc<Mutex<PreviewInput>>,
    voice_tx: watch::Sender<bool>,
    controller: Arc<AppController>,
    mailbox: PreviewMailbox,
    grant: Arc<Mutex<Option<crate::fastest::Grant>>>,
    speed: SpeedTier,
    url: String,
}

impl DesktopObserver {
    fn register_retry(&self) -> tokio::sync::oneshot::Receiver<()> {
        let (signal, rx) = tokio::sync::oneshot::channel();
        *self
            .controller
            .retry
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(PreviewRetry {
            signal,
            speed: self.speed,
            url: self.url.clone(),
            grant: Arc::clone(&self.grant),
        });
        rx
    }
}

#[async_trait::async_trait]
impl SessionObserver for DesktopObserver {
    fn on_preview_taps(&self, tx: mpsc::Sender<PreviewTap>) {
        self.input.lock().unwrap_or_else(|e| e.into_inner()).taps = Some(tx);
    }

    async fn authorize_model(
        &self,
        url: &str,
        model: &str,
        creds: &skyphone::auth::AuthCredentials,
    ) -> anyhow::Result<Option<reqwest::Client>> {
        if !crate::fastest::is_fastest(model) {
            return Ok(None);
        }
        let path = self
            .controller
            .core
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .auth_file()
            .to_owned();
        let grant = self.grant.lock().unwrap_or_else(|e| e.into_inner()).take();
        Ok(Some(
            crate::fastest::authorize(&path, url, creds, grant).await?,
        ))
    }

    fn on_handshake_failed(
        &self,
        error: &skyphone::skydive::handshake::SkydiveError,
    ) -> Option<tokio::sync::oneshot::Receiver<()>> {
        use skyphone::skydive::handshake::SkydiveError;
        let app_error = match error {
            SkydiveError::Forbidden(reason) => AppError::from_skydive_http(403, reason),
            SkydiveError::Unauthorized => AppError::from_skydive_http(401, ""),
            SkydiveError::Http { status, .. } => AppError::from_skydive_http(*status, ""),
            SkydiveError::Transport(_) => AppError::from_skydive_http(0, ""),
        };
        self.voice_tx.send_replace(false);
        let rx = self.register_retry();
        self.controller.update(|core| core.preview_only(app_error));
        Some(rx)
    }

    #[cfg(target_os = "macos")]
    fn on_ios_control_progress(&self, key: &'static str) {
        self.controller
            .update(|core| core.push_log(core.bundle().t(key)));
    }

    #[cfg(target_os = "macos")]
    fn on_ios_control_unavailable(
        &self,
        error: &anyhow::Error,
    ) -> Option<tokio::sync::oneshot::Receiver<()>> {
        let error = ios_control_error(error);
        self.voice_tx.send_replace(false);
        let rx = self.register_retry();
        self.controller.update(|core| core.preview_only(error));
        Some(rx)
    }

    fn on_local_preview(&self) -> Option<tokio::sync::oneshot::Receiver<()>> {
        let rx = self.register_retry();
        self.controller.update(|core| core.enter_local_preview());
        let snap = self.controller.snapshot();
        if snap.auth.signed_in {
            let ctrl = Arc::clone(&self.controller);
            let grant = Arc::clone(&self.grant);
            tauri::async_runtime::spawn(async move {
                let _transition = ctrl.transition.lock().await;
                // A late sign-in callback cannot restart a stopped preview
                // or upgrade another session on the same phone.
                let same_preview = ctrl
                    .retry
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .as_ref()
                    .is_some_and(|r| Arc::ptr_eq(&r.grant, &grant));
                let current = ctrl.snapshot();
                if same_preview && current.phase == AppPhase::PreviewOnly {
                    let _ = ctrl
                        .connect_device_locked(snap.active_device.map(|d| d.id), current)
                        .await;
                }
            });
        }
        Some(rx)
    }

    fn on_phase(&self, phase: SessionPhase) {
        #[cfg(target_os = "macos")]
        if let Some(rec) = self.input.lock().unwrap().recorder.as_mut() {
            match phase {
                SessionPhase::Reconnecting => rec.event("session", "reconnecting"),
                SessionPhase::Streaming => rec.event("session", "streaming"),
                _ => {}
            }
        }
        self.controller.update(|core| {
            if phase == SessionPhase::Reconnecting
                && core
                    .snapshot()
                    .active_device
                    .is_some_and(|d| d.platform == "ios")
            {
                self.voice_tx.send_replace(false);
                core.set_voice(false);
            }
            core.on_session_phase(phase)
        });
    }

    fn on_telemetry(&self, telemetry: &SessionTelemetry) {
        self.controller.update(|core| core.on_telemetry(telemetry));
    }

    fn on_encoded_frame(&self, frame: EncodedVideoFrame) {
        if frame.keyframe {
            self.controller
                .core
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .confirm_video_connection();
        }
        self.mailbox.push_h264(frame);
    }

    fn preview_needs_keyframe(&self) -> bool {
        self.mailbox.needs_keyframe()
    }

    fn on_preview_image(&self, bytes: &[u8], is_jpeg: bool) {
        self.mailbox.push_image(bytes, is_jpeg);
    }

    #[cfg(target_os = "macos")]
    fn on_command_started(
        &self,
        id: &str,
        command: &skyphone::skydive::events::ComputerCommand,
        geometry: GeometrySnapshot,
        cursor: Option<(u32, u32)>,
    ) {
        if let Some(rec) = self.input.lock().unwrap().recorder.as_mut() {
            rec.command(id, command, geometry, cursor);
        }
    }

    fn on_action(&self, action: &ActionLogEntry) {
        #[cfg(target_os = "macos")]
        if let Some(rec) = self.input.lock().unwrap().recorder.as_mut() {
            rec.result(action);
        }
        self.controller.update(|core| core.on_action(action));
    }
}

#[cfg(target_os = "macos")]
fn ios_control_error(error: &anyhow::Error) -> AppError {
    use skyphone::ios::SetupError;
    match error.downcast_ref::<SetupError>() {
        Some(SetupError::Setup) => AppError::new("wda_setup"),
        Some(SetupError::Signing) => AppError::new("wda_signing"),
        Some(SetupError::Team(teams)) => AppError::new("wda_team").with_param("teams", teams),
        Some(SetupError::Launch) => AppError::new("wda_launch"),
        Some(SetupError::Busy) => AppError::new("wda_busy"),
        None => AppError::new("wda_unreachable"),
    }
}

pub fn should_scan_devices(shutting_down: bool) -> bool {
    !shutting_down
}

/// Selecting an online device while signed out starts local preview only for that exact device.
/// A stale selection (e.g. an emulator that just shut down) must never fall back to another phone.
pub(crate) fn explicit_preview_target(
    snap: &AppSnapshot,
    id: Option<&str>,
) -> Option<DeviceSummary> {
    if snap.auth.signed_in || snap.phase.is_session_active() {
        return None;
    }
    let want = id?;
    snap.devices
        .iter()
        .find(|d| d.id == want && d.is_online())
        .cloned()
}

pub(crate) async fn poll_core_devices<F, Fut>(
    core: &Mutex<AppCore>,
    shutting_down: bool,
    poll: F,
) -> Option<Vec<DeviceSummary>>
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = Vec<DeviceSummary>>,
{
    if !should_scan_devices(shutting_down) {
        return None;
    }
    let can_scan = {
        let mut core = core.lock().unwrap_or_else(|e| e.into_inner());
        core.refresh_auth();
        core.snapshot().can_scan_devices()
    };
    if !can_scan {
        return None;
    }
    Some(poll().await)
}

pub fn resolve_device_mic(
    prefs: &Preferences,
    device: &DeviceSummary,
) -> Result<MicSource, AppError> {
    let mic = MicSource::parse_opt(&prefs.mic)
        .ok_or_else(|| AppError::new("invalid_mic").with_param("value", &prefs.mic))?;
    if mic == MicSource::Phone && device.platform.eq_ignore_ascii_case("ios") {
        return Err(AppError::new("ios_phone_mic"));
    }
    Ok(mic)
}

pub fn clean_error(raw: &str) -> AppError {
    AppError::from_raw(raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_messages_are_actionable_and_truncated() {
        assert_eq!(
            clean_error("handshake failed: HTTP 403").code,
            "access_denied"
        );
        assert_eq!(clean_error("adb not found in PATH").code, "adb_missing");
        assert_eq!(
            clean_error("WebDriverAgent at 127.0.0.1 failed").code,
            "wda_unreachable"
        );
        assert_eq!(clean_error("HTTP 401 unauthorized").code, "auth_expired");
        assert_eq!(
            clean_error("Address already in use (os error 48)").code,
            "port_in_use"
        );
        assert_eq!(
            clean_error("first line\nsecond").detail.as_deref(),
            Some("first line")
        );
    }

    #[test]
    fn resolves_desktop_mic_for_android_and_rejects_phone_mic_on_ios() {
        let android = DeviceSummary {
            id: "usb-1".to_owned(),
            platform: "android".to_owned(),
            name: "PHY110".to_owned(),
            ..DeviceSummary::default()
        };
        let ios = DeviceSummary {
            id: "sim-1".to_owned(),
            platform: "ios".to_owned(),
            name: "iPhone".to_owned(),
            ..DeviceSummary::default()
        };
        let mut prefs = Preferences::default();
        assert_eq!(
            resolve_device_mic(&prefs, &android).unwrap(),
            MicSource::Computer
        );
        prefs.mic = "phone".to_owned();
        assert_eq!(
            resolve_device_mic(&prefs, &android).unwrap(),
            MicSource::Phone
        );
        let err = resolve_device_mic(&prefs, &ios).unwrap_err();
        assert_eq!(err.code, "ios_phone_mic");
    }

    fn test_core(auth_file: std::path::PathBuf) -> AppCore {
        let dir = tempfile::tempdir().unwrap();
        let cfg = dir.keep().join("config.json");
        AppCore::with_config_path(auth_file, cfg)
    }

    fn emulator_device() -> DeviceSummary {
        DeviceSummary {
            id: "emulator-5590".to_owned(),
            usb_id: None,
            platform: "android".to_owned(),
            name: "sdk_gphone64_arm64".to_owned(),
            detail: "Android 15 · Emulator".to_owned(),
            os_version: Some("15".to_owned()),
            is_simulator: true,
            width: 480,
            height: 1056,
            status: "online".to_owned(),
            connection: "emulator".to_owned(),
        }
    }

    #[test]
    fn mouse_input_requires_a_frame_in_the_same_active_session() {
        let (tx, mut rx) = mpsc::channel(1);
        let mut input = PreviewInput {
            taps: Some(tx),
            ..Default::default()
        };
        let mut snapshot = AppSnapshot {
            phase: AppPhase::PreviewOnly,
            active_device: Some(emulator_device()),
            ..Default::default()
        };
        let tap = || PreviewTap {
            action: PreviewAction::Tap { x: 0.6, y: 0.3 },
            width: 480,
            height: 1056,
            reply: tokio::sync::oneshot::channel().0,
        };
        let id = "emulator-5590";
        assert!(input.send(&snapshot, id, tap()).is_err());
        input.frame = Some((1056, 480));
        assert!(input.send(&snapshot, id, tap()).is_err());
        input.frame = Some((480, 1056));
        assert!(input.send(&snapshot, "other", tap()).is_err());
        let swipe = |to_x| PreviewTap {
            action: PreviewAction::Swipe {
                x: 0.1,
                y: 0.5,
                to_x,
                to_y: 0.5,
                duration_ms: 200,
            },
            ..tap()
        };
        let back = || PreviewTap {
            action: PreviewAction::Key {
                key: skyphone::skydive::PreviewKey::Back,
            },
            ..tap()
        };
        assert!(input.send(&snapshot, id, swipe(1.0)).is_err());
        snapshot.private_input = Some(crate::state::PrivateInput::FocusCleared);
        assert!(input.send(&snapshot, id, back()).is_err());
        assert!(input.send(&snapshot, id, swipe(0.8)).is_err());
        snapshot.private_input = None;
        snapshot.phase = AppPhase::Reconnecting;
        assert!(input.send(&snapshot, id, tap()).is_err());
        assert!(rx.try_recv().is_err());
        snapshot.phase = AppPhase::PreviewOnly;
        input.send(&snapshot, id, back()).unwrap();
        assert_eq!(rx.try_recv().unwrap().action, back().action);
        input.send(&snapshot, id, swipe(0.8)).unwrap();
        assert_eq!(rx.try_recv().unwrap().action, swipe(0.8).action);
        for phase in [
            AppPhase::PreviewOnly,
            AppPhase::Streaming,
            AppPhase::Controlling,
        ] {
            snapshot.phase = phase;
            input.send(&snapshot, id, tap()).unwrap();
            assert_eq!(
                rx.try_recv().unwrap().pixels(480, 1056).unwrap(),
                skyphone::skydive::PreviewPixels::Tap { x: 288, y: 316 }
            );
        }
    }

    #[tokio::test]
    async fn signed_out_polling_and_manual_refresh_scan_devices_until_shutdown() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        assert!(should_scan_devices(false));
        assert!(!should_scan_devices(true));

        let core = Mutex::new(test_core(std::path::PathBuf::from(
            "/nonexistent/auth.json",
        )));
        assert!(!core.lock().unwrap().snapshot().auth.signed_in);

        let calls = AtomicUsize::new(0);
        let dev = emulator_device();

        // Background poll while signed out must invoke the poller and surface devices.
        let devices = poll_core_devices(&core, false, || async {
            calls.fetch_add(1, Ordering::SeqCst);
            vec![dev.clone()]
        })
        .await
        .expect("signed-out poll should scan");
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(devices.len(), 1);
        let auto_target = core.lock().unwrap().apply_devices(devices);
        assert_eq!(
            auto_target.as_ref().map(|d| d.id.as_str()),
            Some("emulator-5590")
        );
        {
            let mut guard = core.lock().unwrap();
            guard.begin_connect(&dev).unwrap();
            guard.enter_local_preview();
        }

        // Manual refresh while signed out also scans, preserves local preview, and toggles refreshing.
        core.lock().unwrap().set_refreshing(true);
        assert!(core.lock().unwrap().snapshot().refreshing);
        let mut multi = vec![
            emulator_device(),
            DeviceSummary {
                id: "usb-unauth".to_owned(),
                status: "unauthorized".to_owned(),
                ..DeviceSummary::default()
            },
        ];
        let devices = poll_core_devices(&core, false, || async {
            calls.fetch_add(1, Ordering::SeqCst);
            multi.clone()
        })
        .await
        .expect("manual refresh should scan while signed out");
        core.lock().unwrap().set_refreshing(false);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert_eq!(devices.len(), 2);
        let auto_target = core.lock().unwrap().apply_devices(devices);
        assert!(auto_target.is_none());
        let snap = core.lock().unwrap().snapshot();
        assert!(!snap.refreshing);
        assert_eq!(snap.phase, AppPhase::PreviewOnly);
        assert!(!snap.can_preview());
        assert!(!snap.can_control_remote());

        // Shutdown stops further scans.
        assert!(poll_core_devices(&core, true, || async {
            calls.fetch_add(1, Ordering::SeqCst);
            Vec::new()
        })
        .await
        .is_none());
        assert_eq!(calls.load(Ordering::SeqCst), 2);

        multi.clear();
    }

    #[tokio::test]
    async fn signed_in_polling_preserves_existing_autoconnect_behavior() {
        let dir = tempfile::tempdir().unwrap();
        let auth_file = dir.path().join("auth.json");
        skyphone::auth::save_credentials(
            &auth_file,
            &skyphone::auth::AuthCredentials {
                access_token: "token".to_owned(),
                refresh_token: Some("refresh".to_owned()),
                account_id: "acct-1".to_owned(),
                expires_at: skyphone::auth::now_unix_secs() + 3600,
                plan_type: Some("pro".to_owned()),
                email: Some("user@example.com".to_owned()),
            },
        )
        .unwrap();
        let core = Mutex::new(test_core(auth_file));
        let devices = poll_core_devices(&core, false, || async { vec![emulator_device()] })
            .await
            .expect("signed-in poll");
        let auto_target = core.lock().unwrap().apply_devices(devices);
        assert_eq!(auto_target.map(|d| d.id), Some("emulator-5590".to_owned()));
        let snap = core.lock().unwrap().snapshot();
        assert!(snap.auth.signed_in);
        assert_eq!(snap.phase, AppPhase::DeviceFound);
        assert!(snap.can_preview());
    }

    #[tokio::test]
    async fn completed_scan_cannot_override_manual_stop() {
        let core = Mutex::new(test_core(std::path::PathBuf::from(
            "/nonexistent/auth.json",
        )));
        let phone = DeviceSummary {
            id: "00008110-00AABBCCDDEEFF00".into(),
            usb_id: Some(1),
            platform: "ios".into(),
            connection: "usb".into(),
            ..DeviceSummary::default()
        };
        let scanned = poll_core_devices(&core, false, || async { vec![phone.clone()] })
            .await
            .unwrap();
        let mut core = core.lock().unwrap();
        core.begin_connect(&phone).unwrap();
        core.enter_local_preview();
        core.suppress_autoconnect_current();
        core.on_session_ended(None);
        assert!(core.apply_devices(scanned).is_none());
        assert_eq!(core.snapshot().phase, AppPhase::SignedOut);
    }

    #[test]
    fn signed_out_select_device_previews_only_exact_online_id_never_stale_fallback() {
        let mut core = test_core(std::path::PathBuf::from("/nonexistent/auth.json"));
        let phone = DeviceSummary {
            id: "device-serial".to_owned(),
            platform: "android".to_owned(),
            name: "PHY110".to_owned(),
            status: "online".to_owned(),
            ..DeviceSummary::default()
        };
        let emu = emulator_device();
        core.apply_devices(vec![phone.clone(), emu.clone()]);
        let snap = core.snapshot();
        assert_eq!(snap.selected_device.as_deref(), Some("device-serial"));
        assert_eq!(
            explicit_preview_target(&snap, Some("emulator-5590")).map(|d| d.id),
            Some("emulator-5590".to_owned())
        );
        // If the emulator vanished in a poll before the click arrived, never preview device-serial.
        core.apply_devices(vec![phone]);
        let stale = core.snapshot();
        assert_eq!(stale.selected_device.as_deref(), Some("device-serial"));
        assert!(explicit_preview_target(&stale, Some("emulator-5590")).is_none());
    }
}
