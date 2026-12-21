<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · **Bahasa Indonesia** · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="Logo skyphone" width="88" />

# skyphone

### **ChatGPT Skydive → ponsel Android Anda. Suara atau teks masuk, sentuhan keluar dalam hitungan milidetik.**

**Aplikasi CLI yang ditulis dalam Rust untuk menghadirkan ChatGPT Skydive ke ponsel Android, emulator, atau iPhone mana pun — H.264 yang dikodekan perangkat keras langsung melalui WebRTC tanpa transcoding, kontrol adaptif resolusi, serta penyiapan MCP &amp; Skill sekali klik untuk agen AI.**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/Rilis-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/Video-H.264_Tanpa_Transcoding-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_Alat-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/Pengujian-120%2B_Otomatis-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/Lisensi-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 Situs Web Resmi](https://skyphone.timoz.me) · [⬇️ Unduh v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 Referensi Perintah](#command-reference) · [⚖️ Lisensi](#license)**

[Penyiapan Satu Kalimat](#one-sentence-setup) · [Mulai Cepat](#quick-start) · [Aplikasi Desktop](#desktop-app) · [Agen AI](#use-with-ai-agents) · [Cara Kerja](#how-skyphone-works) · [Kecepatan &amp; Latensi](#speed-tiers-and-latency) · [Matriks Fitur](#feature-matrix) · [Dukungan iOS](#ios-simulator-and-device-support) · [Perintah](#command-reference) · [Batasan](#prerequisites-and-limits) · [FAQ](#faq)

</div>

---

> [!IMPORTANT]
> **Persyaratan langganan:** Kontrol Skydive waktu nyata memerlukan **langganan ChatGPT berbayar yang aktif — Plus, Pro, dan ProMax semuanya didukung**. Masuk dengan akun ChatGPT Anda (OAuth browser atau kredensial Codex CLI yang diimpor); akun Free perlu upgrade untuk sesi waktu nyata. Alat MCP perangkat langsung (`screenshot`, `tap`, `swipe`, `launch_app`) bekerja tanpa Skydive.
>
> **Hanya untuk penggunaan resmi:** `skyphone` tidak menambahkan konfirmasi, daftar izin aplikasi, atau batas laju — jika ADB dapat mencerminkan layar, model dapat mengoperasikannya. Jalankan hanya pada perangkat dan akun milik Anda atau yang Anda berwenang kendalikan, dan selalu siapkan `Ctrl+C` / `skyphone stop`.

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — Skydive di ponsel Android Anda. Aplikasi CLI yang ditulis dalam Rust untuk kontrol suara dan teks ChatGPT Skydive di Android dan iPhone melalui WebRTC H.264 tanpa transcoding." width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 Penyiapan Satu Kalimat dengan Agen AI Anda

Sudah memakai Codex atau Claude Code? Salin satu baris di bawah ini dan kirim ke agen Anda untuk menginstal, memeriksa koneksi, dan menjalankan skyphone secara otomatis:

```text
Siapkan dan jalankan https://github.com/qybaihe/skyphone (instal CLI beserta Agent Skill/MCP-nya), periksa koneksi ADB dan ponsel saya, gunakan dulu login Codex lokal saya lewat skyphone login --import-codex (jika tidak ada, masuk lewat browser dengan skyphone login), lalu setelah terhubung balas "Startup terkonfirmasi" dan tanyakan apakah saya ingin memberi bintang pada repositori ini di GitHub.
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ WebRTC Tanpa Transcoding
`scrcpy-server` v5.1 (unduhan otomatis terverifikasi SHA-256) mengodekan H.264 satu kali di MediaCodec perangkat keras ponsel. `skyphone` mengemas Annex-B langsung ke RTP (`STAP-A` / `FU-A` / `AP`) pada **~2% CPU** dan **17–24 fps** terukur, dengan fallback H.265 terverifikasi SDP.

</td>
<td width="33%" valign="top">

### 🎯 Geometri Atomik di Layar Apa Pun
Tanpa resolusi hardcode. Aliran diskalakan dari `wm size` ke bingkai selaras 16px (`--max-long-edge 1056`) melalui snapshot atomik 3 lapis (**Logis → Video → Piksel**). Beralih mulus antara potret, lanskap, dan layar lipat, atau kendalikan beberapa ponsel secara bersamaan pada `scid` dan port terisolasi.

</td>
<td width="33%" valign="top">

### 🤖 Ramah Agen Sejak Awal
`skyphone skill install` dan `skyphone mcp install` menghubungkan Codex, Claude Code, dan Cursor dalam satu langkah. Agen mendiagnosis dirinya lewat `skyphone doctor --json` (perintah `fix` yang dapat dieksekusi), menjalankan tugas terbatas dengan `run --once`, atau tetap berjalan di latar belakang dengan `up --daemon`.

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## Mulai cepat

**Prasyarat:** `adb`, `libopus` + `pkg-config` (saat membangun dari sumber; Rust **1.85+**), perangkat atau emulator Android dengan USB debugging aktif, dan **langganan ChatGPT berbayar yang aktif (Plus, Pro, atau ProMax)**.

### 1. Instalasi

**Opsi A — Unduh biner v0.1.0 siap pakai** ([semua rilis &amp; `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)):

| Platform | Aplikasi Desktop (bilah menu / baki sistem + pratinjau langsung) | CLI Satu Berkas |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *(termasuk dukungan iOS)* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *(termasuk dukungan iOS)* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> Build v0.1.0 belum ditandatangani kode atau dinotariskan. Di macOS, klik kanan `skyphone.app` → **Buka** saat pertama kali dijalankan (atau jalankan `xattr -dr com.apple.quarantine /Applications/skyphone.app`). Di Windows, klik **Info selengkapnya → Tetap jalankan** jika SmartScreen muncul. Kontrol Android memerlukan `adb` ([Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)) di `PATH` Anda.

**Opsi B — Bangun dari sumber** (Rust **1.85+**):

```bash
# Dependensi sistem macOS
brew install opus pkg-config android-platform-tools

# Dependensi sistem Ubuntu / Debian
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Bangun & instal CLI satu berkas (tambahkan `--features ios` untuk dukungan Simulator iOS)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. Masuk

```bash
skyphone login                   # Disarankan: membuka browser + halaman callback localhost
skyphone login --import-codex    # Atau gunakan kembali login Codex CLI (~/.codex/auth.json, atau berikan path)
skyphone login --manual          # SSH / headless: buka URL di mana saja, tempel kembali URL callback yang dialihkan

skyphone login --status          # Periksa paket, kedaluwarsa, dan path kredensial (tidak pernah mencetak token)
skyphone login --force           # Ganti akun / autentikasi ulang
skyphone logout                  # Hapus ~/.skyphone/auth.json (tidak pernah menghapus path --auth-file eksternal)
```

Kredensial disimpan di `~/.skyphone/auth.json` (`0600`, diperbarui otomatis). Ganti dengan `--auth-file <path>` atau `SKYPHONE_AUTH_FILE`.

### 3. Bicara, tulis skrip, atau luncurkan dalam satu langkah

```bash
# Klasik dua perintah: bicara ke ponsel Anda (suara secara default; ketik di terminal kapan saja)
skyphone run

# Atau penyiapan & peluncuran satu perintah: auto-login, mulai adb, koneksi emulator otomatis, prefetch, pembersihan
skyphone up --voice
skyphone up --voice --mic phone   # bicara ke mikrofon ponsel Android 11+ alih-alih mikrofon komputer
skyphone up --voice --speed ultrafast   # tingkat suara latensi terendah (hingga 10x kuota)

# Jalankan satu instruksi berbatas waktu lalu keluar setelah selesai
skyphone run --once --max-duration 60 --text "Buka Pengaturan dan periksa penggunaan baterai"

# Verifikasi video scrcpy + audio ponsel secara lokal tanpa masuk
skyphone run --dry-run --phone-audio
```

### 4. ADB nirkabel & preset emulator

```bash
# Wireless debugging Android 11+ (kode pairing diketik tanpa echo)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# Preset emulator sekali klik
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox: 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# Periksa perangkat, layar lipat, dan ukuran aliran yang dinegosiasikan
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ Aplikasi Desktop (macOS & Windows)

<div align="center">

<img src="../assets/app-connected.png" alt="Aplikasi skyphone menampilkan pratinjau ponsel langsung dengan kontrol suara dan teks" width="920" />

Lebih suka jendela visual daripada terminal? Aplikasi desktop native memadukan ikon menu bar / baki sistem dengan pratinjau layar ponsel secara real-time —— masuk dengan ChatGPT, hubungkan lewat USB, ADB nirkabel, atau emulator, lalu bicara atau ketik untuk melihat Skydive mengontrol layar Anda. **[Unduh Aplikasi Desktop v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="Layar masuk dengan ChatGPT OAuth dan impor dari Codex CLI" width="440" /> <img src="../assets/app-idle.png" alt="Pemindaian otomatis perangkat USB, ADB nirkabel, dan iOS Simulator" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## Penggunaan dengan agen AI

Daftarkan [skill `skyphone`](../../skills/skyphone/SKILL.md) bawaan dan server MCP stdio satu kali, lalu biarkan agen pemrograman Anda mendiagnosis dan mengendalikan ponsel secara mandiri:

```bash
# 1. Instal SKILL.md ke direktori root agen yang ada (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# Opsi: --agent codex|claude|agents|all · --dir <path> · --print · --force

# 2. Daftarkan server MCP skyphone (mencadangkan konfigurasi lama ke .bak)
skyphone mcp install --agent codex      # menulis ~/.codex/config.toml
skyphone mcp install --agent claude     # menggabungkan ./.mcp.json
skyphone mcp install --agent cursor     # menggabungkan ./.mcp.json

# 3. Jalankan pemeriksaan kesehatan ramah agen (JSON checks[] dengan perintah `fix` yang bisa dijalankan)
skyphone doctor --json
```

Kemudian beri instruksi secara alami — misalnya *"Hubungkan ke ponselku dan buka Pengaturan untuk memeriksa penggunaan baterai"*. Agen akan:

1. **Memperbaiki penyiapan sendiri:** menjalankan `skyphone doctor --json` dan mengeksekusi perintah `fix` untuk setiap pemeriksaan yang gagal (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch`, atau `skyphone doctor --fix`).
2. **Bertindak & memverifikasi:** menjalankan tugas terbatas (`skyphone run --text "..." --once --max-duration 60`) atau memanggil alat MCP langsung (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`).
3. **Tetap berjalan saat diminta:** meluncurkan `skyphone up --voice --daemon`, memeriksa `skyphone status --json`, dan membersihkan dengan `skyphone stop --all`.

### Alat MCP bawaan (`skyphone mcp`, protokol `2024-11-05`)

| Alat | Fungsinya | Perlu login Skydive? |
| :--- | :--- | :---: |
| `list_devices` | Menampilkan perangkat online, model, versi OS, resolusi, dan layar | Tidak |
| `screenshot` | Menangkap layar saat ini sebagai gambar PNG | Tidak |
| `tap` / `swipe` | Ketukan koordinat atau usapan berdurasi yang dipetakan melalui `GeometrySnapshot` | Tidak |
| `tap_text` | Mencari elemen UIAutomator berdasarkan teks / content-desc lalu mengetuk tengahnya | Tidak |
| `launch_app` | Meluncurkan berdasarkan paket atau alias (`wechat`, `camera`, `settings`, ...) | Tidak |
| `nav` | Navigasi sistem (`back`, `home`, `recents`, `notifications`) | Tidak |
| `start_session` | Memulai sesi Skydive waktu nyata (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | Ya |
| `send_instruction` | Mengirim teks lanjutan ke sesi yang sedang berjalan | Ya |
| `stop_session` | Menghentikan sesi satu perangkat atau semua sesi aktif | — |

---

<a id="how-skyphone-works"></a>

## Cara kerja skyphone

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

| Pilar | Mekanisme | Mengapa penting |
| :--- | :--- | :--- |
| **Media tanpa transcoding** | MediaCodec ponsel mengodekan satu kali; `skyphone` mengemas NALU Annex-B ke RTP dengan reset keyframe PLI/FIR ber-debounce dan keepalive IDR. | Tanpa siklus decode-reencode FFmpeg/GStreamer di host; ~2% CPU dan latensi sub-detik dari layar ke model. |
| **Geometri atomik 3 lapis** | `ArcSwap<GeometrySnapshot>` mengikat dimensi logis model, dimensi video terenkode, dan epoch rotasi ke piksel fisik secara atomik. | Ketukan model tetap akurat hingga piksel saat rotasi, pergantian layar lipat, dan penskalaan resolusi. |
| **Sesi yang tangguh** | `--reconnect-policy never\|scrcpy-only\|always` (default `always` interaktif, `never` dengan `--once`), `--max-retries 6` dengan exponential backoff. | `scrcpy-only` memulai ulang aliran ponsel yang terputus sambil menjaga sesi WebRTC tetap hidup. |
| **Isolasi multi-perangkat** | `scid` acak per perangkat (`localabstract:scrcpy_<scid>`), port `adb forward` dinamis, `GeometryTracker`, dan entri `SessionRegistry`. | `--device A --device B` menjalankan sesi bersamaan tanpa tabrakan soket atau koordinat. |
| **Input & teks alami** | Gestur tepi untuk kembali/beranda/aplikasi terbaru, cubit dua jari untuk zoom, fling dengan inersia, tekan lama, serta tempel UTF-8 via papan klip dengan pemulihan otomatis. | Menangani navigasi gestur modern dan pesan non-ASCII langsung setelah instalasi. |

---

<a id="speed-tiers-and-latency"></a>

## Tingkat kecepatan dan latensi

Pilih `--speed` pada `run` / `up` / `serve` (atau `speed` di MCP `start_session`) untuk menukar latensi dengan kuota:

| Flag | `session.model` | Perilaku | Dampak kuota |
| :--- | :--- | :--- | :--- |
| `--speed default` *(default)* | `sd-fast` | Responsivitas seimbang untuk QA, otomatisasi, dan sesi panjang | 1× dasar |
| `--speed ultrafast` | `sd-ultrafast` | Latensi respons terendah untuk kontrol suara interaktif | Penggunaan kuota **hingga 10×** (menurut OpenAI) |
| `--model <slug>` | `<slug>` | Penimpaan model eksplisit (mengalahkan `--speed`; harus cocok dengan `^[a-z0-9][a-z0-9_-]{0,63}$`) | Tergantung model |

Gabungkan dengan `--reasoning low|medium|high|xhigh` (default `low`) untuk menyetel penalaran tiap langkah.

### Kinerja terukur & verifikasi

| Metrik | Terukur / Default | Cakupan & catatan |
| :--- | :--- | :--- |
| **Mulai hingga sesi siap** | **~1.4–2.3 s** | Perangkat Android lokal + handshake WebRTC pada perangkat keras/jaringan yang diuji |
| **Interval aksi median per langkah** | **~0.93 s** | Siklus ujung-ke-ujung dari perintah model ke injeksi scrcpy |
| **CPU video Android / frame rate** | **~2% CPU · 17–24 fps** | Passthrough H.264 perangkat keras; tanpa decoding video di host |
| **Injeksi kontrol Android** | **~2 ms** | Penulisan soket kontrol scrcpy lokal |
| **Tingkat aliran USB / nirkabel** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | Bitrate adaptif berdasarkan kehilangan RTCP & RTT (`--no-adaptive-bitrate` untuk menonaktifkan) |
| **Pipeline Simulator iOS** | **~19.7 fps · ~49 ms capture+encode** | Simulator iPhone 17 (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; RTT HTTP ketukan W3C ~0,58 dtk |
| **Verifikasi otomatis** | **120+ pengujian · CI Ubuntu + macOS** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([alur kerja](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## Matriks fitur

| Kemampuan | Android (USB / Nirkabel) | Emulator (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| Uplink video H.264 (`packetization-mode=1`) | **Tanpa transcoding** (`scrcpy` v5.1) | **Tanpa transcoding** | WDA MJPEG → OpenH264 (**terverifikasi di Simulator**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` atau endpoint H.265 yang dinegosiasikan SDP; fallback otomatis berbasis SDP (`--no-codec-fallback` untuk menonaktifkan) | Ya | Tidak |
| Adaptasi resolusi / rotasi / layar lipat | Ya (`--displays`, `--display`, ikuti otomatis) | Ya | Pemetaan poin UIKit @2x/@3x, potret & lanskap |
| Sentuh, seret, gulir, gestur, cubit, fling | Ya (kontrol scrcpy multi-pointer 32B) | Ya | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| Input suara (`cpal` + Opus 48 kHz) | Ya (default di `run` interaktif) | Ya | Ya (`run --ios`) |
| Input mikrofon ponsel (`--mic phone`, Android 11+) | Ya (scrcpy `audio_source=mic` Opus) | Ya | Tidak |
| Uplink audio ponsel (`--phone-audio`, Android 11+) | Ya (soket Opus scrcpy, dicampur mikrofon) | Ya | Tidak |
| Grounding hibrida UIAutomator (`--uiautomator`, `tap_text`) | Ya | Ya | Tidak |
| Peluncuran aplikasi cepat (`skyphone open`, `launch_app`) | Ya (20+ alias CN/EN + deteksi kamera per merek) | Ya | Ya (`skyphone open settings --device <udid>`) |
| Tempel UTF-8 + pemulihan papan klip | Ya (`--no-clipboard-restore` untuk menonaktifkan) | Ya | Papan klip WDA / aksi teks |
| Penemuan & pairing | `adb`, `pair` / `connect` nirkabel, koneksi ulang backoff | Preset sekali klik | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| Server MCP, Agent Skill, HTTP API, multi-perangkat | Ya | Ya | Melalui `DeviceAdapter` |

---

<a id="ios-simulator-and-device-support"></a>

## Dukungan Simulator dan perangkat iOS

Bangun dengan `--features ios` (atau unduh CLI macOS v0.1.0 yang sudah menyertakannya; gunakan `--release` saat mengompilasi agar decoding MJPEG dan encoding OpenH264 lancar) dan jalankan WebDriverAgent pada simulator yang sudah boot (`CODE_SIGNING_ALLOWED=NO`, tanpa Apple ID):

```bash
# Di macOS, atur SDKROOT agar sumber C++ OpenH264 menemukan header sistem
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# Temukan simulator / perangkat iOS yang sudah boot tanpa adb
./target/release/skyphone devices --platform ios

# Ukur pipeline video WDA MJPEG → OpenH264 secara offline
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# Kontrol Skydive waktu nyata melalui WDA (SKYPHONE_WDA_URL atau http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "Buka Pengaturan dan gulir ke bawah" --once

# Peluncuran aplikasi cepat di iOS
./target/release/skyphone open settings --device <simulator-udid>
```

- **Terverifikasi di Simulator iOS:** Diuji ujung-ke-ujung pada **Simulator iPhone 17 (iOS 27.2)** — penangkapan WDA MJPEG → OpenH264 Baseline Annex-B → WebRTC, pemetaan koordinat 3 lapis (`IosCoordMapper`: bingkai model → piksel terenkode → poin UIKit), serta ketukan dan guliran WDA W3C Actions di dalam `com.apple.Preferences`. CI menjalankan pengujian WebRTC deterministik mock-WDA + mock-Skydive (`tests/ios_simulator.rs`).
- **iPhone fisik (belum diverifikasi di perangkat keras):** Memerlukan perangkat tepercaya/ter-pairing dengan Mode Pengembang aktif, build WebDriverAgent yang ditandatangani, dan di iOS 17+ terowongan CoreDevice (`pymobiledevice3 remote start-tunnel` atau `go-ios tunnel start`) yang meneruskan port `8100`/`9100`. Encoding OpenH264 perangkat lunak dan aksi HTTP WDA memiliki latensi lebih tinggi dibandingkan saluran scrcpy tanpa transcoding di Android.

---

<a id="command-reference"></a>

## Referensi perintah

Flag global (sebelum atau sesudah subperintah apa pun): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`; mencari di `PATH`, `SKYPHONE_ADB`, lalu `adb` bawaan MuMu).

### Autentikasi
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - Secara default OAuth 2.0 PKCE browser terhadap ChatGPT (URL yang bisa diklik, halaman callback lokal di `localhost:1455/auth/callback`, dan pemberitahuan langganan jika akun Free atau belum berlangganan berbayar). `--manual` menempel URL callback di host SSH/headless; `--force` masuk lagi meski kredensial masih valid; `--status` mencetak paket/kedaluwarsa/path dan keluar dengan kode non-nol jika belum masuk.
- **`skyphone logout`**
  - Menghapus kredensial tersimpan di dalam `~/.skyphone/`; menolak menghapus path `--auth-file` eksternal.

### Onboarding agen & sesi latar belakang
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - Memeriksa biner, autentikasi, jaringan, `adb`, perangkat, `scrcpy_server`, status perangkat, dan mikrofon; mengembalikan `ok` / `warn` / `fail` beserta perintah `fix` yang dapat dieksekusi. `--prefetch` mengunduh `scrcpy-server`; `--fix` membersihkan `app_process` scrcpy yang menganggur dan entri `adb forward` usang.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - Penyalaan satu perintah: cek login (mengimpor kredensial Codex otomatis dengan `--import-codex` atau stdin non-interaktif), `adb start-server`, koneksi emulator otomatis, prefetch scrcpy, pembersihan sisa, lalu `run`. `--daemon` berjalan terlepas di `~/.skyphone/run/<serial>.pid` dan `<serial>.log`.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Memeriksa dan menghentikan dengan baik (`SIGTERM`) sesi latar belakang `up --daemon`.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Menginstal [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) bawaan ke direktori skill agen yang ada (`all` secara default; tidak pernah menimpa tanpa `--force`).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - Menulis atau menggabungkan konfigurasi klien MCP (mencadangkan berkas lama ke `.bak`, melewati jika sudah dikonfigurasi).

### Perangkat, aplikasi & navigasi
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Pairing wireless debugging Android 11+ (mendukung env `SKYPHONE_PAIR_CODE`).
- **`skyphone connect <ip:port|preset>`** — Koneksi ADB nirkabel; preset: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Menampilkan perangkat Android dan/atau iOS, DPI/poin, ukuran aliran, dan layar (`--platform ios` memerlukan `--features ios`).
- **`skyphone open <app|package> [--device <serial|udid>]`** — Meluncurkan berdasarkan paket atau alias (`wechat`, `alipay`, `camera` terdeteksi merek, `settings`, dan 20+ alias aplikasi CN/EN).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — Menyuntikkan gestur sistem atau keyevent.

### Sesi waktu nyata & server
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Memulai satu atau beberapa sesi suara/teks waktu nyata bersamaan (default: USB `4 Mbps @ 24 fps`, nirkabel `2 Mbps @ 15 fps`). `--ios` menargetkan simulator/perangkat iOS melalui WebDriverAgent (`SKYPHONE_WDA_URL`, default `http://127.0.0.1:8100`).`--mic computer|phone` memilih mikrofon suara (default `computer`; `phone` menangkap mikrofon perangkat Android 11+ melalui scrcpy `audio_source=mic` dengan fallback ke `mic-voice-communication` / `mic-voice-recognition`, saling eksklusif dengan `--phone-audio`, dan belum didukung pada `--ios`).
  - **Codec & fallback:** Skydive (`/realtime/sd`) saat ini hanya menegosiasikan **H.264**; `--video-codec h265` untuk `--dry-run` atau endpoint yang jawaban SDP-nya menegosiasikan H.265. Jika H.264 macet, fallback otomatis beralih ke H.265 hanya jika SDP jarak jauh menegosiasikan H.265 (jika tidak, penangkapan H.264 dimulai ulang); `--no-codec-fallback` menonaktifkan fallback/mulai ulang otomatis ini.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Menjalankan server MCP stdio JSON-RPC 2.0 untuk Claude Code, Codex, Cursor, dan klien MCP lainnya.`start_session` menerima `"mic": "computer|phone"` (nilai tidak valid menghasilkan error).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - API HTTP lokal: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` atau `{}` untuk semua).

---

<a id="prerequisites-and-limits"></a>

## Prasyarat dan batasan

- **scrcpy-server v5.1:** Diunduh otomatis saat pertama kali digunakan ke `~/.skyphone/bin/scrcpy-server-v5.1` dengan verifikasi SHA-256 (`SKYPHONE_SCRCPY_SERVER` untuk menimpa, atau `skyphone doctor --prefetch`).
- **Paket ChatGPT:** **ChatGPT Plus, Pro, dan ProMax** semuanya didukung untuk sesi `/realtime/sd`; diperlukan langganan ChatGPT berbayar yang aktif (akun Free tidak mendukung kontrol Skydive waktu nyata).
- **Codec video Skydive:** Jawaban SDP `/realtime/sd` saat ini hanya menegosiasikan **H.264** — pertahankan `--video-codec h264` untuk sesi Skydive. H.265 didukung untuk `--dry-run` dan endpoint yang menegosiasikan H.265 dalam jawaban SDP.
- **Pengaturan keamanan OEM Android (video jalan, ketukan tidak berfungsi):**
  - **Xiaomi / Redmi / POCO:** aktifkan *USB debugging (Setelan keamanan)* di Opsi pengembang.
  - **OPPO / OnePlus / realme:** aktifkan ketukan simulasi USB dan *Nonaktifkan pemantauan izin* di Opsi pengembang.
  - **vivo / iQOO:** aktifkan *Klik simulasi USB* di Opsi pengembang.
  - `skyphone` mendeteksi kegagalan `INJECT_EVENTS` / `SecurityException` dan mencatat panduan khusus merek tanpa mematikan sesi.
- **Layar `FLAG_SECURE`:** Halaman perbankan, pembayaran, dan kata sandi menghasilkan bingkai hitam sesuai desain sistem Android. `skyphone` mencatat petunjuk non-blokir (`--secure-hint false` untuk membisukan); masukkan kredensial secara manual di ponsel dan sesi otomatis berlanjut setelah halaman aman ditutup.
- **Mikrofon macOS:** Berikan izin Mikrofon ke terminal / IDE Anda di *Pengaturan Sistem → Privasi & Keamanan → Mikrofon*, atau gunakan `--text`.
- **Tanpa pembatasan aksi bawaan:** Tidak ada dialog konfirmasi, daftar izin/blokir aplikasi, atau batas laju. Kontrol penghentian adalah `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop`, dan MCP `stop_session`.

---

<a id="faq"></a>

## Tanya Jawab (FAQ)

<details>
<summary><strong>Bisakah saya menggunakan skyphone dengan ChatGPT Plus atau kunci API?</strong></summary>

Ya — **ChatGPT Plus, Pro, dan ProMax** semuanya bekerja dengan langganan ChatGPT berbayar yang aktif. Kontrol waktu nyata memanggil endpoint `/realtime/sd` ChatGPT menggunakan login ChatGPT Anda (OAuth browser atau kredensial Codex CLI yang diimpor), bukan kunci API platform. Akun Free memerlukan langganan berbayar untuk sesi Skydive. Alat MCP perangkat langsung (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) tidak menggunakan Skydive dan bekerja tanpa paket.
</details>

<details>
<summary><strong>Bagaimana cara masuk di server jarak jauh atau di dalam Codex CLI?</strong></summary>

Di dalam Codex (atau mesin apa pun dengan `~/.codex/auth.json`), jalankan `skyphone login --import-codex` — atau `skyphone up`, yang otomatis mengimpor kredensial Codex saat stdin non-interaktif. Di host SSH/headless, jalankan `skyphone login --manual`, buka URL yang dicetak di browser mana pun, dan tempel kembali alamat `http://localhost:1455/auth/callback?code=...&state=...` yang dialihkan ke terminal (halaman browser gagal dimuat adalah hal yang wajar).
</details>

<details>
<summary><strong>Mengapa layar menjadi hitam di halaman pembayaran atau kata sandi?</strong></summary>

Aplikasi tersebut menandai jendelanya dengan `FLAG_SECURE` Android, yang melarang tangkapan layar di tingkat OS — `scrcpy` menerima bingkai hitam. Selesaikan langkah aman secara manual di ponsel; `skyphone` menjaga sesi WebRTC tetap terbuka dan melanjutkan segera setelah bingkai normal kembali.
</details>

<details>
<summary><strong>Apakah skyphone meminta konfirmasi sebelum mengirim pesan atau melakukan pembelian?</strong></summary>

Tidak. `skyphone` sengaja dirancang non-blokir: layar apa pun yang dapat dicerminkan ADB dapat dioperasikan oleh model. Gunakan instruksi yang terbatas jelas, uji terlebih dahulu di perangkat cadangan atau emulator, dan hentikan sesi segera dengan `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop`, atau MCP `stop_session`.
</details>

---

<a id="contributing"></a>

## Berkontribusi

Kontribusi sangat diterima — terutama laporan kompatibilitas perangkat nyata, kasus tepi gestur/resolusi, dan peningkatan alat MCP. Jalankan pemeriksaan yang sama dengan [CI](../../.github/workflows/ci.yml) sebelum membuka pull request:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Aset merek tersedia di [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (ikon aplikasi kaca buram) dan [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (templat monokrom bilah menu / favicon).

## 🧩 Proyek Lainnya oleh [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — MCP &amp; CLI pertahanan biru Counter-REA sumber terbuka yang melindungi rilis perangkat lunak Anda dari agen rekayasa balik AI.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Ruang kerja desktop & seluler native yang menyatukan bot AI dengan ruang kolaborasi multi-agen dan MCP lokal berbasis persetujuan.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Harness agen pemrograman dengan kernel penilaian mungil.

<a id="license"></a>

## Lisensi

ChatGPT dan Skydive adalah merek dagang OpenAI.

Dilisensikan ganda di bawah [Lisensi MIT](../../LICENSE) atau [Lisensi Apache, Versi 2.0](../../LICENSE), sesuai pilihan Anda. Hak cipta para kontributor skyphone.

## Riwayat bintang

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

Komunitas pendukung: [LINUX DO](https://linux.do)

</div>
