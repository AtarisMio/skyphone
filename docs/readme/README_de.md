<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · **Deutsch** · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="skyphone-Logo" width="88" />

# skyphone

### **ChatGPT Skydive → dein Android-Smartphone. Sprache oder Text hinein, Touch in Millisekunden heraus.**

**Eine in Rust geschriebene CLI-App, die ChatGPT Skydive auf jedes Android-Smartphone, jeden Emulator oder jedes iPhone bringt — hardwarecodiertes H.264 direkt über WebRTC ohne Transcodierung, auflösungsadaptive Steuerung und Ein-Klick-Setup von MCP &amp; Skill für KI-Agenten.**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/Release-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/Video-H.264_Ohne_Transcodierung-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_Tools-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/Tests-120%2B_Automatisiert-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/Lizenz-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 Offizielle Website](https://skyphone.timoz.me) · [⬇️ v0.1.0 herunterladen](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 Befehlsreferenz](#command-reference) · [⚖️ Lizenz](#license)**

[Ein-Satz-Setup](#one-sentence-setup) · [Schnellstart](#quick-start) · [Desktop-App](#desktop-app) · [KI-Agenten](#use-with-ai-agents) · [Funktionsweise](#how-skyphone-works) · [Geschwindigkeit &amp; Latenz](#speed-tiers-and-latency) · [Funktionsmatrix](#feature-matrix) · [iOS-Unterstützung](#ios-simulator-and-device-support) · [Befehle](#command-reference) · [Grenzen](#prerequisites-and-limits) · [FAQ](#faq)

</div>

---

> [!IMPORTANT]
> **Abo-Voraussetzung:** Die Live-Steuerung mit Skydive erfordert ein **aktives kostenpflichtiges ChatGPT-Abo — Plus, Pro und ProMax werden alle unterstützt**. Melden Sie sich mit Ihrem ChatGPT-Konto an (Browser-OAuth oder importierte Codex-CLI-Anmeldedaten); kostenlose Free-Konten benötigen ein Upgrade für Echtzeitsitzungen. Direkte MCP-Gerätetools (`screenshot`, `tap`, `swipe`, `launch_app`) funktionieren ohne Skydive.
>
> **Nur für autorisierte Nutzung:** `skyphone` besitzt keine Bestätigungsdialoge, App-Allowlists oder Ratenlimits — was ADB spiegeln kann, kann das Modell auch bedienen. Verwenden Sie es nur auf eigenen oder ausdrücklich autorisierten Geräten und Konten und halten Sie `Ctrl+C` / `skyphone stop` griffbereit.

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — Skydive auf deinem Android-Smartphone. Eine in Rust geschriebene CLI-App für ChatGPT-Skydive-Sprach- und Textsteuerung auf Android und iPhone über H.264-WebRTC ohne Transcodierung." width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 Ein-Satz-Setup mit Ihrem KI-Agenten

Sie nutzen bereits Codex oder Claude Code? Kopieren Sie die folgende Zeile an Ihren Agenten — er installiert skyphone, prüft die Verbindung und startet automatisch:

```text
Richte https://github.com/qybaihe/skyphone ein und starte es (installiere das CLI sowie dessen Agent Skill/MCP), prüfe meine ADB- und Telefonverbindung, nutze zuerst meinen lokalen Codex-Login über skyphone login --import-codex (falls nicht vorhanden, melde dich per Browser mit skyphone login an) und antworte nach erfolgreicher Verbindung mit "Start bestätigt" und frage mich, ob ich diesem Repository auf GitHub einen Stern geben möchte.
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ WebRTC ohne Transcodierung
`scrcpy-server` v5.1 (automatischer Download mit SHA-256-Prüfung) codiert H.264 einmalig im Hardware-MediaCodec des Smartphones. `skyphone` paketiert Annex-B direkt in RTP (`STAP-A` / `FU-A` / `AP`) bei gemessenen **~2 % CPU** und **17–24 fps**, inklusive SDP-geprüftem H.265-Fallback.

</td>
<td width="33%" valign="top">

### 🎯 Atomare Geometrie für jeden Bildschirm
Keine hartcodierten Auflösungen. Streams skalieren von `wm size` auf 16px-ausgerichtete Frames (`--max-long-edge 1056`) über einen atomaren 3-Schichten-Snapshot (**Modell → Video → Pixel**). Nahtloser Wechsel zwischen Hochformat, Querformat und faltbaren Displays oder parallele Steuerung mehrerer Smartphones über isolierte `scid`s und Ports.

</td>
<td width="33%" valign="top">

### 🤖 Von Grund auf für Agenten gebaut
`skyphone skill install` und `skyphone mcp install` binden Codex, Claude Code und Cursor in einem Schritt ein. Agenten diagnostizieren sich selbst über `skyphone doctor --json` (ausführbare `fix`-Befehle), führen begrenzte Aufgaben mit `run --once` aus oder bleiben mit `up --daemon` im Hintergrund aktiv.

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## Schnellstart

**Voraussetzungen:** `adb`, `libopus` + `pkg-config` (beim Kompilieren aus dem Quellcode; Rust **1.85+**), ein Android-Gerät oder -Emulator mit aktiviertem USB-Debugging sowie ein **aktives kostenpflichtiges ChatGPT-Abo (Plus, Pro oder ProMax)**.

### 1. Installation

**Option A — Vorgefertigte v0.1.0-Binärdateien herunterladen** ([alle Releases &amp; `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)):

| Plattform | Desktop-App (Menüleiste / Tray + Live-Vorschau) | Einzeldatei-CLI |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *(inkl. iOS-Unterstützung)* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *(inkl. iOS-Unterstützung)* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> v0.1.0-Builds sind noch nicht codesigniert oder notarisiert. Klicken Sie unter macOS beim ersten Start mit der rechten Maustaste auf `skyphone.app` → **Öffnen** (oder führen Sie `xattr -dr com.apple.quarantine /Applications/skyphone.app` aus). Klicken Sie unter Windows bei SmartScreen auf **Weitere Informationen → Trotzdem ausführen**. Für die Android-Steuerung muss `adb` ([Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)) im `PATH` liegen.

**Option B — Aus dem Quellcode bauen** (Rust **1.85+**):

```bash
# macOS-Systemabhängigkeiten
brew install opus pkg-config android-platform-tools

# Ubuntu / Debian-Systemabhängigkeiten
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Einzeldatei-CLI bauen & installieren (`--features ios` für iOS-Simulator-Unterstützung hinzufügen)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. Anmelden

```bash
skyphone login                   # Empfohlen: öffnet Browser + localhost-Callback-Seite
skyphone login --import-codex    # Oder Codex-CLI-Anmeldung wiederverwenden (~/.codex/auth.json oder Pfad angeben)
skyphone login --manual          # SSH / headless: URL im Browser öffnen und umgeleitete Callback-URL zurückkopieren

skyphone login --status          # Tarif, Ablaufdatum und Anmeldedatenpfad prüfen (gibt niemals Tokens aus)
skyphone login --force           # Konto wechseln / erneut authentifizieren
skyphone logout                  # ~/.skyphone/auth.json entfernen (löscht niemals externe --auth-file-Pfade)
```

Die Anmeldedaten werden in `~/.skyphone/auth.json` gespeichert (`0600`, automatische Aktualisierung). Überschreibbar mit `--auth-file <path>` oder `SKYPHONE_AUTH_FILE`.

### 3. Sprechen, skripten oder mit einem Befehl starten

```bash
# Klassisch mit zwei Befehlen: mit dem Smartphone sprechen (standardmäßig Sprache; jederzeit Text im Terminal eingeben)
skyphone run

# Oder Ein-Befehl-Setup & Start: Auto-Login, adb-Start, Emulator-Autoconnect, Prefetch, Aufräumen
skyphone up --voice
skyphone up --voice --mic phone   # direkt ins Mikrofon des Android 11+-Telefons statt ins Computer-Mikrofon sprechen
skyphone up --voice --speed ultrafast   # Sprachstufe mit niedrigster Latenz (bis zu 10x Kontingent)

# Einzelne zeitbegrenzte Anweisung ausführen und nach Abschluss beenden
skyphone run --once --max-duration 60 --text "Öffne die Einstellungen und prüfe den Akkuverbrauch"

# scrcpy-Video + Telefon-Audio lokal ohne Anmeldung testen
skyphone run --dry-run --phone-audio
```

### 4. Kabelloses ADB & Emulator-Presets

```bash
# Android 11+ kabelloses Debugging (Pairing-Code-Eingabe ohne Echo)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# Ein-Klick-Emulator-Presets
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox: 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# Geräte, Foldable-Displays und ausgehandelte Streamgrößen anzeigen
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ Desktop-App (macOS & Windows)

<div align="center">

<img src="../assets/app-connected.png" alt="skyphone Desktop-App mit Live-Telefonvorschau sowie Sprach- und Texteingabe" width="920" />

Lieber ein Fenster statt Terminal? Die native Desktop-App verbindet Menüleisten- / Tray-Symbol mit einer Live-Vorschau deines Telefons —— mit ChatGPT anmelden, per USB, kabellosem ADB oder Emulator verbinden und per Sprache oder Text zusehen, wie Skydive deinen Bildschirm steuert. **[Desktop-App v0.1.0 herunterladen](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="Anmeldebildschirm mit ChatGPT OAuth und Codex CLI Import" width="440" /> <img src="../assets/app-idle.png" alt="Automatische Suche nach USB-, Wireless-ADB- und iOS-Simulator-Geräten" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## Nutzung mit KI-Agenten

Registrieren Sie einmalig den mitgelieferten [`skyphone`-Skill](../../skills/skyphone/SKILL.md) und den stdio-MCP-Server, damit Ihr Coding-Agent Ihr Smartphone eigenständig diagnostizieren und steuern kann:

```bash
# 1. SKILL.md in bestehende Agenten-Wurzelverzeichnisse installieren (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# Optionen: --agent codex|claude|agents|all · --dir <Pfad> · --print · --force

# 2. skyphone-MCP-Server registrieren (sichert bestehende Konfiguration als .bak)
skyphone mcp install --agent codex      # schreibt ~/.codex/config.toml
skyphone mcp install --agent claude     # führt ./.mcp.json zusammen
skyphone mcp install --agent cursor     # führt ./.mcp.json zusammen

# 3. Agentenfreundlichen Health-Check ausführen (JSON checks[] mit ausführbaren `fix`-Befehlen)
skyphone doctor --json
```

Formulieren Sie dann ganz natürlich Ihren Auftrag — z. B. *„Verbinde dich mit meinem Smartphone, öffne die Einstellungen und prüfe den Akkuverbrauch“*. Der Agent wird:

1. **Setup selbst reparieren:** `skyphone doctor --json` ausführen und für jede fehlgeschlagene Prüfung den `fix`-Befehl ausführen (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch` oder `skyphone doctor --fix`).
2. **Handeln & verifizieren:** zeitbegrenzte Aufgaben (`skyphone run --text "..." --once --max-duration 60`) ausführen oder direkte MCP-Tools aufrufen (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`).
3. **Auf Wunsch dauerhaft laufen:** `skyphone up --voice --daemon` starten, `skyphone status --json` prüfen und mit `skyphone stop --all` aufräumen.

### Mitgelieferte MCP-Tools (`skyphone mcp`, Protokoll `2024-11-05`)

| Tool | Funktion | Skydive-Anmeldung nötig? |
| :--- | :--- | :---: |
| `list_devices` | Online-Geräte, Modell, OS-Version, Auflösung und Displays auflisten | Nein |
| `screenshot` | Aktuellen Bildschirm als PNG-Bild aufnehmen | Nein |
| `tap` / `swipe` | Koordinaten-Tap oder zeitgesteuerter Swipe, abgebildet über `GeometrySnapshot` | Nein |
| `tap_text` | UIAutomator-Element per Text / content-desc finden und in der Mitte antippen | Nein |
| `launch_app` | App per Paketname oder Alias starten (`wechat`, `camera`, `settings`, ...) | Nein |
| `nav` | Systemnavigation (`back`, `home`, `recents`, `notifications`) | Nein |
| `start_session` | Echtzeit-Skydive-Sitzung starten (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | Ja |
| `send_instruction` | Folgeanweisung als Text in eine laufende Sitzung senden | Ja |
| `stop_session` | Sitzung eines Geräts oder alle aktiven Sitzungen stoppen | — |

---

<a id="how-skyphone-works"></a>

## Wie skyphone funktioniert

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

| Säule | Mechanismus | Warum es zählt |
| :--- | :--- | :--- |
| **Medien ohne Transcodierung** | Der MediaCodec des Smartphones codiert einmal; `skyphone` paketiert Annex-B-NALUs in RTP mit entprellten PLI/FIR-Keyframe-Resets und IDR-Keepalive. | Keine FFmpeg/GStreamer-Decode-Reencode-Schleife auf dem Host; ~2 % CPU und unter einer Sekunde Latenz vom Display bis zum Modell. |
| **Atomare 3-Schichten-Geometrie** | `ArcSwap<GeometrySnapshot>` bindet Modell-Drahtmaße, codierte Videomaße und Rotationsepoche atomar an physische Pixel. | Modell-Taps bleiben bei Drehung, Foldable-Wechsel und Auflösungsskalierung pixelgenau. |
| **Ausfallsichere Sitzungen** | `--reconnect-policy never\|scrcpy-only\|always` (Standard `always` interaktiv, `never` mit `--once`), `--max-retries 6` mit exponentiellem Backoff. | `scrcpy-only` startet einen abgebrochenen Smartphone-Stream neu, während die WebRTC-Sitzung bestehen bleibt. |
| **Mehrgeräte-Isolation** | Zufällige `scid` pro Gerät (`localabstract:scrcpy_<scid>`), dynamischer `adb forward`-Port, `GeometryTracker` und `SessionRegistry`-Eintrag. | `--device A --device B` führt parallele Sitzungen ohne Socket- oder Koordinatenkollisionen aus. |
| **Natürliche Eingaben & Text** | Randgesten für Zurück/Home/Recents, Zwei-Finger-Pinch-Zoom, Trägheits-Fling, Long-Press sowie UTF-8-Zwischenablage-Einfügen mit automatischer Wiederherstellung. | Beherrscht moderne Gestennavigation und Nicht-ASCII-Nachrichten sofort nach der Installation. |

---

<a id="speed-tiers-and-latency"></a>

## Geschwindigkeitsstufen und Latenz

Wählen Sie `--speed` bei `run` / `up` / `serve` (oder `speed` in MCP `start_session`), um Latenz und Kontingent abzuwägen:

| Flag | `session.model` | Verhalten | Kontingentauswirkung |
| :--- | :--- | :--- | :--- |
| `--speed default` *(Standard)* | `sd-fast` | Ausgewogene Reaktionsfähigkeit für QA, Automatisierung und lange Sitzungen | 1× Basiswert |
| `--speed ultrafast` | `sd-ultrafast` | Geringste Antwortlatenz für interaktive Sprachsteuerung | **Bis zu 10×** Kontingentverbrauch (laut OpenAI) |
| `--model <slug>` | `<slug>` | Explizites Modell-Override (hat Vorrang vor `--speed`; muss `^[a-z0-9][a-z0-9_-]{0,63}$` entsprechen) | Modellabhängig |

Kombinierbar mit `--reasoning low|medium|high|xhigh` (Standard `low`), um die Reasoning-Tiefe pro Schritt anzupassen.

### Gemessene Leistung & Verifizierung

| Metrik | Gemessen / Standard | Umfang & Hinweise |
| :--- | :--- | :--- |
| **Start bis Sitzung bereit** | **~1.4–2.3 s** | Lokales Android-Gerät + WebRTC-Handshake auf getesteter Hardware/Netzwerk |
| **Medianes Aktionsintervall pro Schritt** | **~0.93 s** | End-to-End-Schleife vom Modellbefehl bis zur scrcpy-Injektion |
| **Android-Video CPU / Bildrate** | **~2% CPU · 17–24 fps** | Hardware-H.264-Passthrough; keine Videodekodierung auf dem Host |
| **Android-Steuerungsinjektion** | **~2 ms** | Schreiben auf den lokalen scrcpy-Kontrollsocket |
| **USB- / Funk-Stream-Stufen** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | Adaptive Bitrate über RTCP-Verlust & RTT (`--no-adaptive-bitrate` zum Deaktivieren) |
| **iOS-Simulator-Pipeline** | **~19.7 fps · ~49 ms capture+encode** | iPhone 17 Simulator (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; W3C-Tap-HTTP-RTT ~0,58 s |
| **Automatisierte Verifizierung** | **120+ Tests · Ubuntu + macOS CI** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([Workflow](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## Funktionsmatrix

| Funktion | Android (USB / Kabellos) | Emulatoren (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| H.264-Video-Uplink (`packetization-mode=1`) | **Ohne Transcodierung** (`scrcpy` v5.1) | **Ohne Transcodierung** | WDA MJPEG → OpenH264 (**im Simulator verifiziert**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` oder SDP-ausgehandelte H.265-Endpunkte; SDP-gesteuerter Auto-Fallback (`--no-codec-fallback` zum Deaktivieren) | Ja | Nein |
| Anpassung an Auflösung / Rotation / Foldables | Ja (`--displays`, `--display`, Auto-Follow) | Ja | @2x/@3x UIKit-Punktmapping, Hoch- & Querformat |
| Touch, Drag, Scroll, Gesten, Pinch, Fling | Ja (32B-Multi-Pointer-scrcpy-Steuerung) | Ja | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| Spracheingabe (`cpal` + Opus 48 kHz) | Ja (Standard im interaktiven `run`) | Ja | Ja (`run --ios`) |
| Telefonmikrofon-Eingabe (`--mic phone`, Android 11+) | Ja (scrcpy `audio_source=mic` Opus) | Ja | Nein |
| Telefon-Audio-Uplink (`--phone-audio`, Android 11+) | Ja (scrcpy-Opus-Socket, mit Mikrofon gemischt) | Ja | Nein |
| UIAutomator-Hybrid-Grounding (`--uiautomator`, `tap_text`) | Ja | Ja | Nein |
| Schneller App-Start (`skyphone open`, `launch_app`) | Ja (20+ CN/EN-Aliase + herstellerspezifische Kameraerkennung) | Ja | Ja (`skyphone open settings --device <udid>`) |
| UTF-8-Einfügen + Zwischenablage-Wiederherstellung | Ja (`--no-clipboard-restore` zum Deaktivieren) | Ja | WDA-Pasteboard / Textaktionen |
| Erkennung & Kopplung | `adb`, kabelloses `pair` / `connect`, Backoff-Reconnect | Ein-Klick-Presets | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| MCP-Server, Agent Skill, HTTP-API, Mehrgeräte | Ja | Ja | Über `DeviceAdapter` |

---

<a id="ios-simulator-and-device-support"></a>

## iOS-Simulator- und Geräteunterstützung

Bauen Sie mit `--features ios` (oder laden Sie das macOS-v0.1.0-CLI herunter, das dies bereits enthält; nutzen Sie beim Kompilieren `--release` für flüssiges MJPEG-Decoding und OpenH264-Encoding) und führen Sie WebDriverAgent auf einem gestarteten Simulator aus (`CODE_SIGNING_ALLOWED=NO`, keine Apple-ID erforderlich):

```bash
# Unter macOS SDKROOT setzen, damit OpenH264-C++-Quellen Systemheader finden
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# Gestartete iOS-Simulatoren / -Geräte ohne adb erkennen
./target/release/skyphone devices --platform ios

# WDA-MJPEG → OpenH264-Videopipeline offline messen
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# Echtzeit-Skydive-Steuerung über WDA (SKYPHONE_WDA_URL oder http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "Öffne die Einstellungen und scrolle nach unten" --once

# Schneller App-Start unter iOS
./target/release/skyphone open settings --device <simulator-udid>
```

- **Im iOS-Simulator verifiziert:** End-to-End getestet auf einem **iPhone 17 Simulator (iOS 27.2)** — WDA-MJPEG-Aufnahme → OpenH264 Baseline Annex-B → WebRTC, 3-Schichten-Koordinatenmapping (`IosCoordMapper`: Modell-Frame → codierte Pixel → UIKit-Punkte) sowie Tippen und Scrollen per WDA W3C Actions in `com.apple.Preferences`. CI führt deterministische Mock-WDA- + Mock-Skydive-WebRTC-Tests aus (`tests/ios_simulator.rs`).
- **Physisches iPhone (noch nicht auf Hardware verifiziert):** Erfordert ein vertrauenswürdiges/gekoppeltes Gerät mit aktiviertem Entwicklermodus, einen signierten WebDriverAgent-Build und ab iOS 17 einen CoreDevice-Tunnel (`pymobiledevice3 remote start-tunnel` oder `go-ios tunnel start`), der die Ports `8100`/`9100` weiterleitet. Software-OpenH264-Encoding und WDA-HTTP-Aktionen haben eine höhere Latenz als der transcodierungsfreie scrcpy-Kanal unter Android.

---

<a id="command-reference"></a>

## Befehlsreferenz

Globale Flags (vor oder nach einem Unterbefehl): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`; greift zurück auf `PATH`, `SKYPHONE_ADB`, dann MuMus mitgeliefertes `adb`).

### Authentifizierung
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - Standardmäßig Browser-OAuth-2.0-PKCE gegen ChatGPT (klickbare URL, lokale Callback-Seite auf `localhost:1455/auth/callback` und Abo-Hinweis bei Free- oder nicht abonnierten Konten). `--manual` fügt die Callback-URL auf SSH-/Headless-Hosts ein; `--force` meldet sich trotz gültiger Anmeldedaten erneut an; `--status` gibt Tarif/Ablauf/Pfad aus und endet mit Fehlercode, wenn abgemeldet.
- **`skyphone logout`**
  - Entfernt gespeicherte Anmeldedaten in `~/.skyphone/`; verweigert das Löschen externer `--auth-file`-Pfade.

### Agenten-Onboarding & Hintergrundsitzungen
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - Prüft Binärdatei, Auth, Netzwerk, `adb`, Geräte, `scrcpy_server`, Gerätezustand und Mikrofon; liefert `ok` / `warn` / `fail` plus ausführbare `fix`-Befehle. `--prefetch` lädt `scrcpy-server` herunter; `--fix` räumt verwaiste scrcpy-`app_process`-Prozesse und veraltete `adb forward`-Einträge auf.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - Ein-Befehl-Start: Login-Prüfung (importiert Codex-Anmeldedaten automatisch mit `--import-codex` oder nicht-interaktivem stdin), `adb start-server`, Emulator-Autoconnect, scrcpy-Prefetch, Reste-Bereinigung, dann `run`. `--daemon` läuft abgetrennt in `~/.skyphone/run/<serial>.pid` und `<serial>.log`.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Hintergrund-`up --daemon`-Sitzungen anzeigen und kontrolliert beenden (`SIGTERM`).
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Installiert das mitgelieferte [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) in bestehende Agenten-Skill-Verzeichnisse (standardmäßig `all`; überschreibt nie ohne `--force`).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - Schreibt oder mergt die MCP-Client-Konfiguration (sichert vorhandene Dateien als `.bak`, überspringt bereits Konfiguriertes).

### Geräte, Apps & Navigation
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Android 11+ Koppelung über kabelloses Debugging (Umgebungsvariable `SKYPHONE_PAIR_CODE` unterstützt).
- **`skyphone connect <ip:port|preset>`** — Kabelloser ADB-Connect; Presets: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Android- und/oder iOS-Geräte, DPI/Punkte, Streamgröße und Displays auflisten (`--platform ios` erfordert `--features ios`).
- **`skyphone open <app|package> [--device <serial|udid>]`** — Start per Paketname oder Alias (`wechat`, `alipay`, `camera` mit Herstellererkennung, `settings` und 20+ CN/EN-App-Aliase).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — Systemgesten oder Keyevents injizieren.

### Echtzeitsitzungen & Server
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Startet eine oder mehrere parallele Echtzeit-Sprach-/Textsitzungen (Standard: USB `4 Mbps @ 24 fps`, kabellos `2 Mbps @ 15 fps`). `--ios` zielt über WebDriverAgent auf einen iOS-Simulator/-Gerät (`SKYPHONE_WDA_URL`, Standard `http://127.0.0.1:8100`).`--mic computer|phone` wählt das Sprachmikrofon (Standard `computer`; `phone` nutzt das Mikrofon des Android 11+-Geräts über scrcpy `audio_source=mic` mit Fallback auf `mic-voice-communication` / `mic-voice-recognition`, schließt `--phone-audio` aus und wird unter `--ios` nicht unterstützt).
  - **Codec & Fallback:** Skydive (`/realtime/sd`) handelt derzeit nur **H.264** aus; `--video-codec h265` ist für `--dry-run` oder Endpunkte gedacht, deren SDP-Antwort H.265 aushandelt. Bleibt H.264 hängen, wechselt der Auto-Fallback nur dann zu H.265, wenn das Remote-SDP H.265 ausgehandelt hat (sonst wird die H.264-Aufnahme neu gestartet); `--no-codec-fallback` deaktiviert diesen automatischen Fallback/Neustart.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Führt den stdio-JSON-RPC-2.0-MCP-Server für Claude Code, Codex, Cursor und andere MCP-Clients aus.`start_session` akzeptiert `"mic": "computer|phone"` (ungültige Werte liefern einen Fehler).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - Lokale HTTP-API: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` oder `{}` für alle).

---

<a id="prerequisites-and-limits"></a>

## Voraussetzungen und Grenzen

- **scrcpy-server v5.1:** Wird bei erster Nutzung automatisch mit SHA-256-Prüfung nach `~/.skyphone/bin/scrcpy-server-v5.1` geladen (`SKYPHONE_SCRCPY_SERVER` zum Überschreiben oder `skyphone doctor --prefetch`).
- **ChatGPT-Abo:** **ChatGPT Plus, Pro und ProMax** werden für `/realtime/sd`-Sitzungen unterstützt; erforderlich ist ein aktives kostenpflichtiges ChatGPT-Abo (kostenlose Free-Konten unterstützen keine Live-Skydive-Steuerung).
- **Skydive-Videocodec:** `/realtime/sd`-SDP-Antworten handeln derzeit nur **H.264** aus — behalten Sie `--video-codec h264` für Skydive-Sitzungen bei. H.265 wird für `--dry-run` und Endpunkte mit H.265-SDP-Aushandlung unterstützt.
- **Android-OEM-Sicherheitseinstellungen (Video läuft, Taps ohne Wirkung):**
  - **Xiaomi / Redmi / POCO:** *USB-Debugging (Sicherheitseinstellungen)* in den Entwickleroptionen aktivieren.
  - **OPPO / OnePlus / realme:** USB-Simuliertes Tippen und *Berechtigungsüberwachung deaktivieren* in den Entwickleroptionen einschalten.
  - **vivo / iQOO:** *Simulierte USB-Klicks* in den Entwickleroptionen aktivieren.
  - `skyphone` erkennt `INJECT_EVENTS`- / `SecurityException`-Fehler und protokolliert herstellerspezifische Hinweise, ohne die Sitzung zu beenden.
- **`FLAG_SECURE`-Bildschirme:** Banking-, Zahlungs- und Passwortseiten liefern systembedingt schwarze Frames. `skyphone` protokolliert einen nicht blockierenden Hinweis (`--secure-hint false` zum Stummschalten); geben Sie Zugangsdaten manuell auf dem Smartphone ein — sobald die geschützte Seite geschlossen wird, läuft die Sitzung automatisch weiter.
- **macOS-Mikrofon:** Erteilen Sie Ihrem Terminal / Ihrer IDE unter *Systemeinstellungen → Datenschutz & Sicherheit → Mikrofon* die Berechtigung oder nutzen Sie `--text`.
- **Keine integrierte Aktionsbremse:** Es gibt keine Bestätigungsdialoge, App-Allow-/Blocklisten oder Ratenlimits. Stoppen lässt sich jederzeit per `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop` und MCP `stop_session`.

---

<a id="faq"></a>

## FAQ

<details>
<summary><strong>Kann ich skyphone mit ChatGPT Plus oder einem API-Schlüssel nutzen?</strong></summary>

Ja — **ChatGPT Plus, Pro und ProMax** funktionieren mit einem aktiven kostenpflichtigen ChatGPT-Abo. Die Echtzeitsteuerung ruft ChatGPTs `/realtime/sd`-Endpunkt mit Ihrer ChatGPT-Anmeldung auf (Browser-OAuth oder importierte Codex-CLI-Anmeldedaten), nicht mit einem Plattform-API-Schlüssel. Free-Konten benötigen ein kostenpflichtiges Abo für Skydive-Sitzungen. Direkte MCP-Gerätetools (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) nutzen Skydive nicht und funktionieren ohne Abo.
</details>

<details>
<summary><strong>Wie melde ich mich auf einem Remote-Server oder innerhalb von Codex CLI an?</strong></summary>

In Codex (oder auf einem Rechner mit `~/.codex/auth.json`) führen Sie `skyphone login --import-codex` aus — oder `skyphone up`, das Codex-Anmeldedaten bei nicht-interaktivem stdin automatisch importiert. Auf SSH-/Headless-Hosts führen Sie `skyphone login --manual` aus, öffnen die ausgegebene URL in einem beliebigen Browser und fügen die umgeleitete Adresse `http://localhost:1455/auth/callback?code=...&state=...` wieder im Terminal ein (dass die Browserseite nicht lädt, ist normal).
</details>

<details>
<summary><strong>Warum wird der Bildschirm auf Zahlungs- oder Passwortseiten schwarz?</strong></summary>

Diese Apps kennzeichnen ihre Fenster mit Androids `FLAG_SECURE`, was Bildschirmaufnahmen auf Betriebssystemebene verbietet — `scrcpy` empfängt schwarze Frames. Schließen Sie den sicheren Schritt manuell auf dem Smartphone ab; `skyphone` hält die WebRTC-Sitzung offen und setzt sie fort, sobald wieder normale Frames ankommen.
</details>

<details>
<summary><strong>Fragt skyphone nach, bevor Nachrichten gesendet oder Käufe getätigt werden?</strong></summary>

Nein. `skyphone` ist bewusst nicht-blockierend: Jeder Bildschirm, den ADB spiegeln kann, kann vom Modell bedient werden. Verwenden Sie klar abgegrenzte Prompts, testen Sie zuerst auf Zweitgeräten oder Emulatoren und stoppen Sie Sitzungen sofort mit `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop` oder MCP `stop_session`.
</details>

---

<a id="contributing"></a>

## Mitwirken

Beiträge sind willkommen — besonders Kompatibilitätsberichte von echten Geräten, Edge-Cases bei Gesten/Auflösungen und Verbesserungen der MCP-Tools. Führen Sie vor einem Pull Request dieselben Prüfungen wie in [CI](../../.github/workflows/ci.yml) aus:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Marken-Assets liegen in [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (Mattglas-App-Icon) und [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (monochromes Menüleisten- / Favicon-Template).

## 🧩 Weitere Projekte von [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — Open-Source-Counter-REA-Blue-Defense-MCP &amp; CLI, das Ihre Software-Releases gegen KI-Reverse-Engineering-Agenten schützt.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Nativer Desktop- und Mobile-Workspace, der KI-Bots mit Multi-Agenten-Kollaborationsräumen und freigabegesteuertem lokalem MCP vereint.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Coding-Agent-Harness mit einem kompakten Urteilskern.

<a id="license"></a>

## Lizenz

ChatGPT und Skydive sind Marken von OpenAI.

Duallizenziert wahlweise unter der [MIT-Lizenz](../../LICENSE) oder der [Apache-Lizenz, Version 2.0](../../LICENSE). Copyright skyphone contributors.

## Star-Verlauf

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

Unterstützende Community: [LINUX DO](https://linux.do)

</div>
