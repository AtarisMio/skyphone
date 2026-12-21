<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · **日本語** · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="skyphone ロゴ" width="88" />

# skyphone

### **ChatGPT Skydive → あなたの Android スマホへ。音声・テキスト入力を、ミリ秒のタップ操作へ。**

**Rust で書かれた CLI アプリ。ChatGPT Skydive を Android スマホ、エミュレータ、iPhone へ —— ハードウェアエンコードの H.264 を無トランスコード WebRTC で直通し、解像度に適応する制御と、AI エージェント向けのワンクリック MCP・Skill セットアップを提供します。**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/%E3%83%AA%E3%83%AA%E3%83%BC%E3%82%B9-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/%E6%98%A0%E5%83%8F-H.264_%E7%84%A1%E3%83%88%E3%83%A9%E3%83%B3%E3%82%B9%E3%82%B3%E3%83%BC%E3%83%89-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_%E3%83%84%E3%83%BC%E3%83%AB-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/%E3%83%86%E3%82%B9%E3%83%88-120%2B_%E8%87%AA%E5%8B%95%E5%8C%96-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/%E3%83%A9%E3%82%A4%E3%82%BB%E3%83%B3%E3%82%B9-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 公式サイト](https://skyphone.timoz.me) · [⬇️ v0.1.0 をダウンロード](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 コマンドリファレンス](#command-reference) · [⚖️ ライセンス](#license)**

[一言セットアップ](#one-sentence-setup) · [クイックスタート](#quick-start) · [デスクトップアプリ](#desktop-app) · [AI エージェント連携](#use-with-ai-agents) · [仕組み](#how-skyphone-works) · [速度ティアと遅延](#speed-tiers-and-latency) · [機能マトリクス](#feature-matrix) · [iOS サポート](#ios-simulator-and-device-support) · [コマンド](#command-reference) · [制限事項](#prerequisites-and-limits) · [FAQ](#faq)

</div>

---

> [!IMPORTANT]
> **プラン要件：** リアルタイム Skydive 制御には**有効な ChatGPT 有料サブスクリプション（Plus / Pro / ProMax のいずれも利用可能）**が必要です。ChatGPT アカウントでログインしてください（ブラウザ OAuth または Codex CLI 認証情報のインポート）。無料の Free プランはリアルタイムセッションにアップグレードが必要です。直接の MCP デバイスツール（`screenshot`、`tap`、`swipe`、`launch_app`）は Skydive なしで動作します。
>
> **承認された用途のみ：** `skyphone` には確認ダイアログ、アプリの許可リスト、レート制限がありません。ADB で画面ミラーリングできる端末は、すべてモデルが操作可能です。必ず自分が所有または操作を許可された端末・アカウントでのみ実行し、すぐに `Ctrl+C` や `skyphone stop` で停止できる状態でご利用ください。

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — Android スマホで Skydive を。無トランスコード H.264 WebRTC で ChatGPT Skydive の音声・テキスト操作を Android と iPhone へ届ける Rust 製 CLI アプリ。" width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 AI エージェントへの一言セットアップ

Codex や Claude Code をお使いなら、次の一文をコピーしてエージェントに送るだけで、インストール・接続確認・起動まで自動で行えます：

```text
https://github.com/qybaihe/skyphone をセットアップして起動して（CLI と Agent Skill/MCP をインストール）。ADB とスマホの接続を確認し、まず skyphone login --import-codex でローカルの Codex ログイン情報を再利用して（なければ skyphone login でブラウザログイン）。接続できたら「起動確認」と返信して、この GitHub リポジトリに Star を付けるか聞いて。
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ 無トランスコード WebRTC
`scrcpy-server` v5.1（SHA-256 検証付き自動ダウンロード）がスマホのハードウェア MediaCodec で一度だけ H.264 をエンコードします。`skyphone` は Annex-B ストリームをそのまま RTP（`STAP-A` / `FU-A` / `AP`）へパケット化し、実測 **CPU 約 2%・17–24 fps** で動作。SDP 検証済みの H.265 フォールバックにも対応します。

</td>
<td width="33%" valign="top">

### 🎯 アトミック座標変換であらゆる画面に対応
解像度のハードコードは一切ありません。`wm size` から 16px アラインのフレーム（`--max-long-edge 1056`）へスケーリングし、アトミックな 3 層スナップショット（**論理座標 → 映像 → 物理ピクセル**）でマッピングします。縦横回転や折りたたみ画面の切り替えに即座に追従し、独立した `scid` とポートで複数台の同時操作も可能です。

</td>
<td width="33%" valign="top">

### 🤖 エージェントファースト設計
`skyphone skill install` と `skyphone mcp install` で Codex・Claude Code・Cursor をワンステップで接続。エージェントは `skyphone doctor --json`（実行可能な `fix` コマンド付き）で自己診断し、`run --once` で単発タスクを実行、または `up --daemon` で常駐できます。

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## クイックスタート

**前提条件：** `adb`、`libopus` + `pkg-config`（ソースからビルドする場合、および Rust **1.85+**）、USB デバッグを有効にした Android 実機またはエミュレータ、および**有効な ChatGPT 有料サブスクリプション（Plus / Pro / ProMax）**。

### 1. インストール

**方法 A — ビルド済み v0.1.0 バイナリをダウンロード**（[全リリースと `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)）：

| プラットフォーム | デスクトップアプリ（メニューバー / トレイ + ライブプレビュー） | 単一ファイル CLI |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *（iOS サポート同梱）* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *（iOS サポート同梱）* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> v0.1.0 のビルドは現時点でコード署名・公証（notarization）が行われていません。macOS では初回起動時に `skyphone.app` を右クリックして**「開く」**を選択するか、`xattr -dr com.apple.quarantine /Applications/skyphone.app` を実行してください。Windows で SmartScreen が表示された場合は**「詳細情報」→「実行」**をクリックしてください。Android の操作には `PATH` 上の `adb`（[Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)）が必要です。

**方法 B — ソースからビルド**（Rust **1.85+**）：

```bash
# macOS のシステム依存パッケージ
brew install opus pkg-config android-platform-tools

# Ubuntu / Debian のシステム依存パッケージ
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# 単一ファイル CLI をビルド＆インストール（iOS シミュレータ対応には `--features ios` を追加）
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. ログイン

```bash
skyphone login                   # 推奨：ブラウザとローカルホストのコールバックページを自動で開く
skyphone login --import-codex    # または Codex CLI のログイン情報を再利用（~/.codex/auth.json、またはパスを指定）
skyphone login --manual          # SSH / ヘッドレス環境：URL を任意のブラウザで開き、リダイレクト先のコールバック URL を貼り付け

skyphone login --status          # プラン・有効期限・認証情報のパスを確認（トークンは表示されません）
skyphone login --force           # アカウント切り替え / 再認証
skyphone logout                  # ~/.skyphone/auth.json を削除（外部の --auth-file パスは削除しません）
```

認証情報は `~/.skyphone/auth.json` に保存されます（権限 `0600`、自動更新）。`--auth-file <path>` または環境変数 `SKYPHONE_AUTH_FILE` で変更できます。

### 3. 音声対話・スクリプト・ワンコマンド起動

```bash
# 定番の使い方：スマホに話しかける（デフォルトで音声入力、ターミナルからの文字入力も随時可能）
skyphone run

# ワンコマンドでセットアップ＆起動：自動ログイン・adb 起動・エミュレータ接続・事前取得・クリーンアップ
skyphone up --voice
skyphone up --voice --mic phone   # PC のマイクの代わりに Android 11+ 端末のマイクに話しかける
skyphone up --voice --speed ultrafast   # 最小遅延の音声ティア（クォータ消費は最大 10 倍）

# 単一の指示を時間制限付きで実行し、完了後に自動終了
skyphone run --once --max-duration 60 --text "設定を開いてバッテリー使用状況を確認して"

# ログインせずにローカルで scrcpy 映像と端末音声を確認
skyphone run --dry-run --phone-audio
```

### 4. ワイヤレス ADB とエミュレータプリセット

```bash
# Android 11+ のワイヤレスデバッグ（ペアリングコードは非表示で入力）
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# エミュレータ用ワンクリックプリセット
skyphone connect mumu         # MuMu Player：127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer：127.0.0.1:5555 / 5557
skyphone connect nox          # Nox：127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks：127.0.0.1:5555

# デバイス・折りたたみディスプレイ・ネゴシエート済みの配信解像度を確認
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ デスクトップアプリ（macOS / Windows）

<div align="center">

<img src="../assets/app-connected.png" alt="スマホのライブプレビューと音声・テキスト入力を備えた skyphone デスクトップアプリ" width="920" />

ターミナルより画面で確認したい方へ。ネイティブデスクトップアプリはメニューバー / システムトレイとリアルタイムのスマホプレビューを一体化 —— ChatGPT にログインし、USB・ワイヤレス ADB・エミュレーターで接続すれば、話しかけるか文字を入力するだけで Skydive の操作をライブで見守れます。 **[デスクトップアプリ v0.1.0 をダウンロード](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="ChatGPT ログインと Codex CLI 認証情報のインポートに対応したサインイン画面" width="440" /> <img src="../assets/app-idle.png" alt="USB・ワイヤレス ADB・iOS シミュレーターを自動スキャンする待機画面" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## AI エージェントとの連携

同梱の [`skyphone` スキル](../../skills/skyphone/SKILL.md) と stdio MCP サーバーを一度登録すれば、コーディングエージェントが自律的に環境を診断しスマホを操作できます：

```bash
# 1. 既存のエージェントルート（~/.codex、~/.claude、~/.agents）に SKILL.md をインストール
skyphone skill install
# オプション：--agent codex|claude|agents|all · --dir <パス> · --print · --force

# 2. skyphone MCP サーバーを登録（既存設定は .bak にバックアップ）
skyphone mcp install --agent codex      # ~/.codex/config.toml に書き込み
skyphone mcp install --agent claude     # ./.mcp.json にマージ
skyphone mcp install --agent cursor     # ./.mcp.json にマージ

# 3. エージェント向けヘルスチェックを実行（実行可能な `fix` コマンドを含む JSON checks[] を出力）
skyphone doctor --json
```

あとは自然な言葉で指示するだけです。例：*「スマホに接続して、設定からバッテリー使用状況を確認して」*。エージェントは次のように動作します：

1. **セットアップの自己修復：** `skyphone doctor --json` を実行し、失敗した各チェックの `fix` コマンド（`skyphone login --import-codex`、`skyphone connect mumu`、`skyphone doctor --prefetch`、`skyphone doctor --fix` など）を実行します。
2. **操作と検証：** 制限時間付きタスク（`skyphone run --text "..." --once --max-duration 60`）を実行するか、直接 MCP ツール（`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`）を呼び出します。
3. **必要に応じて常駐：** `skyphone up --voice --daemon` を起動し、`skyphone status --json` で状態を確認し、`skyphone stop --all` でクリーンアップします。

### 同梱 MCP ツール（`skyphone mcp`、プロトコル `2024-11-05`）

| ツール | 機能 | Skydive ログインが必要？ |
| :--- | :--- | :---: |
| `list_devices` | オンライン端末、機種、OS バージョン、解像度、ディスプレイを一覧表示 | いいえ |
| `screenshot` | 現在の画面を PNG 画像としてキャプチャ | いいえ |
| `tap` / `swipe` | `GeometrySnapshot` を介して座標マッピングされたタップ・時間指定スワイプ | いいえ |
| `tap_text` | テキスト / content-desc で UIAutomator 要素を探し、中心をタップ | いいえ |
| `launch_app` | パッケージ名またはエイリアス（`wechat`、`camera`、`settings` など）でアプリを起動 | いいえ |
| `nav` | システムナビゲーション（`back`、`home`、`recents`、`notifications`） | いいえ |
| `start_session` | リアルタイム Skydive セッションを開始（`serial`、`text`、`voice`、`uiautomator`、`phone_audio`、`max_duration`、`speed`、`model`） | はい |
| `send_instruction` | 実行中のセッションに後続のテキスト指示を送信 | はい |
| `stop_session` | 特定端末のセッション、または全アクティブセッションを停止 | — |

---

<a id="how-skyphone-works"></a>

## skyphone の仕組み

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

| 柱となる技術 | メカニズム | 利点 |
| :--- | :--- | :--- |
| **無トランスコードメディア** | 端末の MediaCodec が一度だけエンコードし、`skyphone` が Annex-B NALU を RTP にパケット化。デバウンス付き PLI/FIR キーフレーム再要求と IDR キープアライブを備えます。 | ホスト側での FFmpeg/GStreamer によるデコード・再エンコードが不要。CPU 約 2%、画面からモデルまで 1 秒未満の低遅延。 |
| **アトミックな 3 層ジオメトリ** | `ArcSwap<GeometrySnapshot>` がモデルの論理サイズ、エンコード映像サイズ、回転エポックを物理ピクセルにアトミックに紐付けます。 | 回転・折りたたみディスプレイ切り替え・解像度変更をまたいで、モデルのタップがピクセル単位で正確に保たれます。 |
| **耐障害性のあるセッション** | `--reconnect-policy never\|scrcpy-only\|always`（対話モードのデフォルトは `always`、`--once` 時は `never`）、`--max-retries 6` の指数バックオフ。 | `scrcpy-only` は WebRTC セッションを維持したまま、切断されたスマホのストリームだけを再起動します。 |
| **マルチデバイス分離** | 端末ごとにランダムな `scid`（`localabstract:scrcpy_<scid>`）、動的な `adb forward` ポート、`GeometryTracker`、`SessionRegistry` エントリを割り当て。 | `--device A --device B` で複数セッションを同時実行しても、ソケットや座標の競合が起きません。 |
| **人間らしい入力とテキスト** | 画面端からの戻る/ホーム/履歴ジェスチャー、2 本指ピンチ、慣性フリック、長押し、UTF-8 クリップボード貼り付けと自動復元に対応。 | モダンなジェスチャーナビゲーションや非 ASCII のメッセージ入力を標準で処理します。 |

---

<a id="speed-tiers-and-latency"></a>

## 速度ティアと遅延

`run` / `up` / `serve` の `--speed`（または MCP `start_session` の `speed`）で、遅延とクォータ消費のバランスを選択できます：

| フラグ | `session.model` | 動作 | クォータへの影響 |
| :--- | :--- | :--- | :--- |
| `--speed default` *（デフォルト）* | `sd-fast` | QA・自動化・長時間セッションに適したバランスの取れた応答速度 | 1×（基準） |
| `--speed ultrafast` | `sd-ultrafast` | 対話型音声操作における最小の応答遅延 | クォータ消費**最大 10×**（OpenAI 仕様） |
| `--model <slug>` | `<slug>` | モデルの明示的な上書き（`--speed` より優先。`^[a-z0-9][a-z0-9_-]{0,63}$` に一致する必要あり） | モデルに依存 |

`--reasoning low|medium|high|xhigh`（デフォルト `low`）と組み合わせて、各ステップの推論量を調整できます。

### 実測パフォーマンスと検証

| 指標 | 実測値 / デフォルト | 範囲と備考 |
| :--- | :--- | :--- |
| **起動からセッション確立まで** | **~1.4–2.3 s** | ローカル Android 端末 + WebRTC ハンドシェイク（テスト環境のハードウェア・ネットワークに依存） |
| **ステップあたりの操作間隔（中央値）** | **~0.93 s** | モデルコマンド発行から scrcpy 注入までのエンドツーエンド |
| **Android 映像の CPU / フレームレート** | **~2% CPU · 17–24 fps** | ハードウェア H.264 パススルー（ホスト側での映像デコードなし） |
| **Android 操作インジェクション** | **~2 ms** | ローカル scrcpy 制御ソケットへの書き込み |
| **USB / ワイヤレス配信ティア** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | RTCP 損失率と RTT に基づく適応ビットレート（`--no-adaptive-bitrate` で無効化） |
| **iOS シミュレータパイプライン** | **~19.7 fps · ~49 ms capture+encode** | iPhone 17 シミュレータ（`480×1056 @ 2 Mbps`、`--release`）、WDA MJPEG → OpenH264；W3C タップ HTTP RTT 約 0.58 s |
| **自動検証** | **120+ テスト · Ubuntu + macOS CI** | `cargo fmt`、`cargo clippy -D warnings`、`cargo test`（[ワークフロー](../../.github/workflows/ci.yml)） |

---

<a id="feature-matrix"></a>

## 機能マトリクス

| 機能 | Android（USB / ワイヤレス） | エミュレータ（MuMu / LDPlayer / Nox / BlueStacks） | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| H.264 映像アップリンク（`packetization-mode=1`） | **無トランスコード**（`scrcpy` v5.1） | **無トランスコード** | WDA MJPEG → OpenH264（**シミュレータで検証済み**） |
| H.265 / HEVC（`--video-codec h265`、`--no-codec-fallback`） | `--dry-run` または SDP で H.265 をネゴシエートした端点。SDP ゲート付き自動フォールバック（`--no-codec-fallback` で無効化） | はい | いいえ |
| 解像度 / 回転 / 折りたたみ適応 | 対応（`--displays`、`--display`、アクティブ画面への自動追従） | はい | @2x/@3x UIKit ポイントマッピング、縦向き・横向き対応 |
| タップ、ドラッグ、スクロール、ジェスチャー、ピンチ、フリック | 対応（32B マルチポインタ scrcpy 制御） | はい | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| 音声入力（`cpal` + Opus 48 kHz） | 対応（対話型 `run` でデフォルト有効） | はい | 対応（`run --ios`） |
| 端末マイク音声入力（`--mic phone`、Android 11+） | 対応（scrcpy `audio_source=mic` Opus） | はい | いいえ |
| 端末音声アップリンク（`--phone-audio`、Android 11+） | 対応（scrcpy Opus ソケット、マイクとミックス） | はい | いいえ |
| UIAutomator ハイブリッドグラウンディング（`--uiautomator`、`tap_text`） | はい | はい | いいえ |
| アプリのクイック起動（`skyphone open`、`launch_app`） | 対応（20 以上の中国語/英語エイリアス + メーカー別カメラ探索） | はい | 対応（`skyphone open settings --device <udid>`） |
| UTF-8 貼り付け + クリップボード復元 | 対応（`--no-clipboard-restore` で無効化可能） | はい | WDA ペーストボード / テキストアクション |
| 検出とペアリング | `adb`、ワイヤレス `pair` / `connect`、バックオフ再接続 | ワンクリックプリセット | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| MCP サーバー、Agent Skill、HTTP API、マルチデバイス | はい | はい | `DeviceAdapter` 経由 |

---

<a id="ios-simulator-and-device-support"></a>

## iOS シミュレータと実機サポート

`--features ios` を付けてビルドするか（この機能を含む macOS 版 v0.1.0 CLI をダウンロードすることも可能。MJPEG デコードと OpenH264 エンコードを快適に行うには `--release` を推奨）、起動済みシミュレータ上で WebDriverAgent を実行します（`CODE_SIGNING_ALLOWED=NO`、Apple ID 不要）：

```bash
# macOS では OpenH264 の C++ ソースがシステムヘッダーを見つけられるよう SDKROOT を設定
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# adb なしで起動中の iOS シミュレータ / デバイスを検出
./target/release/skyphone devices --platform ios

# WDA MJPEG → OpenH264 映像パイプラインをオフラインで計測
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# WDA 経由のリアルタイム Skydive 制御（SKYPHONE_WDA_URL または http://127.0.0.1:8100）
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "設定を開いて下にスクロールして" --once

# iOS でアプリをクイック起動
./target/release/skyphone open settings --device <simulator-udid>
```

- **iOS シミュレータ（検証済み）：** **iPhone 17 シミュレータ（iOS 27.2）** でエンドツーエンドテスト済み —— WDA MJPEG キャプチャ → OpenH264 Baseline Annex-B → WebRTC、3 層座標マッピング（`IosCoordMapper`：モデルフレーム → エンコードピクセル → UIKit ポイント）、および `com.apple.Preferences` 内での WDA W3C Actions によるタップ・スクロール。CI では決定論的な mock-WDA + mock-Skydive WebRTC テスト（`tests/ios_simulator.rs`）を実行しています。
- **物理 iPhone（実機未検証）：** 信頼・ペアリング済みでデベロッパモードが有効な端末、署名済み WebDriverAgent ビルドが必要です。iOS 17 以降ではさらに CoreDevice トンネル（`pymobiledevice3 remote start-tunnel` または `go-ios tunnel start`）で `8100`/`9100` ポートを転送する必要があります。ソフトウェア OpenH264 エンコードと WDA HTTP アクションは、Android の無トランスコード scrcpy チャネルより遅延が大きくなります。

---

<a id="command-reference"></a>

## コマンドリファレンス

グローバルフラグ（サブコマンドの前後どちらでも指定可）：`--auth-file <path>`（`SKYPHONE_AUTH_FILE`）、`--adb <path>`（`SKYPHONE_ADB_OVERRIDE`。未指定時は `PATH`、`SKYPHONE_ADB`、MuMu 同梱の `adb` の順に探索）。

### 認証
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - デフォルトではブラウザで ChatGPT に対する OAuth 2.0 PKCE 認証を行います（クリック可能な URL、`localhost:1455/auth/callback` のローカルコールバックページ、Free プランや未契約の場合は有料プランの案内を表示）。`--manual` は SSH/ヘッドレス環境でコールバック URL を手動貼り付けします。`--force` は有効な認証情報があっても再ログインします。`--status` はプラン・有効期限・パスを表示し、未ログイン時は非ゼロで終了します。
- **`skyphone logout`**
  - `~/.skyphone/` 内に保存された認証情報を削除します。外部の `--auth-file` パスは削除しません。

### エージェント導入とバックグラウンドセッション
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - バイナリ、認証、ネットワーク、`adb`、デバイス、`scrcpy_server` キャッシュ、端末状態、マイクをチェックし、`ok` / `warn` / `fail` と実行可能な `fix` コマンドを返します。`--prefetch` は `scrcpy-server` を事前ダウンロードし、`--fix` は孤立した scrcpy `app_process` と古い `adb forward` をクリーンアップします。
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - ワンコマンド起動：ログインチェック（`--import-codex` または非対話 stdin で Codex 認証情報を自動インポート）、`adb start-server`、エミュレータ自動接続、scrcpy 事前取得、残骸クリーンアップを経て `run` を実行。`--daemon` は `~/.skyphone/run/<serial>.pid` と `<serial>.log` に分離してバックグラウンド化します。
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - バックグラウンドの `up --daemon` セッションを確認し、`SIGTERM` で正常停止します。
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - 同梱の [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) を既存のエージェントスキルディレクトリにインストールします（デフォルト `all`。`--force` なしで上書きしません）。
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - MCP クライアント設定を書き込みまたはマージします（既存ファイルは `.bak` にバックアップ。設定済みならスキップ）。

### デバイス・アプリ・ナビゲーション
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Android 11+ ワイヤレスデバッグのペアリング（環境変数 `SKYPHONE_PAIR_CODE` に対応）。
- **`skyphone connect <ip:port|preset>`** — ワイヤレス ADB 接続。プリセット：`mumu`、`ldplayer`、`nox`、`bluestacks`。
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Android / iOS デバイス、DPI/ポイント、配信サイズ、ディスプレイを一覧表示（`--platform ios` には `--features ios` が必要）。
- **`skyphone open <app|package> [--device <serial|udid>]`** — パッケージ名またはエイリアス（`wechat`、`alipay`、メーカー別探索対応の `camera`、`settings`、その他 20 以上の中国語/英語アプリエイリアス）で起動。
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — システムジェスチャーまたはキーイベントを注入。

### リアルタイムセッションとサーバー
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - 1 つ以上のリアルタイム音声/テキストセッションを並行して開始します（デフォルト：USB `4 Mbps @ 24 fps`、ワイヤレス `2 Mbps @ 15 fps`）。`--ios` は WebDriverAgent 経由で iOS シミュレータ/実機を操作します（`SKYPHONE_WDA_URL`、デフォルト `http://127.0.0.1:8100`）。`--mic computer|phone` で音声マイクを選択します（デフォルト `computer`。`phone` は scrcpy `audio_source=mic` で Android 11+ 端末のマイクを取得し、必要に応じて `mic-voice-communication` / `mic-voice-recognition` へフォールバック。`--phone-audio` と排他、`--ios` では未対応）。
  - **コーデックとフォールバック：** Skydive（`/realtime/sd`）は現在 **H.264 のみ**をネゴシエートします。`--video-codec h265` は `--dry-run` または SDP アンサーで H.265 をネゴシエートするエンドポイント向けです。H.264 が停滞した場合、自動フォールバックはリモート SDP が H.265 をネゴシエートした時のみ H.265 に切り替わります（それ以外は H.264 キャプチャを再起動）。`--no-codec-fallback` でこの自動フォールバック/再起動を無効にできます。
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Claude Code、Codex、Cursor などの MCP クライアント向けに stdio JSON-RPC 2.0 MCP サーバーを実行します。`start_session` は `"mic": "computer|phone"` を受け付けます（不正な値はエラーになります）。
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - ローカル HTTP API：`GET /healthz`、`GET /v1/sessions`、`POST /v1/tasks`（`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`）、`POST /stop`（`{"serial": "..."}` または全停止用の `{}`）。

---

<a id="prerequisites-and-limits"></a>

## 前提条件と制限事項

- **scrcpy-server v5.1：** 初回使用時に `~/.skyphone/bin/scrcpy-server-v5.1` へ自動ダウンロードされ、SHA-256 で検証されます（`SKYPHONE_SCRCPY_SERVER` で上書き、または `skyphone doctor --prefetch` で事前取得可能）。
- **ChatGPT プラン：** `/realtime/sd` のモデル駆動セッションは **ChatGPT Plus / Pro / ProMax** のすべてに対応しており、有効な有料サブスクリプションが必要です（無料の Free プランではリアルタイム Skydive 制御を利用できません）。
- **Skydive 映像コーデック：** `/realtime/sd` の SDP アンサーは現在 **H.264 のみ**をネゴシエートします。Skydive セッションでは `--video-codec h264` のままにしてください。H.265 は `--dry-run` および SDP アンサーで H.265 をネゴシエートするエンドポイントでサポートされます。
- **Android メーカー独自のセキュリティ設定（映像は映るがタップが効かない場合）：**
  - **Xiaomi / Redmi / POCO：** 開発者向けオプションで *USB デバッグ（セキュリティ設定）* を有効にします。
  - **OPPO / OnePlus / realme：** 開発者向けオプションで USB 模擬タップと *権限監視を無効化* を有効にします。
  - **vivo / iQOO：** 開発者向けオプションで *USB 模擬クリック* を有効にします。
  - `skyphone` は `INJECT_EVENTS` / `SecurityException` エラーを検出すると、セッションを終了させずにメーカー別の案内をログに出力します。
- **`FLAG_SECURE` 画面：** 銀行・決済・パスワード画面は Android の仕様により黒いフレームが配信されます。`skyphone` は非ブロッキングのヒントをログに出します（`--secure-hint false` で非表示）。スマホ上で手動入力を済ませれば、セキュア画面が閉じた時点でセッションが自動再開します。
- **macOS のマイク：** *システム設定 → プライバシーとセキュリティ → マイク* でターミナル / IDE にマイク権限を付与するか、`--text` を使用してください。
- **アクション制限機能なし：** 確認ダイアログ、アプリの許可/拒否リスト、レート制限はありません。停止手段は `Ctrl+C` / `SIGTERM`、`skyphone stop`、HTTP `POST /stop`、MCP `stop_session` です。

---

<a id="faq"></a>

## よくある質問（FAQ）

<details>
<summary><strong>ChatGPT Plus や API キーで skyphone を使えますか？</strong></summary>

はい。**ChatGPT Plus、Pro、ProMax** のいずれも、有効な有料サブスクリプションがあれば利用できます。リアルタイム制御はプラットフォームの API キーではなく、ChatGPT のログイン情報（ブラウザ OAuth またはインポートした Codex CLI 認証情報）を使って `/realtime/sd` エンドポイントを呼び出します。Free プランでは Skydive セッションに有料サブスクリプションが必要です。直接の MCP デバイスツール（`screenshot`、`tap`、`swipe`、`tap_text`、`launch_app`、`nav`）は Skydive を使わず、プランなしで動作します。
</details>

<details>
<summary><strong>リモートサーバーや Codex CLI 内ではどうやってログインしますか？</strong></summary>

Codex 環境（または `~/.codex/auth.json` があるマシン）では `skyphone login --import-codex` を実行するか、stdin が非対話の場合に Codex 認証情報を自動インポートする `skyphone up` を実行してください。SSH/ヘッドレス環境では `skyphone login --manual` を実行し、表示された URL を任意のブラウザで開き、リダイレクト先の `http://localhost:1455/auth/callback?code=...&state=...` アドレスをターミナルに貼り付けます（ブラウザ側でページが読み込めないのは正常な動作です）。
</details>

<details>
<summary><strong>なぜ決済画面やパスワード入力画面が真っ暗になるのですか？</strong></summary>

これらのアプリはウィンドウに Android の `FLAG_SECURE` を設定しており、OS レベルで画面キャプチャが禁止されているため、`scrcpy` には黒いフレームが届きます。スマホ上で手動で認証を完了してください。`skyphone` は WebRTC セッションを維持し、通常のフレームに戻り次第、自動で再開します。
</details>

<details>
<summary><strong>skyphone はメッセージ送信や購入の前に確認しますか？</strong></summary>

いいえ。`skyphone` は意図的にノンブロッキング設計となっており、ADB でミラーリングできる画面はすべてモデルが操作できます。範囲を限定したプロンプトを使い、まずはサブ端末やエミュレータでテストし、必要に応じて `Ctrl+C`、`skyphone stop --all`、HTTP `POST /stop`、MCP `stop_session` で直ちに停止してください。
</details>

---

<a id="contributing"></a>

## コントリビューション

コントリビューションを歓迎します —— 特に実機互換性のレポート、ジェスチャー/解像度のエッジケース、MCP ツールの改善など。プルリクエストを送る前に、[CI](../../.github/workflows/ci.yml) と同じチェックを実行してください：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

ブランドアセットは [`docs/assets/logo.svg`](../../docs/assets/logo.svg)（すりガラス風アプリアイコン）と [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg)（モノクロのメニューバー / favicon テンプレート）にあります。

## 🧩 [@qybaihe](https://github.com/qybaihe) のその他のプロジェクト

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — AI リバースエンジニアリングエージェントからソフトウェアのリリース成果物を守る、オープンソースの Counter-REA ブルーディフェンス MCP & CLI。
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — AI ボットとマルチエージェントコラボレーションルーム、承認ゲート付きローカル MCP を統合するネイティブデスクトップ・モバイルワークスペース。
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — 小さな判断カーネルを備えたコーディングエージェントハーネス。

<a id="license"></a>

## ライセンス

ChatGPT と Skydive は OpenAI の商標です。

[MIT ライセンス](../../LICENSE) または [Apache License 2.0](../../LICENSE) のいずれかを選択できるデュアルライセンスです。Copyright skyphone contributors.

## Star 履歴

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

サポートコミュニティ：[LINUX DO](https://linux.do)

</div>
