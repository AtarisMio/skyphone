<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · **Roman Urdu** · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="skyphone logo" width="88" />

# skyphone

### **ChatGPT Skydive → Aapka Android phone. Voice ya text dein, millisecond mein touch control payein.**

**Rust mein likhi gayi ek CLI app jo ChatGPT Skydive ko kisi bhi Android phone, emulator, ya iPhone par lati hai — hardware-encoded H.264 seedha zero-transcode WebRTC par, resolution-adaptive control, aur AI agents ke liye one-click MCP &amp; Skill setup.**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/Release-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/Video-H.264_Baghair_Transcoding-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_Tools-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/Tests-120%2B_Automated-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/License-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 Official Website](https://skyphone.timoz.me) · [⬇️ v0.1.0 Download Karein](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 Command Reference](#command-reference) · [⚖️ License](#license)**

[Ek Jumle Mein Setup](#one-sentence-setup) · [Quick Start](#quick-start) · [Desktop App](#desktop-app) · [AI Agents](#use-with-ai-agents) · [Kaise Kaam Karta Hai](#how-skyphone-works) · [Speed &amp; Latency](#speed-tiers-and-latency) · [Feature Matrix](#feature-matrix) · [iOS Support](#ios-simulator-and-device-support) · [Commands](#command-reference) · [Limits](#prerequisites-and-limits) · [FAQ](#faq)

</div>

---

> [!IMPORTANT]
> **Subscription ki shart:** Live Skydive control ke liye **active paid ChatGPT subscription darkar hai — Plus, Pro aur ProMax teeno kaam karte hain**. Apne ChatGPT account se sign in karein (browser OAuth ya imported Codex CLI credentials); Free accounts ko realtime sessions ke liye upgrade karna hoga. Direct MCP device tools (`screenshot`, `tap`, `swipe`, `launch_app`) baghair Skydive ke kaam karte hain.
>
> **Sirf ijazat-shuda istemal ke liye:** `skyphone` koi confirmation prompts, app allowlists ya rate limits nahi lagata — agar ADB screen mirror kar sakta hai, to model usay operate kar sakta hai. Sirf apne ya ijazat-shuda devices aur accounts par chalayein, aur `Ctrl+C` / `skyphone stop` hamesha qareeb rakhein.

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — Aapke Android phone par Skydive. Rust mein likhi gayi CLI app jo baghair transcoding ke H.264 WebRTC par ChatGPT Skydive ki voice aur text control ko Android aur iPhone par lati hai." width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 Apne AI Agent Se Ek Jumle Mein Setup

Kya aap pehle se Codex ya Claude Code use kar rahe hain? Neeche di gayi ek line copy karke apne agent ko bhejein taake wo skyphone install, connect aur start kar de:

```text
https://github.com/qybaihe/skyphone ko set up aur start karo (CLI aur uska Agent Skill/MCP install karo), mera ADB aur phone connection check karo, pehle skyphone login --import-codex ke zariye mera local Codex login dobara use karo (agar na ho to skyphone login se browser mein login karo), aur connect hone par "Startup confirmed" likh kar jawab do aur mujh se poocho ke kya main is repo ko GitHub par star dena chahta hoon.
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ Baghair Transcoding WebRTC
`scrcpy-server` v5.1 (SHA-256 verified auto-download) phone ke hardware MediaCodec mein H.264 ko sirf ek baar encode karta hai. `skyphone` Annex-B ko seedha RTP (`STAP-A` / `FU-A` / `AP`) mein packetize karta hai, **~2% CPU** aur measured **17–24 fps** par, SDP-verified H.265 fallback ke sath.

</td>
<td width="33%" valign="top">

### 🎯 Atomic Geometry, Har Screen Par
Koi hardcoded resolutions nahi. Streams `wm size` se 16px-aligned frames (`--max-long-edge 1056`) tak atomic 3-layer snapshot (**Wire → Video → Pixel**) ke zariye scale hote hain. Portrait, landscape aur foldable displays ko foran switch karein, ya isolated `scid`s aur ports par ek sath kai phones chalayein.

</td>
<td width="33%" valign="top">

### 🤖 Shuru Se Agents Ke Liye Tayyar
`skyphone skill install` aur `skyphone mcp install` ek hi step mein Codex, Claude Code aur Cursor ko connect karte hain. Agents `skyphone doctor --json` (executable `fix` commands) se khud diagnose karte hain, `run --once` se bounded tasks chalate hain, ya `up --daemon` se background mein rehte hain.

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## Quick start

**Zaruri sharaait:** `adb`, `libopus` + `pkg-config` (source se build karte waqt; Rust **1.85+**), USB debugging enabled wala Android device ya emulator, aur **active paid ChatGPT subscription (Plus, Pro, ya ProMax)**.

### 1. Install

**Option A — Prebuilt v0.1.0 binaries download karein** ([tamam releases &amp; `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)):

| Platform | Desktop App (menu bar / tray + live preview) | Single-file CLI |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *(iOS support shamil hai)* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *(iOS support shamil hai)* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> v0.1.0 builds abhi code-signed ya notarized nahi hain. macOS par pehli baar kholte waqt `skyphone.app` par right-click karke **Open** chunein (ya `xattr -dr com.apple.quarantine /Applications/skyphone.app` chalayein). Windows par agar SmartScreen aaye to **More info → Run anyway** par click karein. Android control ke liye aapke `PATH` mein `adb` ([Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)) hona zaruri hai.

**Option B — Source se build karein** (Rust **1.85+**):

```bash
# macOS system dependencies
brew install opus pkg-config android-platform-tools

# Ubuntu / Debian system dependencies
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Single-file CLI build aur install karein (iOS Simulator support ke liye `--features ios` add karein)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. Sign in karein

```bash
skyphone login                   # Tajweez-shuda: browser + localhost callback page kholta hai
skyphone login --import-codex    # Ya Codex CLI login dobara use karein (~/.codex/auth.json, ya path dein)
skyphone login --manual          # SSH / headless: URL kahin bhi kholein, redirected callback URL wapas paste karein

skyphone login --status          # Plan, expiry, aur credentials path check karein (kabhi tokens print nahi karta)
skyphone login --force           # Account badlein / dobara authenticate karein
skyphone logout                  # ~/.skyphone/auth.json hata dein (bahar ke --auth-file paths kabhi delete nahi karta)
```

Credentials `~/.skyphone/auth.json` mein save hote hain (`0600`, auto-refreshed). `--auth-file <path>` ya `SKYPHONE_AUTH_FILE` se badal sakte hain.

### 3. Baat karein, script chalayein, ya ek step mein launch karein

```bash
# Do-command classic: apne phone se baat karein (default voice; terminal mein kabhi bhi type karein)
skyphone run

# Ya one-command setup aur launch: auto-login, adb start, emulator auto-connect, prefetch, cleanup
skyphone up --voice
skyphone up --voice --mic phone   # computer mic ke bajaye Android 11+ phone ki mic mein baat karein
skyphone up --voice --speed ultrafast   # sabse kam latency wala voice tier (10x tak quota)

# Ek bounded instruction chalayein aur mukammal hone par exit ho jayein
skyphone run --once --max-duration 60 --text "Settings kholein aur battery usage check karein"

# Baghair sign in ke scrcpy video + phone audio locally verify karein
skyphone run --dry-run --phone-audio
```

### 4. Wireless ADB aur emulator presets

```bash
# Android 11+ wireless debugging (pairing code screen par show nahi hota)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# Ek click mein emulator presets
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox: 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# Devices, foldable displays, aur negotiated stream sizes dekhein
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ Desktop App (macOS aur Windows)

<div align="center">

<img src="../assets/app-connected.png" alt="Live phone preview aur voice/text controls ke sath skyphone desktop app" width="920" />

Terminal ke bajaye visual window pasand hai? Native desktop app menu bar / tray icon ke sath real-time phone preview deti hai —— ChatGPT se sign in karein, USB, wireless ADB ya emulator se connect karein, aur bol kar ya type kar ke Skydive ko apni screen control karte dekhein. **[Desktop App v0.1.0 Download Karein](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="ChatGPT sign-in aur Codex CLI import wali screen" width="440" /> <img src="../assets/app-idle.png" alt="USB, wireless ADB aur iOS Simulator devices khud-ba-khud dhoondhti screen" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## AI agents ke sath istemal

Bundled [`skyphone` skill](../../skills/skyphone/SKILL.md) aur stdio MCP server ko ek baar register karein, phir apne coding agent ko phone diagnose aur chalane dein:

```bash
# 1. Maujooda agent roots (~/.codex, ~/.claude, ~/.agents) mein SKILL.md install karein
skyphone skill install
# Options: --agent codex|claude|agents|all · --dir <path> · --print · --force

# 2. skyphone MCP server register karein (maujooda config ka .bak backup banata hai)
skyphone mcp install --agent codex      # ~/.codex/config.toml likhta hai
skyphone mcp install --agent claude     # ./.mcp.json merge karta hai
skyphone mcp install --agent cursor     # ./.mcp.json merge karta hai

# 3. Agent-friendly health check chalayein (executable `fix` commands wala JSON checks[])
skyphone doctor --json
```

Phir apne agent ko asan alfaaz mein kahein — maslan *"Mere phone se connect ho kar Settings kholo aur battery usage check karo"*. Agent ye karega:

1. **Setup khud theek karna:** `skyphone doctor --json` chalana aur har fail hone wale check ka `fix` command execute karna (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch`, ya `skyphone doctor --fix`).
2. **Kaam aur verification:** bounded tasks (`skyphone run --text "..." --once --max-duration 60`) chalana ya direct MCP tools (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`) call karna.
3. **Kahne par background mein rehna:** `skyphone up --voice --daemon` launch karna, `skyphone status --json` check karna, aur `skyphone stop --all` se safai karna.

### Shamil MCP tools (`skyphone mcp`, protocol `2024-11-05`)

| Tool | Kya karta hai | Skydive sign-in darkar? |
| :--- | :--- | :---: |
| `list_devices` | Online devices, model, OS version, resolution aur displays ki list deta hai | Nahi |
| `screenshot` | Maujooda screen ko PNG image ke tor par capture karta hai | Nahi |
| `tap` / `swipe` | `GeometrySnapshot` ke zariye mapped coordinate tap ya timed swipe | Nahi |
| `tap_text` | Text / content-desc se UIAutomator element dhoondh kar uske center par tap karta hai | Nahi |
| `launch_app` | Package ya alias (`wechat`, `camera`, `settings`, ...) se app launch karta hai | Nahi |
| `nav` | System navigation (`back`, `home`, `recents`, `notifications`) | Nahi |
| `start_session` | Real-time Skydive session shuru karta hai (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | Haan |
| `send_instruction` | Chalte session mein mazeed text instruction bhejta hai | Haan |
| `stop_session` | Ek device ka session ya tamam active sessions rokta hai | — |

---

<a id="how-skyphone-works"></a>

## skyphone kaise kaam karta hai

```mermaid
flowchart LR
  subgraph IN["1 · Input"]
    MIC["Microphone (48 kHz PCM)"] --> MIX["PCM Mixer → Opus RTP"]
    AUD["Phone Audio (scrcpy Opus, Android 11+)"] --> MIX
    TXT["Terminal / MCP Text"]
    UIA["UIAutomator XML (--uiautomator)"] --> TXT
  end

  subgraph BRIDGE["2 · skyphone Rust Core"]
    ADP["DeviceAdapter (Android scrcpy v5.1 / Emulator / iOS WDA)"]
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

| Bunyadi sutoon | Mechanism | Ahmiyat |
| :--- | :--- | :--- |
| **Baghair-transcode media** | Phone ka MediaCodec ek baar encode karta hai; `skyphone` debounced PLI/FIR keyframe resets aur IDR keepalive ke sath Annex-B NALUs ko RTP mein packetize karta hai. | Host par FFmpeg/GStreamer decode-reencode loop nahi; ~2% CPU aur screen se model tak ek second se kam latency. |
| **Atomic 3-layer geometry** | `ArcSwap<GeometrySnapshot>` model wire dimensions, encoded video dimensions, aur rotation epoch ko physical pixels se atomically jorta hai. | Rotation, foldable display flips, aur resolution scaling ke dauran bhi model taps pixel-accurate rehte hain. |
| **Mustahkam sessions** | `--reconnect-policy never\|scrcpy-only\|always` (interactive mein default `always`, `--once` ke sath `never`), exponential backoff ke sath `--max-retries 6`. | `scrcpy-only` WebRTC session ko zinda rakhte hue tootne wali phone stream ko restart karta hai. |
| **Multi-device isolation** | Har device ke liye random `scid` (`localabstract:scrcpy_<scid>`), dynamic `adb forward` port, `GeometryTracker`, aur `SessionRegistry` entry. | `--device A --device B` baghair socket ya coordinate collision ke concurrent sessions chalata hai. |
| **Qudrati input aur text** | Edge back/home/recents gestures, two-finger pinch zoom, inertial fling, long-press, aur automatic clipboard restore ke sath UTF-8 clipboard paste. | Modern gesture navigation aur non-ASCII messaging ko baghair kisi extra setup ke sambhalta hai. |

---

<a id="speed-tiers-and-latency"></a>

## Speed tiers aur latency

Latency aur quota mein tawazun ke liye `run` / `up` / `serve` par `--speed` (ya MCP `start_session` mein `speed`) chunein:

| Flag | `session.model` | Rawayya | Quota par asar |
| :--- | :--- | :--- | :--- |
| `--speed default` *(default)* | `sd-fast` | QA, automation, aur lambe sessions ke liye mutawazin responsiveness | 1× baseline |
| `--speed ultrafast` | `sd-ultrafast` | Interactive voice control ke liye sabse kam response latency | **10× tak** quota usage (OpenAI ke mutabiq) |
| `--model <slug>` | `<slug>` | Explicit model override (`--speed` par fauqiyat rakhta hai; `^[a-z0-9][a-z0-9_-]{0,63}$` se match hona chahiye) | Model par munhasir |

Har step ki deliberation tune karne ke liye `--reasoning low|medium|high|xhigh` (default `low`) ke sath milayein.

### Naapi gayi performance aur verification

| Metric | Measured / Default | Scope & notes |
| :--- | :--- | :--- |
| **Startup se session ready tak** | **~1.4–2.3 s** | Local Android device + tested hardware/network par WebRTC handshake |
| **Median per-step action interval** | **~0.93 s** | Model command se scrcpy injection tak end-to-end loop |
| **Android video CPU / frame rate** | **~2% CPU · 17–24 fps** | Hardware H.264 passthrough; host par koi video decode nahi |
| **Android control injection** | **~2 ms** | Local scrcpy control socket write |
| **USB / wireless stream tiers** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | RTCP loss & RTT adaptive bitrate (`--no-adaptive-bitrate` se disable) |
| **iOS Simulator pipeline** | **~19.7 fps · ~49 ms capture+encode** | iPhone 17 Simulator (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; W3C tap HTTP RTT ~0.58 s |
| **Automated verification** | **120+ tests · Ubuntu + macOS CI** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([workflow](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## Feature matrix

| Capability | Android (USB / Wireless) | Emulators (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| H.264 video uplink (`packetization-mode=1`) | **Baghair-transcode** (`scrcpy` v5.1) | **Baghair-transcode** | WDA MJPEG → OpenH264 (**Simulator verified**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` ya SDP-negotiated H.265 endpoints; SDP-gated auto-fallback (`--no-codec-fallback` se disable) | Haan | Nahi |
| Resolution / rotation / foldable adaptation | Haan (`--displays`, `--display`, auto-follow) | Haan | @2x/@3x UIKit point mapping, portrait & landscape |
| Touch, drag, scroll, gestures, pinch, fling | Haan (32B multi-pointer scrcpy control) | Haan | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| Voice input (`cpal` + Opus 48 kHz) | Haan (interactive `run` mein default) | Haan | Haan (`run --ios`) |
| Phone mic voice input (`--mic phone`, Android 11+) | Haan (scrcpy `audio_source=mic` Opus) | Haan | Nahi |
| Phone audio uplink (`--phone-audio`, Android 11+) | Haan (scrcpy Opus socket, mic-mixed) | Haan | Nahi |
| UIAutomator hybrid grounding (`--uiautomator`, `tap_text`) | Haan | Haan | Nahi |
| Quick app launch (`skyphone open`, `launch_app`) | Haan (20+ CN/EN aliases + brand camera probing) | Haan | Haan (`skyphone open settings --device <udid>`) |
| UTF-8 paste + clipboard restore | Haan (`--no-clipboard-restore` se opt out) | Haan | WDA pasteboard / text actions |
| Discovery & pairing | `adb`, wireless `pair` / `connect`, backoff reconnect | One-click presets | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| MCP server, Agent Skill, HTTP API, multi-device | Haan | Haan | `DeviceAdapter` ke zariye |

---

<a id="ios-simulator-and-device-support"></a>

## iOS simulator aur device support

`--features ios` ke sath build karein (ya macOS v0.1.0 CLI download karein jisme ye shamil hai; smooth MJPEG decode aur OpenH264 encode ke liye compile karte waqt `--release` use karein) aur booted simulator par WebDriverAgent chalayein (`CODE_SIGNING_ALLOWED=NO`, Apple ID ki zarurat nahi):

```bash
# macOS par SDKROOT set karein taake OpenH264 ke C++ sources ko system headers mil sakein
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# adb ke baghair booted iOS simulators / devices dhoondhein
./target/release/skyphone devices --platform ios

# WDA MJPEG → OpenH264 video pipeline ko offline measure karein
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# WDA par real-time Skydive control (SKYPHONE_WDA_URL ya http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "Settings kholein aur neeche scroll karein" --once

# iOS par quick app launch
./target/release/skyphone open settings --device <simulator-udid>
```

- **iOS Simulator par verified:** **iPhone 17 Simulator (iOS 27.2)** par end-to-end test kiya gaya — WDA MJPEG capture → OpenH264 Baseline Annex-B → WebRTC, 3-layer coordinate mapping (`IosCoordMapper`: model frame → encoded pixels → UIKit points), aur `com.apple.Preferences` ke andar WDA W3C Actions se tap aur scroll. CI deterministic mock-WDA + mock-Skydive WebRTC tests (`tests/ios_simulator.rs`) chalata hai.
- **Physical iPhone (abhi hardware-verified nahi):** Developer Mode enabled trusted/paired device, signed WebDriverAgent build, aur iOS 17+ par ports `8100`/`9100` forward karne wala CoreDevice tunnel (`pymobiledevice3 remote start-tunnel` ya `go-ios tunnel start`) darkar hai. Software OpenH264 encoding aur WDA HTTP actions ki latency Android ke zero-transcode scrcpy channel se zyada hoti hai.

---

<a id="command-reference"></a>

## Command reference

Global flags (kisi bhi subcommand se pehle ya baad): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`; tarteeb se `PATH`, `SKYPHONE_ADB`, phir MuMu ke bundled `adb` par jata hai).

### Authentication
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - Default tor par ChatGPT ke sath browser OAuth 2.0 PKCE (clickable URL, `localhost:1455/auth/callback` par local callback page, aur Free ya unsubscribed account par paid subscription ka notice). `--manual` SSH/headless hosts par callback URL paste karta hai; `--force` valid credentials hone par bhi dobara sign in karta hai; `--status` plan/expiry/path print karta hai aur signed out hone par non-zero exit karta hai.
- **`skyphone logout`**
  - `~/.skyphone/` ke andar saved credentials hata deta hai; bahar ke `--auth-file` paths delete karne se inkar karta hai.

### Agent setup aur background sessions
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - Binary, auth, network, `adb`, devices, `scrcpy_server`, device state, aur microphone check karta hai; `ok` / `warn` / `fail` ke sath executable `fix` commands deta hai. `--prefetch` `scrcpy-server` download karta hai; `--fix` bache hue scrcpy `app_process` aur purane `adb forward` entries saaf karta hai.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - One-command startup: login check (`--import-codex` ya non-interactive stdin par Codex credentials auto-import), `adb start-server`, emulator auto-connect, scrcpy prefetch, residue cleanup, phir `run`. `--daemon` `~/.skyphone/run/<serial>.pid` aur `<serial>.log` mein detach ho jata hai.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Background `up --daemon` sessions ko dekhein aur gracefully stop (`SIGTERM`) karein.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Bundled [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) ko maujooda agent skill directories mein install karta hai (default `all`; `--force` ke baghair kabhi overwrite nahi karta).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - MCP client configuration likhta ya merge karta hai (maujooda files ka `.bak` backup banata hai, agar pehle se configured ho to skip karta hai).

### Devices, apps aur navigation
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Android 11+ wireless debugging pairing (`SKYPHONE_PAIR_CODE` env variable bhi supported hai).
- **`skyphone connect <ip:port|preset>`** — Wireless ADB connect; presets mein `mumu`, `ldplayer`, `nox`, `bluestacks` shamil hain.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Android aur/ya iOS devices, DPI/points, stream size, aur displays ki list (`--platform ios` ke liye `--features ios` zaruri hai).
- **`skyphone open <app|package> [--device <serial|udid>]`** — Package ya alias se launch karein (`wechat`, `alipay`, brand-probed `camera`, `settings`, aur 20+ CN/EN app aliases).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — System gestures ya keyevents inject karein.

### Real-time sessions aur servers
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Ek ya zyada concurrent real-time voice/text sessions shuru karta hai (defaults: USB `4 Mbps @ 24 fps`, wireless `2 Mbps @ 15 fps`). `--ios` WebDriverAgent ke zariye iOS simulator/device target karta hai (`SKYPHONE_WDA_URL`, default `http://127.0.0.1:8100`).`--mic computer|phone` voice mic source choose karta hai (default `computer`; `phone` scrcpy `audio_source=mic` ke zariye Android 11+ device ki mic capture karta hai, zaroorat par `mic-voice-communication` / `mic-voice-recognition` par fallback karta hai, `--phone-audio` ke saath combine nahi hota, aur `--ios` par supported nahi hai).
  - **Codec & fallback:** Skydive (`/realtime/sd`) filhal sirf **H.264** negotiate karta hai; `--video-codec h265` `--dry-run` ya un endpoints ke liye hai jin ka SDP answer H.265 negotiate karta ho. Agar H.264 atak jaye, to auto-fallback sirf tab H.265 par switch karta hai jab remote SDP ne H.265 negotiate kiya ho (warna H.264 capture restart hota hai); `--no-codec-fallback` is automatic fallback/restart ko disable karta hai.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Claude Code, Codex, Cursor, aur doosre MCP clients ke liye stdio JSON-RPC 2.0 MCP server chalata hai.`start_session` `"mic": "computer|phone"` accept karta hai (ghalat value par error milta hai).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - Local HTTP API: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` ya sab ke liye `{}`).

---

<a id="prerequisites-and-limits"></a>

## Zaruri sharaait aur limits

- **scrcpy-server v5.1:** Pehli baar istemal par `~/.skyphone/bin/scrcpy-server-v5.1` mein SHA-256 verification ke sath auto-download hota hai (`SKYPHONE_SCRCPY_SERVER` se override karein, ya `skyphone doctor --prefetch`).
- **ChatGPT plan:** `/realtime/sd` model-driven sessions ke liye **ChatGPT Plus, Pro, aur ProMax** teeno supported hain; active paid ChatGPT subscription darkar hai (Free accounts live Skydive control support nahi karte).
- **Skydive video codec:** `/realtime/sd` SDP answers filhal sirf **H.264** negotiate karte hain — Skydive sessions ke liye `--video-codec h264` rakhein. H.265 `--dry-run` aur un endpoints ke liye supported hai jo apne SDP answer mein H.265 negotiate karte hain.
- **Android OEM security settings (video chalta hai, taps kaam nahi karte):**
  - **Xiaomi / Redmi / POCO:** Developer options mein *USB debugging (Security settings)* enable karein.
  - **OPPO / OnePlus / realme:** Developer options mein USB simulated taps aur *Disable permission monitoring* enable karein.
  - **vivo / iQOO:** Developer options mein *USB simulated clicks* enable karein.
  - `skyphone` `INJECT_EVENTS` / `SecurityException` failures ko detect karta hai aur session band kiye baghair brand-specific rehnumai log karta hai.
- **`FLAG_SECURE` screens:** Banking, payment, aur password pages Android system design ke mutabiq black frames dete hain. `skyphone` non-blocking hint log karta hai (`--secure-hint false` se khamosh karein); phone par khud credentials darj karein aur secure page band hote hi session khud-ba-khud resume ho jata hai.
- **macOS microphone:** *System Settings → Privacy & Security → Microphone* mein apne terminal / IDE ko Microphone permission dein, ya `--text` istemal karein.
- **Koi built-in action gating nahi:** Koi confirmation dialogs, app allow/block lists, ya rate limits nahi hain. Rokne ke controls hain `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop`, aur MCP `stop_session`.

---

<a id="faq"></a>

## FAQ

<details>
<summary><strong>Kya main skyphone ko ChatGPT Plus ya API key ke sath use kar sakta hoon?</strong></summary>

Haan — **ChatGPT Plus, Pro, aur ProMax** teeno active paid ChatGPT subscription ke sath kaam karte hain. Realtime control platform API key ke bajaye aapke ChatGPT sign-in (browser OAuth ya imported Codex CLI credentials) ka istemal karke `/realtime/sd` endpoint ko call karta hai. Free accounts ko Skydive sessions ke liye paid subscription chahiye. Direct MCP device tools (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) Skydive use nahi karte aur baghair subscription ke kaam karte hain.
</details>

<details>
<summary><strong>Remote server par ya Codex CLI ke andar sign in kaise karoon?</strong></summary>

Codex ke andar (ya jis bhi machine par `~/.codex/auth.json` ho), `skyphone login --import-codex` chalayein — ya `skyphone up`, jo non-interactive stdin hone par Codex credentials khud import karta hai. SSH/headless hosts par `skyphone login --manual` chalayein, printed URL kisi bhi browser mein kholein, aur redirected `http://localhost:1455/auth/callback?code=...&state=...` address wapas terminal mein paste karein (browser page load na hona normal hai).
</details>

<details>
<summary><strong>Payment ya password pages par screen kali (black) kyun ho jati hai?</strong></summary>

Ye apps apni windows ko Android ke `FLAG_SECURE` se mark karte hain, jo OS level par screen capture mana karta hai — `scrcpy` ko black frames milte hain. Phone par khud secure step mukammal karein; `skyphone` WebRTC session open rakhta hai aur normal frames wapas aate hi resume ho jata hai.
</details>

<details>
<summary><strong>Kya skyphone messages bhejne ya khareedari (purchases) karne se pehle confirm karta hai?</strong></summary>

Nahi. `skyphone` jan-boojh kar non-blocking hai: jo bhi screen ADB mirror kar sakta hai, model usay operate kar sakta hai. Bounded prompts use karein, pehle secondary devices ya emulators par test karein, aur `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop`, ya MCP `stop_session` se sessions foran rok dein.
</details>

---

<a id="contributing"></a>

## Contributing

Contributions khush-aamdeed hain — khaas tor par real-device compatibility reports, gesture/resolution edge cases, aur MCP tooling improvements. Pull request kholne se pehle [CI](../../.github/workflows/ci.yml) jaisi hi checks chalayein:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Brand assets [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (frosted-glass app icon) aur [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (monochrome menu-bar / favicon template) mein maujood hain.

## 🧩 [@qybaihe](https://github.com/qybaihe) ke Mazeed Projects

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — Open-source Counter-REA blue-defense MCP &amp; CLI jo aapke software releases ko AI reverse-engineering agents se mehfooz rakhta hai.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Native desktop &amp; mobile workspace jo AI bots ko multi-agent collaboration rooms aur approval-gated local MCP ke sath jorta hai.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Chhote judgment kernel wala coding agent harness.

<a id="license"></a>

## License

ChatGPT aur Skydive OpenAI ke trademarks hain.

Aapki pasand ke mutabiq [MIT License](../../LICENSE) ya [Apache License, Version 2.0](../../LICENSE) ke tehat dual-licensed hai. Copyright skyphone contributors.

## Star history

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

Madadgar community: [LINUX DO](https://linux.do)

</div>
