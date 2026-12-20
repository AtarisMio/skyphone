use std::net::SocketAddr;
use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(
    name = "skyphone",
    version,
    about = "Control any Android phone or emulator in real time with voice or text"
)]
pub struct Cli {
    /// Path to auth JSON (overrides ~/.skyphone/auth.json)
    #[arg(long, global = true, env = "SKYPHONE_AUTH_FILE")]
    pub auth_file: Option<PathBuf>,

    /// Path to adb executable (falls back to PATH, SKYPHONE_ADB, then MuMu tools)
    #[arg(long, global = true, env = "SKYPHONE_ADB_OVERRIDE")]
    pub adb: Option<PathBuf>,

    /// Skydive realtime endpoint URL
    #[arg(
        long,
        global = true,
        env = "SKYPHONE_SD_URL",
        default_value = "https://chatgpt.com/realtime/sd",
        hide = true
    )]
    pub sd_url: String,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Sign in with ChatGPT via browser OAuth PKCE or import Codex credentials
    Login(LoginArgs),
    /// List connected Android devices and their streaming resolutions
    Devices(DevicesArgs),
    /// Start a real-time voice/text control session
    Run(RunArgs),
    /// Run a local HTTP API that submits text tasks and returns action logs
    Serve(ServeArgs),
}

#[derive(Debug, clap::Args)]
pub struct LoginArgs {
    /// Import existing Codex CLI credentials instead of opening a browser
    #[arg(long, num_args = 0..=1, default_missing_value = "-")]
    pub import_codex: Option<PathBuf>,

    /// OAuth authorization endpoint
    #[arg(
        long,
        default_value = "https://auth.openai.com/oauth/authorize",
        hide = true
    )]
    pub authorize_url: String,

    /// OAuth token endpoint
    #[arg(
        long,
        default_value = "https://auth.openai.com/oauth/token",
        hide = true
    )]
    pub token_url: String,

    /// Local OAuth callback port
    #[arg(long, default_value_t = 1455, hide = true)]
    pub callback_port: u16,
}

#[derive(Debug, clap::Args)]
pub struct DevicesArgs {
    /// Target long edge in pixels for the video stream
    #[arg(long, default_value_t = 1056)]
    pub max_long_edge: u32,

    /// Output device information as JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ReasoningEffort {
    Low,
    Medium,
    High,
    Xhigh,
}

impl ReasoningEffort {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Xhigh => "xhigh",
        }
    }
}

#[derive(Debug, clap::Args)]
pub struct RunArgs {
    /// Device serial (auto-selected when exactly one device is online)
    #[arg(long, short = 'd')]
    pub device: Option<String>,

    /// Text instruction to send once the session is ready
    #[arg(long)]
    pub text: Option<String>,

    /// Capture microphone audio and stream Opus at 48 kHz
    #[arg(long)]
    pub voice: bool,

    /// Target long edge in pixels for the video stream
    #[arg(long, default_value_t = 1056)]
    pub max_long_edge: u32,

    /// Maximum video frame rate
    #[arg(long, default_value_t = 20)]
    pub fps: u32,

    /// H.264 video bitrate in bits per second
    #[arg(long, default_value_t = 3_000_000)]
    pub bitrate: u32,

    /// Model reasoning effort
    #[arg(long, value_enum, default_value_t = ReasoningEffort::Low)]
    pub reasoning: ReasoningEffort,

    /// Computer platform reported to Skydive (must be macos or windows)
    #[arg(long, value_parser = ["macos", "windows"], default_value = "macos", hide = true)]
    pub platform: String,

    /// Connect to the phone's scrcpy stream, measure FPS, and exit without contacting OpenAI
    #[arg(long)]
    pub dry_run: bool,

    /// Duration of a --dry-run capture in seconds
    #[arg(long, default_value_t = 3.0)]
    pub dry_run_secs: f64,

    /// Warn when the video stream looks blank/FLAG_SECURE (pass `--secure-hint false` to disable)
    #[arg(long, num_args = 0..=1, default_value_t = true, default_missing_value = "true")]
    pub secure_hint: bool,

    /// Do not restore the previous device clipboard after non-ASCII paste
    #[arg(long)]
    pub no_clipboard_restore: bool,
}

#[derive(Debug, clap::Args)]
pub struct ServeArgs {
    /// Address to bind the local HTTP API
    #[arg(long, default_value = "127.0.0.1:8787")]
    pub addr: SocketAddr,

    /// Device serial (auto-selected when exactly one device is online)
    #[arg(long, short = 'd')]
    pub device: Option<String>,

    /// Target long edge in pixels for the video stream
    #[arg(long, default_value_t = 1056)]
    pub max_long_edge: u32,

    /// Maximum video frame rate
    #[arg(long, default_value_t = 20)]
    pub fps: u32,

    /// H.264 video bitrate in bits per second
    #[arg(long, default_value_t = 3_000_000)]
    pub bitrate: u32,

    /// Model reasoning effort
    #[arg(long, value_enum, default_value_t = ReasoningEffort::Low)]
    pub reasoning: ReasoningEffort,

    /// Warn when the video stream looks blank/FLAG_SECURE
    #[arg(long, num_args = 0..=1, default_value_t = true, default_missing_value = "true")]
    pub secure_hint: bool,

    /// Do not restore the previous device clipboard after non-ASCII paste
    #[arg(long)]
    pub no_clipboard_restore: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_login_devices_run_and_serve_flags() {
        let cli = Cli::try_parse_from(["skyphone", "login", "--import-codex"]).unwrap();
        assert!(matches!(
            cli.command,
            Command::Login(LoginArgs {
                import_codex: Some(_),
                ..
            })
        ));

        let cli = Cli::try_parse_from([
            "skyphone",
            "--auth-file",
            "/tmp/custom-auth.json",
            "run",
            "--device",
            "cd198c0",
            "--text",
            "open settings",
            "--voice",
            "--max-long-edge",
            "1056",
            "--fps",
            "20",
            "--bitrate",
            "3000000",
            "--reasoning",
            "xhigh",
        ])
        .unwrap();
        assert_eq!(cli.auth_file, Some(PathBuf::from("/tmp/custom-auth.json")));
        match cli.command {
            Command::Run(r) => {
                assert_eq!(r.device.as_deref(), Some("cd198c0"));
                assert_eq!(r.text.as_deref(), Some("open settings"));
                assert!(r.voice);
                assert_eq!(r.max_long_edge, 1056);
                assert_eq!(r.fps, 20);
                assert_eq!(r.bitrate, 3_000_000);
                assert_eq!(r.reasoning, ReasoningEffort::Xhigh);
            }
            _ => panic!("expected run"),
        }

        for r in ["low", "medium", "high", "xhigh"] {
            assert!(ReasoningEffort::from_str(r, false).is_ok());
        }
        assert!(ReasoningEffort::from_str("ultra", false).is_err());

        let cli = Cli::try_parse_from(["skyphone", "serve", "--addr", "127.0.0.1:8787"]).unwrap();
        assert!(matches!(cli.command, Command::Serve(_)));

        let cli = Cli::try_parse_from([
            "skyphone",
            "run",
            "--secure-hint",
            "false",
            "--no-clipboard-restore",
        ])
        .unwrap();
        match cli.command {
            Command::Run(r) => {
                assert!(!r.secure_hint);
                assert!(r.no_clipboard_restore);
            }
            _ => panic!("expected run"),
        }
    }
}
