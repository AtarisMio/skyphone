use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use skyphone::auth::{
    display_plan, existing_codex_auth_file, format_expiry, inspect_status, is_paid_plan,
    now_unix_secs, plan_notice, AuthStatus,
};
use skyphone::cli::MicSource;
use skyphone::skydive::{ActionLogEntry, SessionPhase, SessionTelemetry};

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
}

impl DeviceSummary {
    pub fn is_online(&self) -> bool {
        self.status.is_empty() || self.status == "online"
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

fn default_mic_preference() -> String {
    "computer".to_owned()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preferences {
    pub speed: String,
    pub reasoning: String,
    pub auto_connect: bool,
    #[serde(default = "default_mic_preference")]
    pub mic: String,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            speed: "default".to_owned(),
            reasoning: "low".to_owned(),
            auto_connect: true,
            mic: default_mic_preference(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppSnapshot {
    pub phase: AppPhase,
    pub auth: AuthSnapshot,
    pub devices: Vec<DeviceSummary>,
    pub selected_device: Option<String>,
    pub active_device: Option<DeviceSummary>,
    pub telemetry: TelemetrySnapshot,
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
    pub error: Option<String>,
    #[serde(default)]
    pub error_kind: Option<String>,
    #[serde(default)]
    pub refreshing: bool,
    pub status_line: String,
    pub tray_title: String,
}

pub struct AppCore {
    auth_file: PathBuf,
    snapshot: AppSnapshot,
    suppressed_autoconnect: Option<String>,
}

impl AppCore {
    pub fn new(auth_file: PathBuf) -> Self {
        let mut core = Self {
            auth_file,
            snapshot: AppSnapshot::default(),
            suppressed_autoconnect: None,
        };
        core.refresh_auth();
        core.sync_labels();
        core
    }

    pub fn snapshot(&self) -> AppSnapshot {
        self.snapshot.clone()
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
            self.snapshot.preferences.mic = default_mic_preference();
        }
    }

    pub fn refresh_auth(&mut self) {
        let status = inspect_status(&self.auth_file, now_unix_secs());
        let codex_available = existing_codex_auth_file().is_some();
        self.snapshot.auth = match status {
            AuthStatus::SignedIn {
                creds,
                expired,
                can_refresh,
            } if !expired || can_refresh => AuthSnapshot {
                signed_in: true,
                email: creds.email.clone(),
                account_id: Some(creds.account_id.clone()),
                plan: Some(display_plan(creds.plan_type.as_deref()).to_owned()),
                is_paid: is_paid_plan(creds.plan_type.as_deref()),
                plan_notice: plan_notice(creds.plan_type.as_deref()).map(str::to_owned),
                expires_at: Some(format_expiry(creds.expires_at, now_unix_secs())),
                codex_available,
                oauth_waiting: self.snapshot.auth.oauth_waiting,
            },
            _ => AuthSnapshot {
                codex_available,
                oauth_waiting: self.snapshot.auth.oauth_waiting,
                ..AuthSnapshot::default()
            },
        };
        if !self.snapshot.auth.signed_in && !self.snapshot.phase.is_session_active() {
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
        self.snapshot.active_device = None;
        self.snapshot.telemetry = TelemetrySnapshot::default();
        self.snapshot.phase = AppPhase::SignedOut;
        self.snapshot.error = None;
        self.snapshot.error_kind = None;
        self.snapshot.current_instruction = None;
        self.snapshot.actions.clear();
        self.snapshot.activity_log.clear();
        self.refresh_auth();
    }

    pub fn set_refreshing(&mut self, refreshing: bool) {
        self.snapshot.refreshing = refreshing;
    }

    pub fn set_instruction(&mut self, text: Option<String>) {
        if let Some(t) = &text {
            self.push_log(format!("instruction · {t}"));
        }
        self.snapshot.current_instruction = text;
    }

    pub fn push_log(&mut self, line: String) {
        if self.snapshot.activity_log.len() >= MAX_ACTIVITY_LOGS {
            let drop = self.snapshot.activity_log.len() - MAX_ACTIVITY_LOGS + 1;
            self.snapshot.activity_log.drain(..drop);
        }
        self.snapshot.activity_log.push(line);
    }

    /// Applies a fresh device poll. Returns a device to auto-connect when signed in and exactly
    /// one eligible device is online.
    pub fn apply_devices(&mut self, devices: Vec<DeviceSummary>) -> Option<DeviceSummary> {
        if let Some(id) = &self.suppressed_autoconnect {
            if !devices.iter().any(|d| &d.id == id) {
                self.suppressed_autoconnect = None;
            }
        }
        self.snapshot.devices = devices;
        let first_online = self
            .snapshot
            .devices
            .iter()
            .find(|d| d.is_online())
            .or_else(|| self.snapshot.devices.first())
            .map(|d| d.id.clone());
        if let Some(sel) = &self.snapshot.selected_device {
            if !self.snapshot.devices.iter().any(|d| &d.id == sel) {
                self.snapshot.selected_device = first_online;
            }
        } else {
            self.snapshot.selected_device = first_online;
        }

        let mut auto_target = None;
        if !self.snapshot.phase.is_session_active() {
            if !self.snapshot.auth.signed_in {
                self.snapshot.phase = AppPhase::SignedOut;
            } else if self.snapshot.devices.is_empty() {
                self.snapshot.phase = AppPhase::Idle;
                self.snapshot.error = None;
                self.snapshot.error_kind = None;
            } else if self.snapshot.phase != AppPhase::Error
                || self.suppressed_autoconnect.is_none()
            {
                self.snapshot.error = None;
                self.snapshot.error_kind = None;
                self.snapshot.phase = AppPhase::DeviceFound;
                let mut online = self.snapshot.devices.iter().filter(|d| d.is_online());
                let only = online.next();
                if self.snapshot.preferences.auto_connect && online.next().is_none() {
                    if let Some(only) = only {
                        if self.suppressed_autoconnect.as_deref() != Some(only.id.as_str()) {
                            auto_target = Some(only.clone());
                        }
                    }
                }
            }
        }
        self.normalize_mic_for_target();
        self.sync_labels();
        auto_target
    }

    pub fn begin_connect(&mut self, device: &DeviceSummary) -> Result<(), String> {
        if !self.snapshot.auth.signed_in {
            self.snapshot.phase = AppPhase::SignedOut;
            self.sync_labels();
            return Err("Sign in with ChatGPT first.".to_owned());
        }
        if !device.is_online() {
            let (kind, msg) = if device.status == "unauthorized" {
                (
                    "unauthorized",
                    "Allow USB debugging on your phone, then try again.",
                )
            } else {
                (
                    "device_disconnected",
                    "This device is offline. Reconnect it and refresh.",
                )
            };
            self.snapshot.error_kind = Some(kind.to_owned());
            self.snapshot.error = Some(msg.to_owned());
            self.snapshot.phase = AppPhase::Error;
            self.sync_labels();
            return Err(msg.to_owned());
        }
        self.suppressed_autoconnect = None;
        self.snapshot.selected_device = Some(device.id.clone());
        self.snapshot.active_device = Some(device.clone());
        self.normalize_mic_for_target();
        self.snapshot.telemetry = TelemetrySnapshot::default();
        self.snapshot.last_action = None;
        self.snapshot.actions.clear();
        self.snapshot.activity_log.clear();
        self.snapshot.current_instruction = None;
        self.snapshot.error = None;
        self.snapshot.error_kind = None;
        self.snapshot.phase = AppPhase::Connecting;
        self.push_log(format!(
            "Connecting to {} ({})…",
            device.name, device.detail
        ));
        self.sync_labels();
        Ok(())
    }

    pub fn preview_only(&mut self, reason: String) {
        if self.snapshot.active_device.is_some() {
            self.snapshot.error_kind = Some(classify_error_kind(&reason).to_owned());
            self.snapshot.phase = AppPhase::PreviewOnly;
            self.snapshot.voice_enabled = false;
            self.push_log(format!("Local preview only · {reason}"));
            self.snapshot.error = Some(reason);
            self.sync_labels();
        }
    }

    pub fn on_session_phase(&mut self, phase: SessionPhase) {
        if self.snapshot.active_device.is_none() {
            return;
        }
        let prev = self.snapshot.phase;
        self.snapshot.error = None;
        self.snapshot.error_kind = None;
        self.snapshot.phase = match phase {
            SessionPhase::Connecting => AppPhase::Connecting,
            SessionPhase::Reconnecting => {
                if prev != AppPhase::Reconnecting {
                    self.push_log("Stream interrupted · reconnecting…".to_owned());
                }
                AppPhase::Reconnecting
            }
            SessionPhase::Streaming => {
                if prev == AppPhase::Connecting
                    || prev == AppPhase::Reconnecting
                    || prev == AppPhase::PreviewOnly
                {
                    self.push_log(if prev == AppPhase::Reconnecting {
                        "Stream restored".to_owned()
                    } else {
                        "Live stream connected".to_owned()
                    });
                }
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
            rtt_ms: t.rtt_ms,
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

    pub fn on_session_ended(&mut self, error: Option<String>) {
        // A completed session must not be restarted on every device poll.
        if self.snapshot.active_device.is_some() {
            self.suppress_autoconnect_current();
        }
        self.snapshot.active_device = None;
        self.snapshot.voice_enabled = false;
        self.snapshot.telemetry = TelemetrySnapshot::default();
        self.snapshot.current_instruction = None;
        match error {
            Some(msg) if !msg.trim().is_empty() => {
                self.snapshot.error_kind = Some(classify_error_kind(&msg).to_owned());
                self.snapshot.error = Some(msg);
                self.snapshot.phase = AppPhase::Error;
            }
            _ => {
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
            self.suppressed_autoconnect = Some(dev.id.clone());
        } else if self.snapshot.devices.len() == 1 {
            self.suppressed_autoconnect = Some(self.snapshot.devices[0].id.clone());
        }
    }

    pub fn set_voice(&mut self, enabled: bool) {
        self.snapshot.voice_enabled = enabled;
        self.sync_labels();
    }

    pub fn select_device(&mut self, id: Option<String>) {
        if let Some(want) = id {
            if self.snapshot.devices.iter().any(|d| d.id == want) {
                self.snapshot.selected_device = Some(want);
            }
        }
        self.normalize_mic_for_target();
        self.sync_labels();
    }

    pub fn set_preferences(&mut self, mut prefs: Preferences) -> Result<(), String> {
        let mic = MicSource::parse_opt(&prefs.mic).ok_or_else(|| {
            format!(
                "invalid mic '{}' (expected 'computer' or 'phone')",
                prefs.mic
            )
        })?;
        if mic == MicSource::Phone
            && self
                .target_device()
                .is_some_and(|d| d.platform.eq_ignore_ascii_case("ios"))
        {
            return Err(skyphone::cli::IOS_PHONE_MIC_ERROR.to_owned());
        }
        prefs.mic = mic.as_str().to_owned();
        self.snapshot.preferences = prefs;
        self.sync_labels();
        Ok(())
    }

    pub fn sync_labels(&mut self) {
        let mic = self.effective_mic();
        let mic_label = mic_source_label(mic);
        let s = &self.snapshot;
        let (mut status_line, tray_title) = compute_labels(
            s.phase,
            s.active_device.as_ref(),
            &s.devices,
            &s.telemetry,
            s.error.as_deref(),
        );
        if s.voice_enabled && s.phase.is_session_active() {
            status_line.push_str(" · ");
            status_line.push_str(mic_label);
        }
        self.snapshot.mic_source = mic.as_str().to_owned();
        self.snapshot.mic_label = mic_label.to_owned();
        self.snapshot.status_line = status_line;
        self.snapshot.tray_title = tray_title;
    }
}

pub fn mic_source_label(mic: MicSource) -> &'static str {
    match mic {
        MicSource::Computer => "电脑麦克风",
        MicSource::Phone => "手机麦克风",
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

pub fn compute_labels(
    phase: AppPhase,
    active: Option<&DeviceSummary>,
    devices: &[DeviceSummary],
    telemetry: &TelemetrySnapshot,
    error: Option<&str>,
) -> (String, String) {
    let dev_name = active
        .map(|d| short_device_name(&d.name))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Phone".to_owned());
    match phase {
        AppPhase::SignedOut => ("Sign in to ChatGPT".to_owned(), String::new()),
        AppPhase::Idle => ("Not connected".to_owned(), String::new()),
        AppPhase::DeviceFound => {
            if devices.len() == 1 {
                (
                    format!("Ready · {}", short_device_name(&devices[0].name)),
                    String::new(),
                )
            } else {
                (format!("{} devices found", devices.len()), String::new())
            }
        }
        AppPhase::Connecting => {
            let name = active
                .map(|d| short_device_name(&d.name))
                .unwrap_or_else(|| "device".to_owned());
            (format!("Connecting · {name}…"), format!("… {name}"))
        }
        AppPhase::Reconnecting => (
            format!("Reconnecting · {dev_name}…"),
            format!("… {dev_name}"),
        ),
        AppPhase::PreviewOnly => (
            format!("Local preview · {dev_name}"),
            format!("Preview · {dev_name}"),
        ),
        AppPhase::Streaming => {
            let fps = telemetry.fps.round().max(0.0) as u32;
            let rate = if let Some(rtt) = telemetry.rtt_ms.filter(|v| *v > 0.0) {
                format!("{} ms", rtt.round() as u32)
            } else if telemetry.bitrate_kbps > 0 {
                format!("{:.1} Mbps", telemetry.bitrate_kbps as f64 / 1000.0)
            } else {
                "live".to_owned()
            };
            (
                format!("Connected · {dev_name} · {fps} fps · {rate}"),
                format!("● {dev_name}"),
            )
        }
        AppPhase::Controlling => {
            let fps = telemetry.fps.round().max(0.0) as u32;
            (
                format!("Controlling · {dev_name} · {fps} fps"),
                format!("● {dev_name}"),
            )
        }
        AppPhase::Error => {
            let detail = error.unwrap_or("Connection failed");
            (format!("Issue · {detail}"), String::new())
        }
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

pub fn classify_error_kind(raw: &str) -> &'static str {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("paid chatgpt subscription")
        || lower.contains("plan_required")
        || lower.contains("quota")
    {
        "plan_required"
    } else if lower.contains("403") || lower.contains("forbidden") {
        "access_denied"
    } else if lower.contains("401")
        || lower.contains("session expired")
        || lower.contains("sign in again")
        || lower.contains("not signed in")
        || (lower.contains("credentials") && lower.contains("expired"))
    {
        "auth_expired"
    } else if lower.contains("unauthorized") {
        "unauthorized"
    } else if lower.contains("adb not found") || lower.contains("platform-tools") {
        "adb_missing"
    } else if lower.contains("webdriveragent") || lower.contains("wda") || lower.contains("8100") {
        "wda_unreachable"
    } else if lower.contains("disconnected")
        || lower.contains("offline")
        || lower.contains("went offline")
        || lower.contains("no longer online")
    {
        "device_disconnected"
    } else if lower.contains("already in use") || lower.contains("port ") {
        "port_in_use"
    } else {
        "generic"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_device(id: &str, name: &str) -> DeviceSummary {
        DeviceSummary {
            id: id.to_owned(),
            platform: "android".to_owned(),
            name: name.to_owned(),
            detail: "Android 15 · USB".to_owned(),
            is_simulator: false,
            width: 480,
            height: 1056,
            status: "online".to_owned(),
            connection: "usb".to_owned(),
        }
    }

    fn signed_in_core() -> AppCore {
        let mut core = AppCore::new(PathBuf::from("/nonexistent/auth.json"));
        core.snapshot.auth.signed_in = true;
        core.snapshot.auth.plan = Some("promax".to_owned());
        core.snapshot.auth.is_paid = true;
        core.snapshot.phase = AppPhase::Idle;
        core
    }

    #[test]
    fn signed_out_is_initial_state_without_credentials() {
        let core = AppCore::new(PathBuf::from("/nonexistent/auth.json"));
        assert_eq!(core.snapshot().phase, AppPhase::SignedOut);
        assert!(!core.snapshot().auth.signed_in);
        assert_eq!(core.snapshot().status_line, "Sign in to ChatGPT");
    }

    #[test]
    fn plus_plan_is_paid_without_warning_while_free_warns() {
        let dir = tempfile::tempdir().unwrap();
        let auth_file = dir.path().join("auth.json");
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
            let core = AppCore::new(auth_file.clone());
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
        let core = AppCore::new(auth_file);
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

        // Unplugging and replugging clears suppression.
        assert_eq!(core.apply_devices(vec![]), None);
        assert_eq!(core.snapshot().phase, AppPhase::Idle);
        assert_eq!(
            core.apply_devices(vec![dev]),
            Some(sample_device("usb-1", "PHY110"))
        );
    }

    #[test]
    fn failed_session_waits_for_retry_or_replug() {
        let mut core = signed_in_core();
        let dev = sample_device("usb-1", "PHY110");
        core.apply_devices(vec![dev.clone()]);
        core.begin_connect(&dev).unwrap();
        core.on_session_ended(Some("connection lost".into()));
        for _ in 0..10 {
            assert_eq!(core.apply_devices(vec![dev.clone()]), None);
            assert_eq!(core.snapshot().phase, AppPhase::Error);
        }
        core.begin_connect(&dev).unwrap();
        assert!(core.snapshot().error.is_none());
        core.on_session_ended(None);
        assert_eq!(core.apply_devices(vec![dev.clone()]), None);
        core.apply_devices(vec![]);
        assert_eq!(core.apply_devices(vec![dev.clone()]), Some(dev));
    }

    #[test]
    fn preview_survives_polling_and_stops_on_disconnect() {
        let mut core = signed_in_core();
        let dev = sample_device("usb-1", "Test");
        core.apply_devices(vec![dev.clone()]);
        core.begin_connect(&dev).unwrap();
        core.preview_only("HTTP 403".into());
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

        core.on_session_ended(Some("scrcpy exited".to_owned()));
        assert_eq!(core.snapshot().phase, AppPhase::Error);
        assert!(core.snapshot().active_device.is_none());
        assert_eq!(core.snapshot().error.as_deref(), Some("scrcpy exited"));
    }

    #[test]
    fn connect_requires_sign_in() {
        let mut core = AppCore::new(PathBuf::from("/nonexistent/auth.json"));
        let dev = sample_device("usb-1", "PHY110");
        assert!(core.begin_connect(&dev).is_err());
        assert_eq!(core.snapshot().phase, AppPhase::SignedOut);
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
        core.set_preferences(prefs.clone()).unwrap();
        assert_eq!(core.effective_mic(), MicSource::Phone);
        assert_eq!(core.snapshot().mic_source, "phone");
        assert_eq!(core.snapshot().mic_label, "手机麦克风");

        core.begin_connect(&android).unwrap();
        core.on_session_phase(SessionPhase::Streaming);
        core.set_voice(true);
        assert!(core.snapshot().status_line.ends_with("· 手机麦克风"));

        core.on_session_ended(None);
        assert!(core
            .set_preferences(Preferences {
                mic: "bogus".into(),
                ..prefs.clone()
            })
            .is_err());

        let ios = DeviceSummary {
            id: "ios-sim-1".to_owned(),
            platform: "ios".to_owned(),
            name: "iPhone 16".to_owned(),
            detail: "iOS 18 · Simulator".to_owned(),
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
        assert!(err.contains("iOS 暂不支持采集手机麦克风"));
        assert_eq!(core.snapshot().preferences.mic, "computer");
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

        core.on_session_ended(Some("handshake failed: HTTP 403".to_owned()));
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
        assert!(err.contains("USB debugging"));
        assert_eq!(core.snapshot().error_kind.as_deref(), Some("unauthorized"));
    }
}
