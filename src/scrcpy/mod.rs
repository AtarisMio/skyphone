pub mod audio;
pub mod control;
pub mod protocol;

use std::env;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

use anyhow::{bail, Context, Result};
use futures_util::StreamExt;
use rand::Rng;
use sha2::{Digest, Sha256};
use tokio::io::AsyncBufReadExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::process::{Child, Command};

use crate::adb::Adb;

use self::control::ControlHandle;
use self::protocol::{read_handshake, StreamHandshake};

pub const SCRCPY_VERSION: &str = "5.1";
pub const SCRCPY_SERVER_SHA256: &str =
    "7adb82c9634e015df3b34d7eef44a2a0fde4cd2a5d302a886e438e47f15c1739";
pub const SCRCPY_SERVER_URL: &str =
    "https://github.com/Genymobile/scrcpy/releases/download/v5.1/scrcpy-server-v5.1";
pub const DEVICE_SERVER_PATH: &str = "/data/local/tmp/scrcpy-server";

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum VideoCodec {
    H264,
    H265,
}

impl VideoCodec {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::H264 => "h264",
            Self::H265 => "h265",
        }
    }

    pub fn codec_id(self) -> &'static [u8; 4] {
        match self {
            Self::H264 => b"h264",
            Self::H265 => b"h265",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ScrcpyConfig {
    pub max_long_edge: u32,
    pub fps: u32,
    pub bitrate: u32,
    pub display_id: Option<u32>,
    pub video_codec: VideoCodec,
    pub phone_audio: bool,
}

impl Default for ScrcpyConfig {
    fn default() -> Self {
        Self {
            max_long_edge: 1056,
            fps: 24,
            bitrate: 4_000_000,
            display_id: None,
            video_codec: VideoCodec::H264,
            phone_audio: false,
        }
    }
}

pub fn socket_name(scid: u32) -> String {
    format!("scrcpy_{scid:08x}")
}

pub fn scid_arg(scid: u32) -> String {
    format!("scid={scid:08x}")
}

/// scrcpy parses `scid` as hexadecimal (`Integer.parseInt(value, 16)`).
pub fn build_server_command(scid: u32, config: &ScrcpyConfig) -> String {
    let audio_opt = if config.phone_audio {
        "audio=true audio_codec=opus"
    } else {
        "audio=false"
    };
    let mut cmd = format!(
        "CLASSPATH={DEVICE_SERVER_PATH} app_process / com.genymobile.scrcpy.Server {SCRCPY_VERSION} \
         tunnel_forward=true {audio_opt} control=true video_codec={} \
         max_size={} video_bit_rate={} max_fps={} \
         send_device_meta=true send_frame_meta=true send_dummy_byte=true \
         clipboard_autosync=false cleanup=false log_level=warn {}",
        config.video_codec.as_str(),
        config.max_long_edge.max(16),
        config.bitrate.max(10_000),
        config.fps.max(1),
        scid_arg(scid),
    );
    if let Some(id) = config.display_id {
        cmd.push_str(&format!(" display_id={id}"));
    }
    cmd
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn verify_server_file(path: &Path) -> Result<u64> {
    let bytes = std::fs::read(path)
        .with_context(|| format!("failed to read scrcpy-server at {}", path.display()))?;
    let actual = sha256_hex(&bytes);
    if actual != SCRCPY_SERVER_SHA256 {
        bail!(
            "scrcpy-server SHA-256 mismatch at {}: expected {SCRCPY_SERVER_SHA256}, got {actual}",
            path.display()
        );
    }
    Ok(bytes.len() as u64)
}

pub fn server_binary_path() -> Result<PathBuf> {
    if let Ok(custom) = env::var("SKYPHONE_SCRCPY_SERVER") {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            return Ok(PathBuf::from(trimmed));
        }
    }
    default_cached_server()
}

pub fn verify_server_at(path: &Path) -> Result<u64> {
    verify_server_file(path)
}

pub fn cached_server_path_for_home(home: &Path) -> PathBuf {
    home.join(".skyphone")
        .join("bin")
        .join(format!("scrcpy-server-v{SCRCPY_VERSION}"))
}

fn default_cached_server() -> Result<PathBuf> {
    let home = env::home_dir().context("could not determine home directory")?;
    Ok(home
        .join(".skyphone")
        .join("bin")
        .join(format!("scrcpy-server-v{SCRCPY_VERSION}")))
}

pub async fn ensure_server_binary() -> Result<(PathBuf, u64)> {
    if let Ok(custom) = env::var("SKYPHONE_SCRCPY_SERVER") {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            let p = PathBuf::from(trimmed);
            let len = verify_server_file(&p)?;
            return Ok((p, len));
        }
    }
    let cached = default_cached_server()?;
    if cached.is_file() {
        match verify_server_file(&cached) {
            Ok(len) => return Ok((cached, len)),
            Err(e) => {
                tracing::warn!("cached scrcpy-server invalid, re-downloading: {e}");
            }
        }
    }
    download_server(&cached).await?;
    let len = verify_server_file(&cached)?;
    Ok((cached, len))
}

async fn download_server(dest: &Path) -> Result<()> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    tracing::info!("downloading scrcpy-server v{SCRCPY_VERSION}");
    let client = crate::http::build_http_client()?;
    let resp = client
        .get(SCRCPY_SERVER_URL)
        .send()
        .await
        .context("failed to download scrcpy-server")?;
    if !resp.status().is_success() {
        bail!("scrcpy-server download failed with HTTP {}", resp.status());
    }
    let tmp = dest.with_extension(format!("part-{}", std::process::id()));
    let mut file = std::fs::File::create(&tmp)?;
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        file.write_all(&chunk)?;
    }
    file.sync_all()?;
    drop(file);
    verify_server_file(&tmp)?;
    std::fs::rename(&tmp, dest)?;
    Ok(())
}

/// Owns all local and device-side resources so every exit path cleans up.
pub struct ScrcpyGuard {
    adb: Adb,
    serial: String,
    port: Option<u16>,
    scid: u32,
    child: Option<Child>,
    pub control: Option<ControlHandle>,
    pub woke_display: bool,
    pub power_snapshot: Option<(Option<String>, Option<String>)>,
}

pub fn remote_kill_script(scid: u32) -> String {
    let token = scid_arg(scid);
    format!(
        "for p in $(pidof app_process app_process32 app_process64 2>/dev/null); do \
         grep -a -q '{token}' /proc/$p/cmdline 2>/dev/null && kill $p 2>/dev/null; done; \
         sleep 0.15; \
         for p in $(pidof app_process app_process32 app_process64 2>/dev/null); do \
         grep -a -q '{token}' /proc/$p/cmdline 2>/dev/null && kill -9 $p 2>/dev/null; done; true"
    )
}

impl ScrcpyGuard {
    pub fn port(&self) -> Option<u16> {
        self.port
    }

    pub async fn cleanup(&mut self) {
        if self.woke_display {
            if let Some(ctrl) = &self.control {
                ctrl.turn_display_off_and_flush().await;
            }
        }
        self.control = None;
        if let Some(mut child) = self.child.take() {
            let _ = child.kill().await;
            let _ = child.wait().await;
        }
        if let Some(port) = self.port.take() {
            let spec = format!("tcp:{port}");
            let _ = self
                .adb
                .output(&["-s", &self.serial, "forward", "--remove", &spec])
                .await;
        }
        let _ = self
            .adb
            .shell(&self.serial, &remote_kill_script(self.scid))
            .await;
        if let Some((stay_awake, timeout)) = self.power_snapshot.take() {
            let _ = self
                .adb
                .restore_power_settings(&self.serial, stay_awake.as_deref(), timeout.as_deref())
                .await;
        }
        if self.woke_display {
            self.woke_display = false;
            let _ = self.adb.shell(&self.serial, "input keyevent 223").await;
        }
    }
}

impl Drop for ScrcpyGuard {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.start_kill();
        }
        let port = self.port.take();
        let adb = self.adb.clone();
        let serial = self.serial.clone();
        let scid = self.scid;
        let woke_display = self.woke_display;
        let snapshot = self.power_snapshot.take();
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            handle.spawn(async move {
                if let Some(port) = port {
                    let spec = format!("tcp:{port}");
                    let _ = adb
                        .output(&["-s", &serial, "forward", "--remove", &spec])
                        .await;
                }
                let _ = adb.shell(&serial, &remote_kill_script(scid)).await;
                if let Some((stay_awake, timeout)) = snapshot {
                    let _ = adb
                        .restore_power_settings(&serial, stay_awake.as_deref(), timeout.as_deref())
                        .await;
                }
                if woke_display {
                    let _ = adb.shell(&serial, "input keyevent 223").await;
                }
            });
        } else {
            if let Some(port) = port {
                let _ = std::process::Command::new(adb.path())
                    .args(["-s", &serial, "forward", "--remove", &format!("tcp:{port}")])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
            let _ = std::process::Command::new(adb.path())
                .args(["-s", &serial, "shell", &remote_kill_script(scid)])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            if woke_display {
                let _ = std::process::Command::new(adb.path())
                    .args(["-s", &serial, "shell", "input keyevent 223"])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
        }
    }
}

pub struct ScrcpySession {
    pub guard: ScrcpyGuard,
    pub handshake: StreamHandshake,
    pub video: TcpStream,
    pub audio: Option<TcpStream>,
    pub control: ControlHandle,
}

async fn allocate_forward(adb: &Adb, serial: &str, scid: u32) -> Result<u16> {
    let remote = format!("localabstract:{}", socket_name(scid));
    if let Ok(out) = adb
        .output(&["-s", serial, "forward", "tcp:0", &remote])
        .await
    {
        if let Ok(port) = out.trim().parse::<u16>() {
            if port > 0 {
                return Ok(port);
            }
        }
    }
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let port = listener.local_addr()?.port();
    drop(listener);
    adb.output(&["-s", serial, "forward", &format!("tcp:{port}"), &remote])
        .await?;
    Ok(port)
}

pub async fn push_server_if_needed(adb: &Adb, serial: &str, local: &Path, len: u64) -> Result<()> {
    let probe = adb
        .shell(serial, &format!("wc -c < {DEVICE_SERVER_PATH} 2>/dev/null"))
        .await
        .unwrap_or_default();
    if probe.trim().parse::<u64>().ok() == Some(len) {
        return Ok(());
    }
    let local_str = local
        .to_str()
        .context("non-UTF8 path for local scrcpy-server")?;
    adb.output(&["-s", serial, "push", local_str, DEVICE_SERVER_PATH])
        .await
        .context("failed to push scrcpy-server to device")?;
    Ok(())
}

pub async fn start_scrcpy(adb: &Adb, serial: &str, config: ScrcpyConfig) -> Result<ScrcpySession> {
    let (server_path, server_len) = ensure_server_binary().await?;
    start_scrcpy_with_binary(adb, serial, config, &server_path, server_len).await
}

pub async fn start_scrcpy_with_binary(
    adb: &Adb,
    serial: &str,
    config: ScrcpyConfig,
    server_path: &Path,
    server_len: u64,
) -> Result<ScrcpySession> {
    push_server_if_needed(adb, serial, server_path, server_len).await?;

    let scid: u32 = rand::thread_rng().gen_range(1..=0x7fff_ffff);
    let port = allocate_forward(adb, serial, scid).await?;
    let cmd = build_server_command(scid, &config);
    let mut child = Command::new(adb.path())
        .args(["-s", serial, "shell", &cmd])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .context("failed to spawn scrcpy-server via adb")?;

    let stderr_tail = Arc::new(Mutex::new(std::collections::VecDeque::<String>::new()));
    if let Some(stderr) = child.stderr.take() {
        let tail = Arc::clone(&stderr_tail);
        let brand = adb
            .shell(serial, "getprop ro.product.brand")
            .await
            .unwrap_or_default()
            .trim()
            .to_owned();
        tokio::spawn(async move {
            let mut lines = tokio::io::BufReader::new(stderr).lines();
            let mut warned_inject = false;
            while let Ok(Some(line)) = lines.next_line().await {
                tracing::debug!(target: "scrcpy", "{line}");
                if !warned_inject && crate::adapt::is_injection_failure_log(&line) {
                    warned_inject = true;
                    let hint = crate::adapt::rom_input_hint(&brand);
                    tracing::warn!("scrcpy input injection error detected: {line}. {hint}");
                    eprintln!("Warning: input injection may be blocked on this ROM. {hint}");
                }
                let mut guard = tail.lock().await;
                if guard.len() >= 8 {
                    guard.pop_front();
                }
                guard.push_back(line);
            }
        });
    }

    let mut guard = ScrcpyGuard {
        adb: adb.clone(),
        serial: serial.to_owned(),
        port: Some(port),
        scid,
        child: Some(child),
        control: None,
        woke_display: false,
        power_snapshot: None,
    };

    let addr = format!("127.0.0.1:{port}");
    let deadline = Instant::now() + Duration::from_secs(10);
    let connected = loop {
        if let Some(child) = guard.child.as_mut() {
            if let Ok(Some(status)) = child.try_wait() {
                tokio::time::sleep(Duration::from_millis(50)).await;
                let tail = stderr_tail
                    .lock()
                    .await
                    .iter()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("\n");
                guard.cleanup().await;
                bail!("scrcpy-server exited prematurely with {status}: {tail}");
            }
        }
        let attempt = async {
            // scrcpy v5.1 tunnel_forward accepts sockets in strict order: video -> audio -> control.
            let mut video = TcpStream::connect(&addr).await?;
            let mut audio = if config.phone_audio {
                Some(TcpStream::connect(&addr).await?)
            } else {
                None
            };
            let control = TcpStream::connect(&addr).await?;
            let _ = video.set_nodelay(true);
            let _ = control.set_nodelay(true);
            let handshake =
                tokio::time::timeout(Duration::from_secs(1), read_handshake(&mut video))
                    .await
                    .context("scrcpy handshake read timed out")??;
            if let Some(a) = audio.as_mut() {
                let _ = a.set_nodelay(true);
                let codec = tokio::time::timeout(
                    Duration::from_secs(1),
                    self::audio::read_audio_codec_id(a),
                )
                .await
                .context("scrcpy audio codec read timed out")??;
                if codec == self::audio::CODEC_OPUS {
                    tracing::info!("scrcpy phone audio enabled (opus 48kHz)");
                } else {
                    tracing::warn!(
                        "scrcpy phone audio unavailable on device (codec={:?}); continuing without phone audio",
                        codec
                    );
                    audio = None;
                }
            }
            Ok::<_, anyhow::Error>((video, audio, control, handshake))
        }
        .await;

        match attempt {
            Ok(v) => break v,
            Err(e) => {
                if Instant::now() >= deadline {
                    guard.cleanup().await;
                    bail!("scrcpy-server handshake timed out after 10s: {e}");
                }
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        }
    };

    let (video, audio, control_stream, handshake) = connected;
    tracing::info!(
        "connected scrcpy-server on {} (device='{}', scid={scid}, port={port})",
        serial,
        handshake.device_name
    );
    let (read_half, write_half) = control_stream.into_split();
    let control = ControlHandle::new(read_half, write_half, true);
    guard.control = Some(control.clone());
    Ok(ScrcpySession {
        guard,
        handshake,
        video,
        audio,
        control,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn socket_name_and_server_command() {
        assert_eq!(socket_name(1), "scrcpy_00000001");
        assert_eq!(socket_name(0x7fff_ffff), "scrcpy_7fffffff");
        let cmd = build_server_command(0x1234_abcd, &ScrcpyConfig::default());
        assert!(cmd.contains("com.genymobile.scrcpy.Server 5.1"));
        assert!(cmd.contains("cleanup=false"));
        assert!(cmd.contains("audio=false"));
        assert!(cmd.contains("video_codec=h264"));
        assert!(cmd.contains("send_dummy_byte=true"));
        assert!(cmd.contains("scid=1234abcd"));
    }
}
