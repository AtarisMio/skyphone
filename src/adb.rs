use std::env;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use serde::Serialize;
use tokio::process::Command;

use crate::geometry::{compute_stream_size, DEFAULT_MAX_LONG_EDGE};

const MUMU_ADB_PATH: &str =
    "/Applications/MuMuPlayer.app/Contents/MacOS/MuMuEmulator.app/Contents/MacOS/tools/adb";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct WindowSize {
    pub physical: Option<(u32, u32)>,
    pub override_size: Option<(u32, u32)>,
}

impl WindowSize {
    pub fn effective(&self) -> Option<(u32, u32)> {
        self.override_size.or(self.physical)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct WindowDensity {
    pub physical: Option<u32>,
    pub override_density: Option<u32>,
}

impl WindowDensity {
    pub fn effective(&self) -> Option<u32> {
        self.override_density.or(self.physical)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DeviceInfo {
    pub serial: String,
    pub brand: String,
    pub model: String,
    pub android_version: String,
    pub size: WindowSize,
    pub density: WindowDensity,
    pub stream_width: u32,
    pub stream_height: u32,
}

#[derive(Debug, Clone)]
pub struct Adb {
    path: PathBuf,
}

impl Adb {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Resolves adb: explicit flag -> PATH -> SKYPHONE_ADB -> MuMu bundled adb.
    pub fn discover(explicit: Option<&Path>) -> Result<Self> {
        if let Some(p) = explicit {
            if is_executable_file(p) {
                return Ok(Self::new(p.to_path_buf()));
            }
            bail!("adb executable not found at {}", p.display());
        }
        if let Some(found) = find_in_path("adb") {
            return Ok(Self::new(found));
        }
        if let Ok(env_adb) = env::var("SKYPHONE_ADB") {
            let p = PathBuf::from(env_adb.trim());
            if is_executable_file(&p) {
                return Ok(Self::new(p));
            }
        }
        let mumu = Path::new(MUMU_ADB_PATH);
        if is_executable_file(mumu) {
            return Ok(Self::new(mumu.to_path_buf()));
        }
        bail!(
            "adb not found in PATH, SKYPHONE_ADB, or MuMu tools ({MUMU_ADB_PATH}). \
             Install Android platform-tools or set SKYPHONE_ADB."
        )
    }

    pub async fn output(&self, args: &[&str]) -> Result<String> {
        let out = tokio::time::timeout(
            Duration::from_secs(20),
            Command::new(&self.path)
                .args(args)
                .stdin(Stdio::null())
                .output(),
        )
        .await
        .with_context(|| format!("adb timed out: {args:?}"))?
        .with_context(|| format!("failed to execute {} {args:?}", self.path.display()))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            bail!("adb {args:?} failed ({}): {}", out.status, stderr.trim());
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    pub async fn shell(&self, serial: &str, cmd: &str) -> Result<String> {
        self.output(&["-s", serial, "shell", cmd]).await
    }

    pub async fn online_serials(&self) -> Result<Vec<String>> {
        let out = self.output(&["devices", "-l"]).await?;
        Ok(parse_adb_devices(&out))
    }

    pub async fn select_serial(&self, requested: Option<&str>) -> Result<String> {
        let serials = self.online_serials().await?;
        if let Some(want) = requested {
            if serials.iter().any(|s| s == want) {
                return Ok(want.to_owned());
            }
            bail!(
                "device '{want}' is not online (state 'device'). Online devices: {}",
                if serials.is_empty() {
                    "none".to_owned()
                } else {
                    serials.join(", ")
                }
            );
        }
        match serials.len() {
            0 => {
                bail!("no online Android devices found (check `adb devices -l` and USB debugging)")
            }
            1 => Ok(serials.into_iter().next().expect("one device")),
            _ => bail!(
                "multiple Android devices online: {}. Pass `--device <serial>` to choose one.",
                serials.join(", ")
            ),
        }
    }

    pub async fn device_info(&self, serial: &str, max_long_edge: u32) -> Result<DeviceInfo> {
        let script = concat!(
            "echo __BRAND__; getprop ro.product.brand; ",
            "echo __MODEL__; getprop ro.product.model; ",
            "echo __ANDROID__; getprop ro.build.version.release; ",
            "echo __SIZE__; wm size; ",
            "echo __DENSITY__; wm density"
        );
        let out = self.shell(serial, script).await?;
        let sections = parse_sections(&out);
        let brand = first_line(&sections, "__BRAND__").unwrap_or_else(|| "unknown".into());
        let model = first_line(&sections, "__MODEL__").unwrap_or_else(|| "unknown".into());
        let android_version =
            first_line(&sections, "__ANDROID__").unwrap_or_else(|| "unknown".into());
        let size_text = sections
            .iter()
            .find(|(k, _)| k == "__SIZE__")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        let density_text = sections
            .iter()
            .find(|(k, _)| k == "__DENSITY__")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        let size = parse_wm_size(size_text);
        let density = parse_wm_density(density_text);
        let (stream_width, stream_height) = size
            .effective()
            .map(|(w, h)| compute_stream_size(w, h, max_long_edge))
            .unwrap_or((0, 0));
        Ok(DeviceInfo {
            serial: serial.to_owned(),
            brand,
            model,
            android_version,
            size,
            density,
            stream_width,
            stream_height,
        })
    }

    pub async fn list_devices(&self, max_long_edge: u32) -> Result<Vec<DeviceInfo>> {
        let serials = self.online_serials().await?;
        let mut devices = Vec::with_capacity(serials.len());
        for serial in serials {
            devices.push(self.device_info(&serial, max_long_edge).await?);
        }
        Ok(devices)
    }

    pub async fn screen_state(&self, serial: &str) -> Result<crate::adapt::ScreenState> {
        let script = concat!(
            "echo __POWER__; dumpsys power 2>/dev/null | grep -E 'mWakefulness=|Display Power: state='; ",
            "echo __LOCK__; dumpsys window 2>/dev/null | grep -E 'mDreamingLockscreen=|isKeyguardShowing=|mShowingLockscreen='"
        );
        let out = self.shell(serial, script).await?;
        let sections = parse_sections(&out);
        let power = sections
            .iter()
            .find(|(k, _)| k == "__POWER__")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        let lock = sections
            .iter()
            .find(|(k, _)| k == "__LOCK__")
            .map(|(_, v)| v.as_str())
            .unwrap_or("");
        let (wakefulness, display_on) = crate::adapt::parse_power_dump(power);
        let locked = crate::adapt::parse_lock_dump(lock);
        Ok(crate::adapt::ScreenState {
            wakefulness,
            display_on,
            locked,
        })
    }

    pub async fn power_settings_snapshot(
        &self,
        serial: &str,
    ) -> Result<(Option<String>, Option<String>)> {
        let script = "echo __STAYAWAKE__; settings get global stay_on_while_plugged_in; echo __TIMEOUT__; settings get system screen_off_timeout";
        let out = self.shell(serial, script).await?;
        let sections = parse_sections(&out);
        let clean = |key: &str| first_line(&sections, key).filter(|v| !v.is_empty() && v != "null");
        Ok((clean("__STAYAWAKE__"), clean("__TIMEOUT__")))
    }

    pub async fn restore_power_settings(
        &self,
        serial: &str,
        stay_awake: Option<&str>,
        screen_off_timeout: Option<&str>,
    ) -> Result<()> {
        let mut cmds = Vec::new();
        if let Some(v) = stay_awake {
            if v.bytes().all(|b| b.is_ascii_digit()) {
                cmds.push(format!("settings put global stay_on_while_plugged_in {v}"));
            }
        }
        if let Some(v) = screen_off_timeout {
            if v.bytes().all(|b| b.is_ascii_digit()) {
                cmds.push(format!("settings put system screen_off_timeout {v}"));
            }
        }
        if cmds.is_empty() {
            return Ok(());
        }
        self.shell(serial, &cmds.join("; ")).await?;
        Ok(())
    }
}

fn is_executable_file(p: &Path) -> bool {
    p.is_file()
}

fn find_in_path(binary: &str) -> Option<PathBuf> {
    let path_var = env::var_os("PATH")?;
    for dir in env::split_paths(&path_var) {
        let candidate = dir.join(binary);
        if is_executable_file(&candidate) {
            return Some(candidate);
        }
        #[cfg(windows)]
        {
            let exe = dir.join(format!("{binary}.exe"));
            if is_executable_file(&exe) {
                return Some(exe);
            }
        }
    }
    None
}

pub fn parse_adb_devices(output: &str) -> Vec<String> {
    output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("List of devices"))
        .filter_map(|line| {
            let mut cols = line.split_whitespace();
            let serial = cols.next()?;
            let state = cols.next()?;
            (state == "device").then(|| serial.to_owned())
        })
        .collect()
}

fn parse_dimension_pair(value: &str) -> Option<(u32, u32)> {
    let value = value.trim().trim_end_matches(',');
    let (w, h) = value.split_once('x')?;
    Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
}

pub fn parse_wm_size(output: &str) -> WindowSize {
    let mut size = WindowSize::default();
    for line in output.lines() {
        let line = line.trim();
        if let Some((key, val)) = line.split_once(':') {
            let pair = parse_dimension_pair(val);
            match key.trim().to_ascii_lowercase().as_str() {
                "physical size" => size.physical = pair,
                "override size" => size.override_size = pair,
                _ => {}
            }
        }
    }
    size
}

pub fn parse_wm_density(output: &str) -> WindowDensity {
    let mut density = WindowDensity::default();
    for line in output.lines() {
        let line = line.trim();
        if let Some((key, val)) = line.split_once(':') {
            let parsed = val.trim().parse::<u32>().ok();
            match key.trim().to_ascii_lowercase().as_str() {
                "physical density" => density.physical = parsed,
                "override density" => density.override_density = parsed,
                _ => {}
            }
        }
    }
    density
}

fn parse_sections(output: &str) -> Vec<(String, String)> {
    let mut sections: Vec<(String, String)> = Vec::new();
    for raw in output.replace("\r\n", "\n").lines() {
        let line = raw.trim();
        if line.starts_with("__") && line.ends_with("__") {
            sections.push((line.to_owned(), String::new()));
        } else if let Some((_, body)) = sections.last_mut() {
            if !body.is_empty() {
                body.push('\n');
            }
            body.push_str(line);
        }
    }
    sections
}

fn first_line(sections: &[(String, String)], key: &str) -> Option<String> {
    sections
        .iter()
        .find(|(k, _)| k == key)
        .and_then(|(_, v)| v.lines().next())
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}

pub fn default_max_long_edge() -> u32 {
    DEFAULT_MAX_LONG_EDGE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_physical_and_override_wm_size() {
        let phys_only = parse_wm_size("Physical size: 1440x3168\r\n");
        assert_eq!(phys_only.physical, Some((1440, 3168)));
        assert_eq!(phys_only.override_size, None);
        assert_eq!(phys_only.effective(), Some((1440, 3168)));

        let overridden = parse_wm_size("Physical size: 1080x2400\nOverride size: 720x1600\n");
        assert_eq!(overridden.physical, Some((1080, 2400)));
        assert_eq!(overridden.override_size, Some((720, 1600)));
        assert_eq!(overridden.effective(), Some((720, 1600)));

        let none = parse_wm_size("");
        assert_eq!(none.effective(), None);
    }

    #[test]
    fn parses_density_and_device_list() {
        let d = parse_wm_density("Physical density: 640\nOverride density: 480\n");
        assert_eq!(d.physical, Some(640));
        assert_eq!(d.effective(), Some(480));

        let out = "List of devices attached\n\
                   cd198c0  device usb:34603008X product:PHY110 model:PHY110 device:OP565FL1\n\
                   emulator-5554 offline\n\
                   abc123 unauthorized\n\
                   127.0.0.1:5555 device product:emu\n\n";
        assert_eq!(parse_adb_devices(out), vec!["cd198c0", "127.0.0.1:5555"]);
    }
}
