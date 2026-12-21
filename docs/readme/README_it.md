<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · **Italiano** · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="Logo di skyphone" width="88" />

# skyphone

### **ChatGPT Skydive → il tuo telefono Android. Voce o testo in ingresso, tocchi in pochi millisecondi.**

**Un'app CLI scritta in Rust che porta ChatGPT Skydive su qualsiasi telefono Android, emulatore o iPhone — H.264 codificato via hardware direttamente su WebRTC senza transcodifica, controllo adattivo alla risoluzione e configurazione in un clic di MCP &amp; Skill per gli agent IA.**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/Versione-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/Video-H.264_Senza_Transcodifica-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_Strumenti-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/Test-120%2B_Automatizzati-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/Licenza-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 Sito ufficiale](https://skyphone.timoz.me) · [⬇️ Scarica v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 Riferimento comandi](#command-reference) · [⚖️ Licenza](#license)**

[Configurazione in una frase](#one-sentence-setup) · [Avvio rapido](#quick-start) · [App desktop](#desktop-app) · [Agent IA](#use-with-ai-agents) · [Come funziona](#how-skyphone-works) · [Velocità e latenza](#speed-tiers-and-latency) · [Matrice delle funzionalità](#feature-matrix) · [Supporto iOS](#ios-simulator-and-device-support) · [Comandi](#command-reference) · [Limiti](#prerequisites-and-limits) · [FAQ](#faq)

</div>

---

> [!IMPORTANT]
> **Requisito di abbonamento:** Il controllo Skydive in tempo reale richiede un **abbonamento ChatGPT a pagamento attivo — Plus, Pro e ProMax sono tutti supportati**. Accedi con il tuo account ChatGPT (OAuth nel browser o credenziali Codex CLI importate); gli account Free richiedono un upgrade per le sessioni in tempo reale. Gli strumenti MCP diretti sul dispositivo (`screenshot`, `tap`, `swipe`, `launch_app`) funzionano senza Skydive.
>
> **Solo per uso autorizzato:** `skyphone` non aggiunge finestre di conferma, allowlist di app né limiti di frequenza: se ADB riesce a specchiare lo schermo, il modello può controllarlo. Eseguilo solo su dispositivi e account di tua proprietà o per cui hai autorizzazione, tenendo `Ctrl+C` / `skyphone stop` sempre a portata di mano.

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — Skydive sul tuo telefono Android. Un'app CLI scritta in Rust che porta il controllo vocale e testuale di ChatGPT Skydive su Android e iPhone tramite WebRTC H.264 senza transcodifica." width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 Configurazione in una frase con il tuo agent IA

Usi già Codex o Claude Code? Copia la riga qui sotto e inviala al tuo agent per installare, verificare la connessione e avviare skyphone in automatico:

```text
Configura e avvia https://github.com/qybaihe/skyphone (installa la CLI insieme al suo Agent Skill/MCP), controlla la mia connessione ADB e del telefono, riutilizza prima il mio accesso locale a Codex tramite skyphone login --import-codex (se non presente, accedi dal browser con skyphone login) e, una volta connesso, rispondi "Avvio confermato" e chiedimi se voglio mettere una stella a questo repository su GitHub.
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ WebRTC senza transcodifica
`scrcpy-server` v5.1 (download automatico verificato con SHA-256) codifica H.264 una sola volta nel MediaCodec hardware del telefono. `skyphone` pacchettizza Annex-B direttamente in RTP (`STAP-A` / `FU-A` / `AP`) con **~2% di CPU** e **17–24 fps** misurati, con fallback H.265 verificato via SDP.

</td>
<td width="33%" valign="top">

### 🎯 Geometria atomica per qualsiasi schermo
Nessuna risoluzione cablata nel codice. I flussi scalano da `wm size` a frame allineati a 16 px (`--max-long-edge 1056`) tramite uno snapshot atomico a 3 livelli (**Logico → Video → Pixel**). Passa a caldo tra verticale, orizzontale e display pieghevoli, oppure controlla più telefoni contemporaneamente con `scid` e porte isolate.

</td>
<td width="33%" valign="top">

### 🤖 Progettato per gli agent fin dall'inizio
`skyphone skill install` e `skyphone mcp install` collegano Codex, Claude Code e Cursor in un solo passaggio. Gli agent si autodiagnosticano tramite `skyphone doctor --json` (comandi `fix` eseguibili), eseguono attività delimitate con `run --once` o restano residenti con `up --daemon`.

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## Avvio rapido

**Prerequisiti:** `adb`, `libopus` + `pkg-config` (per compilare dai sorgenti; Rust **1.85+**), un dispositivo o emulatore Android con debug USB attivo e un **abbonamento ChatGPT a pagamento attivo (Plus, Pro o ProMax)**.

### 1. Installazione

**Opzione A — Scarica i binari precompilati v0.1.0** ([tutte le release e `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)):

| Piattaforma | App desktop (barra dei menu / system tray + anteprima live) | CLI a file singolo |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *(include il supporto iOS)* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *(include il supporto iOS)* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> Le build v0.1.0 non sono ancora firmate digitalmente né notarizzate. Su macOS, al primo avvio fai clic destro su `skyphone.app` → **Apri** (oppure esegui `xattr -dr com.apple.quarantine /Applications/skyphone.app`). Su Windows, fai clic su **Ulteriori informazioni → Esegui comunque** se compare SmartScreen. Il controllo Android richiede `adb` ([Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)) nel `PATH`.

**Opzione B — Compila dai sorgenti** (Rust **1.85+**):

```bash
# Dipendenze di sistema su macOS
brew install opus pkg-config android-platform-tools

# Dipendenze di sistema su Ubuntu / Debian
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Compila e installa la CLI a file singolo (aggiungi `--features ios` per il supporto al simulatore iOS)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. Accesso

```bash
skyphone login                   # Consigliato: apre il browser + pagina di callback su localhost
skyphone login --import-codex    # Oppure riutilizza l'accesso di Codex CLI (~/.codex/auth.json, oppure passa un percorso)
skyphone login --manual          # SSH / headless: apri l'URL ovunque e incolla l'URL di callback reindirizzato

skyphone login --status          # Controlla piano, scadenza e percorso delle credenziali (non stampa mai i token)
skyphone login --force           # Cambia account / ripeti l'autenticazione
skyphone logout                  # Rimuove ~/.skyphone/auth.json (non elimina mai percorsi esterni di --auth-file)
```

Le credenziali vengono salvate in `~/.skyphone/auth.json` (`0600`, rinnovate automaticamente). Puoi sovrascrivere il percorso con `--auth-file <path>` o `SKYPHONE_AUTH_FILE`.

### 3. Parla, automatizza o avvia in un solo passaggio

```bash
# Classico in due comandi: parla al telefono (voce predefinita; scrivi nel terminale in qualsiasi momento)
skyphone run

# Oppure configurazione e avvio con un comando: auto-login, avvio adb, autoconnessione emulatore, prefetch e pulizia
skyphone up --voice
skyphone up --voice --mic phone   # parla nel microfono del telefono Android 11+ invece che in quello del computer
skyphone up --voice --speed ultrafast   # livello vocale a latenza minima (fino a 10x di quota)

# Esegue una singola istruzione delimitata ed esce al completamento
skyphone run --once --max-duration 60 --text "Apri Impostazioni e controlla l'utilizzo della batteria"

# Verifica video scrcpy + audio del telefono in locale senza accedere
skyphone run --dry-run --phone-audio
```

### 4. ADB wireless e preset per emulatori

```bash
# Debug wireless Android 11+ (inserimento del codice di pairing senza eco)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# Preset per emulatori in un clic
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox: 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# Ispeziona dispositivi, display pieghevoli e dimensioni dello stream negoziate
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ App desktop (macOS e Windows)

<div align="center">

<img src="../assets/app-connected.png" alt="App skyphone con anteprima live del telefono connesso e controlli vocali e testuali" width="920" />

Preferisci una finestra visiva al terminale? L'app nativa unisce un'icona nella barra dei menu / vassoio di sistema all'anteprima del telefono in tempo reale —— accedi con ChatGPT, collega via USB, ADB wireless o emulatore, poi parla o scrivi per vedere Skydive controllare il tuo schermo. **[Scarica l'app desktop v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="Schermata di accesso con ChatGPT OAuth e importazione da Codex CLI" width="440" /> <img src="../assets/app-idle.png" alt="Ricerca automatica di dispositivi USB, ADB wireless e iOS Simulator" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## Uso con agent IA

Registra una sola volta lo [skill `skyphone`](../../skills/skyphone/SKILL.md) incluso e il server MCP stdio, poi lascia che il tuo coding agent diagnostichi e controlli il telefono in autonomia:

```bash
# 1. Installa SKILL.md nelle directory radice degli agent esistenti (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# Opzioni: --agent codex|claude|agents|all · --dir <percorso> · --print · --force

# 2. Registra il server MCP skyphone (esegue il backup della configurazione esistente in .bak)
skyphone mcp install --agent codex      # scrive ~/.codex/config.toml
skyphone mcp install --agent claude     # unisce ./.mcp.json
skyphone mcp install --agent cursor     # unisce ./.mcp.json

# 3. Esegue un controllo di integrità adatto agli agent (checks[] JSON con comandi `fix` eseguibili)
skyphone doctor --json
```

Poi chiedi in modo naturale — ad esempio *"Connettiti al mio telefono e apri Impostazioni per controllare il consumo della batteria"*. L'agent provvederà a:

1. **Riparare l'ambiente da solo:** esegue `skyphone doctor --json` e lancia il comando `fix` di ogni controllo non superato (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch` o `skyphone doctor --fix`).
2. **Agire e verificare:** esegue attività delimitate (`skyphone run --text "..." --once --max-duration 60`) oppure chiama direttamente gli strumenti MCP (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`).
3. **Restare residente se richiesto:** avvia `skyphone up --voice --daemon`, ispeziona `skyphone status --json` e pulisce tutto con `skyphone stop --all`.

### Strumenti MCP inclusi (`skyphone mcp`, protocollo `2024-11-05`)

| Strumento | Cosa fa | Richiede accesso a Skydive? |
| :--- | :--- | :---: |
| `list_devices` | Elenca dispositivi online, modello, versione OS, risoluzione e display | No |
| `screenshot` | Cattura lo schermo corrente come immagine PNG | No |
| `tap` / `swipe` | Tocco per coordinate o swipe temporizzato mappati tramite `GeometrySnapshot` | No |
| `tap_text` | Trova un elemento UIAutomator per testo / content-desc e tocca il centro | No |
| `launch_app` | Avvia per package o alias (`wechat`, `camera`, `settings`, ...) | No |
| `nav` | Navigazione di sistema (`back`, `home`, `recents`, `notifications`) | No |
| `start_session` | Avvia una sessione Skydive in tempo reale (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | Sì |
| `send_instruction` | Invia testo di follow-up in una sessione attiva | Sì |
| `stop_session` | Ferma la sessione di un dispositivo o tutte le sessioni attive | — |

---

<a id="how-skyphone-works"></a>

## Come funziona skyphone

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

| Pilastro | Meccanismo | Perché è importante |
| :--- | :--- | :--- |
| **Media senza transcodifica** | Il MediaCodec del telefono codifica una volta sola; `skyphone` pacchettizza i NALU Annex-B in RTP con reset dei keyframe PLI/FIR con debounce e keepalive IDR. | Nessun ciclo di decodifica-ricodifica con FFmpeg/GStreamer sull'host; ~2% di CPU e latenza sotto il secondo dallo schermo al modello. |
| **Geometria atomica a 3 livelli** | `ArcSwap<GeometrySnapshot>` lega in modo atomico dimensioni logiche del modello, dimensioni del video codificato ed epoca di rotazione ai pixel fisici. | I tocchi del modello restano precisi al pixel durante rotazioni, cambi di display pieghevole e ridimensionamenti. |
| **Sessioni resilienti** | `--reconnect-policy never\|scrcpy-only\|always` (predefinito `always` in interattivo, `never` con `--once`), `--max-retries 6` con backoff esponenziale. | `scrcpy-only` riavvia uno stream del telefono interrotto mantenendo viva la sessione WebRTC. |
| **Isolamento multi-dispositivo** | `scid` casuale per dispositivo (`localabstract:scrcpy_<scid>`), porta `adb forward` dinamica, `GeometryTracker` e voce in `SessionRegistry`. | `--device A --device B` esegue sessioni concorrenti senza collisioni di socket o coordinate. |
| **Input e testo naturali** | Gesti dal bordo per indietro/home/recenti, pinch-to-zoom a due dita, fling con inerzia, pressione prolungata e incolla UTF-8 con ripristino automatico degli appunti. | Gestisce subito la navigazione gestuale moderna e l'invio di messaggi non ASCII. |

---

<a id="speed-tiers-and-latency"></a>

## Livelli di velocità e latenza

Scegli `--speed` su `run` / `up` / `serve` (oppure `speed` in `start_session` di MCP) per bilanciare latenza e quota:

| Flag | `session.model` | Comportamento | Impatto sulla quota |
| :--- | :--- | :--- | :--- |
| `--speed default` *(predefinito)* | `sd-fast` | Reattività bilanciata per QA, automazione e sessioni lunghe | 1× base |
| `--speed ultrafast` | `sd-ultrafast` | Latenza di risposta minima per il controllo vocale interattivo | **Fino a 10×** di consumo della quota (secondo OpenAI) |
| `--model <slug>` | `<slug>` | Override esplicito del modello (ha priorità su `--speed`; deve rispettare `^[a-z0-9][a-z0-9_-]{0,63}$`) | Dipende dal modello |

Da combinare con `--reasoning low|medium|high|xhigh` (predefinito `low`) per regolare la deliberazione a ogni passo.

### Prestazioni misurate e verifica

| Metrica | Misurato / Predefinito | Ambito e note |
| :--- | :--- | :--- |
| **Dall'avvio alla sessione pronta** | **~1.4–2.3 s** | Dispositivo Android locale + handshake WebRTC su hardware e rete di test |
| **Intervallo mediano per azione** | **~0.93 s** | Ciclo end-to-end dal comando del modello all'iniezione scrcpy |
| **CPU video Android / frame rate** | **~2% CPU · 17–24 fps** | Passthrough H.264 hardware; nessuna decodifica video sull'host |
| **Iniezione controlli Android** | **~2 ms** | Scrittura sul socket di controllo locale di scrcpy |
| **Livelli di stream USB / wireless** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | Bitrate adattivo basato su perdita RTCP e RTT (`--no-adaptive-bitrate` per disattivarlo) |
| **Pipeline del simulatore iOS** | **~19.7 fps · ~49 ms capture+encode** | Simulatore iPhone 17 (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; RTT HTTP del tocco W3C ~0,58 s |
| **Verifica automatizzata** | **120+ test · CI Ubuntu + macOS** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([workflow](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## Matrice delle funzionalità

| Funzionalità | Android (USB / Wireless) | Emulatori (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| Uplink video H.264 (`packetization-mode=1`) | **Senza transcodifica** (`scrcpy` v5.1) | **Senza transcodifica** | WDA MJPEG → OpenH264 (**verificato su simulatore**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` o endpoint H.265 negoziati via SDP; fallback automatico subordinato a SDP (`--no-codec-fallback` per disattivarlo) | Sì | No |
| Adattamento a risoluzione / rotazione / pieghevoli | Sì (`--displays`, `--display`, segui automaticamente) | Sì | Mappatura punti UIKit @2x/@3x, verticale e orizzontale |
| Tocco, trascinamento, scorrimento, gesti, pinch, fling | Sì (controllo scrcpy multi-puntatore 32B) | Sì | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| Input vocale (`cpal` + Opus 48 kHz) | Sì (predefinito in `run` interattivo) | Sì | Sì (`run --ios`) |
| Ingresso microfono del telefono (`--mic phone`, Android 11+) | Sì (scrcpy `audio_source=mic` Opus) | Sì | No |
| Uplink audio del telefono (`--phone-audio`, Android 11+) | Sì (socket Opus scrcpy, mixato con il microfono) | Sì | No |
| Grounding ibrido UIAutomator (`--uiautomator`, `tap_text`) | Sì | Sì | No |
| Avvio rapido app (`skyphone open`, `launch_app`) | Sì (20+ alias CN/EN + rilevamento fotocamera per marca) | Sì | Sì (`skyphone open settings --device <udid>`) |
| Incolla UTF-8 + ripristino appunti | Sì (`--no-clipboard-restore` per disattivare) | Sì | Appunti WDA / azioni di testo |
| Rilevamento e pairing | `adb`, `pair` / `connect` wireless, riconnessione con backoff | Preset in un clic | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| Server MCP, Agent Skill, API HTTP, multi-dispositivo | Sì | Sì | Tramite `DeviceAdapter` |

---

<a id="ios-simulator-and-device-support"></a>

## Supporto per simulatore e dispositivi iOS

Compila con `--features ios` (oppure scarica la CLI v0.1.0 per macOS che lo include già; usa `--release` in compilazione per una decodifica MJPEG e una codifica OpenH264 fluide) ed esegui WebDriverAgent su un simulatore avviato (`CODE_SIGNING_ALLOWED=NO`, nessun Apple ID richiesto):

```bash
# Su macOS imposta SDKROOT affinché i sorgenti C++ di OpenH264 trovino gli header di sistema
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# Individua simulatori / dispositivi iOS avviati senza bisogno di adb
./target/release/skyphone devices --platform ios

# Misura offline la pipeline video WDA MJPEG → OpenH264
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# Controllo Skydive in tempo reale via WDA (SKYPHONE_WDA_URL o http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "Apri Impostazioni e scorri verso il basso" --once

# Avvio rapido app su iOS
./target/release/skyphone open settings --device <simulator-udid>
```

- **Verificato sul simulatore iOS:** Testato end-to-end su un **simulatore iPhone 17 (iOS 27.2)** — cattura WDA MJPEG → OpenH264 Baseline Annex-B → WebRTC, mappatura coordinate a 3 livelli (`IosCoordMapper`: frame del modello → pixel codificati → punti UIKit) e tocchi/scorrimenti con WDA W3C Actions all'interno di `com.apple.Preferences`. La CI esegue test WebRTC deterministici con WDA simulato + Skydive simulato (`tests/ios_simulator.rs`).
- **iPhone fisico (non ancora verificato su hardware):** Richiede un dispositivo attendibile/accoppiato con Modalità sviluppatore attiva, una build firmata di WebDriverAgent e, su iOS 17+, un tunnel CoreDevice (`pymobiledevice3 remote start-tunnel` o `go-ios tunnel start`) che inoltri le porte `8100`/`9100`. La codifica software OpenH264 e le azioni HTTP di WDA hanno una latenza superiore rispetto al canale scrcpy senza transcodifica di Android.

---

<a id="command-reference"></a>

## Riferimento comandi

Flag globali (prima o dopo qualsiasi sottocomando): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`; ripiega su `PATH`, `SKYPHONE_ADB`, quindi sull'`adb` incluso in MuMu).

### Autenticazione
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - OAuth 2.0 PKCE nel browser verso ChatGPT per impostazione predefinita (URL cliccabile, pagina di callback locale su `localhost:1455/auth/callback` e avviso se l'account è Free o senza abbonamento attivo). `--manual` incolla l'URL di callback su host SSH/headless; `--force` ripete l'accesso anche con credenziali valide; `--status` stampa piano/scadenza/percorso ed esce con codice non zero se disconnesso.
- **`skyphone logout`**
  - Rimuove le credenziali salvate in `~/.skyphone/`; rifiuta di eliminare percorsi esterni `--auth-file`.

### Onboarding degli agent e sessioni in background
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - Controlla binario, autenticazione, rete, `adb`, dispositivi, `scrcpy_server`, stato del dispositivo e microfono; restituisce `ok` / `warn` / `fail` più comandi `fix` eseguibili. `--prefetch` scarica `scrcpy-server`; `--fix` pulisce i processi `app_process` scrcpy orfani e le voci `adb forward` obsolete.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - Avvio con un comando: controllo login (importa automaticamente le credenziali Codex con `--import-codex` o stdin non interattivo), `adb start-server`, autoconnessione emulatore, prefetch scrcpy, pulizia residui, quindi `run`. `--daemon` si stacca in `~/.skyphone/run/<serial>.pid` e `<serial>.log`.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Ispeziona e arresta correttamente (`SIGTERM`) le sessioni `up --daemon` in background.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Installa il [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) incluso nelle directory skill degli agent esistenti (`all` per impostazione predefinita; non sovrascrive mai senza `--force`).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - Scrive o unisce la configurazione del client MCP (salva i file esistenti in `.bak`, salta se già configurato).

### Dispositivi, app e navigazione
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Pairing debug wireless Android 11+ (supporta la variabile `SKYPHONE_PAIR_CODE`).
- **`skyphone connect <ip:port|preset>`** — Connessione ADB wireless; preset: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Elenca dispositivi Android e/o iOS, DPI/punti, dimensione stream e display (`--platform ios` richiede `--features ios`).
- **`skyphone open <app|package> [--device <serial|udid>]`** — Avvia per package o alias (`wechat`, `alipay`, `camera` con rilevamento marca, `settings` e 20+ alias di app CN/EN).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — Inietta gesti di sistema o eventi tasto.

### Sessioni in tempo reale e server
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Avvia una o più sessioni vocali/testuali in tempo reale concorrenti (predefiniti: USB `4 Mbps @ 24 fps`, wireless `2 Mbps @ 15 fps`). `--ios` punta a un simulatore/dispositivo iOS tramite WebDriverAgent (`SKYPHONE_WDA_URL`, predefinito `http://127.0.0.1:8100`).`--mic computer|phone` seleziona il microfono vocale (predefinito `computer`; `phone` cattura il microfono del dispositivo Android 11+ tramite scrcpy `audio_source=mic` con fallback su `mic-voice-communication` / `mic-voice-recognition`, è mutuamente esclusivo con `--phone-audio` e non supportato su `--ios`).
  - **Codec e fallback:** Skydive (`/realtime/sd`) attualmente negozia **solo H.264**; `--video-codec h265` è pensato per `--dry-run` o endpoint la cui risposta SDP negozia H.265. Se H.264 si blocca, il fallback automatico passa a H.265 solo se il SDP remoto ha negoziato H.265 (altrimenti riavvia la cattura H.264); `--no-codec-fallback` disabilita questo fallback/riavvio automatico.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Esegue il server MCP stdio JSON-RPC 2.0 per Claude Code, Codex, Cursor e altri client MCP.`start_session` accetta `"mic": "computer|phone"` (valori non validi restituiscono un errore).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - API HTTP locale: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` o `{}` per tutte).

---

<a id="prerequisites-and-limits"></a>

## Prerequisiti e limiti

- **scrcpy-server v5.1:** Scaricato automaticamente al primo utilizzo in `~/.skyphone/bin/scrcpy-server-v5.1` con verifica SHA-256 (`SKYPHONE_SCRCPY_SERVER` per cambiarlo, oppure `skyphone doctor --prefetch`).
- **Piano ChatGPT:** **ChatGPT Plus, Pro e ProMax** sono tutti supportati per le sessioni `/realtime/sd`; è richiesto un abbonamento ChatGPT a pagamento attivo (gli account Free non supportano il controllo Skydive in tempo reale).
- **Codec video Skydive:** le risposte SDP di `/realtime/sd` attualmente negoziano **solo H.264** — mantieni `--video-codec h264` per le sessioni Skydive. H.265 è supportato per `--dry-run` ed endpoint che negoziano H.265 nella risposta SDP.
- **Impostazioni di sicurezza dei produttori Android (il video funziona, i tocchi non fanno nulla):**
  - **Xiaomi / Redmi / POCO:** attiva *Debug USB (Impostazioni di sicurezza)* nelle Opzioni sviluppatore.
  - **OPPO / OnePlus / realme:** attiva tocchi simulati USB e *Disattiva monitoraggio autorizzazioni* nelle Opzioni sviluppatore.
  - **vivo / iQOO:** attiva *Clic simulati USB* nelle Opzioni sviluppatore.
  - `skyphone` rileva errori `INJECT_EVENTS` / `SecurityException` e registra indicazioni specifiche per la marca senza chiudere la sessione.
- **Schermate `FLAG_SECURE`:** le pagine bancarie, di pagamento e password mostrano frame neri per progettazione di Android. `skyphone` registra un suggerimento non bloccante (`--secure-hint false` per silenziarlo); inserisci le credenziali manualmente sul telefono e la sessione riprenderà automaticamente alla chiusura della pagina protetta.
- **Microfono su macOS:** concedi il permesso Microfono al terminale / IDE in *Impostazioni di Sistema → Privacy e sicurezza → Microfono*, oppure usa `--text`.
- **Nessun blocco azioni integrato:** Non ci sono finestre di conferma, liste di app consentite/bloccate o limiti di frequenza. I controlli di arresto sono `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop` e MCP `stop_session`.

---

<a id="faq"></a>

## FAQ

<details>
<summary><strong>Posso usare skyphone con ChatGPT Plus o una chiave API?</strong></summary>

Sì — **ChatGPT Plus, Pro e ProMax** funzionano tutti con un abbonamento ChatGPT a pagamento attivo. Il controllo in tempo reale chiama l'endpoint `/realtime/sd` di ChatGPT usando il tuo accesso ChatGPT (OAuth nel browser o credenziali Codex CLI importate), non una chiave API della piattaforma. Gli account Free necessitano di un abbonamento a pagamento per le sessioni Skydive. Gli strumenti MCP diretti (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) non usano Skydive e funzionano senza abbonamento.
</details>

<details>
<summary><strong>Come accedo su un server remoto o dentro Codex CLI?</strong></summary>

Dentro Codex (o su qualsiasi macchina con `~/.codex/auth.json`), esegui `skyphone login --import-codex` — oppure `skyphone up`, che importa automaticamente le credenziali Codex quando stdin non è interattivo. Su host SSH/headless, esegui `skyphone login --manual`, apri l'URL stampato in un qualsiasi browser e incolla nel terminale l'indirizzo reindirizzato `http://localhost:1455/auth/callback?code=...&state=...` (è normale che la pagina nel browser non si carichi).
</details>

<details>
<summary><strong>Perché lo schermo diventa nero sulle pagine di pagamento o password?</strong></summary>

Quelle app contrassegnano le finestre con `FLAG_SECURE` di Android, che vieta la cattura dello schermo a livello di sistema operativo — `scrcpy` riceve quindi frame neri. Completa manualmente il passaggio protetto sul telefono; `skyphone` mantiene aperta la sessione WebRTC e riprende appena tornano i frame normali.
</details>

<details>
<summary><strong>skyphone chiede conferma prima di inviare messaggi o effettuare acquisti?</strong></summary>

No. `skyphone` è volutamente non bloccante: qualsiasi schermo che ADB può specchiare può essere controllato dal modello. Usa istruzioni ben delimitate, prova prima su dispositivi secondari o emulatori e interrompi subito le sessioni con `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop` o MCP `stop_session`.
</details>

---

<a id="contributing"></a>

## Contribuire

I contributi sono benvenuti — in particolare report di compatibilità su dispositivi reali, casi limite di gesti/risoluzioni e miglioramenti agli strumenti MCP. Esegui gli stessi controlli della [CI](../../.github/workflows/ci.yml) prima di aprire una pull request:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Le risorse del brand si trovano in [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (icona app in vetro satinato) e [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (modello monocromatico per barra dei menu / favicon).

## 🧩 Altri progetti di [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — MCP e CLI open source di difesa blu Counter-REA che protegge le tue release software dagli agent di reverse engineering IA.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Workspace nativo desktop e mobile che unisce bot IA, stanze di collaborazione multi-agent e MCP locale con approvazione.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Harness per coding agent con un minuscolo kernel di giudizio.

<a id="license"></a>

## Licenza

ChatGPT e Skydive sono marchi di OpenAI.

Rilasciato con doppia licenza a tua scelta: [Licenza MIT](../../LICENSE) oppure [Licenza Apache, Versione 2.0](../../LICENSE). Copyright skyphone contributors.

## Cronologia delle stelle

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

Comunità di supporto: [LINUX DO](https://linux.do)

</div>
