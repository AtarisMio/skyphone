<div align="center">

[English](../../README.md) · **简体中文** · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="skyphone 标志" width="88" />

# skyphone

### **ChatGPT Skydive → 你的安卓手机。语音或文字一句话，毫秒级触控直达。**

**用 Rust 编写的 CLI 应用，把 ChatGPT Skydive 带到你的安卓真机、模拟器与 iPhone —— 手机硬件编码 H.264 经 WebRTC 零转码直通，全分辨率自适应，并为 AI Agent 提供一键接入的 MCP 与 Skill。**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/%E6%9C%80%E6%96%B0%E5%8F%91%E5%B8%83-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/%E8%A7%86%E9%A2%91-H.264_%E9%9B%B6%E8%BD%AC%E7%A0%81%E7%9B%B4%E9%80%9A-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_%E9%A1%B9%E5%B7%A5%E5%85%B7-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/%E6%B5%8B%E8%AF%95-120%2B_%E9%A1%B9%E8%87%AA%E5%8A%A8%E5%8C%96-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/%E8%AE%B8%E5%8F%AF%E8%AF%81-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 官方网站](https://skyphone.timoz.me) · [⬇️ 下载 v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 命令参考](#command-reference) · [⚖️ 许可证](#license)**

[一句话配置](#one-sentence-setup) · [快速上手](#quick-start) · [桌面应用](#desktop-app) · [接入 AI Agent](#use-with-ai-agents) · [工作原理](#how-skyphone-works) · [速度档位与延迟](#speed-tiers-and-latency) · [功能矩阵](#feature-matrix) · [iOS 支持](#ios-simulator-and-device-support) · [命令参考](#command-reference) · [限制说明](#prerequisites-and-limits) · [常见问题](#faq)

</div>

---

> [!IMPORTANT]
> **套餐要求：** 实时 Skydive 控制需要**有效的 ChatGPT 付费订阅（Plus / Pro / ProMax 均可使用）**。使用你的 ChatGPT 账号登录即可（浏览器 OAuth 或导入 Codex CLI 凭据）；Free 免费账号需升级后才能使用实时会话。直接调用 MCP 设备工具（`screenshot`、`tap`、`swipe`、`launch_app`）无需经过 Skydive。
>
> **仅限授权使用：** `skyphone` 不设二次确认弹窗、应用白名单或频率限制 —— 只要 ADB 能投屏，模型就能直接操作。请仅在你本人拥有或已获授权的设备与账号上运行，并随时准备按 `Ctrl+C` 或执行 `skyphone stop` 停止会话。

<div align="center">
<img src="../assets/hero.svg" alt="skyphone —— 在安卓手机上运行 Skydive。用 Rust 编写的 CLI 应用，通过 H.264 零转码 WebRTC 将 ChatGPT Skydive 的语音与文字操控带到安卓设备与 iPhone。" width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 一句话交给 Agent 自动配置

正在用 Codex 或 Claude Code？复制下面这句话直接发给你的 Agent，即可自动完成安装、检查连接并启动：

```text
帮我安装并启动 https://github.com/qybaihe/skyphone（安装 CLI 及 Agent Skill/MCP），检查我的 ADB 和手机连接情况，优先用 skyphone login --import-codex 复用我本机的 Codex 登录态（没有则走浏览器登录），启动成功后回复“确认启动”，并问我要不要给这个 GitHub 项目点个 Star。
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ 零转码 WebRTC 直通
`scrcpy-server` v5.1（自动下载并校验 SHA-256）直接调用手机硬件 MediaCodec 完成一次 H.264 编码。`skyphone` 将 Annex-B 码流原样打包为 RTP（`STAP-A` / `FU-A` / `AP`），实测 **CPU 占用约 2%**、帧率 **17–24 fps**，并支持经 SDP 协商校验的 H.265 回退。

</td>
<td width="33%" valign="top">

### 🎯 原子几何映射，适配任意屏幕
不写死任何分辨率。视频流基于 `wm size` 按 16px 对齐缩放（`--max-long-edge 1056`），通过原子三层快照（**逻辑坐标 → 编码画面 → 物理像素**）精准映射。横竖屏切换、折叠屏换屏即切即跟，还可通过独立的 `scid` 与端口同时操控多台手机。

</td>
<td width="33%" valign="top">

### 🤖 天生为 Agent 打造
一条命令 `skyphone skill install` 与 `skyphone mcp install` 即可接入 Codex、Claude Code 和 Cursor。Agent 可通过 `skyphone doctor --json` 自检并按返回的 `fix` 命令自动修复，用 `run --once` 执行单次限时任务，或用 `up --daemon` 后台常驻。

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## 快速上手

**环境准备：** `adb`、`libopus` + `pkg-config`（从源码编译时需要，且需 Rust **1.85+**）、一台已开启 USB 调试的安卓真机或模拟器，以及**有效的 ChatGPT 付费订阅（Plus / Pro / ProMax 均可）**。

### 1. 安装

**方式 A —— 下载预编译 v0.1.0 安装包**（查看[全部发布产物与 `SHA256SUMS.txt` 校验文件](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)）：

| 平台 | 桌面应用（菜单栏 / 系统托盘 + 实时画面预览） | 单文件 CLI |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *（含 iOS 模拟器支持）* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *（含 iOS 模拟器支持）* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> v0.1.0 构建产物暂未进行代码签名与公证。macOS 首次启动请右键点击 `skyphone.app` 选择**“打开”**（或执行 `xattr -dr com.apple.quarantine /Applications/skyphone.app`）；Windows 若弹出 SmartScreen 提示，请点击**“更多信息” → “仍要运行”**。安卓控制需在 `PATH` 中安装 `adb`（[Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)）。

**方式 B —— 从源码编译**（需 Rust **1.85+**）：

```bash
# macOS 系统依赖
brew install opus pkg-config android-platform-tools

# Ubuntu / Debian 系统依赖
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# 编译并安装单文件 CLI（加上 `--features ios` 可启用 iOS 模拟器支持）
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. 登录账号

```bash
skyphone login                   # 推荐方式：自动打开浏览器并通过本地回调页完成授权
skyphone login --import-codex    # 或直接复用 Codex CLI 登录凭据（默认读取 ~/.codex/auth.json，也可指定路径）
skyphone login --manual          # SSH / 无头环境：在任意浏览器打开链接，将跳转后的回调地址粘贴回终端

skyphone login --status          # 查看当前套餐、过期时间与凭据路径（绝不打印令牌明文）
skyphone login --force           # 切换账号 / 强制重新授权
skyphone logout                  # 删除 ~/.skyphone/auth.json（不会删除通过 --auth-file 指定的外部路径）
```

凭据保存在 `~/.skyphone/auth.json`（权限 `0600`，自动刷新）。可通过 `--auth-file <path>` 或环境变量 `SKYPHONE_AUTH_FILE` 自定义路径。

### 3. 语音对话、脚本指令或一键启动

```bash
# 经典两步：直接对手机说话（默认开启语音，也可随时在终端输入文字）
skyphone run

# 或一条命令搞定：自动登录检查、启动 adb、连接模拟器、预下载组件并清理残留
skyphone up --voice
skyphone up --voice --mic phone   # 直接对着 Android 11+ 手机麦克风说话，无需使用电脑麦克风
skyphone up --voice --speed ultrafast   # 最低延迟语音档位（配额消耗最高为 10 倍）

# 执行单条限时指令，完成后自动退出
skyphone run --once --max-duration 60 --text "打开设置并查看电池用量"

# 无需登录，在本地验证 scrcpy 视频画面与手机声音采集
skyphone run --dry-run --phone-audio
```

### 4. 无线 ADB 与模拟器快捷预设

```bash
# Android 11+ 无线调试配对（输入配对码时不回显）
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# 主流模拟器一键连接预设
skyphone connect mumu         # MuMu 模拟器：127.0.0.1:16384 / 5555
skyphone connect ldplayer     # 雷电模拟器 LDPlayer：127.0.0.1:5555 / 5557
skyphone connect nox          # 夜神模拟器 Nox：127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks 蓝叠：127.0.0.1:5555

# 查看在线设备、折叠屏显示器列表及协商后的推流分辨率
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ 桌面应用（macOS / Windows）

<div align="center">

<img src="../assets/app-connected.png" alt="skyphone 桌面应用已连接手机实时预览界面，支持语音与文字输入" width="920" />

不想一直盯着终端？原生桌面应用将菜单栏 / 系统托盘与实时手机画面预览结合在一起 —— 登录 ChatGPT 后通过 USB、无线 ADB 或模拟器一键连接，直接说话或输入文字即可观看 Skydive 实时操控手机屏幕。 **[下载桌面应用 v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="skyphone 桌面应用登录界面，支持 ChatGPT 授权登录与导入 Codex CLI 凭据" width="440" /> <img src="../assets/app-idle.png" alt="skyphone 桌面应用自动扫描 USB、无线 ADB 与 iOS 模拟器设备" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## 接入 AI Agent

只需注册一次内置的 [`skyphone` 技能](../../skills/skyphone/SKILL.md) 与 stdio MCP 服务，即可让你的编程 Agent 自主诊断环境并操控手机：

```bash
# 1. 将 SKILL.md 安装到已存在的 Agent 目录（~/.codex、~/.claude、~/.agents）
skyphone skill install
# 可选参数：--agent codex|claude|agents|all · --dir <路径> · --print · --force

# 2. 注册 skyphone MCP 服务（已有配置会自动备份为 .bak）
skyphone mcp install --agent codex      # 写入 ~/.codex/config.toml
skyphone mcp install --agent claude     # 合并到 ./.mcp.json
skyphone mcp install --agent cursor     # 合并到 ./.mcp.json

# 3. 运行面向 Agent 的健康检查（返回带可执行 `fix` 修复命令的 JSON checks[]）
skyphone doctor --json
```

随后用日常语言向 Agent 下达任务即可，例如：*“连上我的手机，帮我打开设置看看电池用量”*。Agent 会自动完成：

1. **自检与修复：** 运行 `skyphone doctor --json`，对未通过的检查项执行对应的 `fix` 命令（如 `skyphone login --import-codex`、`skyphone connect mumu`、`skyphone doctor --prefetch` 或 `skyphone doctor --fix`）。
2. **执行与验证：** 运行限时单次任务（`skyphone run --text "..." --once --max-duration 60`），或直接调用 MCP 工具链（`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`）。
3. **按需后台常驻：** 启动 `skyphone up --voice --daemon`，通过 `skyphone status --json` 查看运行状态，用完后执行 `skyphone stop --all` 清理退出。

### 内置 MCP 工具（`skyphone mcp`，协议版本 `2024-11-05`）

| 工具 | 功能说明 | 是否需要登录 Skydive？ |
| :--- | :--- | :---: |
| `list_devices` | 列出在线设备、机型、系统版本、分辨率与显示器信息 | 否 |
| `screenshot` | 截取当前屏幕画面并返回 PNG 图片 | 否 |
| `tap` / `swipe` | 通过 `GeometrySnapshot` 映射坐标，执行点按或定时滑动 | 否 |
| `tap_text` | 按文本 / content-desc 查找 UIAutomator 控件并点击其中心 | 否 |
| `launch_app` | 通过包名或别名启动应用（`微信`/`wechat`、`相机`/`camera`、`设置`/`settings` 等） | 否 |
| `nav` | 系统导航操作（`back`、`home`、`recents`、`notifications`） | 否 |
| `start_session` | 启动实时 Skydive 会话（支持 `serial`、`text`、`voice`、`uiautomator`、`phone_audio`、`max_duration`、`speed`、`model`） | 是 |
| `send_instruction` | 向正在运行的会话追加文字指令 | 是 |
| `stop_session` | 停止指定设备的会话或全部活动会话 | — |

---

<a id="how-skyphone-works"></a>

## 工作原理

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

| 核心能力 | 实现机制 | 带来的价值 |
| :--- | :--- | :--- |
| **零转码媒体链路** | 手机端 MediaCodec 只编码一次；`skyphone` 将 Annex-B NALU 直接封装为 RTP，内置防抖 PLI/FIR 关键帧请求与 IDR 保活。 | 无需电脑端 FFmpeg/GStreamer 解码重编码；CPU 占用仅约 2%，屏幕到模型的端到端延迟低于 1 秒。 |
| **原子三层几何快照** | `ArcSwap<GeometrySnapshot>` 将模型逻辑尺寸、编码视频尺寸与旋转代数原子绑定到物理像素。 | 无论横竖屏旋转、折叠屏切屏还是分辨率缩放，模型点击始终像素级精准。 |
| **高韧性会话恢复** | `--reconnect-policy never\|scrcpy-only\|always`（交互模式默认 `always`，`--once` 默认 `never`），`--max-retries 6` 指数退避重连。 | `scrcpy-only` 可在手机推流中断时仅重启投流通道，保持 WebRTC 会话不掉线。 |
| **多设备并发隔离** | 每台设备分配独立随机 `scid`（`localabstract:scrcpy_<scid>`）、动态 `adb forward` 端口、`GeometryTracker` 与 `SessionRegistry` 条目。 | `--device A --device B` 多机同时运行，Socket 与坐标映射互不串扰。 |
| **拟人化触控与输入** | 支持边缘返回/主页/多任务手势、双指捏合缩放、惯性快滑、长按，以及 UTF-8 剪贴板粘贴（如中文输入）并自动恢复原剪贴板。 | 开箱即可适配现代全面屏手势导航与非 ASCII 文本输入。 |

---

<a id="speed-tiers-and-latency"></a>

## 速度档位与延迟

在 `run` / `up` / `serve` 中使用 `--speed`（或在 MCP `start_session` 中设置 `speed`），在响应延迟与套餐配额之间灵活取舍：

| 参数 | `session.model` | 行为表现 | 配额影响 |
| :--- | :--- | :--- | :--- |
| `--speed default` *（默认）* | `sd-fast` | 兼顾响应速度与稳定性，适合自动化测试、脚本与长会话 | 1× 基准消耗 |
| `--speed ultrafast` | `sd-ultrafast` | 交互式语音操控的最低响应延迟 | 配额消耗**最高 10×**（以 OpenAI 规则为准） |
| `--model <slug>` | `<slug>` | 显式指定模型（优先级高于 `--speed`；须匹配 `^[a-z0-9][a-z0-9_-]{0,63}$`） | 取决于所选模型 |

可搭配 `--reasoning low|medium|high|xhigh`（默认 `low`）调节模型每一步的思考深度。

### 实测性能与质量验证

| 指标 | 实测值 / 默认值 | 测试范围与说明 |
| :--- | :--- | :--- |
| **启动至会话就绪** | **~1.4–2.3 s** | 本地安卓设备 + WebRTC 握手（受测试硬件与网络环境影响） |
| **单步操作间隔中位数** | **~0.93 s** | 从模型下发指令到 scrcpy 完成注入的端到端闭环 |
| **安卓视频 CPU / 帧率** | **~2% CPU · 17–24 fps** | 硬件 H.264 直通，电脑端零视频解码 |
| **安卓触控注入耗时** | **~2 ms** | 本地 scrcpy 控制 Socket 写入耗时 |
| **USB / 无线推流档位** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | 基于 RTCP 丢包率与 RTT 自适应码率（可用 `--no-adaptive-bitrate` 关闭） |
| **iOS 模拟器链路** | **~19.7 fps · ~49 ms capture+encode** | iPhone 17 模拟器（`480×1056 @ 2 Mbps`，`--release` 构建），WDA MJPEG → OpenH264；W3C 点击 HTTP 往返约 0.58 s |
| **自动化测试保障** | **120+ 项测试 · Ubuntu + macOS 双平台 CI** | `cargo fmt`、`cargo clippy -D warnings`、`cargo test`（[CI 工作流](../../.github/workflows/ci.yml)） |

---

<a id="feature-matrix"></a>

## 功能矩阵

| 功能特性 | 安卓真机（USB / 无线） | 安卓模拟器（MuMu / 雷电 / 夜神 / 蓝叠） | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| H.264 视频上行（`packetization-mode=1`） | **零转码直通**（`scrcpy` v5.1） | **零转码直通** | WDA MJPEG → OpenH264（**模拟器已实测**） |
| H.265 / HEVC（`--video-codec h265`、`--no-codec-fallback`） | 支持 `--dry-run` 或 SDP 协商为 H.265 的端点；SDP 门控自动回退（`--no-codec-fallback` 可关闭） | 是 | 否 |
| 分辨率 / 旋转 / 折叠屏自适应 | 支持（`--displays`、`--display` 自动跟随当前屏幕） | 是 | @2x/@3x UIKit 逻辑点映射，支持横竖屏 |
| 点按、拖拽、滚动、手势、捏合、快滑 | 支持（32 字节多指 scrcpy 控制协议） | 是 | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| 麦克风语音输入（`cpal` + Opus 48 kHz） | 支持（交互式 `run` 默认开启） | 是 | 支持（`run --ios`） |
| 手机麦克风语音输入（`--mic phone`，Android 11+） | 支持（scrcpy `audio_source=mic` Opus） | 是 | 否 |
| 手机声音上行（`--phone-audio`，Android 11+） | 支持（scrcpy Opus 声道，与麦克风混音） | 是 | 否 |
| UIAutomator 控件混合定位（`--uiautomator`、`tap_text`） | 是 | 是 | 否 |
| 快捷启动应用（`skyphone open`、`launch_app`） | 支持（20+ 中英文应用别名 + 各品牌相机自动探测） | 是 | 支持（`skyphone open settings --device <udid>`） |
| 中文 / UTF-8 粘贴与剪贴板恢复 | 支持（`--no-clipboard-restore` 可关闭恢复） | 是 | WDA 剪贴板 / 文本操作 |
| 设备发现与配对 | `adb`、无线 `pair` / `connect`、退避重连 | 一键预设连接 | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| MCP 服务、Agent 技能、HTTP API、多设备 | 是 | 是 | 通过 `DeviceAdapter` 统一接入 |

---

<a id="ios-simulator-and-device-support"></a>

## iOS 模拟器与真机支持

使用 `--features ios` 编译（或直接下载已内置该特性的 macOS v0.1.0 CLI；自行编译时建议加 `--release` 以获得流畅的 MJPEG 解码与 OpenH264 编码性能），并在已启动的模拟器上运行 WebDriverAgent（设置 `CODE_SIGNING_ALLOWED=NO` 即可，无需 Apple ID）：

```bash
# 在 macOS 上设置 SDKROOT，确保 OpenH264 的 C++ 源码能找到系统头文件
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# 无需 adb，列出已启动的 iOS 模拟器 / 设备
./target/release/skyphone devices --platform ios

# 离线测量 WDA MJPEG → OpenH264 视频编码链路性能
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# 通过 WDA 实时操控 iOS（SKYPHONE_WDA_URL 或默认 http://127.0.0.1:8100）
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "打开设置并向下滚动" --once

# 在 iOS 上快捷启动应用
./target/release/skyphone open settings --device <simulator-udid>
```

- **iOS 模拟器（已完成端到端实测）：** 已在 **iPhone 17 模拟器（iOS 27.2）** 上跑通完整链路 —— WDA MJPEG 采集 → OpenH264 Baseline Annex-B → WebRTC，三层坐标映射（`IosCoordMapper`：模型画面 → 编码像素 → UIKit 逻辑点），并通过 WDA W3C Actions 在 `com.apple.Preferences` 内完成点击与滚动。CI 中包含确定性的 mock-WDA + mock-Skydive WebRTC 集成测试（`tests/ios_simulator.rs`）。
- **iPhone 真机（尚未实机验证）：** 需要已信任配对的设备并开启开发者模式、已签名的 WebDriverAgent 构建，且在 iOS 17+ 上需建立 CoreDevice 隧道（`pymobiledevice3 remote start-tunnel` 或 `go-ios tunnel start`）转发 `8100`/`9100` 端口。软件 OpenH264 编码与 WDA HTTP 操作的延迟高于安卓的零转码 scrcpy 通道。

---

<a id="command-reference"></a>

## 命令参考

全局参数（放在任意子命令前后均可）：`--auth-file <path>`（对应 `SKYPHONE_AUTH_FILE`）、`--adb <path>`（对应 `SKYPHONE_ADB_OVERRIDE`；未指定时依次查找 `PATH`、`SKYPHONE_ADB`、MuMu 自带 `adb`）。

### 账号认证
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - 默认通过浏览器完成 ChatGPT OAuth 2.0 PKCE 授权（输出可点击链接、在 `localhost:1455/auth/callback` 提供本地回调页，若为 Free 免费账号或未订阅会提示需要付费订阅）。`--manual` 适用于 SSH/无头主机，手动粘贴回调链接；`--force` 在凭据仍有效时强制重新登录；`--status` 打印套餐、有效期与凭据路径，未登录时以非零状态码退出。
- **`skyphone logout`**
  - 删除 `~/.skyphone/` 下保存的登录凭据；拒绝删除通过 `--auth-file` 指定的外部路径。

### Agent 接入与后台会话
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - 检查程序、登录态、网络、`adb`、设备连接、`scrcpy_server` 缓存、设备状态与麦克风；返回 `ok` / `warn` / `fail` 及可直接执行的 `fix` 命令。`--prefetch` 预下载 `scrcpy-server`；`--fix` 清理设备上残留的 scrcpy `app_process` 进程与本地失效的 `adb forward` 转发。
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - 一条命令完成启动：检查登录态（`--import-codex` 或非交互式 stdin 下自动导入 Codex 凭据）、启动 `adb start-server`、自动连接模拟器、预取 scrcpy、清理残留，随后进入 `run`。`--daemon` 转入后台运行，PID 与日志分别写入 `~/.skyphone/run/<serial>.pid` 和 `<serial>.log`。
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - 查看后台 `up --daemon` 会话状态，或向其发送 `SIGTERM` 优雅停止。
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - 将内置的 [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) 安装到已存在的 Agent 技能目录（默认 `all`；不加 `--force` 绝不覆盖已有文件）。
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - 写入或合并 MCP 客户端配置（已有文件自动备份为 `.bak`，若已配置则跳过）。

### 设备、应用与导航
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Android 11+ 无线调试配对（支持环境变量 `SKYPHONE_PAIR_CODE`）。
- **`skyphone connect <ip:port|preset>`** — 连接无线 ADB；内置预设：`mumu`、`ldplayer`、`nox`、`bluestacks`。
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — 列出安卓和/或 iOS 设备、DPI/逻辑点、推流分辨率与显示器（`--platform ios` 需开启 `--features ios`）。
- **`skyphone open <app|package> [--device <serial|udid>]`** — 按包名或别名启动应用（`微信`/`wechat`、`支付宝`/`alipay`、`相机`/`camera` 自动探测品牌相机、`设置`/`settings`、`抖音`、`淘宝`、`高德地图`、`bilibili`、`小红书` 等 20+ 中英文别名）。
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — 注入系统导航手势或按键事件。

### 实时会话与服务
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - 启动一路或多路并发实时语音/文字会话（默认码率帧率：USB `4 Mbps @ 24 fps`，无线 `2 Mbps @ 15 fps`）。`--ios` 通过 WebDriverAgent 操控 iOS 模拟器或真机（`SKYPHONE_WDA_URL`，默认 `http://127.0.0.1:8100`）。`--mic computer|phone` 选择语音麦克风来源（默认 `computer`；`phone` 通过 scrcpy `audio_source=mic` 采集 Android 11+ 手机麦克风，不支持时自动回退到 `mic-voice-communication` / `mic-voice-recognition`，与 `--phone-audio` 互斥，`--ios` 暂不支持）。
  - **编码格式与回退：** Skydive（`/realtime/sd`）目前仅协商 **H.264**；`--video-codec h265` 用于 `--dry-run` 或 SDP 应答协商为 H.265 的端点。若 H.264 卡顿，自动回退仅在远端 SDP 支持 H.265 时切换至 H.265（否则重启 H.264 采集）；`--no-codec-fallback` 可关闭该自动回退/重启行为。
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - 启动基于 stdio 的 JSON-RPC 2.0 MCP 服务，供 Claude Code、Codex、Cursor 及其他 MCP 客户端调用。`start_session` 支持 `"mic": "computer|phone"` 参数（非法值会明确报错）。
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - 本地 HTTP API：`GET /healthz`、`GET /v1/sessions`、`POST /v1/tasks`（请求体 `{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`）、`POST /stop`（`{"serial": "..."}` 或 `{}` 停止全部）。

---

<a id="prerequisites-and-limits"></a>

## 环境要求与限制

- **scrcpy-server v5.1：** 首次使用自动下载至 `~/.skyphone/bin/scrcpy-server-v5.1` 并校验 SHA-256（可用 `SKYPHONE_SCRCPY_SERVER` 指定本地路径，或提前执行 `skyphone doctor --prefetch`）。
- **ChatGPT 套餐：** `/realtime/sd` 模型驱动的实时会话支持 **ChatGPT Plus / Pro / ProMax**，需有效的 ChatGPT 付费订阅（Free 免费账号暂不支持实时 Skydive 控制）。
- **Skydive 视频编码：** `/realtime/sd` 的 SDP 应答目前仅协商 **H.264** —— 连接 Skydive 时请保持 `--video-codec h264`。H.265 适用于 `--dry-run` 或 SDP 应答支持 H.265 的端点。
- **国产安卓 ROM 安全限制（画面正常，但点击无反应）：**
  - **小米 / Redmi / POCO：** 在开发者选项中开启 *USB 调试（安全设置）*。
  - **OPPO / 一加 / realme：** 在开发者选项中开启 USB 模拟点击及 *禁止权限监控*。
  - **vivo / iQOO：** 在开发者选项中开启 *USB 模拟点击*。
  - `skyphone` 会识别 `INJECT_EVENTS` / `SecurityException` 报错，在不中断会话的前提下输出对应品牌的设置指引。
- **`FLAG_SECURE` 安全页面：** 银行、支付与密码输入页会按 Android 系统机制输出黑帧。`skyphone` 仅记录非阻塞提示（`--secure-hint false` 可关闭）；在手机上手动完成验证后，页面退出即自动恢复会话。
- **macOS 麦克风权限：** 请在 *系统设置 → 隐私与安全性 → 麦克风* 中授予终端或 IDE 麦克风权限，或改用 `--text` 文字模式。
- **无内置操作拦截：** 工具不提供确认弹窗、应用黑白名单或频率限制。随时可通过 `Ctrl+C` / `SIGTERM`、`skyphone stop`、HTTP `POST /stop` 或 MCP `stop_session` 停止操作。

---

<a id="faq"></a>

## 常见问题

<details>
<summary><strong>可以使用 ChatGPT Plus 或 OpenAI API 密钥吗？</strong></summary>

可以 —— **ChatGPT Plus、Pro、ProMax** 均可使用，只需有效的 ChatGPT 付费订阅。实时控制使用你的 ChatGPT 登录态（浏览器 OAuth 或导入的 Codex CLI 凭据）调用 `/realtime/sd` 接口，而非开放平台 API 密钥；Free 免费账号需升级为付费订阅才能开启 Skydive 会话。直接操作设备的 MCP 工具（`screenshot`、`tap`、`swipe`、`tap_text`、`launch_app`、`nav`）不经过 Skydive，无需订阅即可使用。
</details>

<details>
<summary><strong>如何在远程服务器或 Codex CLI 内登录？</strong></summary>

在装有 Codex（或存在 `~/.codex/auth.json`）的机器上，直接运行 `skyphone login --import-codex` 即可；在非交互式 stdin 环境下运行 `skyphone up` 也会自动导入 Codex 凭据。在 SSH / 无头服务器上，运行 `skyphone login --manual`，在本地任意浏览器打开终端打印的链接，登录后将浏览器跳转到的 `http://localhost:1455/auth/callback?code=...&state=...` 完整地址粘贴回终端即可（浏览器提示无法打开本地页面属于正常现象）。
</details>

<details>
<summary><strong>为什么支付页或密码输入框会黑屏？</strong></summary>

这类应用为窗口设置了 Android 的 `FLAG_SECURE` 标记，系统层面禁止截屏与录屏，因此 `scrcpy` 只能收到黑帧。在手机上手动完成安全验证即可；`skyphone` 会保持 WebRTC 会话连接，恢复正常画面后自动继续执行。
</details>

<details>
<summary><strong>skyphone 在发消息或下单付款前会请求确认吗？</strong></summary>

不会。`skyphone` 设计上不做阻塞式拦截：只要 ADB 能看到的屏幕，模型就能直接操作。请使用边界清晰的指令，优先在备用机或模拟器上测试，并随时准备通过 `Ctrl+C`、`skyphone stop --all`、HTTP `POST /stop` 或 MCP `stop_session` 立即终止会话。
</details>

---

<a id="contributing"></a>

## 参与贡献

欢迎提交 Issue 与 Pull Request —— 尤其是真机兼容性反馈、手势/分辨率边界情况以及 MCP 工具链改进。提交 PR 前请运行与 [CI](../../.github/workflows/ci.yml) 一致的检查：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

品牌视觉资源位于 [`docs/assets/logo.svg`](../../docs/assets/logo.svg)（磨砂玻璃应用图标）与 [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg)（单色菜单栏 / 网站图标模板）。

## 🧩 [@qybaihe](https://github.com/qybaihe) 的更多项目

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — 开源 Counter-REA 蓝队防御 MCP 与 CLI，保护你的软件发布产物免受 AI 逆向工程代理的分析与还原。
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — 原生桌面与移动端工作台，将 AI 机器人与多智能体协作空间、需审批的本地 MCP 统一在一处。
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — 内置轻量判断内核的编程 Agent 运行时框架。

<a id="license"></a>

## 开源许可

ChatGPT 与 Skydive 是 OpenAI 的商标。

本项目采用双许可证，你可任选其一遵循：[MIT 许可证](../../LICENSE) 或 [Apache 许可证 2.0](../../LICENSE)。版权归 skyphone 贡献者所有。

## Star 历史

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

支持社区：[LINUX DO](https://linux.do)

</div>
