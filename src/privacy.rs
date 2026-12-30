//! Cooperating Skyphone processes on this Mac share a lock for the *lifetime*
//! of capture/control. Only the native password helper can run under exclusion.
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::{ffi::OsStrExt, fs::OpenOptionsExt};
use std::path::Path;

fn acquire(kind: libc::c_int) -> io::Result<File> {
    // The system directory is per-user even with a different HOME, TMPDIR or
    // SKYPHONE_RUN_DIR in Finder, a terminal, or another Skyphone instance.
    let mut path = [0u8; libc::PATH_MAX as usize];
    let len = unsafe {
        libc::confstr(
            libc::_CS_DARWIN_USER_TEMP_DIR,
            path.as_mut_ptr().cast(),
            path.len(),
        )
    };
    if len < 2 || len > path.len() {
        return Err(io::Error::other("Could not determine user directory"));
    }
    let dir = Path::new(std::ffi::OsStr::from_bytes(&path[..len - 1]));
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(dir.join("com.skyphone.desktop.privacy.lock"))?;
    lock(file, kind)
}

fn lock(file: File, kind: libc::c_int) -> io::Result<File> {
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("Expected a regular lock file"));
    }
    if unsafe { libc::flock(file.as_raw_fd(), kind | libc::LOCK_NB) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(file)
}

pub fn session() -> anyhow::Result<File> {
    use anyhow::Context;
    acquire(libc::LOCK_SH).context("Skyphone private input is active or privacy lock unavailable")
}

pub fn exclusive() -> io::Result<File> {
    acquire(libc::LOCK_EX)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_capture_or_control_during_private_input_even_when_parent_exits() {
        let tmp = tempfile::NamedTempFile::new().unwrap();
        let open = |kind| lock(tmp.reopen().unwrap(), kind);
        // Concurrent process creation can keep a descriptor alive until exec.
        // Wait only for release. All exclusion checks below remain immediate.
        let after_drop = |kind| {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(1);
            loop {
                match open(kind) {
                    Ok(file) => break file,
                    Err(e)
                        if e.kind() == io::ErrorKind::WouldBlock
                            && std::time::Instant::now() < deadline =>
                    {
                        std::thread::sleep(std::time::Duration::from_millis(1));
                    }
                    Err(e) => panic!("Lock unavailable after last owner exited: {e}"),
                }
            }
        };
        let a = open(libc::LOCK_SH).unwrap();
        let b = open(libc::LOCK_SH).unwrap();
        assert_eq!(
            open(libc::LOCK_EX).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        drop(a);
        assert!(open(libc::LOCK_EX).is_err());
        drop(b);
        let pause = after_drop(libc::LOCK_EX);
        let helper = pause.try_clone().unwrap();
        drop(pause);
        assert!(open(libc::LOCK_SH).is_err());
        assert!(open(libc::LOCK_EX).is_err());
        drop(helper);
        drop(after_drop(libc::LOCK_SH));
    }
}
