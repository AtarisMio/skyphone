use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use skyphone::adb::Adb;
use tokio::io::AsyncReadExt;

use crate::error::AppError;
use crate::state::AppSnapshot;

// The webview can only request the exact file just dropped by the user, once.
#[derive(Default)]
pub struct ApkDrop {
    pending: Mutex<Option<(PathBuf, String, Instant)>>,
    installing: tokio::sync::Mutex<()>,
}

fn target(snapshot: &AppSnapshot) -> Option<&str> {
    let id = snapshot
        .active_device
        .as_ref()
        .map(|d| &d.id)
        .or(snapshot.selected_device.as_ref())?;
    snapshot
        .devices
        .iter()
        .find(|d| &d.id == id && d.platform == "android" && d.is_online())
        .map(|d| d.id.as_str())
}

impl ApkDrop {
    pub fn record(&self, snapshot: &AppSnapshot, paths: &[PathBuf]) {
        *self.pending.lock().unwrap_or_else(|e| e.into_inner()) = match (paths, target(snapshot)) {
            ([file], Some(id)) => Some((file.clone(), id.to_owned(), Instant::now())),
            _ => None,
        };
    }

    fn consume(&self, snapshot: &AppSnapshot, id: &str, path: &Path) -> Result<(), AppError> {
        let (dropped, selected, at) = self
            .pending
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
            .ok_or_else(|| AppError::new("apk_invalid"))?;
        if selected != id || target(snapshot) != Some(id) {
            return Err(AppError::new("apk_target"));
        }
        if dropped != path || at.elapsed() > Duration::from_secs(10) {
            return Err(AppError::new("apk_invalid"));
        }
        Ok(())
    }

    pub async fn install(
        &self,
        snapshot: &AppSnapshot,
        id: &str,
        path: &Path,
    ) -> Result<(), AppError> {
        self.consume(snapshot, id, path)?;
        let _guard = self
            .installing
            .try_lock()
            .map_err(|_| AppError::new("apk_installing"))?;
        let adb = Adb::discover(None).map_err(|_| AppError::new("adb_missing"))?;
        install_with(&adb, id, path).await
    }
}

async fn install_with(adb: &Adb, serial: &str, path: &Path) -> Result<(), AppError> {
    let invalid = || AppError::new("apk_invalid");
    if !path.is_absolute()
        || !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("apk"))
        || !tokio::fs::symlink_metadata(path)
            .await
            .map_err(|_| invalid())?
            .is_file()
    {
        return Err(invalid());
    }
    // APKs are ZIP archives. Android verifies the manifest and signature.
    let mut header = [0; 4];
    tokio::fs::File::open(path)
        .await
        .map_err(|_| invalid())?
        .read_exact(&mut header)
        .await
        .map_err(|_| invalid())?;
    if &header != b"PK\x03\x04" {
        return Err(invalid());
    }

    let devices = adb
        .online_serials()
        .await
        .map_err(|_| AppError::new("apk_target"))?;
    if !devices.iter().any(|s| s == serial) {
        return Err(AppError::new("apk_target"));
    }
    let failed = || AppError::new("apk_install_failed");
    let mut cmd = tokio::process::Command::new(adb.path());
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);
    cmd.args(["-s", serial, "install", "-r"])
        .arg(path)
        .stdin(Stdio::null())
        .kill_on_drop(true);
    let output = tokio::time::timeout(Duration::from_secs(180), cmd.output())
        .await
        .map_err(|_| failed())?
        .map_err(|_| failed())?;

    // ADB failure messages can include local paths. Return only the package manager's code.
    for bytes in [&output.stderr, &output.stdout] {
        let text = String::from_utf8_lossy(bytes);
        if let Some((_, reason)) = text.split_once("Failure [") {
            let code = reason
                .split(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
                .next()
                .unwrap_or_default();
            if code.starts_with("INSTALL_") {
                return Err(failed().with_detail(code));
            }
            return Err(failed());
        }
    }
    if !output.status.success() {
        return Err(failed());
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn only_the_original_drop_can_be_consumed_once_by_the_selected_phone() {
        let mut snapshot = AppSnapshot::default();
        for id in ["one", "two"] {
            snapshot.devices.push(crate::state::DeviceSummary {
                id: id.into(),
                platform: "android".into(),
                ..Default::default()
            });
        }
        let files = [PathBuf::from("/tmp/one.apk")];
        let drop = ApkDrop::default();
        snapshot.selected_device = Some("one".into());
        drop.record(&snapshot, &files);
        assert!(drop
            .consume(&snapshot, "one", Path::new("/tmp/other.apk"))
            .is_err());
        drop.record(&snapshot, &files);
        snapshot.selected_device = Some("two".into());
        assert!(drop.consume(&snapshot, "two", &files[0]).is_err());
        drop.record(&snapshot, &files);
        drop.consume(&snapshot, "two", &files[0]).unwrap();
        assert!(drop.consume(&snapshot, "two", &files[0]).is_err());
        snapshot.active_device = Some(crate::state::DeviceSummary {
            id: "iphone".into(),
            platform: "ios".into(),
            ..Default::default()
        });
        drop.record(&snapshot, &files);
        assert!(drop.consume(&snapshot, "two", &files[0]).is_err());
    }

    fn fake_adb(dir: &Path, result: &str) -> Adb {
        let script = dir.join("adb");
        fs::write(
            &script,
            format!(
                r#"#!/bin/sh
if [ "$*" = "devices -l" ]; then
    printf 'List of devices attached\nfirst device\nsecond device\nthird unauthorized\n'
    exit 0
fi
printf '%s\n' "$@" > "$0.args"
{result}
"#
            ),
        )
        .unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        Adb::new(script)
    }

    #[tokio::test]
    async fn install_targets_only_selected_device_and_keeps_path_as_one_argument() {
        let dir = tempfile::tempdir().unwrap();
        let adb = fake_adb(dir.path(), "echo Success");
        let apk = dir.path().join("测试 $(echo oops); sample.apk");
        fs::write(&apk, b"PK\x03\x04fixture").unwrap();
        install_with(&adb, "second", &apk).await.unwrap();
        let args = fs::read_to_string(dir.path().join("adb.args")).unwrap();
        assert_eq!(
            args,
            format!("-s\nsecond\ninstall\n-r\n{}\n", apk.display())
        );
    }

    #[tokio::test]
    async fn invalid_files_or_offline_devices_never_start_install() {
        let dir = tempfile::tempdir().unwrap();
        let adb = fake_adb(dir.path(), "echo Success");
        let apk = dir.path().join("app.apk");
        let zip = dir.path().join("app.zip");
        fs::write(&zip, b"PK\x03\x04fixture").unwrap();
        fs::write(&apk, b"not an APK").unwrap();
        for path in [&apk, &zip] {
            assert!(install_with(&adb, "first", path).await.is_err());
        }
        fs::rename(&zip, &apk).unwrap();
        for target in ["third", "gone"] {
            assert!(install_with(&adb, target, &apk).await.is_err());
        }
        assert!(!dir.path().join("adb.args").exists());
    }

    #[tokio::test]
    async fn package_failure_returns_only_the_android_code() {
        let dir = tempfile::tempdir().unwrap();
        let apk = dir.path().join("app.apk");
        fs::write(&apk, b"PK\x03\x04fixture").unwrap();
        for message in [
            "echo 'Failure [INSTALL_FAILED_UPDATE_INCOMPATIBLE: private details]'",
            "echo \"adb: failed to install $5: Failure [INSTALL_FAILED_UPDATE_INCOMPATIBLE]\" >&2; exit 1",
        ] {
            let adb = fake_adb(dir.path(), message);
            let err = install_with(&adb, "first", &apk).await.unwrap_err();
            assert_eq!(err.detail.as_deref(), Some("INSTALL_FAILED_UPDATE_INCOMPATIBLE"));
        }
    }
}
