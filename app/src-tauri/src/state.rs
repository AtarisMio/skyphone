mod cloud;

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use skyphone::auth::{
    display_plan, existing_codex_auth_file, inspect_status, is_paid_plan, now_unix_secs, AuthStatus,
};
use skyphone::cli::MicSource;
use skyphone::i18n::{params, translate, LocaleBundle};
use skyphone::skydive::{ActionLogEntry, SessionPhase, SessionTelemetry};

use crate::config::{default_config_path, load_preferences, save_preferences, Preferences};
use crate::error::AppError;
use crate::view::{connection_key, derive_view, DesktopState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AppPhase {
    #[default]
    Idle,
    SignedOut,
    DeviceFound,
    Connecting,
    PreviewOnly,
    Streaming,
    Controlling,
    Reconnecting,
    Error,
}

impl AppPhase {
    pub fn is_session_active(self) -> bool {
        matches!(
            self,
            Self::Connecting
                | Self::PreviewOnly
                | Self::Streaming
                | Self::Controlling
                | Self::Reconnecting
        )
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AuthSnapshot {
    pub signed_in: bool,
    pub email: Option<String>,
    pub account_id: Option<String>,
    pub plan: Option<String>,
    pub is_paid: bool,
    pub plan_notice: Option<String>,
    pub expires_at: Option<String>,
    pub codex_available: bool,
    pub oauth_waiting: bool,
}

fn default_device_status() -> String {
    "online".to_owned()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeviceSummary {
    pub id: String,
    /// usbmuxd connection number, set only for a verified physical iOS device.
    #[serde(skip)]
    pub usb_id: Option<u32>,
    pub platform: String,
    pub name: String,
    pub detail: String,
    pub is_simulator: bool,
    pub width: u32,
    pub height: u32,
    #[serde(default = "default_device_status")]
    pub status: String,
    #[serde(default)]
    pub connection: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub os_version: Option<String>,
}

impl DeviceSummary {
    pub fn is_online(&self) -> bool {
        self.status.is_empty() || self.status == "online"
    }

    pub fn is_attached(&self, devices: &[DeviceSummary]) -> bool {
        devices
            .iter()
            .any(|d| d.is_online() && d.id == self.id && d.usb_id == self.usb_id)
    }

    pub fn localized_detail(&self, locale: &str) -> String {
        let conn = translate(
            locale,
            connection_key(self),
            &skyphone::i18n::MessageMap::new(),
        );
        if self.status == "unauthorized" {
            return translate(
                locale,
                "device.detail.unauthorized",
                &params(&[("connection", &conn)]),
            );
        }
        if !self.is_online() {
            return translate(
                locale,
                "device.detail.offline",
                &params(&[("connection", &conn)]),
            );
        }
        if let Some(ver) = &self.os_version {
            let key = if self.platform.eq_ignore_ascii_case("ios") {
                "device.detail.ios"
            } else {
                "device.detail.android"
            };
            return translate(
                locale,
                key,
                &params(&[("version", ver), ("connection", &conn)]),
            );
        }
        self.detail.clone()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ActionEvent {
    pub id: String,
    pub kind: String,
    pub raw_type: String,
    pub status: String,
    pub timestamp_ms: f64,
}

pub const MAX_ACTION_EVENTS: usize = 60;
pub const MAX_ACTIVITY_LOGS: usize = 100;

#[cfg(target_os = "macos")]
#[derive(Debug, Clone, Serialize)]
pub struct Proposal {
    pub id: String,
    pub action: skyphone::skydive::PreviewAction,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct TelemetrySnapshot {
    pub fps: f64,
    pub bitrate_kbps: u32,
    pub rtt_ms: Option<f64>,
    pub width: u32,
    pub height: u32,
    pub actions_executed: u64,
    pub frames_received: u64,
}

/// Only phase names cross the webview boundary. Input and device-side
/// diagnostics stay in the short-lived native process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrivateInput {
    Stopping,
    Ready,
    Entering,
    Sent,
    FocusCleared,
    Cancelled,
    NoTarget,
    AuthFailed,
    Failed,
    Busy,
}

#[cfg(target_os = "macos")]
impl PrivateInput {
    pub fn can_exit(self) -> bool {
        !matches!(self, Self::Stopping | Self::Entering)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppSnapshot {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub private_input: Option<PrivateInput>,
    #[cfg(target_os = "macos")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recording: Option<crate::recording::Status>,
    #[serde(skip)]
    pub fastest_plan: crate::fastest::Plan,
    #[serde(skip)]
    pub waiting_for_unlock: bool,
    pub phase: AppPhase,
    pub auth: AuthSnapshot,
    pub devices: Vec<DeviceSummary>,
    pub selected_device: Option<String>,
    pub active_device: Option<DeviceSummary>,
    pub telemetry: TelemetrySnapshot,
    #[serde(default)]
    pub cloud_active: bool,
    pub voice_enabled: bool,
    pub preferences: Preferences,
    pub mic_source: String,
    pub mic_label: String,
    pub last_action: Option<String>,
    #[serde(default)]
    pub actions: Vec<ActionEvent>,
    #[serde(default)]
    pub activity_log: Vec<String>,
    #[serde(default)]
    pub current_instruction: Option<String>,
    #[serde(skip)]
    pub model_result: Option<String>,
    #[serde(default)]
    pub instruction_sent_ms: Option<f64>,
    pub error: Option<AppError>,
    #[serde(default)]
    pub error_kind: Option<String>,
    #[serde(default)]
    pub refreshing: bool,
    pub status_line: String,
    pub tray_title: String,
}

impl AppSnapshot {
    pub fn require_public(&self) -> Result<(), AppError> {
        if self.private_input.is_some() {
            return Err(AppError::new("privacy_active"));
        }
        Ok(())
    }

    /// Foreground device polling never depends on ChatGPT sign-in.
    pub fn can_scan_devices(&self) -> bool {
        self.private_input.is_none()
    }

    pub fn disconnected_by_poll(&self) -> Option<&DeviceSummary> {
        // Enabling QuickTime capture briefly removes the iPhone from usbmuxd
        // and gives it a new DeviceID. AVFoundation owns disconnect detection
        // for an open USB screen (including its bounded first-frame wait).
        self.active_device.as_ref().filter(|d| {
            (d.usb_id.is_none() || self.waiting_for_unlock) && !d.is_attached(&self.devices)
        })
    }

    pub fn preview_target(&self) -> Option<&DeviceSummary> {
        self.selected_device
            .as_ref()
            .and_then(|id| self.devices.iter().find(|d| &d.id == id && d.is_online()))
            .or_else(|| self.devices.iter().find(|d| d.is_online()))
    }

    /// Local scrcpy/iOS preview requires only an online device, never a ChatGPT account.
    pub fn can_preview(&self) -> bool {
        !self.phase.is_session_active() && self.preview_target().is_some()
    }

    /// The existing device stream remains available during a cloud handshake.
    pub fn has_local_preview(&self) -> bool {
        matches!(
            self.phase,
            AppPhase::PreviewOnly | AppPhase::Streaming | AppPhase::Controlling
        ) || (self.phase == AppPhase::Connecting && self.cloud_active)
    }

    /// Permission to submit a request, independent of whether a peer exists.
    pub fn can_control_remote(&self) -> bool {
        self.preferences.ai.local_model().is_none()
            && self.auth.signed_in
            && self.private_input.is_none()
            && self.has_local_preview()
    }

    pub fn model_active(&self) -> bool {
        self.preferences.ai.local_model().is_some() && self.current_instruction.is_some()
    }

    pub fn ai_busy(&self) -> bool {
        self.cloud_active || self.model_active()
    }

    pub fn requires_login(&self) -> bool {
        !self.auth.signed_in && self.preferences.ai.local_model().is_none()
    }
}

pub fn now_epoch_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as f64)
        .unwrap_or_default()
}

enum AutoConnect {
    Single,
    // Even unplugging or replacing the phone must not start a new session
    // after the user closed the private input screen.
    #[cfg(target_os = "macos")]
    Manual,
    Suppressed(String),
    // The capture task can exit before the poll that confirms a USB detach.
    // Only a detach followed by the same iPhone's return permits an automatic retry.
    AwaitDetach(String, u32),
    AwaitIphone(String),
}

pub struct AppCore {
    #[cfg(target_os = "macos")]
    pending_action: Option<(Proposal, tokio::sync::oneshot::Sender<()>)>,
    cloud: cloud::Cloud,
    fastest_status: crate::fastest::Status,
    auth_file: PathBuf,
    config_path: PathBuf,
    bundle: LocaleBundle,
    snapshot: AppSnapshot,
    auto_connect: AutoConnect,
    raw_logs: Vec<LogLine>,
    auth_expires_unix: Option<i64>,
}

#[derive(Debug, Clone)]
enum LogLine {
    Key(&'static str, Vec<(String, String)>),
    Raw(String),
}

impl AppCore {
    pub fn new(auth_file: PathBuf) -> Self {
        let config_path = default_config_path();
        Self::with_config_path(auth_file, config_path)
    }

    pub fn with_config_path(auth_file: PathBuf, config_path: PathBuf) -> Self {
        let prefs = load_preferences(&config_path);
        let bundle = LocaleBundle::new(prefs.language.as_deref());
        let mut core = Self {
            #[cfg(target_os = "macos")]
            pending_action: None,
            cloud: Default::default(),
            fastest_status: Default::default(),
            auth_file,
            config_path,
            bundle,
            snapshot: AppSnapshot {
                preferences: prefs,
                ..AppSnapshot::default()
            },
            auto_connect: AutoConnect::Single,
            raw_logs: Vec::new(),
            auth_expires_unix: None,
        };
        core.refresh_auth();
        core.sync_labels();
        core
    }

    pub fn snapshot(&self) -> AppSnapshot {
        self.snapshot.clone()
    }

    pub fn bundle(&self) -> &LocaleBundle {
        &self.bundle
    }

    pub fn desktop_state(&self) -> DesktopState {
        let mut snapshot = self.snapshot.clone();
        snapshot.fastest_plan = self.fastest_status.displayed();
        let view = derive_view(&snapshot, &self.bundle, now_epoch_ms());
        #[cfg(target_os = "macos")]
        let view = {
            let mut view = view;
            view.settings.proposal = self
                .pending_action
                .as_ref()
                .map(|(action, _)| action.clone());
            view
        };
        DesktopState {
            snapshot,
            i18n: self.bundle.clone(),
            view,
        }
    }

    pub fn auth_file(&self) -> &Path {
        &self.auth_file
    }

    pub fn target_device(&self) -> Option<&DeviceSummary> {
        if let Some(active) = &self.snapshot.active_device {
            return Some(active);
        }
        if let Some(sel) = &self.snapshot.selected_device {
            if let Some(dev) = self.snapshot.devices.iter().find(|d| &d.id == sel) {
                return Some(dev);
            }
        }
        self.snapshot.devices.first()
    }

    pub fn effective_mic(&self) -> MicSource {
        let requested = MicSource::parse_opt(&self.snapshot.preferences.mic).unwrap_or_default();
        if requested == MicSource::Phone
            && self
                .target_device()
                .is_some_and(|d| d.platform.eq_ignore_ascii_case("ios"))
        {
            return MicSource::Computer;
        }
        requested
    }

    fn normalize_mic_for_target(&mut self) {
        if self
            .target_device()
            .is_some_and(|d| d.platform.eq_ignore_ascii_case("ios"))
            && MicSource::parse_opt(&self.snapshot.preferences.mic) == Some(MicSource::Phone)
        {
            self.snapshot.preferences.mic = "computer".to_owned();
        }
    }

    fn clear_fastest_error(&mut self) {
        if matches!(
            self.snapshot.error_kind.as_deref(),
            Some("fastest_required" | "fastest_unknown")
        ) {
            if self.snapshot.phase == AppPhase::PreviewOnly {
                self.snapshot.error = None;
                self.snapshot.error_kind = None;
            } else {
                self.on_session_ended(None);
            }
        }
    }

    pub fn begin_plan_check(&mut self) -> Option<u64> {
        if !self.snapshot.cloud_active
            || !self.snapshot.auth.signed_in
            || self.snapshot.preferences.speed != "ultrafast"
        {
            return None;
        }
        self.fastest_status.begin()
    }

    pub fn finish_plan_check(&mut self, generation: u64, plan: crate::fastest::Plan) {
        self.refresh_auth();
        self.fastest_status.finish(generation, plan);
    }

    pub fn refresh_auth(&mut self) {
        let previous_account = self.snapshot.auth.account_id.clone();
        let status = inspect_status(&self.auth_file, now_unix_secs());
        let codex_available = existing_codex_auth_file().is_some();
        self.fastest_status.sync(match &status {
            AuthStatus::SignedIn { creds, .. }
                if self.snapshot.preferences.speed == "ultrafast" =>
            {
                Some(creds)
            }
            _ => None,
        });
        self.snapshot.auth = match status {
            AuthStatus::SignedIn {
                creds,
                expired,
                can_refresh,
            } if !expired || can_refresh => {
                self.auth_expires_unix = Some(creds.expires_at);
                AuthSnapshot {
                    signed_in: true,
                    email: creds.email.clone(),
                    account_id: Some(creds.account_id.clone()),
                    plan: Some(display_plan(creds.plan_type.as_deref()).to_owned()),
                    is_paid: is_paid_plan(creds.plan_type.as_deref()),
                    plan_notice: (!is_paid_plan(creds.plan_type.as_deref()))
                        .then(|| self.bundle.t("notice.free.body")),
                    expires_at: Some(skyphone::i18n::format_expiry_localized(
                        &self.bundle,
                        creds.expires_at,
                        now_unix_secs(),
                    )),
                    codex_available,
                    oauth_waiting: self.snapshot.auth.oauth_waiting,
                }
            }
            _ => {
                self.auth_expires_unix = None;
                AuthSnapshot {
                    codex_available,
                    oauth_waiting: self.snapshot.auth.oauth_waiting,
                    ..AuthSnapshot::default()
                }
            }
        };
        if self.snapshot.auth.account_id != previous_account {
            if !self.snapshot.model_active() {
                self.stop_ai();
            }
            self.clear_fastest_error();
        }
        if !self.snapshot.auth.signed_in
            && matches!(self.snapshot.phase, AppPhase::Idle | AppPhase::DeviceFound)
        {
            self.snapshot.phase = AppPhase::SignedOut;
        } else if self.snapshot.auth.signed_in && self.snapshot.phase == AppPhase::SignedOut {
            self.snapshot.phase = if self.snapshot.devices.is_empty() {
                AppPhase::Idle
            } else {
                AppPhase::DeviceFound
            };
        }
        self.sync_labels();
    }

    pub fn set_oauth_waiting(&mut self, waiting: bool) {
        self.snapshot.auth.oauth_waiting = waiting;
        self.sync_labels();
    }

    pub fn signed_out(&mut self) {
        self.stop_ai();
        self.cancel_iphone_reconnect();
        if self.snapshot.active_device.is_none() {
            self.snapshot.phase = AppPhase::SignedOut;
        }
        self.snapshot.error = None;
        self.snapshot.error_kind = None;
        self.snapshot.current_instruction = None;
        self.snapshot.instruction_sent_ms = None;
        self.snapshot.actions.clear();
        self.snapshot.activity_log.clear();
        self.raw_logs.clear();
        self.refresh_auth();
    }

    #[cfg(target_os = "macos")]
    pub fn set_waiting_for_unlock(&mut self, waiting: bool) {
        self.snapshot.waiting_for_unlock = waiting;
    }

    pub fn set_refreshing(&mut self, refreshing: bool) {
        self.snapshot.refreshing = refreshing;
    }

    pub fn set_instruction(&mut self, text: Option<String>) {
        if let Some(t) = &text {
            self.push_log_key("status.log.instruction", &[("text", t)]);
            self.snapshot.instruction_sent_ms = Some(now_epoch_ms());
        } else {
            self.snapshot.instruction_sent_ms = None;
            #[cfg(target_os = "macos")]
            {
                self.pending_action = None;
            }
        }
        self.snapshot.current_instruction = text;
    }

    #[cfg(target_os = "macos")]
    pub fn propose(
        &mut self,
        action: skyphone::skydive::PreviewAction,
    ) -> Result<tokio::sync::oneshot::Receiver<()>, AppError> {
        self.snapshot.require_public()?;
        if !self.snapshot.model_active() {
            return Err(AppError::new("preview_ended"));
        }
        let id = getrandom::u64()
            .map_err(|_| AppError::new("model_inference"))?
            .to_string();
        let (send, receive) = tokio::sync::oneshot::channel();
        self.pending_action = Some((Proposal { id, action }, send));
        Ok(receive)
    }

    #[cfg(target_os = "macos")]
    pub fn confirm(&mut self, id: &str) -> Result<(), AppError> {
        self.snapshot.require_public()?;
        let (_, signal) = self
            .pending_action
            .take_if(|(p, _)| p.id == id)
            .ok_or_else(|| AppError::new("model_screen_changed"))?;
        signal
            .send(())
            .map_err(|_| AppError::new("model_screen_changed"))
    }

    #[cfg(target_os = "macos")]
    pub fn begin_model(&mut self, task: &str) -> Result<(), AppError> {
        self.snapshot.require_public()?;
        if self.snapshot.ai_busy() {
            return Err(AppError::new("model_busy"));
        }
        if !self.snapshot.has_local_preview() {
            return Err(AppError::new("not_connected"));
        }
        self.snapshot.error = None;
        self.snapshot.error_kind = None;
        self.snapshot.model_result = None;
        self.set_instruction(Some(task.to_owned()));
        Ok(())
    }

    #[cfg(target_os = "macos")]
    pub fn finish_model(&mut self, outcome: Result<String, AppError>) {
        self.set_instruction(None);
        match outcome {
            Ok(text) => self.snapshot.model_result = Some(text),
            Err(err) => self.preview_only(err),
        }
    }

    fn push_log_line(&mut self, line: LogLine) {
        if self.raw_logs.len() >= MAX_ACTIVITY_LOGS {
            let drop = self.raw_logs.len() - MAX_ACTIVITY_LOGS + 1;
            self.raw_logs.drain(..drop);
        }
        self.raw_logs.push(line);
        self.rebuild_logs();
    }

    pub fn push_log(&mut self, line: String) {
        self.push_log_line(LogLine::Raw(line));
    }

    fn push_log_key(&mut self, key: &'static str, pairs: &[(&str, &str)]) {
        let owned = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        self.push_log_line(LogLine::Key(key, owned));
    }

    fn rebuild_logs(&mut self) {
        self.snapshot.activity_log = self
            .raw_logs
            .iter()
            .map(|line| match line {
                LogLine::Raw(s) => s.clone(),
                LogLine::Key(key, pairs) => {
                    let refs: Vec<(&str, &str)> = pairs
                        .iter()
                        .map(|(k, v)| (k.as_str(), v.as_str()))
                        .collect();
                    self.bundle.format(key, &params(&refs))
                }
            })
            .collect();
    }

    /// A new connection requires a single eligible device. A USB reconnect is
    /// pinned to the previous iPhone even if another phone remains online.
    pub fn apply_devices(&mut self, mut devices: Vec<DeviceSummary>) -> Option<DeviceSummary> {
        if self.snapshot.private_input.is_some() {
            return None;
        }
        for d in &mut devices {
            if d.name.trim().is_empty() {
                d.name = self.bundle.t("device.genericAndroid");
            }
            d.detail = d.localized_detail(&self.bundle.locale);
        }
        match &self.auto_connect {
            AutoConnect::Suppressed(id) if !devices.iter().any(|d| &d.id == id) => {
                self.auto_connect = AutoConnect::Single;
            }
            AutoConnect::AwaitDetach(id, old)
                if !devices
                    .iter()
                    .any(|d| d.usb_id == Some(*old) && &d.id == id && d.is_online()) =>
            {
                self.auto_connect = AutoConnect::AwaitIphone(id.clone());
            }
            _ => {}
        }
        self.snapshot.devices = devices;
        let first_online = self
            .snapshot
            .devices
            .iter()
            .find(|d| d.is_online())
            .or_else(|| self.snapshot.devices.first())
            .map(|d| d.id.clone());
        if let AutoConnect::AwaitIphone(id) = &self.auto_connect {
            self.snapshot.selected_device = Some(id.clone());
        } else if let Some(sel) = &self.snapshot.selected_device {
            let selected_iphone = self
                .snapshot
                .active_device
                .as_ref()
                .is_some_and(|d| d.usb_id.is_some() && &d.id == sel);
            if !selected_iphone && !self.snapshot.devices.iter().any(|d| &d.id == sel) {
                self.snapshot.selected_device = first_online;
            }
        } else {
            self.snapshot.selected_device = first_online;
        }

        let idle_phase = if self.snapshot.auth.signed_in {
            AppPhase::DeviceFound
        } else {
            AppPhase::SignedOut
        };
        let mut auto_target = None;
        if !self.snapshot.phase.is_session_active() {
            if self.snapshot.devices.is_empty() {
                self.snapshot.phase = if self.snapshot.auth.signed_in {
                    AppPhase::Idle
                } else {
                    AppPhase::SignedOut
                };
                self.snapshot.error = None;
                self.snapshot.error_kind = None;
            } else if self.snapshot.phase != AppPhase::Error
                || matches!(
                    self.auto_connect,
                    AutoConnect::Single | AutoConnect::AwaitIphone(_)
                )
            {
                self.snapshot.error = None;
                self.snapshot.error_kind = None;
                self.snapshot.phase = idle_phase;
                if self.snapshot.preferences.auto_connect {
                    let mut online = self.snapshot.devices.iter().filter(|d| d.is_online());
                    auto_target = match &self.auto_connect {
                        AutoConnect::AwaitIphone(_) => self.reconnected_iphone(),
                        AutoConnect::AwaitDetach(..) => None,
                        #[cfg(target_os = "macos")]
                        AutoConnect::Manual => None,
                        policy => online.next().filter(|only| {
                            online.next().is_none()
                                && !matches!(policy, AutoConnect::Suppressed(id) if id == &only.id)
                        }),
                    }
                    .cloned();
                }
            }
        }
        self.normalize_mic_for_target();
        self.sync_labels();
        auto_target
    }

    fn reconnected_iphone(&self) -> Option<&DeviceSummary> {
        let AutoConnect::AwaitIphone(id) = &self.auto_connect else {
            return None;
        };
        self.snapshot
            .devices
            .iter()
            .find(|d| d.usb_id.is_some() && &d.id == id && d.is_online())
    }

    // A fresh frame confirms that the stream survived USB re-enumeration.
    // Without one, keep the previous ID so a fast replug is still detected
    // when the old capture task exits after the device poll.
    pub fn confirm_video_connection(&mut self) {
        let Some(active) = self
            .snapshot
            .active_device
            .as_mut()
            .filter(|d| d.usb_id.is_some())
        else {
            return;
        };
        if let Some(phone) = self
            .snapshot
            .devices
            .iter()
            .find(|d| d.id == active.id && d.usb_id.is_some())
        {
            active.usb_id = phone.usb_id;
        }
    }

    #[cfg(target_os = "macos")]
    pub fn set_recording(&mut self, status: crate::recording::Status) {
        self.snapshot.recording = Some(status);
        self.sync_labels();
    }

    #[cfg(target_os = "macos")]
    pub fn set_private_input(&mut self, stage: Option<PrivateInput>) {
        if stage.is_none() {
            self.auto_connect = AutoConnect::Manual;
        } else {
            self.pending_action = None;
        }
        self.snapshot.private_input = stage;
    }

    pub fn begin_connect(&mut self, device: &DeviceSummary) -> Result<(), AppError> {
        self.snapshot.require_public()?;
        if !device.is_online() {
            let err = if device.status == "unauthorized" {
                AppError::new("unauthorized")
            } else {
                AppError::new("device_disconnected").with_param("name", device.name.clone())
            };
            self.snapshot.error_kind = Some(err.kind().to_owned());
            self.snapshot.error = Some(err.clone());
            self.snapshot.phase = AppPhase::Error;
            self.sync_labels();
            return Err(err);
        }
        self.auto_connect = AutoConnect::Single;
        self.snapshot.selected_device = Some(device.id.clone());
        self.snapshot.active_device = Some(device.clone());
        self.normalize_mic_for_target();
        self.snapshot.telemetry = TelemetrySnapshot::default();
        self.snapshot.last_action = None;
        self.snapshot.actions.clear();
        self.snapshot.activity_log.clear();
        self.raw_logs.clear();
        self.snapshot.current_instruction = None;
        self.snapshot.instruction_sent_ms = None;
        self.snapshot.error = None;
        self.snapshot.error_kind = None;
        self.snapshot.phase = AppPhase::Connecting;
        self.push_log_key(
            "status.log.connecting",
            &[("name", &device.name), ("detail", &device.detail)],
        );
        self.sync_labels();
        Ok(())
    }

    pub fn enter_local_preview(&mut self) {
        if self.snapshot.active_device.is_some() {
            self.snapshot.cloud_active = false;
            self.snapshot.telemetry.rtt_ms = None;
            self.set_instruction(None);
            self.snapshot.phase = AppPhase::PreviewOnly;
            self.snapshot.error = None;
            self.snapshot.error_kind = None;
            self.snapshot.voice_enabled = false;
            self.push_log_key("status.log.localPreview", &[]);
            self.sync_labels();
        }
    }

    pub fn preview_only(&mut self, error: AppError) {
        if self.snapshot.active_device.is_some() {
            let reason = error.localize(&self.bundle);
            self.snapshot.phase = AppPhase::PreviewOnly;
            self.snapshot.error_kind = Some(error.kind().to_owned());
            self.snapshot.error = Some(error);
            self.snapshot.voice_enabled = false;
            self.push_log_key("status.log.previewOnly", &[("reason", &reason)]);
            self.sync_labels();
        }
    }

    pub fn on_session_phase(&mut self, phase: SessionPhase) {
        if self.snapshot.active_device.is_none() {
            return;
        }
        let prev = self.snapshot.phase;
        self.snapshot.phase = match phase {
            SessionPhase::Connecting => AppPhase::Connecting,
            SessionPhase::Reconnecting => {
                if prev != AppPhase::Reconnecting {
                    self.push_log_key("status.log.streamInterrupted", &[]);
                }
                AppPhase::Reconnecting
            }
            SessionPhase::Streaming => {
                if prev == AppPhase::Connecting
                    || prev == AppPhase::Reconnecting
                    || prev == AppPhase::PreviewOnly
                {
                    self.push_log_key(
                        if prev == AppPhase::Reconnecting {
                            "status.log.streamRestored"
                        } else {
                            "status.log.streamConnected"
                        },
                        &[],
                    );
                }
                self.snapshot.error = None;
                self.snapshot.error_kind = None;
                AppPhase::Streaming
            }
            SessionPhase::Controlling => AppPhase::Controlling,
        };
        self.sync_labels();
    }

    pub fn on_telemetry(&mut self, t: &SessionTelemetry) {
        self.snapshot.telemetry = TelemetrySnapshot {
            fps: t.fps,
            bitrate_kbps: t.bitrate_kbps,
            rtt_ms: if self.snapshot.cloud_active {
                t.rtt_ms
            } else {
                None
            },
            width: t.width,
            height: t.height,
            actions_executed: t.actions_executed,
            frames_received: t.frames_received,
        };
        if let Some(dev) = self.snapshot.active_device.as_mut() {
            if !t.device_name.trim().is_empty() {
                dev.name = short_device_name(&t.device_name);
            }
            if t.width > 0 && t.height > 0 {
                dev.width = t.width;
                dev.height = t.height;
            }
        }
        self.sync_labels();
    }

    pub fn on_action(&mut self, action: &ActionLogEntry) {
        let kind = normalize_action_kind(&action.command_type);
        self.snapshot.last_action = Some(format!("{kind} · {}", action.status));
        self.push_log(format!("{kind} · {}", action.status));
        if self.snapshot.actions.len() >= MAX_ACTION_EVENTS {
            let drop = self.snapshot.actions.len() - MAX_ACTION_EVENTS + 1;
            self.snapshot.actions.drain(..drop);
        }
        self.snapshot.actions.push(ActionEvent {
            id: action.command_id.clone(),
            kind: kind.to_owned(),
            raw_type: action.command_type.clone(),
            status: action.status.clone(),
            timestamp_ms: action.timestamp_ms,
        });
        self.sync_labels();
    }

    pub fn on_session_ended(&mut self, error: Option<AppError>) {
        self.stop_ai();
        self.snapshot.model_result = None;
        self.cloud = cloud::Cloud::default();
        self.snapshot.cloud_active = false;
        self.snapshot.waiting_for_unlock = false;
        if let Some(device) = &self.snapshot.active_device {
            let resume = error.is_some()
                && matches!(self.auto_connect, AutoConnect::Single)
                && self.snapshot.preferences.auto_connect
                && self.snapshot.selected_device.as_ref() == Some(&device.id);
            self.auto_connect = match device.usb_id {
                Some(old) if resume && device.is_attached(&self.snapshot.devices) => {
                    AutoConnect::AwaitDetach(device.id.clone(), old)
                }
                Some(_) if resume => AutoConnect::AwaitIphone(device.id.clone()),
                _ => AutoConnect::Suppressed(device.id.clone()),
            };
        }
        self.snapshot.active_device = None;
        self.snapshot.voice_enabled = false;
        self.snapshot.telemetry = TelemetrySnapshot::default();
        self.snapshot.current_instruction = None;
        self.snapshot.instruction_sent_ms = None;
        match error {
            Some(err) => {
                self.snapshot.error_kind = Some(err.kind().to_owned());
                self.snapshot.error = Some(err);
                self.snapshot.phase = AppPhase::Error;
            }
            None => {
                self.snapshot.error = None;
                self.snapshot.error_kind = None;
                self.snapshot.phase = if !self.snapshot.auth.signed_in {
                    AppPhase::SignedOut
                } else if self.snapshot.devices.is_empty() {
                    AppPhase::Idle
                } else {
                    AppPhase::DeviceFound
                };
            }
        }
        self.sync_labels();
    }

    pub fn suppress_autoconnect_current(&mut self) {
        if let Some(dev) = &self.snapshot.active_device {
            self.auto_connect = AutoConnect::Suppressed(dev.id.clone());
        } else if self.snapshot.devices.len() == 1 {
            self.auto_connect = AutoConnect::Suppressed(self.snapshot.devices[0].id.clone());
        } else {
            self.cancel_iphone_reconnect();
        }
    }

    fn cancel_iphone_reconnect(&mut self) {
        if let AutoConnect::AwaitDetach(id, _) | AutoConnect::AwaitIphone(id) = &self.auto_connect {
            self.auto_connect = AutoConnect::Suppressed(id.clone());
        }
    }

    pub fn set_voice(&mut self, enabled: bool) {
        self.snapshot.voice_enabled = enabled;
        self.sync_labels();
    }

    pub fn select_device(&mut self, id: Option<String>) {
        if let Some(want) = id {
            if self.snapshot.devices.iter().any(|d| d.id == want) {
                self.cancel_iphone_reconnect();
                self.snapshot.selected_device = Some(want);
            }
        }
        self.normalize_mic_for_target();
        self.sync_labels();
    }

    pub fn set_onboarding_completed(&mut self, completed: bool) -> Result<(), AppError> {
        let mut prefs = self.snapshot.preferences.clone();
        prefs.onboarding_completed = completed;
        save_preferences(&self.config_path, &prefs)?;
        self.snapshot.preferences = prefs;
        Ok(())
    }

    pub fn set_preferences(&mut self, prefs: Preferences) -> Result<(), AppError> {
        let mut prefs = prefs.validate()?;
        let model_changed = prefs.ai != self.snapshot.preferences.ai;
        if model_changed {
            self.snapshot.require_public()?;
            if self.snapshot.ai_busy() {
                return Err(AppError::new("model_busy"));
            }
            #[cfg(target_os = "macos")]
            if let Some(id) = prefs.ai.local_model() {
                crate::omlx::require_model(id)?;
            }
        }
        if self.snapshot.cloud_active && prefs.mic != self.snapshot.preferences.mic {
            return Err(AppError::new("remote_unavailable"));
        }
        if let Some(device) = self.target_device() {
            prefs.mic = crate::session::resolve_device_mic(&prefs, device)?
                .as_str()
                .to_owned();
        }
        save_preferences(&self.config_path, &prefs)?;
        let prev_locale = self.bundle.locale.clone();
        self.bundle = LocaleBundle::new(prefs.language.as_deref());
        let speed_changed = self.snapshot.preferences.speed != prefs.speed;
        if !prefs.auto_connect {
            self.cancel_iphone_reconnect();
        }
        self.snapshot.preferences = prefs;
        if model_changed {
            self.snapshot.model_result = None;
            if self.snapshot.phase == AppPhase::PreviewOnly {
                self.snapshot.error = None;
                self.snapshot.error_kind = None;
            }
        }
        if speed_changed && self.snapshot.preferences.speed == "ultrafast" {
            self.refresh_auth();
        }
        if self.snapshot.preferences.speed == "default" {
            self.fastest_status.sync(None);
            self.clear_fastest_error();
        }
        if self.bundle.locale != prev_locale {
            for d in &mut self.snapshot.devices {
                d.detail = d.localized_detail(&self.bundle.locale);
            }
            if let Some(active) = &mut self.snapshot.active_device {
                active.detail = active.localized_detail(&self.bundle.locale);
            }
            if let Some(exp) = self.auth_expires_unix {
                self.snapshot.auth.expires_at = Some(skyphone::i18n::format_expiry_localized(
                    &self.bundle,
                    exp,
                    now_unix_secs(),
                ));
            }
            self.snapshot.auth.plan_notice = (self.snapshot.auth.signed_in
                && !self.snapshot.auth.is_paid)
                .then(|| self.bundle.t("notice.free.body"));
            self.rebuild_logs();
        }
        self.sync_labels();
        Ok(())
    }

    pub fn sync_labels(&mut self) {
        let mic = self.effective_mic();
        let mic_key = match mic {
            MicSource::Computer => "composer.mic.computer",
            MicSource::Phone => "composer.mic.phone",
        };
        let mic_label = self.bundle.t(mic_key);
        let status_line = compute_status_line(&self.snapshot, &self.bundle);
        let tray_title = compute_tray_title(&self.snapshot, &self.bundle);
        let status_line = if self.snapshot.voice_enabled && self.snapshot.phase.is_session_active()
        {
            format!("{status_line} · {mic_label}")
        } else {
            status_line
        };
        self.snapshot.mic_source = mic.as_str().to_owned();
        self.snapshot.mic_label = mic_label;
        self.snapshot.status_line = status_line;
        self.snapshot.tray_title = tray_title;
    }
}

pub fn short_device_name(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some((first, _)) = trimmed.split_once(" (") {
        if !first.trim().is_empty() {
            return first.trim().to_owned();
        }
    }
    trimmed.to_owned()
}

pub fn compute_status_line(s: &AppSnapshot, bundle: &LocaleBundle) -> String {
    let dev_name = s
        .active_device
        .as_ref()
        .map(|d| short_device_name(&d.name))
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| bundle.t("status.phoneFallback"));
    match s.phase {
        AppPhase::SignedOut if s.devices.is_empty() && !s.requires_login() => {
            bundle.t("status.idle")
        }
        AppPhase::SignedOut => {
            if s.devices.len() == 1 {
                bundle.format(
                    "status.ready",
                    &params(&[("name", &short_device_name(&s.devices[0].name))]),
                )
            } else if !s.devices.is_empty() {
                bundle.format(
                    "status.devicesFound",
                    &params(&[("count", &s.devices.len().to_string())]),
                )
            } else {
                bundle.t("status.signedOut")
            }
        }
        AppPhase::Idle => bundle.t("status.idle"),
        AppPhase::DeviceFound => {
            if s.devices.len() == 1 {
                bundle.format(
                    "status.ready",
                    &params(&[("name", &short_device_name(&s.devices[0].name))]),
                )
            } else {
                bundle.format(
                    "status.devicesFound",
                    &params(&[("count", &s.devices.len().to_string())]),
                )
            }
        }
        AppPhase::Connecting => {
            let name = s
                .active_device
                .as_ref()
                .map(|d| short_device_name(&d.name))
                .unwrap_or_else(|| bundle.t("status.deviceFallback"));
            bundle.format("status.connecting", &params(&[("name", &name)]))
        }
        AppPhase::Reconnecting => {
            bundle.format("status.reconnecting", &params(&[("name", &dev_name)]))
        }
        AppPhase::PreviewOnly => {
            bundle.format("status.previewOnly", &params(&[("name", &dev_name)]))
        }
        AppPhase::Streaming => {
            let fps = s.telemetry.fps.round().max(0.0) as u32;
            let rate = if let Some(rtt) = s.telemetry.rtt_ms.filter(|v| *v > 0.0) {
                format!("{} ms", rtt.round() as u32)
            } else if s.telemetry.bitrate_kbps > 0 {
                format!("{:.1} Mbps", s.telemetry.bitrate_kbps as f64 / 1000.0)
            } else {
                bundle.t("status.live")
            };
            bundle.format(
                "status.connected",
                &params(&[
                    ("name", &dev_name),
                    ("fps", &fps.to_string()),
                    ("rate", &rate),
                ]),
            )
        }
        AppPhase::Controlling => {
            let fps = s.telemetry.fps.round().max(0.0) as u32;
            bundle.format(
                "status.controlling",
                &params(&[("name", &dev_name), ("fps", &fps.to_string())]),
            )
        }
        AppPhase::Error => {
            let detail = s
                .error
                .as_ref()
                .map(|e| e.localize(bundle))
                .unwrap_or_else(|| bundle.t("status.connectionFailed"));
            bundle.format("status.error", &params(&[("detail", &detail)]))
        }
    }
}

pub fn compute_tray_title(s: &AppSnapshot, bundle: &LocaleBundle) -> String {
    let name = s
        .active_device
        .as_ref()
        .map(|d| short_device_name(&d.name))
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| bundle.t("status.phoneFallback"));
    #[cfg(target_os = "macos")]
    if s.recording
        .as_ref()
        .is_some_and(|r| r.phase == crate::recording::Phase::Recording)
    {
        return format!("● REC {name}");
    }
    match s.phase {
        AppPhase::Connecting | AppPhase::Reconnecting => format!("… {name}"),
        AppPhase::Streaming | AppPhase::Controlling => format!("● {name}"),
        AppPhase::PreviewOnly => format!("○ {name}"),
        _ => String::new(),
    }
}

pub fn normalize_action_kind(raw: &str) -> &str {
    let stripped = raw.strip_prefix("computer.").unwrap_or(raw);
    match stripped {
        "Click" | "click" => "click",
        "TapText" | "tap_text" => "tap_text",
        "Text" | "text" | "type" => "text",
        "Swipe" | "swipe" | "Fling" | "fling" => "swipe",
        "Scroll" | "scroll" => "scroll",
        "Drag" | "drag" => "drag",
        "LongPress" | "long_press" => "long_press",
        "Pinch" | "pinch" => "pinch",
        "Press" | "press" | "KeyEvent" | "key_event" => "press",
        "Wait" | "wait" | "Sleep" | "sleep" => "wait",
        "LaunchApp" | "launch_app" => "launch_app",
        "Stop" | "stop" => "stop",
        "Back" | "back" => "back",
        "Home" | "home" => "home",
        "Screenshot" | "screenshot" => "screenshot",
        "Move" | "move" => "move",
        "Release" | "release" => "release",
        "Gesture" | "gesture" => "gesture",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_core(auth_file: PathBuf) -> AppCore {
        let dir = tempfile::tempdir().unwrap();
        let cfg = dir.keep().join("config.json");
        let mut core = AppCore::with_config_path(auth_file, cfg);
        core.bundle = LocaleBundle::with_system_locale(Some("en"), None);
        core.sync_labels();
        core
    }

    fn sample_device(id: &str, name: &str) -> DeviceSummary {
        DeviceSummary {
            id: id.to_owned(),
            usb_id: None,
            platform: "android".to_owned(),
            name: name.to_owned(),
            detail: "Android 15 · USB".to_owned(),
            os_version: Some("15".to_owned()),
            is_simulator: false,
            width: 480,
            height: 1056,
            status: "online".to_owned(),
            connection: "usb".to_owned(),
        }
    }

    fn iphone(id: &str) -> DeviceSummary {
        DeviceSummary {
            platform: "ios".into(),
            usb_id: Some(10),
            os_version: Some("17.6.1".into()),
            ..sample_device(id, "iPhone")
        }
    }

    fn signed_in_core() -> AppCore {
        let mut core = test_core(PathBuf::from("/nonexistent/auth.json"));
        core.snapshot.auth.signed_in = true;
        core.snapshot.auth.plan = Some("promax".to_owned());
        core.snapshot.auth.is_paid = true;
        core.snapshot.phase = AppPhase::Idle;
        core
    }

    fn local_phone() -> (AppCore, tokio::sync::oneshot::Receiver<()>) {
        let mut core = signed_in_core();
        let device = sample_device("usb", "Local fixture");
        let target = core.apply_devices(vec![device]).expect("auto-connect");
        core.begin_connect(&target).unwrap();
        let wake = core.local_ready();
        (core, wake)
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn local_model_runs_without_auth_or_cloud_and_can_switch_back_after_completion() {
        use crate::config::AiChoice;
        use tokio::sync::oneshot::error::TryRecvError;
        for device in [sample_device("usb", "Android"), iphone("ios-usb")] {
            let dir = tempfile::tempdir().unwrap();
            let config = dir.path().join("config.json");
            let local = Preferences {
                ai: AiChoice::Omlx {
                    model: "mlx-community/Qwen3-VL-2B-Instruct-4bit".into(),
                },
                ..Preferences::default()
            };
            save_preferences(&config, &local).unwrap();
            let mut core = AppCore::with_config_path(dir.path().join("auth.json"), config);
            let target = core.apply_devices(vec![device]).unwrap();
            let view = core.desktop_state().view;
            assert_eq!(view.onboarding.start_action, "connect_device");
            assert!(!view.auth_required);
            core.begin_connect(&target).unwrap();
            let mut wake = core.local_ready();
            let view = core.desktop_state().view;
            assert!(view.composer.can_type && view.composer.voice_disabled);
            assert!(view.notice.is_none() && view.session.preview_action_command.is_none());
            assert!(!core.snapshot().auth.signed_in);
            core.begin_model("home").unwrap();
            let view = core.desktop_state().view;
            assert_eq!(view.stage.badge.as_deref(), Some("oMLX"));
            assert!(view.settings.ai_busy && !view.composer.can_type);
            assert_eq!(
                core.set_preferences(Preferences::default())
                    .unwrap_err()
                    .code,
                "model_busy"
            );
            assert_eq!(core.begin_model("second").unwrap_err().code, "model_busy");
            core.finish_model(Ok("done".into()));
            assert_eq!(
                core.desktop_state().view.settings.ai_result.as_deref(),
                Some("done")
            );
            core.snapshot.auth.signed_in = true;
            assert!(core.request_voice(true).is_err());
            assert!(core.submit_instruction("never upload".into()).is_err());
            core.begin_model("screen").unwrap();
            core.finish_model(Err(AppError::new("model_inference")));
            assert!(!core.snapshot().ai_busy());
            assert!(core.snapshot().has_local_preview());
            assert!(core.desktop_state().view.notice.is_some());
            assert_eq!(wake.try_recv(), Err(TryRecvError::Empty));
            core.begin_model("cancel").unwrap();
            core.stop_ai();
            assert!(!core.snapshot().ai_busy());
            core.set_preferences(Preferences::default()).unwrap();
            assert_eq!(wake.try_recv(), Err(TryRecvError::Empty));
            core.submit_instruction("explicit cloud task".into())
                .unwrap();
            assert_eq!(wake.try_recv(), Ok(()));
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn local_approval_is_single_use_and_bound_to_the_current_public_preview() {
        use crate::config::AiChoice;
        use skyphone::skydive::PreviewAction;
        use tokio::sync::oneshot::error::TryRecvError;

        let (mut core, mut wake) = local_phone();
        core.snapshot.preferences.ai = AiChoice::Omlx {
            model: "mlx-community/Qwen3-VL-2B-Instruct-4bit".into(),
        };
        let tap = PreviewAction::Tap { x: 0.25, y: 0.75 };
        core.begin_model("tap").unwrap();
        let mut approved = core.propose(tap).unwrap();
        let id = core.desktop_state().view.settings.proposal.unwrap().id;
        assert!(core.confirm("stale").is_err());
        assert_eq!(approved.try_recv(), Err(TryRecvError::Empty));
        core.confirm(&id).unwrap();
        assert_eq!(approved.try_recv(), Ok(()));
        assert!(core.confirm(&id).is_err());

        let mut cancelled = core.propose(tap).unwrap();
        assert!(core.confirm(&id).is_err());
        core.stop_ai();
        assert_eq!(cancelled.try_recv(), Err(TryRecvError::Closed));
        assert!(core.desktop_state().view.settings.proposal.is_none());
        assert_eq!(wake.try_recv(), Err(TryRecvError::Empty));

        core.begin_model("next").unwrap();
        let mut interrupted = core.propose(tap).unwrap();
        let mut wake = core.local_ready();
        assert_eq!(interrupted.try_recv(), Err(TryRecvError::Closed));
        core.finish_model(Err(AppError::new("preview_ended")));
        core.begin_model("another").unwrap();
        let mut blocked = core.propose(tap).unwrap();
        let id = core.desktop_state().view.settings.proposal.unwrap().id;
        core.set_private_input(Some(PrivateInput::Stopping));
        assert_eq!(blocked.try_recv(), Err(TryRecvError::Closed));
        assert_eq!(core.confirm(&id).unwrap_err().code, "privacy_active");
        assert!(core.desktop_state().view.settings.proposal.is_none());
        assert_eq!(wake.try_recv(), Err(TryRecvError::Empty));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn missing_models_never_trigger_cloud_or_accept_a_path() {
        use crate::config::AiChoice;
        let (mut core, mut wake) = local_phone();
        let missing = Preferences {
            ai: AiChoice::Omlx {
                model: "../bad-model".into(),
            },
            ..Preferences::default()
        };
        assert_eq!(
            core.set_preferences(missing).unwrap_err().code,
            "model_missing"
        );
        core.snapshot.preferences.ai = AiChoice::Omlx {
            model: "unavailable".into(),
        };
        assert!(core.submit_instruction("should fail".into()).is_err());
        core.set_private_input(Some(PrivateInput::Stopping));
        assert_eq!(
            core.begin_model("blocked").unwrap_err().code,
            "privacy_active"
        );
        assert_eq!(
            wake.try_recv(),
            Err(tokio::sync::oneshot::error::TryRecvError::Empty)
        );
    }

    #[test]
    fn login_polling_and_local_operations_never_wake_the_cloud() {
        use tokio::sync::oneshot::error::TryRecvError;
        let (mut core, mut wake) = local_phone();
        core.snapshot.preferences.speed = "ultrafast".into();
        assert!(core.begin_plan_check().is_none());
        assert_eq!(core.snapshot().phase, AppPhase::PreviewOnly);
        assert!(core.snapshot().can_control_remote());
        for _ in 0..3 {
            let device = core.snapshot().active_device.unwrap();
            core.select_device(Some(device.id.clone()));
            assert!(core.apply_devices(vec![device]).is_none());
            core.on_telemetry(&SessionTelemetry::default());
            core.request_voice(false).unwrap();
            assert!(!core.snapshot().cloud_active);
            assert_eq!(wake.try_recv(), Err(TryRecvError::Empty));
        }
        core.signed_out();
        assert!(core.snapshot().has_local_preview());
        assert!(core.submit_instruction("blocked".into()).is_err());
        assert!(core.request_voice(true).is_err());
        core.snapshot.auth.signed_in = true;
        assert!(core.snapshot().can_control_remote());
        assert_eq!(wake.try_recv(), Err(TryRecvError::Empty));
    }

    #[test]
    fn prompts_survive_startup_and_teardown_and_only_finish_on_terminal_ack() {
        let (mut core, mut wake) = local_phone();
        core.submit_instruction("one".into()).unwrap();
        wake.try_recv().unwrap();
        assert_eq!(core.snapshot().phase, AppPhase::Connecting);
        assert!(core.snapshot().has_local_preview());
        core.submit_instruction("two".into()).unwrap();
        let mut first = core.take_cloud_request();
        assert_eq!(first.instruction_rx.try_recv().unwrap(), "one");
        assert!(first.instruction_rx.try_recv().is_err());
        core.request_voice(true).unwrap();
        core.request_voice(false).unwrap(); // hidden before acceptance
        assert!(!*first.stop_rx.borrow());
        core.cloud_phase(SessionPhase::Controlling);
        core.cloud_task_started();
        core.cloud_phase(SessionPhase::Streaming); // between batches
        core.on_telemetry(&SessionTelemetry::default());
        assert!(!*first.stop_rx.borrow());
        assert!(first.instruction_rx.try_recv().is_err());
        core.cloud_task_complete();
        assert_eq!(first.instruction_rx.try_recv().unwrap(), "two");
        assert!(!*first.stop_rx.borrow());
        core.cloud_task_complete();
        assert!(*first.stop_rx.borrow());
        assert!(!core.snapshot().cloud_active);
        assert!(core.snapshot().current_instruction.is_none());
        core.submit_instruction("three".into()).unwrap();
        core.cloud_phase(SessionPhase::Streaming); // late callback from old peer
        core.cloud_failed(AppError::new("session_closing"));
        core.local_ready().try_recv().unwrap();
        let mut next = core.take_cloud_request();
        assert_eq!(next.instruction_rx.try_recv().unwrap(), "three");
        assert!(next.instruction_rx.try_recv().is_err());
        core.stop_ai();
        assert!(*next.stop_rx.borrow());
        assert_eq!(core.snapshot().phase, AppPhase::PreviewOnly);
    }

    #[test]
    fn microphone_owns_only_the_voice_part_of_a_session() {
        let (mut core, mut wake) = local_phone();
        core.request_voice(true).unwrap();
        wake.try_recv().unwrap();
        let voice = core.take_cloud_request();
        assert!(*voice.voice_rx.borrow());
        core.request_voice(false).unwrap();
        assert!(!*voice.voice_rx.borrow() && *voice.stop_rx.borrow());
        let mut wake = core.local_ready();
        core.request_voice(true).unwrap();
        wake.try_recv().unwrap();
        let next = core.take_cloud_request();
        core.cloud_task_started(); // a spoken request was accepted
        core.request_voice(false).unwrap();
        assert!(!*next.voice_rx.borrow() && !*next.stop_rx.borrow());
        core.cloud_task_complete();
        assert!(*next.stop_rx.borrow());
        assert!(!core.snapshot().cloud_active);
        let mut wake = core.local_ready();
        core.request_voice(true).unwrap();
        wake.try_recv().unwrap();
        let last = core.take_cloud_request();
        core.cloud_task_started();
        core.cloud_task_complete();
        assert!(!*last.stop_rx.borrow()); // explicitly listening
        core.signed_out();
        assert!(*last.stop_rx.borrow());
        assert!(!core.snapshot().voice_enabled);
        assert!(core.snapshot().has_local_preview());
    }

    #[test]
    fn cancellation_failure_and_replug_do_not_replay_old_requests() {
        use tokio::sync::oneshot::error::TryRecvError;
        let (mut core, mut wake) = local_phone();
        core.submit_instruction("cancel".into()).unwrap();
        core.submit_instruction("queued".into()).unwrap();
        core.stop_ai();
        wake.try_recv().unwrap();
        assert!(*core.take_cloud_request().stop_rx.borrow());
        let mut wake = core.local_ready();
        assert_eq!(wake.try_recv(), Err(TryRecvError::Empty));
        core.submit_instruction("rejected".into()).unwrap();
        wake.try_recv().unwrap();
        let mut request = core.take_cloud_request();
        assert_eq!(request.instruction_rx.try_recv().unwrap(), "rejected");
        core.cloud_failed(AppError::new("access_denied"));
        assert!(*request.stop_rx.borrow());
        let mut wake = core.local_ready();
        assert_eq!(wake.try_recv(), Err(TryRecvError::Empty));
        assert_eq!(core.snapshot().error_kind.as_deref(), Some("access_denied"));
        core.request_voice(true).unwrap();
        wake.try_recv().unwrap();
        let voice = core.take_cloud_request();
        core.on_session_ended(Some(AppError::new("device_disconnected")));
        assert!(*voice.stop_rx.borrow());
        let phone = iphone("phone");
        core.begin_connect(&phone).unwrap();
        let mut wake = core.local_ready();
        assert_eq!(wake.try_recv(), Err(TryRecvError::Empty));
        assert!(!core.snapshot().voice_enabled);
        assert!(!core.snapshot().cloud_active);
        assert!(core.snapshot().current_instruction.is_none());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn private_input_stops_reconnect_and_stays_idle_on_replug_until_manual_connect() {
        let mut core = signed_in_core();
        let first = iphone("first");
        let other = sample_device("second", "Phone");
        assert!(core.apply_devices(vec![first.clone()]).is_some());
        core.begin_connect(&first).unwrap();
        core.set_voice(true);
        core.set_private_input(Some(PrivateInput::Stopping));
        core.on_session_ended(None);
        for phase in [
            PrivateInput::Ready,
            PrivateInput::Entering,
            PrivateInput::Sent,
            PrivateInput::FocusCleared,
        ] {
            core.set_private_input(Some(phase));
            assert!(!core.snapshot().voice_enabled);
            assert!(core.snapshot().active_device.is_none());
            assert!(core.apply_devices(vec![other.clone()]).is_none());
            assert!(core.begin_connect(&other).is_err());
        }
        core.set_private_input(None);
        assert!(core.apply_devices(vec![]).is_none());
        assert!(core.apply_devices(vec![other.clone()]).is_none());
        core.begin_connect(&other).unwrap();
        assert_eq!(core.snapshot().active_device.unwrap().id, "second");
    }

    #[test]
    fn restored_fastest_has_a_warning_and_can_return_to_default_after_auto_start_fails() {
        let mut core = signed_in_core();
        let prefs = Preferences {
            speed: "sd-ultrafast".into(),
            ..Preferences::default()
        };
        save_preferences(&core.config_path, &prefs).unwrap();
        core.snapshot.preferences = load_preferences(&core.config_path);
        assert_eq!(core.snapshot.preferences.speed, "ultrafast");
        assert!(core
            .desktop_state()
            .view
            .onboarding
            .subtitle
            .contains("ChatGPT Pro Max"));
        let dev = sample_device("one", "Phone");
        assert!(core.apply_devices(vec![dev.clone()]).is_some());
        core.begin_connect(&dev).unwrap();
        core.on_session_ended(Some(AppError::new("fastest_required")));
        assert!(core.apply_devices(vec![dev]).is_none());
        let notice = core.desktop_state().view.notice.unwrap();
        assert_eq!(notice.action_command.as_deref(), Some("use_default"));
        core.set_preferences(Preferences::default()).unwrap();
        assert!(core.desktop_state().view.notice.is_none());
        assert_eq!(core.snapshot.phase, AppPhase::DeviceFound);
    }

    #[test]
    fn failed_upgrade_and_default_selection_keep_preview_alive() {
        let mut core = signed_in_core();
        core.snapshot.preferences.speed = "ultrafast".into();
        let dev = sample_device("preview", "Phone");
        core.begin_connect(&dev).unwrap();
        core.preview_only(AppError::new("fastest_required"));
        assert_eq!(
            core.desktop_state()
                .view
                .notice
                .unwrap()
                .action_command
                .as_deref(),
            Some("use_default")
        );
        core.set_preferences(Preferences::default()).unwrap();
        assert_eq!(core.snapshot.phase, AppPhase::PreviewOnly);
        assert_eq!(core.snapshot.active_device.unwrap().id, dev.id);
        assert!(core.snapshot.error.is_none());
    }

    #[test]
    fn signed_out_is_initial_state_without_credentials() {
        let core = test_core(PathBuf::from("/nonexistent/auth.json"));
        assert_eq!(core.snapshot().phase, AppPhase::SignedOut);
        assert!(!core.snapshot().auth.signed_in);
        assert_eq!(core.snapshot().status_line, "Sign in to ChatGPT");
    }

    #[test]
    fn plus_plan_is_paid_without_warning_while_free_warns() {
        let dir = tempfile::tempdir().unwrap();
        let auth_file = dir.path().join("auth.json");
        let cfg = dir.path().join("config.json");
        for plan in ["plus", "pro", "promax"] {
            skyphone::auth::save_credentials(
                &auth_file,
                &skyphone::auth::AuthCredentials {
                    access_token: "token".to_owned(),
                    refresh_token: Some("refresh".to_owned()),
                    account_id: "acct-1".to_owned(),
                    expires_at: now_unix_secs() + 3600,
                    plan_type: Some(plan.to_owned()),
                    email: Some("user@example.com".to_owned()),
                },
            )
            .unwrap();
            let core = AppCore::with_config_path(auth_file.clone(), cfg.clone());
            assert!(core.snapshot().auth.is_paid, "{plan}");
            assert!(core.snapshot().auth.plan_notice.is_none(), "{plan}");
        }

        skyphone::auth::save_credentials(
            &auth_file,
            &skyphone::auth::AuthCredentials {
                access_token: "token".to_owned(),
                refresh_token: Some("refresh".to_owned()),
                account_id: "acct-1".to_owned(),
                expires_at: now_unix_secs() + 3600,
                plan_type: Some("free".to_owned()),
                email: Some("user@example.com".to_owned()),
            },
        )
        .unwrap();
        let core = AppCore::with_config_path(auth_file, cfg);
        assert!(!core.snapshot().auth.is_paid);
        assert!(core.snapshot().auth.plan_notice.is_some());
    }

    #[test]
    fn unique_device_triggers_autoconnect_once_and_respects_manual_suppression() {
        let mut core = signed_in_core();
        let dev = sample_device("usb-1", "PHY110");
        let target = core.apply_devices(vec![dev.clone()]);
        assert_eq!(target, Some(dev.clone()));

        core.begin_connect(&dev).unwrap();
        assert_eq!(core.snapshot().phase, AppPhase::Connecting);
        assert_eq!(core.apply_devices(vec![dev.clone()]), None);
        assert_eq!(core.snapshot().phase, AppPhase::Connecting);

        core.suppress_autoconnect_current();
        core.on_session_ended(None);
        assert_eq!(core.snapshot().phase, AppPhase::DeviceFound);
        assert_eq!(core.apply_devices(vec![dev.clone()]), None);

        assert_eq!(core.apply_devices(vec![]), None);
        assert_eq!(core.snapshot().phase, AppPhase::Idle);
        assert_eq!(
            core.apply_devices(vec![dev]),
            Some(sample_device("usb-1", "PHY110"))
        );
    }

    #[test]
    fn disconnected_iphone_preview_resumes_only_on_the_same_cable_device() {
        let mut core = test_core(PathBuf::from("/nonexistent/auth.json"));
        let android = sample_device("android", "Pixel");
        let phone = iphone("phone");
        core.apply_devices(vec![phone.clone(), android.clone()]);
        core.begin_connect(&phone).unwrap();
        core.enter_local_preview();

        // The poll sees the detach before the preview task exits.
        assert!(core.apply_devices(vec![android.clone()]).is_none());
        core.on_session_ended(Some(AppError::new("device_disconnected")));
        assert!(core.apply_devices(vec![android.clone()]).is_none());
        assert!(core.apply_devices(vec![iphone("other")]).is_none());
        assert!(core.apply_devices(vec![]).is_none());
        let resumed = core
            .apply_devices(vec![android.clone(), phone.clone()])
            .unwrap();
        assert_eq!(resumed.id, phone.id);
        assert_eq!(core.snapshot.selected_device.as_deref(), Some("phone"));
        core.begin_connect(&resumed).unwrap();
        core.enter_local_preview();
        assert!(core.apply_devices(vec![android, phone]).is_none());
    }

    #[test]
    fn capture_failure_before_poll_waits_for_confirmed_detach() {
        let mut core = signed_in_core();
        let phone = iphone("phone");
        let android = sample_device("android", "Pixel");
        core.apply_devices(vec![phone.clone(), android.clone()]);
        core.begin_connect(&phone).unwrap();
        core.on_session_phase(SessionPhase::Streaming);
        core.on_session_ended(Some(AppError::from_raw("USB capture exited")));
        for _ in 0..2 {
            assert!(core.apply_devices(vec![phone.clone()]).is_none());
            assert_eq!(core.snapshot.phase, AppPhase::Error);
        }
        assert!(core.apply_devices(vec![android.clone()]).is_none());
        let resumed = core.apply_devices(vec![android, phone]).unwrap();
        assert_eq!(resumed.id, "phone");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn locked_iphone_prompts_until_unlock_and_detects_detach_before_capture() {
        let mut core = signed_in_core();
        let phone = iphone("phone");
        core.apply_devices(vec![phone.clone()]);
        core.begin_connect(&phone).unwrap();
        core.set_waiting_for_unlock(true);
        let hint = core.bundle().t("stage.empty.preview.sub");
        let view = core.desktop_state().view;
        assert_eq!(view.stage.empty_sub, hint);
        assert_eq!(view.session.subtitle, hint);
        assert!(core.snapshot.disconnected_by_poll().is_none());
        core.set_waiting_for_unlock(false);
        assert_ne!(core.desktop_state().view.stage.empty_sub, hint);
        core.set_waiting_for_unlock(true);
        core.apply_devices(vec![]);
        assert!(core.snapshot.disconnected_by_poll().is_some());
        core.on_session_ended(Some(AppError::new("device_disconnected")));
        assert!(!core.snapshot.waiting_for_unlock);
        assert_eq!(core.apply_devices(vec![phone]).unwrap().id, "phone");
    }

    #[test]
    fn opening_quicktime_can_renumber_a_live_iphone_without_a_replug() {
        let mut core = signed_in_core();
        let phone = iphone("phone");
        core.apply_devices(vec![phone.clone()]);
        core.begin_connect(&phone).unwrap();
        core.apply_devices(vec![]);
        assert!(core.snapshot.disconnected_by_poll().is_none());
        core.confirm_video_connection();
        let mut current = phone;
        current.usb_id = Some(11);
        core.apply_devices(vec![current.clone()]);
        assert!(core.snapshot.disconnected_by_poll().is_none());
        core.confirm_video_connection();
        core.enter_local_preview();
        assert!(core
            .snapshot
            .active_device
            .as_ref()
            .unwrap()
            .is_attached(std::slice::from_ref(&current)));
        // A later error on this same cable must not start an endless retry.
        core.on_session_ended(Some(AppError::from_raw("USB capture exited")));
        assert!(core.apply_devices(vec![current.clone()]).is_none());
        current.usb_id = Some(12);
        assert_eq!(core.apply_devices(vec![current]).unwrap().usb_id, Some(12));
    }

    #[test]
    fn poll_still_detects_missing_android_and_simulator() {
        for dev in [
            sample_device("usb", "Pixel"),
            DeviceSummary {
                is_simulator: true,
                usb_id: None,
                ..iphone("sim")
            },
        ] {
            let mut core = signed_in_core();
            core.apply_devices(vec![dev.clone()]);
            core.begin_connect(&dev).unwrap();
            core.apply_devices(vec![]);
            assert_eq!(core.snapshot.disconnected_by_poll().unwrap().id, dev.id);
        }
    }

    #[test]
    fn fast_usb_replug_replaces_only_the_previous_connection() {
        let phone = iphone("phone");
        let replugged = DeviceSummary {
            usb_id: Some(11),
            ..phone.clone()
        };
        let devices = vec![sample_device("android", "Pixel"), replugged.clone()];
        assert!(!phone.is_attached(&devices));
        assert!(replugged.is_attached(&devices));
        for capture_exited in [true, false] {
            let mut core = signed_in_core();
            core.apply_devices(vec![phone.clone()]);
            core.begin_connect(&phone).unwrap();
            if capture_exited {
                core.on_session_ended(Some(AppError::from_raw("USB capture exited")));
                let target = core.apply_devices(devices.clone()).unwrap();
                assert_eq!(target.usb_id, Some(11));
            } else {
                assert!(core.apply_devices(devices.clone()).is_none());
                assert!(core.snapshot.disconnected_by_poll().is_none());
                core.on_session_ended(Some(AppError::from_raw("USB capture exited")));
                assert_eq!(
                    core.apply_devices(devices.clone()).unwrap().usb_id,
                    Some(11)
                );
            }
            core.begin_connect(&replugged).unwrap();
            assert!(core.apply_devices(devices.clone()).is_none());
        }
    }

    #[test]
    fn manual_stop_and_simulators_do_not_pin_iphone_reconnect() {
        for simulator in [false, true] {
            let mut core = signed_in_core();
            let phone = DeviceSummary {
                is_simulator: simulator,
                usb_id: (!simulator).then_some(10),
                ..iphone("phone")
            };
            core.apply_devices(vec![phone.clone()]);
            core.begin_connect(&phone).unwrap();
            if simulator {
                core.on_session_ended(Some(AppError::new("device_disconnected")));
            } else {
                core.suppress_autoconnect_current();
                // A failure racing manual stop must not arm a reconnect.
                core.on_session_ended(Some(AppError::from_raw("USB capture exited")));
                core.on_session_ended(None);
            }
            assert!(core.apply_devices(vec![phone.clone()]).is_none());
            assert!(core.apply_devices(vec![]).is_none());
            assert!(core
                .apply_devices(vec![phone, sample_device("usb", "Pixel")])
                .is_none());
        }
    }

    #[test]
    fn user_actions_cancel_pending_iphone_reconnect() {
        let phone = iphone("phone");
        let android = sample_device("android", "Pixel");
        let pending = || {
            let mut core = signed_in_core();
            core.apply_devices(vec![phone.clone(), android.clone()]);
            core.begin_connect(&phone).unwrap();
            core.apply_devices(vec![android.clone()]);
            core.on_session_ended(Some(AppError::new("device_disconnected")));
            core
        };
        let mut selected = pending();
        selected.select_device(Some(android.id.clone()));
        assert!(selected
            .apply_devices(vec![android.clone(), phone.clone()])
            .is_none());
        assert_eq!(selected.snapshot.selected_device, Some(android.id.clone()));

        let mut signed_out = pending();
        signed_out.signed_out();
        assert!(signed_out
            .apply_devices(vec![android.clone(), phone.clone()])
            .is_none());

        let mut disabled = pending();
        disabled
            .set_preferences(Preferences {
                auto_connect: false,
                ..Preferences::default()
            })
            .unwrap();
        assert!(disabled.apply_devices(vec![phone.clone()]).is_none());
        disabled.set_preferences(Preferences::default()).unwrap();
        assert!(disabled.apply_devices(vec![android, phone]).is_none());
    }

    #[test]
    fn failed_session_waits_for_manual_retry_and_preview_only_is_active() {
        let mut core = signed_in_core();
        let dev = sample_device("usb-1", "PHY110");
        core.apply_devices(vec![dev.clone()]);
        core.begin_connect(&dev).unwrap();
        core.on_session_ended(Some(AppError::from_raw("HTTP 403 forbidden")));
        for _ in 0..5 {
            assert_eq!(core.apply_devices(vec![dev.clone()]), None);
            assert_eq!(core.snapshot().phase, AppPhase::Error);
        }
        core.begin_connect(&dev).unwrap();
        core.preview_only(AppError::new("access_denied"));
        assert!(core.snapshot().phase.is_session_active());
        assert_eq!(core.apply_devices(vec![dev.clone()]), None);
        assert_eq!(core.snapshot().phase, AppPhase::PreviewOnly);
    }

    #[test]
    fn preview_survives_polling_and_stops_on_disconnect() {
        let mut core = signed_in_core();
        let dev = sample_device("usb-1", "Test");
        core.apply_devices(vec![dev.clone()]);
        core.begin_connect(&dev).unwrap();
        core.preview_only(AppError::new("access_denied"));
        assert_eq!(core.apply_devices(vec![dev.clone()]), None);
        assert_eq!(core.snapshot().phase, AppPhase::PreviewOnly);
        assert!(core.snapshot().phase.is_session_active());
        core.on_session_ended(None);
        assert_eq!(core.apply_devices(vec![dev]), None);
        assert!(core.snapshot().error.is_none());
    }

    #[test]
    fn multiple_devices_wait_for_selection() {
        let mut core = signed_in_core();
        let target = core.apply_devices(vec![
            sample_device("usb-1", "PHY110"),
            sample_device("emu-2", "Pixel 8"),
        ]);
        assert_eq!(target, None);
        assert_eq!(core.snapshot().phase, AppPhase::DeviceFound);
        assert_eq!(core.snapshot().status_line, "2 devices found");
    }

    #[test]
    fn session_lifecycle_transitions_streaming_controlling_and_disconnect() {
        let mut core = signed_in_core();
        let dev = sample_device("usb-1", "PHY110");
        core.apply_devices(vec![dev.clone()]);
        core.begin_connect(&dev).unwrap();

        let mut wake = core.local_ready();
        core.submit_instruction("one".into()).unwrap();
        wake.try_recv().unwrap();
        let _peer = core.take_cloud_request();
        core.on_session_phase(SessionPhase::Streaming);
        assert_eq!(core.snapshot().phase, AppPhase::Streaming);

        core.on_telemetry(&SessionTelemetry {
            phase: SessionPhase::Streaming,
            device_name: "PHY110".to_owned(),
            fps: 23.6,
            bitrate_kbps: 4000,
            rtt_ms: Some(42.2),
            width: 480,
            height: 1056,
            actions_executed: 0,
            frames_received: 120,
        });
        assert_eq!(
            core.snapshot().status_line,
            "Connected · PHY110 · 24 fps · 42 ms"
        );
        assert_eq!(core.snapshot().tray_title, "● PHY110");

        core.on_session_phase(SessionPhase::Controlling);
        core.on_action(&ActionLogEntry {
            command_id: "c1".to_owned(),
            command_type: "computer.click".to_owned(),
            status: "succeeded".to_owned(),
            timestamp_ms: 1.0,
        });
        assert_eq!(core.snapshot().phase, AppPhase::Controlling);
        assert_eq!(
            core.snapshot().last_action.as_deref(),
            Some("click · succeeded")
        );

        core.on_session_phase(SessionPhase::Streaming);
        assert_eq!(core.snapshot().phase, AppPhase::Streaming);

        core.on_session_ended(Some(AppError::from_raw("scrcpy exited")));
        assert_eq!(core.snapshot().phase, AppPhase::Error);
        assert!(core.snapshot().active_device.is_none());
        assert_eq!(
            core.snapshot().error.unwrap().detail.as_deref(),
            Some("scrcpy exited")
        );
    }

    #[test]
    fn signed_out_single_online_device_autoconnects_into_local_preview_only() {
        let mut core = test_core(PathBuf::from("/nonexistent/auth.json"));
        let dev = sample_device("emulator-5590", "Pixel 8");
        assert!(core.snapshot().can_scan_devices());
        assert!(!core.snapshot().can_preview());
        assert!(!core.snapshot().can_control_remote());

        let target = core.apply_devices(vec![dev.clone()]);
        assert_eq!(target, Some(dev.clone()));
        assert_eq!(core.snapshot().phase, AppPhase::SignedOut);
        assert!(core.snapshot().can_preview());
        assert!(!core.snapshot().can_control_remote());

        core.begin_connect(&dev).unwrap();
        assert_eq!(core.snapshot().phase, AppPhase::Connecting);
        core.enter_local_preview();
        assert_eq!(core.snapshot().phase, AppPhase::PreviewOnly);
        assert!(core.snapshot().error.is_none());
        assert!(!core.snapshot().can_preview());
        assert!(!core.snapshot().can_control_remote());
        assert_eq!(core.apply_devices(vec![dev.clone()]), None);

        core.suppress_autoconnect_current();
        core.on_session_ended(None);
        assert_eq!(core.snapshot().phase, AppPhase::SignedOut);
        assert_eq!(core.apply_devices(vec![dev]), None);
    }

    #[test]
    fn signed_out_multiple_devices_allow_selected_preview_without_remote_control() {
        let mut core = test_core(PathBuf::from("/nonexistent/auth.json"));
        let phone = sample_device("usb-1", "PHY110");
        let emu = sample_device("emulator-5590", "Pixel 8");
        assert_eq!(core.apply_devices(vec![phone, emu.clone()]), None);
        assert_eq!(core.snapshot().phase, AppPhase::SignedOut);
        assert!(core.snapshot().can_preview());
        assert!(!core.snapshot().can_control_remote());

        core.select_device(Some(emu.id.clone()));
        core.begin_connect(&emu).unwrap();
        core.enter_local_preview();
        let view = core.desktop_state().view;
        assert!(view.is_preview_only);
        assert!(!view.can_control_remote);
        assert!(view.auth_required);
    }

    #[test]
    fn signed_out_unauthorized_device_preserves_error_across_auth_refresh() {
        let mut core = test_core(PathBuf::from("/nonexistent/auth.json"));
        let mut unauth = sample_device("usb-unauth", "Pixel 9");
        unauth.status = "unauthorized".to_owned();
        assert_eq!(core.apply_devices(vec![unauth.clone()]), None);
        assert!(!core.snapshot().can_preview());

        let err = core.begin_connect(&unauth).unwrap_err();
        assert_eq!(err.code, "unauthorized");
        assert_eq!(core.snapshot().phase, AppPhase::Error);
        core.refresh_auth();
        assert_eq!(core.snapshot().phase, AppPhase::Error);
    }

    #[test]
    fn mic_source_preference_defaults_validates_ios_and_updates_labels() {
        let mut core = signed_in_core();
        assert_eq!(core.snapshot().preferences.mic, "computer");
        assert_eq!(core.effective_mic(), MicSource::Computer);

        let android = sample_device("usb-1", "PHY110");
        core.apply_devices(vec![android.clone()]);
        let mut prefs = core.snapshot().preferences.clone();
        prefs.mic = "phone".to_owned();
        prefs.language = Some("zh".to_owned());
        core.set_preferences(prefs.clone()).unwrap();
        assert_eq!(core.effective_mic(), MicSource::Phone);
        assert_eq!(core.snapshot().mic_source, "phone");
        assert_eq!(core.snapshot().mic_label, "手机麦克风");

        core.begin_connect(&android).unwrap();
        core.on_session_phase(SessionPhase::Streaming);
        core.set_voice(true);
        assert!(core.snapshot().status_line.ends_with("· 手机麦克风"));

        core.on_session_ended(None);
        assert_eq!(
            core.set_preferences(Preferences {
                mic: "bogus".into(),
                ..prefs.clone()
            })
            .unwrap_err()
            .code,
            "invalid_mic"
        );

        let ios = DeviceSummary {
            id: "ios-sim-1".to_owned(),
            usb_id: None,
            platform: "ios".to_owned(),
            name: "iPhone 16".to_owned(),
            detail: "iOS 18 · Simulator".to_owned(),
            os_version: Some("18".to_owned()),
            is_simulator: true,
            width: 393,
            height: 852,
            status: "online".to_owned(),
            connection: "simulator".to_owned(),
        };
        core.apply_devices(vec![android, ios.clone()]);
        core.select_device(Some(ios.id.clone()));
        assert_eq!(core.effective_mic(), MicSource::Computer);
        assert_eq!(core.snapshot().preferences.mic, "computer");
        let err = core
            .set_preferences(Preferences {
                mic: "phone".to_owned(),
                ..prefs
            })
            .unwrap_err();
        assert_eq!(err.code, "ios_phone_mic");
        assert!(err.localize(core.bundle()).contains("iOS"));
        assert_eq!(core.snapshot().preferences.mic, "computer");
    }

    #[test]
    fn switching_locale_relabels_devices_logs_and_tray_without_restart() {
        let mut core = signed_in_core();
        let dev = sample_device("usb-1", "PHY110");
        core.apply_devices(vec![dev.clone()]);
        core.begin_connect(&dev).unwrap();
        core.on_session_phase(SessionPhase::Streaming);
        assert_eq!(
            core.snapshot().status_line,
            "Connected · PHY110 · 0 fps · live"
        );

        let mut prefs = core.snapshot().preferences.clone();
        prefs.language = Some("de".to_owned());
        core.set_preferences(prefs).unwrap();
        let state = core.desktop_state();
        assert_eq!(state.i18n.locale, "de");
        assert!(core
            .snapshot()
            .status_line
            .starts_with("Verbunden · PHY110"));
        assert!(core
            .snapshot()
            .activity_log
            .iter()
            .any(|l| l.contains("Live-Stream verbunden")));
    }

    #[test]
    fn reconnecting_preserves_active_device_and_records_actions() {
        let mut core = signed_in_core();
        let dev = sample_device("usb-1", "PHY110");
        core.apply_devices(vec![dev.clone()]);
        core.begin_connect(&dev).unwrap();
        core.on_session_phase(SessionPhase::Streaming);
        core.set_instruction(Some("Open WeChat".to_owned()));
        for i in 0..(MAX_ACTION_EVENTS + 5) {
            core.on_action(&ActionLogEntry {
                command_id: format!("cmd-{i}"),
                command_type: "computer.tap_text".to_owned(),
                status: "succeeded".to_owned(),
                timestamp_ms: i as f64,
            });
        }
        let snap = core.snapshot();
        assert_eq!(snap.actions.len(), MAX_ACTION_EVENTS);
        assert_eq!(snap.actions.last().unwrap().kind, "tap_text");
        assert_eq!(snap.current_instruction.as_deref(), Some("Open WeChat"));

        core.on_session_phase(SessionPhase::Reconnecting);
        assert_eq!(core.snapshot().phase, AppPhase::Reconnecting);
        assert!(core.snapshot().active_device.is_some());
        assert!(core
            .snapshot()
            .status_line
            .starts_with("Reconnecting · PHY110"));

        core.on_session_ended(Some(AppError::from_raw("handshake failed: HTTP 403")));
        assert_eq!(core.snapshot().error_kind.as_deref(), Some("access_denied"));
        assert!(core.snapshot().current_instruction.is_none());
    }

    #[test]
    fn unauthorized_device_never_autoconnects_and_gives_actionable_error() {
        let mut core = signed_in_core();
        let mut unauth = sample_device("usb-unauth", "Pixel 9");
        unauth.status = "unauthorized".to_owned();
        assert_eq!(core.apply_devices(vec![unauth.clone()]), None);
        assert_eq!(core.snapshot().phase, AppPhase::DeviceFound);

        let err = core.begin_connect(&unauth).unwrap_err();
        assert_eq!(err.code, "unauthorized");
        assert_eq!(core.snapshot().error_kind.as_deref(), Some("unauthorized"));
    }

    #[test]
    fn onboarding_completion_persists_and_preserves_other_preferences() {
        let dir = tempfile::tempdir().unwrap();
        let auth_file = dir.path().join("auth.json");
        let cfg = dir.path().join("config.json");
        let mut core = AppCore::with_config_path(auth_file.clone(), cfg.clone());
        assert!(!core.desktop_state().view.settings.onboarding_completed);

        let mut prefs = core.snapshot().preferences;
        prefs.theme = "dark".to_owned();
        prefs.language = Some("ja".to_owned());
        core.set_preferences(prefs).unwrap();

        core.set_onboarding_completed(true).unwrap();
        let state = core.desktop_state();
        assert!(state.snapshot.preferences.onboarding_completed);
        assert!(state.view.settings.onboarding_completed);
        assert_eq!(state.snapshot.preferences.theme, "dark");
        assert_eq!(state.i18n.locale, "ja");

        let mut core = AppCore::with_config_path(auth_file, cfg);
        assert!(core.snapshot().preferences.onboarding_completed);
        assert_eq!(core.snapshot().preferences.theme, "dark");

        core.set_onboarding_completed(false).unwrap();
        assert!(!core.desktop_state().view.settings.onboarding_completed);
    }
}
