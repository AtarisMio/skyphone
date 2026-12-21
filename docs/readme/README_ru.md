<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · **Русский** · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="Логотип skyphone" width="88" />

# skyphone

### **ChatGPT Skydive → ваш Android-смартфон. Голос или текст на входе — касания за миллисекунды на выходе.**

**CLI-приложение на Rust, которое переносит ChatGPT Skydive на любой Android-смартфон, эмулятор или iPhone — аппаратный H.264 напрямую по WebRTC без транскодирования, адаптация к любому разрешению и настройка MCP и Skill в один клик для AI-агентов.**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/%D0%A0%D0%B5%D0%BB%D0%B8%D0%B7-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/%D0%92%D0%B8%D0%B4%D0%B5%D0%BE-H.264_%D0%91%D0%B5%D0%B7_%D0%A2%D1%80%D0%B0%D0%BD%D1%81%D0%BA%D0%BE%D0%B4%D0%B8%D1%80%D0%BE%D0%B2%D0%B0%D0%BD%D0%B8%D1%8F-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_%D0%98%D0%BD%D1%81%D1%82%D1%80%D1%83%D0%BC%D0%B5%D0%BD%D1%82%D0%BE%D0%B2-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/%D0%A2%D0%B5%D1%81%D1%82%D1%8B-120%2B_%D0%90%D0%B2%D1%82%D0%BE%D1%82%D0%B5%D1%81%D1%82%D0%BE%D0%B2-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/%D0%9B%D0%B8%D1%86%D0%B5%D0%BD%D0%B7%D0%B8%D1%8F-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 Официальный сайт](https://skyphone.timoz.me) · [⬇️ Скачать v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 Справочник команд](#command-reference) · [⚖️ Лицензия](#license)**

[Настройка одной фразой](#one-sentence-setup) · [Быстрый старт](#quick-start) · [Приложение для ПК](#desktop-app) · [AI-агенты](#use-with-ai-agents) · [Как это работает](#how-skyphone-works) · [Скорость и задержка](#speed-tiers-and-latency) · [Таблица возможностей](#feature-matrix) · [Поддержка iOS](#ios-simulator-and-device-support) · [Команды](#command-reference) · [Ограничения](#prerequisites-and-limits) · [FAQ](#faq)

</div>

---

> [!IMPORTANT]
> **Требование к подписке:** Для управления Skydive в реальном времени нужна **активная платная подписка ChatGPT — подходят Plus, Pro и ProMax**. Войдите через свой аккаунт ChatGPT (OAuth в браузере или импорт учётных данных Codex CLI); для бесплатного тарифа Free потребуется обновление. Прямые MCP-инструменты устройства (`screenshot`, `tap`, `swipe`, `launch_app`) работают без Skydive.
>
> **Только для авторизованного использования:** В `skyphone` нет диалогов подтверждения, белых списков приложений или ограничений частоты — если ADB может транслировать экран, модель может им управлять. Запускайте только на собственных или авторизованных устройствах и аккаунтах и держите `Ctrl+C` / `skyphone stop` под рукой.

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — Skydive на вашем Android-смартфоне. CLI-приложение на Rust для голосового и текстового управления Android и iPhone через ChatGPT Skydive по WebRTC H.264 без транскодирования." width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 Настройка одной фразой через AI-агента

Уже используете Codex или Claude Code? Скопируйте строку ниже и отправьте своему агенту — он сам установит skyphone, проверит подключение и запустит сессию:

```text
Установи и запусти https://github.com/qybaihe/skyphone (включая CLI и Agent Skill/MCP), проверь мой ADB и подключение телефона, сначала используй мой локальный вход Codex через skyphone login --import-codex (если его нет — войди через браузер командой skyphone login), а после успешного подключения ответь «Запуск подтверждён» и спроси, хочу ли я поставить звезду этому репозиторию на GitHub.
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ WebRTC без транскодирования
`scrcpy-server` v5.1 (автозагрузка с проверкой SHA-256) один раз кодирует H.264 в аппаратном MediaCodec телефона. `skyphone` упаковывает Annex-B напрямую в RTP (`STAP-A` / `FU-A` / `AP`) при **~2 % CPU** и измеренных **17–24 fps**, с проверенным по SDP откатом на H.265.

</td>
<td width="33%" valign="top">

### 🎯 Атомарная геометрия для любого экрана
Никаких жёстко заданных разрешений. Потоки масштабируются от `wm size` до кадров с выравниванием по 16 px (`--max-long-edge 1056`) через атомарный трёхслойный снимок (**Логика → Видео → Пиксель**). Мгновенное переключение между портретной, альбомной и складными экранами или одновременное управление несколькими телефонами на изолированных `scid` и портах.

</td>
<td width="33%" valign="top">

### 🤖 Изначально создан для агентов
`skyphone skill install` и `skyphone mcp install` подключают Codex, Claude Code и Cursor за один шаг. Агенты проводят самодиагностику через `skyphone doctor --json` (исполняемые команды `fix`), выполняют ограниченные по времени задачи с `run --once` или работают в фоне через `up --daemon`.

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## Быстрый старт

**Предварительные требования:** `adb`, `libopus` + `pkg-config` (при сборке из исходников; Rust **1.85+**), Android-устройство или эмулятор с включённой отладкой по USB и **активная платная подписка ChatGPT (Plus, Pro или ProMax)**.

### 1. Установка

**Вариант А — Скачать готовые бинарники v0.1.0** ([все релизы и `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)):

| Платформа | Десктопное приложение (строка меню / трей + живой предпросмотр) | Однофайловый CLI |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *(включает поддержку iOS)* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *(включает поддержку iOS)* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> Сборки v0.1.0 пока не имеют цифровой подписи и нотаризации. В macOS при первом запуске нажмите правой кнопкой на `skyphone.app` → **Открыть** (или выполните `xattr -dr com.apple.quarantine /Applications/skyphone.app`). В Windows при появлении SmartScreen нажмите **Подробнее → Выполнить в любом случае**. Для управления Android требуется `adb` ([Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)) в `PATH`.

**Вариант Б — Сборка из исходного кода** (Rust **1.85+**):

```bash
# Системные зависимости для macOS
brew install opus pkg-config android-platform-tools

# Системные зависимости для Ubuntu / Debian
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Сборка и установка однофайлового CLI (добавьте `--features ios` для поддержки симулятора iOS)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. Вход в аккаунт

```bash
skyphone login                   # Рекомендуется: открывает браузер + локальную страницу обратного вызова
skyphone login --import-codex    # Или повторно использует вход Codex CLI (~/.codex/auth.json или укажите путь)
skyphone login --manual          # SSH / headless: откройте URL в любом браузере и вставьте перенаправленный URL обратного вызова

skyphone login --status          # Проверка тарифа, срока действия и пути к учётным данным (никогда не выводит токены)
skyphone login --force           # Смена аккаунта / повторная аутентификация
skyphone logout                  # Удаляет ~/.skyphone/auth.json (никогда не удаляет внешние пути --auth-file)
```

Учётные данные сохраняются в `~/.skyphone/auth.json` (`0600`, автоматически обновляются). Переопределить путь можно через `--auth-file <path>` или `SKYPHONE_AUTH_FILE`.

### 3. Говорите, пишите скрипты или запускайте одной командой

```bash
# Классика в две команды: говорите со своим телефоном (голос по умолчанию; текст можно вводить в терминале в любой момент)
skyphone run

# Или настройка и запуск одной командой: автовход, запуск adb, автоподключение эмулятора, предзагрузка, очистка
skyphone up --voice
skyphone up --voice --mic phone   # говорите в микрофон телефона на Android 11+ вместо микрофона компьютера
skyphone up --voice --speed ultrafast   # голосовой режим с минимальной задержкой (до 10x расхода квоты)

# Выполнить одну ограниченную по времени инструкцию и завершить работу
skyphone run --once --max-duration 60 --text "Открой Настройки и проверь расход батареи"

# Локальная проверка видео scrcpy + звука телефона без входа в аккаунт
skyphone run --dry-run --phone-audio
```

### 4. Беспроводной ADB и пресеты эмуляторов

```bash
# Беспроводная отладка Android 11+ (ввод кода сопряжения без отображения)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# Пресеты эмуляторов в один клик
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox: 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# Просмотр устройств, складных дисплеев и согласованных размеров потока
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ Приложение для macOS и Windows

<div align="center">

<img src="../assets/app-connected.png" alt="Приложение skyphone с живым превью подключённого телефона, голосовым и текстовым вводом" width="920" />

Удобнее окно, чем терминал? Нативное приложение объединяет значок в строке меню / системном трее с живым превью экрана телефона —— войдите через ChatGPT, подключите устройство по USB, беспроводному ADB или в эмуляторе и управляйте экраном голосом или текстом, наблюдая за действиями Skydive. **[Скачать приложение v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="Экран входа через ChatGPT или импорт учётных данных Codex CLI" width="440" /> <img src="../assets/app-idle.png" alt="Автоматический поиск устройств по USB, беспроводному ADB и в iOS Simulator" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## Использование с AI-агентами

Один раз зарегистрируйте встроенный [скилл `skyphone`](../../skills/skyphone/SKILL.md) и MCP-сервер stdio, и ваш агент сможет самостоятельно диагностировать окружение и управлять телефоном:

```bash
# 1. Устанавливает SKILL.md в существующие корни агентов (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# Опции: --agent codex|claude|agents|all · --dir <путь> · --print · --force

# 2. Регистрирует MCP-сервер skyphone (сохраняет резервную копию конфигурации в .bak)
skyphone mcp install --agent codex      # записывает ~/.codex/config.toml
skyphone mcp install --agent claude     # объединяет ./.mcp.json
skyphone mcp install --agent cursor     # объединяет ./.mcp.json

# 3. Запускает удобную для агента проверку состояния (JSON checks[] с исполняемыми командами `fix`)
skyphone doctor --json
```

Затем просто сформулируйте запрос естественным языком — например: *«Подключись к моему телефону, открой Настройки и проверь расход батареи»*. Агент выполнит следующее:

1. **Самовосстановление окружения:** запустит `skyphone doctor --json` и выполнит команду `fix` для каждой непройденной проверки (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch` или `skyphone doctor --fix`).
2. **Действие и проверка:** запустит ограниченные задачи (`skyphone run --text "..." --once --max-duration 60`) или вызовет прямые MCP-инструменты (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`).
3. **Фоновая работа по запросу:** запустит `skyphone up --voice --daemon`, проверит `skyphone status --json` и завершит всё через `skyphone stop --all`.

### Встроенные MCP-инструменты (`skyphone mcp`, протокол `2024-11-05`)

| Инструмент | Что делает | Нужен вход в Skydive? |
| :--- | :--- | :---: |
| `list_devices` | Список онлайн-устройств, модели, версии ОС, разрешения и дисплеев | Нет |
| `screenshot` | Снимок текущего экрана в виде PNG-изображения | Нет |
| `tap` / `swipe` | Касание по координатам или свайп заданной длительности через `GeometrySnapshot` | Нет |
| `tap_text` | Поиск элемента UIAutomator по тексту / content-desc и касание его центра | Нет |
| `launch_app` | Запуск по имени пакета или псевдониму (`wechat`, `camera`, `settings`, ...) | Нет |
| `nav` | Системная навигация (`back`, `home`, `recents`, `notifications`) | Нет |
| `start_session` | Запуск сессии Skydive в реальном времени (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | Да |
| `send_instruction` | Отправка последующей текстовой инструкции в активную сессию | Да |
| `stop_session` | Остановка сессии одного устройства или всех активных сессий | — |

---

<a id="how-skyphone-works"></a>

## Как работает skyphone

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

| Основа | Механизм | Почему это важно |
| :--- | :--- | :--- |
| **Медиа без транскодирования** | MediaCodec телефона кодирует один раз; `skyphone` упаковывает NALU Annex-B в RTP с защищёнными от дребезга запросами ключевых кадров PLI/FIR и поддержкой IDR. | Никакого цикла декодирования-перекодирования FFmpeg/GStreamer на хосте; ~2 % CPU и задержка от экрана до модели менее секунды. |
| **Атомарная трёхслойная геометрия** | `ArcSwap<GeometrySnapshot>` атомарно связывает логические размеры модели, размеры закодированного видео и эпоху поворота с физическими пикселями. | Касания модели остаются пиксельно точными при повороте, переключении складного дисплея и масштабировании разрешения. |
| **Устойчивые сессии** | `--reconnect-policy never\|scrcpy-only\|always` (по умолчанию `always` в интерактивном режиме, `never` с `--once`), `--max-retries 6` с экспоненциальной задержкой. | `scrcpy-only` перезапускает оборвавшийся поток с телефона, сохраняя WebRTC-сессию активной. |
| **Изоляция нескольких устройств** | Случайный `scid` на устройство (`localabstract:scrcpy_<scid>`), динамический порт `adb forward`, `GeometryTracker` и запись в `SessionRegistry`. | `--device A --device B` запускает параллельные сессии без конфликтов сокетов и координат. |
| **Естественный ввод и текст** | Жесты от края экрана назад/домой/недавние, щипок двумя пальцами, инерционный свайп, долгое нажатие и вставка UTF-8 через буфер обмена с автоматическим восстановлением. | Из коробки поддерживает современную жестовую навигацию и ввод символов за пределами ASCII. |

---

<a id="speed-tiers-and-latency"></a>

## Режимы скорости и задержка

Выберите `--speed` в `run` / `up` / `serve` (или `speed` в MCP `start_session`), чтобы сбалансировать задержку и расход квоты:

| Флаг | `session.model` | Поведение | Влияние на квоту |
| :--- | :--- | :--- | :--- |
| `--speed default` *(по умолчанию)* | `sd-fast` | Сбалансированная отзывчивость для QA, автоматизации и длительных сессий | 1× базовый уровень |
| `--speed ultrafast` | `sd-ultrafast` | Минимальная задержка отклика для интерактивного голосового управления | **До 10×** расхода квоты (по данным OpenAI) |
| `--model <slug>` | `<slug>` | Явное указание модели (имеет приоритет над `--speed`; должно соответствовать `^[a-z0-9][a-z0-9_-]{0,63}$`) | Зависит от модели |

Комбинируйте с `--reasoning low|medium|high|xhigh` (по умолчанию `low`) для настройки глубины рассуждений на каждом шаге.

### Измеренная производительность и проверка

| Метрика | Измерено / По умолчанию | Условия и примечания |
| :--- | :--- | :--- |
| **От запуска до готовности сессии** | **~1.4–2.3 s** | Локальное Android-устройство + рукопожатие WebRTC на тестовом оборудовании и сети |
| **Медианный интервал между действиями** | **~0.93 s** | Полный цикл от команды модели до инъекции в scrcpy |
| **CPU видео Android / частота кадров** | **~2% CPU · 17–24 fps** | Аппаратная прямая передача H.264; без декодирования видео на хосте |
| **Инъекция управления в Android** | **~2 ms** | Запись в локальный управляющий сокет scrcpy |
| **Режимы потока USB / беспроводной** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | Адаптивный битрейт по потерям RTCP и RTT (`--no-adaptive-bitrate` для отключения) |
| **Конвейер симулятора iOS** | **~19.7 fps · ~49 ms capture+encode** | Симулятор iPhone 17 (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; HTTP RTT касания W3C ~0,58 с |
| **Автоматическая проверка** | **120+ тестов · CI на Ubuntu + macOS** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([процесс CI](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## Таблица возможностей

| Возможность | Android (USB / Беспроводной) | Эмуляторы (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| Восходящий видеопоток H.264 (`packetization-mode=1`) | **Без транскодирования** (`scrcpy` v5.1) | **Без транскодирования** | WDA MJPEG → OpenH264 (**проверено в симуляторе**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` или конечные точки с согласованным по SDP H.265; автооткат под контролем SDP (`--no-codec-fallback` для отключения) | Да | Нет |
| Адаптация к разрешению / повороту / складным экранам | Да (`--displays`, `--display`, автоследование) | Да | Маппинг точек UIKit @2x/@3x, портретная и альбомная ориентация |
| Касание, перетаскивание, прокрутка, жесты, щипок, свайп | Да (32-байтовый мультитач-контроллер scrcpy) | Да | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| Голосовой ввод (`cpal` + Opus 48 кГц) | Да (по умолчанию в интерактивном `run`) | Да | Да (`run --ios`) |
| Микрофон телефона для голоса (`--mic phone`, Android 11+) | Да (scrcpy `audio_source=mic` Opus) | Да | Нет |
| Передача звука телефона (`--phone-audio`, Android 11+) | Да (Opus-сокет scrcpy, микшируется с микрофоном) | Да | Нет |
| Гибридная привязка через UIAutomator (`--uiautomator`, `tap_text`) | Да | Да | Нет |
| Быстрый запуск приложений (`skyphone open`, `launch_app`) | Да (20+ псевдонимов CN/EN + поиск камеры по бренду) | Да | Да (`skyphone open settings --device <udid>`) |
| Вставка UTF-8 + восстановление буфера обмена | Да (`--no-clipboard-restore` для отключения) | Да | Буфер обмена WDA / текстовые действия |
| Обнаружение и сопряжение | `adb`, беспроводной `pair` / `connect`, переподключение с задержкой | Пресеты в один клик | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| MCP-сервер, Agent Skill, HTTP API, мультиустройство | Да | Да | Через `DeviceAdapter` |

---

<a id="ios-simulator-and-device-support"></a>

## Поддержка симулятора и устройств iOS

Соберите с `--features ios` (или скачайте CLI v0.1.0 для macOS, где это уже включено; при компиляции используйте `--release` для плавного декодирования MJPEG и кодирования OpenH264) и запустите WebDriverAgent на загруженном симуляторе (`CODE_SIGNING_ALLOWED=NO`, Apple ID не требуется):

```bash
# В macOS задайте SDKROOT, чтобы исходники OpenH264 на C++ нашли системные заголовки
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# Обнаружение загруженных симуляторов / устройств iOS без adb
./target/release/skyphone devices --platform ios

# Офлайн-замер видеоконвейера WDA MJPEG → OpenH264
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# Управление Skydive в реальном времени через WDA (SKYPHONE_WDA_URL или http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "Открой Настройки и прокрути вниз" --once

# Быстрый запуск приложения на iOS
./target/release/skyphone open settings --device <simulator-udid>
```

- **Проверено в симуляторе iOS:** Сквозное тестирование на **симуляторе iPhone 17 (iOS 27.2)** — захват WDA MJPEG → OpenH264 Baseline Annex-B → WebRTC, трёхслойный маппинг координат (`IosCoordMapper`: кадр модели → закодированные пиксели → точки UIKit), а также касания и прокрутка через WDA W3C Actions внутри `com.apple.Preferences`. CI запускает детерминированные WebRTC-тесты с mock-WDA + mock-Skydive (`tests/ios_simulator.rs`).
- **Физический iPhone (на реальном железе пока не проверено):** Требуется доверенное/сопряжённое устройство с включённым режимом разработчика, подписанная сборка WebDriverAgent, а на iOS 17+ — туннель CoreDevice (`pymobiledevice3 remote start-tunnel` или `go-ios tunnel start`), пробрасывающий порты `8100`/`9100`. Программное кодирование OpenH264 и HTTP-действия WDA имеют большую задержку по сравнению с каналом scrcpy без транскодирования на Android.

---

<a id="command-reference"></a>

## Справочник команд

Глобальные флаги (до или после любой подкоманды): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`; при отсутствии ищется в `PATH`, `SKYPHONE_ADB`, затем встроенный `adb` из MuMu).

### Аутентификация
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - По умолчанию OAuth 2.0 PKCE в браузере для ChatGPT (кликабельная ссылка, локальная страница обратного вызова на `localhost:1455/auth/callback` и уведомление о необходимости платной подписки для тарифа Free). `--manual` позволяет вставить URL обратного вызова на SSH-серверах без графического интерфейса; `--force` выполняет повторный вход даже при действующих учётных данных; `--status` выводит тариф/срок/путь и завершается с ненулевым кодом, если вход не выполнен.
- **`skyphone logout`**
  - Удаляет сохранённые учётные данные внутри `~/.skyphone/`; отказывается удалять внешние пути `--auth-file`.

### Подключение агентов и фоновые сессии
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - Проверяет бинарник, аутентификацию, сеть, `adb`, устройства, `scrcpy_server`, состояние устройства и микрофон; возвращает `ok` / `warn` / `fail` вместе с исполняемыми командами `fix`. `--prefetch` скачивает `scrcpy-server`; `--fix` очищает потерянные процессы scrcpy `app_process` и устаревшие записи `adb forward`.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - Запуск одной командой: проверка входа (автоматически импортирует учётные данные Codex с `--import-codex` или при неинтерактивном stdin), `adb start-server`, автоподключение эмулятора, предзагрузка scrcpy, очистка остатков, затем `run`. `--daemon` уходит в фон, создавая `~/.skyphone/run/<serial>.pid` и `<serial>.log`.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Просмотр и корректная остановка (`SIGTERM`) фоновых сессий `up --daemon`.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Устанавливает встроенный [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) в существующие директории скиллов агентов (по умолчанию `all`; никогда не перезаписывает без `--force`).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - Записывает или объединяет конфигурацию MCP-клиента (сохраняет существующие файлы в `.bak`, пропускает, если уже настроено).

### Устройства, приложения и навигация
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Сопряжение по беспроводной отладке Android 11+ (поддерживается переменная `SKYPHONE_PAIR_CODE`).
- **`skyphone connect <ip:port|preset>`** — Подключение по беспроводному ADB; пресеты: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Список устройств Android и/или iOS, DPI/точек, размера потока и дисплеев (`--platform ios` требует `--features ios`).
- **`skyphone open <app|package> [--device <serial|udid>]`** — Запуск по пакету или псевдониму (`wechat`, `alipay`, `camera` с определением бренда, `settings` и 20+ псевдонимов приложений CN/EN).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — Инъекция системных жестов или нажатий клавиш.

### Сессии реального времени и серверы
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Запускает одну или несколько параллельных голосовых/текстовых сессий реального времени (по умолчанию: USB `4 Mbps @ 24 fps`, беспроводной `2 Mbps @ 15 fps`). `--ios` нацелен на симулятор/устройство iOS через WebDriverAgent (`SKYPHONE_WDA_URL`, по умолчанию `http://127.0.0.1:8100`).`--mic computer|phone` выбирает микрофон для голоса (по умолчанию `computer`; `phone` захватывает микрофон устройства на Android 11+ через scrcpy `audio_source=mic` с откатом на `mic-voice-communication` / `mic-voice-recognition`, несовместим с `--phone-audio` и не поддерживается на `--ios`).
  - **Кодек и откат:** Skydive (`/realtime/sd`) сейчас согласует **только H.264**; `--video-codec h265` предназначен для `--dry-run` или конечных точек, чей SDP-ответ согласует H.265. Если H.264 зависает, автооткат переключается на H.265 только при согласовании H.265 в удалённом SDP (иначе перезапускается захват H.264); `--no-codec-fallback` отключает этот автоматический откат/перезапуск.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Запускает MCP-сервер stdio JSON-RPC 2.0 для Claude Code, Codex, Cursor и других MCP-клиентов.`start_session` принимает `"mic": "computer|phone"` (некорректные значения возвращают ошибку).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - Локальный HTTP API: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` или `{}` для всех).

---

<a id="prerequisites-and-limits"></a>

## Предварительные требования и ограничения

- **scrcpy-server v5.1:** Автоматически скачивается при первом использовании в `~/.skyphone/bin/scrcpy-server-v5.1` с проверкой SHA-256 (`SKYPHONE_SCRCPY_SERVER` для переопределения или `skyphone doctor --prefetch`).
- **Подписка ChatGPT:** Для сессий `/realtime/sd` поддерживаются **ChatGPT Plus, Pro и ProMax**; требуется активная платная подписка ChatGPT (бесплатный тариф Free не поддерживает управление Skydive в реальном времени).
- **Видеокодек Skydive:** SDP-ответы `/realtime/sd` сейчас согласуют **только H.264** — оставляйте `--video-codec h264` для сессий Skydive. H.265 поддерживается для `--dry-run` и конечных точек, согласующих H.265 в SDP-ответе.
- **Настройки безопасности производителей Android (видео идёт, но касания не работают):**
  - **Xiaomi / Redmi / POCO:** включите *Отладка по USB (настройки безопасности)* в параметрах разработчика.
  - **OPPO / OnePlus / realme:** включите имитацию касаний по USB и *Отключить мониторинг разрешений* в параметрах разработчика.
  - **vivo / iQOO:** включите *Имитация нажатий по USB* в параметрах разработчика.
  - `skyphone` распознаёт ошибки `INJECT_EVENTS` / `SecurityException` и выводит в лог рекомендации для конкретного бренда, не прерывая сессию.
- **Экраны `FLAG_SECURE`:** Банковские, платёжные страницы и экраны паролей передают чёрные кадры по архитектуре Android. `skyphone` выводит неблокирующую подсказку (`--secure-hint false` для отключения); введите данные вручную на телефоне, и сессия автоматически возобновится после закрытия защищённой страницы.
- **Микрофон в macOS:** Предоставьте терминалу / IDE доступ к микрофону в *Системные настройки → Конфиденциальность и безопасность → Микрофон* или используйте `--text`.
- **Нет встроенных ограничений действий:** Нет диалогов подтверждения, белых/чёрных списков приложений или лимитов частоты. Остановить работу можно через `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop` и MCP `stop_session`.

---

<a id="faq"></a>

## Частые вопросы

<details>
<summary><strong>Можно ли использовать skyphone с ChatGPT Plus или API-ключом?</strong></summary>

Да — **ChatGPT Plus, Pro и ProMax** работают при наличии активной платной подписки ChatGPT. Управление в реальном времени обращается к `/realtime/sd` в ChatGPT, используя вашу авторизацию ChatGPT (OAuth в браузере или импортированные учётные данные Codex CLI), а не API-ключ платформы. Для тарифа Free нужна платная подписка. Прямые MCP-инструменты устройства (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) не используют Skydive и работают без подписки.
</details>

<details>
<summary><strong>Как войти на удалённом сервере или внутри Codex CLI?</strong></summary>

Внутри Codex (или на любой машине с `~/.codex/auth.json`) выполните `skyphone login --import-codex` — или `skyphone up`, который автоматически импортирует учётные данные Codex при неинтерактивном stdin. На SSH-серверах без графического интерфейса выполните `skyphone login --manual`, откройте выведенный URL в любом браузере и вставьте обратно в терминал перенаправленный адрес `http://localhost:1455/auth/callback?code=...&state=...` (то, что страница в браузере не загружается, — нормально).
</details>

<details>
<summary><strong>Почему экран становится чёрным на страницах оплаты или ввода пароля?</strong></summary>

Эти приложения помечают свои окна флагом Android `FLAG_SECURE`, который запрещает захват экрана на уровне ОС — `scrcpy` получает чёрные кадры. Пройдите защищённый шаг вручную на телефоне; `skyphone` сохраняет WebRTC-сессию открытой и продолжает работу, как только возвращаются обычные кадры.
</details>

<details>
<summary><strong>Запрашивает ли skyphone подтверждение перед отправкой сообщений или покупками?</strong></summary>

Нет. `skyphone` намеренно не блокирует выполнение: любой экран, который может транслировать ADB, доступен модели для управления. Используйте чётко ограниченные инструкции, сначала тестируйте на запасных устройствах или эмуляторах и немедленно останавливайте сессии через `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop` или MCP `stop_session`.
</details>

---

<a id="contributing"></a>

## Участие в разработке

Мы приветствуем вклад в проект — особенно отчёты о совместимости с реальными устройствами, пограничные случаи жестов/разрешений и улучшения MCP-инструментов. Перед созданием pull request выполните те же проверки, что и в [CI](../../.github/workflows/ci.yml):

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Брендовые ресурсы находятся в [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (иконка приложения из матового стекла) и [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (монохромный шаблон для строки меню / favicon).

## 🧩 Другие проекты [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — MCP и CLI с открытым исходным кодом от синей команды Counter-REA для защиты ваших релизов от AI-агентов обратной разработки.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Нативное десктопное и мобильное рабочее пространство, объединяющее AI-ботов с комнатами мультиагентного взаимодействия и локальным MCP с подтверждением.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Среда выполнения кодинг-агентов с компактным ядром принятия решений.

<a id="license"></a>

## Лицензия

ChatGPT и Skydive являются товарными знаками OpenAI.

Распространяется по двойной лицензии на ваш выбор: [Лицензия MIT](../../LICENSE) или [Лицензия Apache, версия 2.0](../../LICENSE). Авторские права принадлежат участникам skyphone.

## История звёзд

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

Сообщество поддержки: [LINUX DO](https://linux.do)

</div>
