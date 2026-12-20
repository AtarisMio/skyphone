# skyphone

Control any Android phone or emulator in real time with your voice or text — powered by ChatGPT Skydive over a zero-transcode H.264 WebRTC bridge (with H.265/HEVC capture for `--dry-run` or endpoints that negotiate H.265), with UIAutomator hybrid grounding, phone-audio uplink, MCP tools, and an experimental iOS adapter layer.

## Sign in

> **Plan requirement:** live tests show `/realtime/sd` currently requires **ChatGPT Pro / ProMax**. Plus accounts can sign in (credentials are saved with a notice), but realtime control returns **HTTP 403**.

```sh
skyphone login                   # 1. Recommended: opens your browser (or click the printed URL)
skyphone login --manual          # 2. Remote / SSH / headless: open the URL anywhere and paste the redirected localhost URL back
skyphone login --import-codex    # 3. Reuse Codex CLI login (~/.codex/auth.json, or pass a path)
```

- Credentials are saved to `~/.skyphone/auth.json` (`0600`, auto-refreshed). Override with `--auth-file <path>` or `SKYPHONE_AUTH_FILE`.
- With `--manual`, the browser will redirect to `http://localhost:1455/auth/callback?code=...&state=...` and the page may fail to load — that is expected; copy the full address-bar URL (or query) back into the terminal.
- Run `skyphone login --status` to check plan/expiry, `skyphone login --force` to switch accounts, and `skyphone logout` to remove `~/.skyphone/auth.json` (external `--auth-file` paths are never deleted).

## 15-second quickstart

Prerequisites: an Android device (or emulator) with USB debugging enabled and `adb` installed, plus a ChatGPT Pro / ProMax account.

```sh
cargo install --path .

# 1. Sign in with ChatGPT in your browser (remote: `--manual`; Codex CLI: `--import-codex`)
skyphone login

# 2. Check your device, displays, and negotiated stream resolution
skyphone devices --displays

# 3. Talk to your phone (or type instructions in the terminal)
skyphone run

# Or send a single scripted instruction and exit on completion
skyphone run --once --max-duration 60 --text "Open Settings and check battery usage"
```

Test the phone video/audio pipeline without signing in:

```sh
skyphone run --dry-run --phone-audio
```

## Use with AI Agents (Codex / Claude Code)

Install the bundled agent skill and MCP server config once, then let your coding agent diagnose and drive your phone by itself:

```sh
# 1. Install SKILL.md into existing agent roots (~/.codex, ~/.claude, ~/.agents)
#    Use `--agent codex|claude|agents`, `--force`, or `--print` as needed.
skyphone skill install

# 2. Register the skyphone MCP server (`skyphone mcp`)
#    Codex appends [mcp_servers.skyphone] to ~/.codex/config.toml (backs up to .bak);
#    Claude Code / Cursor write or merge .mcp.json in the current directory.
skyphone mcp install --agent codex
# skyphone mcp install --agent claude
# skyphone mcp install --agent cursor

# 3. Optional: check everything up front (outputs actionable `fix` commands)
skyphone doctor --json
```

After that, just ask Codex or Claude Code in natural language — for example:

> **“连上我的手机帮我打开设置”** (or *"Connect to my phone and open Settings"*)

The agent will:
1. Run `skyphone doctor --json` and follow each failing check's `fix` command (e.g. `skyphone login --import-codex` inside Codex, `skyphone connect mumu` for a running emulator, or `skyphone doctor --prefetch`).
2. Execute a single bounded task with `skyphone run --text "打开设置" --once --max-duration 60`, or use MCP tools (`list_devices`, `screenshot`, `tap_text`, `launch_app`) directly.
3. For continuous voice/interactive control, start `skyphone up --voice --daemon`, inspect it with `skyphone status`, and clean up with `skyphone stop --all` and `skyphone nav home`.

One-command launch from your own terminal (auto-imports Codex credentials when non-interactive, starts adb, auto-connects emulators, prefetches scrcpy-server, and cleans up leftovers):

```sh
skyphone up --voice                 # foreground
skyphone up --voice --daemon        # background (~/.skyphone/run/<serial>.pid + .log)
skyphone status [--json]
skyphone stop [--device <serial> | --all]
```

## Feature matrix

| Capability | Android (USB / Wireless) | Emulators (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`, experimental) |
| --- | --- | --- | --- |
| H.264 video uplink (`packetization-mode=1`) | Zero-transcode (scrcpy v5.1; Skydive `/realtime/sd`) | Zero-transcode | Simulator verified (WDA MJPEG / simctl -> OpenH264); physical via WDA |
| H.265 / HEVC capture (`--video-codec h265`) | `--dry-run` or endpoints whose SDP answer negotiates H.265 (Skydive currently H.264-only) | Yes | No |
| Any resolution / portrait / landscape / foldable multi-display | Yes (`--displays`, `--display`, auto-follow) | Yes | 3-layer mapper (@2x/@3x, portrait/landscape) |
| Touch, drag, scroll, system gestures, pinch, fling, long-press | Yes (32B multi-pointer scrcpy control) | Yes | WDA W3C Actions (simulator verified) |
| Voice input (`cpal` + Opus 48 kHz) | Yes (`--voice` / default) | Yes | Yes |
| Phone audio capture (`--phone-audio`, Android 11+) | Yes (scrcpy Opus socket, mic-mixed) | Yes | No |
| UIAutomator hybrid grounding (`--uiautomator`, `tap_text`) | Yes | Yes | No |
| Quick app launch (`skyphone open`, `computer.launch_app`) | Yes (aliases + brand camera probing) | Yes | `simctl launch` / WDA activate + aliases (设置/微信/相机/...) |
| Device discovery & wireless pairing | Yes (`adb`, `pair`, `connect`, backoff reconnect) | One-click presets | `simctl` + `devicectl` / `cfgutil` / `idevice_id` |
| MCP server (`skyphone mcp`) & multi-device sessions | Yes | Yes | Via `DeviceAdapter` |

## Architecture

```
 Microphone ──> 48kHz mono PCM ──┐
                                ├─> PCM mixer ──> Opus RTP ──┐
 Phone audio ──> scrcpy Opus ───┘                            │
                                                             ├─> WebRTC (Skydive /realtime/sd)
 DeviceAdapter (Android scrcpy / Emulator / iOS WDA)          │            │
   ├─ H.264/H.265 Annex-B ──> STAP-A / FU-A / AP RTP ─────────┘            ▼
   ├─ UIAutomator XML ──> clickable context ──> input.text.append   skydive_v1 DataChannel
   └─ Control channel <── GeometrySnapshot <── computer.commands (tap/drag/pinch/launch_app/tap_text)

 CLI / MCP stdio / HTTP serve ──> SessionRegistry (per-serial scid, port, WebRTC, stop channel)
```

- **Unified `DeviceAdapter` trait** (`src/adapter.rs`): abstracts capabilities, displays, power/lock state, screenshots, clipboard, app launch, and media/input streams across Android and iOS.
- **Zero-transcode video**: hardware MediaCodec encodes once on the phone; `skyphone` packetizes Annex-B directly into RTP with near-zero CPU, debounced PLI/FIR keyframe resets, and standalone-decodable IDR keepalive.
- **Multi-device concurrency**: every session uses an isolated random `scid` (`localabstract:scrcpy_<scid>`), dynamic `adb forward` port, `GeometryTracker`, and WebRTC peer connection.
- **Non-blocking by design**: if ADB can mirror the screen, the model can operate it. There are **no confirmations, app allow/block lists, or action rate limits**. Lock-screen and blank-screen (`FLAG_SECURE`) / ROM-permission messages are log-only hints. Stop mechanisms are limited to `Ctrl+C` / `SIGTERM`, HTTP `POST /stop`, and MCP `stop_session`.

## Command reference

- `skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`
  - Browser OAuth 2.0 PKCE login against ChatGPT by default (prints the clickable URL, waits on `http://localhost:1455/auth/callback`, saves `~/.skyphone/auth.json` with `0600` and auto-refreshes). `--manual` pastes the callback URL for SSH/headless use; `--force` re-authenticates; `--status` prints login state, plan, expiry, and path (never tokens, non-zero exit when signed out). Global `--auth-file` / `SKYPHONE_AUTH_FILE`.
- `skyphone logout`
  - Removes saved credentials inside `~/.skyphone/`; refuses to delete external `--auth-file` paths.
- `skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`
  - Agent-oriented health check (`binary`, `auth`, `network`, `adb`, `devices`, `scrcpy_server`, `device_state`, `microphone`) returning `ok`/`warn`/`fail` plus executable `fix` commands. `--prefetch` downloads scrcpy-server; `--fix` cleans orphaned scrcpy `app_process` and stale `adb forward` entries. Exits non-zero if any check fails.
- `skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--speed default|ultrafast] [--model <slug>]`
  - One-command startup: login check (auto-imports `~/.codex/auth.json` with `--import-codex` or non-interactive stdin), `adb start-server`, emulator auto-connect, scrcpy-server prefetch, residue cleanup, then `run`. `--daemon` detaches into `~/.skyphone/run/<serial>.pid` and `.log`.
- `skyphone status [--device <serial>] [--json]` / `skyphone stop [--device <serial> | --all]`
  - Inspect and gracefully stop (`SIGTERM`) background `up --daemon` sessions.
- `skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`
  - Installs the bundled [`skills/skyphone/SKILL.md`](skills/skyphone/SKILL.md) into existing agent skill directories (`all` by default). Never overwrites unless `--force` is passed.
- `skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`
  - Android 11+ wireless debugging pairing with no-echo code prompt.
- `skyphone connect <ip:port|preset>`
  - Wireless ADB connect; presets: `mumu` (`127.0.0.1:16384`/`5555`), `ldplayer` (`5555`), `nox` (`62001`), `bluestacks` (`5555`).
- `skyphone devices [--max-long-edge 1056] [--platform all|android|ios] [--displays] [--json]`
  - Lists online devices, resolutions, DPI, stream size, and logical/physical displays (`--platform ios` lists booted simulators and paired iPhones when built with `--features ios`).
- `skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`
  - Injects system navigation gestures or keyevents for debugging.
- `skyphone open <app|package|bundle-id> [--device <serial|ios-udid>]`
  - Quick-launches apps by package or alias (`微信`/`wechat` → `com.tencent.mm`, `支付宝`/`alipay`, `相机`/`camera` probed by brand, `设置`/`settings`, `抖音`, `淘宝`, `高德地图`, `bilibili`, `小红书`, ...). With `--features ios`, `--device <ios-udid>` launches the iOS bundle ID or alias via `simctl launch` / WDA activate.
- `skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--phone-audio] [--uiautomator] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run]`
  - Starts one or more concurrent real-time sessions. Defaults: USB `4 Mbps @ 24 fps`, wireless `2 Mbps @ 15 fps`, with RTCP loss/RTT adaptive bitrate.
  - **Speed tier (`session.model`)**: `--speed default` uses the official `sd-fast` tier; `--speed ultrafast` uses `sd-ultrafast` for lower latency (OpenAI notes up to **10x quota consumption**). `--model <slug>` overrides `--speed` with a custom slug matching `^[a-z0-9][a-z0-9_-]{0,63}$`.
  - **Video codec & fallback**: OpenAI Skydive (`/realtime/sd`) currently negotiates **H.264 only**; keep the default `--video-codec h264` for Skydive sessions. `--video-codec h265` is intended for local capture (`--dry-run`) or other endpoints whose SDP answer negotiates `video/H265`. If H.264 produces no decodable frames after a full 6s grace window (restarted on stream metadata/resolution changes and encoder restarts), automatic fallback switches to H.265 **only** when the current session's SDP answer negotiated H.265; otherwise it logs a warning and restarts H.264 capture without tearing down the WebRTC session. `--no-codec-fallback` disables this automatic fallback/restart entirely.
- `skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--uiautomator] [--phone-audio] [--speed default|ultrafast] [--model <slug>]`
  - HTTP API: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>"}`), `POST /stop` (`{"serial": "..."}` or `{}` for all).
- `skyphone mcp [--uiautomator] [--phone-audio]` / `skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`
  - Stdio MCP (JSON-RPC 2.0, `2024-11-05`) server exposing `list_devices`, `screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`, `start_session`, `send_instruction`, `stop_session` to Claude Code / Codex / other MCP clients. `mcp install` writes/merges client config (backing up existing files to `.bak`, skipping if already configured).

## iOS support (`--features ios`)

**Status:** end-to-end verified on an **iPhone 17 iOS 27.2 Simulator** (Xcode 27.3, macOS arm64): device discovery, live screen capture -> H.264 WebRTC uplink, and WebDriverAgent W3C touch injection (tapping the home-screen Settings icon, scrolling inside Settings, and returning home) against a local mock Skydive server. Physical iPhone discovery and the WDA transport are implemented, but physical hardware requires the manual pairing/signing steps below and has **not** been hardware-tested in this repository's environment.

Build and test (set `SDKROOT` on macOS so OpenH264's C++ sources find system headers):

```sh
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios
cargo test --all-features
```

### iOS Simulator quickstart (no Apple ID or code signing required)

1. Boot a simulator and check discovery (works even when `adb` is not installed):
   ```sh
   xcrun simctl boot <simulator-udid>
   skyphone devices --platform ios
   # physical=1206x2622  points=402x874  scale=3x  stream=480x1056
   ```
2. Build and launch WebDriverAgentRunner in a temporary directory (simulator builds need no signing):
   ```sh
   git clone --depth 1 https://github.com/appium/WebDriverAgent.git /tmp/WebDriverAgent
   xcodebuild -project /tmp/WebDriverAgent/WebDriverAgent.xcodeproj \
     -scheme WebDriverAgentRunner -destination "id=<simulator-udid>" \
     -derivedDataPath /tmp/wda-derived \
     CODE_SIGN_IDENTITY="" CODE_SIGNING_REQUIRED=NO CODE_SIGNING_ALLOWED=NO \
     build-for-testing
   USE_PORT=8100 MJPEG_SERVER_PORT=9100 xcodebuild test-without-building \
     -project /tmp/WebDriverAgent/WebDriverAgent.xcodeproj \
     -scheme WebDriverAgentRunner -destination "id=<simulator-udid>" \
     -derivedDataPath /tmp/wda-derived
   ```
3. Measure capture/encode performance or start a session (`SKYPHONE_WDA_URL` defaults to `http://127.0.0.1:8100`):
   ```sh
   skyphone run --ios --device <simulator-udid> --dry-run
   skyphone run --ios --device <simulator-udid> --once --text "Open Settings and scroll down"
   skyphone open settings --device <simulator-udid>
   ```
4. Run the integration tests (mock-WDA + mock-Skydive WebRTC loopback always runs; set `SKYPHONE_IOS_SIM_UDID` to also run the live simulator Settings tap/scroll test):
   ```sh
   SKYPHONE_IOS_SIM_UDID=<simulator-udid> cargo test --release --features ios --test ios_simulator
   ```

### Architecture & performance tradeoffs

- **Discovery (`src/ios/discovery.rs`)**: booted simulators via `xcrun simctl list devices booted -j` (exact resolution read from PNG headers + scale inferred from model metrics) and physical iPhones via `xcrun devicectl`, `cfgutil`, or `idevice_id`.
- **Screen frames (`src/ios/video.rs`)**: prefers WDA's multipart MJPEG stream (`:9100`), falling back to `simctl io <udid> screenshot` or WDA `/screenshot` PNG polling. Frames are downscaled to the 16-aligned WebRTC stream size, converted RGB8 -> I420, and encoded to Baseline Annex-B H.264 with Cisco **OpenH264**.
  - Unlike Android's zero-transcode hardware MediaCodec path, iOS Simulator/WDA requires CPU JPEG/PNG decode + software H.264 encode.
  - Measured on iPhone 17 Simulator (`--release`, 480x1056 @ 2 Mbps): **~19.7 fps** idle capture, **~33 ms** average MJPEG capture, **~16 ms** average OpenH264 encode; WDA W3C tap round-trip ~0.6 s. Debug (`cargo build` without `--release`) drops to ~2–4 fps because image decoding/resizing is unoptimized — use `--release` for live sessions.
- **Three-layer coordinate mapping (`src/ios/geometry.rs`)**: model wire coordinates -> encoded WebRTC frame pixels -> UIKit points (`physical / scale`), preserving origin/center/edges across @2x/@3x displays and portrait/landscape rotations.
- **Input (`src/ios/actions.rs`)**: mirrors Android `ActionExecutor` semantics (`move`, `click`, `drag`/`release`, `scroll`, `press`/`key`, `text`, `fling`, `pinch`, `long_press`, `home`/`back`/`notifications`/`recents`) over WDA W3C Actions (`/session/:id/actions`), `/wda/homescreen`, `/wda/keys`, and `/wda/apps/activate`. Multi-step drags are batched into a single W3C pointer sequence on `release` because WDA finalizes each `/actions` call atomically.

### Physical iPhone setup & limitations (manual steps required)

1. **Cable & Trust**: connect with a **data-capable** USB cable (charge-only cables never enumerate in `ioreg -p IOUSB`), unlock the iPhone, and tap **Trust This Computer** (requires the device passcode on the phone).
2. **Developer Mode**: on the iPhone, open **Settings -> Privacy & Security -> Developer Mode**, turn it on, and reboot when prompted.
3. **Xcode pairing**: open **Xcode -> Window -> Devices and Simulators** and wait until the iPhone shows as paired and finishes copying Developer Disk Images (DDI). Verify with `xcrun devicectl list devices` and `skyphone devices --platform ios`.
4. **WDA code signing**: open `WebDriverAgent.xcodeproj`, select a unique bundle identifier for `WebDriverAgentRunner` (and `WebDriverAgentLib`), and sign with your Apple Developer team.
   - A **free Apple ID (Personal Team)** works, but its provisioning profile **expires after 7 days** (and is limited to 3 apps / 10 App IDs per week), so WDA must be re-signed/re-installed weekly. On the iPhone, trust the developer certificate under **Settings -> General -> VPN & Device Management**.
5. **iOS 17+ CoreDevice tunnel & port forwarding**: iOS 17+ uses CoreDevice/RemoteXPC instead of the legacy `usbmuxd` lockdown service for XCTest. Running WDA on a physical iPhone requires a privileged CoreDevice tunnel (`pymobiledevice3 remote start-tunnel` or `go-ios tunnel start`, both requiring `sudo`) plus forwarding local port `8100`/`9100` to the device over that tunnel (e.g. `pymobiledevice3 usbmux forward` / `go-ios forward`, or `go-ios runwda`).
   - Legacy `iproxy 8100 8100` alone does **not** expose XCTest/WDA on iOS 17+ without an active CoreDevice tunnel.
6. **Troubleshooting when no iPhone appears**:
   - `ioreg -p IOUSB -w0` / `system_profiler SPUSBDataType`: if the iPhone is absent, swap the cable/port (avoid charge-only cables and unpowered hubs).
   - Keep the iPhone unlocked on the home screen and re-check the "Trust This Computer" prompt.
   - Confirm Developer Mode is enabled and Xcode's Devices and Simulators window shows no pairing/DDI errors.
   - On the same Wi-Fi network, `dns-sd -B _apple-mobdev2._tcp local.` should show the paired device if wireless debugging is enabled.

## Prerequisites & known limitations

- **Rust** 1.85+, **libopus** & **pkg-config** (`brew install opus pkg-config` on macOS; `sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev` on Ubuntu), **adb** (PATH, `SKYPHONE_ADB`, or MuMu bundled adb).
- **scrcpy-server v5.1**: auto-downloaded to `~/.skyphone/bin/scrcpy-server-v5.1` with SHA-256 verification (`SKYPHONE_SCRCPY_SERVER` to override).
- **Plan requirement**: as of December 2026, ChatGPT Plus returns `403 forbidden` on `/realtime/sd`; Pro / ProMax is required.
- **Skydive video codec**: `/realtime/sd` SDP answers currently negotiate H.264 only. H.265 (`--video-codec h265`) is supported for `--dry-run` and non-Skydive endpoints that negotiate H.265; automatic H.265 fallback is gated on the remote SDP answer and session rebuilds fall back to H.264 when the endpoint does not support H.265.
- **Chinese OEM ROMs**: Xiaomi/Redmi/POCO require "USB debugging (Security settings)"; OPPO/OnePlus/realme require USB simulated taps / disabling permission monitoring; vivo/iQOO require "USB simulated clicks". `skyphone` detects input failures and logs brand-specific guidance without blocking.
- **`FLAG_SECURE`**: banking/password screens deliver black frames by Android design; `skyphone` logs a hint and continues.
- **macOS microphone**: bare CLI binaries without an `Info.plist` may need terminal microphone permission granted in System Settings, or use `--text`.

## Disclaimer & License

`skyphone` is an independent open-source project and is **not affiliated with, endorsed by, or sponsored by OpenAI**. Use only on devices and accounts you are authorized to control.

Licensed under either of [Apache License, Version 2.0](LICENSE) or [MIT license](LICENSE), at your option. Copyright skyphone contributors.
