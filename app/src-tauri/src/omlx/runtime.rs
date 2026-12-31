//! oMLX's signed app contains the CLI and its Python runtime. Never run an installer.
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, TryRecvError};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use sha2::{Digest, Sha256};
use tempfile::{TempDir, TempPath};
use tokio::io::AsyncWriteExt;

use crate::error::AppError;

const VERSION: &str = "0.8.9";
const APP: &str = "oMLX.app";
const CLI: &str = "Contents/MacOS/omlx-cli";

// Pinned against Homebrew's Casks/o/omlx.rb for this release.
fn artifact(major: u32) -> Option<(&'static str, &'static str)> {
    match major {
        15 => Some((
            "macos15-sequoia",
            "9ba54443d82b6180d3396eb689c098b026a9b15b1eb599d884a0698dd8b8f412",
        )),
        26.. => Some((
            "macos26-27",
            "a8d48a76ebf0253cea0bbca61ebe8d3c39af0c19877b63ffca7676080a6264f9",
        )),
        _ => None,
    }
}

fn runtime() -> Result<(&'static str, &'static str), AppError> {
    static MAJOR: OnceLock<Option<u32>> = OnceLock::new();
    let major = MAJOR.get_or_init(|| {
        if !cfg!(all(target_arch = "aarch64", target_os = "macos")) {
            return None;
        }
        let output = Command::new("/usr/bin/sw_vers")
            .arg("-productVersion")
            .output()
            .ok()?;
        let version = std::str::from_utf8(&output.stdout).ok()?.trim();
        version.split('.').next()?.parse().ok()
    });
    major
        .and_then(artifact)
        .ok_or_else(|| error("oMLX requires Apple silicon and macOS 15 or later."))
}

fn error(detail: &str) -> AppError {
    AppError::new("omlx_runtime").with_detail(detail)
}

pub fn supported() -> bool {
    runtime().is_ok()
}

fn private_dir() -> Result<PathBuf, AppError> {
    skyphone::auth::skyphone_auth_dir()
        .map(|home| home.join("omlx").join(VERSION))
        .map_err(|_| error("Could not locate the Skyphone data folder."))
}

fn executable(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

fn compatible(app: &Path) -> bool {
    // Older standalone releases have no --headless mode. Never launch a
    // candidate to probe it. Polling the model catalog only needs a stat.
    static CHECK: Mutex<Option<(PathBuf, std::time::SystemTime, bool)>> = Mutex::new(None);
    let source = app.join("Contents/Resources/omlx/cli.py");
    let Ok(metadata) = source.metadata() else {
        return false;
    };
    if !metadata.is_file() || metadata.len() > 1024 * 1024 {
        return false;
    }
    let Ok(modified) = metadata.modified() else {
        return false;
    };
    let mut check = CHECK.lock().unwrap();
    if let Some((path, time, found)) = &*check {
        if path == &source && *time == modified {
            return *found;
        }
    }
    let supported = fs::read_to_string(&source).is_ok_and(|s| {
        ["--headless", "--base-path", "--model-dir", "--no-cache"]
            .iter()
            .all(|flag| s.contains(flag))
    });
    *check = Some((source, modified, supported));
    supported
}

fn installed_app() -> Option<PathBuf> {
    if !supported() {
        return None;
    }
    if let Ok(dir) = private_dir() {
        let app = dir.join(APP);
        if executable(&app.join(CLI)) {
            return Some(app);
        }
    }
    [
        Some(PathBuf::from("/Applications")),
        std::env::home_dir().map(|home| home.join("Applications")),
    ]
    .into_iter()
    .flatten()
    .map(|p| p.join(APP))
    .find(|app| executable(&app.join(CLI)) && compatible(app))
}

pub fn cli() -> Option<PathBuf> {
    installed_app().map(|app| app.join(CLI))
}

pub fn ready() -> bool {
    cli().is_some()
}

async fn download(
    build: &str,
    progress: &impl Fn(&'static str, u64, u64),
) -> Result<TempPath, AppError> {
    let network = |_| error("Could not download oMLX from GitHub. Check the connection and retry.");
    let disk = |_| error("Could not save oMLX. Check free space and folder permissions.");
    let client = reqwest::Client::builder()
        .https_only(true)
        .connect_timeout(Duration::from_secs(20))
        .read_timeout(Duration::from_secs(90))
        .build()
        .map_err(network)?;
    let url = format!(
        "https://github.com/jundot/omlx/releases/download/v{VERSION}/oMLX-{VERSION}-{build}.dmg"
    );
    let mut response = client
        .get(url)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(network)?;
    let total = response.content_length().unwrap_or(0);
    progress("runtime", 0, total);
    let (file, path) = tempfile::Builder::new()
        .suffix(".dmg")
        .tempfile()
        .map_err(disk)?
        .into_parts();
    let mut file = tokio::fs::File::from_std(file);
    let mut size = 0;
    while let Some(chunk) = response.chunk().await.map_err(network)? {
        size += chunk.len() as u64;
        if size > 768 * 1024 * 1024 {
            return Err(error("Unexpected oMLX disk image size."));
        }
        file.write_all(&chunk).await.map_err(disk)?;
        progress("runtime", size, total);
    }
    file.flush().await.map_err(disk)?;
    Ok(path)
}

fn verify(image: &Path, expected: &str) -> Result<(), AppError> {
    let mut digest = Sha256::new();
    fs::File::open(image)
        .and_then(|mut file| std::io::copy(&mut file, &mut digest))
        .map_err(|_| error("Could not read the oMLX disk image."))?;
    if format!("{:x}", digest.finalize()) != expected {
        return Err(error("oMLX disk image checksum failed. Download it again."));
    }
    Ok(())
}

fn succeeded(command: &mut Command) -> bool {
    command.output().is_ok_and(|output| output.status.success())
}

fn check_signature(path: &Path, identifier: &str) -> Result<(), AppError> {
    let requirement = format!(
        r#"-R=identifier "{identifier}" and anchor apple generic and certificate leaf[subject.OU] = "PSK5Q5T46L""#
    );
    if !succeeded(
        Command::new("/usr/bin/codesign")
            .args(["--verify", "--strict", "--deep"])
            .arg(requirement)
            .arg(path),
    ) {
        return Err(error(
            "The official oMLX app or CLI signature did not verify.",
        ));
    }
    Ok(())
}

fn verify_app(app: &Path) -> Result<(), AppError> {
    // A deep verification walks the entire bundled Python tree. Reuse it only
    // within this process for the same install, signature and entry points.
    type Stamp = (u64, u64, i64, i64);
    static VERIFIED: Mutex<Option<Vec<Stamp>>> = Mutex::new(None);
    let stamp = [
        "Contents",
        "Contents/_CodeSignature/CodeResources",
        "Contents/MacOS/oMLX",
        "Contents/Resources/omlx/cli.py",
        "Contents/Resources/Python/cpython-3.11/bin/python3",
    ]
    .iter()
    .map(|file| {
        let m = app.join(file).metadata().ok()?;
        Some((m.dev(), m.ino(), m.ctime(), m.ctime_nsec()))
    })
    .collect::<Option<Vec<_>>>();
    let mut verified = VERIFIED.lock().unwrap();
    if stamp.is_none() || *verified != stamp {
        check_signature(app, "app.omlx")?;
        *verified = stamp;
    }
    // The CLI is a separately signed shell script. Always check it before use.
    check_signature(&app.join(CLI), "omlx-cli")
}

pub async fn verified_cli() -> Result<PathBuf, AppError> {
    let app =
        installed_app().ok_or_else(|| error("Download the oMLX runtime before using a model."))?;
    tokio::task::spawn_blocking(move || {
        verify_app(&app)?;
        Ok(app.join(CLI))
    })
    .await
    .map_err(|_| error("oMLX verification was interrupted."))?
}

// ditto can take several minutes on the bundled Python tree. Dropping the
// download future disconnects the channel and wakes the copy immediately.
fn run_cancellable(command: &mut Command, cancel: &Receiver<()>) -> std::io::Result<bool> {
    let mut child = command.stderr(Stdio::null()).spawn()?;
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status.success());
        }
        if cancel.recv_timeout(Duration::from_millis(200)) != Err(RecvTimeoutError::Timeout) {
            let killed = child.kill();
            child.wait()?;
            killed?;
            return Ok(false);
        }
    }
}

fn stage(image: &Path, cancel: Receiver<()>) -> Result<TempDir, AppError> {
    verify(image, runtime()?.1)?;
    if cancel.try_recv() == Err(TryRecvError::Disconnected) {
        return Err(error("oMLX installation was cancelled."));
    }
    let dir = private_dir()?;
    let staging = fs::create_dir_all(&dir)
        .and_then(|_| tempfile::Builder::new().prefix(".prepare-").tempdir_in(dir))
        .map_err(|_| error("Could not create the oMLX runtime folder."))?;
    let mount = staging.path().join("image");
    fs::create_dir(&mount).map_err(|_| error("Could not create the oMLX mount point."))?;
    let app = staging.path().join(APP);
    if !succeeded(
        Command::new("/usr/bin/hdiutil")
            .args([
                "attach",
                "-readonly",
                "-nobrowse",
                "-noautoopen",
                "-mountpoint",
            ])
            .arg(&mount)
            .arg(image),
    ) {
        return Err(error("Could not mount the oMLX disk image."));
    }
    // No early return or async cancellation point while the image is mounted.
    let copied = run_cancellable(
        Command::new("/usr/bin/ditto")
            .arg(mount.join(APP))
            .arg(&app),
        &cancel,
    );
    if !succeeded(Command::new("/usr/bin/hdiutil").arg("detach").arg(&mount))
        && !succeeded(
            Command::new("/usr/bin/hdiutil")
                .args(["detach", "-force"])
                .arg(&mount),
        )
    {
        return Err(error("Could not eject the oMLX disk image."));
    }
    if !matches!(copied, Ok(true)) || !executable(&app.join(CLI)) {
        return Err(error("Could not copy the oMLX runtime. Check free space."));
    }
    verify_app(&app)?;
    Ok(staging)
}

fn publish(staging: TempDir) -> Result<(), AppError> {
    if ready() {
        return Ok(());
    }
    fs::rename(staging.path().join(APP), private_dir()?.join(APP))
        .map_err(|_| error("Could not install oMLX in the Skyphone data folder."))
}

#[cfg(test)]
pub(super) fn install(image: &Path) -> Result<(), AppError> {
    let (_active, cancel) = mpsc::channel();
    publish(stage(image, cancel)?)
}

pub async fn prepare(progress: impl Fn(&'static str, u64, u64)) -> Result<(), AppError> {
    if ready() {
        return Ok(());
    }
    let image = download(runtime()?.0, &progress).await?;
    progress("installing", 0, 0);
    // Only this task can publish. On cancellation the worker still detaches
    // the image and drops the unpublished TempDir and TempPath.
    let (_active, cancel) = mpsc::channel();
    let staging = tokio::task::spawn_blocking(move || stage(&image, cancel))
        .await
        .map_err(|_| error("oMLX installation was interrupted."))??;
    publish(staging)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_is_selected_by_macos_generation() {
        assert!(artifact(14).is_none());
        assert_eq!(artifact(15).unwrap().0, "macos15-sequoia");
        assert_eq!(artifact(26).unwrap().0, "macos26-27");
        assert_eq!(artifact(26), artifact(27));
        assert_ne!(artifact(15).unwrap().1, artifact(26).unwrap().1);
    }

    #[test]
    fn wrong_checksum_is_rejected_before_mount() {
        let image = tempfile::NamedTempFile::new().unwrap();
        fs::write(image.path(), b"abc").unwrap();
        let expected = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        verify(image.path(), expected).unwrap();
        assert_eq!(
            verify(image.path(), artifact(26).unwrap().1)
                .unwrap_err()
                .code,
            "omlx_runtime"
        );
    }

    #[test]
    fn legacy_installation_requires_headless_mode() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("Contents/Resources/omlx/cli.py");
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::write(source, "--model-dir --base-path --no-cache").unwrap();
        assert!(!compatible(dir.path()));
    }

    #[test]
    fn dropping_waiter_stops_the_child_before_cleanup() {
        let (active, cancel) = mpsc::channel();
        drop(active);
        assert!(!run_cancellable(Command::new("/bin/sleep").arg("30"), &cancel).unwrap());
    }
}
