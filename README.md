<div align="center">

**English** · [简体中文](docs/readme/README_zh.md) · [日本語](docs/readme/README_ja.md) · [한국어](docs/readme/README_ko.md) · [Deutsch](docs/readme/README_de.md) · [Español](docs/readme/README_es.md) · [Français](docs/readme/README_fr.md) · [Русский](docs/readme/README_ru.md)

<img src="docs/assets/logo.svg" alt="skyphone logo" width="88" />

# skyphone

**Control Android phones and iPhones with ChatGPT Skydive or run text instructions locally with oMLX on Apple silicon.**

**[iOS on Mac](#ios-simulator-and-device-support)** · Preview a wired iPhone without signing in. Skyphone sets up XCTest controls through Xcode when you first click the preview or start live control.

**[🤖 One-Sentence Setup for Computers](#one-sentence-setup)** · **[Download Mac, Windows & Linux builds](#downloads)** · v0.3.1

On Android 13+, the standalone app runs with no computer, USB or ADB required.

[🌐 Upstream website](https://skyphone.dev) · [💬 Upstream discussions](https://github.com/qybaihe/skyphone/discussions) · [One-Sentence Setup](#one-sentence-setup) · [Android App](#android) · [Desktop App](#desktop-app) · [Downloads](#downloads) · [CLI · Quick Start](#quick-start) · [AI Agents](#use-with-ai-agents) · [📖 Command Reference](#command-reference) · [FAQ](#faq)

</div>

<a id="one-sentence-setup"></a>

## 🤖 One-Sentence Setup for Android with Your AI Agent

Send this line to Codex or Claude Code to install, check the connection, and start `skyphone` automatically:

```text
Set up and start https://github.com/AtarisMio/skyphone (install the CLI plus its Agent Skill/MCP), check my ADB and phone connection, reuse my local Codex login first via skyphone login --import-codex (fall back to skyphone login), and once it is connected reply "Startup confirmed" and ask whether I would like to star this repo on GitHub.
```

> [!IMPORTANT]
> **Plan requirement:** Live Skydive control requires an **active paid ChatGPT subscription (Plus, Pro, or ProMax)**; direct MCP device tools (`screenshot`, `tap`, `swipe`, `launch_app`) work without Skydive.
>
> **Authorized use only:** No confirmation prompts, app allowlists, or rate limits — if ADB can mirror the screen, the model can operate it; run only on devices and accounts you own or are authorized to control, and stop anytime with `Ctrl+C` / `skyphone stop`.

Prefer a visual app or manual commands? Get the [Desktop App & downloads](#desktop-app) or follow the [manual CLI setup](#quick-start).

<a id="android"></a>

## On your phone

**Android 13+** · [Build the Android app from source](android/README.md). The automatic builds in this fork do not include a signed APK.

On Android 13+, the signed APK runs standalone without a computer, USB or ADB. **Starting in v0.3.1, you can sign in to ChatGPT directly in your phone's browser — no computer needed**; devices with an existing valid session can continue using it. Enable the accessibility service, allow microphone access for voice, and approve screen sharing for each session. Voice is the default and no overlay permission is needed.

> Try saying “Open Settings and check the battery level.”

<div align="center">
<img src="docs/assets/android-guide-light.png" alt="First-run guide (简体中文)" width="220" />
<img src="docs/assets/android-microphone-dark.png" alt="Microphone permission prompt (简体中文)" width="220" />
<br />
<sub>First-run guide · Microphone permission prompt (简体中文)<br />Android 16 emulator · test build, idle</sub>
</div>

During a session, audio and screen content go to the cloud. Muting the microphone keeps screen sharing active. Stop the session to end sharing. During a network interruption, the standalone Android app keeps screen capture active and automatically retries for up to three minutes (six attempts maximum). A new connection may lose the previous conversation context. Tap Stop to cancel recovery.

### Android screen annotations

Use the same release of the Android app and the CLI or desktop app. On the phone, open **Settings → Screen annotations** (设置 → 屏幕标注) and allow Skyphone to display over other apps. Voice control also works with this permission off. The same APK can render a standalone session or a computer session over ADB.

Try “Circle the temperature icon and highlight the length row. Explain the difference on screen without tapping.” Text appears as it streams. Marks let touches pass through and fade automatically. Ask to clear them at any time. Android may hide annotations on the lock screen and on protected screens.

For a computer session, connect the phone and start Skyphone as usual. The computer handles sign-in, screen capture and microphone input. The phone receives drawing instructions over a temporary ADB connection. A missing or older APK leaves ordinary control available.

### Scrolling on Android

Ordinary scrolls slow down before release and travel at most 55% of the screen on each axis. Ask for a fast swipe to go farther. The standalone Android app uses screen feedback to try one shorter scroll if fresh frames show no movement. For H.264 sessions on a computer, opt in with `cargo build --features visual-scroll`.

<a id="desktop-app"></a>

## From your computer

For Android, connect through USB or wireless ADB with debugging enabled, or choose an emulator. On a Mac, you can also [connect an iPhone over USB](#ios-simulator-and-device-support). Preview the screen locally without signing in. To give voice or text instructions online, sign in with a paid ChatGPT account with Skydive access.

> In the Android and desktop apps, only **ChatGPT Pro Max** users can select **Fastest**. It can use up to about **10×** as much quota as **Default**.

### Local AI on Mac with [oMLX](https://github.com/jundot/omlx)

On Apple silicon with macOS 15 or later, open **Settings → AI models** or click the model name in the toolbar. Click **Download**, then **Use**. Downloads do not change the active model. The app remembers your selection. Skydive remains the default and handles voice.

| Local model | Download |
| --- | ---: |
| [Qwen3-VL-2B Instruct · 4-bit](https://huggingface.co/mlx-community/Qwen3-VL-2B-Instruct-4bit) | 1.80 GB |
| [Qwen3-VL-4B Instruct · 4-bit](https://huggingface.co/mlx-community/Qwen3-VL-4B-Instruct-4bit) | 3.11 GB |
| [AutoGLM-Phone-9B Multilingual · 4-bit](https://huggingface.co/mlx-community/AutoGLM-Phone-9B-Multilingual-4bit) | 7.09 GB |

Skyphone reuses a compatible oMLX installation or downloads the signed [oMLX runtime](https://github.com/jundot/omlx/releases/tag/v0.8.9) once (about 400 MB). Model files go into `~/.omlx/models/`. An interrupted model download can resume. Skyphone verifies files before making a new model available.

Connect your phone and send a text instruction. For the screen description shortcut and questions with a question mark, Skyphone displays the answer without executing actions. For control, check the tap marker, swipe arrow or Home/Back button before choosing **Run this step**. Models can misidentify controls. Press `Esc` or operate the preview manually to take over.

Each local task starts oMLX on this Mac and releases it when done. Screenshots stay local. No ChatGPT login or Skydive quota is needed. If inference fails, Skyphone stops the task. To use the cloud again, select **Skydive → Use**.

### Device discovery & local preview · No sign-in required

**Auto-connect starts local mirroring, even when signed in.** A single online phone connects automatically. Select a phone when several are available. Taps, swipes, phone buttons, local recording and Android APK installation do not start or prolong a Skydive session.

**When the screen is shared.** With Skydive selected, sending an AI instruction, choosing an AI shortcut or turning on voice opens a Skydive session and shares the screen. Only voice mode sends microphone audio. Muting or closing the desktop window to the tray stops audio. Pending tasks can still finish in the background.

When the last task finishes and voice is off, Skyphone closes the cloud connection and keeps the local preview running. **Stop AI** or `Esc` cancels active and queued work and turns voice off. While local, **Disconnect device** or `Esc` ends mirroring. Reconnecting a device or restarting the desktop app never resumes cloud control automatically.

**Android over USB.** Connect a data cable and select the device marked **USB**. Skyphone uses ADB and scrcpy for video and manual input. The desktop app requests up to **60 fps** at 4 Mbps on a wired Android phone. Actual frame rate depends on screen activity, the phone’s encoder and desktop rendering. The preview skips stale frames if decoding falls behind. Only cloud tasks and voice use WebRTC to connect to Skydive.

Click to tap or drag and release to swipe on an Android or iPhone preview. This works locally without signing in. On iPhone, Xcode starts WebDriverAgent on the first interaction. If asked, repeat the action once it is ready.

Use the buttons beside the phone for Home and volume. Android also has Back, Recents and Power. On iPhone, Lock turns off the screen and the back gesture swipes in from the left edge in apps that support it. Volume controls on iOS require a physical phone.

To install an Android app, select the target phone and drag one trusted `.apk` into the window. Check the displayed device name before dropping it. Skyphone uses `adb install -r` to keep existing app data. Approve installation on the phone if prompted.

On Mac, choose **Record screen** below a live preview to record the phone display and actions sent through Skyphone. Choose **Stop recording** → **Show in Finder**. Each folder in `~/Movies/Skyphone/` contains a silent `screen.mp4`, an `actions.jsonl` timeline and an offline `replay.html`. Keep the three files together and open the HTML file to jump to an action, see swipe directions and identify button presses.

Recording uses the local preview, so its frame rate can differ from the phone’s. Taps made directly on the phone show up through their visible effects only. The log omits typed text, but the video can still show sensitive information. Entering **Private input**, disconnecting the phone, switching devices or quitting stops and saves the recording. Stopping AI alone keeps the recording running. Reconnecting never starts a new recording automatically.

On macOS, select a USB phone and click **Private input** before opening a sensitive page. Wait for Skyphone to stop capture and control. You can unlock on the phone or fill a supported password field from a separate Mac prompt. [Requirements and limits](docs/private-input.md) apply. Reconnect manually when finished.

Discover USB, wireless ADB, and emulator devices and preview the screen locally before signing in — local preview uses no ChatGPT quota. Skydive voice and text control require ChatGPT sign-in. Unlike the simulated onboarding demo below, these are real signed-out captures from a local test build (not a cloud session or signed release build).

<div align="center">
<img src="docs/assets/desktop-prelogin-devices-light.png" alt="Signed-out device discovery listing a USB Android phone and an Android emulator, with local preview available before ChatGPT sign-in (简体中文 UI)" width="880" height="598" loading="lazy" decoding="async" />
<br />
<sub>Device discovery while signed out · USB phone &amp; emulator list, light theme (简体中文 UI)</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/desktop-prelogin-preview-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/desktop-prelogin-preview-light.png" />
  <img src="docs/assets/desktop-prelogin-preview-light.png" alt="Real signed-out local preview of an OPPO PHY110 (Android 16, USB) showing Calculator with live preview frame rate and bitrate telemetry. Skydive control requires ChatGPT sign-in (light: English, dark: 简体中文 UI)" width="880" height="598" loading="lazy" decoding="async" />
</picture>
<br />
<sub>Real signed-out local preview · OPPO PHY110 Calculator over USB (light: 11 fps · 4.0 Mbps, English UI · dark: 1 fps · 4.0 Mbps, 简体中文 UI) — no quota used, local test build; frame rate and bitrate are capture-time readings, not sustained performance guarantees</sub>
</div>

### First-run guide · Interactive demo

On first launch, the desktop app plays a skippable particle-logo intro followed by a three-step guide (replayable anytime from Settings):

1. **Connect your phone** — preview your screen locally over USB, wireless ADB, or an emulator, even before signing in.
2. **Speak or type a command** — try a sample instruction and watch each simulated action in the activity timeline.
3. **Stop anytime** — halt immediately with **Stop** or `Esc`, and open Settings anytime with `⌘,` (`Ctrl+,` on Windows).

> [!NOTE]
> **Instructional demo only:** These screens show the desktop app's built-in onboarding walkthrough with a simulated phone and activity timeline. They are **not** evidence of live ChatGPT Skydive cloud sessions or real-device execution.

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/onboarding/particle-intro-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/onboarding/particle-intro-light.png" />
  <img src="docs/assets/onboarding/particle-intro-light.png" alt="Particle-logo intro of the desktop onboarding guide (简体中文 UI)" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>Particle-logo intro · light &amp; dark themes (简体中文 UI)</sub>
</div>

<details>
<summary>Three-step demo screenshots · light &amp; dark themes (English / 简体中文 / Deutsch UI)</summary>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/onboarding/desktop-onboarding-step1-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/onboarding/desktop-onboarding-step1-light.png" />
  <img src="docs/assets/onboarding/desktop-onboarding-step1-light.png" alt="Step 1: Connect your phone — simulated detection and local preview (dark: English, light: 简体中文)" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>1 · Connect your phone · simulated detection &amp; local preview (dark: English · light: 简体中文)</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/onboarding/desktop-onboarding-step2-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/onboarding/guide-step2-command.png" />
  <img src="docs/assets/onboarding/guide-step2-command.png" alt="Step 2: Speak or type a command — simulated WeChat activity timeline (dark: English, light: 简体中文)" width="880" height="597" loading="lazy" decoding="async" />
</picture>
<br />
<sub>2 · Speak or type a command · simulated activity timeline (dark: English · light: 简体中文)</sub>
</div>

<div align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/onboarding/desktop-onboarding-step3-dark.png" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/onboarding/guide-step3-narrow-de.png" />
  <img src="docs/assets/onboarding/guide-step3-narrow-de.png" alt="Step 3: Stop anytime — immediate stop and Settings in a narrow window (dark: English, light: Deutsch)" width="880" height="620" loading="lazy" decoding="async" />
</picture>
<br />
<sub>3 · Stop anytime · Esc to halt, Settings shortcut (dark: English · light: Deutsch, narrow window)</sub>
</div>

</details>

<a id="downloads"></a>

## Downloads · v0.3.1

[AtarisMio/skyphone](https://github.com/AtarisMio/skyphone) builds the desktop app and CLI on pushes to `feat/macos-iphone-usb`. These links point to the latest successful build. For iPhone, choose the Mac DMG or the Mac CLI for your processor. Both include iOS support.

Check the release notes on GitHub to see whether the Mac build you’re downloading is signed with a Developer ID and notarized by Apple. macOS may block builds that Apple hasn’t notarized.

On Mac, drag Skyphone from the DMG into Applications, replace the old copy and eject the disk image. For scripted updates, use `scripts/release/install_macos.py` with the compressed app and its checksums as described in `docs/release.md`.

- **Mac · Apple Silicon** [`skyphone_0.3.1_aarch64.dmg`](https://github.com/AtarisMio/skyphone/releases/latest/download/skyphone_0.3.1_aarch64.dmg) · [`skyphone_0.3.1_aarch64.app.tar.gz`](https://github.com/AtarisMio/skyphone/releases/latest/download/skyphone_0.3.1_aarch64.app.tar.gz)
- **Mac · Intel** [`skyphone_0.3.1_x64.dmg`](https://github.com/AtarisMio/skyphone/releases/latest/download/skyphone_0.3.1_x64.dmg) · [`skyphone_0.3.1_x64.app.tar.gz`](https://github.com/AtarisMio/skyphone/releases/latest/download/skyphone_0.3.1_x64.app.tar.gz)
- **Windows · x64** [`skyphone_0.3.1_x64-setup.exe`](https://github.com/AtarisMio/skyphone/releases/latest/download/skyphone_0.3.1_x64-setup.exe) · [`skyphone_0.3.1_x64_en-US.msi`](https://github.com/AtarisMio/skyphone/releases/latest/download/skyphone_0.3.1_x64_en-US.msi)
- **CLI · Mac** [`skyphone-v0.3.1-aarch64-apple-darwin.tar.gz`](https://github.com/AtarisMio/skyphone/releases/latest/download/skyphone-v0.3.1-aarch64-apple-darwin.tar.gz) · [`skyphone-v0.3.1-x86_64-apple-darwin.tar.gz`](https://github.com/AtarisMio/skyphone/releases/latest/download/skyphone-v0.3.1-x86_64-apple-darwin.tar.gz)
- **CLI · Windows** [`skyphone-v0.3.1-x86_64-pc-windows-msvc.zip`](https://github.com/AtarisMio/skyphone/releases/latest/download/skyphone-v0.3.1-x86_64-pc-windows-msvc.zip)
- **CLI · Linux** [`skyphone-v0.3.1-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/AtarisMio/skyphone/releases/latest/download/skyphone-v0.3.1-x86_64-unknown-linux-gnu.tar.gz)

[GitHub Releases](https://github.com/AtarisMio/skyphone/releases/latest) · [SHA256SUMS.txt](https://github.com/AtarisMio/skyphone/releases/latest/download/SHA256SUMS.txt) · [Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)

<details>
<summary>🖥️ Desktop App (macOS & Windows) · Node.js 22+</summary>

From the repository root · Rust 1.85+ · Node.js 22+

```bash
cd app && npm ci && npm run build
# app/
npm run build:app
```

</details>

<a id="quick-start"></a>

## CLI for computers

[![CI](https://github.com/AtarisMio/skyphone/actions/workflows/release.yml/badge.svg)](https://github.com/AtarisMio/skyphone/actions/workflows/release.yml) [![License](https://img.shields.io/badge/License-MIT-38bdf8?style=for-the-badge)](LICENSE) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![qybaihe/skyphone Trendshift #18 (2026-12-22)](https://img.shields.io/badge/Trendshift-%2318%20Today%20%C2%B7%202026--12--22-0284c7?style=for-the-badge&logo=github&logoColor=white)](https://trendshift.io/repositories/426851)

The steps below cover Android and require `adb` and USB debugging. For an iPhone, use the [macOS setup](#ios-simulator-and-device-support). Live Skydive control requires a paid ChatGPT account with access.

Using an AI agent? Start with [One-Sentence Setup](#one-sentence-setup) above, or follow the manual steps below.

### 1. Install

[↓ Downloads](#downloads)

**Build from source** (Rust **1.85+**):

```bash
# macOS system dependencies
brew install opus pkg-config android-platform-tools

# Ubuntu / Debian system dependencies
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Build & install the single-file CLI (add --features ios for iOS)
git clone https://github.com/AtarisMio/skyphone.git
cd skyphone
cargo install --path .
```

### 2. Sign In

```bash
# Recommended: opens your browser + localhost callback page
skyphone login

# Or reuse Codex CLI login (~/.codex/auth.json, or pass a path)
skyphone login --import-codex

# SSH / headless: open URL anywhere, paste redirected callback URL back
skyphone login --manual

# Check plan, expiry, and credentials path (never prints tokens)
skyphone login --status

# Switch accounts / re-authenticate
skyphone login --force

# Remove ~/.skyphone/auth.json (never deletes external --auth-file paths)
skyphone logout
```

Credentials are saved to `~/.skyphone/auth.json` (`0600`, auto-refreshed). Override with `--auth-file <path>` or `SKYPHONE_AUTH_FILE`.

### 3. Talk, Script, or Launch in One Step

```bash
# Two-command classic: talk to your phone (voice by default; type in terminal anytime)
skyphone run

# Or one-command setup & launch: auto-login, adb start, emulator auto-connect, prefetch, cleanup
skyphone up --voice

# speak into the Android 11+ phone mic instead of the computer
skyphone up --voice --mic phone

# lowest-latency voice tier (up to 10x quota)
skyphone up --voice --speed ultrafast

# Run a single bounded instruction and exit on completion
skyphone run --once --max-duration 60 --text "Open Settings and check battery usage"

# Verify scrcpy video + phone audio locally without signing in
skyphone run --dry-run --phone-audio
```

### 4. Wireless ADB & Emulator Presets

```bash
# Android 11+ wireless debugging (no-echo pairing code prompt)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# One-click emulator presets
# MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect mumu
# LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect ldplayer
# Nox: 127.0.0.1:62001 / 62025
skyphone connect nox
# BlueStacks: 127.0.0.1:5555
skyphone connect bluestacks

# Inspect devices, foldable displays, and negotiated stream sizes
skyphone devices --displays --json
```

---

</td>
</tr>
</table>
</div>

---

<a id="use-with-ai-agents"></a>

## 🤖 Use with AI Agents

Register the bundled [`skyphone` skill](skills/skyphone/SKILL.md) and stdio MCP server once, then let your coding agent diagnose and drive your phone autonomously:

```bash
# 1. Install SKILL.md into existing agent roots (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# Options: --agent codex|claude|agents|all · --dir <path> · --print · --force

# 2. Register the skyphone MCP server (backs up existing config to .bak)
# writes ~/.codex/config.toml
skyphone mcp install --agent codex

# merges ./.mcp.json
skyphone mcp install --agent claude

# merges ./.mcp.json
skyphone mcp install --agent cursor

# 3. Run an agent-friendly health check (JSON checks[] with executable fix commands)
skyphone doctor --json
```

Then prompt your agent naturally — e.g. *"Connect to my phone and open Settings to check battery usage"*. The agent will:

1. **Self-heal setup:** run `skyphone doctor --json` and execute each failing check's `fix` command (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch`, or `skyphone doctor --fix`).
2. **Act & verify:** run bounded tasks (`skyphone run --text "..." --once --max-duration 60`) or call direct MCP tools (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`).
3. **Stay resident when asked:** launch `skyphone up --voice --daemon`, inspect `skyphone status --json`, and clean up with `skyphone stop --all`.

### Bundled MCP Tools (`skyphone mcp`, protocol `2024-11-05`)

For repeated standalone actions, set the MCP server command to `skyphone mcp --control-idle-secs 10`. This keeps one **local screen capture** and control channel open for up to 10 idle seconds after a successful `tap`, `tap_text`, `swipe` or `nav`. The default is 0 (close after each action), maximum 60. Controlling another device, calling `stop_session` for this device or closing stdin releases the stream. No Skydive session is started.

| Tool | What it does | Needs Skydive sign-in? |
| :--- | :--- | :---: |
| `list_devices` | List online devices, model, OS version, resolution, and displays | No |
| `screenshot` | Capture the current screen as a PNG image; optional crop/zoom (`x`, `y`, `width`, `height` or `center_x`, `center_y`, `size` small/medium/large) reports crop origin and scale for mapping back to full-screen pixels | No |
| `tap` / `swipe` | Coordinate tap or timed swipe mapped through `GeometrySnapshot` | No |
| `tap_text` | Find a UIAutomator element by text / content-desc and tap its center | No |
| `launch_app` | Launch by package or alias (`wechat`, `camera`, `settings`, ...) | No |
| `list_notifications` | Read active phone notifications (`include_ongoing`, optional `package` filter) | No |
| `nav` | System navigation (`back`, `home`, `recents`, `notifications`) | No |
| `start_session` | Start a real-time Skydive session (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | Yes |
| `send_instruction` | Send follow-up text into a running session | Yes |
| `stop_session` | Stop one device's session or all active sessions | — |

---

<a id="how-skyphone-works"></a>

## ⚙️ How skyphone Works · CLI

**⚡ Zero-Transcode WebRTC**

`scrcpy-server` v5.1 (SHA-256 verified auto-download) encodes H.264 once in the phone's hardware MediaCodec. `skyphone` packetizes Annex-B directly into RTP (`STAP-A` / `FU-A` / `AP`) at **~2% CPU** and **17–24 fps** measured, with SDP-verified H.265 fallback.

**🎯 Atomic Geometry, Any Screen**

No hardcoded resolutions. Streams scale from `wm size` to 16px-aligned frames (`--max-long-edge 1056`) over an atomic 3-layer snapshot (**Wire → Video → Pixel**). Hot-swap portrait, landscape, and foldable displays, or drive multiple phones concurrently on isolated `scid`s and ports.

**🤖 Agent-Native by Default**

`skyphone skill install` and `skyphone mcp install` wire Codex, Claude Code, and Cursor in one step. Agents self-diagnose via `skyphone doctor --json` (executable `fix` commands), run bounded tasks with `run --once`, or stay resident with `up --daemon`.

```mermaid
flowchart LR
  subgraph IN["1 · Input"]
    MIC["Microphone (48 kHz PCM)"] --> MIX["PCM Mixer → Opus RTP"]
    AUD["Phone Audio (scrcpy Opus, Android 11+)"] --> MIX
    TXT["Terminal / MCP Text"]
    UIA["UIAutomator XML (--uiautomator)"] --> TXT
  end

  subgraph BRIDGE["2 · skyphone Rust Core"]
    ADP["DeviceAdapter (Android scrcpy v5.1 / Emulator / iOS USB + WDA)"]
    H264["H.264 / H.265 Annex-B → STAP-A / FU-A RTP"]
    GEO["Atomic GeometrySnapshot (Wire → Video → Pixel)"]
    CTL["scrcpy / WDA W3C Actions"]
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
| **Android · Multi-device isolation** | Per-device random `scid` (`localabstract:scrcpy_<scid>`), dynamic `adb forward` port, `GeometryTracker`, and `SessionRegistry` entry. | `--device A --device B` runs concurrent sessions without socket or coordinate collisions. |
| **Human-like input & text** | Edge back/home/recents gestures, two-finger pinch zoom, inertial fling, long-press, and UTF-8 clipboard paste with automatic clipboard restore. | Handles modern gesture navigation and non-ASCII messaging out of the box. |

---

<a id="speed-tiers-and-latency"></a>

## ⚡ Speed Tiers & Latency

Choose `--speed` on `run` / `up` / `serve` (or `speed` in MCP `start_session`) to trade latency against quota:

| Flag | `session.model` | Behavior | Quota impact |
| :--- | :--- | :--- | :--- |
| `--speed default` *(default)* | `sd-fast` | Balanced responsiveness for QA, automation, and long sessions | 1× baseline |
| `--speed ultrafast` | `sd-ultrafast` | Lowest response latency for interactive voice control | **Up to 10×** quota usage (per OpenAI) |
| `--model <slug>` | `<slug>` | Explicit model override (takes precedence over `--speed`; must match `^[a-z0-9][a-z0-9_-]{0,63}$`) | Depends on model |

Combine with `--reasoning low|medium|high|xhigh` (default `low`) to tune per-step deliberation.

### Measured Performance & Verification

| Metric | Measured / Default | Scope & notes |
| :--- | :--- | :--- |
| **Startup to session ready** | **~1.4–2.3 s** | Local Android device + WebRTC handshake on tested hardware/network |
| **Median per-step action interval** | **~0.93 s** | End-to-end model command → scrcpy injection loop |
| **Android video CPU / frame rate** | **~2% CPU · 17–24 fps** | Hardware H.264 passthrough; no host video decode |
| **Android control injection** | **~2 ms** | Local scrcpy control socket write |
| **Android CLI · USB / wireless stream tiers** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | RTCP loss & RTT adaptive bitrate (`--no-adaptive-bitrate` to disable) |
| **[iPhone 12 over USB](#ios-simulator-and-device-support)** | **29.99 fps · 262 ms median tap feedback** | iOS 17.6.1, local H.264 output at 480×1056, 24 taps |
| **iOS Simulator pipeline** | **~19.7 fps · ~49 ms capture+encode** | iPhone 17 Simulator (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; W3C tap HTTP RTT ~0.58 s |
| **Automated verification** | **Unit, integration & mock-device tests · Ubuntu + macOS CI** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([workflow](.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## 📊 Feature Matrix

| Capability | Android (USB / Wireless) | Emulators (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| H.264 video uplink (`packetization-mode=1`) | **Zero-transcode** (`scrcpy` v5.1) | **Zero-transcode** | Wired iPhone → VideoToolbox on Mac, or WDA MJPEG → OpenH264 |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` or SDP-negotiated H.265 endpoints; SDP-gated auto-fallback (`--no-codec-fallback` to disable) | Yes | No |
| Resolution / rotation / foldable adaptation | Yes (`--displays`, `--display`, auto-follow) | Yes | @2x/@3x UIKit point mapping, portrait & landscape |
| Touch, drag, scroll, gestures, pinch, fling | Yes (32B multi-pointer scrcpy control) | Yes | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| Voice input (`cpal` + Opus 48 kHz) | Yes (default in interactive `run`) | Yes | Yes (`run --ios`) |
| Phone microphone input (`--mic phone`, Android 11+) | Yes (scrcpy `audio_source=mic` Opus) | Yes | No |
| Phone audio uplink (`--phone-audio`, Android 11+) | Yes (scrcpy Opus socket, mic-mixed) | Yes | No |
| UIAutomator hybrid grounding (`--uiautomator`, `tap_text`) | Yes | Yes | No |
| Quick app launch (`skyphone open`, `launch_app`) | Yes (20+ CN/EN aliases + brand camera probing) | Yes | Yes (`skyphone open settings --device <udid>`) |
| UTF-8 paste + clipboard restore | Yes (`--no-clipboard-restore` to opt out) | Yes | WDA pasteboard / text actions |
| Discovery & pairing | `adb`, wireless `pair` / `connect`, backoff reconnect | One-click presets | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| MCP server, Agent Skill, HTTP API, multi-device | Yes | Yes | One iPhone per live USB session |

---

<a id="ios-simulator-and-device-support"></a>

## 📱 iOS on Mac

**Preview a physical iPhone.** Connect one unlocked iPhone by USB, trust the Mac and allow Camera access when prompted. Skyphone captures the display with CoreMediaIO and AVFoundation and encodes H.264 with VideoToolbox. You can leave QuickTime Player and iPhone Mirroring closed.

Select the phone in the signed-out desktop app, or run the offline check below from the extracted [Mac CLI](#downloads) directory. Neither requires WebDriverAgent (WDA) or a ChatGPT login. Device discovery needs one of `devicectl` (Xcode), `cfgutil` or `idevice_id` (`brew install libimobiledevice`).

```bash
./skyphone devices --platform ios
UDID='YOUR_IPHONE_UDID'  # Replace with the identifier shown above
./skyphone run --ios --device "$UDID" --ios-video usb --dry-run --dry-run-secs 10
```

Look for `source` set to `usb_videotoolbox` with a positive frame count. To build from source with Xcode, Rust, `opus` and `pkg-config`, run `export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"` and `cargo build --locked --release --features ios` at the repository root, then run the examples from `target/release`.

**Control the iPhone.** Set up Xcode once on this Mac with a local Apple Development signing identity and a team that can run tests on the iPhone. Pair and unlock the phone, enable [Developer Mode](https://developer.apple.com/documentation/xcode/enabling-developer-mode-on-a-device/) and accept any device trust prompts. Local controls work without signing in. For text instructions, select a local model or sign in to a Skydive-enabled account. Voice requires Skydive.

With Auto-connect enabled, plug in one iPhone or select the intended phone if several devices are online. On the first control request, Xcode builds, signs, installs and starts the bundled WebDriverAgent (WDA) test while the USB preview stays open. USB forwarding uses a temporary Mac loopback port bound to that phone. No `iproxy`, Appium server or separate WDA checkout is needed. If setup fails, the desktop keeps the local preview open and offers a retry.

- When WDA stops, Skyphone attempts to restart it and refresh touch coordinates. After a USB replug, Auto-connect restores the same iPhone’s local preview. Disconnecting the device manually cancels a pending reconnect.
- If several signing teams are eligible, set `SKYPHONE_WDA_TEAM` to the intended Team ID. For a self-managed endpoint, set `SKYPHONE_WDA_URL` or pass `--wda-url` to bypass automatic setup. The simulator and WDA video paths still use an external WDA.
- Simply watching the local preview or using USB `--dry-run` skips signing and installation. The first tap, swipe or button press starts local XCTest control. Live USB control also works from the CLI.

```bash
./skyphone login
./skyphone run --ios --device "$UDID" --ios-video usb --text "Open Settings and scroll down" --once
```

Use `--voice` in place of `--text "Open Settings and scroll down" --once` for the Mac microphone. Press `Ctrl+C` to stop.

**Simulator or WDA video.** For a booted simulator, run WDA with `CODE_SIGNING_ALLOWED=NO` and use `./skyphone run --ios --device YOUR_SIMULATOR_UDID --ios-video wda --dry-run`. WDA video uses MJPEG on port `9100` by default. On a physical device, forward that port alongside `8100` only if using WDA video.

**Local test on an iPhone 12 running iOS 17.6.1.** Each default configuration ran twice, with 24 portrait taps per configuration. Timing starts when the Mac begins handling a tap and ends at the first H.264 packet showing the test app’s color change. This excludes model time, cloud transport and display rendering.

| Default configuration | Measured fps | Tap P50 | Tap P95 |
| --- | ---: | ---: | ---: |
| Upstream WDA video, 15 fps target | 14.49 | 520 ms | 786 ms |
| This fork, USB video, 30 fps target | 29.99 | 262 ms | 387 ms |

The fork also reuses the WDA session and screen geometry while orientation is stable. [USB setup and additional measurements in Chinese](docs/iphone-usb.md)

---

<a id="command-reference"></a>

## 📖 Command Reference

Use `--auth-file <path>` (`SKYPHONE_AUTH_FILE`) or `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`) before or after a subcommand. Skyphone looks for ADB in `PATH`, then `SKYPHONE_ADB`, then on macOS in the configured Android SDK, Android Studio’s default SDK and Homebrew. It tries MuMu’s bundled ADB last.

### Authentication

- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - Browser OAuth 2.0 PKCE against ChatGPT by default (clickable URL, local callback page on `localhost:1455/auth/callback`, and a plan notice if on Free or without an active paid subscription). `--manual` pastes the callback URL on SSH/headless hosts; `--force` signs in again even if valid credentials exist; `--status` prints plan/expiry/path and exits non-zero if signed out.
- **`skyphone logout`**
  - Removes saved credentials inside `~/.skyphone/`; refuses to delete external `--auth-file` paths.

### Agent Onboarding & Background Sessions

- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - Checks binary, auth, network, `adb`, devices, `scrcpy_server`, device state, and microphone; returns `ok` / `warn` / `fail` plus executable `fix` commands. `--prefetch` downloads `scrcpy-server`; `--fix` cleans orphaned scrcpy `app_process` and stale `adb forward` entries.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - One-command startup: login check (auto-imports Codex credentials with `--import-codex` or non-interactive stdin), `adb start-server`, emulator auto-connect, scrcpy prefetch, residue cleanup, then `run`. `--daemon` detaches into `~/.skyphone/run/<serial>.pid` and `<serial>.log`.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Inspect and gracefully stop (`SIGTERM`) background `up --daemon` sessions.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Installs the bundled [`skills/skyphone/SKILL.md`](skills/skyphone/SKILL.md) into existing agent skill directories (`all` by default; never overwrites without `--force`).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - Writes or merges MCP client configuration (backs up existing files to `.bak`, skips if already configured).

### Devices, Apps & Navigation

- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Android 11+ wireless debugging pairing (`SKYPHONE_PAIR_CODE` env supported).
- **`skyphone connect <ip:port|preset>`** — Wireless ADB connect; presets: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — List Android and/or iOS devices, DPI/points, stream size, and displays (`--platform ios` requires `--features ios`).
- **`skyphone open <app|package> [--device <serial|udid>]`** — Launch by package or alias (`wechat`, `alipay`, `camera` brand-probed, `settings`, and 20+ CN/EN app aliases).
- **`skyphone notifications [--device <serial>] [--include-ongoing <true|false>] [--package <alias|package>] [--json]`** — Read current active phone notifications (messages, verification codes, delivery status) newest-first via `dumpsys notification --noredact` (falls back automatically when `--noredact` is unsupported).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — Inject system gestures or keyevents.

### Real-Time Sessions & Servers

- **`skyphone run [--device A --device B ...] [--ios] [--ios-video usb|wda] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Android supports concurrent sessions (USB `4 Mbps @ 24 fps`, wireless `2 Mbps @ 15 fps`). `--ios` controls one device via WDA (automatically managed over USB on macOS, or set `SKYPHONE_WDA_URL` to use an existing endpoint). `--mic computer|phone` selects the voice mic (default `computer`; `phone` captures the Android 11+ device mic via scrcpy `audio_source=mic` with fallback to `mic-voice-communication` / `mic-voice-recognition`, conflicts with `--phone-audio`, and is unsupported on `--ios`).
  - `--ios-video usb|wda` overrides `SKYPHONE_IOS_VIDEO` and requires `--ios`. A wired iPhone on macOS with local WDA settings defaults to USB capture (30 fps). Simulators, remote WDA and custom MJPEG URLs default to WDA (15 fps). Both target 2 Mbps.
  - **Codec & fallback:** Skydive (`/realtime/sd`) currently negotiates **H.264 only**; `--video-codec h265` is for `--dry-run` or endpoints whose SDP answer negotiates H.265. If H.264 stalls, auto-fallback switches to H.265 only when the remote SDP negotiated H.265 (otherwise H.264 capture is restarted); `--no-codec-fallback` disables this automatic fallback/restart.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Runs the stdio JSON-RPC 2.0 MCP server for Claude Code, Codex, Cursor, and other MCP clients. `start_session` accepts `"mic": "computer|phone"` (invalid values return an error).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - Local HTTP API: `GET /healthz`, `GET /v1/sessions`, `GET /v1/notifications` (`?serial=...&include_ongoing=true&package=...`), `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` or `{}` for all).

---

<a id="prerequisites-and-limits"></a>

## ⚠️ Prerequisites & Limits

- **scrcpy-server v5.1:** Auto-downloaded on first use to `~/.skyphone/bin/scrcpy-server-v5.1` with SHA-256 verification (`SKYPHONE_SCRCPY_SERVER` to override, or `skyphone doctor --prefetch`).
- **ChatGPT plan:** **ChatGPT Plus, Pro, and ProMax** are all supported for `/realtime/sd` model-driven sessions; an active paid ChatGPT subscription is required (Free accounts are not supported for realtime Skydive control).
- **Skydive video codec:** `/realtime/sd` SDP answers currently negotiate **H.264 only** — keep `--video-codec h264` for Skydive sessions. H.265 is supported for `--dry-run` and endpoints that negotiate H.265 in their SDP answer.
- **Android OEM security settings (video works, taps do nothing):**
  - **Xiaomi / Redmi / POCO:** enable *USB debugging (Security settings)* in Developer options.
  - **OPPO / OnePlus / realme:** enable USB simulated taps and *Disable permission monitoring* in Developer options.
  - **vivo / iQOO:** enable *USB simulated clicks* in Developer options.
  - `skyphone` detects `INJECT_EVENTS` / `SecurityException` failures and logs brand-specific guidance without killing the session.
- **Android black frames** — A black preview does not mean that control has stopped. End the session or enter **Private input** and wait for confirmation before handling passwords.
- **macOS microphone:** Grant Microphone permission to your terminal / IDE in *System Settings → Privacy & Security → Microphone*, or use `--text`.
- **No built-in action gating:** There are no confirmation dialogs, app allow/block lists, or rate limits. Stop controls are `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop`, and MCP `stop_session`.

---

<a id="faq"></a>

## ❓ FAQ

<details>
<summary><strong>Can I use skyphone with ChatGPT Plus or an API key?</strong></summary>

Yes — **ChatGPT Plus, Pro, and ProMax** all work with an active paid ChatGPT subscription. Realtime control calls ChatGPT's `/realtime/sd` endpoint using your ChatGPT sign-in (browser OAuth or imported Codex CLI credentials), not a platform API key. Free accounts need an active paid subscription for Skydive sessions. Direct MCP device tools (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `list_notifications`, `nav`) do not use Skydive and work without a plan.

</details>

<details>
<summary><strong>How do I sign in on a remote server or inside Codex CLI?</strong></summary>

Inside Codex (or any machine with `~/.codex/auth.json`), run `skyphone login --import-codex` — or `skyphone up`, which imports Codex credentials automatically when stdin is non-interactive. On SSH/headless hosts, run `skyphone login --manual`, open the printed URL in any browser, and paste the redirected `http://localhost:1455/auth/callback?code=...&state=...` address back into the terminal (the browser page failing to load is expected).

</details>

<details>
<summary><strong>Why does the screen go black on payment or password pages?</strong></summary>

Some apps set Android’s [`FLAG_SECURE`](https://developer.android.com/security/fraud-prevention/activities) to restrict screen capture. The normal WebRTC session can remain open and frames can resume as soon as the page changes. Use **Private input** on Mac or disconnect first.

</details>

<details>
<summary><strong>Does skyphone confirm before sending messages or making purchases?</strong></summary>

No. `skyphone` is deliberately non-blocking: any screen ADB can mirror can be operated by the model. Use bounded prompts, test on secondary devices or emulators first, and stop sessions immediately with `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop`, or MCP `stop_session`.

</details>

---

<a id="contributing"></a>

## 🤝 Contributing

Contributions are welcome — especially real-device compatibility reports, gesture/resolution edge cases, and MCP tooling improvements. Run the same checks as [CI](.github/workflows/ci.yml) before opening a pull request:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Brand assets live in [`docs/assets/logo.svg`](docs/assets/logo.svg) (frosted-glass app icon) and [`docs/assets/logo-mark.svg`](docs/assets/logo-mark.svg) (monochrome menu-bar / favicon template).

## 🧩 More Projects by [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — Open-source Counter-REA blue-defense MCP &amp; CLI that protects your software releases against AI reverse-engineering agents.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Native desktop &amp; mobile workspace unifying AI bots with multi-agent collaboration rooms and approval-gated local MCP.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Coding agent harness with a tiny judgment kernel.

<a id="license"></a>

## ⚖️ License

ChatGPT and Skydive are trademarks of OpenAI.

The [MIT License](LICENSE) covers Skyphone’s own code. [Third-party components and assets](LICENSES/README.md) retain their original licenses.

Copyright skyphone contributors

## ⭐ Star History

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

Supported community: [LINUX DO](https://linux.do) · [Discussions](https://github.com/qybaihe/skyphone/discussions)

</div>
