use std::process::ExitCode;

use clap::Parser;
use futures_util::future::join_all;
use serde_json::json;
use skyphone::adb::{emulator_hint_text, Adb};
use skyphone::auth::{default_auth_file, import_codex, login_browser, OAuthConfig};
use skyphone::cli::{Cli, Command};
use skyphone::mcp::{serve_stdio, McpContext};
use skyphone::reconnect::{ConnectionKind, ReconnectPolicy, StreamTier};
use skyphone::scrcpy::ScrcpyConfig;
use skyphone::session::SessionRegistry;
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
    // MCP uses stdout exclusively for JSON-RPC; route tracing to stderr when `mcp` is invoked.
    let is_mcp = std::env::args().any(|a| a == "mcp");
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .compact();
    if is_mcp {
        subscriber.with_writer(std::io::stderr).init();
    } else {
        subscriber.init();
    }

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
    phone_audio: bool,
) -> ScrcpyConfig {
    let tier = StreamTier::default_for(ConnectionKind::from_serial(serial));
    ScrcpyConfig {
        max_long_edge,
        fps: fps.unwrap_or(tier.fps),
        bitrate: bitrate.unwrap_or(tier.bitrate),
        display_id,
        video_codec,
        phone_audio,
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
        Command::Mcp(args) => {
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
            serve_stdio(ctx).await
        }
        Command::Open(args) => {
            #[cfg(feature = "ios")]
            if let Some(want) = args.device.as_deref() {
                let ios_devices = skyphone::ios::discover_all_devices().await;
                if let Some(dev) = ios_devices.into_iter().find(|d| d.udid == want) {
                    let adapter = skyphone::ios::IosAdapter::for_device(
                        dev,
                        std::sync::Arc::new(skyphone::ios::CliIosTransport::from_env()),
                    );
                    let msg =
                        skyphone::adapter::DeviceAdapter::launch_app(&adapter, &args.app).await?;
                    println!("{msg}");
                    return Ok(());
                }
            }
            let adb = Adb::discover(cli.adb.as_deref())?;
            let serial = adb.select_serial(args.device.as_deref()).await?;
            let msg = skyphone::apps::launch_app(&adb, &serial, &args.app).await?;
            println!("{msg}");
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
            let want_android = !matches!(args.platform, skyphone::cli::DevicePlatform::Ios);
            let want_ios = !matches!(args.platform, skyphone::cli::DevicePlatform::Android);
            let mut devices = Vec::new();
            let mut displays_json = Vec::new();
            let mut adb_error = None;
            if want_android {
                match Adb::discover(cli.adb.as_deref()) {
                    Ok(adb) => match adb.list_devices(args.max_long_edge).await {
                        Ok(list) => {
                            if args.displays {
                                for d in &list {
                                    let displays = adb.list_displays(&d.serial).await?;
                                    displays_json.push(json!({
                                        "serial": d.serial,
                                        "displays": displays,
                                    }));
                                }
                            }
                            devices = list;
                        }
                        Err(e) => adb_error = Some(e),
                    },
                    Err(e) => adb_error = Some(e),
                }
            }

            #[cfg(feature = "ios")]
            let ios_devices = if want_ios {
                skyphone::ios::discover_all_devices().await
            } else {
                Vec::new()
            };
            #[cfg(not(feature = "ios"))]
            let ios_devices: Vec<()> = if want_ios {
                let _ = args.max_long_edge;
                Vec::new()
            } else {
                Vec::new()
            };

            if args.json {
                let mut out = Vec::new();
                if args.displays {
                    out.extend(displays_json);
                } else {
                    for d in &devices {
                        out.push(serde_json::to_value(d)?);
                    }
                }
                #[cfg(feature = "ios")]
                for d in &ios_devices {
                    let (sw, sh) = d.stream_size(args.max_long_edge);
                    let (pt_w, pt_h) = d.screen_geometry().oriented_points();
                    out.push(json!({
                        "serial": d.udid,
                        "platform": "ios",
                        "brand": "Apple",
                        "name": d.name,
                        "model": d.model,
                        "ios_version": d.ios_version,
                        "connection": d.connection,
                        "is_simulator": d.is_simulator,
                        "pairing_state": d.pairing_state,
                        "physical_width": d.width,
                        "physical_height": d.height,
                        "points_width": pt_w,
                        "points_height": pt_h,
                        "scale": d.scale,
                        "stream_width": sw,
                        "stream_height": sh,
                    }));
                }
                #[cfg(not(feature = "ios"))]
                let _ = &ios_devices;
                println!("{}", serde_json::to_string_pretty(&out)?);
                return Ok(());
            }

            if devices.is_empty() && ios_devices.is_empty() {
                if let Some(e) = adb_error {
                    if !want_ios {
                        return Err(e);
                    }
                    #[cfg(not(feature = "ios"))]
                    return Err(e);
                }
                if want_android {
                    println!(
                        "No online Android devices found. Connect a device and check `adb devices -l`."
                    );
                    println!("{}", emulator_hint_text());
                }
                if want_ios {
                    println!(
                        "No booted iOS simulators or paired physical iPhones found. \
                         Boot one with `xcrun simctl boot <udid>` or pair an iPhone in Xcode."
                    );
                }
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

            #[cfg(feature = "ios")]
            for d in &ios_devices {
                let (sw, sh) = d.stream_size(args.max_long_edge);
                let (pt_w, pt_h) = d.screen_geometry().oriented_points();
                println!(
                    "{}  Apple {} \"{}\" (iOS {}) [{}]",
                    d.udid, d.model, d.name, d.ios_version, d.connection
                );
                println!(
                    "  physical={}x{}  points={}x{}  scale={}x  stream={}x{}  pairing={}",
                    d.width,
                    d.height,
                    pt_w,
                    pt_h,
                    d.scale,
                    sw,
                    sh,
                    d.pairing_state.as_deref().unwrap_or("unknown")
                );
            }
            Ok(())
        }
        Command::Run(args) => {
            #[cfg(feature = "ios")]
            {
                if args.ios {
                    return run_ios_cli(args, auth_file, &cli.sd_url, None).await;
                }
                let requested = args.device.as_ref().and_then(|l| l.first());
                if let Some(want) = requested {
                    let ios_devices = skyphone::ios::discover_all_devices().await;
                    if ios_devices.iter().any(|d| d.udid == *want) {
                        return run_ios_cli(args, auth_file, &cli.sd_url, Some(ios_devices)).await;
                    }
                } else if Adb::discover(cli.adb.as_deref()).is_err() {
                    let ios_devices = skyphone::ios::discover_all_devices().await;
                    if !ios_devices.is_empty() {
                        return run_ios_cli(args, auth_file, &cli.sd_url, Some(ios_devices)).await;
                    }
                }
            }
            #[cfg(not(feature = "ios"))]
            if args.ios {
                anyhow::bail!("iOS support requires building skyphone with `--features ios`");
            }
            let adb = Adb::discover(cli.adb.as_deref())?;
            let serials = match &args.device {
                Some(list) if !list.is_empty() => {
                    for s in list {
                        adb.select_serial(Some(s)).await?;
                    }
                    list.clone()
                }
                _ => vec![adb.select_serial(None).await?],
            };
            if args.dry_run {
                let results = join_all(serials.iter().map(|serial| {
                    let cfg = scrcpy_config_for_serial(
                        serial,
                        args.max_long_edge,
                        args.fps,
                        args.bitrate,
                        args.display,
                        args.video_codec,
                        args.phone_audio,
                    );
                    dry_run_device(&adb, serial, cfg, args.dry_run_secs)
                }))
                .await;
                for res in results {
                    let report = res?;
                    println!("{}", serde_json::to_string(&report)?);
                }
                return Ok(());
            }
            let has_text = args.text.is_some();
            let voice = args.voice || (!has_text && !args.once && serials.len() == 1);
            if serials.len() > 1 && args.voice {
                eprintln!("Note: microphone voice is enabled only on the first device in multi-device mode.");
            }
            let policy = args.reconnect_policy.unwrap_or(if args.once {
                ReconnectPolicy::Never
            } else {
                ReconnectPolicy::Always
            });
            let tasks = serials.iter().enumerate().map(|(idx, serial)| {
                let scrcpy = scrcpy_config_for_serial(
                    serial,
                    args.max_long_edge,
                    args.fps,
                    args.bitrate,
                    args.display,
                    args.video_codec,
                    args.phone_audio,
                );
                let text = if serials.len() > 1 {
                    args.text.clone().map(|t| format!("[Device {serial}] {t}"))
                } else {
                    args.text.clone()
                };
                run_session(SessionOptions {
                    adb: adb.clone(),
                    serial: serial.clone(),
                    scrcpy,
                    platform: args.platform.clone(),
                    reasoning: args.reasoning.as_str().to_owned(),
                    text,
                    voice: voice && idx == 0,
                    interactive_stdin: !args.once && serials.len() == 1,
                    sd_url: cli.sd_url.clone(),
                    auth_file: auth_file.clone(),
                    action_log: None,
                    secure_hint: args.secure_hint,
                    restore_clipboard: !args.no_clipboard_restore,
                    once: args.once,
                    max_duration: args.max_duration,
                    reconnect_policy: policy,
                    max_retries: args.max_retries,
                    adaptive_bitrate: !args.no_adaptive_bitrate,
                    codec_fallback: !args.no_codec_fallback,
                    uiautomator: args.uiautomator,
                    phone_audio: args.phone_audio,
                    instruction_rx: None,
                    stop_rx: None,
                    shared_control: None,
                    shared_geometry: None,
                })
            });
            let summaries = join_all(tasks).await;
            for summary in summaries {
                let summary = summary?;
                println!(
                    "Session ended ({}): {} frames, {} actions.",
                    summary.stop_reason, summary.frames_received, summary.actions_executed
                );
            }
            Ok(())
        }
        Command::Serve(args) => {
            let adb = Adb::discover(cli.adb.as_deref())?;
            skyphone::serve::serve(adb, args, auth_file, cli.sd_url).await
        }
    }
}

#[cfg(feature = "ios")]
async fn run_ios_cli(
    args: skyphone::cli::RunArgs,
    auth_file: std::path::PathBuf,
    sd_url: &str,
    pre_discovered: Option<Vec<skyphone::ios::IosDevice>>,
) -> anyhow::Result<()> {
    use skyphone::ios::session::{dry_run_ios, run_ios_session, IosSessionOptions};

    let devices = match pre_discovered {
        Some(list) => list,
        None => skyphone::ios::discover_all_devices().await,
    };
    if devices.is_empty() {
        anyhow::bail!(
            "no booted iOS simulators or paired physical iPhones found \
             (`xcrun simctl boot <udid>` or pair in Xcode Devices and Simulators)"
        );
    }
    let requested: Vec<String> = match &args.device {
        Some(list) if !list.is_empty() => list.clone(),
        _ if devices.len() == 1 => vec![devices[0].udid.clone()],
        _ => anyhow::bail!(
            "multiple iOS devices online: {}. Pass `--device <udid>` to choose one.",
            devices
                .iter()
                .map(|d| d.udid.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    };
    let wda_url = args
        .wda_url
        .unwrap_or_else(skyphone::ios::discovery::default_wda_url);
    let has_text = args.text.is_some();
    let tasks = requested.into_iter().map(|udid| {
        let dev = devices
            .iter()
            .find(|d| d.udid == udid)
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("iOS device '{udid}' is not online"));
        let dev = dev?;
        let opts = IosSessionOptions {
            udid: dev.udid,
            is_simulator: dev.is_simulator,
            device_name: format!("{} ({})", dev.name, dev.model),
            wda_url: wda_url.clone(),
            mjpeg_url: None,
            max_long_edge: args.max_long_edge,
            fps: args.fps.unwrap_or(15),
            bitrate: args.bitrate.unwrap_or(2_000_000),
            platform: args.platform.clone(),
            reasoning: args.reasoning.as_str().to_owned(),
            text: args.text.clone(),
            voice: args.voice || (!has_text && !args.once && !args.dry_run),
            interactive_stdin: !args.once && !args.dry_run,
            sd_url: sd_url.to_owned(),
            auth_file: auth_file.clone(),
            action_log: None,
            once: args.once,
            max_duration: args.max_duration,
        };
        Ok::<_, anyhow::Error>(opts)
    });
    let opts_list: Vec<IosSessionOptions> = tasks.collect::<anyhow::Result<_>>()?;
    if args.dry_run {
        let results = join_all(opts_list.iter().map(|o| dry_run_ios(o, args.dry_run_secs))).await;
        for res in results {
            println!("{}", serde_json::to_string(&res?)?);
        }
        return Ok(());
    }
    let summaries = join_all(opts_list.into_iter().map(run_ios_session)).await;
    for summary in summaries {
        let s = summary?;
        println!(
            "iOS session ended ({}): {} frames, {} actions, source={}, avg_capture={:.1}ms, avg_encode={:.1}ms.",
            s.base.stop_reason,
            s.base.frames_received,
            s.base.actions_executed,
            s.metrics.source,
            s.metrics.avg_capture_ms(),
            s.metrics.avg_encode_ms()
        );
    }
    Ok(())
}
