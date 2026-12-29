//! Only linked from the macOS private-input helper. The parent gets an exit status.

use std::ffi::{c_char, CString};
use zeroize::Zeroizing;

pub(crate) struct Secret(Zeroizing<Vec<u8>>);

impl Secret {
    pub(crate) fn as_str(&self) -> &str {
        std::str::from_utf8(&self.0).expect("AppKit encoded the field as UTF-8")
    }
}

unsafe extern "C" {
    fn skyphone_private_prompt(
        device: *const c_char,
        app: *const c_char,
        android: bool,
        zh: bool,
        out: *mut u8,
        capacity: usize,
    ) -> i32;
}

pub(crate) fn prompt(
    device: &str,
    app: &str,
    android: bool,
    zh: bool,
) -> Result<Option<Secret>, ()> {
    let device = CString::new(device).map_err(|_| ())?;
    let app = CString::new(app).map_err(|_| ())?;
    let mut bytes = Zeroizing::new(vec![0; 256]);
    // SAFETY: these metadata strings and the fixed buffer outlive the blocking call.
    // AppKit does not retain any of their pointers.
    let result = unsafe {
        skyphone_private_prompt(
            device.as_ptr(),
            app.as_ptr(),
            android,
            zh,
            bytes.as_mut_ptr(),
            bytes.len(),
        )
    };
    match result {
        0 => Ok(None),
        n if n > 0 => {
            bytes.truncate(n as usize);
            Ok(Some(Secret(bytes)))
        }
        _ => Err(()),
    }
}

#[test]
fn native_authentication_policy_and_input_limits() {
    use std::process::Command;

    // Compile in a separate process so the policy test double is never linked
    // into the app. This test does not show a prompt or ask for biometric data.
    let tmp = tempfile::tempdir().unwrap();
    let binary = tmp.path().join("test-private-input");
    let status = Command::new("/usr/bin/xcrun")
        .args([
            "clang",
            "-fobjc-arc",
            "-fblocks",
            "native/private_input_test.m",
        ])
        .args(["-framework", "AppKit", "-framework", "LocalAuthentication"])
        .args(["-framework", "IOKit", "-o"])
        .arg(&binary)
        .status()
        .unwrap();
    assert!(status.success());
    assert!(Command::new(binary).status().unwrap().success());
}
