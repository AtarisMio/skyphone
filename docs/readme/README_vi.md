<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · **Tiếng Việt** · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="Biểu tượng skyphone" width="88" />

# skyphone

### **ChatGPT Skydive → điện thoại Android của bạn. Nói hoặc gõ văn bản vào, chạm ra trong vài mili giây.**

**Ứng dụng CLI viết bằng Rust đưa ChatGPT Skydive lên mọi điện thoại Android, trình giả lập hoặc iPhone — H.264 mã hóa phần cứng truyền thẳng qua WebRTC không chuyển mã, điều khiển thích ứng mọi độ phân giải và thiết lập MCP &amp; Skill một chạm cho tác nhân AI.**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/B%E1%BA%A3n_ph%C3%A1t_h%C3%A0nh-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/Video-H.264_Kh%C3%B4ng_Chuy%E1%BB%83n_M%C3%A3-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_C%C3%B4ng_c%E1%BB%A5-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/Ki%E1%BB%83m_th%E1%BB%AD-120%2B_T%E1%BB%B1_%C4%91%E1%BB%99ng-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/Gi%E1%BA%A5y_ph%C3%A9p-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 Trang web chính thức](https://skyphone.timoz.me) · [⬇️ Tải v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 Tham chiếu lệnh](#command-reference) · [⚖️ Giấy phép](#license)**

[Cấu hình một câu](#one-sentence-setup) · [Bắt đầu nhanh](#quick-start) · [Ứng dụng máy tính](#desktop-app) · [Tác nhân AI](#use-with-ai-agents) · [Cách hoạt động](#how-skyphone-works) · [Tốc độ &amp; Độ trễ](#speed-tiers-and-latency) · [Ma trận tính năng](#feature-matrix) · [Hỗ trợ iOS](#ios-simulator-and-device-support) · [Lệnh](#command-reference) · [Giới hạn](#prerequisites-and-limits) · [Câu hỏi thường gặp](#faq)

</div>

---

> [!IMPORTANT]
> **Yêu cầu gói cước:** Điều khiển Skydive thời gian thực cần **đăng ký ChatGPT trả phí còn hiệu lực — Plus, Pro và ProMax đều dùng được**. Đăng nhập bằng tài khoản ChatGPT của bạn (OAuth trình duyệt hoặc thông tin Codex CLI đã nhập); tài khoản Free cần nâng cấp cho phiên thời gian thực. Các công cụ MCP trực tiếp (`screenshot`, `tap`, `swipe`, `launch_app`) hoạt động mà không cần Skydive.
>
> **Chỉ dành cho mục đích được ủy quyền:** `skyphone` không thêm hộp thoại xác nhận, danh sách cho phép ứng dụng hay giới hạn tần suất — nếu ADB có thể phản chiếu màn hình, mô hình có thể thao tác trên đó. Chỉ chạy trên thiết bị và tài khoản bạn sở hữu hoặc được phép điều khiển, và luôn giữ `Ctrl+C` / `skyphone stop` trong tầm tay.

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — Skydive trên điện thoại Android của bạn. Ứng dụng CLI viết bằng Rust đưa điều khiển giọng nói và văn bản ChatGPT Skydive lên Android và iPhone qua WebRTC H.264 không chuyển mã." width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 Cấu hình bằng một câu với tác nhân AI

Bạn đang dùng Codex hoặc Claude Code? Chỉ cần sao chép một dòng dưới đây gửi cho tác nhân để tự động cài đặt, kiểm tra kết nối và khởi chạy:

```text
Hãy cài đặt và khởi chạy https://github.com/qybaihe/skyphone (cài CLI cùng Agent Skill/MCP), kiểm tra ADB và kết nối điện thoại của tôi, ưu tiên dùng lại thông tin đăng nhập Codex trên máy qua skyphone login --import-codex trước (nếu không có thì dùng skyphone login để đăng nhập qua trình duyệt), khi kết nối thành công hãy trả lời "Đã xác nhận khởi động" và hỏi tôi có muốn tặng sao cho kho lưu trữ này trên GitHub không.
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ WebRTC Không Chuyển Mã
`scrcpy-server` v5.1 (tự động tải xuống kèm kiểm tra SHA-256) mã hóa H.264 một lần duy nhất bằng MediaCodec phần cứng của điện thoại. `skyphone` đóng gói Annex-B trực tiếp thành RTP (`STAP-A` / `FU-A` / `AP`) với mức **~2% CPU** và **17–24 fps** đo được, có dự phòng H.265 đã xác minh qua SDP.

</td>
<td width="33%" valign="top">

### 🎯 Hình Học Nguyên Tử Cho Mọi Màn Hình
Không cố định độ phân giải trong mã. Luồng video co giãn từ `wm size` sang khung hình căn chỉnh 16px (`--max-long-edge 1056`) qua ảnh chụp nguyên tử 3 lớp (**Logic → Video → Pixel**). Chuyển nóng giữa dọc, ngang và màn hình gập, hoặc điều khiển nhiều điện thoại đồng thời trên các `scid` và cổng độc lập.

</td>
<td width="33%" valign="top">

### 🤖 Sinh Ra Là Dành Cho Tác Nhân
`skyphone skill install` và `skyphone mcp install` kết nối Codex, Claude Code và Cursor trong một bước. Tác nhân tự chẩn đoán qua `skyphone doctor --json` (lệnh `fix` có thể thực thi), chạy tác vụ giới hạn thời gian bằng `run --once` hoặc chạy nền thường trú với `up --daemon`.

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## Bắt đầu nhanh

**Điều kiện tiên quyết:** `adb`, `libopus` + `pkg-config` (khi biên dịch từ mã nguồn; Rust **1.85+**), một thiết bị hoặc trình giả lập Android đã bật gỡ lỗi USB, và **đăng ký ChatGPT trả phí còn hiệu lực (Plus, Pro hoặc ProMax)**.

### 1. Cài đặt

**Cách A — Tải bản dựng sẵn v0.1.0** ([tất cả bản phát hành &amp; `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)):

| Nền tảng | Ứng dụng máy tính (thanh menu / khay hệ thống + xem trước trực tiếp) | CLI một tệp duy nhất |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *(bao gồm hỗ trợ iOS)* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *(bao gồm hỗ trợ iOS)* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> Bản dựng v0.1.0 chưa được ký mã hoặc chứng thực (notarize). Trên macOS, nhấp chuột phải vào `skyphone.app` → **Mở** ở lần chạy đầu tiên (hoặc chạy `xattr -dr com.apple.quarantine /Applications/skyphone.app`). Trên Windows, nhấp **Thông tin thêm → Vẫn chạy** nếu SmartScreen xuất hiện. Điều khiển Android yêu cầu `adb` ([Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)) trong `PATH`.

**Cách B — Biên dịch từ mã nguồn** (Rust **1.85+**):

```bash
# Thư viện hệ thống trên macOS
brew install opus pkg-config android-platform-tools

# Thư viện hệ thống trên Ubuntu / Debian
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Biên dịch & cài đặt CLI một tệp (thêm `--features ios` để hỗ trợ trình mô phỏng iOS)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. Đăng nhập

```bash
skyphone login                   # Khuyên dùng: mở trình duyệt + trang gọi lại trên localhost
skyphone login --import-codex    # Hoặc tái sử dụng đăng nhập Codex CLI (~/.codex/auth.json, hoặc truyền đường dẫn)
skyphone login --manual          # SSH / không giao diện: mở URL ở bất kỳ đâu, dán lại URL gọi lại đã chuyển hướng

skyphone login --status          # Kiểm tra gói cước, hạn dùng và đường dẫn thông tin xác thực (không bao giờ in token)
skyphone login --force           # Chuyển tài khoản / xác thực lại
skyphone logout                  # Xóa ~/.skyphone/auth.json (không bao giờ xóa đường dẫn --auth-file bên ngoài)
```

Thông tin xác thực được lưu tại `~/.skyphone/auth.json` (`0600`, tự động làm mới). Ghi đè bằng `--auth-file <path>` hoặc `SKYPHONE_AUTH_FILE`.

### 3. Trò chuyện, viết kịch bản hoặc khởi chạy một bước

```bash
# Cách cổ điển hai lệnh: nói chuyện với điện thoại (mặc định giọng nói; có thể gõ văn bản trong terminal bất cứ lúc nào)
skyphone run

# Hoặc thiết lập & chạy bằng một lệnh: tự động đăng nhập, khởi động adb, tự kết nối giả lập, tải trước, dọn dẹp
skyphone up --voice
skyphone up --voice --mic phone   # nói trực tiếp vào mic điện thoại Android 11+ thay vì mic máy tính
skyphone up --voice --speed ultrafast   # mức giọng nói độ trễ thấp nhất (tối đa 10x hạn ngạch)

# Chạy một chỉ dẫn giới hạn thời gian duy nhất rồi tự thoát khi hoàn tất
skyphone run --once --max-duration 60 --text "Mở Cài đặt và kiểm tra mức sử dụng pin"

# Kiểm tra video scrcpy + âm thanh điện thoại tại máy mà không cần đăng nhập
skyphone run --dry-run --phone-audio
```

### 4. ADB không dây & cấu hình sẵn cho trình giả lập

```bash
# Gỡ lỗi không dây Android 11+ (nhập mã ghép nối không hiển thị)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# Cấu hình sẵn một chạm cho trình giả lập
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox: 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# Kiểm tra thiết bị, màn hình gập và kích thước luồng đã thương lượng
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ Ứng dụng máy tính (macOS & Windows)

<div align="center">

<img src="../assets/app-connected.png" alt="Ứng dụng skyphone hiển thị màn hình điện thoại trực tiếp cùng điều khiển bằng giọng nói và văn bản" width="920" />

Thích cửa sổ trực quan hơn dòng lệnh? Ứng dụng gốc kết hợp biểu tượng thanh menu / khay hệ thống với màn hình xem trước điện thoại theo thời gian thực —— đăng nhập ChatGPT, kết nối qua USB, ADB không dây hoặc trình giả lập, rồi nói hoặc nhập văn bản để xem Skydive điều khiển màn hình. **[Tải ứng dụng máy tính v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="Màn hình đăng nhập với ChatGPT OAuth hoặc nhập thông tin từ Codex CLI" width="440" /> <img src="../assets/app-idle.png" alt="Ứng dụng tự động quét thiết bị USB, ADB không dây và iOS Simulator" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## Sử dụng với tác nhân AI

Đăng ký một lần [kỹ năng `skyphone`](../../skills/skyphone/SKILL.md) đi kèm và máy chủ MCP stdio, sau đó để tác nhân lập trình của bạn tự chẩn đoán và điều khiển điện thoại:

```bash
# 1. Cài SKILL.md vào các thư mục gốc tác nhân hiện có (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# Tùy chọn: --agent codex|claude|agents|all · --dir <đường_dẫn> · --print · --force

# 2. Đăng ký máy chủ MCP skyphone (sao lưu cấu hình hiện có thành .bak)
skyphone mcp install --agent codex      # ghi ~/.codex/config.toml
skyphone mcp install --agent claude     # hợp nhất ./.mcp.json
skyphone mcp install --agent cursor     # hợp nhất ./.mcp.json

# 3. Chạy kiểm tra sức khỏe thân thiện với tác nhân (JSON checks[] kèm lệnh `fix` thực thi được)
skyphone doctor --json
```

Sau đó hãy ra lệnh tự nhiên — ví dụ: *"Kết nối với điện thoại của tôi và mở Cài đặt để kiểm tra mức dùng pin"*. Tác nhân sẽ:

1. **Tự khắc phục thiết lập:** chạy `skyphone doctor --json` và thực thi lệnh `fix` của từng mục kiểm tra lỗi (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch` hoặc `skyphone doctor --fix`).
2. **Hành động & xác minh:** chạy tác vụ giới hạn (`skyphone run --text "..." --once --max-duration 60`) hoặc gọi trực tiếp công cụ MCP (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`).
3. **Chạy nền khi được yêu cầu:** khởi chạy `skyphone up --voice --daemon`, kiểm tra `skyphone status --json` và dọn dẹp bằng `skyphone stop --all`.

### Các công cụ MCP đi kèm (`skyphone mcp`, giao thức `2024-11-05`)

| Công cụ | Chức năng | Cần đăng nhập Skydive? |
| :--- | :--- | :---: |
| `list_devices` | Liệt kê thiết bị trực tuyến, model, phiên bản hệ điều hành, độ phân giải và màn hình | Không |
| `screenshot` | Chụp màn hình hiện tại thành ảnh PNG | Không |
| `tap` / `swipe` | Chạm theo tọa độ hoặc vuốt có thời lượng được ánh xạ qua `GeometrySnapshot` | Không |
| `tap_text` | Tìm phần tử UIAutomator theo văn bản / content-desc và chạm vào tâm | Không |
| `launch_app` | Khởi chạy theo tên gói hoặc bí danh (`wechat`, `camera`, `settings`, ...) | Không |
| `nav` | Điều hướng hệ thống (`back`, `home`, `recents`, `notifications`) | Không |
| `start_session` | Bắt đầu phiên Skydive thời gian thực (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | Có |
| `send_instruction` | Gửi chỉ dẫn văn bản tiếp theo vào phiên đang chạy | Có |
| `stop_session` | Dừng phiên của một thiết bị hoặc tất cả phiên đang hoạt động | — |

---

<a id="how-skyphone-works"></a>

## Cách skyphone hoạt động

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

| Trụ cột | Cơ chế | Tại sao quan trọng |
| :--- | :--- | :--- |
| **Đa phương tiện không chuyển mã** | MediaCodec của điện thoại chỉ mã hóa một lần; `skyphone` đóng gói NALU Annex-B thành RTP với yêu cầu khung khóa PLI/FIR chống rung và duy trì IDR. | Không cần vòng lặp giải mã - mã hóa lại bằng FFmpeg/GStreamer trên máy chủ; ~2% CPU và độ trễ từ màn hình tới mô hình dưới một giây. |
| **Hình học nguyên tử 3 lớp** | `ArcSwap<GeometrySnapshot>` ràng buộc nguyên tử kích thước logic của mô hình, kích thước video đã mã hóa và kỷ nguyên xoay màn hình với pixel vật lý. | Thao tác chạm của mô hình luôn chính xác từng pixel khi xoay màn hình, chuyển màn hình gập và thay đổi độ phân giải. |
| **Phiên bền bỉ** | `--reconnect-policy never\|scrcpy-only\|always` (mặc định `always` ở chế độ tương tác, `never` với `--once`), `--max-retries 6` với thời gian chờ lũy tiến. | `scrcpy-only` khởi động lại luồng điện thoại bị đứt trong khi vẫn giữ phiên WebRTC hoạt động. |
| **Cách ly đa thiết bị** | `scid` ngẫu nhiên cho từng thiết bị (`localabstract:scrcpy_<scid>`), cổng `adb forward` động, `GeometryTracker` và mục trong `SessionRegistry`. | `--device A --device B` chạy các phiên đồng thời mà không xung đột socket hay tọa độ. |
| **Thao tác & nhập liệu tự nhiên** | Vuốt cạnh để quay lại/màn hình chính/đa nhiệm, chụm hai ngón để thu phóng, vuốt nhanh có quán tính, nhấn giữ và dán UTF-8 qua bộ nhớ tạm với tự động khôi phục. | Xử lý sẵn điều hướng cử chỉ hiện đại và nhắn tin ký tự ngoài ASCII. |

---

<a id="speed-tiers-and-latency"></a>

## Mức tốc độ và độ trễ

Chọn `--speed` trên `run` / `up` / `serve` (hoặc `speed` trong `start_session` của MCP) để cân bằng giữa độ trễ và hạn ngạch:

| Cờ | `session.model` | Hành vi | Ảnh hưởng hạn ngạch |
| :--- | :--- | :--- | :--- |
| `--speed default` *(mặc định)* | `sd-fast` | Phản hồi cân bằng cho QA, tự động hóa và các phiên dài | 1× cơ bản |
| `--speed ultrafast` | `sd-ultrafast` | Độ trễ phản hồi thấp nhất cho điều khiển giọng nói tương tác | Tối đa **10×** mức dùng hạn ngạch (theo OpenAI) |
| `--model <slug>` | `<slug>` | Chỉ định rõ mô hình (ưu tiên hơn `--speed`; phải khớp `^[a-z0-9][a-z0-9_-]{0,63}$`) | Tùy thuộc mô hình |

Kết hợp với `--reasoning low|medium|high|xhigh` (mặc định `low`) để điều chỉnh mức độ suy luận mỗi bước.

### Hiệu năng đo được & xác minh

| Chỉ số | Đo được / Mặc định | Phạm vi & ghi chú |
| :--- | :--- | :--- |
| **Từ khởi động đến phiên sẵn sàng** | **~1.4–2.3 s** | Thiết bị Android cục bộ + bắt tay WebRTC trên phần cứng/mạng thử nghiệm |
| **Khoảng thời gian trung vị mỗi bước** | **~0.93 s** | Chu trình đầu cuối từ lệnh mô hình đến khi tiêm vào scrcpy |
| **CPU video Android / tốc độ khung hình** | **~2% CPU · 17–24 fps** | Truyền thẳng H.264 phần cứng; không giải mã video trên máy chủ |
| **Tiêm điều khiển Android** | **~2 ms** | Ghi vào socket điều khiển scrcpy cục bộ |
| **Mức luồng USB / không dây** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | Tốc độ bit thích ứng theo mất gói RTCP & RTT (`--no-adaptive-bitrate` để tắt) |
| **Đường ống trình mô phỏng iOS** | **~19.7 fps · ~49 ms capture+encode** | Trình mô phỏng iPhone 17 (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; RTT HTTP chạm W3C ~0,58 giây |
| **Xác minh tự động** | **120+ bài kiểm thử · CI Ubuntu + macOS** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([quy trình](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## Ma trận tính năng

| Khả năng | Android (USB / Không dây) | Trình giả lập (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| Đường lên video H.264 (`packetization-mode=1`) | **Không chuyển mã** (`scrcpy` v5.1) | **Không chuyển mã** | WDA MJPEG → OpenH264 (**đã xác minh trên mô phỏng**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` hoặc điểm cuối H.265 thương lượng qua SDP; tự động dự phòng có kiểm soát SDP (`--no-codec-fallback` để tắt) | Có | Không |
| Thích ứng độ phân giải / xoay / màn hình gập | Có (`--displays`, `--display`, tự động theo dõi) | Có | Ánh xạ điểm UIKit @2x/@3x, dọc & ngang |
| Chạm, kéo, cuộn, cử chỉ, chụm, vuốt nhanh | Có (điều khiển scrcpy đa con trỏ 32B) | Có | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| Nhập giọng nói (`cpal` + Opus 48 kHz) | Có (mặc định trong `run` tương tác) | Có | Có (`run --ios`) |
| Nhập giọng nói qua mic điện thoại (`--mic phone`, Android 11+) | Có (scrcpy `audio_source=mic` Opus) | Có | Không |
| Đường lên âm thanh điện thoại (`--phone-audio`, Android 11+) | Có (socket Opus scrcpy, trộn với micrô) | Có | Không |
| Định vị lai UIAutomator (`--uiautomator`, `tap_text`) | Có | Có | Không |
| Mở nhanh ứng dụng (`skyphone open`, `launch_app`) | Có (20+ bí danh CN/EN + dò camera theo hãng) | Có | Có (`skyphone open settings --device <udid>`) |
| Dán UTF-8 + khôi phục bộ nhớ tạm | Có (`--no-clipboard-restore` để bỏ chọn) | Có | Bộ nhớ tạm WDA / thao tác văn bản |
| Khám phá & ghép nối | `adb`, `pair` / `connect` không dây, kết nối lại có chờ | Cấu hình sẵn một chạm | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| Máy chủ MCP, Agent Skill, HTTP API, đa thiết bị | Có | Có | Qua `DeviceAdapter` |

---

<a id="ios-simulator-and-device-support"></a>

## Hỗ trợ trình mô phỏng và thiết bị iOS

Biên dịch với `--features ios` (hoặc tải CLI macOS v0.1.0 đã tích hợp sẵn; dùng `--release` khi biên dịch để giải mã MJPEG và mã hóa OpenH264 mượt mà) và chạy WebDriverAgent trên trình mô phỏng đã khởi động (`CODE_SIGNING_ALLOWED=NO`, không cần Apple ID):

```bash
# Trên macOS, đặt SDKROOT để mã nguồn C++ của OpenH264 tìm thấy header hệ thống
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# Khám phá trình mô phỏng / thiết bị iOS đã khởi động mà không cần adb
./target/release/skyphone devices --platform ios

# Đo ngoại tuyến đường ống video WDA MJPEG → OpenH264
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# Điều khiển Skydive thời gian thực qua WDA (SKYPHONE_WDA_URL hoặc http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "Mở Cài đặt và cuộn xuống dưới" --once

# Mở nhanh ứng dụng trên iOS
./target/release/skyphone open settings --device <simulator-udid>
```

- **Đã xác minh trên trình mô phỏng iOS:** Kiểm thử đầu cuối trên **trình mô phỏng iPhone 17 (iOS 27.2)** — thu WDA MJPEG → OpenH264 Baseline Annex-B → WebRTC, ánh xạ tọa độ 3 lớp (`IosCoordMapper`: khung mô hình → pixel mã hóa → điểm UIKit), và chạm/cuộn bằng WDA W3C Actions bên trong `com.apple.Preferences`. CI chạy các bài kiểm thử WebRTC tất định với WDA giả lập + Skydive giả lập (`tests/ios_simulator.rs`).
- **iPhone vật lý (chưa xác minh trên phần cứng thật):** Yêu cầu thiết bị tin cậy/đã ghép nối bật Chế độ nhà phát triển, bản dựng WebDriverAgent đã ký, và trên iOS 17+ cần đường hầm CoreDevice (`pymobiledevice3 remote start-tunnel` hoặc `go-ios tunnel start`) chuyển tiếp cổng `8100`/`9100`. Mã hóa OpenH264 bằng phần mềm và thao tác HTTP WDA có độ trễ cao hơn kênh scrcpy không chuyển mã của Android.

---

<a id="command-reference"></a>

## Tham chiếu lệnh

Cờ toàn cục (đặt trước hoặc sau bất kỳ lệnh con nào): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`; lần lượt tìm trong `PATH`, `SKYPHONE_ADB`, rồi `adb` đi kèm MuMu).

### Xác thực
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - Mặc định dùng OAuth 2.0 PKCE trên trình duyệt với ChatGPT (URL có thể nhấp, trang gọi lại cục bộ tại `localhost:1455/auth/callback` và thông báo nếu dùng gói Free hoặc chưa đăng ký trả phí). `--manual` dán URL gọi lại trên máy chủ SSH/không giao diện; `--force` đăng nhập lại kể cả khi thông tin xác thực còn hạn; `--status` in gói/hạn/đường dẫn và thoát với mã khác không nếu chưa đăng nhập.
- **`skyphone logout`**
  - Xóa thông tin xác thực đã lưu trong `~/.skyphone/`; từ chối xóa các đường dẫn `--auth-file` bên ngoài.

### Tích hợp tác nhân & phiên chạy nền
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - Kiểm tra tệp nhị phân, xác thực, mạng, `adb`, thiết bị, `scrcpy_server`, trạng thái thiết bị và micrô; trả về `ok` / `warn` / `fail` kèm lệnh `fix` thực thi được. `--prefetch` tải `scrcpy-server`; `--fix` dọn tiến trình scrcpy `app_process` sót lại và các mục `adb forward` cũ.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - Khởi động một lệnh: kiểm tra đăng nhập (tự động nhập thông tin Codex với `--import-codex` hoặc khi stdin không tương tác), `adb start-server`, tự kết nối giả lập, tải trước scrcpy, dọn tàn dư, rồi chạy `run`. `--daemon` tách chạy nền vào `~/.skyphone/run/<serial>.pid` và `<serial>.log`.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Kiểm tra và dừng nhẹ nhàng (`SIGTERM`) các phiên nền `up --daemon`.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Cài [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) đi kèm vào các thư mục kỹ năng tác nhân hiện có (mặc định `all`; không bao giờ ghi đè nếu không có `--force`).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - Ghi hoặc hợp nhất cấu hình máy khách MCP (sao lưu tệp hiện có thành `.bak`, bỏ qua nếu đã cấu hình).

### Thiết bị, ứng dụng & điều hướng
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Ghép nối gỡ lỗi không dây Android 11+ (hỗ trợ biến môi trường `SKYPHONE_PAIR_CODE`).
- **`skyphone connect <ip:port|preset>`** — Kết nối ADB không dây; cấu hình sẵn: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Liệt kê thiết bị Android và/hoặc iOS, DPI/điểm, kích thước luồng và màn hình (`--platform ios` yêu cầu `--features ios`).
- **`skyphone open <app|package> [--device <serial|udid>]`** — Mở theo gói hoặc bí danh (`wechat`, `alipay`, `camera` dò theo hãng, `settings` và 20+ bí danh ứng dụng CN/EN).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — Tiêm cử chỉ hệ thống hoặc sự kiện phím.

### Phiên thời gian thực & máy chủ
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Khởi chạy một hoặc nhiều phiên giọng nói/văn bản thời gian thực đồng thời (mặc định: USB `4 Mbps @ 24 fps`, không dây `2 Mbps @ 15 fps`). `--ios` nhắm tới trình mô phỏng/thiết bị iOS qua WebDriverAgent (`SKYPHONE_WDA_URL`, mặc định `http://127.0.0.1:8100`).`--mic computer|phone` chọn nguồn micrô giọng nói (mặc định `computer`; `phone` thu mic thiết bị Android 11+ qua scrcpy `audio_source=mic`, tự chuyển dự phòng sang `mic-voice-communication` / `mic-voice-recognition`, loại trừ với `--phone-audio` và chưa hỗ trợ trên `--ios`).
  - **Bộ mã hóa & dự phòng:** Skydive (`/realtime/sd`) hiện chỉ thương lượng **H.264**; `--video-codec h265` dành cho `--dry-run` hoặc điểm cuối có phản hồi SDP thương lượng H.265. Nếu H.264 bị treo, dự phòng tự động chỉ chuyển sang H.265 khi SDP từ xa đã thương lượng H.265 (nếu không sẽ khởi động lại thu H.264); `--no-codec-fallback` tắt cơ chế dự phòng/khởi động lại tự động này.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Chạy máy chủ MCP stdio JSON-RPC 2.0 cho Claude Code, Codex, Cursor và các máy khách MCP khác.`start_session` chấp nhận `"mic": "computer|phone"` (giá trị không hợp lệ sẽ báo lỗi).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - API HTTP cục bộ: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` hoặc `{}` cho tất cả).

---

<a id="prerequisites-and-limits"></a>

## Điều kiện tiên quyết và giới hạn

- **scrcpy-server v5.1:** Tự động tải về `~/.skyphone/bin/scrcpy-server-v5.1` ở lần dùng đầu tiên với kiểm tra SHA-256 (`SKYPHONE_SCRCPY_SERVER` để ghi đè, hoặc `skyphone doctor --prefetch`).
- **Gói ChatGPT:** **ChatGPT Plus, Pro và ProMax** đều được hỗ trợ cho các phiên `/realtime/sd`; cần đăng ký ChatGPT trả phí còn hiệu lực (tài khoản Free không hỗ trợ điều khiển Skydive thời gian thực).
- **Bộ mã hóa video Skydive:** Phản hồi SDP của `/realtime/sd` hiện chỉ thương lượng **H.264** — giữ `--video-codec h264` cho các phiên Skydive. H.265 được hỗ trợ cho `--dry-run` và các điểm cuối thương lượng H.265 trong phản hồi SDP.
- **Cài đặt bảo mật của các hãng Android (video hoạt động, chạm không có tác dụng):**
  - **Xiaomi / Redmi / POCO:** bật *Gỡ lỗi USB (Cài đặt bảo mật)* trong Tùy chọn nhà phát triển.
  - **OPPO / OnePlus / realme:** bật chạm giả lập USB và *Tắt giám sát quyền* trong Tùy chọn nhà phát triển.
  - **vivo / iQOO:** bật *Nhấp chuột giả lập USB* trong Tùy chọn nhà phát triển.
  - `skyphone` phát hiện lỗi `INJECT_EVENTS` / `SecurityException` và ghi hướng dẫn theo từng hãng mà không ngắt phiên.
- **Màn hình `FLAG_SECURE`:** Các trang ngân hàng, thanh toán và mật khẩu trả về khung đen theo thiết kế của Android. `skyphone` ghi một gợi ý không chặn (`--secure-hint false` để tắt); nhập thông tin thủ công trên điện thoại và phiên sẽ tự tiếp tục khi trang bảo mật đóng.
- **Micrô trên macOS:** Cấp quyền Micrô cho terminal / IDE trong *Cài đặt hệ thống → Quyền riêng tư & Bảo mật → Micrô*, hoặc dùng `--text`.
- **Không có cơ chế chặn hành động tích hợp:** Không có hộp thoại xác nhận, danh sách cho phép/chặn ứng dụng hay giới hạn tần suất. Các cách dừng là `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop` và MCP `stop_session`.

---

<a id="faq"></a>

## Câu hỏi thường gặp

<details>
<summary><strong>Tôi có thể dùng skyphone với ChatGPT Plus hoặc khóa API không?</strong></summary>

Có — **ChatGPT Plus, Pro và ProMax** đều hoạt động với đăng ký ChatGPT trả phí còn hiệu lực. Điều khiển thời gian thực gọi điểm cuối `/realtime/sd` của ChatGPT bằng thông tin đăng nhập ChatGPT của bạn (OAuth trình duyệt hoặc thông tin Codex CLI đã nhập), không phải khóa API nền tảng. Tài khoản Free cần đăng ký trả phí cho phiên Skydive. Các công cụ MCP trực tiếp (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) không dùng Skydive và hoạt động mà không cần gói cước.
</details>

<details>
<summary><strong>Làm sao để đăng nhập trên máy chủ từ xa hoặc trong Codex CLI?</strong></summary>

Trong Codex (hoặc bất kỳ máy nào có `~/.codex/auth.json`), chạy `skyphone login --import-codex` — hoặc `skyphone up`, lệnh này tự động nhập thông tin Codex khi stdin không tương tác. Trên máy chủ SSH/không giao diện, chạy `skyphone login --manual`, mở URL được in ra trong trình duyệt bất kỳ rồi dán địa chỉ chuyển hướng `http://localhost:1455/auth/callback?code=...&state=...` trở lại terminal (việc trang trên trình duyệt không tải được là bình thường).
</details>

<details>
<summary><strong>Tại sao màn hình bị đen trên trang thanh toán hoặc nhập mật khẩu?</strong></summary>

Các ứng dụng đó đánh dấu cửa sổ bằng `FLAG_SECURE` của Android, vốn cấm chụp màn hình ở cấp hệ điều hành — `scrcpy` nhận được khung hình đen. Hoàn tất bước bảo mật thủ công trên điện thoại; `skyphone` giữ phiên WebRTC mở và tiếp tục ngay khi khung hình bình thường trở lại.
</details>

<details>
<summary><strong>skyphone có xin xác nhận trước khi gửi tin nhắn hay mua hàng không?</strong></summary>

Không. `skyphone` cố ý thiết kế không chặn: bất kỳ màn hình nào ADB phản chiếu được đều có thể do mô hình thao tác. Hãy dùng lợi nhắc có phạm vi rõ ràng, thử trước trên thiết bị phụ hoặc trình giả lập, và dừng phiên ngay lập tức bằng `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop` hoặc MCP `stop_session`.
</details>

---

<a id="contributing"></a>

## Đóng góp

Mọi đóng góp đều được hoan nghênh — đặc biệt là báo cáo tương thích thiết bị thật, các trường hợp biên về cử chỉ/độ phân giải và cải tiến công cụ MCP. Hãy chạy các bước kiểm tra giống [CI](../../.github/workflows/ci.yml) trước khi mở pull request:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Tài nguyên thương hiệu nằm tại [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (biểu tượng ứng dụng kính mờ) và [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (mẫu đơn sắc cho thanh menu / favicon).

## 🧩 Các dự án khác của [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — MCP &amp; CLI phòng thủ xanh Counter-REA mã nguồn mở bảo vệ bản phát hành phần mềm của bạn khỏi các tác nhân dịch ngược AI.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Không gian làm việc gốc trên máy tính và di động kết hợp bot AI với phòng cộng tác đa tác nhân và MCP cục bộ có phê duyệt.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Môi trường chạy tác nhân lập trình với nhân phán đoán siêu nhỏ.

<a id="license"></a>

## Giấy phép

ChatGPT và Skydive là nhãn hiệu của OpenAI.

Phát hành theo giấy phép kép, tùy bạn lựa chọn [Giấy phép MIT](../../LICENSE) hoặc [Giấy phép Apache, Phiên bản 2.0](../../LICENSE). Bản quyền thuộc về những người đóng góp cho skyphone.

## Lịch sử sao

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

Cộng đồng hỗ trợ: [LINUX DO](https://linux.do)

</div>
