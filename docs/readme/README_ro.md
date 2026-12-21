<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · **Română**

<br />

<img src="../assets/logo.svg" alt="Logo-ul skyphone" width="88" />

# skyphone

### **ChatGPT Skydive → telefonul tău Android. Voce sau text la intrare, atingeri în milisecunde.**

**O aplicație CLI scrisă în Rust care aduce ChatGPT Skydive pe orice telefon Android, emulator sau iPhone — H.264 codat hardware direct prin WebRTC fără transcodare, control adaptiv la rezoluție și configurare MCP &amp; Skill dintr-un clic pentru agenții AI.**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/Versiune-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/Video-H.264_F%C4%83r%C4%83_Transcodare-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_Instrumente-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/Teste-120%2B_Automate-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/Licen%C8%9B%C4%83-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 Site oficial](https://skyphone.timoz.me) · [⬇️ Descarcă v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 Referință comenzi](#command-reference) · [⚖️ Licență](#license)**

[Configurare dintr-o singură frază](#one-sentence-setup) · [Pornire rapidă](#quick-start) · [Aplicație desktop](#desktop-app) · [Agenți AI](#use-with-ai-agents) · [Cum funcționează](#how-skyphone-works) · [Viteză și latență](#speed-tiers-and-latency) · [Matrice funcții](#feature-matrix) · [Suport iOS](#ios-simulator-and-device-support) · [Comenzi](#command-reference) · [Limite](#prerequisites-and-limits) · [FAQ](#faq)

</div>

---

> [!IMPORTANT]
> **Cerință de abonament:** Controlul Skydive în timp real necesită un **abonament ChatGPT plătit activ — Plus, Pro și ProMax sunt toate acceptate**. Autentifică-te cu contul tău ChatGPT (OAuth în browser sau credențiale Codex CLI importate); conturile Free necesită upgrade pentru sesiunile în timp real. Instrumentele MCP directe (`screenshot`, `tap`, `swipe`, `launch_app`) funcționează fără Skydive.
>
> **Doar pentru utilizare autorizată:** `skyphone` nu adaugă solicitări de confirmare, liste albe de aplicații sau limite de frecvență — dacă ADB poate oglindi ecranul, modelul îl poate controla. Rulați doar pe dispozitive și conturi proprii sau autorizate și păstrați `Ctrl+C` / `skyphone stop` la îndemână.

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — Skydive pe telefonul tău Android. O aplicație CLI scrisă în Rust care aduce controlul vocal și textual ChatGPT Skydive pe Android și iPhone prin WebRTC H.264 fără transcodare." width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 Configurare dintr-o singură frază cu agentul tău AI

Folosești deja Codex sau Claude Code? Copiază rândul de mai jos și trimite-l agentului tău pentru a instala, verifica conexiunea și porni skyphone automat:

```text
Configurează și pornește https://github.com/qybaihe/skyphone (instalează CLI-ul împreună cu Agent Skill/MCP), verifică conexiunea mea ADB și a telefonului, reutilizează mai întâi autentificarea mea locală Codex prin skyphone login --import-codex (dacă nu există, autentifică-te în browser cu skyphone login) și, după ce este conectat, răspunde „Pornire confirmată” și întreabă-mă dacă aș dori să dau o stea acestui depozit pe GitHub.
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ WebRTC fără transcodare
`scrcpy-server` v5.1 (descărcare automată verificată SHA-256) codifică H.264 o singură dată în MediaCodec-ul hardware al telefonului. `skyphone` împachetează Annex-B direct în RTP (`STAP-A` / `FU-A` / `AP`) la **~2% CPU** și **17–24 fps** măsurate, cu fallback H.265 verificat prin SDP.

</td>
<td width="33%" valign="top">

### 🎯 Geometrie atomică pe orice ecran
Fără rezoluții hardcodate. Fluxurile scalează de la `wm size` la cadre aliniate la 16 px (`--max-long-edge 1056`) printr-un instantaneu atomic cu 3 straturi (**Logic → Video → Pixel**). Comută instant între portret, peisaj și ecrane pliabile sau controlează mai multe telefoane simultan pe `scid`-uri și porturi izolate.

</td>
<td width="33%" valign="top">

### 🤖 Conceput pentru agenți din start
`skyphone skill install` și `skyphone mcp install` conectează Codex, Claude Code și Cursor într-un singur pas. Agenții se autodiagnostichează prin `skyphone doctor --json` (comenzi `fix` executabile), rulează sarcini delimitate cu `run --once` sau rămân rezidenți cu `up --daemon`.

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## Pornire rapidă

**Cerințe preliminare:** `adb`, `libopus` + `pkg-config` (la compilarea din sursă; Rust **1.85+**), un dispozitiv sau emulator Android cu depanare USB activată și un **abonament ChatGPT plătit activ (Plus, Pro sau ProMax)**.

### 1. Instalare

**Opțiunea A — Descarcă binarele precompilate v0.1.0** ([toate versiunile și `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)):

| Platformă | Aplicație desktop (bară de meniu / system tray + previzualizare live) | CLI într-un singur fișier |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *(include suport iOS)* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *(include suport iOS)* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> Versiunile v0.1.0 nu sunt încă semnate digital sau notarizate. Pe macOS, la prima pornire, dă clic dreapta pe `skyphone.app` → **Deschide** (sau rulează `xattr -dr com.apple.quarantine /Applications/skyphone.app`). Pe Windows, dă clic pe **Mai multe informații → Rulează oricum** dacă apare SmartScreen. Controlul Android necesită `adb` ([Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)) în `PATH`.

**Opțiunea B — Compilează din sursă** (Rust **1.85+**):

```bash
# Dependințe de sistem pe macOS
brew install opus pkg-config android-platform-tools

# Dependințe de sistem pe Ubuntu / Debian
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Compilează și instalează CLI-ul dintr-un singur fișier (adaugă `--features ios` pentru suport simulator iOS)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. Autentificare

```bash
skyphone login                   # Recomandat: deschide browserul + pagina de callback pe localhost
skyphone login --import-codex    # Sau reutilizează autentificarea Codex CLI (~/.codex/auth.json sau specifică o cale)
skyphone login --manual          # SSH / headless: deschide URL-ul oriunde și lipește URL-ul de callback redirecționat

skyphone login --status          # Verifică abonamentul, expirarea și calea credențialelor (nu afișează niciodată tokenuri)
skyphone login --force           # Schimbă contul / reautentifică-te
skyphone logout                  # Șterge ~/.skyphone/auth.json (nu șterge niciodată căi externe --auth-file)
```

Credențialele sunt salvate în `~/.skyphone/auth.json` (`0600`, reînnoite automat). Suprascrie cu `--auth-file <path>` sau `SKYPHONE_AUTH_FILE`.

### 3. Vorbește, scrie scripturi sau pornește dintr-un singur pas

```bash
# Clasicul în două comenzi: vorbește cu telefonul (voce implicit; tastează în terminal oricând)
skyphone run

# Sau configurare și pornire într-o comandă: auto-login, pornire adb, autoconectare emulator, prefetch, curățare
skyphone up --voice
skyphone up --voice --mic phone   # vorbiți la microfonul telefonului cu Android 11+ în locul microfonului computerului
skyphone up --voice --speed ultrafast   # nivel vocal cu latență minimă (până la 10x cotă)

# Rulează o singură instrucțiune delimitată și iese la finalizare
skyphone run --once --max-duration 60 --text "Deschide Setările și verifică consumul bateriei"

# Verifică local video scrcpy + audio de pe telefon fără autentificare
skyphone run --dry-run --phone-audio
```

### 4. ADB wireless și presetări de emulator

```bash
# Depanare wireless Android 11+ (codul de asociere introdus fără afișare)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# Presetări de emulator dintr-un clic
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox: 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# Inspectează dispozitivele, ecranele pliabile și dimensiunile negociate ale fluxului
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ Aplicație desktop (macOS & Windows)

<div align="center">

<img src="../assets/app-connected.png" alt="Aplicația skyphone cu previzualizare live a telefonului conectat și comenzi vocale și text" width="920" />

Preferi o fereastră vizuală în locul terminalului? Aplicația nativă combină o pictogramă în bara de meniu / tava de sistem cu o previzualizare a telefonului în timp real —— autentifică-te cu ChatGPT, conectează prin USB, ADB wireless sau emulator și vorbește sau scrie pentru a vedea cum Skydive îți controlează ecranul. **[Descarcă aplicația desktop v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="Ecran de autentificare prin ChatGPT OAuth și import din Codex CLI" width="440" /> <img src="../assets/app-idle.png" alt="Detectare automată a dispozitivelor USB, ADB wireless și iOS Simulator" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## Utilizare cu agenți AI

Înregistrează o singură dată [skill-ul `skyphone`](../../skills/skyphone/SKILL.md) inclus și serverul MCP stdio, apoi lasă agentul tău de programare să diagnosticheze și să controleze telefonul autonom:

```bash
# 1. Instalează SKILL.md în rădăcinile agenților existenți (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# Opțiuni: --agent codex|claude|agents|all · --dir <cale> · --print · --force

# 2. Înregistrează serverul MCP skyphone (salvează configurația existentă în .bak)
skyphone mcp install --agent codex      # scrie ~/.codex/config.toml
skyphone mcp install --agent claude     # îmbină ./.mcp.json
skyphone mcp install --agent cursor     # îmbină ./.mcp.json

# 3. Rulează o verificare de stare adaptată agenților (checks[] JSON cu comenzi `fix` executabile)
skyphone doctor --json
```

Apoi adresează-i o cerere naturală — de ex. *„Conectează-te la telefonul meu și deschide Setările pentru a verifica consumul bateriei”*. Agentul va:

1. **Autorepararea configurației:** rulează `skyphone doctor --json` și execută comanda `fix` pentru fiecare verificare eșuată (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch` sau `skyphone doctor --fix`).
2. **Acționare și verificare:** rulează sarcini delimitate (`skyphone run --text "..." --once --max-duration 60`) sau apelează instrumente MCP directe (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`).
3. **Rămâne rezident la cerere:** pornește `skyphone up --voice --daemon`, inspectează `skyphone status --json` și curăță cu `skyphone stop --all`.

### Instrumente MCP incluse (`skyphone mcp`, protocol `2024-11-05`)

| Instrument | Ce face | Necesită autentificare Skydive? |
| :--- | :--- | :---: |
| `list_devices` | Listează dispozitivele online, modelul, versiunea OS, rezoluția și ecranele | Nu |
| `screenshot` | Capturează ecranul curent ca imagine PNG | Nu |
| `tap` / `swipe` | Atingere pe coordonate sau glisare cronometrată mapate prin `GeometrySnapshot` | Nu |
| `tap_text` | Găsește un element UIAutomator după text / content-desc și atinge centrul acestuia | Nu |
| `launch_app` | Lansează după pachet sau alias (`wechat`, `camera`, `settings`, ...) | Nu |
| `nav` | Navigare de sistem (`back`, `home`, `recents`, `notifications`) | Nu |
| `start_session` | Pornește o sesiune Skydive în timp real (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | Da |
| `send_instruction` | Trimite text suplimentar într-o sesiune activă | Da |
| `stop_session` | Oprește sesiunea unui dispozitiv sau toate sesiunile active | — |

---

<a id="how-skyphone-works"></a>

## Cum funcționează skyphone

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

| Pilon | Mecanism | De ce contează |
| :--- | :--- | :--- |
| **Media fără transcodare** | MediaCodec-ul telefonului codifică o singură dată; `skyphone` împachetează NALU-urile Annex-B în RTP cu resetări de cadre cheie PLI/FIR cu debounce și keepalive IDR. | Fără buclă de decodare-recodare FFmpeg/GStreamer pe gazdă; ~2% CPU și latență sub o secundă de la ecran la model. |
| **Geometrie atomică cu 3 straturi** | `ArcSwap<GeometrySnapshot>` leagă atomic dimensiunile logice ale modelului, dimensiunile video codate și epoca de rotație de pixelii fizici. | Atingerile modelului rămân precise la nivel de pixel la rotație, comutarea ecranului pliabil și scalarea rezoluției. |
| **Sesiuni reziliente** | `--reconnect-policy never\|scrcpy-only\|always` (implicit `always` interactiv, `never` cu `--once`), `--max-retries 6` cu backoff exponențial. | `scrcpy-only` repornește un flux întrerupt de pe telefon păstrând sesiunea WebRTC activă. |
| **Izolare multi-dispozitiv** | `scid` aleatoriu per dispozitiv (`localabstract:scrcpy_<scid>`), port `adb forward` dinamic, `GeometryTracker` și intrare în `SessionRegistry`. | `--device A --device B` rulează sesiuni concurente fără coliziuni de socketuri sau coordonate. |
| **Introducere și text naturale** | Gesturi de la margine pentru înapoi/acasă/recente, ciupire cu două degete, glisare cu inerție, apăsare lungă și lipire UTF-8 cu restaurare automată a clipboard-ului. | Gestionează din start navigarea modernă prin gesturi și mesajele cu caractere non-ASCII. |

---

<a id="speed-tiers-and-latency"></a>

## Niveluri de viteză și latență

Alege `--speed` pe `run` / `up` / `serve` (sau `speed` în `start_session` MCP) pentru a echilibra latența și cota:

| Indicator | `session.model` | Comportament | Impact asupra cotei |
| :--- | :--- | :--- | :--- |
| `--speed default` *(implicit)* | `sd-fast` | Răspuns echilibrat pentru QA, automatizare și sesiuni lungi | 1× bază |
| `--speed ultrafast` | `sd-ultrafast` | Cea mai mică latență de răspuns pentru controlul vocal interactiv | **Până la 10×** consum de cotă (conform OpenAI) |
| `--model <slug>` | `<slug>` | Suprascriere explicită a modelului (are prioritate față de `--speed`; trebuie să respecte `^[a-z0-9][a-z0-9_-]{0,63}$`) | Depinde de model |

Combină cu `--reasoning low|medium|high|xhigh` (implicit `low`) pentru a regla deliberarea la fiecare pas.

### Performanță măsurată și verificare

| Metrică | Măsurat / Implicit | Domeniu și note |
| :--- | :--- | :--- |
| **De la pornire la sesiune pregătită** | **~1.4–2.3 s** | Dispozitiv Android local + handshake WebRTC pe hardware-ul și rețeaua testate |
| **Interval median între acțiuni** | **~0.93 s** | Buclă cap-la-cap de la comanda modelului la injecția scrcpy |
| **CPU video Android / rată de cadre** | **~2% CPU · 17–24 fps** | Passthrough H.264 hardware; fără decodare video pe gazdă |
| **Injecție comenzi Android** | **~2 ms** | Scriere în socketul local de control scrcpy |
| **Niveluri flux USB / wireless** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | Rată de biți adaptivă după pierderile RTCP și RTT (`--no-adaptive-bitrate` pentru dezactivare) |
| **Pipeline simulator iOS** | **~19.7 fps · ~49 ms capture+encode** | Simulator iPhone 17 (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; RTT HTTP atingere W3C ~0,58 s |
| **Verificare automată** | **120+ teste · CI Ubuntu + macOS** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([workflow](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## Matrice de funcții

| Capabilitate | Android (USB / Wireless) | Emulatoare (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| Flux video ascendent H.264 (`packetization-mode=1`) | **Fără transcodare** (`scrcpy` v5.1) | **Fără transcodare** | WDA MJPEG → OpenH264 (**verificat în simulator**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` sau puncte finale H.265 negociate prin SDP; fallback automat condiționat de SDP (`--no-codec-fallback` pentru dezactivare) | Da | Nu |
| Adaptare rezoluție / rotație / ecrane pliabile | Da (`--displays`, `--display`, urmărire automată) | Da | Mapare puncte UIKit @2x/@3x, portret și peisaj |
| Atingere, tragere, derulare, gesturi, ciupire, glisare | Da (control scrcpy multi-pointer 32B) | Da | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| Intrare vocală (`cpal` + Opus 48 kHz) | Da (implicit în `run` interactiv) | Da | Da (`run --ios`) |
| Intrare microfon de pe telefon (`--mic phone`, Android 11+) | Da (scrcpy `audio_source=mic` Opus) | Da | Nu |
| Flux audio de pe telefon (`--phone-audio`, Android 11+) | Da (socket Opus scrcpy, mixat cu microfonul) | Da | Nu |
| Grounding hibrid UIAutomator (`--uiautomator`, `tap_text`) | Da | Da | Nu |
| Lansare rapidă aplicații (`skyphone open`, `launch_app`) | Da (20+ aliasuri CN/EN + detectare cameră după marcă) | Da | Da (`skyphone open settings --device <udid>`) |
| Lipire UTF-8 + restaurare clipboard | Da (`--no-clipboard-restore` pentru dezactivare) | Da | Clipboard WDA / acțiuni text |
| Descoperire și asociere | `adb`, `pair` / `connect` wireless, reconectare cu backoff | Presetări dintr-un clic | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| Server MCP, Agent Skill, API HTTP, multi-dispozitiv | Da | Da | Prin `DeviceAdapter` |

---

<a id="ios-simulator-and-device-support"></a>

## Suport pentru simulator și dispozitive iOS

Compilează cu `--features ios` (sau descarcă CLI-ul v0.1.0 pentru macOS, care îl include; folosește `--release` la compilare pentru decodare MJPEG și codare OpenH264 fluide) și rulează WebDriverAgent pe un simulator pornit (`CODE_SIGNING_ALLOWED=NO`, fără Apple ID):

```bash
# Pe macOS, setează SDKROOT pentru ca sursele C++ OpenH264 să găsească headerele de sistem
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# Descoperă simulatoare / dispozitive iOS pornite fără adb
./target/release/skyphone devices --platform ios

# Măsoară offline pipeline-ul video WDA MJPEG → OpenH264
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# Control Skydive în timp real prin WDA (SKYPHONE_WDA_URL sau http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "Deschide Setările și derulează în jos" --once

# Lansare rapidă aplicație pe iOS
./target/release/skyphone open settings --device <simulator-udid>
```

- **Verificat pe simulatorul iOS:** Testat cap-la-cap pe un **Simulator iPhone 17 (iOS 27.2)** — captură WDA MJPEG → OpenH264 Baseline Annex-B → WebRTC, mapare coordonate pe 3 straturi (`IosCoordMapper`: cadru model → pixeli codați → puncte UIKit) și atingeri/derulări prin WDA W3C Actions în `com.apple.Preferences`. CI rulează teste WebRTC deterministe cu WDA simulat + Skydive simulat (`tests/ios_simulator.rs`).
- **iPhone fizic (încă neverificat pe hardware):** Necesită un dispozitiv de încredere/asociat cu Modul dezvoltator activat, o compilare semnată WebDriverAgent și, pe iOS 17+, un tunel CoreDevice (`pymobiledevice3 remote start-tunnel` sau `go-ios tunnel start`) care redirecționează porturile `8100`/`9100`. Codarea software OpenH264 și acțiunile HTTP WDA au o latență mai mare decât canalul scrcpy fără transcodare de pe Android.

---

<a id="command-reference"></a>

## Referință comenzi

Indicatori globali (înainte sau după orice subcomandă): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`; caută în `PATH`, `SKYPHONE_ADB`, apoi în `adb`-ul inclus în MuMu).

### Autentificare
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - Implicit OAuth 2.0 PKCE în browser către ChatGPT (URL clicabil, pagină locală de callback pe `localhost:1455/auth/callback` și notificare pentru conturile Free sau fără abonament activ). `--manual` lipește URL-ul de callback pe gazde SSH/headless; `--force` se autentifică din nou chiar dacă există credențiale valide; `--status` afișează abonamentul/expirarea/calea și iese cu cod diferit de zero dacă nu ești autentificat.
- **`skyphone logout`**
  - Șterge credențialele salvate în `~/.skyphone/`; refuză ștergerea căilor externe `--auth-file`.

### Integrarea agenților și sesiuni în fundal
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - Verifică binarul, autentificarea, rețeaua, `adb`, dispozitivele, `scrcpy_server`, starea dispozitivului și microfonul; returnează `ok` / `warn` / `fail` plus comenzi `fix` executabile. `--prefetch` descarcă `scrcpy-server`; `--fix` curăță procesele `app_process` scrcpy rămase și intrările învechite `adb forward`.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - Pornire dintr-o comandă: verificare autentificare (importă automat credențialele Codex cu `--import-codex` sau stdin neinteractiv), `adb start-server`, autoconectare emulator, prefetch scrcpy, curățare reziduuri, apoi `run`. `--daemon` rulează detașat în `~/.skyphone/run/<serial>.pid` și `<serial>.log`.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Inspectează și oprește controlat (`SIGTERM`) sesiunile `up --daemon` din fundal.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Instalează [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) inclus în directoarele de skill-uri ale agenților existenți (`all` implicit; nu suprascrie niciodată fără `--force`).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - Scrie sau îmbină configurația clientului MCP (salvează fișierele existente în `.bak`, sare peste dacă este deja configurat).

### Dispozitive, aplicații și navigare
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Asociere prin depanare wireless Android 11+ (suportă variabila `SKYPHONE_PAIR_CODE`).
- **`skyphone connect <ip:port|preset>`** — Conectare ADB wireless; presetări: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Listează dispozitive Android și/sau iOS, DPI/puncte, dimensiunea fluxului și ecranele (`--platform ios` necesită `--features ios`).
- **`skyphone open <app|package> [--device <serial|udid>]`** — Lansează după pachet sau alias (`wechat`, `alipay`, `camera` detectată după marcă, `settings` și 20+ aliasuri de aplicații CN/EN).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — Injectează gesturi de sistem sau evenimente de taste.

### Sesiuni în timp real și servere
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Pornește una sau mai multe sesiuni concurente de voce/text în timp real (implicite: USB `4 Mbps @ 24 fps`, wireless `2 Mbps @ 15 fps`). `--ios` țintește un simulator/dispozitiv iOS prin WebDriverAgent (`SKYPHONE_WDA_URL`, implicit `http://127.0.0.1:8100`).`--mic computer|phone` selectează microfonul vocal (implicit `computer`; `phone` capturează microfonul dispozitivului Android 11+ prin scrcpy `audio_source=mic` cu rezervă la `mic-voice-communication` / `mic-voice-recognition`, se exclude cu `--phone-audio` și nu este acceptat pe `--ios`).
  - **Codec și fallback:** Skydive (`/realtime/sd`) negociază în prezent **doar H.264**; `--video-codec h265` este pentru `--dry-run` sau puncte finale al căror răspuns SDP negociază H.265. Dacă H.264 se blochează, fallback-ul automat comută la H.265 doar când SDP-ul de la distanță a negociat H.265 (altfel repornește captura H.264); `--no-codec-fallback` dezactivează acest fallback/repornire automată.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Rulează serverul MCP stdio JSON-RPC 2.0 pentru Claude Code, Codex, Cursor și alți clienți MCP.`start_session` acceptă `"mic": "computer|phone"` (valorile invalide returnează o eroare).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - API HTTP local: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` sau `{}` pentru toate).

---

<a id="prerequisites-and-limits"></a>

## Cerințe preliminare și limite

- **scrcpy-server v5.1:** Descărcat automat la prima utilizare în `~/.skyphone/bin/scrcpy-server-v5.1` cu verificare SHA-256 (`SKYPHONE_SCRCPY_SERVER` pentru suprascriere sau `skyphone doctor --prefetch`).
- **Abonament ChatGPT:** **ChatGPT Plus, Pro și ProMax** sunt toate acceptate pentru sesiunile `/realtime/sd`; este necesar un abonament ChatGPT plătit activ (conturile Free nu acceptă controlul Skydive în timp real).
- **Codec video Skydive:** răspunsurile SDP `/realtime/sd` negociază în prezent **doar H.264** — păstrează `--video-codec h264` pentru sesiunile Skydive. H.265 este suportat pentru `--dry-run` și punctele finale care negociază H.265 în răspunsul SDP.
- **Setări de securitate ale producătorilor Android (video funcționează, atingerile nu au efect):**
  - **Xiaomi / Redmi / POCO:** activează *Depanare USB (Setări de securitate)* în Opțiuni dezvoltator.
  - **OPPO / OnePlus / realme:** activează atingerile simulate USB și *Dezactivare monitorizare permisiuni* în Opțiuni dezvoltator.
  - **vivo / iQOO:** activează *Clicuri simulate USB* în Opțiuni dezvoltator.
  - `skyphone` detectează erorile `INJECT_EVENTS` / `SecurityException` și înregistrează ghidaje specifice mărcii fără a închide sesiunea.
- **Ecrane `FLAG_SECURE`:** paginile bancare, de plată și de parolă afișează cadre negre prin designul Android. `skyphone` înregistrează un indiciu neblocant (`--secure-hint false` pentru dezactivare); introdu credențialele manual pe telefon, iar sesiunea reia automat după închiderea paginii securizate.
- **Microfon pe macOS:** acordă permisiunea Microfon terminalului / IDE-ului în *Configurări de sistem → Intimitate și securitate → Microfon* sau folosește `--text`.
- **Fără blocare integrată a acțiunilor:** Nu există dialoguri de confirmare, liste de aplicații permise/blocate sau limite de frecvență. Controalele de oprire sunt `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop` și MCP `stop_session`.

---

<a id="faq"></a>

## Întrebări frecvente

<details>
<summary><strong>Pot folosi skyphone cu ChatGPT Plus sau o cheie API?</strong></summary>

Da — **ChatGPT Plus, Pro și ProMax** funcționează toate cu un abonament ChatGPT plătit activ. Controlul în timp real apelează punctul final `/realtime/sd` din ChatGPT folosind autentificarea ta ChatGPT (OAuth în browser sau credențiale Codex CLI importate), nu o cheie API de platformă. Conturile Free au nevoie de un abonament plătit pentru sesiunile Skydive. Instrumentele MCP directe (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) nu folosesc Skydive și funcționează fără abonament.
</details>

<details>
<summary><strong>Cum mă autentific pe un server la distanță sau în Codex CLI?</strong></summary>

În Codex (sau pe orice mașină cu `~/.codex/auth.json`), rulează `skyphone login --import-codex` — sau `skyphone up`, care importă automat credențialele Codex când stdin este neinteractiv. Pe gazde SSH/headless, rulează `skyphone login --manual`, deschide URL-ul afișat în orice browser și lipește înapoi în terminal adresa redirecționată `http://localhost:1455/auth/callback?code=...&state=...` (este normal ca pagina din browser să nu se încarce).
</details>

<details>
<summary><strong>De ce devine ecranul negru pe paginile de plată sau de parolă?</strong></summary>

Aceste aplicații își marchează ferestrele cu `FLAG_SECURE` din Android, ceea ce interzice captura ecranului la nivel de sistem — `scrcpy` primește cadre negre. Finalizează manual pasul securizat pe telefon; `skyphone` menține sesiunea WebRTC deschisă și reia imediat ce revin cadrele normale.
</details>

<details>
<summary><strong>Cere skyphone confirmare înainte de a trimite mesaje sau de a face cumpărături?</strong></summary>

Nu. `skyphone` este intenționat neblocant: orice ecran pe care ADB îl poate oglindi poate fi operat de model. Folosește instrucțiuni bine delimitate, testează mai întâi pe dispozitive secundare sau emulatoare și oprește imediat sesiunile cu `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop` sau MCP `stop_session`.
</details>

---

<a id="contributing"></a>

## Contribuții

Contribuțiile sunt binevenite — în special rapoarte de compatibilitate pe dispozitive reale, cazuri limită de gesturi/rezoluții și îmbunătățiri ale instrumentelor MCP. Rulează aceleași verificări ca în [CI](../../.github/workflows/ci.yml) înainte de a deschide un pull request:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Resursele mărcii se găsesc în [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (pictogramă de aplicație din sticlă mată) și [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (șablon monocrom pentru bara de meniu / favicon).

## 🧩 Mai multe proiecte de [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — MCP și CLI open-source de apărare albastră Counter-REA care îți protejează lansările software împotriva agenților AI de inginerie inversă.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Spațiu de lucru nativ desktop și mobil care unește boții AI cu camere de colaborare multi-agent și MCP local bazat pe aprobare.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Mediu de execuție pentru agenți de programare cu un nucleu mic de judecată.

<a id="license"></a>

## Licență

ChatGPT și Skydive sunt mărci comerciale ale OpenAI.

Licențiat dual, la alegerea ta, sub [Licența MIT](../../LICENSE) sau [Licența Apache, Versiunea 2.0](../../LICENSE). Drepturi de autor aparțin contribuitorilor skyphone.

## Istoricul stelelor

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

Comunitatea de suport: [LINUX DO](https://linux.do)

</div>
