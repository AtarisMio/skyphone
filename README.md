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
| Zero-transcode H.264 video (`packetization-mode=1`) | Yes (scrcpy v5.1; Skydive `/realtime/sd`) | Yes | Adapter trait + MJPEG/WDA transport |
| H.265 / HEVC capture (`--video-codec h265`) | `--dry-run` or endpoints whose SDP answer negotiates H.265 (Skydive currently H.264-only) | Yes | No |
| Any resolution / portrait / landscape / foldable multi-display | Yes (`--displays`, `--display`, auto-follow) | Yes | Display trait |
| Touch, drag, scroll, system gestures, pinch, fling, long-press | Yes (32B multi-pointer scrcpy control) | Yes | WDA W3C Actions |
| Voice input (`cpal` + Opus 48 kHz) | Yes (`--voice` / default) | Yes | Yes |
| Phone audio capture (`--phone-audio`, Android 11+) | Yes (scrcpy Opus socket, mic-mixed) | Yes | No |
| UIAutomator hybrid grounding (`--uiautomator`, `tap_text`) | Yes | Yes | No |
| Quick app launch (`skyphone open`, `computer.launch_app`) | Yes (aliases + brand camera probing) | Yes | Stub / `go-ios launch` |
| Wireless pairing & auto-reconnect | Yes (`pair`, `connect`, backoff reconnect) | One-click presets | `cfgutil` / `idevice_id` discovery |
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
- `skyphone devices [--max-long-edge 1056] [--displays] [--json]`
  - Lists online devices, resolutions, DPI, stream size, and logical/physical displays.
- `skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`
  - Injects system navigation gestures or keyevents for debugging.
- `skyphone open <app|package> [--device <serial>]`
  - Quick-launches apps by package or alias (`微信`/`wechat` → `com.tencent.mm`, `支付宝`/`alipay`, `相机`/`camera` probed by brand, `设置`/`settings`, `抖音`, `淘宝`, `高德地图`, `bilibili`, `小红书`, ...).
- `skyphone run [--device A --device B ...] [--text "<prompt>"] [--voice] [--phone-audio] [--uiautomator] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run]`
  - Starts one or more concurrent real-time sessions. Defaults: USB `4 Mbps @ 24 fps`, wireless `2 Mbps @ 15 fps`, with RTCP loss/RTT adaptive bitrate.
  - **Speed tier (`session.model`)**: `--speed default` uses the official `sd-fast` tier; `--speed ultrafast` uses `sd-ultrafast` for lower latency (OpenAI notes up to **10x quota consumption**). `--model <slug>` overrides `--speed` with a custom slug matching `^[a-z0-9][a-z0-9_-]{0,63}$`.
  - **Video codec & fallback**: OpenAI Skydive (`/realtime/sd`) currently negotiates **H.264 only**; keep the default `--video-codec h264` for Skydive sessions. `--video-codec h265` is intended for local capture (`--dry-run`) or other endpoints whose SDP answer negotiates `video/H265`. If H.264 produces no decodable frames after a full 6s grace window (restarted on stream metadata/resolution changes and encoder restarts), automatic fallback switches to H.265 **only** when the current session's SDP answer negotiated H.265; otherwise it logs a warning and restarts H.264 capture without tearing down the WebRTC session. `--no-codec-fallback` disables this automatic fallback/restart entirely.
- `skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--uiautomator] [--phone-audio] [--speed default|ultrafast] [--model <slug>]`
  - HTTP API: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>"}`), `POST /stop` (`{"serial": "..."}` or `{}` for all).
- `skyphone mcp [--uiautomator] [--phone-audio]` / `skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`
  - Stdio MCP (JSON-RPC 2.0, `2024-11-05`) server exposing `list_devices`, `screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`, `start_session`, `send_instruction`, `stop_session` to Claude Code / Codex / other MCP clients. `mcp install` writes/merges client config (backing up existing files to `.bak`, skipping if already configured).

## iOS adaptation layer (experimental, `--features ios`)

Build with:

```sh
cargo build --features ios
cargo test --all-features
```

`src/ios/mod.rs` implements `DeviceAdapter` over an `IosTransport` trait:
- **Discovery**: macOS `cfgutil --format JSON list` or `idevice_id -l` (libimobiledevice), compatible with `go-ios` / CoreDevice UDIDs.
- **Screen capture**: WebDriverAgent `/screenshot` and multipart MJPEG frame extraction (`extract_mjpeg_frame`).
- **Input injection**: WebDriverAgent W3C Actions (`/session/:id/actions`) for taps and swipes; pasteboard endpoints for clipboard.
- **Isolation**: compiled only with `--features ios`, with deterministic `MockIosTransport` unit tests. Real iPhone hardware end-to-end streaming/injection requires a paired device running WebDriverAgent (or `go-ios runwda`) and has **not** been verified on physical iOS hardware in this repository's test environment.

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
