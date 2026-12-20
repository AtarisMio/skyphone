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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RomFamily {
    MiuiOrHyperOs,
    ColorOs,
    OriginOsOrFuntouch,
    EmuiOrHarmony,
    OneUi,
    Generic,
}

pub fn detect_rom_family(props: &[(String, String)]) -> RomFamily {
    let get = |key: &str| {
        props
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.trim().to_ascii_lowercase())
            .unwrap_or_default()
    };
    let brand = get("ro.product.brand");
    let display = get("ro.build.display.id");
    if !get("ro.miui.ui.version.name").is_empty()
        || !get("ro.mi.os.version.name").is_empty()
        || display.contains("miui")
        || display.contains("hyperos")
        || matches!(brand.as_str(), "xiaomi" | "redmi" | "poco")
    {
        return RomFamily::MiuiOrHyperOs;
    }
    if !get("ro.build.version.oplusrom").is_empty()
        || !get("ro.oplus.version").is_empty()
        || display.contains("coloros")
        || display.contains("oxygenos")
        || matches!(brand.as_str(), "oppo" | "oneplus" | "realme")
    {
        return RomFamily::ColorOs;
    }
    if !get("ro.vivo.os.version").is_empty()
        || !get("ro.vivo.os.build.display.id").is_empty()
        || display.contains("originos")
        || display.contains("funtouch")
        || matches!(brand.as_str(), "vivo" | "iqoo")
    {
        return RomFamily::OriginOsOrFuntouch;
    }
    if !get("ro.build.version.emui").is_empty() || matches!(brand.as_str(), "huawei" | "honor") {
        return RomFamily::EmuiOrHarmony;
    }
    if brand == "samsung" {
        return RomFamily::OneUi;
    }
    RomFamily::Generic
}

pub fn rom_input_hint_for(family: RomFamily) -> String {
    let specific = match family {
        RomFamily::MiuiOrHyperOs => Some(
            "Xiaomi/Redmi/POCO (MIUI/HyperOS): enable \"USB debugging (Security settings)\" (USB 调试（安全设置）) in Developer Options.",
        ),
        RomFamily::ColorOs => Some(
            "OPPO/OnePlus/realme (ColorOS/OxygenOS): in Developer Options enable USB simulated taps and \"Disable permission monitoring\" (USB 模拟点击 / 禁止权限监控).",
        ),
        RomFamily::OriginOsOrFuntouch => Some(
            "vivo/iQOO (OriginOS/Funtouch): enable \"USB simulated clicks\" (USB 模拟点击) in Developer Options.",
        ),
        RomFamily::EmuiOrHarmony => Some(
            "Huawei/Honor: enable \"Allow ADB debugging in charge only mode\" and verify USB input permissions in Developer Options.",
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

pub fn rom_input_hint(brand: &str) -> String {
    rom_input_hint_for(detect_rom_family(&[(
        "ro.product.brand".to_owned(),
        brand.to_owned(),
    )]))
}

pub fn system_time_to_ntp(t: std::time::SystemTime) -> (u32, u32) {
    let dur = t.duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let msw = (dur.as_secs() as u32).wrapping_add(2_208_988_800);
    let lsw = ((dur.subsec_nanos() as u64) << 32) / 1_000_000_000;
    (msw, lsw as u32)
}

/// RFC 3550 §6.4.1 round-trip time from RR LSR/DLSR against arrival NTP timestamp.
pub fn rtt_ms_from_rtcp(lsr: u32, dlsr: u32, now_ntp_msw: u32, now_ntp_lsw: u32) -> Option<f64> {
    if lsr == 0 {
        return None;
    }
    let now_compact = ((now_ntp_msw & 0xffff) << 16) | (now_ntp_lsw >> 16);
    let elapsed = now_compact.wrapping_sub(lsr).wrapping_sub(dlsr);
    if elapsed > (10 * 65536) {
        return None;
    }
    Some(elapsed as f64 * 1000.0 / 65536.0)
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
        rom_hint: &str,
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
                "No screen change observed 1.8s after injecting input. {rom_hint}"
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
    blank_active: bool,
}

impl Default for BlankStreamDetector {
    fn default() -> Self {
        Self {
            window: Vec::with_capacity(24),
            total_bytes: 0,
            first_frame: None,
            blank_active: false,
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
        self.blank_active = false;
    }

    pub fn is_blank(&self) -> bool {
        self.blank_active
    }

    /// Returns a warning on transition into a sustained blank stream; clears when real content resumes.
    pub fn observe(&mut self, frame_bytes: usize, keyframe: bool) -> Option<String> {
        if keyframe && frame_bytes >= 2_000 {
            self.blank_active = false;
            self.window.clear();
            self.total_bytes = 0;
        }
        if keyframe && self.first_frame.is_none() {
            self.first_frame = Some(Instant::now());
            if frame_bytes < 600 {
                self.window.clear();
                self.total_bytes = 0;
            }
        }
        if self.window.len() >= Self::WINDOW_LEN {
            if let Some(old) = self.window.first().copied() {
                self.total_bytes = self.total_bytes.saturating_sub(old);
            }
        }
        self.window.push(frame_bytes);
        self.total_bytes += frame_bytes;
        if self.window.len() > Self::WINDOW_LEN {
            self.window.remove(0);
        }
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
            if !self.blank_active {
                self.blank_active = true;
                return Some(format!(
                    "当前页面可能禁止投屏 (FLAG_SECURE): video stream is blank/solid ({avg} bytes/frame over {} frames). Banking, payment, or password screens block Android capture; blind taps are blocked until content returns.",
                    self.window.len()
                ));
            }
        } else if avg > 1_000 {
            self.blank_active = false;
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
        let hint = wd
            .poll(11, true, &rom_input_hint("OPPO"))
            .expect("watchdog warning");
        assert!(hint.contains("禁止权限监控"));
        wd.record_action(11);
        assert!(wd.poll(11, true, &rom_input_hint("OPPO")).is_none());
    }
}

#[cfg(test)]
mod phase1_tests {
    use super::*;

    #[test]
    fn detects_rom_families_from_oem_properties() {
        let p = |k: &str, v: &str| (k.to_owned(), v.to_owned());
        assert_eq!(
            detect_rom_family(&[
                p("ro.product.brand", "Xiaomi"),
                p("ro.mi.os.version.name", "OS3.0")
            ]),
            RomFamily::MiuiOrHyperOs
        );
        assert_eq!(
            detect_rom_family(&[p("ro.miui.ui.version.name", "V816")]),
            RomFamily::MiuiOrHyperOs
        );
        assert_eq!(
            detect_rom_family(&[
                p("ro.product.brand", "OPPO"),
                p("ro.build.version.oplusrom", "16.0")
            ]),
            RomFamily::ColorOs
        );
        assert_eq!(
            detect_rom_family(&[
                p("ro.product.brand", "OnePlus"),
                p("ro.build.display.id", "OxygenOS 16")
            ]),
            RomFamily::ColorOs
        );
        assert_eq!(
            detect_rom_family(&[
                p("ro.product.brand", "vivo"),
                p("ro.vivo.os.version", "5.0")
            ]),
            RomFamily::OriginOsOrFuntouch
        );
        assert_eq!(
            detect_rom_family(&[p("ro.vivo.os.build.display.id", "Funtouch OS 15")]),
            RomFamily::OriginOsOrFuntouch
        );
        assert_eq!(
            detect_rom_family(&[
                p("ro.product.brand", "Google"),
                p("ro.build.display.id", "AP4A")
            ]),
            RomFamily::Generic
        );
    }

    #[test]
    fn computes_rtcp_rtt() {
        let (msw, lsw) =
            system_time_to_ntp(std::time::UNIX_EPOCH + Duration::from_secs(3_900_000_000));
        let compact = ((msw & 0xffff) << 16) | (lsw >> 16);
        let lsr = compact - 6554; // ~100.1ms in 1/65536s units
        let rtt = rtt_ms_from_rtcp(lsr, 0, msw, lsw).unwrap();
        assert!((rtt - 100.1).abs() < 1.0, "rtt={rtt}");
        assert!(rtt_ms_from_rtcp(0, 0, msw, lsw).is_none());
    }
}
