# skyphone

Control any Android phone or emulator in real time with your voice or text — powered by ChatGPT Skydive over a zero-transcode H.264 WebRTC bridge.

## 15-second quickstart

Prerequisites: an Android device (or emulator) with USB debugging enabled and `adb` installed.

```sh
cargo install --path .

# 1. Sign in with ChatGPT (or reuse Codex CLI credentials via `skyphone login --import-codex`)
skyphone login

# 2. Check your device and negotiated stream resolution
skyphone devices

# 3. Talk to your phone (or type instructions in the terminal)
skyphone run

# Or send a single text instruction
skyphone run --text "Open Settings and check battery usage"
```

Test the phone video pipeline without signing in:

```sh
skyphone run --dry-run
```

## How it works

```
 Microphone ──> Opus 48kHz ────────────────┐
                                           ├──> WebRTC (Skydive /realtime/sd)
 Android ──> scrcpy v5.1 (MediaCodec H.264) ┘            │
   ▲            Annex-B -> STAP-A / FU-A RTP             ▼
   └──── scrcpy control socket <── geometry map <── skydive_v1 DataChannel
        (touch / drag / scroll / key / text)      (computer.commands + acks)
```

- **Zero-transcode video**: the phone's hardware MediaCodec encodes H.264 once. `skyphone` packetizes Annex-B NAL units directly into WebRTC RTP (`packetization-mode=1`, STAP-A SPS/PPS + FU-A) with near-zero CPU overhead, and answers PLI/FIR with scrcpy keyframe resets.
- **Any resolution, any orientation**: phones, foldables, and tablets are scaled proportionally to `--max-long-edge` (default `1056`) with 16-pixel alignment. An atomic `GeometrySnapshot` maps model wire coordinates to live video pixels and updates seamlessly across portrait/landscape and fold/unfold transitions.
- **Multi-device safe**: each session uses an isolated random `scid` (`localabstract:scrcpy_<scid>`) and dynamically allocated `adb forward` port. On exit (`SIGINT`/`SIGTERM` or session end), `skyphone` removes the forward and terminates only its own device-side `app_process`.
- **Full input fidelity & clipboard restore**: click, real-time drag, 10-step smooth scroll, key events, ASCII text injection, and non-ASCII (e.g. Chinese) input via scrcpy clipboard + `KEYCODE_PASTE`. Before pasting, `skyphone` snapshots the existing device clipboard and restores it afterwards (disable with `--no-clipboard-restore`).
- **Non-blocking compatibility hints**: if ADB can mirror the screen, `skyphone` lets the model operate it — no action blocking, confirmations, or app allow/block lists.
  - Preflights screen/lock state via `dumpsys power` / `dumpsys window`; wakes a sleeping screen with `KEYCODE_WAKEUP(224)`, logs an info message on lock screens without pausing actions, and restores display power and `stay_on_while_plugged_in` / `screen_off_timeout` on exit.
  - Watches for blocked input injection and prints brand-specific Developer Options guidance (Xiaomi/Redmi/POCO, OPPO/OnePlus/realme, vivo/iQOO).
  - Detects near-zero-residual (blank/solid) H.264 streams in passthrough mode and logs an informational `FLAG_SECURE` hint without interrupting control (disable with `--secure-hint false`).

## Commands

- `skyphone login [--import-codex [<path>]]`
  - Browser OAuth 2.0 PKCE login against ChatGPT, saving credentials to `~/.skyphone/auth.json` with `0600` permissions and refreshing automatically before expiry.
  - Global `--auth-file <path>` or `SKYPHONE_AUTH_FILE` selects a custom credentials JSON.
- `skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`
  - Wraps Android 11+ `adb pair` with a no-echo pairing-code prompt.
- `skyphone connect <ip:port|preset>`
  - Connects wireless ADB, with built-in emulator presets: `mumu` (`127.0.0.1:16384`/`5555`), `ldplayer` (`5555`), `nox` (`62001`), `bluestacks` (`5555`).
- `skyphone devices [--max-long-edge 1056] [--displays] [--json]`
  - Lists online devices with brand/model, Android version, physical/override resolution, DPI, and target stream size; `--displays` enumerates logical/physical displays for phones and foldables.
- `skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>]`
  - Injects system navigation gestures (or keyevents with `--gesture=false`) for debugging.
- `skyphone run [--device <serial>] [--text "<prompt>"] [--voice] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--reasoning low|medium|high|xhigh] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--secure-hint <true|false>] [--no-clipboard-restore]`
  - Starts a live control session. Defaults adapt to transport: USB `4 Mbps @ 24 fps`, wireless `2 Mbps @ 15 fps`, with RTCP loss/RTT-driven adaptive bitrate.
  - `--once` exits cleanly on `computer.stop`; `--max-duration` bounds session runtime.
  - Auto-reconnects scrcpy with exponential backoff on USB/Wi-Fi drops while preserving WebRTC, follows fold/unfold active-display switches, and falls back from H.264 to H.265 when needed.
  - `--dry-run` connects to scrcpy, prints the negotiated resolution and measured FPS, and cleans up without contacting OpenAI.
- `skyphone serve [--addr 127.0.0.1:8787]`
  - Local HTTP API (`POST /v1/tasks` with `{"text": "...", "wait_ms": 30000}`) returning executed action logs.

## Prerequisites

- **Rust** 1.85+.
- **libopus** and **pkg-config**:
  - macOS: `brew install opus pkg-config`
  - Ubuntu/Debian: `sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev`
- **adb**: Android `platform-tools` in `PATH`, or set `SKYPHONE_ADB` / `--adb`. On macOS, MuMu Player's bundled `adb` is detected automatically.
- **scrcpy-server v5.1**: downloaded automatically to `~/.skyphone/bin/scrcpy-server-v5.1` and verified against its official SHA-256 checksum (override with `SKYPHONE_SCRCPY_SERVER`).
- **Network**: `HTTPS_PROXY` / `HTTP_PROXY` / `NO_PROXY` are respected for OAuth, scrcpy-server downloads, and `/realtime/sd` signaling. WebRTC media requires direct UDP (or TCP) reachability to the server ICE candidates.

## Known limitations

- **Plan requirement**: as of December 2026, ChatGPT Plus accounts receive `403 forbidden` from `/realtime/sd`; a plan with Skydive computer-use access (e.g. Pro / ProMax) is required.
- **Chinese OEM ROMs** (Xiaomi/MIUI, OPPO/ColorOS, vivo/OriginOS, etc.): enable **USB debugging (Security settings)** in Developer Options so simulated taps and text injection are permitted.
- **Secure screens**: apps using `FLAG_SECURE` (password fields, banking, DRM video) deliver black frames to scrcpy by Android design.
- **macOS microphone permission**: bare CLI binaries without an `Info.plist` may be denied microphone access depending on the host terminal. Grant microphone permission to your terminal app, run from a bundled `.app`, or use `--text`.
- **Skydive platform profile**: Skydive currently only accepts `platform: "macos"` or `"windows"` in `/realtime/sd`; `skyphone` reports `macos` while mapping actions onto the Android screen.

## Disclaimer

`skyphone` is an independent open-source project and is **not affiliated with, endorsed by, or sponsored by OpenAI**. Use it only on devices and accounts you are authorized to control.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE) or [MIT license](LICENSE), at your option. Copyright skyphone contributors.
