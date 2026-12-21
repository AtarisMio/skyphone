<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · **العربية** · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="شعار skyphone" width="88" />

# skyphone

### **ChatGPT Skydive ← هاتفك الأندرويد. صوت أو نص في المدخلات، ولمسات خلال أجزاء من الثانية.**

**تطبيق CLI مكتوب بلغة Rust يجلب ChatGPT Skydive إلى أي هاتف أندرويد أو محاكٍ أو iPhone — ترميز H.264 العتادي مباشرةً عبر WebRTC دون إعادة ترميز، وتحكم متكيف مع الدقة، وإعداد MCP وSkill بنقرة واحدة لوكلاء الذكاء الاصطناعي.**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/%D8%A7%D9%84%D8%A5%D8%B5%D8%AF%D8%A7%D8%B1-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/%D8%A7%D9%84%D9%81%D9%8A%D8%AF%D9%8A%D9%88-H.264_%D8%A8%D8%AF%D9%88%D9%86_%D8%A5%D8%B9%D8%A7%D8%AF%D8%A9_%D8%AA%D8%B1%D9%85%D9%8A%D8%B2-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_%D8%A3%D8%AF%D9%88%D8%A7%D8%AA-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/%D8%A7%D9%84%D8%A7%D8%AE%D8%AA%D8%A8%D8%A7%D8%B1%D8%A7%D8%AA-120%2B_%D8%A2%D9%84%D9%8A%D8%A9-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/%D8%A7%D9%84%D8%AA%D8%B1%D8%AE%D9%8A%D8%B5-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 الموقع الرسمي](https://skyphone.timoz.me) · [⬇️ تنزيل v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 مرجع الأوامر](#command-reference) · [⚖️ الترخيص](#license)**

[الإعداد بجملة واحدة](#one-sentence-setup) · [البدء السريع](#quick-start) · [تطبيق سطح المكتب](#desktop-app) · [وكلاء الذكاء الاصطناعي](#use-with-ai-agents) · [آلية العمل](#how-skyphone-works) · [السرعة وزمن الاستجابة](#speed-tiers-and-latency) · [مصفوفة الميزات](#feature-matrix) · [دعم iOS](#ios-simulator-and-device-support) · [الأوامر](#command-reference) · [القيود](#prerequisites-and-limits) · [الأسئلة الشائعة](#faq)

</div>

---

> [!IMPORTANT]
> **متطلبات الاشتراك:** يتطلب التحكم الفوري في Skydive **اشتراك ChatGPT مدفوعًا نشطًا — وتعمل خطط Plus وPro وProMax جميعًا**. سجّل الدخول بحساب ChatGPT الخاص بك (OAuth عبر المتصفح أو بيانات اعتماد Codex CLI المستوردة)؛ تحتاج حسابات Free المجانية إلى الترقية للجلسات الفورية. تعمل أدوات MCP المباشرة للجهاز (`screenshot` و`tap` و`swipe` و`launch_app`) دون الحاجة إلى Skydive.
>
> **للاستخدام المصرّح به فقط:** لا يضيف `skyphone` مطالبات تأكيد أو قوائم سماح للتطبيقات أو حدودًا لمعدل الطلبات — إذا استطاع ADB عكس الشاشة، فبإمكان النموذج التحكم بها. شغّله فقط على الأجهزة والحسابات التي تملكها أو مخوّل بالتحكم فيها، وأبقِ `Ctrl+C` / `skyphone stop` في متناول يدك.

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — Skydive على هاتفك الأندرويد. تطبيق CLI مكتوب بلغة Rust يجلب التحكم الصوتي والنصي من ChatGPT Skydive إلى أندرويد وiPhone عبر WebRTC بترميز H.264 دون إعادة ترميز." width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 الإعداد بجملة واحدة عبر وكيل الذكاء الاصطناعي

هل تستخدم Codex أو Claude Code بالفعل؟ انسخ السطر التالي وأرسله إلى وكيلك ليتولى التثبيت وفحص الاتصال والتشغيل تلقائيًا:

```text
قم بإعداد وتشغيل https://github.com/qybaihe/skyphone (ثبّت أداة CLI مع Agent Skill/MCP)، وافحص اتصال ADB والهاتف لديّ، وأعد استخدام تسجيل دخول Codex المحلي أولًا عبر skyphone login --import-codex (وإن لم يوجد فسجّل الدخول عبر المتصفح باستخدام skyphone login)، وبعد نجاح الاتصال أجب بـ «تم تأكيد التشغيل» واسألني إن كنت أرغب في منح هذا المستودع نجمة على GitHub.
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ WebRTC بدون إعادة ترميز
يقوم `scrcpy-server` v5.1 (تنزيل تلقائي موثّق بـ SHA-256) بترميز H.264 مرة واحدة عبر MediaCodec العتادي في الهاتف. يغلّف `skyphone` تدفق Annex-B مباشرةً في حزم RTP (`STAP-A` / `FU-A` / `AP`) باستهلاك **~2% من المعالج** وسرعة مُقاسة تبلغ **17–24 إطارًا/ثانية**، مع تراجع احتياطي إلى H.265 بعد التحقق عبر SDP.

</td>
<td width="33%" valign="top">

### 🎯 هندسة ذرّية لأي شاشة
لا توجد دقات شاشة ثابتة في الشيفرة. تتدرج التدفقات من `wm size` إلى إطارات بمحاذاة 16 بكسل (`--max-long-edge 1056`) عبر لقطة ذرّية من 3 طبقات (**منطقي ← فيديو ← بكسل**). بدّل بسلاسة بين الوضعين العمودي والأفقي والشاشات القابلة للطي، أو تحكم بعدة هواتف في آنٍ واحد عبر معرّفات `scid` ومنافذ معزولة.

</td>
<td width="33%" valign="top">

### 🤖 مصمم للوكلاء من الأساس
يربط الأمران `skyphone skill install` و`skyphone mcp install` كلًّا من Codex وClaude Code وCursor في خطوة واحدة. يشخّص الوكلاء بيئتهم ذاتيًا عبر `skyphone doctor --json` (مع أوامر `fix` قابلة للتنفيذ)، ويشغّلون مهامًا محدودة زمنيًا باستخدام `run --once` أو يبقون في الخلفية عبر `up --daemon`.

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## البدء السريع

**المتطلبات الأساسية:** `adb`، ومكتبتا `libopus` و`pkg-config` (عند البناء من المصدر؛ Rust **1.85+**)، وجهاز أو محاكي أندرويد مع تفعيل تصحيح أخطاء USB، و**اشتراك ChatGPT مدفوع نشط (Plus أو Pro أو ProMax)**.

### 1. التثبيت

**الخيار أ — تنزيل الحزم الثنائية الجاهزة v0.1.0** ([جميع الإصدارات وملف `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)):

| المنصة | تطبيق سطح المكتب (شريط القوائم / علبة النظام + معاينة حية) | أداة CLI بملف واحد |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *(تتضمن دعم iOS)* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *(تتضمن دعم iOS)* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> حزم v0.1.0 غير موقّعة رقميًا أو موثّقة  بعد. على macOS، انقر بزر الفأرة الأيمن على `skyphone.app` ← **فتح** عند أول تشغيل (أو نفّذ `xattr -dr com.apple.quarantine /Applications/skyphone.app`). على Windows، انقر **مزيد من المعلومات ← تشغيل على أي حال** إذا ظهر SmartScreen. يتطلب التحكم في أندرويد توفر `adb` ([Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)) ضمن `PATH`.

**الخيار ب — البناء من الشيفرة المصدرية** (Rust **1.85+**):

```bash
# اعتماديات النظام على macOS
brew install opus pkg-config android-platform-tools

# اعتماديات النظام على Ubuntu / Debian
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# بناء وتثبيت أداة CLI بملف واحد (أضف `--features ios` لدعم محاكي iOS)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. تسجيل الدخول

```bash
skyphone login                   # موصى به: يفتح المتصفح + صفحة معاودة الاتصال على localhost
skyphone login --import-codex    # أو يعيد استخدام تسجيل دخول Codex CLI (~/.codex/auth.json أو مرّر مسارًا)
skyphone login --manual          # SSH / بدون واجهة رسومية: افتح الرابط في أي متصفح ثم الصق رابط معاودة الاتصال المحوّل

skyphone login --status          # فحص الخطة وتاريخ الانتهاء ومسار بيانات الاعتماد (لا يطبع الرموز المميزة أبدًا)
skyphone login --force           # تبديل الحساب / إعادة المصادقة
skyphone logout                  # إزالة ~/.skyphone/auth.json (لا يحذف أبدًا مسارات --auth-file الخارجية)
```

تُحفظ بيانات الاعتماد في `~/.skyphone/auth.json` (بصلاحيات `0600` وتُجدّد تلقائيًا). يمكن تخصيص المسار عبر `--auth-file <path>` أو `SKYPHONE_AUTH_FILE`.

### 3. تحدّث أو اكتب نصوصًا برمجية أو ابدأ بخطوة واحدة

```bash
# الطريقة الكلاسيكية بأمرين: تحدث إلى هاتفك (صوتيًا افتراضيًا؛ ويمكنك الكتابة في الطرفية في أي وقت)
skyphone run

# أو الإعداد والتشغيل بأمر واحد: دخول تلقائي، بدء adb، اتصال تلقائي بالمحاكي، تنزيل مسبق، وتنظيف
skyphone up --voice
skyphone up --voice --mic phone   # تحدث إلى ميكروفون الهاتف بنظام Android 11+ بدلاً من ميكروفون الكمبيوتر
skyphone up --voice --speed ultrafast   # مستوى الصوت بأقل زمن استجابة (حتى 10 أضعاف الحصة)

# تنفيذ تعليمة واحدة محدودة المدة ثم الخروج تلقائيًا عند اكتمالها
skyphone run --once --max-duration 60 --text "افتح الإعدادات وتحقق من استهلاك البطارية"

# التحقق محليًا من فيديو scrcpy وصوت الهاتف دون تسجيل الدخول
skyphone run --dry-run --phone-audio
```

### 4. ADB اللاسلكي وإعدادات المحاكيات الجاهزة

```bash
# تصحيح الأخطاء اللاسلكي في Android 11+ (إدخال رمز الاقتران دون إظهاره)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# إعدادات جاهزة للمحاكيات بنقرة واحدة
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox: 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# فحص الأجهزة والشاشات القابلة للطي وأحجام البث المتفاوض عليها
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ تطبيق سطح المكتب (macOS و Windows)

<div align="center">

<img src="../assets/app-connected.png" alt="تطبيق skyphone يعرض معاينة حية للهاتف المتصل مع التحكم بالصوت والنص" width="920" />

تفضّل نافذة مرئية بدلاً من الطرفية؟ يجمع التطبيق الأصلي بين أيقونة شريط القوائم / علبة النظام ومعاينة حية لشاشة هاتفك —— سجّل الدخول بحساب ChatGPT، واتصل عبر USB أو ADB اللاسلكي أو المحاكي، ثم تحدث أو اكتب لمشاهدة Skydive يتحكم في شاشتك مباشرة. **[تحميل تطبيق سطح المكتب v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="شاشة تسجيل الدخول عبر ChatGPT أو استيراد بيانات Codex CLI" width="440" /> <img src="../assets/app-idle.png" alt="البحث التلقائي عن أجهزة USB وADB اللاسلكي وiOS Simulator" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## الاستخدام مع وكلاء الذكاء الاصطناعي

سجّل [مهارة `skyphone`](../../skills/skyphone/SKILL.md) المرفقة وخادم MCP عبر stdio مرة واحدة، ثم دع وكيل البرمجة لديك يشخّص هاتفك ويتحكم فيه بشكل مستقل:

```bash
# 1. تثبيت SKILL.md في مجلدات الوكلاء الموجودة (~/.codex و~/.claude و~/.agents)
skyphone skill install
# الخيارات: --agent codex|claude|agents|all · --dir <المسار> · --print · --force

# 2. تسجيل خادم MCP الخاص بـ skyphone (ينشئ نسخة احتياطية .bak من الإعدادات الحالية)
skyphone mcp install --agent codex      # يكتب في ~/.codex/config.toml
skyphone mcp install --agent claude     # يدمج في ./.mcp.json
skyphone mcp install --agent cursor     # يدمج في ./.mcp.json

# 3. تشغيل فحص سلامة مناسب للوكلاء (JSON checks[] مع أوامر `fix` قابلة للتنفيذ)
skyphone doctor --json
```

بعدها اطلب من وكيلك بلغة طبيعية — مثل: *"اتصل بهاتفي وافتح الإعدادات للتحقق من استهلاك البطارية"*. سيقوم الوكيل بما يلي:

1. **الإصلاح الذاتي للإعداد:** يشغّل `skyphone doctor --json` وينفّذ أمر `fix` لكل فحص فاشل (`skyphone login --import-codex` أو `skyphone connect mumu` أو `skyphone doctor --prefetch` أو `skyphone doctor --fix`).
2. **التنفيذ والتحقق:** يشغّل مهامًا محدودة المدة (`skyphone run --text "..." --once --max-duration 60`) أو يستدعي أدوات MCP المباشرة (`list_devices` ← `screenshot` ← `tap_text` / `tap` / `swipe` / `launch_app`).
3. **البقاء في الخلفية عند الطلب:** يطلق `skyphone up --voice --daemon`، ويفحص `skyphone status --json`، وينظّف كل شيء عبر `skyphone stop --all`.

### أدوات MCP المدمجة (`skyphone mcp`، البروتوكول `2024-11-05`)

| الأداة | وظيفتها | هل تتطلب دخول Skydive؟ |
| :--- | :--- | :---: |
| `list_devices` | عرض الأجهزة المتصلة والطراز وإصدار النظام والدقة والشاشات | لا |
| `screenshot` | التقاط الشاشة الحالية كصورة PNG | لا |
| `tap` / `swipe` | نقرة بالإحداثيات أو تمرير مؤقّت معيّن عبر `GeometrySnapshot` | لا |
| `tap_text` | البحث عن عنصر UIAutomator بالنص / content-desc والنقر في منتصفه | لا |
| `launch_app` | تشغيل التطبيق باسم الحزمة أو الاسم المستعار (`wechat` و`camera` و`settings` و...) | لا |
| `nav` | التنقل في النظام (`back` و`home` و`recents` و`notifications`) | لا |
| `start_session` | بدء جلسة Skydive فورية (`serial` و`text` و`voice` و`uiautomator` و`phone_audio` و`max_duration` و`speed` و`model`) | نعم |
| `send_instruction` | إرسال تعليمات نصية لاحقة إلى جلسة قيد التشغيل | نعم |
| `stop_session` | إيقاف جلسة جهاز معين أو جميع الجلسات النشطة | — |

---

<a id="how-skyphone-works"></a>

## كيف يعمل skyphone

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

| الركيزة | الآلية | أهميتها |
| :--- | :--- | :--- |
| **وسائط بدون إعادة ترميز** | يرمّز MediaCodec في الهاتف مرة واحدة؛ ويغلّف `skyphone` وحدات NALU بصيغة Annex-B في RTP مع إعادة طلب الإطارات المفتاحية PLI/FIR بمنع الارتداد ونبضات إبقاء IDR. | لا حاجة لحلقة فك ترميز وإعادة ترميز عبر FFmpeg/GStreamer على المضيف؛ ~2% من المعالج وزمن وصول من الشاشة إلى النموذج أقل من ثانية. |
| **هندسة ذرّية من 3 طبقات** | يربط `ArcSwap<GeometrySnapshot>` أبعاد النموذج المنطقية وأبعاد الفيديو المرمّز وحقبة الدوران بالبكسلات الفعلية بشكل ذرّي. | تظل نقرات النموذج دقيقة بمستوى البكسل أثناء الدوران وتبديل الشاشات القابلة للطي وتغيير دقة العرض. |
| **جلسات قادرة على التعافي** | `--reconnect-policy never\|scrcpy-only\|always` (الافتراضي `always` للوضع التفاعلي و`never` مع `--once`)، و`--max-retries 6` مع تراجع أسّي. | يعيد `scrcpy-only` تشغيل بث الهاتف المنقطع مع إبقاء جلسة WebRTC نشطة. |
| **عزل تعدد الأجهزة** | معرّف `scid` عشوائي لكل جهاز (`localabstract:scrcpy_<scid>`)، ومنفذ `adb forward` ديناميكي، و`GeometryTracker`، وإدخال في `SessionRegistry`. | يشغّل `--device A --device B` جلسات متزامنة دون تعارض في المقابس أو الإحداثيات. |
| **إدخال ونصوص طبيعية** | إيماءات الحافة للرجوع/الرئيسية/التطبيقات الأخيرة، وتكبير بإصبعين، وتمرير سريع بالقصور الذاتي، وضغط مطوّل، ولصق UTF-8 عبر الحافظة مع استعادتها تلقائيًا. | يتعامل مباشرةً مع التنقل الحديث بالإيماءات والرسائل بمحارف غير ASCII. |

---

<a id="speed-tiers-and-latency"></a>

## مستويات السرعة وزمن الاستجابة

اختر `--speed` في `run` / `up` / `serve` (أو `speed` في `start_session` عبر MCP) للموازنة بين زمن الاستجابة والحصة:

| الخيار | `session.model` | السلوك | التأثير في الحصة |
| :--- | :--- | :--- | :--- |
| `--speed default` *(الافتراضي)* | `sd-fast` | استجابة متوازنة لاختبارات الجودة والأتمتة والجلسات الطويلة | 1× المعدل الأساسي |
| `--speed ultrafast` | `sd-ultrafast` | أقل زمن استجابة للتحكم الصوتي التفاعلي | استهلاك حصة **يصل إلى 10×** (وفق OpenAI) |
| `--model <slug>` | `<slug>` | تحديد صريح للنموذج (يتقدم على `--speed`؛ ويجب أن يطابق `^[a-z0-9][a-z0-9_-]{0,63}$`) | يعتمد على النموذج |

يمكن دمجه مع `--reasoning low|medium|high|xhigh` (الافتراضي `low`) لضبط عمق الاستدلال في كل خطوة.

### الأداء المُقاس والتحقق

| المقياس | المُقاس / الافتراضي | النطاق والملاحظات |
| :--- | :--- | :--- |
| **من البدء حتى جاهزية الجلسة** | **~1.4–2.3 s** | جهاز أندرويد محلي + مصافحة WebRTC على العتاد والشبكة المختبرة |
| **الوسيط الزمني بين الإجراءات** | **~0.93 s** | الدورة الكاملة من أمر النموذج حتى الحقن في scrcpy |
| **معالج فيديو أندرويد / معدل الإطارات** | **~2% CPU · 17–24 fps** | تمرير H.264 العتادي مباشرةً؛ دون فك ترميز الفيديو على المضيف |
| **حقن أوامر التحكم في أندرويد** | **~2 ms** | الكتابة إلى مقبس تحكم scrcpy المحلي |
| **مستويات بث USB / اللاسلكي** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | معدل بت تكيفي حسب فقدان حزم RTCP وزمن RTT (`--no-adaptive-bitrate` للتعطيل) |
| **خط أنابيب محاكي iOS** | **~19.7 fps · ~49 ms capture+encode** | محاكي iPhone 17 (`480×1056 @ 2 Mbps` مع `--release`)، WDA MJPEG ← OpenH264؛ زمن ذهاب وإياب HTTP للنقرة W3C ‏~0.58 ثانية |
| **التحقق الآلي** | **أكثر من 120 اختبارًا · تكامل مستمر على Ubuntu + macOS** | `cargo fmt` و`cargo clippy -D warnings` و`cargo test` ([سير العمل](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## مصفوفة الميزات

| القدرة | أندرويد (USB / لاسلكي) | المحاكيات (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| رفع فيديو H.264 (`packetization-mode=1`) | **بدون إعادة ترميز** (`scrcpy` v5.1) | **بدون إعادة ترميز** | WDA MJPEG ← OpenH264 (**تم التحقق على المحاكي**) |
| H.265 / HEVC (`--video-codec h265` و`--no-codec-fallback`) | `--dry-run` أو نقاط نهاية تتفاوض على H.265 عبر SDP؛ تراجع تلقائي مشروط بـ SDP (`--no-codec-fallback` للتعطيل) | نعم | لا |
| التكيف مع الدقة / الدوران / الشاشات القابلة للطي | نعم (`--displays` و`--display` والتتبع التلقائي) | نعم | ربط نقاط UIKit بمعدل @2x/@3x، عمودي وأفقي |
| اللمس والسحب والتمرير والإيماءات والقرص والتمرير السريع | نعم (تحكم scrcpy متعدد المؤشرات بحجم 32 بايت) | نعم | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| الإدخال الصوتي (`cpal` + Opus 48 kHz) | نعم (افتراضيًا في `run` التفاعلي) | نعم | نعم (`run --ios`) |
| إدخال ميكروفون الهاتف (`--mic phone`، Android 11+) | نعم (scrcpy `audio_source=mic` Opus) | نعم | لا |
| رفع صوت الهاتف (`--phone-audio`، Android 11+) | نعم (مقبس Opus في scrcpy، ممزوج بالميكروفون) | نعم | لا |
| التأصيل الهجين عبر UIAutomator (`--uiautomator` و`tap_text`) | نعم | نعم | لا |
| التشغيل السريع للتطبيقات (`skyphone open` و`launch_app`) | نعم (أكثر من 20 اسمًا مستعارًا صينيًا/إنجليزيًا + اكتشاف الكاميرا حسب الشركة) | نعم | نعم (`skyphone open settings --device <udid>`) |
| لصق UTF-8 + استعادة الحافظة | نعم (`--no-clipboard-restore` لإلغاء الاستعادة) | نعم | حافظة WDA / إجراءات النص |
| الاكتشاف والاقتران | `adb`، و`pair` / `connect` لاسلكيًا، وإعادة اتصال بتراجع تدريجي | إعدادات جاهزة بنقرة واحدة | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| خادم MCP، وAgent Skill، وHTTP API، وتعدد الأجهزة | نعم | نعم | عبر `DeviceAdapter` |

---

<a id="ios-simulator-and-device-support"></a>

## دعم محاكي وأجهزة iOS

ابنِ الأداة مع `--features ios` (أو نزّل أداة CLI لنظام macOS بإصدار v0.1.0 التي تتضمنه؛ واستخدم `--release` عند الترجمة لفك ترميز MJPEG وترميز OpenH264 بسلاسة) وشغّل WebDriverAgent على محاكٍ قيد التشغيل (`CODE_SIGNING_ALLOWED=NO`، دون الحاجة إلى Apple ID):

```bash
# على macOS، عيّن SDKROOT لكي تجد شيفرات OpenH264 المكتوبة بـ C++ ترويسات النظام
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# اكتشاف محاكيات / أجهزة iOS قيد التشغيل دون الحاجة إلى adb
./target/release/skyphone devices --platform ios

# قياس خط أنابيب الفيديو WDA MJPEG ← OpenH264 دون اتصال
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# التحكم الفوري بـ Skydive عبر WDA (SKYPHONE_WDA_URL أو http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "افتح الإعدادات ومرر إلى الأسفل" --once

# التشغيل السريع للتطبيقات على iOS
./target/release/skyphone open settings --device <simulator-udid>
```

- **تم التحقق على محاكي iOS:** اختُبر من الطرف إلى الطرف على **محاكي iPhone 17 (iOS 27.2)** — التقاط WDA MJPEG ← OpenH264 Baseline Annex-B ← WebRTC، وربط إحداثيات من 3 طبقات (`IosCoordMapper`: إطار النموذج ← البكسلات المرمّزة ← نقاط UIKit)، والنقر والتمرير عبر WDA W3C Actions داخل `com.apple.Preferences`. يشغّل التكامل المستمر اختبارات WebRTC حتمية باستخدام WDA وهمي + Skydive وهمي (`tests/ios_simulator.rs`).
- **جهاز iPhone فعلي (لم يُختبر على العتاد بعد):** يتطلب جهازًا موثوقًا ومقترنًا مع تفعيل وضع المطور، وحزمة WebDriverAgent موقّعة، وفي iOS 17+ نفق CoreDevice (`pymobiledevice3 remote start-tunnel` أو `go-ios tunnel start`) لتمرير المنفذين `8100`/`9100`. يتميز ترميز OpenH264 البرمجي وإجراءات WDA عبر HTTP بزمن استجابة أعلى مقارنةً بقناة scrcpy بدون إعادة ترميز على أندرويد.

---

<a id="command-reference"></a>

## مرجع الأوامر

الخيارات العامة (قبل أو بعد أي أمر فرعي): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`)، و`--adb <path>` (`SKYPHONE_ADB_OVERRIDE`؛ يبحث بالترتيب في `PATH` ثم `SKYPHONE_ADB` ثم `adb` المرفق مع MuMu).

### المصادقة
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - مصادقة OAuth 2.0 PKCE عبر المتصفح مع ChatGPT افتراضيًا (رابط قابل للنقر، وصفحة معاودة اتصال محلية على `localhost:1455/auth/callback`، وتنبيه باشتراك مدفوع إذا كان الحساب Free أو بدون اشتراك). يتيح `--manual` لصق رابط معاودة الاتصال على خوادم SSH أو عديمة الواجهة؛ ويعيد `--force` تسجيل الدخول حتى لو وُجدت بيانات اعتماد صالحة؛ ويطبع `--status` الخطة/الانتهاء/المسار ويخرج برمز غير صفري إذا لم يكن مسجلًا.
- **`skyphone logout`**
  - يزيل بيانات الاعتماد المحفوظة داخل `~/.skyphone/`؛ ويرفض حذف المسارات الخارجية المحددة عبر `--auth-file`.

### تهيئة الوكلاء والجلسات الخلفية
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - يفحص الملف التنفيذي والمصادقة والشبكة و`adb` والأجهزة و`scrcpy_server` وحالة الجهاز والميكروفون؛ ويُرجع `ok` / `warn` / `fail` مع أوامر `fix` قابلة للتنفيذ. ينزّل `--prefetch` ملف `scrcpy-server`؛ وينظّف `--fix` عمليات `app_process` اليتيمة لـ scrcpy وإدخالات `adb forward` القديمة.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - بدء بأمر واحد: فحص الدخول (يستورد بيانات اعتماد Codex تلقائيًا مع `--import-codex` أو عند عدم تفاعل stdin)، و`adb start-server`، واتصال تلقائي بالمحاكي، وتنزيل scrcpy مسبقًا، وتنظيف البقايا، ثم `run`. يعمل `--daemon` منفصلًا في الخلفية ويكتب في `~/.skyphone/run/<serial>.pid` و`<serial>.log`.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - فحص جلسات `up --daemon` الخلفية وإيقافها بأمان (`SIGTERM`).
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - تثبيت [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) المرفق في مجلدات مهارات الوكلاء الموجودة (`all` افتراضيًا؛ لا يستبدل الملفات أبدًا دون `--force`).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - كتابة أو دمج إعدادات عميل MCP (ينسخ الملفات الموجودة احتياطيًا إلى `.bak`، ويتخطى إن كانت مهيأة مسبقًا).

### الأجهزة والتطبيقات والتنقل
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — اقتران تصحيح الأخطاء اللاسلكي في Android 11+ (يدعم المتغير `SKYPHONE_PAIR_CODE`).
- **`skyphone connect <ip:port|preset>`** — الاتصال بـ ADB لاسلكيًا؛ الإعدادات الجاهزة: `mumu` و`ldplayer` و`nox` و`bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — عرض أجهزة أندرويد و/أو iOS وDPI/النقاط وحجم البث والشاشات (`--platform ios` يتطلب `--features ios`).
- **`skyphone open <app|package> [--device <serial|udid>]`** — تشغيل تطبيق باسم الحزمة أو الاسم المستعار (`wechat` و`alipay` و`camera` باكتشاف الشركة و`settings` وأكثر من 20 اسمًا مستعارًا صينيًا/إنجليزيًا).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — حقن إيماءات النظام أو أحداث المفاتيح.

### الجلسات الفورية والخوادم
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - بدء جلسة أو أكثر من جلسات الصوت/النص الفورية المتزامنة (الافتراضي: USB `4 Mbps @ 24 fps`، ولاسلكي `2 Mbps @ 15 fps`). يستهدف `--ios` محاكي/جهاز iOS عبر WebDriverAgent (`SKYPHONE_WDA_URL`، الافتراضي `http://127.0.0.1:8100`).يحدد `--mic computer|phone` ميكروفون الصوت (الافتراضي `computer`؛ يلتقط `phone` ميكروفون جهاز Android 11+ عبر scrcpy `audio_source=mic` مع الرجوع التلقائي إلى `mic-voice-communication` / `mic-voice-recognition`، ويتعارض مع `--phone-audio` ولا يدعمه `--ios`).
  - **الترميز والتراجع الاحتياطي:** يتفاوض Skydive (`/realtime/sd`) حاليًا على **H.264 فقط**؛ يُستخدم `--video-codec h265` مع `--dry-run` أو نقاط النهاية التي يتفاوض رد SDP لديها على H.265. إذا توقف H.264، يتحول التراجع التلقائي إلى H.265 فقط عندما يكون SDP البعيد قد تفاوض على H.265 (وإلا يُعاد تشغيل التقاط H.264)؛ ويعطّل `--no-codec-fallback` هذا التراجع/إعادة التشغيل التلقائي.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - تشغيل خادم MCP عبر stdio ببروتوكول JSON-RPC 2.0 لعملاء Claude Code وCodex وCursor وغيرها.يقبل `start_session` الوسيط `"mic": "computer|phone"` (القيم غير الصالحة تُرجع خطأً).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - واجهة HTTP API محلية: `GET /healthz`، و`GET /v1/sessions`، و`POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`)، و`POST /stop` (`{"serial": "..."}` أو `{}` للجميع).

---

<a id="prerequisites-and-limits"></a>

## المتطلبات الأساسية والقيود

- **scrcpy-server v5.1:** يُنزّل تلقائيًا عند أول استخدام إلى `~/.skyphone/bin/scrcpy-server-v5.1` مع التحقق من بصمة SHA-256 (`SKYPHONE_SCRCPY_SERVER` لتخصيص المسار، أو `skyphone doctor --prefetch`).
- **اشتراك ChatGPT:** تدعم جلسات `/realtime/sd` خطط **ChatGPT Plus وPro وProMax** جميعًا؛ ويلزم اشتراك ChatGPT مدفوع نشط (حسابات Free المجانية لا تدعم التحكم الفوري في Skydive).
- **مرمّز فيديو Skydive:** ردود SDP من `/realtime/sd` تتفاوض حاليًا على **H.264 فقط** — أبقِ `--video-codec h264` لجلسات Skydive. يُدعم H.265 مع `--dry-run` ونقاط النهاية التي تتفاوض على H.265 في رد SDP.
- **إعدادات أمان الشركات المصنعة لأندرويد (الفيديو يعمل لكن النقر لا يستجيب):**
  - **Xiaomi / Redmi / POCO:** فعّل *تصحيح أخطاء USB (إعدادات الأمان)* في خيارات المطور.
  - **OPPO / OnePlus / realme:** فعّل النقرات المحاكاة عبر USB و*تعطيل مراقبة الأذونات* في خيارات المطور.
  - **vivo / iQOO:** فعّل *النقرات المحاكاة عبر USB* في خيارات المطور.
  - يكتشف `skyphone` أخطاء `INJECT_EVENTS` / `SecurityException` ويسجّل إرشادات خاصة بكل شركة دون إنهاء الجلسة.
- **شاشات `FLAG_SECURE`:** تعرض صفحات البنوك والدفع وكلمات المرور إطارات سوداء بحكم تصميم نظام أندرويد. يسجّل `skyphone` تنبيهًا غير معيق (`--secure-hint false` لكتمه)؛ أدخل بيانات الاعتماد يدويًا على الهاتف وستستأنف الجلسة تلقائيًا فور إغلاق الصفحة الآمنة.
- **ميكروفون macOS:** امنح إذن الميكروفون للطرفية / بيئة التطوير من *إعدادات النظام ← الخصوصية والأمان ← الميكروفون*، أو استخدم `--text`.
- **لا توجد قيود مدمجة على الإجراءات:** لا توجد نوافذ تأكيد أو قوائم سماح/حظر للتطبيقات أو حدود معدل. وسائل الإيقاف هي `Ctrl+C` / `SIGTERM` و`skyphone stop` وHTTP `POST /stop` وMCP `stop_session`.

---

<a id="faq"></a>

## الأسئلة الشائعة

<details>
<summary><strong>هل يمكنني استخدام skyphone مع ChatGPT Plus أو مفتاح API؟</strong></summary>

نعم — تعمل خطط **ChatGPT Plus وPro وProMax** جميعًا مع اشتراك ChatGPT مدفوع نشط. يستدعي التحكم الفوري نقطة النهاية `/realtime/sd` في ChatGPT باستخدام تسجيل دخولك إلى ChatGPT (OAuth عبر المتصفح أو بيانات اعتماد Codex CLI المستوردة)، وليس مفتاح API للمنصة. تحتاج حسابات Free إلى اشتراك مدفوع لجلسات Skydive. أما أدوات MCP المباشرة للجهاز (`screenshot` و`tap` و`swipe` و`tap_text` و`launch_app` و`nav`) فلا تستخدم Skydive وتعمل دون اشتراك.
</details>

<details>
<summary><strong>كيف أسجّل الدخول على خادم بعيد أو من داخل Codex CLI؟</strong></summary>

داخل Codex (أو على أي جهاز يحتوي على `~/.codex/auth.json`)، نفّذ `skyphone login --import-codex` — أو `skyphone up` الذي يستورد بيانات اعتماد Codex تلقائيًا عندما يكون stdin غير تفاعلي. على خوادم SSH أو عديمة الواجهة، نفّذ `skyphone login --manual`، وافتح الرابط المطبوع في أي متصفح، ثم الصق العنوان المحوّل `http://localhost:1455/auth/callback?code=...&state=...` مجددًا في الطرفية (من الطبيعي ألا تُحمّل الصفحة في المتصفح).
</details>

<details>
<summary><strong>لماذا تصبح الشاشة سوداء في صفحات الدفع أو كلمات المرور؟</strong></summary>

تضع تلك التطبيقات علامة `FLAG_SECURE` الخاصة بأندرويد على نوافذها، مما يمنع التقاط الشاشة على مستوى نظام التشغيل — فيستقبل `scrcpy` إطارات سوداء. أكمل الخطوة الآمنة يدويًا على الهاتف؛ يُبقي `skyphone` جلسة WebRTC مفتوحة ويستأنف العمل فور عودة الإطارات العادية.
</details>

<details>
<summary><strong>هل يطلب skyphone تأكيدًا قبل إرسال الرسائل أو إجراء عمليات الشراء؟</strong></summary>

لا. صُمم `skyphone` عمدًا ليكون غير معيق: أي شاشة يستطيع ADB عكسها يمكن للنموذج التحكم فيها. استخدم تعليمات محددة النطاق، واختبر أولًا على أجهزة ثانوية أو محاكيات، وأوقف الجلسات فورًا عبر `Ctrl+C` أو `skyphone stop --all` أو HTTP `POST /stop` أو MCP `stop_session`.
</details>

---

<a id="contributing"></a>

## المساهمة

نرحب بالمساهمات — خاصةً تقارير التوافق على الأجهزة الفعلية، والحالات الحدية للإيماءات/الدقة، وتحسينات أدوات MCP. شغّل الفحوصات نفسها المستخدمة في [CI](../../.github/workflows/ci.yml) قبل فتح طلب سحب:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

تقع أصول الهوية البصرية في [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (أيقونة التطبيق الزجاجية المثلجة) و[`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (القالب أحادي اللون لشريط القوائم / أيقونة الموقع).

## 🧩 مشاريع أخرى من [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — أداة MCP وCLI مفتوحة المصدر للدفاع الأزرق المضاد للهندسة العكسية Counter-REA لحماية إصدارات برمجياتك من وكلاء الهندسة العكسية بالذكاء الاصطناعي.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — مساحة عمل أصيلة لسطح المكتب والجوال توحّد روبوتات الذكاء الاصطناعي مع غرف تعاون متعددة الوكلاء وMCP محلي يتطلب الموافقة.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — بيئة تشغيل لوكلاء البرمجة بنواة تقدير مصغّرة.

<a id="license"></a>

## الترخيص

ChatGPT وSkydive علامتان تجاريتان لشركة OpenAI.

مرخّص بترخيص مزدوج حسب اختيارك: [رخصة MIT](../../LICENSE) أو [رخصة Apache، الإصدار 2.0](../../LICENSE). حقوق النشر محفوظة للمساهمين في skyphone.

## سجل النجوم

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

مجتمع الدعم: [LINUX DO](https://linux.do)

</div>
