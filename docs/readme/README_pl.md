<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · **Polski** · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="Logo skyphone" width="88" />

# skyphone

### **ChatGPT Skydive → Twój telefon z Androidem. Głos lub tekst na wejściu, dotknięcia w milisekundach na wyjściu.**

**Aplikacja CLI napisana w Rust, która przenosi ChatGPT Skydive na dowolny telefon z Androidem, emulator lub iPhone'a — sprzętowo kodowane H.264 bezpośrednio przez WebRTC bez transkodowania, sterowanie adaptacyjne do rozdzielczości i konfiguracja MCP &amp; Skill jednym kliknięciem dla agentów AI.**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/Wydanie-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/Wideo-H.264_Bez_Transkodowania-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_Narz%C4%99dzi-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/Testy-120%2B_Automatycznych-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/Licencja-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 Oficjalna strona](https://skyphone.timoz.me) · [⬇️ Pobierz v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 Dokumentacja poleceń](#command-reference) · [⚖️ Licencja](#license)**

[Konfiguracja jednym zdaniem](#one-sentence-setup) · [Szybki start](#quick-start) · [Aplikacja desktopowa](#desktop-app) · [Agenci AI](#use-with-ai-agents) · [Jak to działa](#how-skyphone-works) · [Szybkość i opóźnienia](#speed-tiers-and-latency) · [Macierz funkcji](#feature-matrix) · [Obsługa iOS](#ios-simulator-and-device-support) · [Polecenia](#command-reference) · [Ograniczenia](#prerequisites-and-limits) · [FAQ](#faq)

</div>

---

> [!IMPORTANT]
> **Wymagana subskrypcja:** Sterowanie Skydive w czasie rzeczywistym wymaga **aktywnej płatnej subskrypcji ChatGPT — Plus, Pro i ProMax są obsługiwane**. Zaloguj się swoim kontem ChatGPT (OAuth w przeglądarce lub zaimportowane poświadczenia Codex CLI); bezpłatne konta Free wymagają uaktualnienia do sesji na żywo. Bezpośrednie narzędzia MCP urządzenia (`screenshot`, `tap`, `swipe`, `launch_app`) działają bez Skydive.
>
> **Wyłącznie do autoryzowanego użytku:** `skyphone` nie dodaje monitów o potwierdzenie, białych list aplikacji ani limitów szybkości — jeśli ADB może odzwierciedlić ekran, model może nim sterować. Uruchamiaj wyłącznie na własnych lub autoryzowanych urządzeniach i kontach, mając zawsze pod ręką `Ctrl+C` / `skyphone stop`.

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — Skydive na Twoim telefonie z Androidem. Aplikacja CLI napisana w Rust, która przenosi głosowe i tekstowe sterowanie ChatGPT Skydive na Androida i iPhone'a przez WebRTC H.264 bez transkodowania." width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 Konfiguracja jednym zdaniem z agentem AI

Korzystasz już z Codex lub Claude Code? Skopiuj poniższy wiersz i wyślij go swojemu agentowi, aby automatycznie zainstalować skyphone, sprawdzić połączenie i uruchomić sesję:

```text
Skonfiguruj i uruchom https://github.com/qybaihe/skyphone (zainstaluj CLI oraz jego Agent Skill/MCP), sprawdź moje ADB i połączenie z telefonem, najpierw użyj mojego lokalnego logowania Codex przez skyphone login --import-codex (jeśli go nie ma, zaloguj przez przeglądarkę za pomocą skyphone login), a po połączeniu odpowiedz „Uruchomienie potwierdzone” i zapytaj, czy chcę przyznać gwiazdkę temu repozytorium na GitHub.
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ WebRTC bez transkodowania
`scrcpy-server` v5.1 (automatyczne pobieranie z weryfikacją SHA-256) koduje H.264 tylko raz w sprzętowym MediaCodec telefonu. `skyphone` pakuje Annex-B bezpośrednio do RTP (`STAP-A` / `FU-A` / `AP`) przy zużyciu **~2% CPU** i zmierzonych **17–24 fps**, z weryfikowanym przez SDP przełączeniem awaryjnym na H.265.

</td>
<td width="33%" valign="top">

### 🎯 Atomowa geometria na każdym ekranie
Brak zakodowanych na sztywno rozdzielczości. Strumienie skalują się z `wm size` do klatek wyrównanych do 16 px (`--max-long-edge 1056`) za pomocą atomowej 3-warstwowej migawki (**Logika → Wideo → Piksel**). Płynne przełączanie między pionem, poziomem i ekranami składanymi lub jednoczesne sterowanie wieloma telefonami na izolowanych `scid` i portach.

</td>
<td width="33%" valign="top">

### 🤖 Zaprojektowany z myślą o agentach
`skyphone skill install` i `skyphone mcp install` integrują Codex, Claude Code i Cursor w jednym kroku. Agenci przeprowadzają autodiagnozę przez `skyphone doctor --json` (wykonywalne polecenia `fix`), wykonują ograniczone czasowo zadania z `run --once` lub działają w tle dzięki `up --daemon`.

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## Szybki start

**Wymagania wstępne:** `adb`, `libopus` + `pkg-config` (przy kompilacji ze źródeł; Rust **1.85+**), urządzenie lub emulator Androida z włączonym debugowaniem USB oraz **aktywna płatna subskrypcja ChatGPT (Plus, Pro lub ProMax)**.

### 1. Instalacja

**Opcja A — Pobierz gotowe pliki binarne v0.1.0** ([wszystkie wydania i `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)):

| Platforma | Aplikacja desktopowa (pasek menu / zasobnik + podgląd na żywo) | Jednoplikowy CLI |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *(zawiera obsługę iOS)* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *(zawiera obsługę iOS)* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> Kompilacje v0.1.0 nie są jeszcze podpisane cyfrowo ani notoryzowane. W macOS przy pierwszym uruchomieniu kliknij prawym przyciskiem `skyphone.app` → **Otwórz** (lub uruchom `xattr -dr com.apple.quarantine /Applications/skyphone.app`). W Windows, gdy pojawi się SmartScreen, kliknij **Więcej informacji → Uruchom mimo to**. Sterowanie Androidem wymaga `adb` ([Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)) w `PATH`.

**Opcja B — Kompilacja ze źródeł** (Rust **1.85+**):

```bash
# Zależności systemowe w macOS
brew install opus pkg-config android-platform-tools

# Zależności systemowe w Ubuntu / Debian
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Zbuduj i zainstaluj jednoplikowy CLI (dodaj `--features ios` dla obsługi symulatora iOS)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. Logowanie

```bash
skyphone login                   # Zalecane: otwiera przeglądarkę + lokalną stronę wywołania zwrotnego
skyphone login --import-codex    # Lub ponownie wykorzystuje logowanie Codex CLI (~/.codex/auth.json lub podaj ścieżkę)
skyphone login --manual          # SSH / headless: otwórz URL w dowolnej przeglądarce i wklej przekierowany URL zwrotny

skyphone login --status          # Sprawdza plan, datę wygaśnięcia i ścieżkę poświadczeń (nigdy nie wypisuje tokenów)
skyphone login --force           # Zmiana konta / ponowne uwierzytelnienie
skyphone logout                  # Usuwa ~/.skyphone/auth.json (nigdy nie usuwa zewnętrznych ścieżek --auth-file)
```

Poświadczenia są zapisywane w `~/.skyphone/auth.json` (`0600`, automatycznie odnawiane). Zmień ścieżkę za pomocą `--auth-file <path>` lub `SKYPHONE_AUTH_FILE`.

### 3. Mów, pisz skrypty lub uruchamiaj jednym poleceniem

```bash
# Klasyka w dwóch poleceniach: rozmawiaj z telefonem (domyślnie głos; tekst można wpisywać w terminalu w dowolnym momencie)
skyphone run

# Lub konfiguracja i start jednym poleceniem: auto-login, start adb, auto-połączenie emulatora, prefetch, czyszczenie
skyphone up --voice
skyphone up --voice --mic phone   # mów do mikrofonu telefonu z Android 11+ zamiast mikrofonu komputera
skyphone up --voice --speed ultrafast   # tryb głosowy o najniższym opóźnieniu (do 10x limitu)

# Wykonaj pojedynczą instrukcję z limitem czasu i zakończ po ukończeniu
skyphone run --once --max-duration 60 --text "Otwórz Ustawienia i sprawdź zużycie baterii"

# Sprawdź lokalnie wideo scrcpy + dźwięk telefonu bez logowania
skyphone run --dry-run --phone-audio
```

### 4. Bezprzewodowe ADB i presety emulatorów

```bash
# Debugowanie bezprzewodowe Android 11+ (kod parowania wpisywany bez echa)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# Presety emulatorów jednym kliknięciem
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox: 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# Sprawdza urządzenia, ekrany składane i wynegocjowane rozmiary strumienia
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ Aplikacja desktopowa (macOS i Windows)

<div align="center">

<img src="../assets/app-connected.png" alt="Aplikacja skyphone z podglądem telefonu na żywo oraz sterowaniem głosem i tekstem" width="920" />

Wolisz okno z podglądem zamiast terminala? Natywna aplikacja łączy ikonę na pasku menu / w zasobniku systemowym z podglądem ekranu telefonu na żywo —— zaloguj się przez ChatGPT, połącz przez USB, bezprzewodowy ADB lub emulator i mów lub pisz, obserwując, jak Skydive steruje ekranem. **[Pobierz aplikację desktopową v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="Ekran logowania przez ChatGPT OAuth lub import z Codex CLI" width="440" /> <img src="../assets/app-idle.png" alt="Automatyczne wyszukiwanie urządzeń USB, bezprzewodowego ADB i iOS Simulator" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## Użycie z agentami AI

Zarejestruj raz dołączony [skill `skyphone`](../../skills/skyphone/SKILL.md) oraz serwer MCP stdio, aby Twój agent programistyczny sam diagnozował środowisko i sterował telefonem:

```bash
# 1. Instaluje SKILL.md w istniejących katalogach agentów (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# Opcje: --agent codex|claude|agents|all · --dir <ścieżka> · --print · --force

# 2. Rejestruje serwer MCP skyphone (tworzy kopię zapasową konfiguracji .bak)
skyphone mcp install --agent codex      # zapisuje ~/.codex/config.toml
skyphone mcp install --agent claude     # scala ./.mcp.json
skyphone mcp install --agent cursor     # scala ./.mcp.json

# 3. Uruchamia diagnostykę przyjazną agentom (JSON checks[] z wykonywalnymi poleceniami `fix`)
skyphone doctor --json
```

Następnie po prostu poproś naturalnym językiem — np. *„Połącz się z moim telefonem, otwórz Ustawienia i sprawdź zużycie baterii”*. Agent wykona następujące kroki:

1. **Samodzielna naprawa konfiguracji:** uruchomi `skyphone doctor --json` i wykona polecenie `fix` dla każdego nieudanego testu (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch` lub `skyphone doctor --fix`).
2. **Działanie i weryfikacja:** uruchomi ograniczone zadania (`skyphone run --text "..." --once --max-duration 60`) lub wywoła bezpośrednie narzędzia MCP (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`).
3. **Praca w tle na żądanie:** uruchomi `skyphone up --voice --daemon`, sprawdzi `skyphone status --json` i posprząta za pomocą `skyphone stop --all`.

### Dołączone narzędzia MCP (`skyphone mcp`, protokół `2024-11-05`)

| Narzędzie | Co robi | Wymaga logowania do Skydive? |
| :--- | :--- | :---: |
| `list_devices` | Wyświetla urządzenia online, model, wersję systemu, rozdzielczość i ekrany | Nie |
| `screenshot` | Przechwytuje bieżący ekran jako obraz PNG | Nie |
| `tap` / `swipe` | Dotknięcie współrzędnych lub przesunięcie o zadanym czasie mapowane przez `GeometrySnapshot` | Nie |
| `tap_text` | Znajduje element UIAutomator po tekście / content-desc i dotyka jego środka | Nie |
| `launch_app` | Uruchamia aplikację po pakiecie lub aliasie (`wechat`, `camera`, `settings`, ...) | Nie |
| `nav` | Nawigacja systemowa (`back`, `home`, `recents`, `notifications`) | Nie |
| `start_session` | Rozpoczyna sesję Skydive w czasie rzeczywistym (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | Tak |
| `send_instruction` | Wysyła kolejną instrukcję tekstową do trwającej sesji | Tak |
| `stop_session` | Zatrzymuje sesję jednego urządzenia lub wszystkie aktywne sesje | — |

---

<a id="how-skyphone-works"></a>

## Jak działa skyphone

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

| Filar | Mechanizm | Dlaczego to ważne |
| :--- | :--- | :--- |
| **Media bez transkodowania** | MediaCodec telefonu koduje raz; `skyphone` pakuje NALU Annex-B do RTP z odfiltrowanymi żądaniami klatek kluczowych PLI/FIR i podtrzymaniem IDR. | Brak pętli dekodowania i ponownego kodowania FFmpeg/GStreamer na hoście; ~2% CPU i opóźnienie poniżej sekundy od ekranu do modelu. |
| **Atomowa 3-warstwowa geometria** | `ArcSwap<GeometrySnapshot>` atomowo wiąże wymiary logiczne modelu, wymiary zakodowanego wideo i epokę rotacji z fizycznymi pikselami. | Dotknięcia modelu pozostają precyzyjne co do piksela podczas rotacji, zmiany ekranu składanego i skalowania rozdzielczości. |
| **Odporne sesje** | `--reconnect-policy never\|scrcpy-only\|always` (domyślnie `always` w trybie interaktywnym, `never` z `--once`), `--max-retries 6` z wykładniczym backoff. | `scrcpy-only` restartuje zerwany strumień z telefonu, utrzymując sesję WebRTC przy życiu. |
| **Izolacja wielu urządzeń** | Losowy `scid` dla każdego urządzenia (`localabstract:scrcpy_<scid>`), dynamiczny port `adb forward`, `GeometryTracker` i wpis w `SessionRegistry`. | `--device A --device B` uruchamia równoległe sesje bez kolizji gniazd ani współrzędnych. |
| **Naturalne sterowanie i tekst** | Gesty od krawędzi wstecz/ekran główny/ostatnie, szczypanie dwoma palcami, szybkie przesunięcie z bezwładnością, długie naciśnięcie oraz wklejanie UTF-8 ze schowka z automatycznym przywracaniem. | Obsługuje nowoczesną nawigację gestami i wiadomości ze znakami spoza ASCII od razu po instalacji. |

---

<a id="speed-tiers-and-latency"></a>

## Poziomy szybkości i opóźnienia

Wybierz `--speed` w `run` / `up` / `serve` (lub `speed` w MCP `start_session`), aby zbalansować opóźnienie i zużycie limitu:

| Flaga | `session.model` | Zachowanie | Wpływ na limit |
| :--- | :--- | :--- | :--- |
| `--speed default` *(domyślnie)* | `sd-fast` | Zbalansowana responsywność do QA, automatyzacji i długich sesji | 1× poziom bazowy |
| `--speed ultrafast` | `sd-ultrafast` | Najniższe opóźnienie odpowiedzi dla interaktywnego sterowania głosem | **Do 10×** zużycia limitu (wg OpenAI) |
| `--model <slug>` | `<slug>` | Jawne wskazanie modelu (ma pierwszeństwo przed `--speed`; musi pasować do `^[a-z0-9][a-z0-9_-]{0,63}$`) | Zależy od modelu |

Połącz z `--reasoning low|medium|high|xhigh` (domyślnie `low`), aby dostroić głębokość rozumowania na każdym kroku.

### Zmierzona wydajność i weryfikacja

| Metryka | Zmierzono / Domyślnie | Zakres i uwagi |
| :--- | :--- | :--- |
| **Od uruchomienia do gotowej sesji** | **~1.4–2.3 s** | Lokalne urządzenie Android + uzgadnianie WebRTC na testowanym sprzęcie i sieci |
| **Mediana odstępu między akcjami** | **~0.93 s** | Pełna pętla od polecenia modelu do wstrzyknięcia w scrcpy |
| **CPU wideo Android / liczba klatek** | **~2% CPU · 17–24 fps** | Sprzętowe przekazywanie H.264; brak dekodowania wideo na hoście |
| **Wstrzykiwanie sterowania w Androidzie** | **~2 ms** | Zapis do lokalnego gniazda sterującego scrcpy |
| **Poziomy strumienia USB / bezprzewodowego** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | Adaptacyjny bitrate na podstawie strat RTCP i RTT (`--no-adaptive-bitrate` wyłącza) |
| **Potok symulatora iOS** | **~19.7 fps · ~49 ms capture+encode** | Symulator iPhone 17 (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; RTT HTTP dotknięcia W3C ~0,58 s |
| **Automatyczna weryfikacja** | **120+ testów · CI Ubuntu + macOS** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([workflow](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## Macierz funkcji

| Możliwość | Android (USB / Bezprzewodowy) | Emulatory (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| Strumień wideo H.264 (`packetization-mode=1`) | **Bez transkodowania** (`scrcpy` v5.1) | **Bez transkodowania** | WDA MJPEG → OpenH264 (**zweryfikowano w symulatorze**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` lub punkty końcowe z H.265 uzgodnionym przez SDP; automatyczne przełączenie warunkowane SDP (`--no-codec-fallback` wyłącza) | Tak | Nie |
| Adaptacja do rozdzielczości / rotacji / ekranów składanych | Tak (`--displays`, `--display`, automatyczne śledzenie) | Tak | Mapowanie punktów UIKit @2x/@3x, pion i poziom |
| Dotyk, przeciąganie, przewijanie, gesty, szczypanie, fling | Tak (32-bajtowe sterowanie wielopunktowe scrcpy) | Tak | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| Wejście głosowe (`cpal` + Opus 48 kHz) | Tak (domyślnie w interaktywnym `run`) | Tak | Tak (`run --ios`) |
| Wejście z mikrofonu telefonu (`--mic phone`, Android 11+) | Tak (scrcpy `audio_source=mic` Opus) | Tak | Nie |
| Przesyłanie dźwięku telefonu (`--phone-audio`, Android 11+) | Tak (gniazdo Opus scrcpy, miksowane z mikrofonem) | Tak | Nie |
| Hybrydowe uziemienie UIAutomator (`--uiautomator`, `tap_text`) | Tak | Tak | Nie |
| Szybkie uruchamianie aplikacji (`skyphone open`, `launch_app`) | Tak (20+ aliasów CN/EN + wykrywanie aparatu wg marki) | Tak | Tak (`skyphone open settings --device <udid>`) |
| Wklejanie UTF-8 + przywracanie schowka | Tak (`--no-clipboard-restore` wyłącza przywracanie) | Tak | Schowek WDA / akcje tekstowe |
| Wykrywanie i parowanie | `adb`, bezprzewodowe `pair` / `connect`, ponowne łączenie z backoff | Presety jednym kliknięciem | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| Serwer MCP, Agent Skill, HTTP API, wiele urządzeń | Tak | Tak | Przez `DeviceAdapter` |

---

<a id="ios-simulator-and-device-support"></a>

## Obsługa symulatora i urządzeń iOS

Zbuduj z `--features ios` (lub pobierz CLI v0.1.0 dla macOS, które już to zawiera; podczas kompilacji użyj `--release` dla płynnego dekodowania MJPEG i kodowania OpenH264) i uruchom WebDriverAgent na uruchomionym symulatorze (`CODE_SIGNING_ALLOWED=NO`, bez konieczności posiadania Apple ID):

```bash
# W macOS ustaw SDKROOT, aby źródła C++ OpenH264 znalazły nagłówki systemowe
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# Wykrywa uruchomione symulatory / urządzenia iOS bez adb
./target/release/skyphone devices --platform ios

# Mierzy offline potok wideo WDA MJPEG → OpenH264
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# Sterowanie Skydive w czasie rzeczywistym przez WDA (SKYPHONE_WDA_URL lub http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "Otwórz Ustawienia i przewiń w dół" --once

# Szybkie uruchamianie aplikacji w iOS
./target/release/skyphone open settings --device <simulator-udid>
```

- **Zweryfikowano w symulatorze iOS:** Przetestowano end-to-end na **symulatorze iPhone 17 (iOS 27.2)** — przechwytywanie WDA MJPEG → OpenH264 Baseline Annex-B → WebRTC, 3-warstwowe mapowanie współrzędnych (`IosCoordMapper`: klatka modelu → zakodowane piksele → punkty UIKit) oraz dotykanie i przewijanie przez WDA W3C Actions wewnątrz `com.apple.Preferences`. CI uruchamia deterministyczne testy WebRTC z mock-WDA + mock-Skydive (`tests/ios_simulator.rs`).
- **Fizyczny iPhone (niezweryfikowany jeszcze sprzętowo):** Wymaga zaufanego/sparowanego urządzenia z włączonym trybem programisty, podpisanej kompilacji WebDriverAgent, a w iOS 17+ tunelu CoreDevice (`pymobiledevice3 remote start-tunnel` lub `go-ios tunnel start`) przekierowującego porty `8100`/`9100`. Programowe kodowanie OpenH264 i akcje HTTP WDA mają większe opóźnienie niż kanał scrcpy bez transkodowania w Androidzie.

---

<a id="command-reference"></a>

## Dokumentacja poleceń

Flagi globalne (przed lub po dowolnym podpoleceniu): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`; w razie braku sprawdza `PATH`, `SKYPHONE_ADB`, a następnie `adb` dołączone do MuMu).

### Uwierzytelnianie
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - Domyślnie OAuth 2.0 PKCE w przeglądarce wobec ChatGPT (klikalny URL, lokalna strona zwrotna na `localhost:1455/auth/callback` oraz informacja o wymaganej płatnej subskrypcji dla kont Free). `--manual` wkleja URL zwrotny na hostach SSH/headless; `--force` loguje ponownie nawet przy ważnych poświadczeniach; `--status` wypisuje plan/wygaśnięcie/ścieżkę i kończy się kodem niezerowym, gdy niezalogowano.
- **`skyphone logout`**
  - Usuwa zapisane poświadczenia w `~/.skyphone/`; odmawia usunięcia zewnętrznych ścieżek `--auth-file`.

### Wdrażanie agentów i sesje w tle
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - Sprawdza plik binarny, uwierzytelnianie, sieć, `adb`, urządzenia, `scrcpy_server`, stan urządzenia i mikrofon; zwraca `ok` / `warn` / `fail` oraz wykonywalne polecenia `fix`. `--prefetch` pobiera `scrcpy-server`; `--fix` czyści osierocone procesy scrcpy `app_process` i nieaktualne wpisy `adb forward`.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - Start jednym poleceniem: sprawdzenie logowania (automatycznie importuje poświadczenia Codex z `--import-codex` lub przy nieinteraktywnym stdin), `adb start-server`, auto-połączenie emulatora, prefetch scrcpy, czyszczenie pozostałości, a następnie `run`. `--daemon` odłącza proces do `~/.skyphone/run/<serial>.pid` i `<serial>.log`.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Sprawdza i bezpiecznie zatrzymuje (`SIGTERM`) sesje `up --daemon` działające w tle.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Instaluje dołączony [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) w istniejących katalogach skilli agentów (domyślnie `all`; nigdy nie nadpisuje bez `--force`).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - Zapisuje lub scala konfigurację klienta MCP (tworzy kopię istniejących plików jako `.bak`, pomija jeśli już skonfigurowano).

### Urządzenia, aplikacje i nawigacja
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Parowanie przez debugowanie bezprzewodowe Android 11+ (obsługuje zmienną `SKYPHONE_PAIR_CODE`).
- **`skyphone connect <ip:port|preset>`** — Połączenie bezprzewodowe ADB; presety: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Wyświetla urządzenia Android i/lub iOS, DPI/punkty, rozmiar strumienia i ekrany (`--platform ios` wymaga `--features ios`).
- **`skyphone open <app|package> [--device <serial|udid>]`** — Uruchamia po pakiecie lub aliasie (`wechat`, `alipay`, `camera` z wykrywaniem marki, `settings` oraz 20+ aliasów aplikacji CN/EN).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — Wstrzykuje gesty systemowe lub zdarzenia klawiszy.

### Sesje czasu rzeczywistego i serwery
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Uruchamia jedną lub więcej równoległych sesji głosowych/tekstowych w czasie rzeczywistym (domyślnie: USB `4 Mbps @ 24 fps`, bezprzewodowy `2 Mbps @ 15 fps`). `--ios` celuje w symulator/urządzenie iOS przez WebDriverAgent (`SKYPHONE_WDA_URL`, domyślnie `http://127.0.0.1:8100`).`--mic computer|phone` wybiera mikrofon głosowy (domyślnie `computer`; `phone` przechwytuje mikrofon urządzenia z Android 11+ przez scrcpy `audio_source=mic` z fallbackiem na `mic-voice-communication` / `mic-voice-recognition`, jest wzajemnie wykluczające się z `--phone-audio` i nieobsługiwane na `--ios`).
  - **Kodek i przełączanie awaryjne:** Skydive (`/realtime/sd`) obecnie negocjuje **wyłącznie H.264**; `--video-codec h265` służy do `--dry-run` lub punktów końcowych, których odpowiedź SDP negocjuje H.265. Jeśli H.264 się zawiesi, automatyczne przełączenie przechodzi na H.265 tylko wtedy, gdy zdalny SDP uzgodnił H.265 (w przeciwnym razie restartuje przechwytywanie H.264); `--no-codec-fallback` wyłącza to automatyczne przełączenie/restart.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Uruchamia serwer MCP stdio JSON-RPC 2.0 dla Claude Code, Codex, Cursor i innych klientów MCP.`start_session` akceptuje `"mic": "computer|phone"` (nieprawidłowe wartości zwracają błąd).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - Lokalne HTTP API: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` lub `{}` dla wszystkich).

---

<a id="prerequisites-and-limits"></a>

## Wymagania wstępne i ograniczenia

- **scrcpy-server v5.1:** Automatycznie pobierany przy pierwszym użyciu do `~/.skyphone/bin/scrcpy-server-v5.1` z weryfikacją SHA-256 (`SKYPHONE_SCRCPY_SERVER` do zmiany lub `skyphone doctor --prefetch`).
- **Subskrypcja ChatGPT:** **ChatGPT Plus, Pro i ProMax** są obsługiwane w sesjach `/realtime/sd`; wymagana jest aktywna płatna subskrypcja ChatGPT (bezpłatne konta Free nie obsługują sterowania Skydive w czasie rzeczywistym).
- **Kodek wideo Skydive:** odpowiedzi SDP `/realtime/sd` negocjują obecnie **wyłącznie H.264** — pozostaw `--video-codec h264` dla sesji Skydive. H.265 jest obsługiwany dla `--dry-run` oraz punktów końcowych negocjujących H.265 w odpowiedzi SDP.
- **Ustawienia bezpieczeństwa producentów Androida (wideo działa, dotknięcia nic nie robią):**
  - **Xiaomi / Redmi / POCO:** włącz *Debugowanie USB (Ustawienia zabezpieczeń)* w opcjach programisty.
  - **OPPO / OnePlus / realme:** włącz symulowane dotknięcia USB oraz *Wyłącz monitorowanie uprawnień* w opcjach programisty.
  - **vivo / iQOO:** włącz *Symulowane kliknięcia USB* w opcjach programisty.
  - `skyphone` wykrywa błędy `INJECT_EVENTS` / `SecurityException` i zapisuje wskazówki dla danej marki bez przerywania sesji.
- **Ekrany `FLAG_SECURE`:** strony bankowe, płatnicze i ekrany haseł przekazują czarne klatki zgodnie z architekturą Androida. `skyphone` zapisuje nieblokującą wskazówkę (`--secure-hint false` wycisza); wprowadź dane ręcznie na telefonie, a sesja wznowi się automatycznie po zamknięciu chronionej strony.
- **Mikrofon w macOS:** przyznaj terminalowi / IDE uprawnienie do mikrofonu w *Ustawienia systemowe → Prywatność i ochrona → Mikrofon* lub użyj `--text`.
- **Brak wbudowanej blokady akcji:** Brak okien potwierdzenia, list dozwolonych/zablokowanych aplikacji ani limitów szybkości. Zatrzymanie jest możliwe przez `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop` i MCP `stop_session`.

---

<a id="faq"></a>

## Najczęstsze pytania

<details>
<summary><strong>Czy mogę używać skyphone z ChatGPT Plus lub kluczem API?</strong></summary>

Tak — **ChatGPT Plus, Pro i ProMax** działają z aktywną płatną subskrypcją ChatGPT. Sterowanie w czasie rzeczywistym wywołuje punkt końcowy `/realtime/sd` w ChatGPT, używając Twojego logowania ChatGPT (OAuth w przeglądarce lub zaimportowane poświadczenia Codex CLI), a nie klucza API platformy. Konta Free wymagają płatnej subskrypcji na sesje Skydive. Bezpośrednie narzędzia MCP urządzenia (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) nie korzystają ze Skydive i działają bez subskrypcji.
</details>

<details>
<summary><strong>Jak zalogować się na zdalnym serwerze lub wewnątrz Codex CLI?</strong></summary>

Wewnątrz Codex (lub na dowolnym komputerze z `~/.codex/auth.json`) uruchom `skyphone login --import-codex` — lub `skyphone up`, które automatycznie importuje poświadczenia Codex, gdy stdin jest nieinteraktywne. Na hostach SSH/headless uruchom `skyphone login --manual`, otwórz wypisany URL w dowolnej przeglądarce i wklej z powrotem do terminala przekierowany adres `http://localhost:1455/auth/callback?code=...&state=...` (to, że strona w przeglądarce się nie ładuje, jest normalne).
</details>

<details>
<summary><strong>Dlaczego ekran robi się czarny na stronach płatności lub hasła?</strong></summary>

Te aplikacje oznaczają swoje okna flagą Androida `FLAG_SECURE`, która zabrania przechwytywania ekranu na poziomie systemu — `scrcpy` otrzymuje czarne klatki. Dokończ bezpieczny krok ręcznie na telefonie; `skyphone` utrzymuje sesję WebRTC otwartą i wznawia działanie, gdy tylko wrócą normalne klatki.
</details>

<details>
<summary><strong>Czy skyphone prosi o potwierdzenie przed wysłaniem wiadomości lub dokonaniem zakupu?</strong></summary>

Nie. `skyphone` celowo nie blokuje działań: każdym ekranem, który ADB potrafi odzwierciedlić, może sterować model. Używaj precyzyjnie ograniczonych poleceń, najpierw testuj na zapasowych urządzeniach lub emulatorach i natychmiast zatrzymuj sesje za pomocą `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop` lub MCP `stop_session`.
</details>

---

<a id="contributing"></a>

## Współtworzenie

Zapraszamy do współpracy — szczególnie zgłoszeń kompatybilności z prawdziwymi urządzeniami, przypadków brzegowych gestów/rozdzielczości oraz ulepszeń narzędzi MCP. Przed otwarciem pull requesta uruchom te same sprawdzenia co w [CI](../../.github/workflows/ci.yml):

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Zasoby marki znajdują się w [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (ikona aplikacji ze szkła matowego) oraz [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (monochromatyczny szablon na pasek menu / favicon).

## 🧩 Więcej projektów [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — Open-source MCP i CLI niebieskiej obrony Counter-REA, które chronią Twoje wydania oprogramowania przed agentami inżynierii wstecznej AI.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Natywna przestrzeń robocza na desktop i mobile łącząca boty AI z pokojami współpracy wieloagentowej i lokalnym MCP z zatwierdzaniem.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Środowisko agentów programistycznych z niewielkim jądrem oceny.

<a id="license"></a>

## Licencja

ChatGPT i Skydive są znakami towarowymi OpenAI.

Objęty podwójną licencją do wyboru: [Licencja MIT](../../LICENSE) lub [Licencja Apache, wersja 2.0](../../LICENSE). Prawa autorskie należą do współtwórców skyphone.

## Historia gwiazdek

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

Społeczność wsparcia: [LINUX DO](https://linux.do)

</div>
