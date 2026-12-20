use std::process::ExitCode;

use anyhow::{bail, Context};
use clap::Parser;
use serde_json::json;
use skyphone::adb::{emulator_hint_text, Adb};
use skyphone::auth::{
    default_auth_file, default_codex_auth_file, existing_codex_auth_file, format_login_success,
    format_status, import_codex, inspect_status, login_browser, login_manual, logout_credentials,
    now_unix_secs, require_sign_in, skyphone_auth_dir, LogoutOutcome, OAuthConfig,
};
use skyphone::cli::{Cli, Command, McpCommand, SkillCommand};
use skyphone::daemon::DaemonRegistry;
use skyphone::doctor::{print_human_report, run_doctor, DoctorOptions};
use skyphone::mcp::{serve_stdio, McpContext};
use skyphone::mcp_install::{install_mcp, render_snippet, McpInstallOutcome};
use skyphone::scrcpy::ScrcpyConfig;
use skyphone::session::SessionRegistry;
use skyphone::skill::{install_skill, print_install_entries, SKILL_MD};
use skyphone::skydive::run_nav_action;
use skyphone::up::{run_foreground_sessions, run_up};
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
    // MCP stdio and machine-readable --json/--print outputs must keep stdout free of log lines.
    let machine_stdout = std::env::args().any(|a| a == "mcp" || a == "--json" || a == "--print");
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .compact();
    if machine_stdout {
        subscriber.with_writer(std::io::stderr).init();
    } else {
        subscriber.init();
    }

    let cli = Cli::parse();
    match dispatch(cli).await {
        Ok(code) => code,
        Err(e) => {
            eprintln!("Error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

async fn dispatch(cli: Cli) -> anyhow::Result<ExitCode> {
    let auth_file = match cli.auth_file {
        Some(p) => p,
        None => default_auth_file()?,
    };
    match cli.command {
        Command::Login(args) => {
            let now = now_unix_secs();
            if args.status {
                let status = inspect_status(&auth_file, now);
                let codex = existing_codex_auth_file();
                println!(
                    "{}",
                    format_status(&auth_file, &status, now, codex.as_deref())
                );
                return Ok(if status.is_active() {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                });
            }
            if let Some(src) = args.import_codex {
                let explicit = (!src.as_os_str().is_empty() && src.as_os_str() != "-")
                    .then_some(src.as_path());
                let src_display = explicit
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(default_codex_auth_file);
                let creds = import_codex(explicit, &auth_file).await?;
                println!(
                    "{}",
                    format_login_success(
                        &auth_file,
                        &creds,
                        now_unix_secs(),
                        &format!("Imported Codex credentials from {}.", src_display.display()),
                    )
                );
                return Ok(ExitCode::SUCCESS);
            }
            if !args.force {
                let status = inspect_status(&auth_file, now);
                if status.is_fresh() {
                    let codex = existing_codex_auth_file();
                    println!(
                        "{}",
                        format_status(&auth_file, &status, now, codex.as_deref())
                    );
                    println!(
                        "\nAlready signed in. Pass `--force` to sign in again (or run `skyphone logout` first)."
                    );
                    return Ok(ExitCode::SUCCESS);
                }
            }
            let cfg = OAuthConfig {
                authorize_url: args.authorize_url,
                token_url: args.token_url,
                callback_port: args.callback_port,
            };
            let creds = if args.manual {
                login_manual(&auth_file, &cfg).await?
            } else {
                login_browser(&auth_file, &cfg).await?
            };
            println!(
                "{}",
                format_login_success(
                    &auth_file,
                    &creds,
                    now_unix_secs(),
                    "Signed in to skyphone."
                )
            );
        }
        Command::Logout => {
            let skyphone_dir = skyphone_auth_dir()?;
            match logout_credentials(&auth_file, &skyphone_dir)? {
                LogoutOutcome::Removed(path) => {
                    println!("Signed out. Removed {}.", path.display());
                }
                LogoutOutcome::NotLoggedIn(path) => {
                    println!("Not signed in (no credentials at {}).", path.display());
                }
                LogoutOutcome::RefusedExternal(path) => {
                    anyhow::bail!(
                        "Refusing to delete external auth file {}. `skyphone logout` only removes files inside {}; delete it manually if you no longer need it.",
                        path.display(),
                        skyphone_dir.display()
                    );
                }
            }
        }
        Command::Mcp(args) => {
            if let Some(McpCommand::Install(install)) = args.command {
                if install.print {
                    print!("{}", render_snippet(install.agent));
                    return Ok(ExitCode::SUCCESS);
                }
                let home = std::env::home_dir().context("could not determine home directory")?;
                let res = install_mcp(install.agent, &home, install.dir.as_deref())?;
                match res.outcome {
                    McpInstallOutcome::Installed => {
                        println!("Installed skyphone MCP config: {}", res.target.display());
                    }
                    McpInstallOutcome::Updated => {
                        println!("Updated skyphone MCP config: {}", res.target.display());
                        if let Some(bak) = res.backup {
                            println!("Backup saved to: {}", bak.display());
                        }
                    }
                    McpInstallOutcome::SkippedExists => {
                        println!(
                            "skyphone MCP server already configured in {} (skipped).",
                            res.target.display()
                        );
                    }
                }
                return Ok(ExitCode::SUCCESS);
            }
            if let Err(err) = require_sign_in(&auth_file) {
                eprintln!("{err:#}");
                return Ok(ExitCode::SUCCESS);
            }
            let adb = Adb::discover(cli.adb.as_deref())?;
            let ctx = McpContext {
                adb,
                registry: SessionRegistry::new(),
                auth_file,
                sd_url: cli.sd_url,
                default_scrcpy: ScrcpyConfig {
                    phone_audio: args.phone_audio,
                    ..Default::default()
                },
                default_uiautomator: args.uiautomator,
            };
            serve_stdio(ctx).await?;
        }
        Command::Open(args) => {
            let adb = Adb::discover(cli.adb.as_deref())?;
            let serial = adb.select_serial(args.device.as_deref()).await?;
            let msg = skyphone::apps::launch_app(&adb, &serial, &args.app).await?;
            println!("{msg}");
        }
        Command::Pair(args) => {
            let adb = Adb::discover(cli.adb.as_deref())?;
            pair_and_optionally_connect(&adb, &args.endpoint, args.code, args.connect.as_deref())
                .await?;
        }
        Command::Connect(args) => {
            let adb = Adb::discover(cli.adb.as_deref())?;
            connect_target(&adb, &args.target).await?;
        }
        Command::Nav(args) => {
            let adb = Adb::discover(cli.adb.as_deref())?;
            let serial = adb.select_serial(args.device.as_deref()).await?;
            run_nav_action(&adb, &serial, args.display, args.action, args.gesture).await?;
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
                return Ok(ExitCode::SUCCESS);
            }
            if devices.is_empty() {
                println!(
                    "No online Android devices found. Connect a device and check `adb devices -l`."
                );
                println!("{}", emulator_hint_text());
                return Ok(ExitCode::SUCCESS);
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
        }
        Command::Run(args) => {
            if !args.dry_run {
                require_sign_in(&auth_file)?;
            }
            let adb = Adb::discover(cli.adb.as_deref())?;
            run_foreground_sessions(adb, &args, auth_file, cli.sd_url).await?;
        }
        Command::Serve(args) => {
            require_sign_in(&auth_file)?;
            let adb = Adb::discover(cli.adb.as_deref())?;
            skyphone::serve::serve(adb, args, auth_file, cli.sd_url).await?;
        }
        Command::Doctor(args) => {
            let opts =
                DoctorOptions::from_env(auth_file, cli.adb, args.device, args.prefetch, args.fix)?;
            let report = run_doctor(&opts).await;
            if args.json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                print_human_report(&report);
            }
            return Ok(if report.has_failures() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            });
        }
        Command::Up(args) => {
            run_up(&args, &auth_file, cli.adb.as_deref(), &cli.sd_url).await?;
        }
        Command::Status(args) => {
            let reg = DaemonRegistry::default_dir()?;
            let sessions = reg.list(args.device.as_deref());
            if args.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({ "sessions": sessions }))?
                );
                return Ok(ExitCode::SUCCESS);
            }
            if sessions.is_empty() {
                println!("No background skyphone sessions running.");
                return Ok(ExitCode::SUCCESS);
            }
            for s in sessions {
                let state = if s.running { "running" } else { "exited" };
                let mode = if s.voice {
                    "voice"
                } else if s.text.is_some() {
                    "text"
                } else {
                    "idle"
                };
                println!("{}  pid={}  {}  mode={}", s.serial, s.pid, state, mode);
                println!("  log: {}", s.log_path.display());
                if let Some(tail) = s.log_tail.as_deref().filter(|t| !t.is_empty()) {
                    for line in tail
                        .lines()
                        .rev()
                        .take(2)
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                    {
                        println!("  | {line}");
                    }
                }
            }
        }
        Command::Stop(args) => {
            let reg = DaemonRegistry::default_dir()?;
            let report = reg.stop(args.device.as_deref(), args.all);
            if args.device.is_some()
                && report.stopped.is_empty()
                && report.stale_cleaned.is_empty()
                && report.still_running.is_empty()
            {
                bail!(
                    "no background skyphone session found for device '{}'",
                    args.device.as_deref().unwrap_or_default()
                );
            }
            for serial in &report.stopped {
                println!("Stopped background session for {serial}");
            }
            for serial in &report.stale_cleaned {
                println!("Cleaned up stale pid file for {serial} (process already exited)");
            }
            for serial in &report.still_running {
                eprintln!("Session for {serial} is still shutting down; check `skyphone status`");
            }
            if report.stopped.is_empty()
                && report.stale_cleaned.is_empty()
                && report.still_running.is_empty()
            {
                println!("No background skyphone sessions to stop.");
            }
        }
        Command::Skill(args) => match args.command {
            SkillCommand::Install(install) => {
                if install.print {
                    print!("{SKILL_MD}");
                    return Ok(ExitCode::SUCCESS);
                }
                let home = std::env::home_dir().context("could not determine home directory")?;
                let entries =
                    install_skill(install.agent, &home, install.dir.as_deref(), install.force)?;
                print_install_entries(&entries);
            }
        },
    }
    Ok(ExitCode::SUCCESS)
}
