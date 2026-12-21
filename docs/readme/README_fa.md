<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · **فارسی** · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="نشان‌واره skyphone" width="88" />

# skyphone

### **ChatGPT Skydive ← گوشی اندروید شما. ورودی صدا یا متن، لمس در کسری از ثانیه.**

**برنامه CLI نوشته‌شده با Rust که ChatGPT Skydive را به هر گوشی اندروید، شبیه‌ساز یا iPhone می‌آورد — H.264 رمزگذاری‌شده سخت‌افزاری مستقیماً روی WebRTC بدون بازرمزگذاری، کنترل تطبیقی با وضوح تصویر و راه‌اندازی یک‌کلیکی MCP و Skill برای ایجنت‌های هوش مصنوعی.**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/%D9%86%D8%B3%D8%AE%D9%87-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/%D9%88%DB%8C%D8%AF%DB%8C%D9%88-H.264_%D8%A8%D8%AF%D9%88%D9%86_%D8%A8%D8%A7%D8%B2%D8%B1%D9%85%D8%B2%DA%AF%D8%B0%D8%A7%D8%B1%DB%8C-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_%D8%A7%D8%A8%D8%B2%D8%A7%D8%B1-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/%D8%A2%D8%B2%D9%85%D9%88%D9%86%E2%80%8C%D9%87%D8%A7-120%2B_%D8%AE%D9%88%D8%AF%DA%A9%D8%A7%D8%B1-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/%D9%85%D8%AC%D9%88%D8%B2-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 وب‌سایت رسمی](https://skyphone.timoz.me) · [⬇️ دانلود v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 مرجع دستورات](#command-reference) · [⚖️ مجوز](#license)**

[راه‌اندازی با یک جمله](#one-sentence-setup) · [شروع سریع](#quick-start) · [اپلیکیشن دسکتاپ](#desktop-app) · [ایجنت‌های هوش مصنوعی](#use-with-ai-agents) · [نحوه کار](#how-skyphone-works) · [سرعت و تأخیر](#speed-tiers-and-latency) · [ماتریس قابلیت‌ها](#feature-matrix) · [پشتیبانی iOS](#ios-simulator-and-device-support) · [دستورات](#command-reference) · [محدودیت‌ها](#prerequisites-and-limits) · [پرسش‌های متداول](#faq)

</div>

---

> [!IMPORTANT]
> **نیازمندی اشتراک:** کنترل بلادرنگ Skydive به **اشتراک پولی فعال ChatGPT — پشتیبانی از Plus، Pro و ProMax** نیاز دارد. با حساب ChatGPT خود وارد شوید (OAuth مرورگر یا اطلاعات واردشده Codex CLI)؛ حساب‌های رایگان Free برای نشست‌های بلادرنگ به ارتقا نیاز دارند. ابزارهای مستقیم MCP دستگاه (`screenshot`، `tap`، `swipe`، `launch_app`) بدون Skydive کار می‌کنند.
>
> **فقط برای استفاده مجاز:** `skyphone` هیچ پیام تأیید، فهرست سفید برنامه یا محدودیت نرخی اضافه نمی‌کند — اگر ADB بتواند صفحه را بازتاب دهد، مدل می‌تواند آن را کنترل کند. آن را فقط روی دستگاه‌ها و حساب‌های متعلق به خود یا مجاز اجرا کنید و همیشه `Ctrl+C` / `skyphone stop` را در دسترس داشته باشید.

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — Skydive روی گوشی اندروید شما. برنامه CLI نوشته‌شده با Rust که کنترل صوتی و متنی ChatGPT Skydive را از طریق WebRTC با H.264 بدون بازرمزگذاری به اندروید و iPhone می‌آورد." width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 راه‌اندازی با یک جمله توسط ایجنت هوش مصنوعی

از Codex یا Claude Code استفاده می‌کنید؟ تک‌خط زیر را کپی کرده و برای ایجنت خود بفرستید تا نصب، بررسی اتصال و اجرا را خودکار انجام دهد:

```text
مخزن https://github.com/qybaihe/skyphone را راه‌اندازی و اجرا کن (شامل نصب CLI و Agent Skill/MCP)، اتصال ADB و گوشی من را بررسی کن، ابتدا از ورود محلی Codex من با skyphone login --import-codex استفاده کن (اگر نبود با skyphone login از طریق مرورگر وارد شو) و پس از اتصال موفق پاسخ بده «شروع تأیید شد» و بپرس آیا می‌خواهم به این مخزن در GitHub ستاره بدهم.
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ WebRTC بدون بازرمزگذاری
`scrcpy-server` v5.1 (دانلود خودکار با تأیید SHA-256) ویدیوی H.264 را تنها یک‌بار در MediaCodec سخت‌افزاری گوشی رمزگذاری می‌کند. `skyphone` جریان Annex-B را مستقیماً در بسته‌های RTP (`STAP-A` / `FU-A` / `AP`) با مصرف **~۲٪ پردازنده** و نرخ اندازه‌گیری‌شده **۱۷–۲۴ فریم بر ثانیه** بسته‌بندی می‌کند و از جایگزینی H.265 با تأیید SDP پشتیبانی می‌کند.

</td>
<td width="33%" valign="top">

### 🎯 هندسه اتمی برای هر صفحه‌نمایش
هیچ وضوح ثابتی در کد نوشته نشده است. جریان‌ها از `wm size` به فریم‌های ترازشده بر ۱۶ پیکسل (`--max-long-edge 1056`) از طریق یک اسنپ‌شات اتمی سه‌لایه (**منطقی ← ویدیو ← پیکسل**) مقیاس می‌شوند. میان حالت عمودی، افقی و نمایشگرهای تاشو به‌صورت زنده جابه‌جا شوید یا چند گوشی را هم‌زمان با شناسه‌های `scid` و درگاه‌های مجزا کنترل کنید.

</td>
<td width="33%" valign="top">

### 🤖 ذاتاً ساخته‌شده برای ایجنت‌ها
دستورهای `skyphone skill install` و `skyphone mcp install` ابزارهای Codex، Claude Code و Cursor را در یک گام متصل می‌کنند. ایجنت‌ها با `skyphone doctor --json` (همراه با دستورهای قابل‌اجرا `fix`) عیب‌یابی خودکار انجام می‌دهند، با `run --once` کارهای محدود را اجرا می‌کنند یا با `up --daemon` در پس‌زمینه فعال می‌مانند.

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## شروع سریع

**پیش‌نیازها:** `adb`، `libopus` + `pkg-config` (هنگام ساخت از سورس؛ Rust **1.85+**)، یک دستگاه یا شبیه‌ساز اندروید با اشکال‌زدایی USB فعال، و **اشتراک پولی فعال ChatGPT (Plus، Pro یا ProMax)**.

### ۱. نصب

**گزینه الف — دانلود فایل‌های باینری آماده v0.1.0** ([همه نسخه‌ها و `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)):

| پلتفرم | برنامه دسکتاپ (نوار منو / سینی سیستم + پیش‌نمایش زنده) | CLI تک‌فایلی |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *(شامل پشتیبانی iOS)* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *(شامل پشتیبانی iOS)* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> بیلدهای v0.1.0 هنوز امضای کد یا تأییدیه اپل  نشده‌اند. در macOS هنگام اولین اجرا روی `skyphone.app` راست‌کلیک کرده و **Open** را بزنید (یا `xattr -dr com.apple.quarantine /Applications/skyphone.app` را اجرا کنید). در Windows در صورت ظاهر شدن SmartScreen روی **More info ← Run anyway** کلیک کنید. کنترل اندروید به `adb` ([Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)) در `PATH` نیاز دارد.

**گزینه ب — ساخت از سورس‌کد** (Rust **1.85+**):

```bash
# وابستگی‌های سیستمی macOS
brew install opus pkg-config android-platform-tools

# وابستگی‌های سیستمی Ubuntu / Debian
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# ساخت و نصب CLI تک‌فایلی (برای پشتیبانی شبیه‌ساز iOS گزینه `--features ios` را اضافه کنید)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### ۲. ورود به حساب

```bash
skyphone login                   # پیشنهادی: باز کردن مرورگر + صفحه بازگشت محلی روی localhost
skyphone login --import-codex    # یا استفاده مجدد از ورود Codex CLI (~/.codex/auth.json یا ارسال یک مسیر)
skyphone login --manual          # SSH / بدون رابط گرافیکی: نشانی را در هر مرورگری باز کنید و نشانی بازگشتی هدایت‌شده را جای‌گذاری کنید

skyphone login --status          # بررسی اشتراک، تاریخ انقضا و مسیر اطلاعات احراز هویت (هرگز توکن‌ها را چاپ نمی‌کند)
skyphone login --force           # تغییر حساب / احراز هویت مجدد
skyphone logout                  # حذف ~/.skyphone/auth.json (هرگز مسیرهای خارجی --auth-file را حذف نمی‌کند)
```

اطلاعات احراز هویت در `~/.skyphone/auth.json` (با دسترسی `0600` و تمدید خودکار) ذخیره می‌شود. با `--auth-file <path>` یا `SKYPHONE_AUTH_FILE` قابل تغییر است.

### ۳. گفتگو، اسکریپت‌نویسی یا اجرا در یک گام

```bash
# روش کلاسیک دو دستوری: با گوشی‌تان صحبت کنید (پیش‌فرض صوتی؛ هر زمان می‌توانید در ترمینال تایپ کنید)
skyphone run

# یا راه‌اندازی و اجرا با یک دستور: ورود خودکار، شروع adb، اتصال خودکار شبیه‌ساز، پیش‌بارگیری و پاک‌سازی
skyphone up --voice
skyphone up --voice --mic phone   # به‌جای میکروفون رایانه، در میکروفون گوشی Android 11+ صحبت کنید
skyphone up --voice --speed ultrafast   # سطح صوتی با کمترین تأخیر (تا ۱۰ برابر مصرف سهمیه)

# اجرای یک دستور محدودزمانی و خروج خودکار پس از اتمام
skyphone run --once --max-duration 60 --text "تنظیمات را باز کن و مصرف باتری را بررسی کن"

# بررسی محلی ویدیوی scrcpy + صدای گوشی بدون ورود به حساب
skyphone run --dry-run --phone-audio
```

### ۴. ADB بی‌سیم و پیش‌تنظیم‌های شبیه‌ساز

```bash
# اشکال‌زدایی بی‌سیم Android 11+ (کد جفت‌سازی بدون نمایش دریافت می‌شود)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# پیش‌تنظیم‌های یک‌کلیکی شبیه‌سازها
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox: 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# بررسی دستگاه‌ها، نمایشگرهای تاشو و اندازه‌های جریان توافق‌شده
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ اپلیکیشن دسکتاپ (macOS و Windows)

<div align="center">

<img src="../assets/app-connected.png" alt="اپلیکیشن skyphone با پیش‌نمایش زنده گوشی متصل و کنترل صوتی و متنی" width="920" />

پنجره تصویری را به ترمینال ترجیح می‌دهید؟ اپلیکیشن بومی آیکون نوار منو / سینی سیستم را با پیش‌نمایش زنده صفحه گوشی ترکیب می‌کند —— با ChatGPT وارد شوید، از طریق USB، ADB بی‌سیم یا شبیه‌ساز متصل شوید و با صدا یا متن ببینید چگونه Skydive صفحه گوشی شما را کنترل می‌کند. **[دانلود اپلیکیشن دسکتاپ v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="صفحه ورود با ChatGPT یا وارد کردن اطلاعات احراز هویت از Codex CLI" width="440" /> <img src="../assets/app-idle.png" alt="جستجوی خودکار دستگاه‌های USB، ADB بی‌سیم و iOS Simulator" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## استفاده با ایجنت‌های هوش مصنوعی

یک‌بار [مهارت `skyphone`](../../skills/skyphone/SKILL.md) همراه و سرور MCP مبتنی بر stdio را ثبت کنید تا ایجنت برنامه‌نویسی شما گوشی را به‌طور مستقل عیب‌یابی و کنترل کند:

```bash
# ۱. نصب SKILL.md در ریشه‌های موجود ایجنت‌ها (~/.codex، ~/.claude، ~/.agents)
skyphone skill install
# گزینه‌ها: --agent codex|claude|agents|all · --dir <مسیر> · --print · --force

# ۲. ثبت سرور MCP skyphone (از پیکربندی فعلی نسخه پشتیبان .bak می‌گیرد)
skyphone mcp install --agent codex      # نوشتن در ~/.codex/config.toml
skyphone mcp install --agent claude     # ادغام در ./.mcp.json
skyphone mcp install --agent cursor     # ادغام در ./.mcp.json

# ۳. اجرای بررسی سلامت مناسب ایجنت (JSON checks[] همراه با دستورهای قابل‌اجرا `fix`)
skyphone doctor --json
```

سپس به زبان طبیعی از ایجنت بخواهید — مثلاً *«به گوشی من وصل شو و برای بررسی مصرف باتری، تنظیمات را باز کن»*. ایجنت این کارها را انجام می‌دهد:

1. **ترمیم خودکار محیط:** دستور `skyphone doctor --json` را اجرا کرده و فرمان `fix` هر بررسی ناموفق را اجرا می‌کند (`skyphone login --import-codex`، `skyphone connect mumu`، `skyphone doctor --prefetch` یا `skyphone doctor --fix`).
2. **اقدام و راستی‌آزمایی:** وظایف محدود را اجرا می‌کند (`skyphone run --text "..." --once --max-duration 60`) یا مستقیماً ابزارهای MCP را فرامی‌خواند (`list_devices` ← `screenshot` ← `tap_text` / `tap` / `swipe` / `launch_app`).
3. **ماندن در پس‌زمینه در صورت درخواست:** دستور `skyphone up --voice --daemon` را اجرا کرده، وضعیت را با `skyphone status --json` بررسی و با `skyphone stop --all` پاک‌سازی می‌کند.

### ابزارهای MCP همراه (`skyphone mcp`، پروتکل `2024-11-05`)

| ابزار | عملکرد | نیاز به ورود Skydive؟ |
| :--- | :--- | :---: |
| `list_devices` | فهرست دستگاه‌های آنلاین، مدل، نسخه سیستم‌عامل، وضوح و نمایشگرها | خیر |
| `screenshot` | ثبت تصویر صفحه فعلی به‌صورت PNG | خیر |
| `tap` / `swipe` | لمس مختصاتی یا کشیدن زمان‌دار نگاشت‌شده از طریق `GeometrySnapshot` | خیر |
| `tap_text` | یافتن عنصر UIAutomator با متن / content-desc و لمس مرکز آن | خیر |
| `launch_app` | اجرای برنامه با نام بسته یا نام مستعار (`wechat`، `camera`، `settings`، ...) | خیر |
| `nav` | پیمایش سیستمی (`back`، `home`، `recents`، `notifications`) | خیر |
| `start_session` | شروع نشست بلادرنگ Skydive (`serial`، `text`، `voice`، `uiautomator`، `phone_audio`، `max_duration`، `speed`، `model`) | بله |
| `send_instruction` | ارسال دستور متنی بعدی به نشست در حال اجرا | بله |
| `stop_session` | توقف نشست یک دستگاه یا همه نشست‌های فعال | — |

---

<a id="how-skyphone-works"></a>

## skyphone چگونه کار می‌کند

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

| ستون اصلی | سازوکار | چرا اهمیت دارد |
| :--- | :--- | :--- |
| **رسانه بدون بازرمزگذاری** | MediaCodec گوشی یک‌بار رمزگذاری می‌کند؛ `skyphone` واحدهای NALU نوع Annex-B را با بازنشانی فریم کلیدی PLI/FIR ضدجهش و نگه‌داشت IDR به RTP تبدیل می‌کند. | بدون حلقه رمزگشایی-رمزگذاری مجدد FFmpeg/GStreamer روی میزبان؛ ~۲٪ پردازنده و تأخیر زیر یک ثانیه از صفحه تا مدل. |
| **هندسه اتمی سه‌لایه** | `ArcSwap<GeometrySnapshot>` ابعاد منطقی مدل، ابعاد ویدیوی رمزگذاری‌شده و نسل چرخش را به‌صورت اتمی به پیکسل‌های فیزیکی متصل می‌کند. | لمس‌های مدل هنگام چرخش، تعویض صفحه تاشو و تغییر مقیاس وضوح، دقیق در سطح پیکسل باقی می‌مانند. |
| **نشست‌های مقاوم در برابر قطعی** | `--reconnect-policy never\|scrcpy-only\|always` (پیش‌فرض `always` در حالت تعاملی، `never` با `--once`) و `--max-retries 6` با عقب‌نشینی نمایی. | `scrcpy-only` جریان قطع‌شده گوشی را دوباره راه می‌اندازد در حالی که نشست WebRTC زنده می‌ماند. |
| **جداسازی چنددستگاهی** | شناسه `scid` تصادفی برای هر دستگاه (`localabstract:scrcpy_<scid>`)، درگاه پویا `adb forward`، `GeometryTracker` و ورودی `SessionRegistry`. | `--device A --device B` نشست‌های هم‌زمان را بدون تداخل سوکت یا مختصات اجرا می‌کند. |
| **ورودی و متن طبیعی** | ژست‌های لبه برای بازگشت/خانه/برنامه‌های اخیر، زوم دو انگشتی، کشیدن سریع با اینرسی، لمس طولانی و چسباندن UTF-8 از کلیپ‌بورد با بازیابی خودکار آن. | پیمایش ژستی مدرن و پیام‌رسانی با نویسه‌های غیر ASCII را بدون تنظیم اضافی مدیریت می‌کند. |

---

<a id="speed-tiers-and-latency"></a>

## سطوح سرعت و تأخیر

برای موازنه میان تأخیر و سهمیه، گزینه `--speed` را در `run` / `up` / `serve` (یا `speed` در `start_session` از MCP) انتخاب کنید:

| پرچم | `session.model` | رفتار | اثر بر سهمیه |
| :--- | :--- | :--- | :--- |
| `--speed default` *(پیش‌فرض)* | `sd-fast` | پاسخ‌دهی متعادل برای تضمین کیفیت، خودکارسازی و نشست‌های طولانی | ۱× پایه |
| `--speed ultrafast` | `sd-ultrafast` | کمترین تأخیر پاسخ برای کنترل صوتی تعاملی | مصرف سهمیه **تا ۱۰ برابر** (طبق OpenAI) |
| `--model <slug>` | `<slug>` | تعیین صریح مدل (بر `--speed` اولویت دارد؛ باید با `^[a-z0-9][a-z0-9_-]{0,63}$` مطابقت کند) | بستگی به مدل دارد |

برای تنظیم عمق استدلال هر گام، آن را با `--reasoning low|medium|high|xhigh` (پیش‌فرض `low`) ترکیب کنید.

### کارایی اندازه‌گیری‌شده و راستی‌آزمایی

| شاخص | اندازه‌گیری‌شده / پیش‌فرض | دامنه و توضیحات |
| :--- | :--- | :--- |
| **از شروع تا آماده‌شدن نشست** | **~1.4–2.3 s** | دستگاه اندروید محلی + دست‌دادن WebRTC روی سخت‌افزار/شبکه آزمایش‌شده |
| **میانه فاصله هر اقدام** | **~0.93 s** | چرخه کامل از فرمان مدل تا تزریق در scrcpy |
| **پردازنده ویدیوی اندروید / نرخ فریم** | **~2% CPU · 17–24 fps** | عبور مستقیم H.264 سخت‌افزاری؛ بدون رمزگشایی ویدیو در میزبان |
| **تزریق فرمان کنترل اندروید** | **~2 ms** | نوشتن در سوکت کنترل محلی scrcpy |
| **سطوح جریان USB / بی‌سیم** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | نرخ بیت تطبیقی بر پایه اتلاف RTCP و RTT (`--no-adaptive-bitrate` برای غیرفعال‌سازی) |
| **خط لوله شبیه‌ساز iOS** | **~19.7 fps · ~49 ms capture+encode** | شبیه‌ساز iPhone 17 (`480×1056 @ 2 Mbps`، `--release`)، WDA MJPEG ← OpenH264؛ زمان رفت‌وبرگشت HTTP لمس W3C حدود ۰٫۵۸ ثانیه |
| **راستی‌آزمایی خودکار** | **بیش از ۱۲۰ آزمون · CI در Ubuntu + macOS** | `cargo fmt`، `cargo clippy -D warnings`، `cargo test` ([گردش‌کار](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## ماتریس قابلیت‌ها

| قابلیت | اندروید (USB / بی‌سیم) | شبیه‌سازها (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| ارسال ویدیوی H.264 (`packetization-mode=1`) | **بدون بازرمزگذاری** (`scrcpy` v5.1) | **بدون بازرمزگذاری** | WDA MJPEG ← OpenH264 (**تأییدشده در شبیه‌ساز**) |
| H.265 / HEVC (`--video-codec h265`، `--no-codec-fallback`) | `--dry-run` یا نقاط پایانی دارای توافق H.265 در SDP؛ جایگزینی خودکار مشروط به SDP (`--no-codec-fallback` برای غیرفعال‌سازی) | بله | خیر |
| تطبیق وضوح / چرخش / صفحه تاشو | بله (`--displays`، `--display`، دنبال‌کردن خودکار) | بله | نگاشت نقاط UIKit با @2x/@3x، عمودی و افقی |
| لمس، کشیدن، پیمایش، ژست‌ها، زوم دو انگشتی، پرتاب سریع | بله (کنترل چندنشانگره ۳۲ بایتی scrcpy) | بله | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| ورودی صوتی (`cpal` + Opus 48 kHz) | بله (پیش‌فرض در `run` تعاملی) | بله | بله (`run --ios`) |
| ورودی میکروفون گوشی (`--mic phone`، Android 11+) | بله (scrcpy `audio_source=mic` Opus) | بله | خیر |
| ارسال صدای گوشی (`--phone-audio`، Android 11+) | بله (سوکت Opus در scrcpy، میکس‌شده با میکروفون) | بله | خیر |
| زمینه‌یابی ترکیبی UIAutomator (`--uiautomator`، `tap_text`) | بله | بله | خیر |
| اجرای سریع برنامه (`skyphone open`، `launch_app`) | بله (بیش از ۲۰ نام مستعار چینی/انگلیسی + تشخیص دوربین بر اساس برند) | بله | بله (`skyphone open settings --device <udid>`) |
| چسباندن UTF-8 + بازیابی کلیپ‌بورد | بله (`--no-clipboard-restore` برای انصراف) | بله | کلیپ‌بورد WDA / اقدامات متنی |
| کشف و جفت‌سازی | `adb`، `pair` / `connect` بی‌سیم، اتصال مجدد با عقب‌نشینی | پیش‌تنظیم‌های یک‌کلیکی | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| سرور MCP، Agent Skill، HTTP API، چنددستگاهی | بله | بله | از طریق `DeviceAdapter` |

---

<a id="ios-simulator-and-device-support"></a>

## پشتیبانی از شبیه‌ساز و دستگاه‌های iOS

با `--features ios` بیلد بگیرید (یا CLI مخصوص macOS نسخه v0.1.0 را دانلود کنید که این قابلیت را دارد؛ هنگام کامپایل از `--release` برای رمزگشایی روان MJPEG و رمزگذاری OpenH264 استفاده کنید) و WebDriverAgent را روی شبیه‌ساز روشن اجرا کنید (`CODE_SIGNING_ALLOWED=NO`، بدون نیاز به Apple ID):

```bash
# در macOS متغیر SDKROOT را تنظیم کنید تا سورس‌های C++ در OpenH264 هدرهای سیستم را پیدا کنند
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# کشف شبیه‌سازها / دستگاه‌های روشن iOS بدون نیاز به adb
./target/release/skyphone devices --platform ios

# سنجش آفلاین خط لوله ویدیوی WDA MJPEG ← OpenH264
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# کنترل بلادرنگ Skydive از طریق WDA (SKYPHONE_WDA_URL یا http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "تنظیمات را باز کن و به پایین اسکرول کن" --once

# اجرای سریع برنامه در iOS
./target/release/skyphone open settings --device <simulator-udid>
```

- **تأییدشده در شبیه‌ساز iOS:** به‌صورت سرتاسری روی **شبیه‌ساز iPhone 17 (iOS 27.2)** آزمایش شده است — دریافت WDA MJPEG ← OpenH264 Baseline Annex-B ← WebRTC، نگاشت مختصات سه‌لایه (`IosCoordMapper`: فریم مدل ← پیکسل‌های رمزگذاری‌شده ← نقاط UIKit)، و لمس و پیمایش با WDA W3C Actions درون `com.apple.Preferences`. CI تست‌های قطعی WebRTC با WDA شبیه‌سازی‌شده + Skydive شبیه‌سازی‌شده را اجرا می‌کند (`tests/ios_simulator.rs`).
- **آیفون فیزیکی (هنوز روی سخت‌افزار واقعی تأیید نشده):** به دستگاه مورد اعتماد/جفت‌شده با حالت توسعه‌دهنده فعال، نسخه امضاشده WebDriverAgent و در iOS 17+ به تونل CoreDevice (`pymobiledevice3 remote start-tunnel` یا `go-ios tunnel start`) برای هدایت درگاه‌های `8100`/`9100` نیاز دارد. رمزگذاری نرم‌افزاری OpenH264 و اقدامات HTTP در WDA نسبت به کانال بدون بازرمزگذاری scrcpy در اندروید تأخیر بیشتری دارند.

---

<a id="command-reference"></a>

## مرجع دستورات

پرچم‌های سراسری (قبل یا بعد از هر زیردستور): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`) و `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`؛ به ترتیب در `PATH`، `SKYPHONE_ADB` و سپس `adb` همراه MuMu جست‌وجو می‌کند).

### احراز هویت
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - به‌طور پیش‌فرض OAuth 2.0 PKCE مرورگر با ChatGPT (نشانی قابل‌کلیک، صفحه بازگشت محلی روی `localhost:1455/auth/callback` و اعلان نیاز به اشتراک پولی برای حساب‌های Free). `--manual` نشانی بازگشت را روی میزبان‌های SSH/بدون رابط گرافیکی دریافت می‌کند؛ `--force` حتی با اطلاعات معتبر دوباره وارد می‌شود؛ `--status` اشتراک/انقضا/مسیر را چاپ کرده و در صورت عدم ورود با کد غیرصفر خارج می‌شود.
- **`skyphone logout`**
  - اطلاعات احراز هویت ذخیره‌شده در `~/.skyphone/` را حذف می‌کند؛ از حذف مسیرهای خارجی `--auth-file` خودداری می‌کند.

### راه‌اندازی ایجنت‌ها و نشست‌های پس‌زمینه
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - فایل اجرایی، احراز هویت، شبکه، `adb`، دستگاه‌ها، `scrcpy_server`، وضعیت دستگاه و میکروفون را بررسی کرده و `ok` / `warn` / `fail` به همراه دستورهای قابل‌اجرا `fix` برمی‌گرداند. `--prefetch` فایل `scrcpy-server` را دانلود می‌کند؛ `--fix` فرایندهای سرگردان `app_process` متعلق به scrcpy و ورودی‌های کهنه `adb forward` را پاک می‌کند.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - راه‌اندازی با یک دستور: بررسی ورود (واردسازی خودکار اطلاعات Codex با `--import-codex` یا stdin غیرتعاملی)، `adb start-server`، اتصال خودکار شبیه‌ساز، پیش‌بارگیری scrcpy، پاک‌سازی باقی‌مانده‌ها و سپس `run`. `--daemon` در پس‌زمینه جدا شده و در `~/.skyphone/run/<serial>.pid` و `<serial>.log` می‌نویسد.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - بررسی و توقف ایمن (`SIGTERM`) نشست‌های پس‌زمینه `up --daemon`.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - نصب [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) همراه در پوشه‌های مهارت ایجنت‌های موجود (پیش‌فرض `all`؛ بدون `--force` هرگز بازنویسی نمی‌کند).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - نوشتن یا ادغام پیکربندی کلاینت MCP (از فایل‌های موجود نسخه پشتیبان `.bak` می‌گیرد و در صورت تنظیم بودن رد می‌شود).

### دستگاه‌ها، برنامه‌ها و پیمایش
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — جفت‌سازی اشکال‌زدایی بی‌سیم Android 11+ (پشتیبانی از متغیر محیطی `SKYPHONE_PAIR_CODE`).
- **`skyphone connect <ip:port|preset>`** — اتصال ADB بی‌سیم؛ پیش‌تنظیم‌ها: `mumu`، `ldplayer`، `nox`، `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — فهرست دستگاه‌های اندروید و/یا iOS، DPI/نقاط، اندازه جریان و نمایشگرها (`--platform ios` نیازمند `--features ios` است).
- **`skyphone open <app|package> [--device <serial|udid>]`** — اجرا با نام بسته یا نام مستعار (`wechat`، `alipay`، `camera` با تشخیص برند، `settings` و بیش از ۲۰ نام مستعار برنامه چینی/انگلیسی).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — تزریق ژست‌های سیستمی یا رویدادهای کلید.

### نشست‌های بلادرنگ و سرورها
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - آغاز یک یا چند نشست صوتی/متنی بلادرنگ هم‌زمان (پیش‌فرض‌ها: USB `4 Mbps @ 24 fps`، بی‌سیم `2 Mbps @ 15 fps`). `--ios` شبیه‌ساز/دستگاه iOS را از طریق WebDriverAgent هدف می‌گیرد (`SKYPHONE_WDA_URL`، پیش‌فرض `http://127.0.0.1:8100`).`--mic computer|phone` میکروفون صوتی را انتخاب می‌کند (پیش‌فرض `computer`؛ `phone` میکروفون دستگاه Android 11+ را از طریق scrcpy `audio_source=mic` ضبط می‌کند و در صورت نیاز به `mic-voice-communication` / `mic-voice-recognition` برمی‌گردد؛ با `--phone-audio` سازگار نیست و در `--ios` پشتیبانی نمی‌شود).
  - **کُدِک و جایگزینی:** Skydive (`/realtime/sd`) در حال حاضر فقط **H.264** را مذاکره می‌کند؛ `--video-codec h265` برای `--dry-run` یا نقاط پایانی است که پاسخ SDP آن‌ها H.265 را مذاکره می‌کند. اگر H.264 متوقف شود، جایگزینی خودکار تنها زمانی به H.265 سوییچ می‌کند که SDP راه‌دور H.265 را مذاکره کرده باشد (در غیر این صورت دریافت H.264 از نو راه‌اندازی می‌شود)؛ `--no-codec-fallback` این جایگزینی/راه‌اندازی مجدد خودکار را غیرفعال می‌کند.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - اجرای سرور MCP مبتنی بر stdio با JSON-RPC 2.0 برای Claude Code، Codex، Cursor و دیگر کلاینت‌های MCP.`start_session` پارامتر `"mic": "computer|phone"` را می‌پذیرد (مقادیر نامعتبر خطا برمی‌گردانند).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - رابط HTTP محلی: `GET /healthz`، `GET /v1/sessions`، `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`) و `POST /stop` (`{"serial": "..."}` یا `{}` برای همه).

---

<a id="prerequisites-and-limits"></a>

## پیش‌نیازها و محدودیت‌ها

- **scrcpy-server v5.1:** در نخستین استفاده به‌طور خودکار در `~/.skyphone/bin/scrcpy-server-v5.1` با بررسی SHA-256 دانلود می‌شود (`SKYPHONE_SCRCPY_SERVER` برای تغییر مسیر، یا `skyphone doctor --prefetch`).
- **اشتراک ChatGPT:** نشست‌های `/realtime/sd` از **ChatGPT Plus، Pro و ProMax** پشتیبانی می‌کنند؛ اشتراک پولی فعال ChatGPT الزامی است (حساب‌های رایگان Free از کنترل بلادرنگ Skydive پشتیبانی نمی‌کنند).
- **کُدِک ویدیوی Skydive:** پاسخ‌های SDP در `/realtime/sd` فعلاً فقط **H.264** را مذاکره می‌کنند — برای نشست‌های Skydive گزینه `--video-codec h264` را حفظ کنید. H.265 برای `--dry-run` و نقاط پایانی دارای توافق H.265 در پاسخ SDP پشتیبانی می‌شود.
- **تنظیمات امنیتی سازندگان اندروید (ویدیو کار می‌کند اما لمس‌ها اثر ندارند):**
  - **Xiaomi / Redmi / POCO:** گزینه *تنظیمات امنیتی اشکال‌زدایی USB* را در گزینه‌های توسعه‌دهنده فعال کنید.
  - **OPPO / OnePlus / realme:** لمس شبیه‌سازی‌شده USB و *غیرفعال‌سازی پایش مجوزها* را در گزینه‌های توسعه‌دهنده فعال کنید.
  - **vivo / iQOO:** گزینه *کلیک شبیه‌سازی‌شده USB* را در گزینه‌های توسعه‌دهنده فعال کنید.
  - `skyphone` خطاهای `INJECT_EVENTS` / `SecurityException` را شناسایی کرده و بدون بستن نشست، راهنمای مربوط به برند را ثبت می‌کند.
- **صفحات `FLAG_SECURE`:** صفحات بانکی، پرداخت و رمز عبور به دلیل طراحی سیستم اندروید فریم‌های سیاه ارسال می‌کنند. `skyphone` یک راهنمای غیرمسدودکننده ثبت می‌کند (`--secure-hint false` برای خاموش‌کردن)؛ اطلاعات را دستی روی گوشی وارد کنید و نشست پس از بسته‌شدن صفحه امن به‌طور خودکار ادامه می‌یابد.
- **میکروفون macOS:** در *System Settings ← Privacy & Security ← Microphone* مجوز میکروفون را به ترمینال / IDE بدهید یا از `--text` استفاده کنید.
- **بدون محدودکننده داخلی اقدامات:** هیچ پنجره تأیید، فهرست مجاز/ممنوع برنامه‌ها یا محدودیت نرخی وجود ندارد. راه‌های توقف عبارت‌اند از `Ctrl+C` / `SIGTERM`، `skyphone stop`، HTTP `POST /stop` و MCP `stop_session`.

---

<a id="faq"></a>

## پرسش‌های متداول

<details>
<summary><strong>آیا می‌توانم skyphone را با ChatGPT Plus یا کلید API استفاده کنم؟</strong></summary>

بله — **ChatGPT Plus، Pro و ProMax** همگی با اشتراک پولی فعال ChatGPT کار می‌کنند. کنترل بلادرنگ نقطه پایانی `/realtime/sd` در ChatGPT را با استفاده از ورود ChatGPT شما (OAuth مرورگر یا اطلاعات واردشده Codex CLI) فرامی‌خواند، نه کلید API پلتفرم. حساب‌های Free برای نشست‌های Skydive به اشتراک پولی نیاز دارند. ابزارهای مستقیم MCP دستگاه (`screenshot`، `tap`، `swipe`، `tap_text`، `launch_app`، `nav`) از Skydive استفاده نمی‌کنند و بدون اشتراک کار می‌کنند.
</details>

<details>
<summary><strong>چگونه روی سرور راه‌دور یا داخل Codex CLI وارد شوم؟</strong></summary>

در Codex (یا هر دستگاهی که `~/.codex/auth.json` دارد) دستور `skyphone login --import-codex` را اجرا کنید — یا `skyphone up` که وقتی stdin غیرتعاملی است، اطلاعات Codex را خودکار وارد می‌کند. روی میزبان‌های SSH/بدون رابط گرافیکی، دستور `skyphone login --manual` را اجرا کنید، نشانی چاپ‌شده را در هر مرورگری باز کنید و نشانی هدایت‌شده `http://localhost:1455/auth/callback?code=...&state=...` را دوباره در ترمینال جای‌گذاری کنید (باز نشدن صفحه در مرورگر طبیعی است).
</details>

<details>
<summary><strong>چرا در صفحات پرداخت یا رمز عبور صفحه سیاه می‌شود؟</strong></summary>

این برنامه‌ها پنجره‌های خود را با `FLAG_SECURE` اندروید علامت‌گذاری می‌کنند که در سطح سیستم‌عامل ثبت صفحه را ممنوع می‌کند — بنابراین `scrcpy` فریم‌های سیاه دریافت می‌کند. مرحله امن را دستی روی گوشی کامل کنید؛ `skyphone` نشست WebRTC را باز نگه می‌دارد و به‌محض بازگشت فریم‌های عادی ادامه می‌دهد.
</details>

<details>
<summary><strong>آیا skyphone پیش از ارسال پیام یا انجام خرید تأیید می‌گیرد؟</strong></summary>

خیر. `skyphone` عمداً غیرمسدودکننده طراحی شده است: هر صفحه‌ای که ADB بتواند بازتاب دهد، مدل می‌تواند کنترل کند. از دستورهای محدود و مشخص استفاده کنید، ابتدا روی دستگاه‌های فرعی یا شبیه‌ساز آزمایش کنید و نشست‌ها را بلافاصله با `Ctrl+C`، `skyphone stop --all`، HTTP `POST /stop` یا MCP `stop_session` متوقف کنید.
</details>

---

<a id="contributing"></a>

## مشارکت در توسعه

از مشارکت شما استقبال می‌کنیم — به‌ویژه گزارش سازگاری با دستگاه‌های واقعی، موارد مرزی ژست‌ها/وضوح و بهبود ابزارهای MCP. پیش از باز کردن pull request همان بررسی‌های [CI](../../.github/workflows/ci.yml) را اجرا کنید:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

دارایی‌های برند در [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (آیکون شیشه مات برنامه) و [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (قالب تک‌رنگ نوار منو / favicon) قرار دارند.

## 🧩 پروژه‌های بیشتر از [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — ابزار متن‌باز دفاع آبی Counter-REA به‌صورت MCP و CLI که انتشارات نرم‌افزاری شما را در برابر ایجنت‌های مهندسی معکوس هوش مصنوعی محافظت می‌کند.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — محیط کاری بومی دسکتاپ و موبایل که بات‌های هوش مصنوعی را با اتاق‌های همکاری چندایجنتی و MCP محلی دارای تأییدیه یکپارچه می‌کند.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — مهار اجرایی ایجنت‌های برنامه‌نویسی با هسته قضاوت کوچک.

<a id="license"></a>

## مجوز

ChatGPT و Skydive علائم تجاری OpenAI هستند.

با مجوز دوگانه به انتخاب شما تحت [مجوز MIT](../../LICENSE) یا [مجوز Apache، نسخه 2.0](../../LICENSE) عرضه می‌شود. حق نشر متعلق به مشارکت‌کنندگان skyphone است.

## تاریخچه ستاره‌ها

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

انجمن پشتیبانی: [LINUX DO](https://linux.do)

</div>
