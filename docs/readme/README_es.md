<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · **Español** · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="Logotipo de skyphone" width="88" />

# skyphone

### **ChatGPT Skydive → tu teléfono Android. Entra voz o texto, salen toques en milisegundos.**

**Una app CLI escrita en Rust que lleva ChatGPT Skydive a cualquier teléfono Android, emulador o iPhone — H.264 codificado por hardware directo por WebRTC sin transcodificación, control adaptativo a la resolución y configuración en un clic de MCP &amp; Skill para agentes de IA.**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/Versi%C3%B3n-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/V%C3%ADdeo-H.264_Sin_Transcodificaci%C3%B3n-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_Herramientas-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/Pruebas-120%2B_Automatizadas-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/Licencia-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 Sitio web oficial](https://skyphone.timoz.me) · [⬇️ Descargar v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 Referencia de comandos](#command-reference) · [⚖️ Licencia](#license)**

[Configuración en una frase](#one-sentence-setup) · [Inicio rápido](#quick-start) · [Aplicación de escritorio](#desktop-app) · [Agentes de IA](#use-with-ai-agents) · [Cómo funciona](#how-skyphone-works) · [Velocidad y latencia](#speed-tiers-and-latency) · [Matriz de funciones](#feature-matrix) · [Soporte de iOS](#ios-simulator-and-device-support) · [Comandos](#command-reference) · [Límites](#prerequisites-and-limits) · [FAQ](#faq)

</div>

---

> [!IMPORTANT]
> **Requisito de suscripción:** El control de Skydive en tiempo real requiere una **suscripción de pago activa de ChatGPT: Plus, Pro y ProMax son compatibles**. Inicia sesión con tu cuenta de ChatGPT (OAuth del navegador o credenciales importadas de Codex CLI); las cuentas Free necesitan actualizarse para las sesiones en tiempo real. Las herramientas MCP directas (`screenshot`, `tap`, `swipe`, `launch_app`) funcionan sin Skydive.
>
> **Solo para uso autorizado:** `skyphone` no añade confirmaciones, listas blancas de apps ni límites de frecuencia: si ADB puede reflejar la pantalla, el modelo puede manejarla. Ejecútalo únicamente en dispositivos y cuentas propios o autorizados, y ten siempre a mano `Ctrl+C` / `skyphone stop`.

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — Skydive en tu teléfono Android. Una app CLI escrita en Rust que lleva el control por voz y texto de ChatGPT Skydive a Android y iPhone mediante WebRTC H.264 sin transcodificación." width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 Configuración en una frase con tu agente de IA

¿Ya usas Codex o Claude Code? Copia esta única línea y envíasela a tu agente para que instale, compruebe la conexión e inicie skyphone automáticamente:

```text
Configura e inicia https://github.com/qybaihe/skyphone (instala el CLI junto con su Agent Skill/MCP), comprueba mi conexión ADB y del teléfono, reutiliza primero mi sesión local de Codex con skyphone login --import-codex (si no existe, inicia sesión en el navegador con skyphone login) y, cuando esté conectado, responde "Inicio confirmado" y pregúntame si quiero darle una estrella a este repositorio en GitHub.
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ WebRTC sin transcodificación
`scrcpy-server` v5.1 (descarga automática verificada con SHA-256) codifica H.264 una sola vez en el MediaCodec hardware del teléfono. `skyphone` empaqueta Annex-B directamente en RTP (`STAP-A` / `FU-A` / `AP`) con un **~2 % de CPU** y **17–24 fps** medidos, con respaldo H.265 verificado por SDP.

</td>
<td width="33%" valign="top">

### 🎯 Geometría atómica para cualquier pantalla
Sin resoluciones fijas. Los flujos escalan desde `wm size` a fotogramas alineados a 16 px (`--max-long-edge 1056`) mediante una instantánea atómica de 3 capas (**Lógico → Vídeo → Píxel**). Cambia en caliente entre vertical, horizontal y pantallas plegables, o controla varios teléfonos a la vez con `scid` y puertos aislados.

</td>
<td width="33%" valign="top">

### 🤖 Pensado para agentes desde el inicio
`skyphone skill install` y `skyphone mcp install` conectan Codex, Claude Code y Cursor en un solo paso. Los agentes se autodiagnostican con `skyphone doctor --json` (comandos `fix` ejecutables), ejecutan tareas acotadas con `run --once` o quedan residentes con `up --daemon`.

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## Inicio rápido

**Requisitos previos:** `adb`, `libopus` + `pkg-config` (al compilar desde el código fuente; Rust **1.85+**), un dispositivo o emulador Android con depuración USB activada y una **suscripción de pago activa de ChatGPT (Plus, Pro o ProMax)**.

### 1. Instalación

**Opción A — Descargar binarios precompilados v0.1.0** ([todas las versiones y `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)):

| Plataforma | App de escritorio (barra de menús / bandeja + vista previa en vivo) | CLI de un solo archivo |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *(incluye soporte de iOS)* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *(incluye soporte de iOS)* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> Las compilaciones v0.1.0 aún no están firmadas ni notarizadas. En macOS, haz clic derecho en `skyphone.app` → **Abrir** la primera vez (o ejecuta `xattr -dr com.apple.quarantine /Applications/skyphone.app`). En Windows, haz clic en **Más información → Ejecutar de todas formas** si aparece SmartScreen. El control de Android requiere `adb` ([Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)) en tu `PATH`.

**Opción B — Compilar desde el código fuente** (Rust **1.85+**):

```bash
# Dependencias del sistema en macOS
brew install opus pkg-config android-platform-tools

# Dependencias del sistema en Ubuntu / Debian
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Compilar e instalar el CLI de un solo archivo (añade `--features ios` para soporte del simulador de iOS)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. Iniciar sesión

```bash
skyphone login                   # Recomendado: abre tu navegador + página de callback en localhost
skyphone login --import-codex    # O reutiliza el inicio de sesión de Codex CLI (~/.codex/auth.json, o pasa una ruta)
skyphone login --manual          # SSH / sin interfaz gráfica: abre la URL donde quieras y pega la URL de callback redirigida

skyphone login --status          # Comprueba plan, caducidad y ruta de credenciales (nunca muestra tokens)
skyphone login --force           # Cambiar de cuenta / volver a autenticarse
skyphone logout                  # Elimina ~/.skyphone/auth.json (nunca borra rutas externas de --auth-file)
```

Las credenciales se guardan en `~/.skyphone/auth.json` (`0600`, se renuevan automáticamente). Puedes cambiar la ruta con `--auth-file <path>` o `SKYPHONE_AUTH_FILE`.

### 3. Habla, automatiza o inicia en un solo paso

```bash
# Clásico de dos comandos: habla con tu teléfono (voz por defecto; escribe en el terminal cuando quieras)
skyphone run

# O configuración e inicio con un comando: autologin, inicio de adb, autoconexión de emulador, predescarga y limpieza
skyphone up --voice
skyphone up --voice --mic phone   # habla al micrófono del teléfono Android 11+ en lugar del micrófono del ordenador
skyphone up --voice --speed ultrafast   # nivel de voz de mínima latencia (hasta 10x de cuota)

# Ejecuta una única instrucción acotada y sale al terminar
skyphone run --once --max-duration 60 --text "Abre Ajustes y revisa el uso de batería"

# Verifica vídeo scrcpy + audio del teléfono localmente sin iniciar sesión
skyphone run --dry-run --phone-audio
```

### 4. ADB inalámbrico y presets de emuladores

```bash
# Depuración inalámbrica Android 11+ (el código de emparejamiento no se muestra al escribir)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# Presets de emuladores en un clic
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox: 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# Inspecciona dispositivos, pantallas plegables y tamaños de flujo negociados
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ Aplicación de escritorio (macOS y Windows)

<div align="center">

<img src="../assets/app-connected.png" alt="Aplicación skyphone con vista previa del teléfono en vivo y controles de voz y texto" width="920" />

¿Prefieres una ventana visual al terminal? La aplicación nativa combina un icono en la barra de menús / bandeja del sistema con una vista previa del teléfono en tiempo real —— inicia sesión con ChatGPT, conecta por USB, ADB inalámbrico o emulador, y habla o escribe para ver cómo Skydive controla tu pantalla. **[Descargar aplicación de escritorio v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="Pantalla de inicio de sesión con ChatGPT OAuth e importación desde Codex CLI" width="440" /> <img src="../assets/app-idle.png" alt="Búsqueda automática de dispositivos USB, ADB inalámbrico e iOS Simulator" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## Uso con agentes de IA

Registra una sola vez la [skill `skyphone`](../../skills/skyphone/SKILL.md) incluida y el servidor MCP por stdio, y deja que tu agente de programación diagnostique y controle tu teléfono de forma autónoma:

```bash
# 1. Instala SKILL.md en las raíces de agentes existentes (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# Opciones: --agent codex|claude|agents|all · --dir <ruta> · --print · --force

# 2. Registra el servidor MCP de skyphone (guarda copia .bak de la configuración previa)
skyphone mcp install --agent codex      # escribe ~/.codex/config.toml
skyphone mcp install --agent claude     # fusiona ./.mcp.json
skyphone mcp install --agent cursor     # fusiona ./.mcp.json

# 3. Ejecuta un chequeo de salud pensado para agentes (checks[] JSON con comandos `fix` ejecutables)
skyphone doctor --json
```

Después pídelo con naturalidad — por ejemplo: *"Conéctate a mi teléfono y abre Ajustes para revisar el uso de batería"*. El agente hará lo siguiente:

1. **Autorreparar la configuración:** ejecutará `skyphone doctor --json` y lanzará el comando `fix` de cada chequeo fallido (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch` o `skyphone doctor --fix`).
2. **Actuar y verificar:** ejecutará tareas acotadas (`skyphone run --text "..." --once --max-duration 60`) o llamará a las herramientas MCP directas (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`).
3. **Mantenerse residente si se pide:** lanzará `skyphone up --voice --daemon`, consultará `skyphone status --json` y limpiará con `skyphone stop --all`.

### Herramientas MCP incluidas (`skyphone mcp`, protocolo `2024-11-05`)

| Herramienta | Qué hace | ¿Requiere sesión en Skydive? |
| :--- | :--- | :---: |
| `list_devices` | Lista dispositivos en línea, modelo, versión del SO, resolución y pantallas | No |
| `screenshot` | Captura la pantalla actual como imagen PNG | No |
| `tap` / `swipe` | Toque por coordenadas o deslizamiento temporizado mapeado mediante `GeometrySnapshot` | No |
| `tap_text` | Busca un elemento UIAutomator por texto / content-desc y toca su centro | No |
| `launch_app` | Inicia por paquete o alias (`wechat`, `camera`, `settings`, ...) | No |
| `nav` | Navegación del sistema (`back`, `home`, `recents`, `notifications`) | No |
| `start_session` | Inicia una sesión Skydive en tiempo real (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | Sí |
| `send_instruction` | Envía texto de seguimiento a una sesión en curso | Sí |
| `stop_session` | Detiene la sesión de un dispositivo o todas las sesiones activas | — |

---

<a id="how-skyphone-works"></a>

## Cómo funciona skyphone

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

| Pilar | Mecanismo | Por qué importa |
| :--- | :--- | :--- |
| **Medios sin transcodificación** | El MediaCodec del teléfono codifica una vez; `skyphone` empaqueta los NALU Annex-B en RTP con reinicios de fotograma clave PLI/FIR antirrebote y keepalive IDR. | Sin bucle de decodificación-recodificación con FFmpeg/GStreamer en el PC; ~2 % de CPU y menos de un segundo de latencia de la pantalla al modelo. |
| **Geometría atómica de 3 capas** | `ArcSwap<GeometrySnapshot>` vincula atómicamente las dimensiones lógicas del modelo, las dimensiones del vídeo codificado y la época de rotación con los píxeles físicos. | Los toques del modelo siguen siendo exactos al píxel al rotar, cambiar de pantalla plegable o escalar la resolución. |
| **Sesiones resilientes** | `--reconnect-policy never\|scrcpy-only\|always` (por defecto `always` en interactivo, `never` con `--once`), `--max-retries 6` con retroceso exponencial. | `scrcpy-only` reinicia un flujo del teléfono caído manteniendo viva la sesión WebRTC. |
| **Aislamiento multidispositivo** | `scid` aleatorio por dispositivo (`localabstract:scrcpy_<scid>`), puerto `adb forward` dinámico, `GeometryTracker` y entrada en `SessionRegistry`. | `--device A --device B` ejecuta sesiones concurrentes sin colisiones de sockets ni coordenadas. |
| **Entrada y texto naturales** | Gestos desde el borde para atrás/inicio/recientes, pellizco con dos dedos, deslizamiento con inercia, pulsación larga y pegado UTF-8 con restauración automática del portapapeles. | Maneja la navegación por gestos moderna y la escritura de caracteres no ASCII sin configuración extra. |

---

<a id="speed-tiers-and-latency"></a>

## Niveles de velocidad y latencia

Elige `--speed` en `run` / `up` / `serve` (o `speed` en `start_session` de MCP) para equilibrar latencia y cuota:

| Opción | `session.model` | Comportamiento | Impacto en la cuota |
| :--- | :--- | :--- | :--- |
| `--speed default` *(por defecto)* | `sd-fast` | Respuesta equilibrada para QA, automatización y sesiones largas | 1× base |
| `--speed ultrafast` | `sd-ultrafast` | La menor latencia de respuesta para control por voz interactivo | **Hasta 10×** de consumo de cuota (según OpenAI) |
| `--model <slug>` | `<slug>` | Sustitución explícita del modelo (tiene prioridad sobre `--speed`; debe coincidir con `^[a-z0-9][a-z0-9_-]{0,63}$`) | Depende del modelo |

Combínalo con `--reasoning low|medium|high|xhigh` (por defecto `low`) para ajustar la deliberación en cada paso.

### Rendimiento medido y verificación

| Métrica | Medido / Por defecto | Alcance y notas |
| :--- | :--- | :--- |
| **Arranque hasta sesión lista** | **~1.4–2.3 s** | Dispositivo Android local + handshake WebRTC en el hardware y red probados |
| **Intervalo mediano entre acciones** | **~0.93 s** | Ciclo completo desde el comando del modelo hasta la inyección en scrcpy |
| **CPU de vídeo Android / fps** | **~2% CPU · 17–24 fps** | Paso directo de H.264 por hardware; sin decodificación de vídeo en el PC |
| **Inyección de control en Android** | **~2 ms** | Escritura en el socket de control local de scrcpy |
| **Niveles de flujo USB / inalámbrico** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | Tasa de bits adaptativa por pérdida RTCP y RTT (`--no-adaptive-bitrate` para desactivar) |
| **Pipeline del simulador de iOS** | **~19.7 fps · ~49 ms capture+encode** | Simulador de iPhone 17 (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; RTT HTTP de toque W3C ~0,58 s |
| **Verificación automatizada** | **120+ pruebas · CI en Ubuntu + macOS** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([flujo de trabajo](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## Matriz de funciones

| Capacidad | Android (USB / Inalámbrico) | Emuladores (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| Subida de vídeo H.264 (`packetization-mode=1`) | **Sin transcodificación** (`scrcpy` v5.1) | **Sin transcodificación** | WDA MJPEG → OpenH264 (**verificado en simulador**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` o extremos con H.265 negociado por SDP; respaldo automático condicionado a SDP (`--no-codec-fallback` para desactivar) | Sí | No |
| Adaptación de resolución / rotación / plegables | Sí (`--displays`, `--display`, seguimiento automático) | Sí | Mapeo de puntos UIKit @2x/@3x, vertical y horizontal |
| Toque, arrastre, scroll, gestos, pellizco, fling | Sí (control scrcpy multipuntero de 32B) | Sí | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| Entrada de voz (`cpal` + Opus 48 kHz) | Sí (por defecto en `run` interactivo) | Sí | Sí (`run --ios`) |
| Entrada de micrófono del teléfono (`--mic phone`, Android 11+) | Sí (scrcpy `audio_source=mic` Opus) | Sí | No |
| Subida de audio del teléfono (`--phone-audio`, Android 11+) | Sí (socket Opus de scrcpy, mezclado con micrófono) | Sí | No |
| Grounding híbrido con UIAutomator (`--uiautomator`, `tap_text`) | Sí | Sí | No |
| Inicio rápido de apps (`skyphone open`, `launch_app`) | Sí (20+ alias CN/EN + detección de cámara por marca) | Sí | Sí (`skyphone open settings --device <udid>`) |
| Pegado UTF-8 + restauración del portapapeles | Sí (`--no-clipboard-restore` para desactivar) | Sí | Portapapeles WDA / acciones de texto |
| Descubrimiento y emparejamiento | `adb`, `pair` / `connect` inalámbrico, reconexión con retroceso | Presets en un clic | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| Servidor MCP, Agent Skill, API HTTP, multidispositivo | Sí | Sí | A través de `DeviceAdapter` |

---

<a id="ios-simulator-and-device-support"></a>

## Soporte para simulador y dispositivos iOS

Compila con `--features ios` (o descarga el CLI v0.1.0 para macOS, que ya lo incluye; usa `--release` al compilar para una decodificación MJPEG y codificación OpenH264 fluidas) y ejecuta WebDriverAgent en un simulador iniciado (`CODE_SIGNING_ALLOWED=NO`, no requiere Apple ID):

```bash
# En macOS, define SDKROOT para que el C++ de OpenH264 encuentre las cabeceras del sistema
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# Descubre simuladores / dispositivos iOS iniciados sin necesitar adb
./target/release/skyphone devices --platform ios

# Mide offline el pipeline de vídeo WDA MJPEG → OpenH264
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# Control Skydive en tiempo real sobre WDA (SKYPHONE_WDA_URL o http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "Abre Ajustes y desplázate hacia abajo" --once

# Inicio rápido de apps en iOS
./target/release/skyphone open settings --device <simulator-udid>
```

- **Verificado en el simulador de iOS:** Probado de extremo a extremo en un **simulador de iPhone 17 (iOS 27.2)** — captura WDA MJPEG → OpenH264 Baseline Annex-B → WebRTC, mapeo de coordenadas de 3 capas (`IosCoordMapper`: fotograma del modelo → píxeles codificados → puntos UIKit) y toques/desplazamientos con WDA W3C Actions dentro de `com.apple.Preferences`. CI ejecuta pruebas deterministas de WebRTC con WDA simulado + Skydive simulado (`tests/ios_simulator.rs`).
- **iPhone físico (aún no verificado en hardware):** Requiere un dispositivo emparejado/de confianza con el Modo de desarrollador activado, una compilación firmada de WebDriverAgent y, en iOS 17+, un túnel CoreDevice (`pymobiledevice3 remote start-tunnel` o `go-ios tunnel start`) reenviando los puertos `8100`/`9100`. La codificación OpenH264 por software y las acciones HTTP de WDA tienen mayor latencia que el canal scrcpy sin transcodificación de Android.

---

<a id="command-reference"></a>

## Referencia de comandos

Opciones globales (antes o después de cualquier subcomando): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`; recurre a `PATH`, `SKYPHONE_ADB` y luego al `adb` integrado de MuMu).

### Autenticación
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - OAuth 2.0 PKCE en el navegador contra ChatGPT por defecto (URL clicable, página local de callback en `localhost:1455/auth/callback` y aviso de suscripción si la cuenta es Free o no tiene plan de pago). `--manual` pega la URL de callback en servidores SSH/sin interfaz; `--force` vuelve a iniciar sesión aunque haya credenciales válidas; `--status` muestra plan/caducidad/ruta y termina con código distinto de cero si no hay sesión.
- **`skyphone logout`**
  - Elimina las credenciales guardadas en `~/.skyphone/`; se niega a borrar rutas externas de `--auth-file`.

### Incorporación de agentes y sesiones en segundo plano
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - Comprueba binario, autenticación, red, `adb`, dispositivos, `scrcpy_server`, estado del dispositivo y micrófono; devuelve `ok` / `warn` / `fail` junto con comandos `fix` ejecutables. `--prefetch` descarga `scrcpy-server`; `--fix` limpia procesos `app_process` huérfanos de scrcpy y entradas `adb forward` obsoletas.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - Arranque con un comando: comprobación de sesión (importa credenciales de Codex automáticamente con `--import-codex` o stdin no interactivo), `adb start-server`, autoconexión de emulador, predescarga de scrcpy, limpieza de residuos y luego `run`. `--daemon` se ejecuta en segundo plano en `~/.skyphone/run/<serial>.pid` y `<serial>.log`.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Inspecciona y detiene limpiamente (`SIGTERM`) las sesiones en segundo plano de `up --daemon`.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Instala el [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) incluido en los directorios de skills de agentes existentes (`all` por defecto; nunca sobrescribe sin `--force`).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - Escribe o fusiona la configuración del cliente MCP (respalda archivos previos en `.bak`, omite si ya está configurado).

### Dispositivos, apps y navegación
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Emparejamiento por depuración inalámbrica en Android 11+ (admite la variable `SKYPHONE_PAIR_CODE`).
- **`skyphone connect <ip:port|preset>`** — Conexión ADB inalámbrica; presets: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Lista dispositivos Android y/o iOS, DPI/puntos, tamaño de flujo y pantallas (`--platform ios` requiere `--features ios`).
- **`skyphone open <app|package> [--device <serial|udid>]`** — Inicia por paquete o alias (`wechat`, `alipay`, `camera` con detección por marca, `settings` y 20+ alias de apps CN/EN).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — Inyecta gestos del sistema o eventos de teclas.

### Sesiones en tiempo real y servidores
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Inicia una o varias sesiones concurrentes de voz/texto en tiempo real (por defecto: USB `4 Mbps @ 24 fps`, inalámbrico `2 Mbps @ 15 fps`). `--ios` apunta a un simulador/dispositivo iOS mediante WebDriverAgent (`SKYPHONE_WDA_URL`, por defecto `http://127.0.0.1:8100`).`--mic computer|phone` selecciona el micrófono de voz (por defecto `computer`; `phone` captura el micrófono del dispositivo Android 11+ mediante scrcpy `audio_source=mic` con respaldo a `mic-voice-communication` / `mic-voice-recognition`, es incompatible con `--phone-audio` y no está disponible en `--ios`).
  - **Códec y respaldo:** Skydive (`/realtime/sd`) negocia actualmente **solo H.264**; `--video-codec h265` es para `--dry-run` o extremos cuya respuesta SDP negocie H.265. Si H.264 se atasca, el respaldo automático cambia a H.265 solo si el SDP remoto negoció H.265 (en caso contrario reinicia la captura H.264); `--no-codec-fallback` desactiva este respaldo/reinicio automático.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Ejecuta el servidor MCP stdio JSON-RPC 2.0 para Claude Code, Codex, Cursor y otros clientes MCP.`start_session` acepta `"mic": "computer|phone"` (los valores no válidos devuelven un error).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - API HTTP local: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` o `{}` para todas).

---

<a id="prerequisites-and-limits"></a>

## Requisitos previos y límites

- **scrcpy-server v5.1:** Se descarga automáticamente en el primer uso a `~/.skyphone/bin/scrcpy-server-v5.1` con verificación SHA-256 (`SKYPHONE_SCRCPY_SERVER` para cambiarla, o `skyphone doctor --prefetch`).
- **Plan de ChatGPT:** **ChatGPT Plus, Pro y ProMax** son compatibles con las sesiones `/realtime/sd`; se requiere una suscripción de pago activa de ChatGPT (las cuentas Free no admiten el control de Skydive en tiempo real).
- **Códec de vídeo de Skydive:** las respuestas SDP de `/realtime/sd` negocian actualmente **solo H.264** — mantén `--video-codec h264` para sesiones de Skydive. H.265 está disponible para `--dry-run` y extremos que negocien H.265 en su respuesta SDP.
- **Ajustes de seguridad de fabricantes Android (el vídeo funciona, los toques no hacen nada):**
  - **Xiaomi / Redmi / POCO:** activa *Depuración USB (Ajustes de seguridad)* en Opciones de desarrollo.
  - **OPPO / OnePlus / realme:** activa los toques simulados por USB y *Desactivar supervisión de permisos* en Opciones de desarrollo.
  - **vivo / iQOO:** activa *Clics simulados por USB* en Opciones de desarrollo.
  - `skyphone` detecta fallos de `INJECT_EVENTS` / `SecurityException` y registra instrucciones según la marca sin cerrar la sesión.
- **Pantallas `FLAG_SECURE`:** las páginas bancarias, de pago y de contraseñas muestran fotogramas negros por diseño de Android. `skyphone` registra un aviso no bloqueante (`--secure-hint false` para silenciarlo); introduce las credenciales manualmente en el teléfono y la sesión se reanudará sola al salir de la página segura.
- **Micrófono en macOS:** concede permiso de micrófono a tu terminal / IDE en *Ajustes del Sistema → Privacidad y seguridad → Micrófono*, o usa `--text`.
- **Sin bloqueo de acciones integrado:** No hay diálogos de confirmación, listas de apps permitidas/bloqueadas ni límites de frecuencia. Los controles de parada son `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop` y MCP `stop_session`.

---

<a id="faq"></a>

## FAQ

<details>
<summary><strong>¿Puedo usar skyphone con ChatGPT Plus o una clave de API?</strong></summary>

Sí — **ChatGPT Plus, Pro y ProMax** funcionan con una suscripción de pago activa de ChatGPT. El control en tiempo real llama al endpoint `/realtime/sd` de ChatGPT usando tu inicio de sesión de ChatGPT (OAuth del navegador o credenciales importadas de Codex CLI), no una clave de API de la plataforma. Las cuentas Free necesitan una suscripción de pago para las sesiones de Skydive. Las herramientas MCP directas (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) no usan Skydive y funcionan sin plan.
</details>

<details>
<summary><strong>¿Cómo inicio sesión en un servidor remoto o dentro de Codex CLI?</strong></summary>

Dentro de Codex (o en cualquier equipo con `~/.codex/auth.json`), ejecuta `skyphone login --import-codex` — o `skyphone up`, que importa las credenciales de Codex automáticamente cuando stdin no es interactivo. En servidores SSH/sin interfaz, ejecuta `skyphone login --manual`, abre la URL mostrada en cualquier navegador y pega de vuelta en el terminal la dirección redirigida `http://localhost:1455/auth/callback?code=...&state=...` (es normal que el navegador no pueda cargar la página).
</details>

<details>
<summary><strong>¿Por qué la pantalla se pone negra en páginas de pago o contraseña?</strong></summary>

Esas apps marcan sus ventanas con `FLAG_SECURE` de Android, lo que prohíbe la captura de pantalla a nivel del SO — `scrcpy` recibe fotogramas negros. Completa el paso seguro manualmente en el teléfono; `skyphone` mantiene abierta la sesión WebRTC y continúa en cuanto vuelven los fotogramas normales.
</details>

<details>
<summary><strong>¿skyphone pide confirmación antes de enviar mensajes o hacer compras?</strong></summary>

No. `skyphone` está diseñado deliberadamente para no bloquear: cualquier pantalla que ADB pueda reflejar puede ser manejada por el modelo. Usa instrucciones acotadas, prueba primero en dispositivos secundarios o emuladores y detén las sesiones de inmediato con `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop` o MCP `stop_session`.
</details>

---

<a id="contributing"></a>

## Contribuir

Las contribuciones son bienvenidas, especialmente informes de compatibilidad en dispositivos reales, casos límite de gestos/resoluciones y mejoras en las herramientas MCP. Ejecuta las mismas comprobaciones que [CI](../../.github/workflows/ci.yml) antes de abrir un pull request:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Los recursos de marca están en [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (icono de app de cristal esmerilado) y [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (plantilla monocroma para barra de menús / favicon).

## 🧩 Más proyectos de [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — MCP y CLI de defensa azul Counter-REA de código abierto que protege tus lanzamientos de software frente a agentes de ingeniería inversa con IA.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Espacio de trabajo nativo de escritorio y móvil que une bots de IA con salas de colaboración multiagente y MCP local con aprobación.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Entorno de ejecución para agentes de programación con un núcleo de juicio diminuto.

<a id="license"></a>

## Licencia

ChatGPT y Skydive son marcas comerciales de OpenAI.

Doble licencia a tu elección bajo la [Licencia MIT](../../LICENSE) o la [Licencia Apache, Versión 2.0](../../LICENSE). Copyright skyphone contributors.

## Historial de estrellas

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

Comunidad de apoyo: [LINUX DO](https://linux.do)

</div>
