#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

fn cli(home: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_skyphone"));
    cmd.env_clear().env("HOME", home).current_dir(home);
    cmd
}

#[test]
fn pairing_code_stays_out_of_help_process_args_and_diagnostics() {
    let tmp = tempfile::tempdir().unwrap();
    let adb = tmp.path().join("模拟 adb");
    fs::write(
        &adb,
        r#"#!/bin/sh
[ "$#" = 2 ] && [ "$1" = pair ] && [ -z "$SKYPHONE_PAIR_CODE" ] || exit 9
read -r pin
[ "$pin" = 674321 ] || exit 8
case "$2" in
    *:1) echo "rejected $pin" >&2; exit 1 ;;
    *:2) echo "invalid $pin" ;;
    *:3) echo "Successfully paired $pin" ;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(&adb, fs::Permissions::from_mode(0o700)).unwrap();
    for (arg, status, expected) in [
        ("--help", 0, "SKYPHONE_PAIR_CODE"),
        ("127.0.0.1:1", 1, "rejected [redacted]"),
        ("127.0.0.1:2", 1, "invalid [redacted]"),
        ("127.0.0.1:3", 0, "Successfully paired [redacted]"),
    ] {
        let out = cli(tmp.path())
            .env("SKYPHONE_PAIR_CODE", "674321")
            .arg("--adb")
            .arg(&adb)
            .args(["pair", arg])
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.status.code(), Some(status));
        assert!(!text.contains("674321"));
        assert!(text.contains(expected), "{text}");
    }
}

#[test]
fn non_utf8_auth_path_reports_missing_login_without_panicking() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let tmp = tempfile::tempdir().unwrap();
    let out = cli(tmp.path())
        .arg("--auth-file")
        .arg(OsStr::from_bytes(b"missing-\xff"))
        .args(["login", "--status"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("missing-"));
}
