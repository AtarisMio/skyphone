use std::process::ExitCode;

use clap::Parser;
use skyphone::adb::Adb;
use skyphone::auth::{default_auth_file, import_codex, login_browser, OAuthConfig};
use skyphone::cli::{Cli, Command};
use skyphone::scrcpy::ScrcpyConfig;
use skyphone::skydive::{dry_run_device, run_session, SessionOptions};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> ExitCode {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("skyphone=info,warn"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .compact()
        .init();

    let cli = Cli::parse();
    match dispatch(cli).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

async fn dispatch(cli: Cli) -> anyhow::Result<()> {
    let auth_file = match cli.auth_file {
        Some(p) => p,
        None => default_auth_file()?,
    };
    match cli.command {
        Command::Login(args) => {
            let creds = if let Some(src) = args.import_codex {
                let explicit = (!src.as_os_str().is_empty() && src.as_os_str() != "-")
                    .then_some(src.as_path());
                import_codex(explicit, &auth_file).await?
            } else {
                let cfg = OAuthConfig {
                    authorize_url: args.authorize_url,
                    token_url: args.token_url,
                    callback_port: args.callback_port,
                };
                login_browser(&auth_file, &cfg).await?
            };
            println!(
                "Signed in. Credentials saved to {} (account_id={}, plan={}).",
                auth_file.display(),
                creds.account_id,
                creds.plan_type.as_deref().unwrap_or("unknown")
            );
            Ok(())
        }
        Command::Devices(args) => {
            let adb = Adb::discover(cli.adb.as_deref())?;
            let devices = adb.list_devices(args.max_long_edge).await?;
            if args.json {
                println!("{}", serde_json::to_string_pretty(&devices)?);
                return Ok(());
            }
            if devices.is_empty() {
                println!(
                    "No online Android devices found. Connect a device and check `adb devices -l`."
                );
                return Ok(());
            }
            for d in devices {
                let phys = d
                    .size
                    .physical
                    .map(|(w, h)| format!("{w}x{h}"))
                    .unwrap_or_else(|| "unknown".into());
                let over = d
                    .size
                    .override_size
                    .map(|(w, h)| format!("{w}x{h}"))
                    .unwrap_or_else(|| "none".into());
                let dpi = d
                    .density
                    .effective()
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "unknown".into());
                println!(
                    "{}  {} {} (Android {})",
                    d.serial, d.brand, d.model, d.android_version
                );
                println!(
                    "  physical={}  override={}  dpi={}  stream={}x{}",
                    phys, over, dpi, d.stream_width, d.stream_height
                );
            }
            Ok(())
        }
        Command::Run(args) => {
            let adb = Adb::discover(cli.adb.as_deref())?;
            let serial = adb.select_serial(args.device.as_deref()).await?;
            let scrcpy = ScrcpyConfig {
                max_long_edge: args.max_long_edge,
                fps: args.fps,
                bitrate: args.bitrate,
            };
            if args.dry_run {
                let report = dry_run_device(&adb, &serial, scrcpy, args.dry_run_secs).await?;
                println!("{}", serde_json::to_string(&report)?);
                return Ok(());
            }
            let has_text = args.text.is_some();
            let voice = args.voice || !has_text;
            let summary = run_session(SessionOptions {
                adb,
                serial,
                scrcpy,
                platform: args.platform,
                reasoning: args.reasoning.as_str().to_owned(),
                text: args.text,
                voice,
                interactive_stdin: true,
                sd_url: cli.sd_url,
                auth_file,
                action_log: None,
                secure_hint: args.secure_hint,
                restore_clipboard: !args.no_clipboard_restore,
            })
            .await?;
            println!(
                "Session ended ({}): {} frames, {} actions.",
                summary.stop_reason, summary.frames_received, summary.actions_executed
            );
            Ok(())
        }
        Command::Serve(args) => {
            let adb = Adb::discover(cli.adb.as_deref())?;
            skyphone::serve::serve(adb, args, auth_file, cli.sd_url).await
        }
    }
}
