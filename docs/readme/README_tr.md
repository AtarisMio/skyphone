<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · **Türkçe** · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="skyphone logosu" width="88" />

# skyphone

### **ChatGPT Skydive → Android telefonunuz. Ses veya metin girin, milisaniyeler içinde dokunuş çıksın.**

**Rust ile yazılmış, ChatGPT Skydive'ı Android telefonlara, emülatörlere ve iPhone'a taşıyan bir CLI uygulaması — donanım kodlamalı H.264 doğrudan dönüştürmeden WebRTC üzerinden, çözünürlüğe uyarlanabilir kontrol ve yapay zeka ajanları için tek tıkla MCP &amp; Skill kurulumu.**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/S%C3%BCr%C3%BCm-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/Video-H.264_D%C3%B6n%C3%BC%C5%9Ft%C3%BCrmeden_Aktar%C4%B1m-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_Ara%C3%A7-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/Testler-120%2B_Otomatik-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/Lisans-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 Resmi Web Sitesi](https://skyphone.timoz.me) · [⬇️ v0.1.0 İndir](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 Komut Referansı](#command-reference) · [⚖️ Lisans](#license)**

[Tek Cümleyle Kurulum](#one-sentence-setup) · [Hızlı Başlangıç](#quick-start) · [Masaüstü Uygulaması](#desktop-app) · [Yapay Zeka Ajanları](#use-with-ai-agents) · [Nasıl Çalışır](#how-skyphone-works) · [Hız ve Gecikme](#speed-tiers-and-latency) · [Özellik Matrisi](#feature-matrix) · [iOS Desteği](#ios-simulator-and-device-support) · [Komutlar](#command-reference) · [Sınırlar](#prerequisites-and-limits) · [SSS](#faq)

</div>

---

> [!IMPORTANT]
> **Plan gereksinimi:** Canlı Skydive kontrolü için **etkin bir ücretli ChatGPT aboneliği (Plus, Pro ve ProMax desteklenir)** gereklidir. ChatGPT hesabınızla giriş yapın (tarayıcı OAuth veya içe aktarılan Codex CLI kimlik bilgileri); Free hesapların gerçek zamanlı oturumlar için yükseltme yapması gerekir. Doğrudan MCP cihaz araçları (`screenshot`, `tap`, `swipe`, `launch_app`) Skydive olmadan çalışır.
>
> **Yalnızca yetkili kullanım:** `skyphone` onay istemleri, uygulama izin listeleri veya hız sınırları eklemez — ADB ekranı yansıtabiliyorsa model onu çalıştırabilir. Yalnızca sahip olduğunuz veya kontrol yetkiniz olan cihaz ve hesaplarda çalıştırın; `Ctrl+C` / `skyphone stop` her zaman elinizin altında olsun.

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — Android telefonunuzda Skydive. Dönüştürmeden H.264 WebRTC üzerinden ChatGPT Skydive sesli ve metin kontrolünü Android ve iPhone'a taşıyan Rust ile yazılmış bir CLI uygulaması." width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 Yapay Zeka Ajanınızla Tek Cümlede Kurulum

Codex veya Claude Code mu kullanıyorsunuz? Kurulum, bağlantı kontrolü ve başlatmayı otomatik yapması için aşağıdaki tek satırı kopyalayıp ajanınıza gönderin:

```text
https://github.com/qybaihe/skyphone deposunu kur ve başlat (CLI ile Agent Skill/MCP kurulumu dahil), ADB ve telefon bağlantımı kontrol et, önce skyphone login --import-codex ile yerel Codex oturumumu kullan (yoksa skyphone login ile tarayıcıdan giriş yap) ve bağlantı kurulduğunda "Başlatma onaylandı" diye yanıt verip bu GitHub deposuna yıldız vermek isteyip istemediğimi sor.
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ Dönüştürmeden WebRTC
`scrcpy-server` v5.1 (SHA-256 doğrulamalı otomatik indirme) H.264'ü telefonun donanımsal MediaCodec biriminde yalnızca bir kez kodlar. `skyphone`, Annex-B'yi doğrudan RTP'ye (`STAP-A` / `FU-A` / `AP`) paketleyerek ölçülen **~%2 CPU** ve **17–24 fps** ile çalışır; SDP doğrulamalı H.265 yedeklemesi içerir.

</td>
<td width="33%" valign="top">

### 🎯 Atomik Geometri, Her Ekranda
Sabit kodlanmış çözünürlük yoktur. Akışlar `wm size` değerinden 16 piksel hizalı karelere (`--max-long-edge 1056`) atomik 3 katmanlı bir anlık görüntü (**Mantıksal → Video → Piksel**) üzerinden ölçeklenir. Dikey, yatay ve katlanabilir ekranlar arasında anında geçiş yapın veya yalıtılmış `scid` ve portlarla birden fazla telefonu aynı anda yönetin.

</td>
<td width="33%" valign="top">

### 🤖 Tasarımı Gereği Ajan Dostu
`skyphone skill install` ve `skyphone mcp install`, Codex, Claude Code ve Cursor'u tek adımda bağlar. Ajanlar `skyphone doctor --json` (çalıştırılabilir `fix` komutları) ile kendi kendini teşhis eder, `run --once` ile sınırlı görevler yürütür veya `up --daemon` ile arka planda çalışmaya devam eder.

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## Hızlı Başlangıç

**Ön koşullar:** `adb`, `libopus` + `pkg-config` (kaynak koddan derlerken; Rust **1.85+**), USB hata ayıklaması açık bir Android cihaz veya emülatör ve **etkin bir ücretli ChatGPT aboneliği (Plus, Pro veya ProMax)**.

### 1. Kurulum

**Seçenek A — Önceden derlenmiş v0.1.0 ikili dosyalarını indirin** ([tüm sürümler ve `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)):

| Platform | Masaüstü Uygulaması (menü çubuğu / sistem tepsisi + canlı önizleme) | Tek Dosyalık CLI |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *(iOS desteği dahil)* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *(iOS desteği dahil)* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> v0.1.0 derlemeleri henüz kod imzalı veya noter onaylı (notarized) değildir. macOS'ta ilk açılışta `skyphone.app` üzerine sağ tıklayıp **Aç** seçin (veya `xattr -dr com.apple.quarantine /Applications/skyphone.app` çalıştırın). Windows'ta SmartScreen görünürse **Ek bilgi → Yine de çalıştır** seçeneğine tıklayın. Android kontrolü için `PATH` içinde `adb` ([Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)) bulunmalıdır.

**Seçenek B — Kaynak koddan derleyin** (Rust **1.85+**):

```bash
# macOS sistem bağımlılıkları
brew install opus pkg-config android-platform-tools

# Ubuntu / Debian sistem bağımlılıkları
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Tek dosyalık CLI'ı derle ve kur (iOS Simulator desteği için `--features ios` ekleyin)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. Oturum açın

```bash
skyphone login                   # Önerilen: tarayıcınızı + localhost geri çağrı sayfasını açar
skyphone login --import-codex    # Veya Codex CLI oturumunu yeniden kullanır (~/.codex/auth.json veya bir yol belirtin)
skyphone login --manual          # SSH / başsız ortam: URL'yi herhangi bir tarayıcıda açın, yönlendirilen geri çağrı URL'sini yapıştırın

skyphone login --status          # Planı, sona erme tarihini ve kimlik bilgisi yolunu kontrol edin (asla belirteçleri yazdırmaz)
skyphone login --force           # Hesap değiştir / yeniden kimlik doğrula
skyphone logout                  # ~/.skyphone/auth.json dosyasını kaldırır (harici --auth-file yollarını asla silmez)
```

Kimlik bilgileri `~/.skyphone/auth.json` dosyasına kaydedilir (`0600`, otomatik yenilenir). `--auth-file <path>` veya `SKYPHONE_AUTH_FILE` ile değiştirilebilir.

### 3. Konuşun, betik yazın veya tek adımda başlatın

```bash
# İki komutluk klasik: telefonunuzla konuşun (varsayılan sesli; terminale istediğiniz zaman metin yazabilirsiniz)
skyphone run

# Veya tek komutla kurulum ve başlatma: otomatik giriş, adb başlatma, emülatör otomatik bağlanma, ön indirme, temizlik
skyphone up --voice
skyphone up --voice --mic phone   # bilgisayar yerine Android 11+ telefonun mikrofonuna konuşun
skyphone up --voice --speed ultrafast   # en düşük gecikmeli ses katmanı (10 kata kadar kota kullanımı)

# Süre sınırlı tek bir talimat çalıştırır ve tamamlanınca çıkar
skyphone run --once --max-duration 60 --text "Ayarları aç ve pil kullanımını kontrol et"

# Oturum açmadan scrcpy videosunu + telefon sesini yerel olarak doğrulayın
skyphone run --dry-run --phone-audio
```

### 4. Kablosuz ADB ve emülatör hazır ayarları

```bash
# Android 11+ kablosuz hata ayıklama (eşleştirme kodu ekranda gösterilmeden girilir)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# Tek tıkla emülatör hazır ayarları
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox: 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# Cihazları, katlanabilir ekranları ve anlaşılan akış boyutlarını inceleyin
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ Masaüstü Uygulaması (macOS & Windows)

<div align="center">

<img src="../assets/app-connected.png" alt="Canlı telefon önizlemesi ve sesli/yazılı kontrollerle skyphone masaüstü uygulaması" width="920" />

Terminal yerine görsel bir pencere mi tercih edersiniz? Yerel masaüstü uygulaması, menü çubuğu / sistem tepsisi simgesini gerçek zamanlı telefon önizlemesiyle birleştirir —— ChatGPT ile giriş yapın, USB, kablosuz ADB veya emülatörle bağlanın ve konuşarak ya da yazarak Skydive'ın ekranınızı kontrol etmesini izleyin. **[Masaüstü Uygulaması v0.1.0 İndir](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="ChatGPT OAuth ve Codex CLI içe aktarma seçenekleriyle giriş ekranı" width="440" /> <img src="../assets/app-idle.png" alt="USB, kablosuz ADB ve iOS Simulator aygıtlarını tarayan bağlantı ekranı" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## Yapay Zeka Ajanlarıyla Kullanım

Birlikte gelen [`skyphone` becerisini](../../skills/skyphone/SKILL.md) ve stdio MCP sunucusunu bir kez kaydedin; kodlama ajanınız telefonunuzu kendi kendine teşhis edip yönetsin:

```bash
# 1. Mevcut ajan kök dizinlerine SKILL.md kurar (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# Seçenekler: --agent codex|claude|agents|all · --dir <yol> · --print · --force

# 2. skyphone MCP sunucusunu kaydeder (mevcut yapılandırmayı .bak olarak yedekler)
skyphone mcp install --agent codex      # ~/.codex/config.toml yazar
skyphone mcp install --agent claude     # ./.mcp.json ile birleştirir
skyphone mcp install --agent cursor     # ./.mcp.json ile birleştirir

# 3. Ajan dostu sağlık kontrolü çalıştırır (çalıştırılabilir `fix` komutları içeren JSON checks[])
skyphone doctor --json
```

Ardından ajanınıza doğal bir dille talimat verin — örneğin *"Telefonuma bağlan ve pil kullanımını kontrol etmek için Ayarları aç"*. Ajan şunları yapacaktır:

1. **Kurulumu kendi kendine onarma:** `skyphone doctor --json` çalıştırır ve başarısız her kontrolün `fix` komutunu yürütür (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch` veya `skyphone doctor --fix`).
2. **Eylem ve doğrulama:** süre sınırlı görevler (`skyphone run --text "..." --once --max-duration 60`) çalıştırır veya doğrudan MCP araçlarını çağırır (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`).
3. **İstendiğinde arka planda kalma:** `skyphone up --voice --daemon` başlatır, `skyphone status --json` ile durumu inceler ve `skyphone stop --all` ile temizlik yapar.

### Birlikte gelen MCP araçları (`skyphone mcp`, protokol `2024-11-05`)

| Araç | Ne yapar | Skydive oturumu gerekli mi? |
| :--- | :--- | :---: |
| `list_devices` | Çevrimiçi cihazları, modeli, işletim sistemi sürümünü, çözünürlüğü ve ekranları listeler | Hayır |
| `screenshot` | Mevcut ekranı PNG görüntüsü olarak yakalar | Hayır |
| `tap` / `swipe` | `GeometrySnapshot` üzerinden eşlenen koordinat dokunuşu veya süreli kaydırma | Hayır |
| `tap_text` | Metin / content-desc ile bir UIAutomator öğesini bulur ve merkezine dokunur | Hayır |
| `launch_app` | Paket adı veya takma adla uygulama başlatır (`wechat`, `camera`, `settings`, ...) | Hayır |
| `nav` | Sistem gezinmesi (`back`, `home`, `recents`, `notifications`) | Hayır |
| `start_session` | Gerçek zamanlı Skydive oturumu başlatır (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | Evet |
| `send_instruction` | Çalışan bir oturuma takip metni gönderir | Evet |
| `stop_session` | Bir cihazın oturumunu veya tüm etkin oturumları durdurur | — |

---

<a id="how-skyphone-works"></a>

## skyphone Nasıl Çalışır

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

| Temel Sütun | Mekanizma | Neden önemli |
| :--- | :--- | :--- |
| **Dönüştürmeden medya aktarımı** | Telefonun MediaCodec birimi bir kez kodlar; `skyphone`, Annex-B NALU'larını sönümlenmiş PLI/FIR anahtar kare sıfırlamaları ve IDR keepalive ile RTP'ye paketler. | Ana makinede FFmpeg/GStreamer kod çözme-yeniden kodlama döngüsü yok; ~%2 CPU ve ekrandan modele bir saniyenin altında gecikme. |
| **Atomik 3 katmanlı geometri** | `ArcSwap<GeometrySnapshot>`, model mantıksal boyutlarını, kodlanmış video boyutlarını ve döndürme dönemini fiziksel piksellere atomik olarak bağlar. | Döndürme, katlanabilir ekran geçişleri ve çözünürlük ölçekleme sırasında model dokunuşları piksel hassasiyetinde kalır. |
| **Dayanıklı oturumlar** | `--reconnect-policy never\|scrcpy-only\|always` (etkileşimli modda varsayılan `always`, `--once` ile `never`), üstel geri çekilmeli `--max-retries 6`. | `scrcpy-only`, WebRTC oturumunu canlı tutarken kopan telefon akışını yeniden başlatır. |
| **Çoklu cihaz yalıtımı** | Cihaz başına rastgele `scid` (`localabstract:scrcpy_<scid>`), dinamik `adb forward` portu, `GeometryTracker` ve `SessionRegistry` kaydı. | `--device A --device B`, soket veya koordinat çakışması olmadan eşzamanlı oturumlar yürütür. |
| **İnsan benzeri giriş ve metin** | Kenardan geri/ana ekran/son uygulamalar hareketleri, iki parmakla yakınlaştırma, ataletli hızlı kaydırma, uzun basma ve otomatik pano geri yüklemeli UTF-8 yapıştırma. | Modern hareket gezinmesini ve ASCII dışı mesajlaşmayı kutudan çıkar çıkmaz destekler. |

---

<a id="speed-tiers-and-latency"></a>

## Hız katmanları ve gecikme

Gecikme ile kota arasında denge kurmak için `run` / `up` / `serve` üzerinde `--speed` (veya MCP `start_session` içinde `speed`) seçin:

| Bayrak | `session.model` | Davranış | Kota etkisi |
| :--- | :--- | :--- | :--- |
| `--speed default` *(varsayılan)* | `sd-fast` | QA, otomasyon ve uzun oturumlar için dengeli yanıt hızı | 1× temel düzey |
| `--speed ultrafast` | `sd-ultrafast` | Etkileşimli sesli kontrol için en düşük yanıt gecikmesi | **10 kata kadar** kota kullanımı (OpenAI'a göre) |
| `--model <slug>` | `<slug>` | Açık model geçersiz kılma (`--speed` üzerinde önceliklidir; `^[a-z0-9][a-z0-9_-]{0,63}$` ile eşleşmelidir) | Modele bağlıdır |

Adım başına düşünme derinliğini ayarlamak için `--reasoning low|medium|high|xhigh` (varsayılan `low`) ile birleştirin.

### Ölçülen performans ve doğrulama

| Metrik | Ölçülen / Varsayılan | Kapsam ve notlar |
| :--- | :--- | :--- |
| **Başlangıçtan oturum hazır olana kadar** | **~1.4–2.3 s** | Yerel Android cihaz + test edilen donanım/ağ üzerinde WebRTC el sıkışması |
| **Adım başına medyan eylem aralığı** | **~0.93 s** | Model komutundan scrcpy enjeksiyonuna uçtan uca döngü |
| **Android video CPU / kare hızı** | **~2% CPU · 17–24 fps** | Donanımsal H.264 doğrudan geçişi; ana makinede video kod çözme yok |
| **Android kontrol enjeksiyonu** | **~2 ms** | Yerel scrcpy kontrol soketine yazma |
| **USB / kablosuz akış katmanları** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | RTCP kaybı ve RTT tabanlı uyarlanabilir bit hızı (`--no-adaptive-bitrate` ile kapatılır) |
| **iOS Simulator hattı** | **~19.7 fps · ~49 ms capture+encode** | iPhone 17 Simulator (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; W3C dokunma HTTP RTT ~0,58 sn |
| **Otomatik doğrulama** | **120+ test · Ubuntu + macOS CI** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([iş akışı](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## Özellik Matrisi

| Yetenek | Android (USB / Kablosuz) | Emülatörler (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| H.264 video yukarı akışı (`packetization-mode=1`) | **Dönüştürmeden** (`scrcpy` v5.1) | **Dönüştürmeden** | WDA MJPEG → OpenH264 (**Simulator'da doğrulandı**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` veya SDP ile anlaşılan H.265 uç noktaları; SDP kontrollü otomatik yedekleme (`--no-codec-fallback` ile kapatılır) | Evet | Hayır |
| Çözünürlük / döndürme / katlanabilir uyumu | Evet (`--displays`, `--display`, otomatik takip) | Evet | @2x/@3x UIKit nokta eşlemesi, dikey ve yatay |
| Dokunma, sürükleme, kaydırma, hareketler, yakınlaştırma, fiske | Evet (32B çok işaretçili scrcpy kontrolü) | Evet | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| Ses girişi (`cpal` + Opus 48 kHz) | Evet (etkileşimli `run` içinde varsayılan) | Evet | Evet (`run --ios`) |
| Telefon mikrofonu girişi (`--mic phone`, Android 11+) | Evet (scrcpy `audio_source=mic` Opus) | Evet | Hayır |
| Telefon sesi yukarı akışı (`--phone-audio`, Android 11+) | Evet (scrcpy Opus soketi, mikrofonla karıştırılmış) | Evet | Hayır |
| UIAutomator hibrit temellendirme (`--uiautomator`, `tap_text`) | Evet | Evet | Hayır |
| Hızlı uygulama başlatma (`skyphone open`, `launch_app`) | Evet (20+ CN/EN takma adı + markaya göre kamera algılama) | Evet | Evet (`skyphone open settings --device <udid>`) |
| UTF-8 yapıştırma + pano geri yükleme | Evet (`--no-clipboard-restore` ile devre dışı bırakılır) | Evet | WDA pano / metin eylemleri |
| Keşif ve eşleştirme | `adb`, kablosuz `pair` / `connect`, geri çekilmeli yeniden bağlanma | Tek tıkla hazır ayarlar | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| MCP sunucusu, Agent Skill, HTTP API, çoklu cihaz | Evet | Evet | `DeviceAdapter` aracılığıyla |

---

<a id="ios-simulator-and-device-support"></a>

## iOS Simulator ve Cihaz Desteği

`--features ios` ile derleyin (veya bunu içeren macOS v0.1.0 CLI'ı indirin; akıcı MJPEG kod çözme ve OpenH264 kodlama için derlerken `--release` kullanın) ve açık bir simülatörde WebDriverAgent çalıştırın (`CODE_SIGNING_ALLOWED=NO`, Apple ID gerekmez):

```bash
# macOS'ta OpenH264 C++ kaynaklarının sistem başlıklarını bulması için SDKROOT ayarlayın
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# adb'ye ihtiyaç duymadan açık iOS simülatörlerini / cihazlarını keşfedin
./target/release/skyphone devices --platform ios

# WDA MJPEG → OpenH264 video hattını çevrimdışı ölçün
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# WDA üzerinden gerçek zamanlı Skydive kontrolü (SKYPHONE_WDA_URL veya http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "Ayarları aç ve aşağı kaydır" --once

# iOS'ta hızlı uygulama başlatma
./target/release/skyphone open settings --device <simulator-udid>
```

- **iOS Simulator'da doğrulandı:** **iPhone 17 Simulator (iOS 27.2)** üzerinde uçtan uca test edildi — WDA MJPEG yakalama → OpenH264 Baseline Annex-B → WebRTC, 3 katmanlı koordinat eşlemesi (`IosCoordMapper`: model karesi → kodlanmış pikseller → UIKit noktaları) ve `com.apple.Preferences` içinde WDA W3C Actions ile dokunma ve kaydırma. CI, deterministik sahte WDA + sahte Skydive WebRTC testlerini çalıştırır (`tests/ios_simulator.rs`).
- **Fiziksel iPhone (henüz donanımda doğrulanmadı):** Geliştirici Modu açık, güvenilir/eşleştirilmiş bir cihaz, imzalı bir WebDriverAgent derlemesi ve iOS 17+ sürümlerinde `8100`/`9100` portlarını yönlendiren bir CoreDevice tüneli (`pymobiledevice3 remote start-tunnel` veya `go-ios tunnel start`) gerektirir. Yazılımsal OpenH264 kodlama ve WDA HTTP eylemleri, Android'in dönüştürmeden çalışan scrcpy kanalına göre daha yüksek gecikmeye sahiptir.

---

<a id="command-reference"></a>

## Komut Referansı

Genel bayraklar (herhangi bir alt komuttan önce veya sonra): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`; sırasıyla `PATH`, `SKYPHONE_ADB` ve MuMu'nun paketindeki `adb`'ye başvurur).

### Kimlik Doğrulama
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - Varsayılan olarak tarayıcı üzerinden ChatGPT'ye karşı OAuth 2.0 PKCE (tıklanabilir URL, `localhost:1455/auth/callback` üzerinde yerel geri çağrı sayfası ve Free veya aboneliği olmayan hesaplarda ücretli abonelik uyarısı). `--manual`, SSH/başsız ortamlarda geri çağrı URL'sini yapıştırır; `--force`, geçerli kimlik bilgileri olsa bile yeniden giriş yapar; `--status` planı/sona ermeyi/yolu yazdırır ve oturum kapalıysa sıfırdan farklı kodla çıkar.
- **`skyphone logout`**
  - `~/.skyphone/` içindeki kayıtlı kimlik bilgilerini kaldırır; harici `--auth-file` yollarını silmeyi reddeder.

### Ajan kurulumu ve arka plan oturumları
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - İkili dosyayı, kimlik doğrulamayı, ağı, `adb`'yi, cihazları, `scrcpy_server`'ı, cihaz durumunu ve mikrofonu kontrol eder; `ok` / `warn` / `fail` ile birlikte çalıştırılabilir `fix` komutları döndürür. `--prefetch` `scrcpy-server`'ı indirir; `--fix` sahipsiz scrcpy `app_process` süreçlerini ve eski `adb forward` kayıtlarını temizler.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - Tek komutla başlatma: oturum kontrolü (`--import-codex` veya etkileşimsiz stdin ile Codex kimlik bilgilerini otomatik içe aktarır), `adb start-server`, emülatör otomatik bağlanma, scrcpy ön indirme, kalıntı temizliği, ardından `run`. `--daemon`, `~/.skyphone/run/<serial>.pid` ve `<serial>.log` içine ayrılarak arka planda çalışır.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Arka plandaki `up --daemon` oturumlarını inceler ve düzgünce durdurur (`SIGTERM`).
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Birlikte gelen [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) dosyasını mevcut ajan beceri dizinlerine kurar (varsayılan `all`; `--force` olmadan asla üzerine yazmaz).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - MCP istemci yapılandırmasını yazar veya birleştirir (mevcut dosyaları `.bak` olarak yedekler, zaten yapılandırılmışsa atlar).

### Cihazlar, uygulamalar ve gezinme
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Android 11+ kablosuz hata ayıklama eşleştirmesi (`SKYPHONE_PAIR_CODE` ortam değişkeni desteklenir).
- **`skyphone connect <ip:port|preset>`** — Kablosuz ADB bağlantısı; hazır ayarlar: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Android ve/veya iOS cihazları, DPI/noktaları, akış boyutunu ve ekranları listeler (`--platform ios`, `--features ios` gerektirir).
- **`skyphone open <app|package> [--device <serial|udid>]`** — Paket veya takma adla başlatır (`wechat`, `alipay`, marka algılamalı `camera`, `settings` ve 20+ CN/EN uygulama takma adı).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — Sistem hareketleri veya tuş olayları enjekte eder.

### Gerçek zamanlı oturumlar ve sunucular
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Bir veya daha fazla eşzamanlı gerçek zamanlı sesli/metin oturumu başlatır (varsayılanlar: USB `4 Mbps @ 24 fps`, kablosuz `2 Mbps @ 15 fps`). `--ios`, WebDriverAgent aracılığıyla bir iOS simülatörünü/cihazını hedefler (`SKYPHONE_WDA_URL`, varsayılan `http://127.0.0.1:8100`).`--mic computer|phone` ses mikrofonunu seçer (varsayılan `computer`; `phone`, Android 11+ cihaz mikrofonunu scrcpy `audio_source=mic` ile alır, gerekirse `mic-voice-communication` / `mic-voice-recognition` kaynaklarına geri düşer; `--phone-audio` ile birlikte kullanılamaz ve `--ios` desteklemez).
  - **Kodek ve yedekleme:** Skydive (`/realtime/sd`) şu anda yalnızca **H.264** anlaşması yapmaktadır; `--video-codec h265`, `--dry-run` veya SDP yanıtı H.265 anlaşması yapan uç noktalar içindir. H.264 takılırsa, otomatik yedekleme yalnızca uzak SDP H.265 anlaşması yaptığında H.265'e geçer (aksi takdirde H.264 yakalama yeniden başlatılır); `--no-codec-fallback` bu otomatik yedekleme/yeniden başlatmayı devre dışı bırakır.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Claude Code, Codex, Cursor ve diğer MCP istemcileri için stdio JSON-RPC 2.0 MCP sunucusunu çalıştırır.`start_session`, `"mic": "computer|phone"` kabul eder (geçersiz değerler hata döndürür).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - Yerel HTTP API: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` veya tümü için `{}`).

---

<a id="prerequisites-and-limits"></a>

## Ön Koşullar ve Sınırlar

- **scrcpy-server v5.1:** İlk kullanımda `~/.skyphone/bin/scrcpy-server-v5.1` konumuna SHA-256 doğrulamasıyla otomatik indirilir (`SKYPHONE_SCRCPY_SERVER` ile değiştirilebilir veya `skyphone doctor --prefetch` kullanılabilir).
- **ChatGPT planı:** `/realtime/sd` model güdümlü oturumlar **ChatGPT Plus, Pro ve ProMax** ile çalışır; etkin bir ücretli ChatGPT aboneliği gereklidir (Free hesaplar gerçek zamanlı Skydive kontrolünü desteklemez).
- **Skydive video kodeği:** `/realtime/sd` SDP yanıtları şu anda yalnızca **H.264** anlaşması yapmaktadır — Skydive oturumları için `--video-codec h264` olarak bırakın. H.265, `--dry-run` ve SDP yanıtında H.265 anlaşması yapan uç noktalar için desteklenir.
- **Android üretici güvenlik ayarları (video çalışıyor, dokunuşlar etkisiz):**
  - **Xiaomi / Redmi / POCO:** Geliştirici seçeneklerinde *USB hata ayıklama (Güvenlik ayarları)* seçeneğini etkinleştirin.
  - **OPPO / OnePlus / realme:** Geliştirici seçeneklerinde USB simüle dokunuşları ve *İzin izlemeyi devre dışı bırak* seçeneğini etkinleştirin.
  - **vivo / iQOO:** Geliştirici seçeneklerinde *USB simüle tıklamalar* seçeneğini etkinleştirin.
  - `skyphone`, `INJECT_EVENTS` / `SecurityException` hatalarını algılar ve oturumu kapatmadan markaya özel yönergeleri günlüğe kaydeder.
- **`FLAG_SECURE` ekranları:** Bankacılık, ödeme ve parola sayfaları Android tasarımı gereği siyah kareler iletir. `skyphone` engellemeyen bir ipucu kaydeder (`--secure-hint false` ile susturulur); kimlik bilgilerini telefonda elle girin, güvenli sayfa kapandığında oturum otomatik olarak devam eder.
- **macOS mikrofonu:** *Sistem Ayarları → Gizlilik ve Güvenlik → Mikrofon* altından terminalinize / IDE'nize Mikrofon izni verin veya `--text` kullanın.
- **Yerleşik eylem sınırlaması yok:** Onay iletişim kutuları, uygulama izin/engel listeleri veya hız sınırları yoktur. Durdurma kontrolleri `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop` ve MCP `stop_session`'dır.

---

<a id="faq"></a>

## Sıkça Sorulan Sorular

<details>
<summary><strong>skyphone'u ChatGPT Plus veya bir API anahtarıyla kullanabilir miyim?</strong></summary>

Evet — **ChatGPT Plus, Pro ve ProMax** etkin bir ücretli abonelikle çalışır. Gerçek zamanlı kontrol, platform API anahtarı yerine ChatGPT oturumunuzu (tarayıcı OAuth veya içe aktarılan Codex CLI kimlik bilgileri) kullanarak `/realtime/sd` uç noktasını çağırır. Free hesaplar Skydive oturumları için ücretli aboneliğe ihtiyaç duyar. Doğrudan MCP cihaz araçları (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) Skydive kullanmaz ve abonelik olmadan çalışır.
</details>

<details>
<summary><strong>Uzak bir sunucuda veya Codex CLI içinde nasıl oturum açarım?</strong></summary>

Codex içinde (veya `~/.codex/auth.json` bulunan herhangi bir makinede) `skyphone login --import-codex` çalıştırın — veya stdin etkileşimli olmadığında Codex kimlik bilgilerini otomatik içe aktaran `skyphone up` komutunu çalıştırın. SSH/başsız ortamlarda `skyphone login --manual` çalıştırın, yazdırılan URL'yi herhangi bir tarayıcıda açın ve yönlendirilen `http://localhost:1455/auth/callback?code=...&state=...` adresini terminale geri yapıştırın (tarayıcı sayfasının yüklenememesi beklenen bir durumdur).
</details>

<details>
<summary><strong>Ödeme veya parola sayfalarında ekran neden kararıyor?</strong></summary>

Bu uygulamalar pencerelerini Android'in `FLAG_SECURE` bayrağıyla işaretler; bu bayrak işletim sistemi düzeyinde ekran görüntüsü almayı engellediği için `scrcpy` siyah kareler alır. Güvenli adımı telefonda elle tamamlayın; `skyphone` WebRTC oturumunu açık tutar ve normal kareler döner dönmez devam eder.
</details>

<details>
<summary><strong>skyphone mesaj göndermeden veya satın alma yapmadan önce onay ister mi?</strong></summary>

Hayır. `skyphone` kasıtlı olarak engellemeyen bir yapıdadır: ADB'nin yansıtabildiği her ekran model tarafından çalıştırılabilir. Sınırları belli istemler kullanın, önce ikincil cihazlarda veya emülatörlerde test edin ve oturumları gerektiğinde `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop` veya MCP `stop_session` ile hemen durdurun.
</details>

---

<a id="contributing"></a>

## Katkıda Bulunma

Katkılar memnuniyetle karşılanır — özellikle gerçek cihaz uyumluluk raporları, hareket/çözünürlük uç durumları ve MCP araç iyileştirmeleri. Bir pull request açmadan önce [CI](../../.github/workflows/ci.yml) ile aynı kontrolleri çalıştırın:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Marka varlıkları [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (buzlu cam uygulama simgesi) ve [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (tek renkli menü çubuğu / favicon şablonu) dosyalarında bulunur.

## 🧩 [@qybaihe](https://github.com/qybaihe) Tarafından Geliştirilen Diğer Projeler

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — Yazılım sürümlerinizi yapay zeka tersine mühendislik ajanlarına karşı koruyan açık kaynaklı Counter-REA mavi savunma MCP &amp; CLI aracı.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Yapay zeka botlarını çok ajanlı iş birliği odaları ve onay kontrollü yerel MCP ile birleştiren yerel masaüstü ve mobil çalışma alanı.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Küçük bir muhakeme çekirdeğine sahip kodlama ajanı çalışma ortamı.

<a id="license"></a>

## Lisans

ChatGPT ve Skydive, OpenAI'ın ticari markalarıdır.

Tercihinize göre [MIT Lisansı](../../LICENSE) veya [Apache Lisansı, Sürüm 2.0](../../LICENSE) altında çift lisanslıdır. Telif hakkı skyphone katkıcılarına aittir.

## Yıldız Geçmişi

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

Destek topluluğu: [LINUX DO](https://linux.do)

</div>
