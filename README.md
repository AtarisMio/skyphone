<div align="center">

<img src="docs/assets/hero.svg" alt="skyphone — Skydive, on your Android phone. An unofficial Rust bridge bringing ChatGPT Skydive voice and text control to Android over zero-transcode H.264 WebRTC." width="100%" />

# skyphone

### **ChatGPT Skydive → your Android phone. Voice or text in, millisecond touch out.**

**An unofficial, single ~12 MiB Rust CLI that brings the ChatGPT Skydive experience to any Android phone or emulator — streaming hardware-encoded H.264 straight into Skydive over WebRTC with zero decode, zero re-encode, full-resolution adaptive coordinates, and one-click MCP &amp; Skill onboarding for AI coding agents.**

把 ChatGPT Skydive 移植到你的安卓手机 / 模拟器：用语音或文字实时操控，两条命令即可上手，H.264 直通 WebRTC（CPU ~2%），横竖屏与折叠屏全分辨率自适应，一键接入 Codex / Claude Code / Cursor。

<sub>**[Unofficial project — not affiliated with, endorsed by, or sponsored by OpenAI.](#disclaimer-and-license)** The Skydive name and icon are property of OpenAI and are used solely to illustrate compatibility.</sub>

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-2563eb?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Single Binary](https://img.shields.io/badge/Binary-%7E12_MiB-0ea5e9?style=for-the-badge)](#quick-start) [![Zero-Transcode](https://img.shields.io/badge/Video-H.264_Zero--Transcode-0284c7?style=for-the-badge)](#how-skyphone-works) [![MCP Server](https://img.shields.io/badge/MCP-10_Tools-7c3aed?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/Tests-61%2B_Automated-1d4ed8?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/License-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](LICENSE)

[Quick Start](#quick-start) · [AI Agents](#use-with-ai-agents) · [How It Works](#how-skyphone-works) · [Speed &amp; Latency](#speed-tiers-and-latency) · [Feature Matrix](#feature-matrix) · [Command Reference](#command-reference) · [Prerequisites &amp; Limits](#prerequisites-and-limits) · [FAQ](#faq)

</div>

---

> [!IMPORTANT]
> **Plan requirement:** Live tests (December 2026) show ChatGPT `/realtime/sd` requires **ChatGPT Pro / ProMax**. Plus accounts can sign in, but realtime control returns **HTTP 403**. Direct MCP device tools (`screenshot`, `tap`, `swipe`, `launch_app`) work without Skydive.
> **Authorized use only:** `skyphone` adds no confirmation prompts, app allowlists, or rate limits — if ADB can mirror the screen, the model can operate it. Run it only on devices and accounts you own or are authorized to control, and keep `Ctrl+C` / `skyphone stop` within reach. `skyphone` is an independent open-source project, **not affiliated with or endorsed by OpenAI**.

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ Zero-Transcode WebRTC
`scrcpy-server` v5.1 (SHA-256 verified auto-download) encodes H.264 once in the phone's hardware MediaCodec. `skyphone` packetizes Annex-B directly into RTP (`STAP-A` / `FU-A` / `AP`) with **~2% CPU** and **17–24 fps** measured, plus SDP-verified H.265 fallback.

</td>
<td width="33%" valign="top">

### 🎯 Atomic Geometry, Any Screen
No hardcoded resolutions. Stream size scales from `wm size` to 16px-aligned frames (`--max-long-edge 1056`), backed by an atomic 3-layer snapshot (**Wire → Video → Pixel**). Hot-switch portrait, landscape, and foldable displays, or drive multiple phones concurrently with isolated `scid`s and ports.

</td>
<td width="33%" valign="top">

### 🤖 Agent-Native by Default
`skyphone skill install` and `skyphone mcp install` wire Codex, Claude Code, and Cursor in one step. Agents self-diagnose with `skyphone doctor --json` (actionable `fix` commands), run bounded tasks via `run --once`, or keep a live assistant resident with `up --daemon`.

</td>
</tr>
</table>

---

## Quick start

You need **Rust 1.85+**, **`adb`**, **libopus + pkg-config**, an Android device (or emulator) with USB debugging enabled, and a **ChatGPT Pro / ProMax** account.

```bash
# macOS
brew install opus pkg-config android-platform-tools

# Ubuntu / Debian
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Build & install the single-file CLI
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 1. Two commands to real-time control

```bash
# 1. Sign in with ChatGPT — opens your browser (or click the printed URL)
skyphone login

# 2. Talk to your phone (voice by default; type in the terminal anytime)
skyphone run
```

Prefer a scripted one-shot task, a zero-config launch, or an offline pipeline check?

```bash
# Run one bounded instruction and exit when the model stops
skyphone run --once --max-duration 60 --text "Open Settings and check battery usage"

# One-command setup: auto-login (imports Codex credentials if present), adb start,
# emulator auto-connect, scrcpy prefetch, residue cleanup, then run
skyphone up --voice

# Verify scrcpy video + phone audio locally without signing in
skyphone run --dry-run --phone-audio
```

### 2. Sign-in options & session status

```bash
skyphone login                   # Browser OAuth PKCE + localhost:1455 callback page + plan notice
skyphone login --manual          # SSH / headless: open URL anywhere, paste redirected localhost URL back
skyphone login --import-codex    # Reuse Codex CLI credentials (~/.codex/auth.json, or pass a path)
skyphone login --status          # Show plan, expiry, and credentials path (never prints tokens)
skyphone login --force           # Re-authenticate / switch accounts
skyphone logout                  # Remove ~/.skyphone/auth.json (never deletes external --auth-file paths)
```

Credentials are stored in `~/.skyphone/auth.json` (`0600`, auto-refreshed). Override with `--auth-file <path>` or `SKYPHONE_AUTH_FILE`.

### 3. Wireless ADB & emulator presets

```bash
# Android 11+ wireless debugging (prompts for the 6-digit code without echo)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# One-click emulator presets
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer (雷电): 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox (夜神): 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# Inspect devices, physical/logical displays, and negotiated stream sizes
skyphone devices --displays --json
```

---

## Use with AI agents

Register the bundled [`skyphone` skill](skills/skyphone/SKILL.md) and stdio MCP server once, then let your coding agent diagnose and drive your phone autonomously:

```bash
# 1. Install SKILL.md into existing agent roots (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# Options: --agent codex|claude|agents|all · --dir <path> · --print · --force

# 2. Register the skyphone MCP server (backs up existing config to .bak)
skyphone mcp install --agent codex      # writes ~/.codex/config.toml
skyphone mcp install --agent claude     # merges ./.mcp.json
skyphone mcp install --agent cursor     # merges ./.mcp.json

# 3. Run an agent-friendly health check (JSON checks[] with executable `fix` commands)
skyphone doctor --json
```

Then prompt your agent naturally — e.g. **“连上我的手机帮我打开设置”** or *"Connect to my phone and open Settings to check battery usage"*. The agent will:

1. **Self-heal setup:** run `skyphone doctor --json`, execute each failing check's `fix` command (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch`, or `skyphone doctor --fix`).
2. **Act & verify:** run bounded tasks (`skyphone run --text "..." --once --max-duration 60`) or call direct MCP tools (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`).
3. **Stay resident when asked:** launch `skyphone up --voice --daemon`, inspect `skyphone status --json`, and clean up with `skyphone stop --all`.

### Bundled MCP tools (`skyphone mcp`, protocol `2024-11-05`)

| Tool | What it does | Needs Skydive sign-in? |
| :--- | :--- | :---: |
| `list_devices` | List online devices, model, Android version, resolution, and displays | No |
| `screenshot` | Capture the current screen as a PNG image | No |
| `tap` / `swipe` | Coordinate tap or timed swipe mapped through `GeometrySnapshot` | No |
| `tap_text` | Find a UIAutomator element by text / content-desc and tap its center | No |
| `launch_app` | Launch by package or alias (`微信`/`wechat`, `相机`/`camera`, `设置`/`settings`, ...) | No |
| `nav` | System navigation (`back`, `home`, `recents`, `notifications`) | No |
| `start_session` | Start a real-time Skydive session (`text`, `voice`, `uiautomator`, `phone_audio`, `speed`, `model`) | Yes |
| `send_instruction` | Send follow-up text into a running session | Yes |
| `stop_session` | Stop one device's session or all active sessions | — |

---

## How skyphone works

```mermaid
flowchart LR
  subgraph IN["1 · Input"]
    MIC["Microphone (48 kHz PCM)"] --> MIX["PCM Mixer → Opus RTP"]
    AUD["Phone Audio (scrcpy Opus, Android 11+)"] --> MIX
    TXT["Terminal / MCP Text"]
    UIA["UIAutomator XML (--uiautomator)"] --> TXT
  end

  subgraph BRIDGE["2 · skyphone Rust Core"]
    ADP["DeviceAdapter (scrcpy v5.1 / Emulator / iOS WDA)"]
    H264["Hardware H.264 / H.265 Annex-B → STAP-A / FU-A RTP"]
    GEO["Atomic GeometrySnapshot (Wire → Video → Pixel)"]
    CTL["32B Multi-Pointer scrcpy Control"]
  end

  subgraph SD["3 · ChatGPT Skydive (/realtime/sd)"]
    RTC["WebRTC Peer · skydive_v1 DataChannel"]
  end

  MIX --> RTC
  TXT --> RTC
  ADP --> H264 --> RTC
  RTC -->|computer.commands| GEO --> CTL --> ADP
```

| Pillar | Mechanism | Why it matters |
| :--- | :--- | :--- |
| **Zero-transcode media** | Phone MediaCodec encodes once; `skyphone` packetizes Annex-B NALUs into RTP with debounced PLI/FIR keyframe resets and IDR keepalive. | No host FFmpeg/GStreamer decode-reencode loop; ~2% CPU and sub-second glass-to-model latency. |
| **Atomic 3-layer geometry** | `ArcSwap<GeometrySnapshot>` binds model wire dimensions, encoded video dimensions, and rotation epoch to physical pixels. | Model taps stay pixel-accurate across rotation, foldable display flips, and resolution scaling. |
| **Resilient sessions** | `--reconnect-policy never\|scrcpy-only\|always` (default `always` interactive, `never` with `--once`), `--max-retries 6` with exponential backoff. | `scrcpy-only` restarts a dropped phone stream while keeping the WebRTC session alive. |
| **Multi-device isolation** | Per-device random `scid` (`localabstract:scrcpy_<scid>`), dynamic `adb forward` port, `GeometryTracker`, and `SessionRegistry` entry. | `--device A --device B` runs concurrent sessions without socket or coordinate collisions. |
| **Human-like input & text** | Edge back/home/recents gestures, two-finger pinch zoom, inertial fling, long-press, and UTF-8 clipboard paste (e.g. Chinese) with automatic clipboard restore. | Handles modern gesture navigation and non-ASCII messaging out of the box. |

---

## Speed tiers and latency

Choose `--speed` on `run` / `up` (or `speed` in MCP `start_session`) to trade latency against quota:

| Flag | `session.model` | Behavior | Quota impact |
| :--- | :--- | :--- | :--- |
| `--speed default` *(default)* | `sd-fast` | Balanced responsiveness for QA, automation, and long sessions | 1× baseline |
| `--speed ultrafast` | `sd-ultrafast` | Lowest response latency for interactive voice control | **Up to 10×** quota usage (per OpenAI) |
| `--model <slug>` | `<slug>` | Explicit model override (takes precedence over `--speed`) | Depends on model |

Combine with `--reasoning low|medium|high|xhigh` (default `low`) to tune per-step deliberation.

### Measured performance & verification

| Metric | Measured / Default | Scope & notes |
| :--- | :--- | :--- |
| **Startup to session ready** | **~1.4–2.3 s** | Local device + WebRTC handshake on tested hardware/network |
| **Median per-step action interval** | **~0.93 s** | End-to-end model command → scrcpy injection loop |
| **Video pipeline CPU / frame rate** | **~2% CPU · 17–24 fps** | Hardware H.264 passthrough; no host video decode |
| **Control channel injection** | **~2 ms** | Local scrcpy control socket write |
| **USB / wireless stream tiers** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | RTCP loss & RTT adaptive bitrate (`--no-adaptive-bitrate` to disable) |
| **Automated verification** | **61+ tests · Ubuntu + macOS CI** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test --all-targets` ([workflow](.github/workflows/ci.yml)) |

---

## Feature matrix

| Capability | Android (USB / Wireless) | Emulators (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`, experimental) |
| :--- | :--- | :--- | :--- |
| Zero-transcode H.264 (`packetization-mode=1`) | Yes (`scrcpy` v5.1) | Yes | Adapter trait + MJPEG/WDA transport |
| H.265 / HEVC fallback (`--video-codec h265`) | Yes (auto or forced) | Yes | No |
| Any resolution / portrait / landscape / foldable | Yes (`--displays`, `--display`, auto-follow) | Yes | Display trait |
| Touch, drag, scroll, edge gestures, pinch, fling | Yes (32B multi-pointer scrcpy control) | Yes | WDA W3C Actions |
| Voice input (`cpal` + Opus 48 kHz) | Yes (default in interactive `run`) | Yes | Yes |
| Phone audio uplink (`--phone-audio`, Android 11+) | Yes (scrcpy Opus socket, mic-mixed) | Yes | No |
| UIAutomator hybrid grounding (`--uiautomator`, `tap_text`) | Yes | Yes | No |
| Quick app launch (`skyphone open`, `launch_app`) | Yes (20+ CN/EN aliases + brand camera probing) | Yes | Stub / `go-ios launch` |
| Chinese / UTF-8 paste + clipboard restore | Yes (`--no-clipboard-restore` to opt out) | Yes | Pasteboard endpoints |
| Wireless pairing & stream reconnect | Yes (`pair`, `connect`, backoff reconnect) | One-click presets | `cfgutil` / `idevice_id` discovery |
| MCP server, Agent Skill, HTTP API, multi-device | Yes | Yes | Via `DeviceAdapter` |

---

## Command reference

Global flags (valid before any subcommand): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`; falls back to `PATH`, `SKYPHONE_ADB`, then MuMu's bundled `adb`).

### Authentication
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - Browser OAuth 2.0 PKCE against ChatGPT by default (prints a clickable URL, serves a local callback page on `localhost:1455/auth/callback`, and warns if the account plan is below Pro). `--manual` accepts a pasted callback URL on SSH/headless hosts; `--status` prints plan/expiry/path and exits non-zero if signed out.
- **`skyphone logout`**
  - Removes saved credentials inside `~/.skyphone/`; refuses to delete external `--auth-file` paths.

### Agent onboarding & background sessions
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - Checks binary, auth, network, `adb`, devices, `scrcpy_server`, device state, and microphone; returns `ok` / `warn` / `fail` plus executable `fix` commands. `--prefetch` downloads `scrcpy-server`; `--fix` cleans orphaned scrcpy `app_process` and stale `adb forward` entries.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - One-command setup and launch: login check (auto-imports Codex credentials with `--import-codex` or non-interactive stdin), `adb start-server`, emulator auto-connect, scrcpy prefetch, residue cleanup, then `run`. `--daemon` detaches into `~/.skyphone/run/<serial>.pid` and `<serial>.log`.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Inspect and gracefully stop (`SIGTERM`) background `up --daemon` sessions.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Installs the bundled [`skills/skyphone/SKILL.md`](skills/skyphone/SKILL.md) into existing agent skill directories (`all` by default; never overwrites without `--force`).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - Writes or merges MCP client configuration (backs up existing files to `.bak`, skips if already configured).

### Devices, apps & navigation
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Android 11+ wireless debugging pairing (`SKYPHONE_PAIR_CODE` env supported).
- **`skyphone connect <ip:port|preset>`** — Wireless ADB connect; presets: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--max-long-edge 1056] [--displays] [--json]`** — List online devices, DPI, stream size, and logical/physical displays.
- **`skyphone open <app|package> [--device <serial>]`** — Launch by package or alias (`微信`/`wechat`, `支付宝`/`alipay`, `相机`/`camera` brand-probed, `设置`/`settings`, `抖音`, `淘宝`, `高德地图`, `bilibili`, `小红书`, ...).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — Inject system gestures or keyevents.

### Real-time sessions & servers
- **`skyphone run [--device A --device B ...] [--text "<prompt>"] [--voice] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Starts one or more concurrent real-time voice/text sessions.
- **`skyphone mcp [--uiautomator] [--phone-audio]`**
  - Runs the stdio JSON-RPC 2.0 MCP server for Claude Code, Codex, Cursor, and other MCP clients.
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - Local HTTP API: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000}`), `POST /stop` (`{"serial": "..."}` or `{}` for all).

---

## Prerequisites and limits

- **scrcpy-server v5.1:** Auto-downloaded on first use to `~/.skyphone/bin/scrcpy-server-v5.1` with SHA-256 verification (`SKYPHONE_SCRCPY_SERVER` to override, or `skyphone doctor --prefetch`).
- **ChatGPT plan:** `/realtime/sd` returns **HTTP 403** on Plus accounts (verified December 2026); **Pro / ProMax** is required for model-driven sessions.
- **Chinese OEM ROMs (video works, taps do nothing):**
  - **Xiaomi / Redmi / POCO:** enable *USB debugging (Security settings)* (`USB 调试（安全设置）`).
  - **OPPO / OnePlus / realme:** enable USB simulated taps and *Disable permission monitoring* (`禁止权限监控`).
  - **vivo / iQOO:** enable *USB simulated clicks* (`USB 模拟点击`).
  - `skyphone` detects `INJECT_EVENTS` / `SecurityException` failures and logs brand-specific guidance without killing the session.
- **`FLAG_SECURE` screens:** Banking, payment, and password pages (e.g. WeChat Pay) deliver black frames by Android system design. `skyphone` logs a non-blocking hint (`--secure-hint false` to silence); enter credentials manually on the phone and the session resumes automatically once the secure page closes.
- **macOS microphone:** Grant Microphone permission to your terminal / IDE in *System Settings → Privacy & Security → Microphone*, or use `--text`.
- **No built-in action gating:** There are no confirmation dialogs, app allow/block lists, or rate limits. Stop controls are `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop`, and MCP `stop_session`.

### Experimental iOS adapter (`--features ios`)

```bash
cargo build --features ios
cargo test --all-features
```

`src/ios/mod.rs` implements `DeviceAdapter` over an `IosTransport` trait (macOS `cfgutil` / `idevice_id` discovery, WebDriverAgent MJPEG screenshots and W3C Actions, pasteboard endpoints, plus deterministic `MockIosTransport` unit tests). Physical iPhone end-to-end streaming requires a paired device running WebDriverAgent (or `go-ios runwda`) and has **not** been verified on hardware in this repository's CI environment.

---

## FAQ

<details>
<summary><strong>Can I use skyphone with ChatGPT Plus or an API key?</strong></summary>

Realtime control calls ChatGPT's `/realtime/sd` endpoint using your ChatGPT sign-in (browser OAuth or imported Codex CLI credentials), not a platform API key. As of December 2026, Plus accounts receive HTTP `403 forbidden`; **ChatGPT Pro / ProMax** is required. Direct MCP device tools (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) do not use Skydive and work without a plan.
</details>

<details>
<summary><strong>How do I sign in on a remote server or inside Codex CLI?</strong></summary>

Inside Codex (or any machine with `~/.codex/auth.json`), run `skyphone login --import-codex` — or `skyphone up`, which imports Codex credentials automatically when stdin is non-interactive. On SSH/headless hosts, run `skyphone login --manual`, open the printed URL in any browser, and paste the redirected `http://localhost:1455/auth/callback?code=...&state=...` address back into the terminal (the browser page failing to load is expected).
</details>

<details>
<summary><strong>Why does the screen go black on payment or password pages?</strong></summary>

Those apps mark their windows with Android's `FLAG_SECURE`, which forbids screen capture at the OS level — `scrcpy` receives black frames. Complete the secure step manually on the phone; `skyphone` keeps the WebRTC session open and resumes as soon as normal frames return.
</details>

<details>
<summary><strong>Does skyphone confirm before sending messages or making purchases?</strong></summary>

No. `skyphone` is deliberately non-blocking: any screen ADB can mirror can be operated by the model. Use bounded prompts, test on secondary devices or emulators first, and stop sessions immediately with `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop`, or MCP `stop_session`.
</details>

---

## Contributing

Contributions are welcome — especially real-device compatibility reports, gesture/resolution edge cases, and MCP tooling improvements. Run the same checks as [CI](.github/workflows/ci.yml) before opening a pull request:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

## 🧩 More Projects by [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — Open-source Counter-REA blue-defense MCP &amp; CLI that protects your software releases against AI reverse-engineering agents.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Native desktop &amp; mobile workspace unifying AI bots with multi-agent collaboration rooms and approval-gated local MCP.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Coding agent harness with a tiny judgment kernel.

## Disclaimer and license

`skyphone` is an independent, unofficial open-source project and is **not affiliated with, endorsed by, or sponsored by OpenAI**. The ChatGPT Skydive name and app icon are trademarks/assets of OpenAI and appear in project artwork strictly to illustrate interoperability and porting to Android. Use only on devices and accounts you are authorized to control.

Dual-licensed under either the [MIT License](LICENSE) or [Apache License, Version 2.0](LICENSE), at your option. Copyright skyphone contributors.

## Star history

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>
