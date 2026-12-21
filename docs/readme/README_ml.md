<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · **മലയാളം** · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="skyphone ലോഗോ" width="88" />

# skyphone

### **ChatGPT Skydive → നിങ്ങളുടെ Android ഫോൺ. ശബ്ദമോ ടെക്‌സ്റ്റോ നൽകൂ, മില്ലിസെക്കൻഡിൽ ടാപ്പ് പ്രവർത്തനം.**

**ഏതു Android ഫോണിലോ എമുലേറ്ററിലോ iPhone-ലോ ChatGPT Skydive എത്തിക്കുന്ന Rust-ൽ എഴുതിയ CLI ആപ്പ് — ഹാർഡ്‌വെയർ എൻ‌കോഡ് ചെയ്ത H.264 ട്രാൻസ്‌കോഡിംഗ് ഇല്ലാതെ നേരിട്ട് WebRTC വഴി, റെസല്യൂഷനിനനുസരിച്ചുള്ള നിയന്ത്രണം, AI ഏജന്റുകൾക്കായി ഒറ്റ ക്ലിക്കിൽ MCP &amp; Skill സജ്ജീകരണം.**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/%E0%B4%B1%E0%B4%BF%E0%B4%B2%E0%B5%80%E0%B4%B8%E0%B5%8D-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/%E0%B4%B5%E0%B5%80%E0%B4%A1%E0%B4%BF%E0%B4%AF%E0%B5%8B-H.264_%E0%B4%9F%E0%B5%8D%E0%B4%B0%E0%B4%BE%E0%B5%BB%E0%B4%B8%E0%B5%8D%E2%80%8C%E0%B4%95%E0%B5%8B%E0%B4%A1%E0%B4%BF%E0%B4%82%E0%B4%97%E0%B5%8D_%E0%B4%87%E0%B4%B2%E0%B5%8D%E0%B4%B2%E0%B4%BE%E0%B4%A4%E0%B5%86-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_%E0%B4%9F%E0%B5%82%E0%B4%B3%E0%B5%81%E0%B4%95%E0%B5%BE-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/%E0%B4%9F%E0%B5%86%E0%B4%B8%E0%B5%8D%E0%B4%B1%E0%B5%8D%E0%B4%B1%E0%B5%81%E0%B4%95%E0%B5%BE-120%2B_%E0%B4%93%E0%B4%9F%E0%B5%8D%E0%B4%9F%E0%B5%8B%E0%B4%AE%E0%B5%87%E0%B4%B1%E0%B5%8D%E0%B4%B1%E0%B4%A1%E0%B5%8D-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/%E0%B4%B2%E0%B5%88%E0%B4%B8%E0%B5%BB%E0%B4%B8%E0%B5%8D-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 ഔദ്യോഗിക വെബ്‌സൈറ്റ്](https://skyphone.timoz.me) · [⬇️ v0.1.0 ഡൗൺലോഡ് ചെയ്യുക](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 കമാൻഡ് റഫറൻസ്](#command-reference) · [⚖️ ലൈസൻസ്](#license)**

[ഒറ്റ വാചകത്തിൽ സജ്ജീകരണം](#one-sentence-setup) · [വേഗത്തിൽ തുടങ്ങാം](#quick-start) · [ഡെസ്‌ക്‌ടോപ്പ് ആപ്പ്](#desktop-app) · [AI ഏജന്റുകൾ](#use-with-ai-agents) · [പ്രവർത്തന രീതി](#how-skyphone-works) · [വേഗതയും ലേറ്റൻസിയും](#speed-tiers-and-latency) · [ഫീച്ചർ മാട്രിക്സ്](#feature-matrix) · [iOS പിന്തുണ](#ios-simulator-and-device-support) · [കമാൻഡുകൾ](#command-reference) · [പരിധികൾ](#prerequisites-and-limits) · [ചോദ്യോത്തരങ്ങൾ](#faq)

</div>

---

> [!IMPORTANT]
> **സബ്‌സ്‌ക്രിപ്ഷൻ ആവശ്യകത:** തത്സമയ Skydive നിയന്ത്രണത്തിന് **സജീവമായ പേയ്ഡ് ChatGPT സബ്‌സ്‌ക്രിപ്ഷൻ ആവശ്യമാണ് — Plus, Pro, ProMax എന്നിവയെല്ലാം പിന്തുണയ്ക്കുന്നു**. നിങ്ങളുടെ ChatGPT അക്കൗണ്ട് ഉപയോഗിച്ച് സൈൻ ഇൻ ചെയ്യുക (ബ്രൗസർ OAuth അല്ലെങ്കിൽ ഇംപോർട്ട് ചെയ്ത Codex CLI ക്രെഡൻഷ്യലുകൾ); തത്സമയ സെഷനുകൾക്ക് Free അക്കൗണ്ടുകൾ അപ്‌ഗ്രേഡ് ചെയ്യണം. നേരിട്ടുള്ള MCP ഡിവൈസ് ടൂളുകൾ (`screenshot`, `tap`, `swipe`, `launch_app`) Skydive ഇല്ലാതെയും പ്രവർത്തിക്കും.
>
> **അധികാരപ്പെടുത്തിയ ഉപയോഗത്തിന് മാത്രം:** `skyphone`-ൽ സ്ഥിരീകരണ സന്ദേശങ്ങളോ ആപ്പ് അനുമതി പട്ടികയോ നിരക്ക് പരിധിയോ ഇല്ല — ADB-ക്ക് സ്‌ക്രീൻ മിറർ ചെയ്യാൻ കഴിഞ്ഞാൽ മോഡലിന് അത് നിയന്ത്രിക്കാനും കഴിയും. നിങ്ങളുടെ സ്വന്തമോ അനുമതിയുള്ളതോ ആയ ഡിവൈസുകളിലും അക്കൗണ്ടുകളിലും മാത്രം ഇത് ഉപയോഗിക്കുക; `Ctrl+C` / `skyphone stop` എല്ലായ്പ്പോഴും കൈകൊള്ളുന്ന വിധം സൂക്ഷിക്കുക.

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — നിങ്ങളുടെ Android ഫോണിൽ Skydive. ട്രാൻസ്‌കോഡിംഗ് ഇല്ലാത്ത H.264 WebRTC വഴി ChatGPT Skydive ശബ്ദ-ടെക്‌സ്റ്റ് നിയന്ത്രണം Android-ലേക്കും iPhone-ലേക്കും കൊണ്ടുവരുന്ന Rust CLI ആപ്പ്." width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 AI ഏജന്റിന് ഒറ്റ വാചകത്തിൽ ഏൽപ്പിക്കാവുന്ന സജ്ജീകരണം

Codex അല്ലെങ്കിൽ Claude Code ഉപയോഗിക്കുന്നുണ്ടോ? ഇൻസ്റ്റാളേഷനും കണക്ഷൻ പരിശോധനയും സ്റ്റാർട്ടപ്പും ഓട്ടോമാറ്റിക്കായി ചെയ്യാൻ താഴെയുള്ള ഒറ്റ വരി പകർത്തി നിങ്ങളുടെ ഏജന്റിന് അയക്കുക:

```text
https://github.com/qybaihe/skyphone സെറ്റപ്പ് ചെയ്ത് സ്റ്റാർട്ട് ചെയ്യൂ (CLI-യും അതിന്റെ Agent Skill/MCP-ഉം ഇൻസ്റ്റാൾ ചെയ്യുക), എന്റെ ADB-യും ഫോൺ കണക്ഷനും പരിശോധിക്കുക, ആദ്യം skyphone login --import-codex വഴി എന്റെ ലോക്കൽ Codex ലോഗിൻ ഉപയോഗിക്കുക (ഇല്ലെങ്കിൽ skyphone login വഴി ബ്രൗസറിൽ ലോഗിൻ ചെയ്യുക), കണക്റ്റ് ആയിക്കഴിഞ്ഞാൽ "സ്റ്റാർട്ടപ്പ് സ്ഥിരീകരിച്ചു" എന്ന് മറുപടി നൽകുക, ഈ GitHub റെപ്പോസിറ്ററിക്ക് ഒരു സ്റ്റാർ നൽകാൻ ഞാൻ ആഗ്രഹിക്കുന്നുണ്ടോ എന്ന് ചോദിക്കുക.
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ ട്രാൻസ്‌കോഡിംഗ് ഇല്ലാത്ത WebRTC
`scrcpy-server` v5.1 (SHA-256 പരിശോധനയോടെ ഓട്ടോ ഡൗൺലോഡ്) ഫോണിന്റെ ഹാർഡ്‌വെയർ MediaCodec ഉപയോഗിച്ച് H.264 ഒരുതവണ മാത്രം എൻ‌കോഡ് ചെയ്യുന്നു. `skyphone` Annex-B സ്ട്രീം നേരിട്ട് RTP (`STAP-A` / `FU-A` / `AP`) ആയി പാക്കറ്റൈസ് ചെയ്യുന്നു; അളന്ന നിലവാരത്തിൽ **~2% CPU**, **17–24 fps**, കൂടാതെ SDP പരിശോധിച്ച H.265 ഫോൾബാക്കും ഉണ്ട്.

</td>
<td width="33%" valign="top">

### 🎯 ഏത് സ്‌ക്രീനിലും കൃത്യമായ ജ്യാമിതി
ഹാർഡ്‌കോഡ് ചെയ്ത റെസല്യൂഷനുകൾ ഇല്ല. `wm size` മുതൽ 16px വരിവിന്യാസമുള്ള ഫ്രെയിമുകളിലേക്ക് (`--max-long-edge 1056`) ആറ്റോമിക് 3-ലെയർ സ്നാപ്ഷോട്ട് (**ലോജിക്കൽ → വീഡിയോ → പിക്സൽ**) വഴി സ്ട്രീമുകൾ സ്കേൽ ചെയ്യുന്നു. പോർട്രെയ്റ്റ്, ലാൻഡ്‌സ്‌കേപ്പ്, ഫോൾഡബിൾ ഡിസ്‌പ്ലേകൾ എന്നിവ തടസ്സമില്ലാതെ മാറാം; അല്ലെങ്കിൽ വേർതിരിഞ്ഞ `scid`-കളിലും പോർട്ടുകളിലും ഒന്നിലധികം ഫോണുകൾ ഒരേസമയം നിയന്ത്രിക്കാം.

</td>
<td width="33%" valign="top">

### 🤖 ഏജന്റുകൾക്കായി തന്നെ രൂപകൽപ്പന ചെയ്തത്
`skyphone skill install`, `skyphone mcp install` എന്നിവ ഒരു ഘട്ടത്തിൽ തന്നെ Codex, Claude Code, Cursor എന്നിവ ബന്ധിപ്പിക്കുന്നു. `skyphone doctor --json` (പ്രവർത്തനക്ഷമമായ `fix` കമാൻഡുകൾ) വഴി ഏജന്റുകൾ സ്വയം പരിശോധിക്കുന്നു, `run --once` കൊണ്ട് പരിധിയുള്ള ജോലികൾ ചെയ്യുന്നു, അല്ലെങ്കിൽ `up --daemon` വഴി പശ്ചാത്തലത്തിൽ തുടരുന്നു.

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## വേഗത്തിൽ തുടങ്ങാം

**ആവശ്യകതകൾ:** `adb`, `libopus` + `pkg-config` (സോഴ്സിൽ നിന്ന് ബിൽഡ് ചെയ്യുമ്പോൾ; Rust **1.85+**), USB ഡിബഗ്ഗിംഗ് ഓണാക്കിയ Android ഡിവൈസ് അല്ലെങ്കിൽ എമുലേറ്റർ, കൂടാതെ **സജീവമായ പേയ്ഡ് ChatGPT സബ്‌സ്‌ക്രിപ്ഷൻ (Plus, Pro, അല്ലെങ്കിൽ ProMax)**.

### 1. ഇൻസ്റ്റാളേഷൻ

**ഓപ്ഷൻ A — മുൻകൂട്ടി ബിൽഡ് ചെയ്ത v0.1.0 ബൈനറികൾ ഡൗൺലോഡ് ചെയ്യുക** ([എല്ലാ റിലീസുകളും `SHA256SUMS.txt`-ഉം](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)):

| പ്ലാറ്റ്‌ഫോം | ഡെസ്‌ക്‌ടോപ്പ് ആപ്പ് (മെനു ബാർ / ട്രേ + തത്സമയ പ്രിവ്യൂ) | ഏക-ഫയൽ CLI |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *(iOS പിന്തുണ ഉൾപ്പെടെ)* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *(iOS പിന്തുണ ഉൾപ്പെടെ)* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> v0.1.0 ബിൽഡുകൾ ഇതുവരെ കോഡ്-സൈൻ ചെയ്തിട്ടില്ല, നോട്ടറൈസ് ചെയ്തിട്ടുമില്ല. macOS-ൽ ആദ്യമായി തുറക്കുമ്പോൾ `skyphone.app`-ൽ റൈറ്റ്-ക്ലിക്ക് ചെയ്ത് **Open** തിരഞ്ഞെടുക്കുക (അല്ലെങ്കിൽ `xattr -dr com.apple.quarantine /Applications/skyphone.app` റൺ ചെയ്യുക). Windows-ൽ SmartScreen കാണപ്പെട്ടാൽ **More info → Run anyway** ക്ലിക്ക് ചെയ്യുക. Android നിയന്ത്രണത്തിന് നിങ്ങളുടെ `PATH`-ൽ `adb` ([Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)) ആവശ്യമാണ്.

**ഓപ്ഷൻ B — സോഴ്സിൽ നിന്ന് ബിൽഡ് ചെയ്യുക** (Rust **1.85+**):

```bash
# macOS സിസ്റ്റം ഡിപൻഡൻസികൾ
brew install opus pkg-config android-platform-tools

# Ubuntu / Debian സിസ്റ്റം ഡിപൻഡൻസികൾ
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# ഏക-ഫയൽ CLI ബിൽഡ് ചെയ്ത് ഇൻസ്റ്റാൾ ചെയ്യുക (iOS സിമുലേറ്റർ പിന്തുണയ്ക്ക് `--features ios` ചേർക്കുക)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. സൈൻ ഇൻ ചെയ്യുക

```bash
skyphone login                   # ശുപാർശ ചെയ്യുന്നത്: ബ്രൗസറും localhost കോൾബാക്ക് പേജും തുറക്കുന്നു
skyphone login --import-codex    # അല്ലെങ്കിൽ Codex CLI ലോഗിൻ വീണ്ടും ഉപയോഗിക്കുക (~/.codex/auth.json അല്ലെങ്കിൽ പാത്ത് നൽകുക)
skyphone login --manual          # SSH / ഹെഡ്‌ലെസ്: ഏത് ബ്രൗസറിലും ലിങ്ക് തുറന്ന് റീഡയറക്‌റ്റ് ചെയ്ത കോൾബാക്ക് URL തിരിച്ച് ഒട്ടിക്കുക

skyphone login --status          # പ്ലാൻ, കാലാവധി, ക്രെഡൻഷ്യൽ പാത്ത് എന്നിവ പരിശോധിക്കുക (ടോക്കണുകൾ ഒരിക്കലും അച്ചടിക്കില്ല)
skyphone login --force           # അക്കൗണ്ട് മാറ്റുക / വീണ്ടും ആധികാരികമാക്കുക
skyphone logout                  # ~/.skyphone/auth.json നീക്കം ചെയ്യുക (ബാഹ്യ --auth-file പാത്തുകൾ ഒരിക്കലും നീക്കം ചെയ്യില്ല)
```

ക്രെഡൻഷ്യലുകൾ `~/.skyphone/auth.json`-ൽ (`0600`, ഓട്ടോമാറ്റിക് റിഫ്രഷ്) സൂക്ഷിക്കുന്നു. `--auth-file <path>` അല്ലെങ്കിൽ `SKYPHONE_AUTH_FILE` ഉപയോഗിച്ച് ഇത് മാറ്റാം.

### 3. സംസാരിക്കുക, സ്ക്രിപ്റ്റ് ചെയ്യുക, അല്ലെങ്കിൽ ഒറ്റ ഘട്ടത്തിൽ സമാരംഭിക്കുക

```bash
# രണ്ട് കമാൻഡുള്ള സാധാരണ രീതി: ഫോണോട് സംസാരിക്കുക (ഡിഫോൾട്ടായി ശബ്ദം; ടെർമിനലിൽ എപ്പോൾ വേണമെങ്കിലും ടൈപ്പ് ചെയ്യാം)
skyphone run

# അല്ലെങ്കിൽ ഒറ്റ കമാൻഡിൽ സെറ്റപ്പും സമാരംഭവും: ഓട്ടോ-ലോഗിൻ, adb സ്റ്റാർട്ട്, എമുലേറ്റർ ഓട്ടോ-കണക്റ്റ്, പ്രീഫെച്ച്, ക്ലീനപ്പ്
skyphone up --voice
skyphone up --voice --mic phone   # കമ്പ്യൂട്ടർ മൈക്കിന് പകരം Android 11+ ഫോണിന്റെ മൈക്കിലേക്ക് സംസാരിക്കുക
skyphone up --voice --speed ultrafast   # ഏറ്റവും കുറഞ്ഞ ലേറ്റൻസിയുള്ള വോയ്സ് ടയർ (10x വരെ ക്വോട്ട)

# സമയപരിധിയുള്ള ഒരു നിർദ്ദേശം റൺ ചെയ്ത് പൂർത്തിയാകുമ്പോൾ പുറത്തുകടക്കുക
skyphone run --once --max-duration 60 --text "സെറ്റിംഗ്സ് തുറന്ന് ബാറ്ററി ഉപയോഗം പരിശോധിക്കുക"

# സൈൻ ഇൻ ചെയ്യാതെ തന്നെ ലോക്കലായി scrcpy വീഡിയോയും ഫോൺ ഓഡിയോയും പരിശോധിക്കുക
skyphone run --dry-run --phone-audio
```

### 4. വയർലെസ് ADB & എമുലേറ്റർ പ്രീസെറ്റുകൾ

```bash
# Android 11+ വയർലെസ് ഡിബഗ്ഗിംഗ് (പയറിംഗ് കോഡ് സ്‌ക്രീനിൽ കാണിക്കാതെ നൽകാം)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# ഒറ്റ ക്ലിക്കിൽ എമുലേറ്റർ പ്രീസെറ്റുകൾ
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox: 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# ഡിവൈസുകൾ, ഫോൾഡബിൾ ഡിസ്‌പ്ലേകൾ, തീരുമാനിച്ച സ്ട്രീം വലുപ്പങ്ങൾ എന്നിവ പരിശോധിക്കുക
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ ഡെസ്‌ക്‌ടോപ്പ് ആപ്പ് (macOS & Windows)

<div align="center">

<img src="../assets/app-connected.png" alt="തത്സമയ ഫോൺ പ്രിവ്യൂയും ശബ്ദ-ടെക്സ്റ്റ് നിയന്ത്രണങ്ങളും ഉള്ള skyphone ആപ്പ്" width="920" />

ടെർമിനലിനുപകരം ഒരു വിഷ്വൽ വിൻഡോ ആണോ ഇഷ്ടം? നേറ്റീവ് ആപ്പ് മെനു ബാർ / സിസ്റ്റം ട്രേ ഐക്കണും ഫോണിന്റെ തത്സമയ പ്രിവ്യൂവും ഒരുമിപ്പിക്കുന്നു —— ChatGPT ഉപയോഗിച്ച് ലോഗിൻ ചെയ്യുക, USB, വയർലെസ് ADB അല്ലെങ്കിൽ എമുലേറ്റർ വഴി കണക്റ്റ് ചെയ്യുക, സംസാരിച്ചോ ടൈപ്പ് ചെയ്തോ Skydive സ്ക്രീൻ നിയന്ത്രിക്കുന്നത് നേരിട്ട് കാണുക. **[ഡെസ്‌ക്‌ടോപ്പ് ആപ്പ് v0.1.0 ഡൗൺലോഡ് ചെയ്യുക](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="ChatGPT ലോഗിൻ, Codex CLI ഇംപോർട്ട് എന്നിവയുള്ള സ്ക്രീൻ" width="440" /> <img src="../assets/app-idle.png" alt="USB, വയർലെസ് ADB, iOS Simulator ഉപകരണങ്ങൾ യാന്ത്രികമായി തിരയുന്ന സ്ക്രീൻ" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## AI ഏജന്റുകളോടൊപ്പം ഉപയോഗിക്കാം

ഉൾക്കൊള്ളിച്ചിരിക്കുന്ന [`skyphone` സ്കിൽ](../../skills/skyphone/SKILL.md)-ഉം stdio MCP സെർവറും ഒരിക്കൽ രജിസ്റ്റർ ചെയ്യുക; ശേഷം നിങ്ങളുടെ കോഡിംഗ് ഏജന്റിന് ഫോൺ സ്വയം പരിശോധിച്ച് നിയന്ത്രിക്കാൻ അനുവദിക്കുക:

```bash
# 1. നിലവിലുള്ള ഏജന്റ് റൂട്ടുകളിലേക്ക് SKILL.md ഇൻസ്റ്റാൾ ചെയ്യുക (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# ഓപ്ഷനുകൾ: --agent codex|claude|agents|all · --dir <പാത്ത്> · --print · --force

# 2. skyphone MCP സെർവർ രജിസ്റ്റർ ചെയ്യുക (നിലവിലുള്ള കോൺഫിഗ് .bak ആയി ബാക്കപ്പ് ചെയ്യുന്നു)
skyphone mcp install --agent codex      # ~/.codex/config.toml എഴുതുന്നു
skyphone mcp install --agent claude     # ./.mcp.json-മായി ലയിപ്പിക്കുന്നു
skyphone mcp install --agent cursor     # ./.mcp.json-മായി ലയിപ്പിക്കുന്നു

# 3. ഏജന്റ്-സൗഹൃദ ഹെൽത്ത് ചെക്ക് റൺ ചെയ്യുക (പ്രവർത്തനക്ഷമമായ `fix` കമാൻഡുകളുള്ള JSON checks[])
skyphone doctor --json
```

അതിനുശേഷം സ്വാഭാവിക ഭാഷയിൽ ചോദിക്കുക — ഉദാഹരണത്തിന് *"എന്റെ ഫോണുമായി കണക്റ്റ് ചെയ്ത് ബാറ്ററി ഉപയോഗം അറിയാൻ സെറ്റിംഗ്സ് തുറക്കൂ"*. ഏജന്റ് ഇങ്ങനെ പ്രവർത്തിക്കും:

1. **സെറ്റപ്പ് സ്വയം ശരിയാക്കുന്നു:** `skyphone doctor --json` റൺ ചെയ്ത് പരാജയപ്പെട്ട ഓരോ പരിശോധനയുടെയും `fix` കമാൻഡ് പ്രവർത്തിപ്പിക്കും (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch` അല്ലെങ്കിൽ `skyphone doctor --fix`).
2. **പ്രവർത്തിച്ച് പരിശോധിക്കുന്നു:** പരിധിയുള്ള ജോലികൾ (`skyphone run --text "..." --once --max-duration 60`) റൺ ചെയ്യുകയോ നേരിട്ട് MCP ടൂളുകൾ (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`) വിളിക്കുകയോ ചെയ്യും.
3. **ആവശ്യപ്പെട്ടാൽ പശ്ചാത്തലത്തിൽ തുടരുന്നു:** `skyphone up --voice --daemon` സമാരംഭിക്കുക, `skyphone status --json` പരിശോധിക്കുക, `skyphone stop --all` കൊണ്ട് ക്ലീൻ ചെയ്യുക എന്നിവ ചെയ്യും.

### ഉൾക്കൊള്ളിച്ച MCP ടൂളുകൾ (`skyphone mcp`, പ്രോട്ടോകോൾ `2024-11-05`)

| ടൂൾ | എന്താണ് ചെയ്യുന്നത് | Skydive സൈൻ ഇൻ ആവശ്യമോ? |
| :--- | :--- | :---: |
| `list_devices` | ഓൺലൈൻ ഡിവൈസുകൾ, മോഡൽ, OS പതിപ്പ്, റെസല്യൂഷൻ, ഡിസ്‌പ്ലേകൾ എന്നിവ ലിസ്റ്റ് ചെയ്യുന്നു | അല്ല |
| `screenshot` | നിലവിലെ സ്‌ക്രീൻ PNG ചിത്രമായി പകർത്തുന്നു | അല്ല |
| `tap` / `swipe` | `GeometrySnapshot` വഴി മാപ്പ് ചെയ്ത കോർഡിനേറ്റ് ടാപ്പോ സമയം നിശ്ചയിച്ച സ്വൈപ്പോ | അല്ല |
| `tap_text` | ടെക്‌സ്റ്റ് / content-desc വഴി UIAutomator ഘടകം കണ്ടെത്തി മധ്യഭാഗം ടാപ്പ് ചെയ്യുന്നു | അല്ല |
| `launch_app` | പാക്കേജ് നാമം അല്ലെങ്കിൽ അപരനാമം (`wechat`, `camera`, `settings`, ...) വഴി ആപ്പ് തുറക്കുന്നു | അല്ല |
| `nav` | സിസ്റ്റം നാവിഗേഷൻ (`back`, `home`, `recents`, `notifications`) | അല്ല |
| `start_session` | തത്സമയ Skydive സെഷൻ തുടങ്ങുന്നു (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | അതെ |
| `send_instruction` | പ്രവർത്തിക്കുന്ന സെഷനിലേക്ക് അടുത്ത ടെക്‌സ്റ്റ് നിർദ്ദേശം അയക്കുന്നു | അതെ |
| `stop_session` | ഒരു ഡിവൈസിന്റെ സെഷനോ എല്ലാ സജീവ സെഷനുകളോ നിർത്തുന്നു | — |

---

<a id="how-skyphone-works"></a>

## skyphone എങ്ങനെ പ്രവർത്തിക്കുന്നു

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

| പ്രധാന ഘടകം | സംവിധാനം | പ്രാധാന്യം |
| :--- | :--- | :--- |
| **ട്രാൻസ്‌കോഡിംഗ് ഇല്ലാത്ത മീഡിയ** | ഫോണിലെ MediaCodec ഒരിക്കൽ എൻ‌കോഡ് ചെയ്യുന്നു; `skyphone` ഡിബൗൺസ് ചെയ്ത PLI/FIR കീഫ്രെയിം റീസെറ്റുകളും IDR കീപ്പലൈവും ഉപയോഗിച്ച് Annex-B NALU-കളെ RTP-യാക്കി മാറ്റുന്നു. | ഹോസ്റ്റിൽ FFmpeg/GStreamer ഡീകോഡ്-റീഎൻ‌കോഡ് ലൂപ്പ് ഇല്ല; ~2% CPU ഉപയോഗവും സ്‌ക്രീനിൽ നിന്ന് മോഡലിലേക്ക് ഒരു സെക്കൻഡിൽ താഴെ ലേറ്റൻസിയും. |
| **ആറ്റോമിക് 3-ലെയർ ജ്യാമിതി** | `ArcSwap<GeometrySnapshot>` മോഡലിന്റെ ലോജിക്കൽ അളവുകളെയും എൻ‌കോഡ് ചെയ്ത വീഡിയോ അളവുകളെയും റോട്ടേഷൻ എപ്പോക്കിനെയും ഭൗതിക പിക്സലുകളുമായി ആറ്റോമിക്കായി ബന്ധിപ്പിക്കുന്നു. | റോട്ടേഷൻ, ഫോൾഡബിൾ ഡിസ്‌പ്ലേ മാറ്റം, റെസല്യൂഷൻ സ്കേലിംഗ് എന്നിവയിലുടനീളം മോഡലിന്റെ ടാപ്പുകൾ പിക്സൽ തലത്തിൽ കൃത്യമായി നിൽക്കുന്നു. |
| **പ്രതിരോധശേഷിയുള്ള സെഷനുകൾ** | `--reconnect-policy never\|scrcpy-only\|always` (ഇൻ്ററാക്ടീവിൽ ഡിഫോൾട്ട് `always`, `--once`-യോടെ `never`), എക്സ്പോണൻഷ്യൽ ബാക്ക്‌ഓഫോടെ `--max-retries 6`. | `scrcpy-only` WebRTC സെഷൻ നിലനിർത്തിക്കൊണ്ട് തന്നെ വിച്ഛേദിക്കപ്പെട്ട ഫോൺ സ്ട്രീം പുനരാരംഭിക്കുന്നു. |
| **മൾട്ടി-ഡിവൈസ് ഐസൊലേഷൻ** | ഓരോ ഡിവൈസിനും ക്രമരഹിതമായ `scid` (`localabstract:scrcpy_<scid>`), ഡൈനാമിക് `adb forward` പോർട്ട്, `GeometryTracker`, `SessionRegistry` എൻട്രി എന്നിവ. | `--device A --device B` സോക്കറ്റ് അല്ലെങ്കിൽ കോർഡിനേറ്റ് കൂട്ടിമുട്ടലുകളില്ലാതെ സമാന്തര സെഷനുകൾ ഓടിക്കുന്നു. |
| **സ്വാഭാവിക ഇൻപുട്ടും ടെക്‌സ്റ്റും** | അരികിൽ നിന്നുള്ള ബാക്ക്/ഹോം/റീസെന്റ്സ് ആംഗ്യങ്ങൾ, രണ്ടു വിരൽ പിൻച്ച് സൂം, ജഡത്വ ഫ്ലിംഗ്, ദീർഘമായി അമർത്തൽ, ഓട്ടോമാറ്റിക് ക്ലിപ്പ്ബോർഡ് പുനഃസ്ഥാപനത്തോടെ UTF-8 പേസ്റ്റ് എന്നിവ. | ആധുനിക ആംഗ്യ നാവിഗേഷനെയും ASCII അല്ലാത്ത സന്ദേശങ്ങളെയും അധിക ക്രമീകരണമില്ലാതെ കൈകാര്യം ചെയ്യുന്നു. |

---

<a id="speed-tiers-and-latency"></a>

## വേഗത തലങ്ങളും ലേറ്റൻസിയും

ലേറ്റൻസിക്കും ക്വോട്ടയ്ക്കും ഇടയിൽ തുലനം സാധിക്കാൻ `run` / `up` / `serve`-ൽ `--speed` (അല്ലെങ്കിൽ MCP `start_session`-ൽ `speed`) തിരഞ്ഞെടുക്കുക:

| ഫ്ലാഗ് | `session.model` | സ്വഭാവം | ക്വോട്ടയിലെ ആഘാതം |
| :--- | :--- | :--- | :--- |
| `--speed default` *(ഡിഫോൾട്ട്)* | `sd-fast` | QA, ഓട്ടോമേഷൻ, ദൈർഘ്യമേറിയ സെഷനുകൾ എന്നിവയ്ക്ക് തുല്യമായ പ്രതികരണം | 1× അടിസ്ഥാനം |
| `--speed ultrafast` | `sd-ultrafast` | ഇൻ്ററാക്ടീവ് വോയ്സ് നിയന്ത്രണത്തിന് ഏറ്റവും കുറഞ്ഞ പ്രതികരണ ലേറ്റൻസി | **10× വരെ** ക്വോട്ട ഉപയോഗം (OpenAI പ്രകാരം) |
| `--model <slug>` | `<slug>` | മോഡൽ നേരിട്ട് നിർദ്ദേശിക്കൽ (`--speed`-ന് മുന്ഗണന; `^[a-z0-9][a-z0-9_-]{0,63}$` മാതൃകയായിരിക്കണം) | മോഡലിനനുസരിച്ച് |

ഓരോ ഘട്ടത്തിലെയും ചിന്താഗതി ക്രമീകരിക്കാൻ `--reasoning low|medium|high|xhigh` (ഡിഫോൾട്ട് `low`) ഉപയോഗിക്കാം.

### അളന്ന പ്രകടനവും പരിശോധനയും

| അളവ് | അളന്നത് / ഡിഫോൾട്ട് | പരിധിയും കുറിപ്പുകളും |
| :--- | :--- | :--- |
| **തുടക്കം മുതൽ സെഷൻ തയ്യാറാകുന്നത് വരെ** | **~1.4–2.3 s** | ലോക്കൽ Android ഡിവൈസ് + പരീക്ഷിച്ച ഹാർഡ്‌വെയർ/നെറ്റ്‌വർക്കിലെ WebRTC ഹാൻഡ്‌ഷെയ്ക്ക് |
| **ഓരോ ഘട്ടത്തിലെയും മദ്ധ്യമ പ്രവർത്തന ഇടവേള** | **~0.93 s** | മോഡൽ കമാൻഡ് മുതൽ scrcpy ഇഞ്ചക്ഷൻ വരെയുള്ള എൻഡ്-ടു-എൻഡ് ചക്രം |
| **Android വീഡിയോ CPU / ഫ്രെയിം റേറ്റ്** | **~2% CPU · 17–24 fps** | ഹാർഡ്‌വെയർ H.264 പാസ്‌ത്രൂ; ഹോസ്റ്റിൽ വീഡിയോ ഡീകോഡിംഗ് ഇല്ല |
| **Android കൺട്രോൾ ഇഞ്ചക്ഷൻ** | **~2 ms** | ലോക്കൽ scrcpy കൺട്രോൾ സോക്കറ്റിലേക്ക് എഴുതൽ |
| **USB / വയർലെസ് സ്ട്രീം തലങ്ങൾ** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | RTCP നഷ്ടവും RTT-ഉം അടിസ്ഥാനമാക്കിയുള്ള അഡാപ്റ്റീവ് ബിറ്റ്റേറ്റ് (`--no-adaptive-bitrate` ഓഫ് ചെയ്യാൻ) |
| **iOS സിമുലേറ്റർ പൈപ്പ്‌ലൈൻ** | **~19.7 fps · ~49 ms capture+encode** | iPhone 17 സിമുലേറ്റർ (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; W3C ടാപ്പ് HTTP RTT ~0.58 സെക്കൻഡ് |
| **ഓട്ടോമേറ്റഡ് പരിശോധന** | **120+ ടെസ്റ്റുകൾ · Ubuntu + macOS CI** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([വർക്ക്ഫ്ലോ](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## ഫീച്ചർ മാട്രിക്സ്

| സവിശേഷത | Android (USB / വയർലെസ്) | എമുലേറ്ററുകൾ (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| H.264 വീഡിയോ അപ്‌ലിങ്ക് (`packetization-mode=1`) | **ട്രാൻസ്‌കോഡിംഗ് ഇല്ല** (`scrcpy` v5.1) | **ട്രാൻസ്‌കോഡിംഗ് ഇല്ല** | WDA MJPEG → OpenH264 (**സിമുലേറ്ററിൽ പരിശോധിച്ചു**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` അല്ലെങ്കിൽ SDP വഴി H.265 തീരുമാനിക്കുന്ന എൻഡ്‌പോയിന്റുകൾ; SDP-നിയന്ത്രിത ഓട്ടോ-ഫോൾബാക്ക് (`--no-codec-fallback` ഓഫ് ചെയ്യാൻ) | അതെ | അല്ല |
| റെസല്യൂഷൻ / റോട്ടേഷൻ / ഫോൾഡബിൾ പൊരുത്തപ്പെടുത്തൽ | അതെ (`--displays`, `--display`, ഓട്ടോ-ഫോളോ) | അതെ | @2x/@3x UIKit പോയിന്റ് മാപ്പിംഗ്, പോർട്രെയ്റ്റ് & ലാൻഡ്‌സ്‌കേപ്പ് |
| ടച്ച്, ഡ്രാഗ്, സ്ക്രോൾ, ആംഗ്യങ്ങൾ, പിൻച്ച്, ഫ്ലിംഗ് | അതെ (32B മൾട്ടി-പോയിന്റർ scrcpy കൺട്രോൾ) | അതെ | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| വോയ്സ് ഇൻപുട്ട് (`cpal` + Opus 48 kHz) | അതെ (ഇൻ്ററാക്ടീവ് `run`-ൽ ഡിഫോൾട്ട്) | അതെ | അതെ (`run --ios`) |
| ഫോൺ മൈക്രോഫോൺ വോയ്സ് ഇൻപുട്ട് (`--mic phone`, Android 11+) | അതെ (scrcpy `audio_source=mic` Opus) | അതെ | അല്ല |
| ഫോൺ ഓഡിയോ അപ്‌ലിങ്ക് (`--phone-audio`, Android 11+) | അതെ (scrcpy Opus സോക്കറ്റ്, മൈക്കുമായി മിക്സ് ചെയ്തത്) | അതെ | അല്ല |
| UIAutomator ഹൈബ്രിഡ് ഗ്രൗണ്ടിംഗ് (`--uiautomator`, `tap_text`) | അതെ | അതെ | അല്ല |
| വേഗത്തിലുള്ള ആപ്പ് ലോഞ്ച് (`skyphone open`, `launch_app`) | അതെ (20+ CN/EN അപരനാമങ്ങൾ + ബ്രാൻഡ് ക്യാമറ തിരച്ചിൽ) | അതെ | അതെ (`skyphone open settings --device <udid>`) |
| UTF-8 പേസ്റ്റ് + ക്ലിപ്പ്ബോർഡ് പുനഃസ്ഥാപനം | അതെ (`--no-clipboard-restore` ഒഴിവാക്കാൻ) | അതെ | WDA പേസ്റ്റ്‌ബോർഡ് / ടെക്‌സ്റ്റ് പ്രവർത്തനങ്ങൾ |
| കണ്ടെത്തലും പയറിംഗും | `adb`, വയർലെസ് `pair` / `connect`, ബാക്ക്‌ഓഫ് റീകണക്റ്റ് | ഒറ്റ-ക്ലിക്ക് പ്രീസെറ്റുകൾ | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| MCP സെർവർ, Agent Skill, HTTP API, മൾട്ടി-ഡിവൈസ് | അതെ | അതെ | `DeviceAdapter` വഴി |

---

<a id="ios-simulator-and-device-support"></a>

## iOS സിമുലേറ്ററും ഡിവൈസ് പിന്തുണയും

`--features ios` ഉപയോഗിച്ച് ബിൽഡ് ചെയ്യുക (അല്ലെങ്കിൽ ഇത് ഉൾപ്പെടുത്തിയ macOS v0.1.0 CLI ഡൗൺലോഡ് ചെയ്യുക; സുഗമമായ MJPEG ഡീകോഡിംഗിനും OpenH264 എൻ‌കോഡിംഗിനും കംപൈൽ ചെയ്യുമ്പോൾ `--release` ഉപയോഗിക്കുക), ബൂട്ട് ചെയ്ത സിമുലേറ്ററിൽ WebDriverAgent റൺ ചെയ്യുക (`CODE_SIGNING_ALLOWED=NO`, Apple ID ആവശ്യമില്ല):

```bash
# macOS-ൽ OpenH264-ന്റെ C++ സോഴ്സുകൾക്ക് സിസ്റ്റം ഹെഡറുകൾ കിട്ടാനായി SDKROOT സെറ്റ് ചെയ്യുക
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# adb ഇല്ലാതെ തന്നെ ബൂട്ട് ചെയ്ത iOS സിമുലേറ്ററുകളും / ഡിവൈസുകളും കണ്ടെത്തുക
./target/release/skyphone devices --platform ios

# WDA MJPEG → OpenH264 വീഡിയോ പൈപ്പ്‌ലൈൻ ഓഫ്‌ലൈനിൽ അളക്കുക
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# WDA വഴി തത്സമയ Skydive നിയന്ത്രണം (SKYPHONE_WDA_URL അല്ലെങ്കിൽ http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "സെറ്റിംഗ്സ് തുറന്ന് താഴേക്ക് സ്ക്രോൾ ചെയ്യുക" --once

# iOS-ൽ വേഗത്തിലുള്ള ആപ്പ് ലോഞ്ച്
./target/release/skyphone open settings --device <simulator-udid>
```

- **iOS സിമുലേറ്ററിൽ പരിശോധിച്ചു:** **iPhone 17 സിമുലേറ്ററിൽ (iOS 27.2)** എൻഡ്-ടു-എൻഡ് പരീക്ഷിച്ചു — WDA MJPEG ക്യാപ്ചർ → OpenH264 Baseline Annex-B → WebRTC, 3-ലെയർ കോർഡിനേറ്റ് മാപ്പിംഗ് (`IosCoordMapper`: മോഡൽ ഫ്രെയിം → എൻ‌കോഡ് ചെയ്ത പിക്സലുകൾ → UIKit പോയിന്റുകൾ), `com.apple.Preferences`-ിനുള്ളിൽ WDA W3C Actions വഴി ടാപ്പിംഗും സ്ക്രോളിംഗും. CI-ൽ നിർണ്ണായകമായ mock-WDA + mock-Skydive WebRTC ടെസ്റ്റുകൾ (`tests/ios_simulator.rs`) ഓടുന്നു.
- **ഫിസിക്കൽ iPhone (ഇതുവരെ ഹാർഡ്‌വെയറിൽ പരിശോധിച്ചിട്ടില്ല):** ഡെവലപ്പർ മോഡ് ഓണാക്കിയ വിശ്വസ്ത/പയർ ചെയ്ത ഡിവൈസും സൈൻ ചെയ്ത WebDriverAgent ബിൽഡും ആവശ്യമാണ്. iOS 17+-ൽ `8100`/`9100` പോർട്ടുകൾ ഫോർവേഡ് ചെയ്യുന്ന CoreDevice ടണൽ (`pymobiledevice3 remote start-tunnel` അല്ലെങ്കിൽ `go-ios tunnel start`) കൂടി വേണം. സോഫ്റ്റ്‌വെയർ OpenH264 എൻ‌കോഡിംഗിനും WDA HTTP പ്രവർത്തനങ്ങൾക്കും Android-ലെ ട്രാൻസ്‌കോഡിംഗ് ഇല്ലാത്ത scrcpy ചാനലിനെ അപേക്ഷിച്ച് കൂടുതൽ ലേറ്റൻസിയുണ്ട്.

---

<a id="command-reference"></a>

## കമാൻഡ് റഫറൻസ്

ഗ്ലോബൽ ഫ്ലാഗുകൾ (ഏത് സബ്‌കമാൻഡിനും മുൻപോ ശേഷമോ): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`; ക്രമത്തിൽ `PATH`, `SKYPHONE_ADB`, തുടർന്ന് MuMu-യിലെ ഉൾക്കൊള്ളിച്ച `adb` എന്നിവ നോക്കുന്നു).

### ആധികാരികത
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - ഡിഫോൾട്ടായി ChatGPT-യുമായി ബ്രൗസർ OAuth 2.0 PKCE (ക്ലിക്ക് ചെയ്യാവുന്ന URL, `localhost:1455/auth/callback`-ൽ ലോക്കൽ കോൾബാക്ക് പേജ്, Free അക്കൗണ്ടോ സജീവ സബ്‌സ്‌ക്രിപ്ഷൻ ഇല്ലെങ്കിലോ അറിയിപ്പ്). SSH/ഹെഡ്‌ലെസ് ഹോസ്റ്റുകളിൽ കോൾബാക്ക് URL ഒട്ടിക്കാൻ `--manual`; സാധുവായ ക്രെഡൻഷ്യലുകൾ ഉണ്ടെങ്കിലും വീണ്ടും സൈൻ ഇൻ ചെയ്യാൻ `--force`; പ്ലാൻ/കാലാവധി/പാത്ത് അച്ചടിക്കാനും സൈൻ ഔട്ട് ആണെങ്കിൽ പൂജ്യമല്ലാത്ത കോഡോടെ പുറത്തുകടക്കാനും `--status`.
- **`skyphone logout`**
  - `~/.skyphone/` എന്നതിനുള്ളിൽ സൂക്ഷിച്ച ക്രെഡൻഷ്യലുകൾ നീക്കം ചെയ്യുന്നു; ബാഹ്യ `--auth-file` പാത്തുകൾ നീക്കം ചെയ്യാൻ വിസമ്മതിക്കും.

### ഏജന്റ് ഓൺബോർഡിംഗും പശ്ചാത്തല സെഷനുകളും
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - ബൈനറി, ഓത്ത്, നെറ്റ്‌വർക്ക്, `adb`, ഡിവൈസുകൾ, `scrcpy_server`, ഡിവൈസ് നില, മൈക്രോഫോൺ എന്നിവ പരിശോധിക്കുന്നു; `ok` / `warn` / `fail` എന്നിവയും പ്രവർത്തനക്ഷമമായ `fix` കമാൻഡുകളും നൽകുന്നു. `--prefetch` `scrcpy-server` ഡൗൺലോഡ് ചെയ്യുന്നു; `--fix` അനാഥമായ scrcpy `app_process`-ഉം പഴയ `adb forward` എൻട്രികളും ക്ലീൻ ചെയ്യുന്നു.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - ഒറ്റ-കമാൻഡ് സ്റ്റാർട്ടപ്പ്: ലോഗിൻ പരിശോധന (`--import-codex` അല്ലെങ്കിൽ ഇൻ്ററാക്ടീവ് അല്ലാത്ത stdin ഉപയോഗിച്ച് Codex ക്രെഡൻഷ്യലുകൾ ഓട്ടോമാറ്റിക്കായി ഇറക്കുമതി ചെയ്യുന്നു), `adb start-server`, എമുലേറ്റർ ഓട്ടോ-കണക്റ്റ്, scrcpy പ്രീഫെച്ച്, ശേഷിക്കുന്നവ ക്ലീൻ ചെയ്യൽ, തുടർന്ന് `run`. `--daemon` `~/.skyphone/run/<serial>.pid`, `<serial>.log` എന്നിവയിലേക്ക് പശ്ചാത്തലത്തിൽ മാറുന്നു.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - പശ്ചാത്തല `up --daemon` സെഷനുകൾ പരിശോധിക്കുകയും സൗമ്യമായി നിർത്തുകയും (`SIGTERM`) ചെയ്യുന്നു.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - ഉൾക്കൊള്ളിച്ച [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) നിലവിലുള്ള ഏജന്റ് സ്കിൽ ഡയറക്ടറികളിൽ ഇൻസ്റ്റാൾ ചെയ്യുന്നു (ഡിഫോൾട്ടായി `all`; `--force` ഇല്ലാതെ ഒരിക്കലും തിരുത്തി എഴുതില്ല).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - MCP ക്ലയന്റ് കോൺഫിഗറേഷൻ എഴുതുകയോ ലയിപ്പിക്കുകയോ ചെയ്യുന്നു (നിലവിലുള്ള ഫയലുകൾ `.bak` ആയി ബാക്കപ്പ് ചെയ്യുന്നു, ഇതിനകം സജ്ജീകരിച്ചിട്ടുണ്ടെങ്കിൽ ഒഴിവാക്കുന്നു).

### ഡിവൈസുകൾ, ആപ്പുകൾ, നാവിഗേഷൻ
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Android 11+ വയർലെസ് ഡിബഗ്ഗിംഗ് പയറിംഗ് (`SKYPHONE_PAIR_CODE` എൻവയോൺമെന്റ് വേരിയബിൾ പിന്തുണയ്ക്കുന്നു).
- **`skyphone connect <ip:port|preset>`** — വയർലെസ് ADB കണക്റ്റ്; പ്രീസെറ്റുകൾ: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Android, iOS ഡിവൈസുകൾ, DPI/പോയിന്റുകൾ, സ്ട്രീം വലുപ്പം, ഡിസ്‌പ്ലേകൾ എന്നിവ ലിസ്റ്റ് ചെയ്യുന്നു (`--platform ios`-ന് `--features ios` വേണം).
- **`skyphone open <app|package> [--device <serial|udid>]`** — പാക്കേജോ അപരനാമമോ (`wechat`, `alipay`, ബ്രാൻഡ് തിരച്ചിലുള്ള `camera`, `settings`, 20+ CN/EN ആപ്പ് അപരനാമങ്ങൾ) ഉപയോഗിച്ച് തുറക്കുന്നു.
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — സിസ്റ്റം ആംഗ്യങ്ങളോ കീ ഇവന്റുകളോ ഇഞ്ചക്ട് ചെയ്യുന്നു.

### തത്സമയ സെഷനുകളും സെർവറുകളും
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - ഒന്നോ അതിലധികമോ സമാന്തര തത്സമയ വോയ്സ്/ടെക്‌സ്റ്റ് സെഷനുകൾ ആരംഭിക്കുന്നു (ഡിഫോൾട്ടുകൾ: USB `4 Mbps @ 24 fps`, വയർലെസ് `2 Mbps @ 15 fps`). `--ios` WebDriverAgent വഴി ഒരു iOS സിമുലേറ്ററിനെയോ ഡിവൈസിനെയോ ലക്ഷ്യമിടുന്നു (`SKYPHONE_WDA_URL`, ഡിഫോൾട്ട് `http://127.0.0.1:8100`).`--mic computer|phone` വോയ്സ് മൈക്രോഫോൺ തിരഞ്ഞെടുക്കുന്നു (ഡിഫോൾട്ട് `computer`; `phone` scrcpy `audio_source=mic` വഴി Android 11+ ഉപകരണത്തിന്റെ മൈക്ക് പകർത്തുകയും ആവശ്യമെങ്കിൽ `mic-voice-communication` / `mic-voice-recognition` എന്നിവയിലേക്ക് മാറുകയും ചെയ്യുന്നു; `--phone-audio`-യോടൊപ്പം ഉപയോഗിക്കാനാവില്ല, `--ios`-ൽ പിന്തുണയില്ല).
  - **കോഡെക്കും ഫോൾബാക്കും:** Skydive (`/realtime/sd`) നിലവിൽ **H.264 മാത്രമേ** അംഗീകരിക്കൂ; `--video-codec h265` എന്നത് `--dry-run`-നോ SDP മറുപടിയിൽ H.265 അംഗീകരിക്കുന്ന എൻഡ്‌പോയിന്റുകൾക്കോ വേണ്ടിയാണ്. H.264 മുടങ്ങിയാൽ, റിമോട്ട് SDP H.265 അംഗീകരിച്ചിട്ടുണ്ടെങ്കിൽ മാത്രമേ ഓട്ടോ-ഫോൾബാക്ക് H.265-ലേക്ക് മാറൂ (അല്ലെങ്കിൽ H.264 ക്യാപ്ചർ പുനരാരംഭിക്കും); `--no-codec-fallback` ഈ സ്വയം ഫോൾബാക്ക്/പുനരാരംഭം പ്രവർത്തനരഹിതമാക്കുന്നു.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Claude Code, Codex, Cursor, മറ്റ് MCP ക്ലയന്റുകൾ എന്നിവയ്ക്കായി stdio JSON-RPC 2.0 MCP സെർവർ ഓടിക്കുന്നു.`start_session` `"mic": "computer|phone"` സ്വീകരിക്കുന്നു (അസാധുവായ മൂല്യങ്ങൾ പിശക് നൽകും).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - ലോക്കൽ HTTP API: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` അല്ലെങ്കിൽ എല്ലാത്തിനും `{}`).

---

<a id="prerequisites-and-limits"></a>

## ആവശ്യകതകളും പരിധികളും

- **scrcpy-server v5.1:** ആദ്യ ഉപയോഗത്തിൽ `~/.skyphone/bin/scrcpy-server-v5.1`-ലേക്ക് SHA-256 പരിശോധനയോടെ ഓട്ടോമാറ്റിക്കായി ഡൗൺലോഡ് ചെയ്യുന്നു (`SKYPHONE_SCRCPY_SERVER` മാറ്റാൻ, അല്ലെങ്കിൽ `skyphone doctor --prefetch`).
- **ChatGPT പ്ലാൻ:** `/realtime/sd` മോഡൽ സെഷനുകൾക്ക് **ChatGPT Plus, Pro, ProMax** എന്നിവയെല്ലാം പിന്തുണയ്ക്കുന്നു; സജീവമായ പേയ്ഡ് ChatGPT സബ്‌സ്‌ക്രിപ്ഷൻ ആവശ്യമാണ് (Free അക്കൗണ്ടുകൾ തത്സമയ Skydive നിയന്ത്രണം പിന്തുണയ്ക്കുന്നില്ല).
- **Skydive വീഡിയോ കോഡെക്ക്:** `/realtime/sd` SDP മറുപടികൾ നിലവിൽ **H.264 മാത്രമേ** അംഗീകരിക്കൂ — Skydive സെഷനുകൾക്കായി `--video-codec h264` നിലനിർത്തുക. `--dry-run`-നും SDP മറുപടിയിൽ H.265 അംഗീകരിക്കുന്ന എൻഡ്‌പോയിന്റുകൾക്കും H.265 പിന്തുണയുണ്ട്.
- **Android നിർമ്മാതാക്കളുടെ സുരക്ഷാ ക്രമീകരണങ്ങൾ (വീഡിയോ വരുന്നു, പക്ഷേ ടാപ്പുകൾ പ്രവർത്തിക്കുന്നില്ല):**
  - **Xiaomi / Redmi / POCO:** ഡെവലപ്പർ ഓപ്ഷനുകളിൽ *USB ഡിബഗ്ഗിംഗ് (സെക്യൂരിറ്റി ക്രമീകരണങ്ങൾ)* പ്രവർത്തനക്ഷമമാക്കുക.
  - **OPPO / OnePlus / realme:** ഡെവലപ്പർ ഓപ്ഷനുകളിൽ USB സിമുലേറ്റഡ് ടാപ്പുകളും *പെർമിഷൻ നിരീക്ഷണം ഓഫ് ചെയ്യുക*-ഉം ഓണാക്കുക.
  - **vivo / iQOO:** ഡെവലപ്പർ ഓപ്ഷനുകളിൽ *USB സിമുലേറ്റഡ് ക്ലിക്കുകൾ* ഓണാക്കുക.
  - `INJECT_EVENTS` / `SecurityException` പരാജയങ്ങൾ `skyphone` കണ്ടെത്തി, സെഷൻ അവസാനിപ്പിക്കാതെ ബ്രാൻഡ് അടിസ്ഥാനമാക്കിയുള്ള നിർദ്ദേശങ്ങൾ രേഖപ്പെടുത്തുന്നു.
- **`FLAG_SECURE` സ്‌ക്രീനുകൾ:** ബാങ്കിംഗ്, പേയ്‌മെന്റ്, പാസ്‌വേഡ് പേജുകൾ Android സിസ്റ്റം രൂപകൽപ്പനപ്രകാരം കറുത്ത ഫ്രെയിമുകൾ നൽകുന്നു. `skyphone` തടസ്സപ്പെടുത്താത്ത ഒരു സൂചന രേഖപ്പെടുത്തുന്നു (`--secure-hint false` നിശബ്ദമാക്കാൻ); ഫോണിൽ സ്വയം ക്രെഡൻഷ്യലുകൾ നൽകുക, സുരക്ഷിത പേജ് അടയ്ക്കുമ്പോൾ സെഷൻ ഓട്ടോമാറ്റിക്കായി തുടരും.
- **macOS മൈക്രോഫോൺ:** *System Settings → Privacy & Security → Microphone*-ൽ നിങ്ങളുടെ ടെർമിനലിന് / IDE-യ്ക്ക് മൈക്രോഫോൺ അനുമതി നൽകുക, അല്ലെങ്കിൽ `--text` ഉപയോഗിക്കുക.
- **ഉൾനിർമ്മിത പ്രവർത്തന നിയന്ത്രണമില്ല:** സ്ഥിരീകരണ ഡയലോഗുകളോ ആപ്പ് അനുമതി/നിരോധന പട്ടികകളോ നിരക്ക് പരിധികളോ ഇല്ല. നിർത്താനുള്ള വഴികൾ: `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop`, MCP `stop_session`.

---

<a id="faq"></a>

## പതിവുചോദ്യങ്ങൾ

<details>
<summary><strong>ChatGPT Plus അല്ലെങ്കിൽ API കീ ഉപയോഗിച്ച് skyphone പ്രവർത്തിപ്പിക്കാമോ?</strong></summary>

അതെ — **ChatGPT Plus, Pro, ProMax** എന്നിവയെല്ലാം സജീവമായ പേയ്ഡ് ChatGPT സബ്‌സ്‌ക്രിപ്ഷനോടെ പ്രവർത്തിക്കും. തത്സമയ നിയന്ത്രണം പ്ലാറ്റ്‌ഫോം API കീ അല്ല, നിങ്ങളുടെ ChatGPT സൈൻ-ഇൻ (ബ്രൗസർ OAuth അല്ലെങ്കിൽ ഇംപോർട്ട് ചെയ്ത Codex CLI ക്രെഡൻഷ്യലുകൾ) ഉപയോഗിച്ചാണ് `/realtime/sd` വിളിക്കുന്നത്. Skydive സെഷനുകൾക്ക് Free അക്കൗണ്ടുകൾക്ക് പേയ്ഡ് സബ്‌സ്‌ക്രിപ്ഷൻ വേണം. നേരിട്ടുള്ള MCP ഡിവൈസ് ടൂളുകൾ (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) Skydive ഉപയോഗിക്കുന്നില്ല, സബ്‌സ്‌ക്രിപ്ഷൻ ഇല്ലാതെയും പ്രവർത്തിക്കും.
</details>

<details>
<summary><strong>റിമോട്ട് സെർവറിലോ Codex CLI-ക്കുള്ളിലോ എങ്ങനെ സൈൻ ഇൻ ചെയ്യാം?</strong></summary>

Codex-ലോ (`~/.codex/auth.json` ഉള്ള ഏത് മെഷീനിലോ) `skyphone login --import-codex` റൺ ചെയ്യുക — അല്ലെങ്കിൽ stdin ഇൻ്ററാക്ടീവ് അല്ലാത്തപ്പോൾ Codex ക്രെഡൻഷ്യലുകൾ ഓട്ടോമാറ്റിക്കായി ഇംപോർട്ട് ചെയ്യുന്ന `skyphone up` റൺ ചെയ്യുക. SSH/ഹെഡ്‌ലെസ് ഹോസ്റ്റുകളിൽ `skyphone login --manual` റൺ ചെയ്ത്, അച്ചടിച്ചു കാണിക്കുന്ന URL ഏത് ബ്രൗസറിലും തുറന്ന്, റീഡയറക്‌റ്റ് ചെയ്യപ്പെട്ട `http://localhost:1455/auth/callback?code=...&state=...` വിലാസം ടെർമിനലിൽ തിരിച്ച് ഒട്ടിക്കുക (ബ്രൗസറിൽ പേജ് ലോഡ് ആകാതിരിക്കുന്നത് പ്രതീക്ഷിച്ചതാണ്).
</details>

<details>
<summary><strong>പേയ്‌മെന്റ് അല്ലെങ്കിൽ പാസ്‌വേഡ് പേജുകളിൽ എന്തുകൊണ്ട് സ്‌ക്രീൻ കറുക്കുന്നു?</strong></summary>

ഈ ആപ്പുകൾ അവയുടെ വിൻഡോകളിൽ Android-ന്റെ `FLAG_SECURE` അടയാളപ്പെടുത്തുന്നു; ഇത് OS തലത്തിൽ സ്‌ക്രീൻ ക്യാപ്ചർ നിരോധിക്കുന്നതിനാൽ `scrcpy`-ക്ക് കറുത്ത ഫ്രെയിമുകളാണ് ലഭിക്കുന്നത്. ഫോണിൽ നേരിട്ട് സുരക്ഷിത ഘട്ടം പൂർത്തിയാക്കുക; `skyphone` WebRTC സെഷൻ തുറന്നു വച്ചുകൊണ്ട് സാധാരണ ഫ്രെയിമുകൾ മടങ്ങിവരുന്നതും പ്രവർത്തനം തുടരും.
</details>

<details>
<summary><strong>സന്ദേശങ്ങൾ അയയ്‌ക്കുന്നതിനോ വാങ്ങലുകൾ നടത്തുന്നതിനോ മുൻപ് skyphone സ്ഥിരീകരണം ചോദിക്കുമോ?</strong></summary>

ഇല്ല. `skyphone` ബോധപൂർവ്വം തടസ്സമില്ലാതെ രൂപകൽപ്പന ചെയ്തിരിക്കുന്നു: ADB-ക്ക് മിറർ ചെയ്യാൻ കഴിയുന്ന ഏത് സ്‌ക്രീനും മോഡലിന് നിയന്ത്രിക്കാം. പരിധിയുള്ള പ്രോംപ്റ്റുകൾ ഉപയോഗിക്കുക, ആദ്യം രണ്ടാമത്തെ ഡിവൈസുകളിലോ എമുലേറ്ററുകളിലോ പരീക്ഷിക്കുക, ആവശ്യമെങ്കിൽ `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop`, അല്ലെങ്കിൽ MCP `stop_session` ഉപയോഗിച്ച് ഉടൻ സെഷനുകൾ നിർത്തുക.
</details>

---

<a id="contributing"></a>

## സംഭാവന ചെയ്യാം

സംഭാവനകൾ സ്വാഗതം — പ്രത്യേകിച്ച് യഥാർഥ ഡിവൈസ് അനുയോജ്യതാ റിപ്പോർട്ടുകൾ, ആംഗ്യ/റെസല്യൂഷൻ പ്രത്യേക സാഹചര്യങ്ങൾ, MCP ടൂളിംഗ് മെച്ചപ്പെടുത്തലുകൾ എന്നിവ. പുൾ റിക്വസ്റ്റ് തുറക്കുന്നതിന് മുൻപ് [CI](../../.github/workflows/ci.yml)-ലെ അതേ പരിശോധനകൾ റൺ ചെയ്യുക:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

ബ്രാൻഡ് അസറ്റുകൾ [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (ഫ്രോസ്റ്റഡ് ഗ്ലാസ് ആപ്പ് ഐക്കൺ), [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (മോണോക്രോം മെനു ബാർ / ഫാവിക്കോൺ ടെംപ്ലേറ്റ്) എന്നിവയിലാണ്.

## 🧩 [@qybaihe](https://github.com/qybaihe)-യുടെ മറ്റു പ്രോജക്റ്റുകൾ

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — AI റിവേഴ്സ് എഞ്ചിനീയറിംഗ് ഏജന്റുകളിൽ നിന്ന് നിങ്ങളുടെ സോഫ്റ്റ്‌വെയർ റിലീസുകളെ സംരക്ഷിക്കുന്ന ഓപ്പൺ സോഴ്സ് Counter-REA ബ്ലൂ-ഡിഫൻസ് MCP &amp; CLI.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — മൾട്ടി-ഏജന്റ് സഹകരണ മുറികളും അംഗീകാരാധിഷ്ഠിത ലോക്കൽ MCP-ഉം ഉള്ള AI ബോട്ടുകളെ സംയോജിപ്പിക്കുന്ന നേറ്റീവ് ഡെസ്‌ക്‌ടോപ്പ് & മൊബൈൽ വർക്ക്‌സ്‌പേസ്.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — ചെറിയ ഒരു തീരുമാന കേർണലുള്ള കോഡിംഗ് ഏജന്റ് ഹാർനെസ്സ്.

<a id="license"></a>

## ലൈസൻസ്

ChatGPT-ഉം Skydive-ഉം OpenAI-യുടെ വ്യാപാരമുദ്രകളാണ്.

നിങ്ങളുടെ തിരഞ്ഞെടുപ്പിനനുസരിച്ച് [MIT ലൈസൻസ്](../../LICENSE) അല്ലെങ്കിൽ [Apache ലൈസൻസ്, പതിപ്പ് 2.0](../../LICENSE) എന്നിവയിൽ ഏതെങ്കിലും ഒരു ഇരട്ട ലൈസൻസിന് കീഴിൽ ലഭ്യമാണ്. പകർപ്പവകാശം skyphone സംഭാവകർക്ക്.

## സ്റ്റാർ ചരിത്രം

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

പിന്തുണാ കമ്മ്യൂണിറ്റി: [LINUX DO](https://linux.do)

</div>
