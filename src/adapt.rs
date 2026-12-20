use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wakefulness {
    Awake,
    Dozing,
    Asleep,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenState {
    pub wakefulness: Wakefulness,
    pub display_on: bool,
    pub locked: bool,
}

impl ScreenState {
    pub fn is_awake(&self) -> bool {
        self.display_on && self.wakefulness == Wakefulness::Awake
    }
}

pub fn parse_power_dump(output: &str) -> (Wakefulness, bool) {
    let mut wakefulness = Wakefulness::Unknown;
    let mut display_on = true;
    for line in output.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("mWakefulness=") {
            wakefulness = match v.trim() {
                "Awake" => Wakefulness::Awake,
                "Dozing" => Wakefulness::Dozing,
                "Asleep" => Wakefulness::Asleep,
                _ => Wakefulness::Unknown,
            };
        } else if let Some(v) = line.strip_prefix("Display Power: state=") {
            display_on = matches!(v.trim(), "ON" | "DOZE" | "VR");
        }
    }
    (wakefulness, display_on)
}

pub fn parse_lock_dump(output: &str) -> bool {
    for line in output.lines() {
        let line = line.trim();
        if line == "mDreamingLockscreen=true"
            || line == "isKeyguardShowing=true"
            || line == "mShowingLockscreen=true"
        {
            return true;
        }
    }
    false
}

pub fn rom_input_hint(brand: &str) -> String {
    let b = brand.trim().to_ascii_lowercase();
    let specific = match b.as_str() {
        "xiaomi" | "redmi" | "poco" => Some(
            "Xiaomi/Redmi/POCO: enable \"USB debugging (Security settings)\" (USB 调试（安全设置）) in Developer Options.",
        ),
        "oppo" | "oneplus" | "realme" => Some(
            "OPPO/OnePlus/realme: in Developer Options enable USB simulated taps and \"Disable permission monitoring\" (USB 模拟点击 / 禁止权限监控).",
        ),
        "vivo" | "iqoo" => Some(
            "vivo/iQOO: enable \"USB simulated clicks\" (USB 模拟点击) in Developer Options.",
        ),
        _ => None,
    };
    match specific {
        Some(s) => format!(
            "If touches/keys are not reaching the phone, check {s} Also check logcat for INJECT_EVENTS permission denials."
        ),
        None => "If touches/keys are not reaching the phone, check Developer Options for USB input simulation permissions (e.g. \"USB debugging (Security settings)\") and logcat for INJECT_EVENTS denials.".to_owned(),
    }
}

pub fn is_injection_failure_log(line: &str) -> bool {
    let l = line.to_ascii_lowercase();
    (l.contains("inject_events") && l.contains("permission"))
        || l.contains("securityexception")
        || l.contains("could not inject")
        || l.contains("failed to inject")
        || l.contains("permissionmonitor")
}

/// Flags when actions are dispatched while video is healthy but the screen never changes afterwards.
#[derive(Debug, Default)]
pub struct InputWatchdog {
    pending: Option<(Instant, u64)>,
    warned: bool,
}

impl InputWatchdog {
    pub fn record_action(&mut self, video_seq: u64) {
        if !self.warned {
            self.pending = Some((Instant::now(), video_seq));
        }
    }

    pub fn poll(
        &mut self,
        current_video_seq: u64,
        screen_awake: bool,
        brand: &str,
    ) -> Option<String> {
        let (since, seq_at_action) = self.pending?;
        if current_video_seq != seq_at_action {
            self.pending = None;
            return None;
        }
        if !self.warned && screen_awake && since.elapsed() >= Duration::from_millis(1800) {
            self.warned = true;
            self.pending = None;
            return Some(format!(
                "No screen change observed 1.8s after injecting input on {}. {}",
                if brand.trim().is_empty() {
                    "device"
                } else {
                    brand.trim()
                },
                rom_input_hint(brand)
            ));
        }
        None
    }
}

/// Bitstream-level blank / FLAG_SECURE detector for H.264 passthrough (no decoder needed).
#[derive(Debug)]
pub struct BlankStreamDetector {
    window: Vec<usize>,
    total_bytes: usize,
    first_frame: Option<Instant>,
    warned: bool,
}

impl Default for BlankStreamDetector {
    fn default() -> Self {
        Self {
            window: Vec::with_capacity(24),
            total_bytes: 0,
            first_frame: None,
            warned: false,
        }
    }
}

impl BlankStreamDetector {
    pub const WINDOW_LEN: usize = 24;
    pub const MAX_AVG_BYTES: usize = 260;
    pub const MAX_FRAME_BYTES: usize = 600;

    pub fn reset(&mut self) {
        self.window.clear();
        self.total_bytes = 0;
        self.first_frame = None;
    }

    /// Returns a human-readable warning once when frames flow steadily but stay near-zero residual.
    pub fn observe(&mut self, frame_bytes: usize, keyframe: bool) -> Option<String> {
        if self.warned {
            return None;
        }
        if keyframe && self.first_frame.is_none() {
            self.first_frame = Some(Instant::now());
            if frame_bytes < 600 {
                self.window.clear();
                self.total_bytes = 0;
            }
        }
        self.window.push(frame_bytes);
        self.total_bytes += frame_bytes;
        if self.window.len() < Self::WINDOW_LEN {
            return None;
        }
        let elapsed = self.first_frame?.elapsed();
        if elapsed < Duration::from_millis(1500) {
            return None;
        }
        let avg = self.total_bytes / self.window.len();
        let max = self.window.iter().copied().max().unwrap_or(0);
        if avg < Self::MAX_AVG_BYTES && max < Self::MAX_FRAME_BYTES {
            self.warned = true;
            return Some(format!(
                "Video stream appears blank/solid ({avg} bytes/frame over {} frames). If this is a banking, payment, or password screen, Android FLAG_SECURE blocks screen capture by design (not bypassed).",
                self.window.len()
            ));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rom_hints_cover_major_chinese_oems() {
        assert!(rom_input_hint("Xiaomi").contains("Security settings"));
        assert!(rom_input_hint("Redmi").contains("USB 调试（安全设置）"));
        assert!(rom_input_hint("POCO").contains("Security settings"));
        assert!(rom_input_hint("OPPO").contains("禁止权限监控"));
        assert!(rom_input_hint("OnePlus").contains("USB 模拟点击"));
        assert!(rom_input_hint("realme").contains("Disable permission monitoring"));
        assert!(rom_input_hint("vivo").contains("USB 模拟点击"));
        assert!(rom_input_hint("iQOO").contains("USB simulated clicks"));
        assert!(rom_input_hint("Google").contains("INJECT_EVENTS"));

        assert!(is_injection_failure_log(
            "java.lang.SecurityException: Injecting to another application requires INJECT_EVENTS permission"
        ));
        assert!(is_injection_failure_log(
            "[server] ERROR: Could not inject input event"
        ));
        assert!(!is_injection_failure_log(
            "[server] INFO: Device: OPPO PHY110"
        ));
    }

    #[test]
    fn parses_power_and_lock_state() {
        let (w, on) = parse_power_dump("  mWakefulness=Dozing\nDisplay Power: state=OFF\n");
        assert_eq!(w, Wakefulness::Dozing);
        assert!(!on);
        let (w2, on2) = parse_power_dump("mWakefulness=Awake\nDisplay Power: state=ON\n");
        assert_eq!(w2, Wakefulness::Awake);
        assert!(on2);
        assert!(parse_lock_dump(
            "mShowingDream=false\nisKeyguardShowing=true\n"
        ));
        assert!(parse_lock_dump("mDreamingLockscreen=true\n"));
        assert!(!parse_lock_dump(
            "isKeyguardShowing=false\nmDreamingLockscreen=false\n"
        ));
    }

    #[test]
    fn blank_detector_flags_tiny_solid_stream_not_normal_video() {
        let mut normal = BlankStreamDetector {
            first_frame: Some(Instant::now() - Duration::from_secs(3)),
            ..Default::default()
        };
        for _ in 0..30 {
            assert!(normal.observe(18_000, false).is_none());
        }

        let mut blank = BlankStreamDetector {
            first_frame: Some(Instant::now() - Duration::from_secs(3)),
            ..Default::default()
        };
        let mut got = None;
        for i in 0..30 {
            if let Some(w) = blank.observe(90 + (i % 20), false) {
                got = Some(w);
                break;
            }
        }
        let msg = got.expect("expected blank warning");
        assert!(msg.contains("FLAG_SECURE"));
        assert!(blank.observe(80, false).is_none());
    }

    #[test]
    fn input_watchdog_warns_once_when_screen_never_changes() {
        let mut wd = InputWatchdog::default();
        wd.record_action(10);
        wd.pending = Some((Instant::now() - Duration::from_secs(2), 10));
        assert!(wd.poll(11, true, "OPPO").is_none());
        wd.record_action(11);
        wd.pending = Some((Instant::now() - Duration::from_secs(2), 11));
        let hint = wd.poll(11, true, "OPPO").expect("watchdog warning");
        assert!(hint.contains("禁止权限监控"));
        wd.record_action(11);
        assert!(wd.poll(11, true, "OPPO").is_none());
    }
}
