use std::process::ExitCode;

use clap::Parser;
use serde_json::json;
use skyphone::adb::{emulator_hint_text, Adb};
use skyphone::auth::{default_auth_file, import_codex, login_browser, OAuthConfig};
use skyphone::cli::{Cli, Command};
use skyphone::reconnect::{ConnectionKind, ReconnectPolicy, StreamTier};
use skyphone::scrcpy::ScrcpyConfig;
use skyphone::skydive::{dry_run_device, run_nav_action, run_session, SessionOptions};
use skyphone::wireless::{connect_target, pair_and_optionally_connect};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> ExitCode {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        EnvFilter::new(
            "skyphone=info,webrtc=error,webrtc_ice=error,webrtc_sctp=error,webrtc_srtp=error,\
             webrtc_dtls=error,webrtc_mdns=error,webrtc_data=error,rtp=error,rtcp=error,\
             srtp=error,dtls=error,ice=error,stun=error,turn=error,interceptor=error,warn",
        )
    });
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

fn scrcpy_config_for_serial(
    serial: &str,
    max_long_edge: u32,
    fps: Option<u32>,
    bitrate: Option<u32>,
    display_id: Option<u32>,
    video_codec: skyphone::scrcpy::VideoCodec,
) -> ScrcpyConfig {
    let tier = StreamTier::default_for(ConnectionKind::from_serial(serial));
    ScrcpyConfig {
        max_long_edge,
        fps: fps.unwrap_or(tier.fps),
        bitrate: bitrate.unwrap_or(tier.bitrate),
        display_id,
        video_codec,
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
        Command::Pair(args) => {
            let adb = Adb::discover(cli.adb.as_deref())?;
            pair_and_optionally_connect(&adb, &args.endpoint, args.code, args.connect.as_deref())
                .await?;
            Ok(())
        }
        Command::Connect(args) => {
            let adb = Adb::discover(cli.adb.as_deref())?;
            connect_target(&adb, &args.target).await?;
            Ok(())
        }
        Command::Nav(args) => {
            let adb = Adb::discover(cli.adb.as_deref())?;
            let serial = adb.select_serial(args.device.as_deref()).await?;
            run_nav_action(&adb, &serial, args.display, args.action, args.gesture).await
        }
        Command::Devices(args) => {
            let adb = Adb::discover(cli.adb.as_deref())?;
            let devices = adb.list_devices(args.max_long_edge).await?;
            let mut displays_json = Vec::new();
            if args.displays {
                for d in &devices {
                    let displays = adb.list_displays(&d.serial).await?;
                    displays_json.push(json!({
                        "serial": d.serial,
                        "displays": displays,
                    }));
                }
            }
            if args.json {
                if args.displays {
                    println!("{}", serde_json::to_string_pretty(&displays_json)?);
                } else {
                    println!("{}", serde_json::to_string_pretty(&devices)?);
                }
                return Ok(());
            }
            if devices.is_empty() {
                println!(
                    "No online Android devices found. Connect a device and check `adb devices -l`."
                );
                println!("{}", emulator_hint_text());
                return Ok(());
            }
            for (idx, d) in devices.iter().enumerate() {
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
                if args.displays {
                    if let Some(entry) = displays_json.get(idx) {
                        if let Some(arr) = entry["displays"].as_array() {
                            for disp in arr {
                                println!(
                                    "  display id={} \"{}\" {}x{} dpi={} state={} default={} physical={}",
                                    disp["id"].as_u64().unwrap_or(0),
                                    disp["name"].as_str().unwrap_or(""),
                                    disp["width"].as_u64().unwrap_or(0),
                                    disp["height"].as_u64().unwrap_or(0),
                                    disp["density"].as_u64().unwrap_or(0),
                                    disp["state"].as_str().unwrap_or("UNKNOWN"),
                                    disp["is_default"].as_bool().unwrap_or(false),
                                    disp["physical_id"].as_str().unwrap_or("-"),
                                );
                            }
                        }
                    }
                }
            }
            Ok(())
        }
        Command::Run(args) => {
            let adb = Adb::discover(cli.adb.as_deref())?;
            let serial = adb.select_serial(args.device.as_deref()).await?;
            let scrcpy = scrcpy_config_for_serial(
                &serial,
                args.max_long_edge,
                args.fps,
                args.bitrate,
                args.display,
                args.video_codec,
            );
            if args.dry_run {
                let report = dry_run_device(&adb, &serial, scrcpy, args.dry_run_secs).await?;
                println!("{}", serde_json::to_string(&report)?);
                return Ok(());
            }
            let has_text = args.text.is_some();
            let voice = args.voice || (!has_text && !args.once);
            let policy = args.reconnect_policy.unwrap_or(if args.once {
                ReconnectPolicy::Never
            } else {
                ReconnectPolicy::Always
            });
            let summary = run_session(SessionOptions {
                adb,
                serial,
                scrcpy,
                platform: args.platform,
                reasoning: args.reasoning.as_str().to_owned(),
                text: args.text,
                voice,
                interactive_stdin: !args.once,
                sd_url: cli.sd_url,
                auth_file,
                action_log: None,
                secure_hint: args.secure_hint,
                restore_clipboard: !args.no_clipboard_restore,
                once: args.once,
                max_duration: args.max_duration,
                reconnect_policy: policy,
                max_retries: args.max_retries,
                adaptive_bitrate: !args.no_adaptive_bitrate,
                codec_fallback: !args.no_codec_fallback,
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
