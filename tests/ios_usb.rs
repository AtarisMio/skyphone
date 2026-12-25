#![cfg(all(feature = "ios", target_os = "macos"))]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

// Only the mock cfgutil is on PATH. Its intentionally invalid device ID
// keeps the capture worker from ever requesting camera permission.
#[test]
fn wired_dry_run_uses_usb_and_reports_worker_errors_without_a_wda_session() {
    let dir = tempfile::tempdir().unwrap();
    let mock = dir.path().join("cfgutil");
    fs::write(
        &mock,
        r#"#!/bin/sh
echo '{"Devices":[{"UDID":"mock-phone","connectionType":"USB"}]}'
"#,
    )
    .unwrap();
    fs::set_permissions(&mock, fs::Permissions::from_mode(0o755)).unwrap();

    let run = |args: &[&str]| {
        let result = Command::new(env!("CARGO_BIN_EXE_skyphone"))
            .env("PATH", dir.path())
            .env("HOME", dir.path())
            .env_remove("SKYPHONE_IOS_VIDEO")
            .env_remove("SKYPHONE_WDA_MJPEG_URL")
            .args([
                "run",
                "--ios",
                "--dry-run",
                "--wda-url",
                "http://127.0.0.1:1",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(!result.status.success());
        String::from_utf8(result.stderr).unwrap()
    };
    assert!(run(&[]).contains("Invalid USB iPhone UDID"));
    assert!(run(&["--ios-video", "usb", "--fps", "999"]).contains("invalid value '999'"));
}
