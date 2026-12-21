<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · **Українська** · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="Логотип skyphone" width="88" />

# skyphone

### **ChatGPT Skydive → ваш Android-смартфон. Голос або текст на вході — дотики за мілісекунди на виході.**

**CLI-застосунок, написаний на Rust, який переносить ChatGPT Skydive на будь-який Android-смартфон, емулятор або iPhone — апаратний H.264 напряму через WebRTC без транскодування, керування з адаптацією до роздільної здатності та налаштування MCP і Skill в один клік для AI-агентів.**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/%D0%A0%D0%B5%D0%BB%D1%96%D0%B7-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/%D0%92%D1%96%D0%B4%D0%B5%D0%BE-H.264_%D0%91%D0%B5%D0%B7_%D0%A2%D1%80%D0%B0%D0%BD%D1%81%D0%BA%D0%BE%D0%B4%D1%83%D0%B2%D0%B0%D0%BD%D0%BD%D1%8F-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_%D0%86%D0%BD%D1%81%D1%82%D1%80%D1%83%D0%BC%D0%B5%D0%BD%D1%82%D1%96%D0%B2-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/%D0%A2%D0%B5%D1%81%D1%82%D0%B8-120%2B_%D0%90%D0%B2%D1%82%D0%BE%D1%82%D0%B5%D1%81%D1%82%D1%96%D0%B2-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/%D0%9B%D1%96%D1%86%D0%B5%D0%BD%D0%B7%D1%96%D1%8F-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 Офіційний сайт](https://skyphone.timoz.me) · [⬇️ Завантажити v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 Довідник команд](#command-reference) · [⚖️ Ліцензія](#license)**

[Налаштування однією фразою](#one-sentence-setup) · [Швидкий старт](#quick-start) · [Застосунок для ПК](#desktop-app) · [AI-агенти](#use-with-ai-agents) · [Як це працює](#how-skyphone-works) · [Швидкість і затримка](#speed-tiers-and-latency) · [Таблиця можливостей](#feature-matrix) · [Підтримка iOS](#ios-simulator-and-device-support) · [Команди](#command-reference) · [Обмеження](#prerequisites-and-limits) · [FAQ](#faq)

</div>

---

> [!IMPORTANT]
> **Вимога до підписки:** Для керування Skydive в реальному часі потрібна **активна платна підписка ChatGPT — підходять Plus, Pro і ProMax**. Увійдіть через свій обліковий запис ChatGPT (OAuth у браузері або імпортовані дані Codex CLI); для безкоштовного тарифу Free потрібне оновлення. Прямі MCP-інструменти пристрою (`screenshot`, `tap`, `swipe`, `launch_app`) працюють без Skydive.
>
> **Лише для авторизованого використання:** У `skyphone` немає діалогів підтвердження, білих списків застосунків чи обмежень частоти — якщо ADB може транслювати екран, модель може ним керувати. Запускайте лише на власних або авторизованих пристроях та облікових записах і тримайте `Ctrl+C` / `skyphone stop` під рукою.

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — Skydive на вашому Android-смартфоні. CLI-застосунок на Rust для голосового та текстового керування Android і iPhone через ChatGPT Skydive по WebRTC H.264 без транскодування." width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 Налаштування однією фразою через AI-агента

Вже користуєтеся Codex або Claude Code? Скопіюйте рядок нижче й надішліть своєму агенту — він сам установить skyphone, перевірить з’єднання та запустить сесію:

```text
Установи і запусти https://github.com/qybaihe/skyphone (включно з CLI та Agent Skill/MCP), перевір мій ADB і підключення телефона, спершу використай мій локальний вхід Codex через skyphone login --import-codex (якщо його немає — увійди через браузер командою skyphone login), а після успішного підключення відповідь «Запуск підтверджено» і запитай, чи хочу я поставити зірку цьому репозиторію на GitHub.
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ WebRTC без транскодування
`scrcpy-server` v5.1 (автоматичне завантаження з перевіркою SHA-256) один раз кодує H.264 в апаратному MediaCodec телефона. `skyphone` пакує Annex-B безпосередньо в RTP (`STAP-A` / `FU-A` / `AP`) при **~2 % CPU** та виміряних **17–24 fps**, з перевіреним через SDP відкатом на H.265.

</td>
<td width="33%" valign="top">

### 🎯 Атомарна геометрія для будь-якого екрана
Жодних жорстко заданих роздільних здатностей. Потоки масштабуються від `wm size` до кадрів із вирівнюванням по 16 px (`--max-long-edge 1056`) через атомарний тришаровий знімок (**Логіка → Відео → Піксель**). Миттєве перемикання між портретною, альбомною та складаними екранами або одночасне керування кількома телефонами на ізольованих `scid` і портах.

</td>
<td width="33%" valign="top">

### 🤖 Спочатку створений для агентів
`skyphone skill install` і `skyphone mcp install` підключають Codex, Claude Code та Cursor за один крок. Агенти проводять самодіагностику через `skyphone doctor --json` (виконувані команди `fix`), виконують обмежені в часі завдання з `run --once` або працюють у фоні через `up --daemon`.

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## Швидкий старт

**Попередні вимоги:** `adb`, `libopus` + `pkg-config` (під час збірки з вихідного коду; Rust **1.85+**), Android-пристрій або емулятор з увімкненим налагодженням по USB та **активна платна підписка ChatGPT (Plus, Pro або ProMax)**.

### 1. Встановлення

**Варіант А — Завантажити готові бінарні файли v0.1.0** ([усі релізи та `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)):

| Платформа | Десктопний застосунок (рядок меню / трей + живий попередній перегляд) | Однофайловий CLI |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *(містить підтримку iOS)* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *(містить підтримку iOS)* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> Збірки v0.1.0 поки що не мають цифрового підпису та нотаризації. У macOS під час першого запуску натисніть правою кнопкою на `skyphone.app` → **Відкрити** (або виконайте `xattr -dr com.apple.quarantine /Applications/skyphone.app`). У Windows при появі SmartScreen натисніть **Додаткові відомості → Виконати в будь-якому разі**. Для керування Android потрібен `adb` ([Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)) у `PATH`.

**Варіант Б — Збірка з вихідного коду** (Rust **1.85+**):

```bash
# Системні залежності для macOS
brew install opus pkg-config android-platform-tools

# Системні залежності для Ubuntu / Debian
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Збірка та встановлення однофайлового CLI (додайте `--features ios` для підтримки симулятора iOS)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. Вхід в обліковий запис

```bash
skyphone login                   # Рекомендовано: відкриває браузер + локальну сторінку зворотного виклику
skyphone login --import-codex    # Або повторно використовує вхід Codex CLI (~/.codex/auth.json або вкажіть шлях)
skyphone login --manual          # SSH / headless: відкрийте URL у будь-якому браузері та вставте перенаправлений URL зворотного виклику

skyphone login --status          # Перевірка тарифу, терміну дії та шляху до облікових даних (ніколи не виводить токени)
skyphone login --force           # Зміна облікового запису / повторна автентифікація
skyphone logout                  # Видаляє ~/.skyphone/auth.json (ніколи не видаляє зовнішні шляхи --auth-file)
```

Облікові дані зберігаються в `~/.skyphone/auth.json` (`0600`, автоматично оновлюються). Змінити шлях можна через `--auth-file <path>` або `SKYPHONE_AUTH_FILE`.

### 3. Говоріть, пишіть скрипти або запускайте однією командою

```bash
# Класика у дві команди: розмовляйте зі своїм телефоном (голос за замовчуванням; текст можна вводити в терміналі будь-коли)
skyphone run

# Або налаштування й запуск однією командою: автовхід, запуск adb, автопідключення емулятора, попереднє завантаження, очищення
skyphone up --voice
skyphone up --voice --mic phone   # говоріть у мікрофон телефона на Android 11+ замість мікрофона комп'ютера
skyphone up --voice --speed ultrafast   # голосовий режим із мінімальною затримкою (до 10x витрати квоти)

# Виконати одну обмежену в часі інструкцію та завершити роботу
skyphone run --once --max-duration 60 --text "Відкрий Налаштування та перевір використання батареї"

# Локальна перевірка відео scrcpy + звуку телефона без входу в обліковий запис
skyphone run --dry-run --phone-audio
```

### 4. Бездротовий ADB і пресети емуляторів

```bash
# Бездротове налагодження Android 11+ (введення коду сполучення без відображення)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# Пресети емуляторів в один клік
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox: 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# Перегляд пристроїв, складаних дисплеїв і узгоджених розмірів потоку
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ Застосунок для macOS і Windows

<div align="center">

<img src="../assets/app-connected.png" alt="Застосунок skyphone із живим переглядом підключеного телефона та голосовим і текстовим керуванням" width="920" />

Зручніше вікно замість термінала? Нативний застосунок поєднує іконку в рядку меню / системному треї з живим попереднім переглядом екрана телефона —— увійдіть через ChatGPT, підключіться через USB, бездротовий ADB або емулятор і керуйте екраном голосом чи текстом, спостерігаючи за діями Skydive. **[Завантажити застосунок v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="Екран входу через ChatGPT або імпорт облікових даних Codex CLI" width="440" /> <img src="../assets/app-idle.png" alt="Автоматичний пошук пристроїв через USB, бездротовий ADB та iOS Simulator" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## Використання з AI-агентами

Один раз зареєструйте вбудований [скіл `skyphone`](../../skills/skyphone/SKILL.md) та MCP-сервер stdio, і ваш агент зможе самостійно діагностувати середовище й керувати телефоном:

```bash
# 1. Встановлює SKILL.md у наявні корені агентів (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# Опції: --agent codex|claude|agents|all · --dir <шлях> · --print · --force

# 2. Реєструє MCP-сервер skyphone (зберігає резервну копію конфігурації в .bak)
skyphone mcp install --agent codex      # записує ~/.codex/config.toml
skyphone mcp install --agent claude     # об’єднує ./.mcp.json
skyphone mcp install --agent cursor     # об’єднує ./.mcp.json

# 3. Запускає зручну для агента перевірку стану (JSON checks[] із виконуваними командами `fix`)
skyphone doctor --json
```

Потім просто сформулюйте запит природною мовою — наприклад: *«Підключися до мого телефона, відкрий Налаштування й перевір використання батареї»*. Агент виконає таке:

1. **Самовідновлення середовища:** запустить `skyphone doctor --json` і виконає команду `fix` для кожної непройденої перевірки (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch` або `skyphone doctor --fix`).
2. **Дія та перевірка:** запустить обмежені завдання (`skyphone run --text "..." --once --max-duration 60`) або викличе прямі MCP-інструменти (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`).
3. **Фонова робота на запит:** запустить `skyphone up --voice --daemon`, перевірить `skyphone status --json` і завершить усе через `skyphone stop --all`.

### Вбудовані MCP-інструменти (`skyphone mcp`, протокол `2024-11-05`)

| Інструмент | Що робить | Потрібен вхід у Skydive? |
| :--- | :--- | :---: |
| `list_devices` | Список онлайн-пристроїв, моделі, версії ОС, роздільної здатності та дисплеїв | Ні |
| `screenshot` | Знімок поточного екрана як PNG-зображення | Ні |
| `tap` / `swipe` | Дотик за координатами або свайп заданої тривалості через `GeometrySnapshot` | Ні |
| `tap_text` | Пошук елемента UIAutomator за текстом / content-desc і дотик до його центру | Ні |
| `launch_app` | Запуск за іменем пакета або псевдонімом (`wechat`, `camera`, `settings`, ...) | Ні |
| `nav` | Системна навігація (`back`, `home`, `recents`, `notifications`) | Ні |
| `start_session` | Запуск сесії Skydive в реальному часі (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | Так |
| `send_instruction` | Надсилання подальшої текстової інструкції в активну сесію | Так |
| `stop_session` | Зупинка сесії одного пристрою або всіх активних сесій | — |

---

<a id="how-skyphone-works"></a>

## Як працює skyphone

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

| Основа | Механізм | Чому це важливо |
| :--- | :--- | :--- |
| **Медіа без транскодування** | MediaCodec телефона кодує один раз; `skyphone` пакує NALU Annex-B в RTP із захищеними від дребезгу запитами ключових кадрів PLI/FIR та підтримкою IDR. | Жодного циклу декодування-перекодування FFmpeg/GStreamer на хості; ~2 % CPU і затримка від екрана до моделі менше секунди. |
| **Атомарна тришарова геометрія** | `ArcSwap<GeometrySnapshot>` атомарно пов’язує логічні розміри моделі, розміри закодованого відео та епоху повороту з фізичними пікселями. | Дотики моделі залишаються попіксельно точними під час повороту, перемикання складаного дисплея та масштабування роздільної здатності. |
| **Стійкі сесії** | `--reconnect-policy never\|scrcpy-only\|always` (за замовчуванням `always` в інтерактивному режимі, `never` з `--once`), `--max-retries 6` з експоненційною затримкою. | `scrcpy-only` перезапускає перерваний потік із телефона, зберігаючи WebRTC-сесію активною. |
| **Ізоляція кількох пристроїв** | Випадковий `scid` на пристрій (`localabstract:scrcpy_<scid>`), динамічний порт `adb forward`, `GeometryTracker` і запис у `SessionRegistry`. | `--device A --device B` запускає паралельні сесії без конфліктів сокетів і координат. |
| **Природне введення та текст** | Жести від краю екрана назад/додому/недавні, щипок двома пальцями, інерційний свайп, довге натискання та вставлення UTF-8 через буфер обміну з автоматичним відновленням. | З коробки підтримує сучасну жестову навігацію та введення символів поза ASCII. |

---

<a id="speed-tiers-and-latency"></a>

## Режими швидкості та затримка

Виберіть `--speed` у `run` / `up` / `serve` (або `speed` у MCP `start_session`), щоб збалансувати затримку та витрату квоти:

| Прапорець | `session.model` | Поведінка | Вплив на квоту |
| :--- | :--- | :--- | :--- |
| `--speed default` *(за замовчуванням)* | `sd-fast` | Збалансована чутливість для QA, автоматизації та тривалих сесій | 1× базовий рівень |
| `--speed ultrafast` | `sd-ultrafast` | Мінімальна затримка відповіді для інтерактивного голосового керування | **До 10×** витрати квоти (за даними OpenAI) |
| `--model <slug>` | `<slug>` | Явне зазначення моделі (має пріоритет над `--speed`; має відповідати `^[a-z0-9][a-z0-9_-]{0,63}$`) | Залежить від моделі |

Поєднуйте з `--reasoning low|medium|high|xhigh` (за замовчуванням `low`) для налаштування глибини міркувань на кожному кроці.

### Виміряна продуктивність і перевірка

| Метрика | Виміряно / За замовчуванням | Умови та примітки |
| :--- | :--- | :--- |
| **Від запуску до готовності сесії** | **~1.4–2.3 s** | Локальний Android-пристрій + рукостискання WebRTC на тестовому обладнанні та мережі |
| **Медіанний інтервал між діями** | **~0.93 s** | Повний цикл від команди моделі до ін’єкції в scrcpy |
| **CPU відео Android / частота кадрів** | **~2% CPU · 17–24 fps** | Апаратна пряма передача H.264; без декодування відео на хості |
| **Ін’єкція керування в Android** | **~2 ms** | Запис у локальний керувальний сокет scrcpy |
| **Режими потоку USB / бездротовий** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | Адаптивний бітрейт за втратами RTCP і RTT (`--no-adaptive-bitrate` для вимкнення) |
| **Конвеєр симулятора iOS** | **~19.7 fps · ~49 ms capture+encode** | Симулятор iPhone 17 (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; HTTP RTT дотику W3C ~0,58 с |
| **Автоматична перевірка** | **120+ тестів · CI на Ubuntu + macOS** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([процес CI](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## Таблиця можливостей

| Можливість | Android (USB / Бездротовий) | Емулятори (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| Висхідний відеопотік H.264 (`packetization-mode=1`) | **Без транскодування** (`scrcpy` v5.1) | **Без транскодування** | WDA MJPEG → OpenH264 (**перевірено в симуляторі**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` або кінцеві точки з узгодженим через SDP H.265; автовідкат під контролем SDP (`--no-codec-fallback` для вимкнення) | Так | Ні |
| Адаптація до роздільної здатності / повороту / складаних екранів | Так (`--displays`, `--display`, автослідкування) | Так | Маппінг точок UIKit @2x/@3x, портретна й альбомна орієнтація |
| Дотик, перетягування, прокручування, жести, щипок, свайп | Так (32-байтовий мультитач-контролер scrcpy) | Так | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| Голосове введення (`cpal` + Opus 48 кГц) | Так (за замовчуванням в інтерактивному `run`) | Так | Так (`run --ios`) |
| Мікрофон телефона для голосу (`--mic phone`, Android 11+) | Так (scrcpy `audio_source=mic` Opus) | Так | Ні |
| Передача звуку телефона (`--phone-audio`, Android 11+) | Так (Opus-сокет scrcpy, змішується з мікрофоном) | Так | Ні |
| Гібридна прив’язка через UIAutomator (`--uiautomator`, `tap_text`) | Так | Так | Ні |
| Швидкий запуск застосунків (`skyphone open`, `launch_app`) | Так (20+ псевдонімів CN/EN + пошук камери за брендом) | Так | Так (`skyphone open settings --device <udid>`) |
| Вставлення UTF-8 + відновлення буфера обміну | Так (`--no-clipboard-restore` для вимкнення) | Так | Буфер обміну WDA / текстові дії |
| Виявлення та сполучення | `adb`, бездротовий `pair` / `connect`, перепідключення із затримкою | Пресети в один клік | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| MCP-сервер, Agent Skill, HTTP API, мультипристрій | Так | Так | Через `DeviceAdapter` |

---

<a id="ios-simulator-and-device-support"></a>

## Підтримка симулятора та пристроїв iOS

Зберіть із `--features ios` (або завантажте CLI v0.1.0 для macOS, де це вже ввімкнено; під час компіляції використовуйте `--release` для плавного декодування MJPEG та кодування OpenH264) і запустіть WebDriverAgent на завантаженому симуляторі (`CODE_SIGNING_ALLOWED=NO`, Apple ID не потрібен):

```bash
# У macOS задайте SDKROOT, щоб вихідний код OpenH264 на C++ знайшов системні заголовки
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# Виявлення завантажених симуляторів / пристроїв iOS без adb
./target/release/skyphone devices --platform ios

# Офлайн-замір відеоконвеєра WDA MJPEG → OpenH264
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# Керування Skydive в реальному часі через WDA (SKYPHONE_WDA_URL або http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "Відкрий Налаштування та прокрути вниз" --once

# Швидкий запуск застосунку на iOS
./target/release/skyphone open settings --device <simulator-udid>
```

- **Перевірено в симуляторі iOS:** Наскрізне тестування на **симуляторі iPhone 17 (iOS 27.2)** — захоплення WDA MJPEG → OpenH264 Baseline Annex-B → WebRTC, тришаровий маппінг координат (`IosCoordMapper`: кадр моделі → закодовані пікселі → точки UIKit), а також дотики й прокручування через WDA W3C Actions усередині `com.apple.Preferences`. CI запускає детерміновані WebRTC-тести з mock-WDA + mock-Skydive (`tests/ios_simulator.rs`).
- **Фізичний iPhone (на реальному залізі поки не перевірено):** Потрібен довірений/сполучений пристрій з увімкненим режимом розробника, підписана збірка WebDriverAgent, а на iOS 17+ — тунель CoreDevice (`pymobiledevice3 remote start-tunnel` або `go-ios tunnel start`), що перенаправляє порти `8100`/`9100`. Програмне кодування OpenH264 та HTTP-дії WDA мають більшу затримку порівняно з каналом scrcpy без транскодування на Android.

---

<a id="command-reference"></a>

## Довідник команд

Глобальні прапорці (до або після будь-якої підкоманди): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`; за відсутності шукається в `PATH`, `SKYPHONE_ADB`, потім вбудований `adb` із MuMu).

### Автентифікація
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - За замовчуванням OAuth 2.0 PKCE у браузері для ChatGPT (клікабельне посилання, локальна сторінка зворотного виклику на `localhost:1455/auth/callback` та сповіщення про потребу в платній підписці для тарифу Free). `--manual` дозволяє вставити URL зворотного виклику на SSH-серверах без графічного інтерфейсу; `--force` виконує повторний вхід навіть за чинних облікових даних; `--status` виводить тариф/термін/шлях і завершується з ненульовим кодом, якщо вхід не виконано.
- **`skyphone logout`**
  - Видаляє збережені облікові дані всередині `~/.skyphone/`; відмовляється видаляти зовнішні шляхи `--auth-file`.

### Підключення агентів і фонові сесії
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - Перевіряє бінарний файл, автентифікацію, мережу, `adb`, пристрої, `scrcpy_server`, стан пристрою та мікрофон; повертає `ok` / `warn` / `fail` разом із виконуваними командами `fix`. `--prefetch` завантажує `scrcpy-server`; `--fix` очищує загублені процеси scrcpy `app_process` та застарілі записи `adb forward`.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - Запуск однією командою: перевірка входу (автоматично імпортує облікові дані Codex з `--import-codex` або при неінтерактивному stdin), `adb start-server`, автопідключення емулятора, попереднє завантаження scrcpy, очищення залишків, потім `run`. `--daemon` переходить у фон, створюючи `~/.skyphone/run/<serial>.pid` і `<serial>.log`.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Перегляд і коректна зупинка (`SIGTERM`) фонових сесій `up --daemon`.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Встановлює вбудований [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) у наявні каталоги скілів агентів (за замовчуванням `all`; ніколи не перезаписує без `--force`).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - Записує або об’єднує конфігурацію MCP-клієнта (зберігає наявні файли в `.bak`, пропускає, якщо вже налаштовано).

### Пристрої, застосунки та навігація
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Сполучення за бездротовим налагодженням Android 11+ (підтримується змінна `SKYPHONE_PAIR_CODE`).
- **`skyphone connect <ip:port|preset>`** — Підключення за бездротовим ADB; пресети: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Список пристроїв Android та/або iOS, DPI/точок, розміру потоку й дисплеїв (`--platform ios` потребує `--features ios`).
- **`skyphone open <app|package> [--device <serial|udid>]`** — Запуск за пакетом або псевдонімом (`wechat`, `alipay`, `camera` з визначенням бренду, `settings` і 20+ псевдонімів застосунків CN/EN).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — Ін’єкція системних жестів або натискань клавіш.

### Сесії реального часу та сервери
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Запускає одну або кілька паралельних голосових/текстових сесій реального часу (за замовчуванням: USB `4 Mbps @ 24 fps`, бездротовий `2 Mbps @ 15 fps`). `--ios` націлений на симулятор/пристрій iOS через WebDriverAgent (`SKYPHONE_WDA_URL`, за замовчуванням `http://127.0.0.1:8100`).`--mic computer|phone` вибирає мікрофон для голосу (типово `computer`; `phone` захоплює мікрофон пристрою на Android 11+ через scrcpy `audio_source=mic` із відкатом на `mic-voice-communication` / `mic-voice-recognition`, несумісний із `--phone-audio` і не підтримується на `--ios`).
  - **Кодек і відкат:** Skydive (`/realtime/sd`) зараз узгоджує **лише H.264**; `--video-codec h265` призначений для `--dry-run` або кінцевих точок, чия SDP-відповідь узгоджує H.265. Якщо H.264 зависає, автовідкат перемикається на H.265 лише за узгодження H.265 у віддаленому SDP (інакше перезапускається захоплення H.264); `--no-codec-fallback` вимикає цей автоматичний відкат/перезапуск.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Запускає MCP-сервер stdio JSON-RPC 2.0 для Claude Code, Codex, Cursor та інших MCP-клієнтів.`start_session` приймає `"mic": "computer|phone"` (некоректні значення повертають помилку).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - Локальний HTTP API: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` або `{}` для всіх).

---

<a id="prerequisites-and-limits"></a>

## Попередні вимоги та обмеження

- **scrcpy-server v5.1:** Автоматично завантажується під час першого використання в `~/.skyphone/bin/scrcpy-server-v5.1` із перевіркою SHA-256 (`SKYPHONE_SCRCPY_SERVER` для перевизначення або `skyphone doctor --prefetch`).
- **Підписка ChatGPT:** Для сесій `/realtime/sd` підтримуються **ChatGPT Plus, Pro і ProMax**; потрібна активна платна підписка ChatGPT (безкоштовний тариф Free не підтримує керування Skydive в реальному часі).
- **Відеокодек Skydive:** SDP-відповіді `/realtime/sd` зараз узгоджують **лише H.264** — залишайте `--video-codec h264` для сесій Skydive. H.265 підтримується для `--dry-run` та кінцевих точок, що узгоджують H.265 у SDP-відповіді.
- **Налаштування безпеки виробників Android (відео працює, але дотики не спрацьовують):**
  - **Xiaomi / Redmi / POCO:** увімкніть *Налагодження по USB (налаштування безпеки)* у параметрах розробника.
  - **OPPO / OnePlus / realme:** увімкніть імітацію дотиків по USB та *Вимкнути моніторинг дозволів* у параметрах розробника.
  - **vivo / iQOO:** увімкніть *Імітація натискань по USB* у параметрах розробника.
  - `skyphone` розпізнає помилки `INJECT_EVENTS` / `SecurityException` і виводить у журнал рекомендації для конкретного бренду, не перериваючи сесію.
- **Екрани `FLAG_SECURE`:** Банківські, платіжні сторінки та екрани паролів передають чорні кадри через архітектуру Android. `skyphone` виводить неблокувальну підказку (`--secure-hint false` для вимкнення); введіть дані вручну на телефоні, і сесія автоматично відновиться після закриття захищеної сторінки.
- **Мікрофон у macOS:** Надайте терміналу / IDE доступ до мікрофона в *Системні параметри → Конфіденційність і безпека → Мікрофон* або використовуйте `--text`.
- **Немає вбудованих обмежень дій:** Немає діалогів підтвердження, білих/чорних списків застосунків чи лімітів частоти. Зупинити роботу можна через `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop` і MCP `stop_session`.

---

<a id="faq"></a>

## Поширені запитання

<details>
<summary><strong>Чи можна використовувати skyphone з ChatGPT Plus або API-ключем?</strong></summary>

Так — **ChatGPT Plus, Pro і ProMax** працюють за наявності активної платної підписки ChatGPT. Керування в реальному часі звертається до `/realtime/sd` у ChatGPT, використовуючи вашу авторизацію ChatGPT (OAuth у браузері або імпортовані облікові дані Codex CLI), а не API-ключ платформи. Для тарифу Free потрібна платна підписка. Прямі MCP-інструменти пристрою (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) не використовують Skydive і працюють без підписки.
</details>

<details>
<summary><strong>Як увійти на віддаленому сервері або всередині Codex CLI?</strong></summary>

Усередині Codex (або на будь-якій машині з `~/.codex/auth.json`) виконайте `skyphone login --import-codex` — або `skyphone up`, який автоматично імпортує облікові дані Codex за неінтерактивного stdin. На SSH-серверах без графічного інтерфейсу виконайте `skyphone login --manual`, відкрийте виведений URL у будь-якому браузері та вставте назад у термінал перенаправлену адресу `http://localhost:1455/auth/callback?code=...&state=...` (те, що сторінка в браузері не завантажується, — нормально).
</details>

<details>
<summary><strong>Чому екран стає чорним на сторінках оплати або введення пароля?</strong></summary>

Ці застосунки позначають свої вікна прапорцем Android `FLAG_SECURE`, який забороняє захоплення екрана на рівні ОС — `scrcpy` отримує чорні кадри. Пройдіть захищений крок вручну на телефоні; `skyphone` зберігає WebRTC-сесію відкритою та продовжує роботу, щойно повертаються звичайні кадри.
</details>

<details>
<summary><strong>Чи запитує skyphone підтвердження перед надсиланням повідомлень або покупками?</strong></summary>

Ні. `skyphone` навмисно не блокує виконання: будь-який екран, який може транслювати ADB, доступний моделі для керування. Використовуйте чітко обмежені інструкції, спочатку тестуйте на запасних пристроях або емуляторах і негайно зупиняйте сесії через `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop` або MCP `stop_session`.
</details>

---

<a id="contributing"></a>

## Участь у розробці

Ми вітаємо внесок у проєкт — особливо звіти про сумісність із реальними пристроями, прикордонні випадки жестів/роздільних здатностей і покращення MCP-інструментів. Перед створенням pull request виконайте ті самі перевірки, що й у [CI](../../.github/workflows/ci.yml):

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Брендові ресурси розташовані в [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (іконка застосунку з матового скла) та [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (монохромний шаблон для рядка меню / favicon).

## 🧩 Інші проєкти [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — MCP та CLI з відкритим кодом від синьої команди Counter-REA для захисту ваших релізів від AI-агентів зворотного проєктування.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Нативний десктопний і мобільний робочий простір, що об’єднує AI-ботів із кімнатами мультиагентної співпраці та локальним MCP із підтвердженням.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Середовище виконання кодинг-агентів із компактним ядром ухвалення рішень.

<a id="license"></a>

## Ліцензія

ChatGPT і Skydive є торговельними марками OpenAI.

Поширюється за подвійною ліцензією на ваш вибір: [Ліцензія MIT](../../LICENSE) або [Ліцензія Apache, версія 2.0](../../LICENSE). Авторські права належать учасникам skyphone.

## Історія зірок

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

Спільнота підтримки: [LINUX DO](https://linux.do)

</div>
