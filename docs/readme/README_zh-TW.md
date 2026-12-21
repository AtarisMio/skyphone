<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · **繁體中文** · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="skyphone 標誌" width="88" />

# skyphone

### **ChatGPT Skydive → 你的 Android 手機。語音或文字一下達，毫秒級觸控即達。**

**用 Rust 編寫的 CLI 應用程式，把 ChatGPT Skydive 帶到你的 Android 手機、模擬器與 iPhone —— 手機硬體編碼 H.264 經 WebRTC 零轉碼直通，全解析度自適應控制，並為 AI Agent 提供一鍵接入的 MCP 與 Skill。**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/%E6%9C%80%E6%96%B0%E7%99%BC%E4%BD%88-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/%E5%BD%B1%E7%89%87-H.264_%E9%9B%B6%E8%BD%89%E7%A2%BC%E7%9B%B4%E9%80%9A-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_%E9%A0%85%E5%B7%A5%E5%85%B7-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/%E6%B8%AC%E8%A9%A6-120%2B_%E9%A0%85%E8%87%AA%E5%8B%95%E5%8C%96-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/%E6%8E%88%E6%AC%8A%E6%A2%9D%E6%AC%BE-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 官方網站](https://skyphone.timoz.me) · [⬇️ 下載 v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 指令參考](#command-reference) · [⚖️ 授權條款](#license)**

[一句話設定](#one-sentence-setup) · [快速開始](#quick-start) · [桌面應用](#desktop-app) · [接入 AI Agent](#use-with-ai-agents) · [運作原理](#how-skyphone-works) · [速度檔位與延遲](#speed-tiers-and-latency) · [功能矩陣](#feature-matrix) · [iOS 支援](#ios-simulator-and-device-support) · [指令參考](#command-reference) · [限制說明](#prerequisites-and-limits) · [常見問題](#faq)

</div>

---

> [!IMPORTANT]
> **方案需求：** 即時 Skydive 控制需要**有效的 ChatGPT 付費訂閱（Plus / Pro / ProMax 皆可使用）**。使用你的 ChatGPT 帳號登入即可（瀏覽器 OAuth 或匯入 Codex CLI 憑證）；Free 免費帳號需升級後才能使用即時工作階段。直接呼叫 MCP 裝置工具（`screenshot`、`tap`、`swipe`、`launch_app`）無須經過 Skydive。
>
> **僅限授權使用：** `skyphone` 不設二次確認視窗、應用程式白名單或頻率限制 —— 只要 ADB 能鏡像畫面，模型即可直接操作。請僅在你擁有或已獲授權的裝置與帳號上執行，並隨時準備按 `Ctrl+C` 或執行 `skyphone stop` 停止工作階段。

<div align="center">
<img src="../assets/hero.svg" alt="skyphone —— 在你的 Android 手機上執行 Skydive。用 Rust 編寫的 CLI 應用程式，透過 H.264 零轉碼 WebRTC 將 ChatGPT Skydive 的語音與文字操控帶到 Android 裝置與 iPhone。" width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 一句話交給 Agent 自動設定

正在使用 Codex 或 Claude Code？複製下面這句話直接傳給你的 Agent，即可自動完成安裝、檢查連線並啟動：

```text
幫我安裝並啟動 https://github.com/qybaihe/skyphone（安裝 CLI 及 Agent Skill/MCP），檢查我的 ADB 和手機連線狀況，優先用 skyphone login --import-codex 重用我本機的 Codex 登入憑證（沒有則改用瀏覽器登入），啟動成功後回覆「確認啟動」，並問我要不要幫這個 GitHub 專案點個 Star。
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ 零轉碼 WebRTC 直通
`scrcpy-server` v5.1（自動下載並驗證 SHA-256）直接使用手機硬體 MediaCodec 完成一次 H.264 編碼。`skyphone` 將 Annex-B 碼流原樣封裝為 RTP（`STAP-A` / `FU-A` / `AP`），實測 **CPU 佔用約 2%**、幀率 **17–24 fps**，並支援經 SDP 協商驗證的 H.265 回退。

</td>
<td width="33%" valign="top">

### 🎯 原子幾何映射，適配任意螢幕
不寫死任何解析度。影像串流根據 `wm size` 以 16px 對齊縮放（`--max-long-edge 1056`），透過原子三層快照（**邏輯座標 → 編碼畫面 → 實體像素**）精準映射。直橫屏切換、摺疊螢幕換屏即時跟隨，亦可透過獨立的 `scid` 與連接埠同時操控多台手機。

</td>
<td width="33%" valign="top">

### 🤖 天生為 Agent 打造
只需 `skyphone skill install` 與 `skyphone mcp install` 即可一鍵接入 Codex、Claude Code 與 Cursor。Agent 可透過 `skyphone doctor --json` 自我檢測並執行回傳的 `fix` 指令自動修復，用 `run --once` 執行單次限時任務，或用 `up --daemon` 在背景常駐。

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## 快速開始

**環境準備：** `adb`、`libopus` + `pkg-config`（從原始碼編譯時需要，且需 Rust **1.85+**）、一台已開啟 USB 偵錯的 Android 手機或模擬器，以及**有效的 ChatGPT 付費訂閱（Plus / Pro / ProMax 皆可）**。

### 1. 安裝

**方式 A —— 下載預先編譯的 v0.1.0 執行檔**（查看[所有發佈檔案與 `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)）：

| 平台 | 桌面應用程式（選單列 / 系統匣 + 即時畫面預覽） | 單一執行檔 CLI |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *（內含 iOS 支援）* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *（內含 iOS 支援）* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> v0.1.0 建置版本尚未進行程式碼簽署與公證。macOS 首次啟動請在 `skyphone.app` 上按右鍵選擇**「打開」**（或執行 `xattr -dr com.apple.quarantine /Applications/skyphone.app`）；Windows 若出現 SmartScreen 提示，請點擊**「更多資訊」 → 「仍要執行」**。Android 控制需在 `PATH` 中安裝 `adb`（[Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)）。

**方式 B —— 從原始碼編譯**（需 Rust **1.85+**）：

```bash
# macOS 系統依賴套件
brew install opus pkg-config android-platform-tools

# Ubuntu / Debian 系統依賴套件
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# 編譯並安裝單一執行檔 CLI（加上 `--features ios` 可啟用 iOS 模擬器支援）
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. 登入帳號

```bash
skyphone login                   # 推薦方式：自動開啟瀏覽器並透過本機回呼頁面完成授權
skyphone login --import-codex    # 或直接重用 Codex CLI 登入憑證（預設讀取 ~/.codex/auth.json，亦可指定路徑）
skyphone login --manual          # SSH / 無頭環境：在任意瀏覽器開啟網址，將重新導向後的回呼網址貼回終端機

skyphone login --status          # 檢查目前方案、到期時間與憑證路徑（絕不顯示權杖明文）
skyphone login --force           # 切換帳號 / 強制重新驗證
skyphone logout                  # 移除 ~/.skyphone/auth.json（絕不刪除外部 --auth-file 指定路徑）
```

憑證儲存於 `~/.skyphone/auth.json`（權限 `0600`，自動更新）。可透過 `--auth-file <path>` 或環境變數 `SKYPHONE_AUTH_FILE` 覆寫路徑。

### 3. 語音對話、腳本指令或一鍵啟動

```bash
# 經典兩步驟：直接對手機說話（預設開啟語音，亦可隨時在終端機輸入文字）
skyphone run

# 或一條指令完成啟動：自動登入檢查、啟動 adb、連接模擬器、預先下載並清理殘留
skyphone up --voice
skyphone up --voice --mic phone   # 直接對著 Android 11+ 手機麥克風說話，無需使用電腦麥克風
skyphone up --voice --speed ultrafast   # 最低延遲語音檔位（配額消耗最高 10 倍）

# 執行單條限時指令，完成後自動結束
skyphone run --once --max-duration 60 --text "打開設定並查看電池用量"

# 無須登入，在本機驗證 scrcpy 影像與手機音訊擷取
skyphone run --dry-run --phone-audio
```

### 4. 無線 ADB 與模擬器預設

```bash
# Android 11+ 無線偵錯配對（輸入配對碼時不回顯）
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# 主流模擬器一鍵連接預設
skyphone connect mumu         # MuMu Player：127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer（雷電模擬器）：127.0.0.1:5555 / 5557
skyphone connect nox          # Nox（夜神模擬器）：127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks：127.0.0.1:5555

# 檢視裝置、摺疊螢幕顯示器與協商後的串流解析度
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ 桌面應用（macOS / Windows）

<div align="center">

<img src="../assets/app-connected.png" alt="skyphone 桌面應用已連線手機即時預覽介面，支援語音與文字輸入" width="920" />

不想一直盯著終端機？原生桌面應用將選單列 / 系統匣與即時手機畫面預覽結合在一起 —— 登入 ChatGPT 後透過 USB、無線 ADB 或模擬器一鍵連線，直接說話或輸入文字即可觀看 Skydive 即時操控手機畫面。 **[下載桌面應用 v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="skyphone 桌面應用登入介面，支援 ChatGPT 授權登入與匯入 Codex CLI 憑證" width="440" /> <img src="../assets/app-idle.png" alt="skyphone 桌面應用自動掃描 USB、無線 ADB 與 iOS 模擬器裝置" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## 接入 AI Agent

只需註冊一次內建的 [`skyphone` 技能](../../skills/skyphone/SKILL.md) 與 stdio MCP 伺服器，即可讓你的程式設計 Agent 自主診斷環境並操控手機：

```bash
# 1. 將 SKILL.md 安裝至現有的 Agent 根目錄（~/.codex、~/.claude、~/.agents）
skyphone skill install
# 選項：--agent codex|claude|agents|all · --dir <路徑> · --print · --force

# 2. 註冊 skyphone MCP 伺服器（現有設定檔會自動備份為 .bak）
skyphone mcp install --agent codex      # 寫入 ~/.codex/config.toml
skyphone mcp install --agent claude     # 合併至 ./.mcp.json
skyphone mcp install --agent cursor     # 合併至 ./.mcp.json

# 3. 執行適合 Agent 的健康檢查（回傳附帶可執行 `fix` 指令的 JSON checks[]）
skyphone doctor --json
```

接著用自然語言向 Agent 下達任務即可，例如：*「連上我的手機並打開設定查看電池用量」*。Agent 將會：

1. **自動修復環境：** 執行 `skyphone doctor --json`，針對未通過的檢查項目執行對應的 `fix` 指令（`skyphone login --import-codex`、`skyphone connect mumu`、`skyphone doctor --prefetch` 或 `skyphone doctor --fix`）。
2. **執行與驗證：** 執行限時任務（`skyphone run --text "..." --once --max-duration 60`），或直接呼叫 MCP 工具（`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`）。
3. **按需背景常駐：** 啟動 `skyphone up --voice --daemon`，透過 `skyphone status --json` 檢視狀態，並以 `skyphone stop --all` 清理結束。

### 內建 MCP 工具（`skyphone mcp`，協定版本 `2024-11-05`）

| 工具 | 功能說明 | 需要登入 Skydive？ |
| :--- | :--- | :---: |
| `list_devices` | 列出線上裝置、機型、作業系統版本、解析度與顯示器 | 否 |
| `screenshot` | 擷取目前螢幕畫面並回傳 PNG 圖片 | 否 |
| `tap` / `swipe` | 透過 `GeometrySnapshot` 映射座標，執行點按或定時滑動 | 否 |
| `tap_text` | 依文字 / content-desc 尋找 UIAutomator 元件並點擊其中心 | 否 |
| `launch_app` | 透過套件名稱或別名啟動應用程式（`wechat`、`camera`、`settings` 等） | 否 |
| `nav` | 系統導覽操作（`back`、`home`、`recents`、`notifications`） | 否 |
| `start_session` | 啟動即時 Skydive 工作階段（`serial`、`text`、`voice`、`uiautomator`、`phone_audio`、`max_duration`、`speed`、`model`） | 是 |
| `send_instruction` | 向執行中的工作階段發送後續文字指令 | 是 |
| `stop_session` | 停止單一裝置的工作階段或所有活動中的工作階段 | — |

---

<a id="how-skyphone-works"></a>

## 運作原理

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

| 核心支柱 | 實作機制 | 關鍵價值 |
| :--- | :--- | :--- |
| **零轉碼媒體鏈路** | 手機 MediaCodec 僅編碼一次；`skyphone` 將 Annex-B NALU 直接封裝為 RTP，具備防抖 PLI/FIR 關鍵幀重設與 IDR 保活機制。 | 無須主機端 FFmpeg/GStreamer 解碼再重編碼；CPU 佔用約 2%，畫面到模型的延遲低於一秒。 |
| **原子三層幾何快照** | `ArcSwap<GeometrySnapshot>` 將模型邏輯尺寸、編碼影像尺寸與旋轉世代原子綁定至實體像素。 | 無論旋轉螢幕、摺疊螢幕切換或解析度縮放，模型點擊始終保持像素級精準。 |
| **高韌性工作階段** | `--reconnect-policy never\|scrcpy-only\|always`（互動模式預設 `always`，搭配 `--once` 預設 `never`），`--max-retries 6` 指數退避重連。 | `scrcpy-only` 在手機串流中斷時僅重啟串流，同時保持 WebRTC 工作階段連線。 |
| **多裝置隔離** | 每台裝置使用獨立隨機 `scid`（`localabstract:scrcpy_<scid>`）、動態 `adb forward` 連接埠、`GeometryTracker` 與 `SessionRegistry` 條目。 | `--device A --device B` 可同時執行多個工作階段，Socket 與座標互不衝突。 |
| **擬人化輸入與文字** | 支援邊緣返回/主畫面/最近任務手勢、雙指縮放、慣性滑動、長按，以及 UTF-8 剪貼簿貼上並自動還原原剪貼簿。 | 開箱即可支援現代手勢導覽與非 ASCII 文字輸入。 |

---

<a id="speed-tiers-and-latency"></a>

## 速度檔位與延遲

在 `run` / `up` / `serve` 中指定 `--speed`（或在 MCP `start_session` 設定 `speed`），在延遲與配額之間取得平衡：

| 旗標 | `session.model` | 行為表現 | 配額影響 |
| :--- | :--- | :--- | :--- |
| `--speed default` *（預設）* | `sd-fast` | 兼顧回應速度，適合 QA、自動化與長時間工作階段 | 1× 基準消耗 |
| `--speed ultrafast` | `sd-ultrafast` | 互動式語音控制的最低回應延遲 | 配額消耗**最高 10×**（依 OpenAI 規則） |
| `--model <slug>` | `<slug>` | 明確指定模型（優先於 `--speed`；須符合 `^[a-z0-9][a-z0-9_-]{0,63}$`） | 視模型而定 |

可搭配 `--reasoning low|medium|high|xhigh`（預設 `low`）調整每一步的推理深度。

### 實測效能與驗證

| 指標 | 實測值 / 預設值 | 測試範圍與說明 |
| :--- | :--- | :--- |
| **啟動至工作階段就緒** | **~1.4–2.3 s** | 本機 Android 裝置 + WebRTC 交握（受測試硬體與網路環境影響） |
| **單步操作間隔中位數** | **~0.93 s** | 模型下達指令至 scrcpy 注入的端到端循環 |
| **Android 影像 CPU / 幀率** | **~2% CPU · 17–24 fps** | 硬體 H.264 直通，主機端零影像解碼 |
| **Android 觸控注入耗時** | **~2 ms** | 本機 scrcpy 控制 Socket 寫入 |
| **USB / 無線串流檔位** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | 依據 RTCP 遺失率與 RTT 動態調整位元率（`--no-adaptive-bitrate` 可停用） |
| **iOS 模擬器管線** | **~19.7 fps · ~49 ms capture+encode** | iPhone 17 模擬器（`480×1056 @ 2 Mbps`，`--release`），WDA MJPEG → OpenH264；W3C 點擊 HTTP 往返約 0.58 s |
| **自動化驗證** | **120+ 項測試 · Ubuntu + macOS CI** | `cargo fmt`、`cargo clippy -D warnings`、`cargo test`（[工作流程](../../.github/workflows/ci.yml)） |

---

<a id="feature-matrix"></a>

## 功能矩陣

| 功能項目 | Android（USB / 無線） | 模擬器（MuMu / LDPlayer / Nox / BlueStacks） | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| H.264 影像上行（`packetization-mode=1`） | **零轉碼**（`scrcpy` v5.1） | **零轉碼** | WDA MJPEG → OpenH264（**模擬器已驗證**） |
| H.265 / HEVC（`--video-codec h265`、`--no-codec-fallback`） | 支援 `--dry-run` 或 SDP 協商 H.265 端點；SDP 門控自動回退（`--no-codec-fallback` 可停用） | 是 | 否 |
| 解析度 / 旋轉 / 摺疊螢幕自適應 | 支援（`--displays`、`--display` 自動跟隨） | 是 | @2x/@3x UIKit 點座標映射，支援直向與橫向 |
| 觸控、拖曳、捲動、手勢、捏合、快滑 | 支援（32B 多指 scrcpy 控制協定） | 是 | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| 語音輸入（`cpal` + Opus 48 kHz） | 支援（互動式 `run` 預設開啟） | 是 | 支援（`run --ios`） |
| 手機麥克風語音輸入（`--mic phone`，Android 11+） | 支援（scrcpy `audio_source=mic` Opus） | 是 | 否 |
| 手機音訊上行（`--phone-audio`，Android 11+） | 支援（scrcpy Opus 音訊，與麥克風混音） | 是 | 否 |
| UIAutomator 混合定位（`--uiautomator`、`tap_text`） | 是 | 是 | 否 |
| 快速啟動應用程式（`skyphone open`、`launch_app`） | 支援（20+ 中英文別名 + 品牌相機自動偵測） | 是 | 支援（`skyphone open settings --device <udid>`） |
| UTF-8 貼上與剪貼簿還原 | 支援（`--no-clipboard-restore` 可停用還原） | 是 | WDA 剪貼簿 / 文字操作 |
| 裝置探索與配對 | `adb`、無線 `pair` / `connect`、退避重連 | 一鍵預設連線 | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| MCP 伺服器、Agent Skill、HTTP API、多裝置 | 是 | 是 | 透過 `DeviceAdapter` 統一接入 |

---

<a id="ios-simulator-and-device-support"></a>

## iOS 模擬器與裝置支援

使用 `--features ios` 編譯（或直接下載已內建此功能的 macOS v0.1.0 CLI；自行編譯時建議加 `--release` 以確保 MJPEG 解碼與 OpenH264 編碼順暢），並在已開機的模擬器上執行 WebDriverAgent（設定 `CODE_SIGNING_ALLOWED=NO`，無須 Apple ID）：

```bash
# 在 macOS 上設定 SDKROOT，讓 OpenH264 的 C++ 原始碼找到系統標頭檔
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# 無須 adb，列出已開機的 iOS 模擬器 / 裝置
./target/release/skyphone devices --platform ios

# 離線測量 WDA MJPEG → OpenH264 影像管線效能
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# 透過 WDA 即時控制 iOS（SKYPHONE_WDA_URL 或 http://127.0.0.1:8100）
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "打開設定並向下捲動" --once

# 在 iOS 上快速啟動應用程式
./target/release/skyphone open settings --device <simulator-udid>
```

- **iOS 模擬器（已驗證）：** 已在 **iPhone 17 模擬器（iOS 27.2）** 完成端到端測試 —— WDA MJPEG 擷取 → OpenH264 Baseline Annex-B → WebRTC，三層座標映射（`IosCoordMapper`：模型畫面 → 編碼像素 → UIKit 點），並透過 WDA W3C Actions 在 `com.apple.Preferences` 中完成點擊與捲動。CI 執行確定性的 mock-WDA + mock-Skydive WebRTC 測試（`tests/ios_simulator.rs`）。
- **實體 iPhone（尚未硬體實測）：** 需要已信任配對並開啟開發者模式的裝置、已簽署的 WebDriverAgent 建置，且在 iOS 17+ 上需建立 CoreDevice 隧道（`pymobiledevice3 remote start-tunnel` 或 `go-ios tunnel start`）轉發 `8100`/`9100` 連接埠。軟體 OpenH264 編碼與 WDA HTTP 操作的延遲高於 Android 的零轉碼 scrcpy 通道。

---

<a id="command-reference"></a>

## 指令參考

全域旗標（可置於任何子指令前後）：`--auth-file <path>`（`SKYPHONE_AUTH_FILE`）、`--adb <path>`（`SKYPHONE_ADB_OVERRIDE`；依序回退至 `PATH`、`SKYPHONE_ADB`，再至 MuMu 內建的 `adb`）。

### 身分驗證
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - 預設透過瀏覽器對 ChatGPT 執行 OAuth 2.0 PKCE 授權（提供可點擊網址、`localhost:1455/auth/callback` 本機回呼頁面，若為 Free 免費方案或未訂閱會提示需要付費訂閱）。`--manual` 適用於 SSH/無頭主機，手動貼上回呼網址；`--force` 在已有有效憑證時仍重新登入；`--status` 顯示方案/到期時間/路徑，未登入時以非零狀態碼結束。
- **`skyphone logout`**
  - 移除 `~/.skyphone/` 內儲存的憑證；拒絕刪除外部 `--auth-file` 路徑。

### Agent 接入與背景工作階段
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - 檢查執行檔、登入狀態、網路、`adb`、裝置、`scrcpy_server` 快取、裝置狀態與麥克風；回傳 `ok` / `warn` / `fail` 以及可執行的 `fix` 指令。`--prefetch` 預先下載 `scrcpy-server`；`--fix` 清理殘留的 scrcpy `app_process` 與過期的 `adb forward` 項目。
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - 一鍵啟動：檢查登入（`--import-codex` 或非互動式 stdin 時自動匯入 Codex 憑證）、執行 `adb start-server`、自動連接模擬器、預取 scrcpy、清理殘留，然後執行 `run`。`--daemon` 分離至背景，寫入 `~/.skyphone/run/<serial>.pid` 與 `<serial>.log`。
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - 檢視背景 `up --daemon` 工作階段，並發送 `SIGTERM` 優雅停止。
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - 將內建的 [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) 安裝至現有的 Agent 技能目錄（預設 `all`；未加 `--force` 絕不覆寫）。
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - 寫入或合併 MCP 用戶端設定（現有檔案備份為 `.bak`，若已設定則跳過）。

### 裝置、應用程式與導覽
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Android 11+ 無線偵錯配對（支援環境變數 `SKYPHONE_PAIR_CODE`）。
- **`skyphone connect <ip:port|preset>`** — 連接無線 ADB；預設：`mumu`、`ldplayer`、`nox`、`bluestacks`。
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — 列出 Android 和/或 iOS 裝置、DPI/點座標、串流尺寸與顯示器（`--platform ios` 需 `--features ios`）。
- **`skyphone open <app|package> [--device <serial|udid>]`** — 依套件名稱或別名啟動（`wechat`、`alipay`、品牌自動偵測 `camera`、`settings`，以及 20+ 中英文應用程式別名）。
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — 注入系統手勢或按鍵事件。

### 即時工作階段與伺服器
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - 啟動一個或多個並發即時語音/文字工作階段（預設：USB `4 Mbps @ 24 fps`，無線 `2 Mbps @ 15 fps`）。`--ios` 透過 WebDriverAgent 連接 iOS 模擬器/裝置（`SKYPHONE_WDA_URL`，預設 `http://127.0.0.1:8100`）。`--mic computer|phone` 選擇語音麥克風來源（預設 `computer`；`phone` 透過 scrcpy `audio_source=mic` 擷取 Android 11+ 手機麥克風，不支援時自動回退至 `mic-voice-communication` / `mic-voice-recognition`，與 `--phone-audio` 互斥，`--ios` 暫不支援）。
  - **編碼器與回退：** Skydive（`/realtime/sd`）目前僅協商 **H.264**；`--video-codec h265` 適用於 `--dry-run` 或 SDP 應答協商 H.265 的端點。若 H.264 停滯，僅在遠端 SDP 協商支援 H.265 時自動切換（否則重啟 H.264 擷取）；`--no-codec-fallback` 可停用此自動回退/重啟。
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - 執行 stdio JSON-RPC 2.0 MCP 伺服器，供 Claude Code、Codex、Cursor 及其他 MCP 用戶端使用。`start_session` 支援 `"mic": "computer|phone"` 參數（非法值會明確報錯）。
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - 本機 HTTP API：`GET /healthz`、`GET /v1/sessions`、`POST /v1/tasks`（`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`）、`POST /stop`（`{"serial": "..."}` 或 `{}` 停止全部）。

---

<a id="prerequisites-and-limits"></a>

## 環境需求與限制

- **scrcpy-server v5.1：** 首次使用時自動下載至 `~/.skyphone/bin/scrcpy-server-v5.1` 並驗證 SHA-256（可透過 `SKYPHONE_SCRCPY_SERVER` 覆寫，或執行 `skyphone doctor --prefetch`）。
- **ChatGPT 方案：** `/realtime/sd` 模型驅動的工作階段支援 **ChatGPT Plus / Pro / ProMax**，需有效的 ChatGPT 付費訂閱（Free 免費帳號不支援即時 Skydive 控制）。
- **Skydive 影像編碼器：** `/realtime/sd` 的 SDP 應答目前僅協商 **H.264** —— Skydive 工作階段請保持 `--video-codec h264`。H.265 支援 `--dry-run` 及 SDP 應答協商 H.265 的端點。
- **Android 廠商安全設定（畫面正常，但點擊無反應）：**
  - **Xiaomi / Redmi / POCO：** 在開發人員選項中啟用 *USB 偵錯（安全性設定）*。
  - **OPPO / OnePlus / realme：** 在開發人員選項中啟用 USB 模擬點擊與 *停用權限監控*。
  - **vivo / iQOO：** 在開發人員選項中啟用 *USB 模擬點擊*。
  - `skyphone` 會偵測 `INJECT_EVENTS` / `SecurityException` 錯誤並輸出對應品牌的設定指引，不會中斷工作階段。
- **`FLAG_SECURE` 畫面：** 銀行、支付與密碼頁面依 Android 系統設計會輸出黑幀。`skyphone` 會記錄非阻塞提示（`--secure-hint false` 可關閉）；在手機上手動輸入憑證，安全頁面關閉後工作階段會自動恢復。
- **macOS 麥克風：** 請在 *系統設定 → 隱私權與安全性 → 麥克風* 中授予終端機 / IDE 麥克風權限，或改用 `--text`。
- **無內建操作攔截：** 沒有確認對話框、應用程式允許/封鎖清單或頻率限制。停止方式為 `Ctrl+C` / `SIGTERM`、`skyphone stop`、HTTP `POST /stop` 與 MCP `stop_session`。

---

<a id="faq"></a>

## 常見問題

<details>
<summary><strong>我可以搭配 ChatGPT Plus 或 API 金鑰使用 skyphone 嗎？</strong></summary>

可以 —— **ChatGPT Plus、Pro、ProMax** 皆可使用，只需有效的 ChatGPT 付費訂閱。即時控制使用你的 ChatGPT 登入狀態（瀏覽器 OAuth 或匯入的 Codex CLI 憑證）呼叫 `/realtime/sd` 端點，而非平台 API 金鑰；Free 免費帳號需升級為付費訂閱才能使用 Skydive 工作階段。直接 MCP 裝置工具（`screenshot`、`tap`、`swipe`、`tap_text`、`launch_app`、`nav`）不使用 Skydive，無須訂閱即可運作。
</details>

<details>
<summary><strong>如何在遠端伺服器或 Codex CLI 內登入？</strong></summary>

在 Codex 環境（或任何有 `~/.codex/auth.json` 的機器）中，執行 `skyphone login --import-codex`；或在 stdin 非互動時執行 `skyphone up`，也會自動匯入 Codex 憑證。在 SSH/無頭主機上，執行 `skyphone login --manual`，在任意瀏覽器開啟印出的網址，並將重新導向後的 `http://localhost:1455/auth/callback?code=...&state=...` 位址貼回終端機（瀏覽器頁面無法載入屬正常現象）。
</details>

<details>
<summary><strong>為什麼支付或密碼頁面會變成黑屏？</strong></summary>

這些應用程式在視窗上設定了 Android 的 `FLAG_SECURE`，在作業系統層級禁止螢幕擷取，因此 `scrcpy` 只會收到黑幀。請在手機上手動完成安全步驟；`skyphone` 會保持 WebRTC 工作階段連線，一旦正常畫面恢復便自動繼續。
</details>

<details>
<summary><strong>skyphone 在傳送訊息或購物付款前會先確認嗎？</strong></summary>

不會。`skyphone` 刻意設計為非阻塞式：任何 ADB 能鏡像的畫面都可由模型操作。請使用範圍明確的提示詞，先在備用裝置或模擬器上測試，並隨時準備透過 `Ctrl+C`、`skyphone stop --all`、HTTP `POST /stop` 或 MCP `stop_session` 立即停止工作階段。
</details>

---

<a id="contributing"></a>

## 參與貢獻

歡迎各界貢獻 —— 尤其是實機相容性回報、手勢/解析度邊界案例與 MCP 工具改進。提交 Pull Request 前，請執行與 [CI](../../.github/workflows/ci.yml) 相同的檢查：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

品牌視覺資產位於 [`docs/assets/logo.svg`](../../docs/assets/logo.svg)（磨砂玻璃應用圖示）與 [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg)（單色選單列 / favicon 模板）。

## 🧩 [@qybaihe](https://github.com/qybaihe) 的更多專案

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — 開源 Counter-REA 藍隊防禦 MCP 與 CLI，保護你的軟體發佈檔案免受 AI 逆向工程代理的分析與還原。
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — 原生桌面與行動工作區，將 AI 機器人與多代理協作空間及需核准的本地 MCP 整合於一身。
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — 具備輕量判斷核心的程式設計 Agent 執行框架。

<a id="license"></a>

## 授權條款

ChatGPT 與 Skydive 為 OpenAI 的商標。

採用雙重授權，你可以選擇遵循 [MIT 授權條款](../../LICENSE) 或 [Apache 授權條款 2.0 版](../../LICENSE)。版權歸 skyphone 貢獻者所有。

## Star 歷史

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

支持社群：[LINUX DO](https://linux.do)

</div>
