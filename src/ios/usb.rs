//! AVFoundation needs a live main run loop. Re-enter the same signed executable
//! as a capture worker so the CLI and Tauri can keep their own event loops.

use std::ffi::CString;
use std::process::Stdio;
use std::time::Duration;

use anyhow::{ensure, Context, Result};
use bytes::Bytes;
use clap::Parser;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::time::timeout;

use super::session::IosSessionOptions;
use crate::media::h264::is_annexb;

const WORKER: &str = "--internal-iphone-capture";

#[derive(Parser)]
struct WorkerArgs {
    udid: String,
    #[arg(value_parser = clap::value_parser!(u32).range(16..=8192))]
    max_edge: u32,
    #[arg(value_parser = clap::value_parser!(u32).range(1..=60))]
    fps: u32,
    #[arg(value_parser = clap::value_parser!(u32).range(1..=2147483647))]
    bitrate: u32,
}

extern "C" {
    fn skyphone_usb_main(udid: *const std::ffi::c_char, edge: u32, fps: u32, bitrate: u32) -> i32;
}

/// Call from the CLI or Tauri main thread, before setting up stdout logging.
pub fn dispatch_capture_worker() {
    if !std::env::args_os().nth(1).is_some_and(|arg| arg == WORKER) {
        return;
    }
    let args = WorkerArgs::parse_from(std::env::args_os().skip(1));
    if args.udid.is_empty()
        || !args
            .udid
            .bytes()
            .all(|b| b.is_ascii_hexdigit() || b == b'-')
    {
        eprintln!("Invalid USB iPhone UDID");
        std::process::exit(2);
    }
    let Ok(_access) = crate::privacy::session() else {
        std::process::exit(1);
    };
    let udid = CString::new(args.udid).unwrap();
    // SAFETY: the C string lives for the synchronous run loop. The worker
    // only receives the numeric settings parsed at this process boundary.
    let status = unsafe { skyphone_usb_main(udid.as_ptr(), args.max_edge, args.fps, args.bitrate) };
    std::process::exit(status);
}

pub(super) struct UsbFrame {
    pub size: (u32, u32),
    pub keyframe: bool,
    pub data: Bytes,
}

// One H.264 access unit, preceded by four big-endian u32s from native/encoder.m.
async fn read_frame(stream: &mut (impl AsyncRead + Unpin)) -> Result<UsbFrame> {
    let width = stream.read_u32().await?;
    let height = stream.read_u32().await?;
    let idr = stream.read_u32().await?;
    let len = stream.read_u32().await?;
    ensure!(
        (16..=8192).contains(&width)
            && (16..=8192).contains(&height)
            && idr <= 1
            && (5..=16 * 1024 * 1024).contains(&len),
        "invalid USB video header ({width}x{height}, IDR {idr}, {len} bytes)"
    );
    let mut data = vec![0; len as usize];
    stream.read_exact(&mut data).await?;
    ensure!(is_annexb(&data), "USB video is not Annex-B H.264");
    Ok(UsbFrame {
        size: (width, height),
        keyframe: idr == 1,
        data: data.into(),
    })
}

pub(super) struct UsbStream {
    child: Child,
    stderr: tokio::task::JoinHandle<std::io::Result<String>>,
    size: Option<(u32, u32)>,
}

impl UsbStream {
    pub fn start(opts: &IosSessionOptions) -> Result<Self> {
        let mut child = Command::new(std::env::current_exe()?)
            .arg(WORKER)
            .arg(&opts.udid)
            .arg(opts.max_long_edge.to_string())
            .arg(opts.fps.to_string())
            .arg(opts.bitrate.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .context("starting macOS USB capture")?;
        let mut diagnostics = BufReader::new(child.stderr.take().unwrap()).lines();
        let stderr = tokio::spawn(async move {
            let mut recent = String::new();
            while let Some(line) = diagnostics.next_line().await? {
                // Keep multi-line diagnostics, including the error before
                // clap's usage hint, without collecting the whole session.
                if recent.len() > 4096 {
                    recent.clear();
                }
                recent.push_str(&line);
                recent.push('\n');
            }
            Ok(recent)
        });
        Ok(Self {
            child,
            stderr,
            size: None,
        })
    }

    pub async fn next_frame(&mut self, request_idr: bool) -> Result<UsbFrame> {
        if request_idr && self.size.is_some() {
            self.child.stdin.as_mut().unwrap().write_all(b"K").await?;
        }
        // First start includes the macOS permission dialog and CMIO discovery.
        let deadline = Duration::from_secs(if self.size.is_none() { 50 } else { 12 });
        let result = timeout(deadline, read_frame(self.child.stdout.as_mut().unwrap()))
            .await
            .context("timed out waiting for USB iPhone video")?;
        let frame = match result {
            Ok(frame) => frame,
            Err(e) => {
                if let Ok(status) = timeout(Duration::from_secs(1), self.child.wait()).await {
                    let status = status?;
                    let detail = (&mut self.stderr).await??;
                    if !detail.trim().is_empty() {
                        anyhow::bail!("USB capture exited ({status}): {}", detail.trim());
                    }
                    return Err(e.context(format!("USB capture exited ({status})")));
                }
                return Err(e);
            }
        };
        if self.size != Some(frame.size) {
            ensure!(frame.keyframe, "USB stream must start or rotate on an IDR");
            self.size = Some(frame.size);
        }
        Ok(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packet(len: u32) -> Vec<u8> {
        let mut v: Vec<_> = [480_u32, 1056, 1, len]
            .into_iter()
            .flat_map(u32::to_be_bytes)
            .collect();
        v.extend([0, 0, 0, 1, 0x65]);
        v
    }

    #[tokio::test]
    async fn reads_exactly_one_annex_b_access_unit_at_a_time() {
        let data = packet(5).repeat(2);
        let mut stream = data.as_slice();
        for _ in 0..2 {
            let frame = read_frame(&mut stream).await.unwrap();
            assert_eq!(frame.size, (480, 1056));
            assert!(frame.keyframe);
            assert_eq!(frame.data.as_ref(), &[0, 0, 0, 1, 0x65]);
        }
        assert!(stream.is_empty());
    }

    #[tokio::test]
    async fn refuses_truncated_oversize_or_malformed_worker_output() {
        for mut data in [packet(6), packet(u32::MAX), packet(5)] {
            data[19] = 2;
            assert!(read_frame(&mut data.as_slice()).await.is_err());
        }
    }
}
