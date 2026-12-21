use std::sync::{Arc, Mutex};
use std::time::Duration;

use tauri::{AppHandle, Emitter};
use tokio::sync::{mpsc, watch};

use skyphone::adb::Adb;
use skyphone::auth::{
    begin_browser_login, default_auth_file, default_codex_auth_file, import_codex,
    logout_credentials, skyphone_auth_dir, OAuthConfig,
};
use skyphone::cli::{MicSource, SpeedTier};
use skyphone::reconnect::{ConnectionKind, ReconnectPolicy, StreamTier};
use skyphone::scrcpy::{ensure_server_binary, ScrcpyConfig, VideoCodec};
use skyphone::skydive::{
    run_session, ActionLogEntry, EncodedVideoFrame, SessionObserver, SessionOptions, SessionPhase,
    SessionTelemetry,
};

use crate::devices::DevicePoller;
use crate::preview::{spawn_preview_worker, PreviewMailbox};
use crate::state::{AppCore, AppSnapshot, DeviceSummary, Preferences};
use crate::tray;

pub const STATE_EVENT: &str = "skyphone://state";

struct SessionHandle {
    stop_tx: watch::Sender<bool>,
    instruction_tx: mpsc::UnboundedSender<String>,
    voice_tx: watch::Sender<bool>,
    join: tauri::async_runtime::JoinHandle<()>,
}

pub struct AppController {
    core: Mutex<AppCore>,
    session: tokio::sync::Mutex<Option<SessionHandle>>,
    oauth_task: tokio::sync::Mutex<Option<tauri::async_runtime::JoinHandle<()>>>,
    frame_channel: Mutex<Option<tauri::ipc::Channel>>,
    poller: tokio::sync::Mutex<DevicePoller>,
    app: AppHandle,
}

impl AppController {
    pub fn new(app: AppHandle) -> anyhow::Result<Arc<Self>> {
        let auth_file = default_auth_file()?;
        let core = AppCore::new(auth_file);
        let initial = core.snapshot();
        let controller = Arc::new(Self {
            core: Mutex::new(core),
            session: tokio::sync::Mutex::new(None),
            oauth_task: tokio::sync::Mutex::new(None),
            frame_channel: Mutex::new(None),
            poller: tokio::sync::Mutex::new(DevicePoller::new()),
            app,
        });
        controller.publish(&initial);
        Ok(controller)
    }

    pub fn snapshot(&self) -> AppSnapshot {
        self.core
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .snapshot()
    }

    fn publish(&self, snapshot: &AppSnapshot) {
        tray::sync_tray(&self.app, snapshot);
        let _ = self.app.emit(STATE_EVENT, snapshot);
    }

    fn update<F>(&self, f: F) -> AppSnapshot
    where
        F: FnOnce(&mut AppCore),
    {
        let snap = {
            let mut core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            f(&mut core);
            core.snapshot()
        };
        self.publish(&snap);
        snap
    }

    pub fn subscribe_frames(&self, channel: tauri::ipc::Channel) {
        *self.frame_channel.lock().unwrap_or_else(|e| e.into_inner()) = Some(channel);
    }

    pub async fn refresh_devices_manual(self: &Arc<Self>) {
        self.update(|core| core.set_refreshing(true));
        self.poll_devices_now().await;
        self.update(|core| core.set_refreshing(false));
    }

    pub async fn poll_devices_now(self: &Arc<Self>) {
        let devices = {
            let mut poller = self.poller.lock().await;
            poller.poll().await
        };
        self.update(|core| {
            core.refresh_auth();
        });
        let (auto_target, snap) = {
            let mut core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            let target = core.apply_devices(devices.clone());
            (target, core.snapshot())
        };
        self.publish(&snap);
        let active_missing = {
            let snap = self.snapshot();
            match &snap.active_device {
                Some(active) if !devices.iter().any(|d| d.id == active.id && d.is_online()) => {
                    Some(active.name.clone())
                }
                _ => None,
            }
        };
        if let Some(missing) = active_missing {
            self.stop_session_internal(Some(format!("Device {missing} disconnected")))
                .await;
            return;
        }
        if let Some(dev) = auto_target {
            let has_session = self.session.lock().await.is_some();
            if !has_session {
                let _ = self.connect_device(Some(dev.id)).await;
            }
        }
    }

    pub fn start_polling(self: &Arc<Self>) {
        let ctrl = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            ctrl.poll_devices_now().await;
            let mut tick = tokio::time::interval(crate::devices::POLL_INTERVAL);
            tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            tick.tick().await;
            loop {
                tick.tick().await;
                ctrl.poll_devices_now().await;
            }
        });
    }

    pub async fn start_oauth(self: &Arc<Self>) -> Result<String, String> {
        if self.snapshot().auth.oauth_waiting {
            return Ok("already_waiting".to_owned());
        }
        if let Some(existing) = self.oauth_task.lock().await.take() {
            existing.abort();
        }
        let pending = begin_browser_login(&OAuthConfig::default())
            .await
            .map_err(|e| format!("{e:#}"))?;
        let url = pending.url().to_owned();
        tauri_plugin_opener::open_url(&url, None::<&str>)
            .map_err(|e| format!("Could not open browser: {e}"))?;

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

    pub async fn import_codex_credentials(self: &Arc<Self>) -> Result<(), String> {
        let auth_file = {
            let core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            core.auth_file().to_path_buf()
        };
        let src = default_codex_auth_file();
        import_codex(Some(&src), &auth_file)
            .await
            .map_err(|e| format!("{e:#}"))?;
        self.update(|core| core.refresh_auth());
        self.poll_devices_now().await;
        Ok(())
    }

    pub async fn logout(self: &Arc<Self>) -> Result<(), String> {
        self.cancel_oauth().await;
        self.stop_session_internal(None).await;
        let (auth_file, dir) = {
            let core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            let file = core.auth_file().to_path_buf();
            let dir = skyphone_auth_dir().map_err(|e| format!("{e:#}"))?;
            (file, dir)
        };
        logout_credentials(&auth_file, &dir).map_err(|e| format!("{e:#}"))?;
        self.update(|core| core.signed_out());
        Ok(())
    }

    pub async fn connect_device(self: &Arc<Self>, device_id: Option<String>) -> Result<(), String> {
        let device = {
            let snap = self.snapshot();
            let want = device_id.or(snap.selected_device);
            match want {
                Some(id) => snap
                    .devices
                    .iter()
                    .find(|d| d.id == id)
                    .cloned()
                    .ok_or_else(|| "Selected device is no longer online.".to_owned())?,
                None if snap.devices.len() == 1 => snap.devices[0].clone(),
                None => return Err("No device selected.".to_owned()),
            }
        };
        self.stop_session_internal(None).await;
        let begin_result = {
            let mut core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            let res = core.begin_connect(&device);
            let snap = core.snapshot();
            (res, snap)
        };
        self.publish(&begin_result.1);
        begin_result.0?;

        let (stop_tx, stop_rx) = watch::channel(false);
        let (instruction_tx, instruction_rx) = mpsc::unbounded_channel();
        let (voice_tx, voice_rx) = watch::channel(false);
        let ctrl = Arc::clone(self);
        let dev_for_task = device.clone();
        let join = tauri::async_runtime::spawn(async move {
            let err = ctrl
                .run_session_task(dev_for_task, instruction_rx, stop_rx, voice_rx)
                .await
                .err()
                .map(|e| clean_error_message(&format!("{e:#}")));
            ctrl.session.lock().await.take();
            ctrl.update(|core| core.on_session_ended(err));
        });
        *self.session.lock().await = Some(SessionHandle {
            stop_tx,
            instruction_tx,
            voice_tx,
            join,
        });
        Ok(())
    }

    async fn run_session_task(
        self: &Arc<Self>,
        device: DeviceSummary,
        instruction_rx: mpsc::UnboundedReceiver<String>,
        stop_rx: watch::Receiver<bool>,
        voice_rx: watch::Receiver<bool>,
    ) -> anyhow::Result<()> {
        let mailbox = self.start_preview_mailbox();
        let observer = Arc::new(DesktopObserver {
            controller: Arc::clone(self),
            mailbox,
        });
        let (auth_file, prefs) = {
            let core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            (core.auth_file().to_path_buf(), core.snapshot().preferences)
        };
        let sd_url = std::env::var("SKYPHONE_SD_URL")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "https://chatgpt.com/realtime/sd".to_owned());
        let platform = if cfg!(target_os = "windows") {
            "windows".to_owned()
        } else {
            "macos".to_owned()
        };
        let speed = SpeedTier::parse_opt(&prefs.speed).unwrap_or_default();
        let mic = match resolve_device_mic(&prefs, &device) {
            Ok(m) => m,
            Err(e) => {
                tracing::warn!("{e}");
                MicSource::Computer
            }
        };

        if device.platform == "ios" {
            #[cfg(target_os = "macos")]
            {
                let devices = skyphone::ios::discover_all_devices().await;
                let ios_dev = devices
                    .into_iter()
                    .find(|d| d.udid == device.id)
                    .ok_or_else(|| anyhow::anyhow!("iOS device '{}' went offline", device.name))?;
                let mut opts = skyphone::ios::session::IosSessionOptions::for_device(
                    ios_dev.udid,
                    ios_dev.is_simulator,
                    auth_file,
                    sd_url,
                );
                opts.device_name = device.name.clone();
                opts.fps = 15;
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
                skyphone::ios::session::run_ios_session(opts).await?;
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
            phone_mic: mic == MicSource::Phone,
        };
        let mut opts =
            SessionOptions::for_device(adb, device.id.clone(), scrcpy, auth_file, sd_url);
        opts.platform = platform;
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
        opts.observer = Some(observer);
        run_session(opts).await?;
        Ok(())
    }

    fn start_preview_mailbox(&self) -> PreviewMailbox {
        let channel = self
            .frame_channel
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        let mut last_dims = (0u32, 0u32);
        spawn_preview_worker(move |preview| {
            let dims = (preview.width, preview.height);
            if dims != last_dims {
                tracing::debug!("preview stream size: {}x{}", preview.width, preview.height);
                last_dims = dims;
            }
            if let Some(ch) = &channel {
                let _ = ch.send(tauri::ipc::InvokeResponseBody::Raw(preview.jpeg));
            }
        })
    }

    pub async fn send_instruction(&self, text: String) -> Result<(), String> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err("Instruction must not be empty.".to_owned());
        }
        let guard = self.session.lock().await;
        let handle = guard
            .as_ref()
            .ok_or_else(|| "Connect to a phone first.".to_owned())?;
        handle
            .instruction_tx
            .send(trimmed.to_owned())
            .map_err(|_| "Session is closing.".to_owned())?;
        drop(guard);
        self.update(|core| core.set_instruction(Some(trimmed.to_owned())));
        Ok(())
    }

    pub async fn set_voice(&self, enabled: bool) -> Result<(), String> {
        let guard = self.session.lock().await;
        if let Some(handle) = guard.as_ref() {
            handle.voice_tx.send_replace(enabled);
        }
        drop(guard);
        self.update(|core| core.set_voice(enabled));
        Ok(())
    }

    pub fn select_device(&self, id: Option<String>) {
        self.update(|core| core.select_device(id));
    }

    pub async fn update_preferences(self: &Arc<Self>, prefs: Preferences) -> Result<(), String> {
        let (mic_changed, active_android, was_voice) = {
            let mut core = self.core.lock().unwrap_or_else(|e| e.into_inner());
            let before = core.effective_mic();
            core.set_preferences(prefs)?;
            let after = core.effective_mic();
            let snap = core.snapshot();
            let active_android = snap
                .active_device
                .as_ref()
                .filter(|d| !d.platform.eq_ignore_ascii_case("ios"))
                .map(|d| d.id.clone());
            (before != after, active_android, snap.voice_enabled)
        };
        if mic_changed {
            if let Some(id) = active_android {
                self.connect_device(Some(id)).await?;
                if was_voice {
                    self.set_voice(true).await?;
                }
            }
        }
        Ok(())
    }

    pub async fn disconnect(&self) {
        self.update(|core| core.suppress_autoconnect_current());
        self.stop_session_internal(None).await;
    }

    async fn stop_session_internal(&self, reason: Option<String>) {
        let handle = self.session.lock().await.take();
        if let Some(mut h) = handle {
            h.stop_tx.send_replace(true);
            if tokio::time::timeout(Duration::from_secs(6), &mut h.join)
                .await
                .is_err()
            {
                tracing::warn!("session cleanup timed out; aborting task");
                h.join.abort();
            }
        }
        self.update(|core| core.on_session_ended(reason));
    }

    pub async fn shutdown(&self) {
        if let Some(task) = self.oauth_task.lock().await.take() {
            task.abort();
        }
        let handle = self.session.lock().await.take();
        if let Some(h) = handle {
            h.stop_tx.send_replace(true);
            let _ = tokio::time::timeout(Duration::from_secs(8), h.join).await;
        }
    }
}

struct DesktopObserver {
    controller: Arc<AppController>,
    mailbox: PreviewMailbox,
}

impl SessionObserver for DesktopObserver {
    fn on_phase(&self, phase: SessionPhase) {
        self.controller.update(|core| core.on_session_phase(phase));
    }

    fn on_telemetry(&self, telemetry: &SessionTelemetry) {
        self.controller.update(|core| core.on_telemetry(telemetry));
    }

    fn on_encoded_frame(&self, frame: EncodedVideoFrame) {
        self.mailbox.push_h264(frame.data);
    }

    fn on_preview_image(&self, bytes: &[u8], is_jpeg: bool) {
        self.mailbox.push_image(bytes, is_jpeg);
    }

    fn on_action(&self, action: &ActionLogEntry) {
        self.controller.update(|core| core.on_action(action));
    }
}

pub fn resolve_device_mic(
    prefs: &Preferences,
    device: &DeviceSummary,
) -> Result<MicSource, String> {
    let mic = MicSource::parse_opt(&prefs.mic).ok_or_else(|| {
        format!(
            "invalid mic '{}' (expected 'computer' or 'phone')",
            prefs.mic
        )
    })?;
    if mic == MicSource::Phone && device.platform.eq_ignore_ascii_case("ios") {
        return Err(skyphone::cli::IOS_PHONE_MIC_ERROR.to_owned());
    }
    Ok(mic)
}

pub fn clean_error_message(raw: &str) -> String {
    match crate::state::classify_error_kind(raw) {
        "plan_required" => {
            "Live Skydive control requires an active paid ChatGPT subscription (Plus, Pro, or ProMax) (received HTTP 403)."
                .to_owned()
        }
        "auth_expired" => "Your ChatGPT session expired. Please sign in again.".to_owned(),
        "unauthorized" => {
            "USB debugging is not authorized on this phone. Unlock it and tap Allow.".to_owned()
        }
        "adb_missing" => {
            "Android platform-tools (adb) not found. Install adb or start a supported emulator."
                .to_owned()
        }
        "wda_unreachable" => {
            "WebDriverAgent is not reachable on this iOS device. Start WDA on port 8100 and retry."
                .to_owned()
        }
        "port_in_use" => {
            "A local bridge port is already in use. Close the conflicting app and retry.".to_owned()
        }
        _ => raw
            .lines()
            .next()
            .unwrap_or(raw)
            .chars()
            .take(160)
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_messages_are_actionable_and_truncated() {
        assert!(clean_error_message("handshake failed: HTTP 403")
            .contains("paid ChatGPT subscription (Plus, Pro, or ProMax)"));
        assert!(clean_error_message("adb not found in PATH").contains("platform-tools"));
        assert!(clean_error_message("WebDriverAgent at 127.0.0.1 failed").contains("8100"));
        assert!(clean_error_message("HTTP 401 unauthorized").contains("sign in again"));
        assert!(clean_error_message("Address already in use (os error 48)").contains("port"));
        assert_eq!(clean_error_message("first line\nsecond"), "first line");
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
        assert!(err.contains("iOS 暂不支持采集手机麦克风"));
    }
}
