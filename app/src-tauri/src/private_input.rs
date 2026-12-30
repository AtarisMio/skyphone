//! The desktop process handles only the USB target, an exclusion lock, and
//! fixed status codes. It never receives a password, even on failure.
use std::fs::File;
use std::io;
use std::process::Stdio;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::process::Command;
use tokio::time::{sleep, timeout};

use crate::error::AppError;
use crate::private_prompt::prompt;
use crate::state::{AppSnapshot, PrivateInput as Phase};
use skyphone::{ios::private_input as ios, scrcpy::private_input as android};

const WORKER: &str = "--internal-private-input";
const CANCELLED: i32 = 11;
const NO_TARGET: i32 = 12;
const AUTH_FAILED: i32 = 13;
const FAILED: i32 = 14;
const FOCUS_CLEARED: i32 = 15;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    serial: String,
    iphone_usb_id: Option<u32>,
    zh: bool,
}

impl Request {
    pub fn new(snapshot: &AppSnapshot, id: &str, zh: bool) -> Result<Self, AppError> {
        snapshot.require_public()?;
        // Only accept the phone the user has on stage, never an ID supplied
        // independently by a webview or an arbitrary ADB/WDA URL.
        let device = snapshot
            .active_device
            .as_ref()
            .or_else(|| {
                snapshot
                    .devices
                    .iter()
                    .find(|d| Some(&d.id) == snapshot.selected_device.as_ref())
            })
            .filter(|d| {
                d.id == id
                    && d.is_online()
                    && !d.is_simulator
                    && d.connection == "usb"
                    && d.is_attached(&snapshot.devices)
            })
            .ok_or_else(|| AppError::new("private_device"))?;
        let serial = &device.id;
        if !matches!(
            (device.platform.as_str(), device.usb_id),
            ("android", None) | ("ios", Some(_))
        ) || !(4..=128).contains(&serial.len())
            || !serial
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        {
            return Err(AppError::new("private_device"));
        }
        Ok(Self {
            serial: serial.clone(),
            iphone_usb_id: device.usb_id,
            zh,
        })
    }

    fn label(&self) -> String {
        let platform = if self.iphone_usb_id.is_some() {
            "iPhone"
        } else {
            "Android"
        };
        format!(
            "{platform} · USB · …{}",
            &self.serial[self.serial.len() - 4..]
        )
    }
}

pub struct Pause {
    request: Request,
    lock: File,
}

impl Pause {
    pub async fn acquire(request: Request) -> io::Result<Self> {
        // Capture workers may need a moment to exit after the session joins.
        let end = tokio::time::Instant::now() + Duration::from_secs(2);
        loop {
            match skyphone::privacy::exclusive() {
                Ok(lock) => return Ok(Self { request, lock }),
                Err(e)
                    if e.kind() == io::ErrorKind::WouldBlock
                        && tokio::time::Instant::now() < end =>
                {
                    sleep(Duration::from_millis(60)).await
                }
                Err(e) => return Err(e),
            }
        }
    }

    pub fn worker(&self) -> io::Result<Command> {
        let mut child = Command::new(std::env::current_exe()?);
        child
            .arg(WORKER)
            .arg(serde_json::to_string(&self.request)?)
            .env_clear()
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .stdin(Stdio::from(self.lock.try_clone()?))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        for key in [
            "HOME",
            "LANG",
            "LOGNAME",
            "USER",
            "TMPDIR",
            "SKYPHONE_WDA_TEAM",
        ] {
            if let Some(value) = std::env::var_os(key) {
                child.env(key, value);
            }
        }
        Ok(child)
    }
}

pub async fn run(mut worker: Command) -> Phase {
    // The helper cancels preparation itself so Xcode and the temporary project
    // are dropped cleanly. Leave room for the 60s prompt and a single send.
    match timeout(Duration::from_secs(310), worker.status()).await {
        Ok(Ok(status)) => outcome(status.code()),
        _ => Phase::Failed,
    }
}

fn outcome(code: Option<i32>) -> Phase {
    match code {
        Some(0) => Phase::Sent,
        Some(CANCELLED) => Phase::Cancelled,
        Some(NO_TARGET) => Phase::NoTarget,
        Some(AUTH_FAILED) => Phase::AuthFailed,
        Some(FOCUS_CLEARED) => Phase::FocusCleared,
        _ => Phase::Failed,
    }
}

// Only the actual desktop application may start this mode. Keep the inherited
// exclusion lease alive even if the parent quits while the sheet is open.
fn parent() -> Option<i32> {
    use std::os::unix::ffi::OsStrExt;
    let mut buf = [0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    let pid = unsafe { libc::getppid() };
    let n = unsafe { libc::proc_pidpath(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
    if n <= 0 || std::env::current_exe().ok()?.as_os_str().as_bytes() != &buf[..n as usize] {
        return None;
    }
    Some(pid)
}

pub fn dispatch_worker() {
    let mut args = std::env::args_os().skip(1);
    if !args.next().is_some_and(|flag| flag == WORKER) {
        return;
    }
    let status = (|| {
        let pid = parent()?;
        let limit = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        if unsafe { libc::setrlimit(libc::RLIMIT_CORE, &limit) } != 0
            || unsafe { libc::fcntl(0, libc::F_SETFD, libc::FD_CLOEXEC) } != 0
            || unsafe { libc::flock(0, libc::LOCK_EX | libc::LOCK_NB) } != 0
        {
            return None;
        }
        let request: Request = serde_json::from_str(args.next()?.to_str()?).ok()?;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .ok()?;
        Some(runtime.block_on(fill(request, pid)))
    })();
    std::process::exit(status.unwrap_or(FAILED));
}

async fn fill(request: Request, pid: i32) -> i32 {
    enum Target {
        Android(android::Target),
        Iphone(Box<ios::Target>),
    }
    let target = match request.iphone_usb_id {
        Some(id) => {
            let Ok(prepared) = timeout(
                Duration::from_secs(210),
                ios::Target::prepare(&request.serial, id),
            )
            .await
            else {
                return NO_TARGET;
            };
            prepared.map(Box::new).map(Target::Iphone)
        }
        None => android::focused_app(&request.serial)
            .await
            .map(Target::Android),
    };
    let Ok(target) = target else { return NO_TARGET };
    let app = match &target {
        Target::Android(a) => a.app(),
        Target::Iphone(a) => a.app(),
    };
    if parent() != Some(pid) {
        return CANCELLED;
    }
    let secret = match prompt(
        &request.label(),
        app,
        request.iphone_usb_id.is_none(),
        request.zh,
    ) {
        Ok(Some(secret)) => secret,
        Ok(None) => return CANCELLED,
        Err(()) => return AUTH_FAILED,
    };
    if parent() != Some(pid) {
        return CANCELLED;
    }
    match target {
        Target::Android(a) => {
            let sent = android::send(&request.serial, &a, secret.as_str()).await;
            drop(secret);
            if sent.is_err() {
                return FAILED;
            }
            // A failed focus change must never trigger another password send.
            if parent() == Some(pid) && android::clear_focus(&request.serial, &a).await.is_ok() {
                FOCUS_CLEARED
            } else {
                0
            }
        }
        Target::Iphone(a) => match a.send(secret.as_str()).await {
            Ok(()) => 0,
            Err(_) => FAILED,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::DeviceSummary;

    fn device(id: &str) -> DeviceSummary {
        DeviceSummary {
            id: id.to_owned(),
            platform: "android".into(),
            connection: "usb".into(),
            ..Default::default()
        }
    }

    #[test]
    fn request_is_bound_to_visible_usb_phone_and_never_carries_credentials() {
        let phone = device("deviceA");
        let mut snap = AppSnapshot {
            devices: vec![phone.clone(), device("deviceB")],
            active_device: Some(phone),
            selected_device: Some("deviceB".into()),
            ..Default::default()
        };
        let request = Request::new(&snap, "deviceA", true).unwrap();
        assert_eq!(request.label(), "Android · USB · …iceA");
        assert_eq!(
            serde_json::to_value(request).unwrap(),
            serde_json::json!({"serial":"deviceA","iphone_usb_id":null,"zh":true})
        );
        assert!(Request::new(&snap, "deviceB", false).is_err());
        snap.devices.remove(0);
        assert!(Request::new(&snap, "deviceA", false).is_err());
        snap.active_device = None;
        snap.devices[0].connection = "wireless".into();
        assert!(Request::new(&snap, "deviceB", false).is_err());
        snap.devices[0].connection = "usb".into();
        snap.devices[0].is_simulator = true;
        assert!(Request::new(&snap, "deviceB", false).is_err());
    }

    #[test]
    fn every_worker_exit_requires_manual_resume() {
        assert_eq!(outcome(Some(FOCUS_CLEARED)), Phase::FocusCleared);
        assert_eq!(outcome(Some(0)), Phase::Sent);
        for code in [
            Some(0),
            Some(FOCUS_CLEARED),
            Some(CANCELLED),
            Some(NO_TARGET),
            Some(AUTH_FAILED),
            Some(FAILED),
            Some(2),
            None,
        ] {
            let stage = outcome(code);
            assert!(stage.can_exit());
            assert_eq!(stage == Phase::Sent, code == Some(0));
            let snap = AppSnapshot {
                private_input: Some(stage),
                ..Default::default()
            };
            assert!(!snap.can_scan_devices());
            assert!(snap.require_public().is_err());
        }
        assert!(!Phase::Stopping.can_exit());
        assert!(!Phase::Entering.can_exit());
    }
}
