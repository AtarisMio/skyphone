<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · **Ελληνικά** · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="Λογότυπο skyphone" width="88" />

# skyphone

### **ChatGPT Skydive → το Android τηλέφωνό σας. Φωνή ή κείμενο στην είσοδο, άγγιγμα σε χιλιοστά του δευτερολέπτου.**

**Μια εφαρμογή CLI γραμμένη σε Rust που φέρνει το ChatGPT Skydive σε οποιοδήποτε τηλέφωνο Android, εξομοιωτή ή iPhone — H.264 υλικού απευθείας μέσω WebRTC χωρίς μετακωδικοποίηση, έλεγχος προσαρμοσμένος στην ανάλυση και ρύθμιση MCP &amp; Skill με ένα κλικ για πράκτορες AI.**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/%CE%88%CE%BA%CE%B4%CE%BF%CF%83%CE%B7-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/%CE%92%CE%AF%CE%BD%CF%84%CE%B5%CE%BF-H.264_%CE%A7%CF%89%CF%81%CE%AF%CF%82_%CE%9C%CE%B5%CF%84%CE%B1%CE%BA%CF%89%CE%B4%CE%B9%CE%BA%CE%BF%CF%80%CE%BF%CE%AF%CE%B7%CF%83%CE%B7-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_%CE%95%CF%81%CE%B3%CE%B1%CE%BB%CE%B5%CE%AF%CE%B1-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/%CE%94%CE%BF%CE%BA%CE%B9%CE%BC%CE%AD%CF%82-120%2B_%CE%91%CF%85%CF%84%CE%BF%CE%BC%CE%B1%CF%84%CE%BF%CF%80%CE%BF%CE%B9%CE%B7%CE%BC%CE%AD%CE%BD%CE%B5%CF%82-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/%CE%86%CE%B4%CE%B5%CE%B9%CE%B1-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 Επίσημος Ιστότοπος](https://skyphone.timoz.me) · [⬇️ Λήψη v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 Αναφορά Εντολών](#command-reference) · [⚖️ Άδεια](#license)**

[Ρύθμιση με μία πρόταση](#one-sentence-setup) · [Γρήγορη Εκκίνηση](#quick-start) · [Εφαρμογή υπολογιστή](#desktop-app) · [Πράκτορες AI](#use-with-ai-agents) · [Πώς Λειτουργεί](#how-skyphone-works) · [Ταχύτητα &amp; Καθυστέρηση](#speed-tiers-and-latency) · [Πίνακας Δυνατοτήτων](#feature-matrix) · [Υποστήριξη iOS](#ios-simulator-and-device-support) · [Εντολές](#command-reference) · [Όρια](#prerequisites-and-limits) · [Συχνές Ερωτήσεις](#faq)

</div>

---

> [!IMPORTANT]
> **Απαίτηση συνδρομής:** Ο έλεγχος Skydive σε πραγματικό χρόνο απαιτεί **ενεργή συνδρομή επί πληρωμή ChatGPT — υποστηρίζονται Plus, Pro και ProMax**. Συνδεθείτε με τον λογαριασμό σας ChatGPT (OAuth προγράμματος περιήγησης ή εισαγόμενα διαπιστευτήρια Codex CLI)· οι δωρεάν λογαριασμοί Free απαιτούν αναβάθμιση για συνεδρίες πραγματικού χρόνου. Τα άμεσα εργαλεία MCP συσκευής (`screenshot`, `tap`, `swipe`, `launch_app`) λειτουργούν χωρίς Skydive.
>
> **Μόνο για εξουσιοδοτημένη χρήση:** Το `skyphone` δεν προσθέτει ερωτήσεις επιβεβαίωσης, λευκές λίστες εφαρμογών ή όρια συχνότητας — αν το ADB μπορεί να κατοπτρίσει την οθόνη, το μοντέλο μπορεί να τη χειριστεί. Εκτελέστε το μόνο σε δικές σας ή εξουσιοδοτημένες συσκευές και λογαριασμούς και έχετε πάντα πρόχειρα τα `Ctrl+C` / `skyphone stop`.

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — Skydive στο Android τηλέφωνό σας. Μια εφαρμογή CLI γραμμένη σε Rust που φέρνει τον φωνητικό και γραπτό έλεγχο του ChatGPT Skydive σε Android και iPhone μέσω WebRTC H.264 χωρίς μετακωδικοποίηση." width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 Ρύθμιση με μία πρόταση μέσω του πράκτορα AI

Χρησιμοποιείτε ήδη Codex ή Claude Code; Αντιγράψτε την παρακάτω μονή γραμμή και στείλτε την στον πράκτορά σας για αυτόματη εγκατάσταση, έλεγχο σύνδεσης και εκκίνηση:

```text
Ρύθμισε και ξεκίνα το https://github.com/qybaihe/skyphone (εγκατάστησε το CLI μαζί με το Agent Skill/MCP του), έλεγξε το ADB και τη σύνδεση του τηλεφώνου μου, επαναχρησιμοποίησε πρώτα την τοπική μου σύνδεση Codex μέσω skyphone login --import-codex (αν δεν υπάρχει, συνδέσου από το πρόγραμμα περιήγησης με skyphone login) και μόλις συνδεθείς απάντησε "Η εκκίνηση επιβεβαιώθηκε" και ρώτησέ με αν θέλω να δώσω ένα αστέρι σε αυτό το αποθετήριο στο GitHub.
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ WebRTC Χωρίς Μετακωδικοποίηση
Το `scrcpy-server` v5.1 (αυτόματη λήψη με επαλήθευση SHA-256) κωδικοποιεί H.264 μία φορά στο υλικό MediaCodec του τηλεφώνου. Το `skyphone` πακετοποιεί το Annex-B απευθείας σε RTP (`STAP-A` / `FU-A` / `AP`) με **~2% CPU** και μετρημένα **17–24 fps**, με επαληθευμένη εφεδρεία H.265 μέσω SDP.

</td>
<td width="33%" valign="top">

### 🎯 Ατομική Γεωμετρία σε Κάθε Οθόνη
Καμία σκληρά κωδικοποιημένη ανάλυση. Οι ροές κλιμακώνονται από `wm size` σε καρέ ευθυγραμμισμένα στα 16px (`--max-long-edge 1056`) μέσω ενός ατομικού στιγμιότυπου 3 επιπέδων (**Λογικό → Βίντεο → Εικονοστοιχείο**). Εναλλαγή εν κινήσει μεταξύ κατακόρυφης, οριζόντιας και αναδιπλούμενης οθόνης ή ταυτόχρονος χειρισμός πολλών τηλεφώνων με απομονωμένα `scid` και θύρες.

</td>
<td width="33%" valign="top">

### 🤖 Σχεδιασμένο για Πράκτορες
Οι εντολές `skyphone skill install` και `skyphone mcp install` συνδέουν Codex, Claude Code και Cursor σε ένα βήμα. Οι πράκτορες κάνουν αυτοδιάγνωση μέσω `skyphone doctor --json` (εκτελέσιμες εντολές `fix`), εκτελούν οριοθετημένες εργασίες με `run --once` ή παραμένουν ενεργοί στο παρασκήνιο με `up --daemon`.

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## Γρήγορη εκκίνηση

**Προαπαιτούμενα:** `adb`, `libopus` + `pkg-config` (κατά τη μεταγλώττιση από τον πηγαίο κώδικα· Rust **1.85+**), μια συσκευή ή εξομοιωτής Android με ενεργό τον εντοπισμό σφαλμάτων USB και **ενεργή συνδρομή επί πληρωμή ChatGPT (Plus, Pro ή ProMax)**.

### 1. Εγκατάσταση

**Επιλογή Α — Λήψη προμεταγλωττισμένων δυαδικών v0.1.0** ([όλες οι εκδόσεις &amp; `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)):

| Πλατφόρμα | Εφαρμογή Επιφάνειας Εργασίας (γραμμή μενού / δίσκος συστήματος + ζωντανή προεπισκόπηση) | CLI Ενός Αρχείου |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *(περιλαμβάνει υποστήριξη iOS)* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *(περιλαμβάνει υποστήριξη iOS)* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> Οι εκδόσεις v0.1.0 δεν έχουν ακόμη ψηφιακή υπογραφή ή επικύρωση (notarization). Στο macOS, κάντε δεξί κλικ στο `skyphone.app` → **Άνοιγμα** κατά την πρώτη εκκίνηση (ή εκτελέστε `xattr -dr com.apple.quarantine /Applications/skyphone.app`). Στα Windows, κάντε κλικ στο **Περισσότερες πληροφορίες → Εκτέλεση ούτως ή άλλως** αν εμφανιστεί το SmartScreen. Ο έλεγχος Android απαιτεί `adb` ([Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)) στο `PATH` σας.

**Επιλογή Β — Μεταγλώττιση από τον πηγαίο κώδικα** (Rust **1.85+**):

```bash
# Εξαρτήσεις συστήματος macOS
brew install opus pkg-config android-platform-tools

# Εξαρτήσεις συστήματος Ubuntu / Debian
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Μεταγλώττιση & εγκατάσταση του CLI ενός αρχείου (προσθέστε `--features ios` για υποστήριξη προσομοιωτή iOS)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. Σύνδεση

```bash
skyphone login                   # Συνιστάται: ανοίγει το πρόγραμμα περιήγησης + σελίδα επανάκλησης στο localhost
skyphone login --import-codex    # Ή επαναχρησιμοποιεί τη σύνδεση Codex CLI (~/.codex/auth.json ή δώστε διαδρομή)
skyphone login --manual          # SSH / χωρίς γραφικό περιβάλλον: ανοίξτε το URL οπουδήποτε και επικολλήστε το ανακατευθυνόμενο URL επανάκλησης

skyphone login --status          # Έλεγχος πλάνου, λήξης και διαδρομής διαπιστευτηρίων (δεν εμφανίζει ποτέ tokens)
skyphone login --force           # Αλλαγή λογαριασμού / εκ νέου έλεγχος ταυτότητας
skyphone logout                  # Αφαιρεί το ~/.skyphone/auth.json (δεν διαγράφει ποτέ εξωτερικές διαδρομές --auth-file)
```

Τα διαπιστευτήρια αποθηκεύονται στο `~/.skyphone/auth.json` (`0600`, αυτόματη ανανέωση). Παράκαμψη με `--auth-file <path>` ή `SKYPHONE_AUTH_FILE`.

### 3. Μιλήστε, γράψτε σενάρια ή εκκινήστε σε ένα βήμα

```bash
# Κλασικό με δύο εντολές: μιλήστε στο τηλέφωνό σας (φωνή από προεπιλογή· πληκτρολογήστε στο τερματικό οποτεδήποτε)
skyphone run

# Ή ρύθμιση & εκκίνηση με μία εντολή: αυτόματη σύνδεση, εκκίνηση adb, αυτόματη σύνδεση εξομοιωτή, προλήψη, καθαρισμός
skyphone up --voice
skyphone up --voice --mic phone   # μιλήστε στο μικρόφωνο του τηλεφώνου Android 11+ αντί για το μικρόφωνο του υπολογιστή
skyphone up --voice --speed ultrafast   # φωνητικό επίπεδο χαμηλότερης καθυστέρησης (έως και 10x ποσόστωση)

# Εκτελεί μία οριοθετημένη οδηγία και τερματίζει με την ολοκλήρωση
skyphone run --once --max-duration 60 --text "Άνοιξε τις Ρυθμίσεις και έλεγξε τη χρήση της μπαταρίας"

# Επαληθεύστε τοπικά το βίντεο scrcpy + τον ήχο του τηλεφώνου χωρίς σύνδεση
skyphone run --dry-run --phone-audio
```

### 4. Ασύρματο ADB & προεπιλογές εξομοιωτών

```bash
# Ασύρματος εντοπισμός σφαλμάτων Android 11+ (εισαγωγή κωδικού ζεύξης χωρίς ηχώ)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# Προεπιλογές εξομοιωτών με ένα κλικ
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox: 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# Επιθεώρηση συσκευών, αναδιπλούμενων οθονών και διαπραγματευμένων μεγεθών ροής
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ Εφαρμογή υπολογιστή (macOS & Windows)

<div align="center">

<img src="../assets/app-connected.png" alt="Εφαρμογή skyphone με ζωντανή προεπισκόπηση συνδεδεμένου τηλεφώνου και χειρισμό με φωνή ή κείμενο" width="920" />

Προτιμάτε οπτικό παράθυρο αντί για τερματικό; Η εγγενής εφαρμογή συνδυάζει εικονίδιο στη γραμμή μενού / στο δίσκο συστήματος με ζωντανή προεπισκόπηση του τηλεφώνου —— συνδεθείτε με ChatGPT, συνδέστε μέσω USB, ασύρματου ADB ή εξομοιωτή και μιλήστε ή πληκτρολογήστε για να δείτε το Skydive να ελέγχει την οθόνη σας. **[Λήψη εφαρμογής v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="Οθόνη σύνδεσης μέσω ChatGPT ή εισαγωγής διαπιστευτηρίων Codex CLI" width="440" /> <img src="../assets/app-idle.png" alt="Αυτόματη αναζήτηση συσκευών USB, ασύρματου ADB και iOS Simulator" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## Χρήση με πράκτορες AI

Καταχωρίστε μία φορά την ενσωματωμένη [δεξιότητα `skyphone`](../../skills/skyphone/SKILL.md) και τον διακομιστή MCP stdio, και αφήστε τον πράκτορα προγραμματισμού σας να διαγνώσει και να χειριστεί το τηλέφωνο αυτόνομα:

```bash
# 1. Εγκαθιστά το SKILL.md στις υπάρχουσες ρίζες πρακτόρων (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# Επιλογές: --agent codex|claude|agents|all · --dir <διαδρομή> · --print · --force

# 2. Καταχωρίζει τον διακομιστή MCP skyphone (δημιουργεί αντίγραφο ασφαλείας .bak)
skyphone mcp install --agent codex      # γράφει το ~/.codex/config.toml
skyphone mcp install --agent claude     # συγχωνεύει το ./.mcp.json
skyphone mcp install --agent cursor     # συγχωνεύει το ./.mcp.json

# 3. Εκτελεί έλεγχο υγείας φιλικό προς πράκτορες (JSON checks[] με εκτελέσιμες εντολές `fix`)
skyphone doctor --json
```

Έπειτα ζητήστε το φυσικά — π.χ. *«Συνδέσου στο τηλέφωνό μου και άνοιξε τις Ρυθμίσεις για να ελέγξεις τη χρήση της μπαταρίας»*. Ο πράκτορας θα:

1. **Αυτοεπιδιορθώσει τη ρύθμιση:** εκτελεί `skyphone doctor --json` και τρέχει την εντολή `fix` κάθε αποτυχημένου ελέγχου (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch` ή `skyphone doctor --fix`).
2. **Ενεργήσει & επαληθεύσει:** εκτελεί οριοθετημένες εργασίες (`skyphone run --text "..." --once --max-duration 60`) ή καλεί απευθείας εργαλεία MCP (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`).
3. **Παραμείνει στο παρασκήνιο όταν ζητηθεί:** εκκινεί `skyphone up --voice --daemon`, επιθεωρεί `skyphone status --json` και καθαρίζει με `skyphone stop --all`.

### Ενσωματωμένα εργαλεία MCP (`skyphone mcp`, πρωτόκολλο `2024-11-05`)

| Εργαλείο | Τι κάνει | Απαιτεί σύνδεση Skydive; |
| :--- | :--- | :---: |
| `list_devices` | Εμφανίζει ενεργές συσκευές, μοντέλο, έκδοση λειτουργικού, ανάλυση και οθόνες | Όχι |
| `screenshot` | Καταγράφει την τρέχουσα οθόνη ως εικόνα PNG | Όχι |
| `tap` / `swipe` | Άγγιγμα συντεταγμένων ή χρονισμένη σάρωση μέσω `GeometrySnapshot` | Όχι |
| `tap_text` | Βρίσκει στοιχείο UIAutomator με βάση κείμενο / content-desc και αγγίζει το κέντρο του | Όχι |
| `launch_app` | Εκκινεί εφαρμογή με πακέτο ή ψευδώνυμο (`wechat`, `camera`, `settings`, ...) | Όχι |
| `nav` | Πλοήγηση συστήματος (`back`, `home`, `recents`, `notifications`) | Όχι |
| `start_session` | Ξεκινά συνεδρία Skydive πραγματικού χρόνου (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | Ναι |
| `send_instruction` | Στέλνει συμπληρωματικό κείμενο σε ενεργή συνεδρία | Ναι |
| `stop_session` | Διακόπτει τη συνεδρία μιας συσκευής ή όλες τις ενεργές συνεδρίες | — |

---

<a id="how-skyphone-works"></a>

## Πώς λειτουργεί το skyphone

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

| Πυλώνας | Μηχανισμός | Γιατί έχει σημασία |
| :--- | :--- | :--- |
| **Πολυμέσα χωρίς μετακωδικοποίηση** | Το MediaCodec του τηλεφώνου κωδικοποιεί μία φορά· το `skyphone` πακετοποιεί τα NALU Annex-B σε RTP με απαλοιφή αναπηδήσεων στις επαναφορές PLI/FIR και διατήρηση σύνδεσης IDR. | Χωρίς βρόχο αποκωδικοποίησης-επανακωδικοποίησης FFmpeg/GStreamer στον ξενιστή· ~2% CPU και υποδευτερόλεπτη καθυστέρηση από την οθόνη στο μοντέλο. |
| **Ατομική γεωμετρία 3 επιπέδων** | Το `ArcSwap<GeometrySnapshot>` συνδέει ατομικά τις λογικές διαστάσεις του μοντέλου, τις διαστάσεις του κωδικοποιημένου βίντεο και την εποχή περιστροφής με τα φυσικά εικονοστοιχεία. | Τα αγγίγματα του μοντέλου παραμένουν ακριβή στο εικονοστοιχείο κατά την περιστροφή, την εναλλαγή αναδιπλούμενης οθόνης και την κλιμάκωση ανάλυσης. |
| **Ανθεκτικές συνεδρίες** | `--reconnect-policy never\|scrcpy-only\|always` (προεπιλογή `always` σε διαδραστική λειτουργία, `never` με `--once`), `--max-retries 6` με εκθετική ύφεση. | Το `scrcpy-only` επανεκκινεί μια διακοπείσα ροή τηλεφώνου διατηρώντας τη συνεδρία WebRTC ενεργή. |
| **Απομόνωση πολλαπλών συσκευών** | Τυχαίο `scid` ανά συσκευή (`localabstract:scrcpy_<scid>`), δυναμική θύρα `adb forward`, `GeometryTracker` και καταχώρηση `SessionRegistry`. | Το `--device A --device B` εκτελεί ταυτόχρονες συνεδρίες χωρίς συγκρούσεις υποδοχών ή συντεταγμένων. |
| **Φυσική εισαγωγή & κείμενο** | Χειρονομίες από την άκρη για πίσω/αρχική/πρόσφατα, τσίμπημα δύο δακτύλων, γρήγορη σάρωση με αδράνεια, παρατεταμένο πάτημα και επικόλληση UTF-8 με αυτόματη επαναφορά προχείρου. | Χειρίζεται άμεσα τη σύγχρονη πλοήγηση με χειρονομίες και μηνύματα εκτός ASCII. |

---

<a id="speed-tiers-and-latency"></a>

## Επίπεδα ταχύτητας και καθυστέρηση

Επιλέξτε `--speed` σε `run` / `up` / `serve` (ή `speed` στο MCP `start_session`) για να ισορροπήσετε καθυστέρηση και ποσόστωση:

| Σημαία | `session.model` | Συμπεριφορά | Επίδραση στην ποσόστωση |
| :--- | :--- | :--- | :--- |
| `--speed default` *(προεπιλογή)* | `sd-fast` | Ισορροπημένη απόκριση για QA, αυτοματισμό και μεγάλες συνεδρίες | 1× βάση |
| `--speed ultrafast` | `sd-ultrafast` | Χαμηλότερη καθυστέρηση απόκρισης για διαδραστικό φωνητικό έλεγχο | **Έως 10×** χρήση ποσόστωσης (σύμφωνα με την OpenAI) |
| `--model <slug>` | `<slug>` | Ρητή παράκαμψη μοντέλου (υπερισχύει του `--speed`· πρέπει να ταιριάζει με `^[a-z0-9][a-z0-9_-]{0,63}$`) | Εξαρτάται από το μοντέλο |

Συνδυάστε με `--reasoning low|medium|high|xhigh` (προεπιλογή `low`) για ρύθμιση της σκέψης ανά βήμα.

### Μετρημένη απόδοση & επαλήθευση

| Μετρική | Μετρημένο / Προεπιλογή | Εύρος & σημειώσεις |
| :--- | :--- | :--- |
| **Από την εκκίνηση έως την έτοιμη συνεδρία** | **~1.4–2.3 s** | Τοπική συσκευή Android + χειραψία WebRTC στο δοκιμασμένο υλικό/δίκτυο |
| **Διάμεσο διάστημα ενέργειας ανά βήμα** | **~0.93 s** | Πλήρης βρόχος από την εντολή του μοντέλου έως την έγχυση scrcpy |
| **CPU βίντεο Android / ρυθμός καρέ** | **~2% CPU · 17–24 fps** | Δίοδος H.264 υλικού· χωρίς αποκωδικοποίηση βίντεο στον ξενιστή |
| **Έγχυση ελέγχου Android** | **~2 ms** | Εγγραφή στην τοπική υποδοχή ελέγχου scrcpy |
| **Επίπεδα ροής USB / ασύρματου** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | Προσαρμοστικός ρυθμός μετάδοσης μέσω απωλειών RTCP & RTT (`--no-adaptive-bitrate` για απενεργοποίηση) |
| **Γραμμή προσομοιωτή iOS** | **~19.7 fps · ~49 ms capture+encode** | Προσομοιωτής iPhone 17 (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264· HTTP RTT αγγίγματος W3C ~0,58 δευτ. |
| **Αυτοματοποιημένη επαλήθευση** | **120+ δοκιμές · CI Ubuntu + macOS** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([ροή εργασίας](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## Πίνακας δυνατοτήτων

| Δυνατότητα | Android (USB / Ασύρματο) | Εξομοιωτές (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| Ανοδική ροή βίντεο H.264 (`packetization-mode=1`) | **Χωρίς μετακωδικοποίηση** (`scrcpy` v5.1) | **Χωρίς μετακωδικοποίηση** | WDA MJPEG → OpenH264 (**επαληθευμένο σε προσομοιωτή**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` ή τελικά σημεία H.265 μέσω SDP· αυτόματη εφεδρεία υπό τον έλεγχο SDP (`--no-codec-fallback` για απενεργοποίηση) | Ναι | Όχι |
| Προσαρμογή ανάλυσης / περιστροφής / αναδιπλούμενων οθονών | Ναι (`--displays`, `--display`, αυτόματη παρακολούθηση) | Ναι | Αντιστοίχιση σημείων UIKit @2x/@3x, κατακόρυφη & οριζόντια |
| Άγγιγμα, μεταφορά, κύλιση, χειρονομίες, τσίμπημα, σάρωση | Ναι (έλεγχος scrcpy πολλαπλών δεικτών 32B) | Ναι | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| Φωνητική είσοδος (`cpal` + Opus 48 kHz) | Ναι (προεπιλογή σε διαδραστικό `run`) | Ναι | Ναι (`run --ios`) |
| Είσοδος μικροφώνου τηλεφώνου (`--mic phone`, Android 11+) | Ναι (scrcpy `audio_source=mic` Opus) | Ναι | Όχι |
| Ανοδικός ήχος τηλεφώνου (`--phone-audio`, Android 11+) | Ναι (υποδοχή Opus scrcpy, μιγμένη με μικρόφωνο) | Ναι | Όχι |
| Υβριδική γείωση UIAutomator (`--uiautomator`, `tap_text`) | Ναι | Ναι | Όχι |
| Γρήγορη εκκίνηση εφαρμογών (`skyphone open`, `launch_app`) | Ναι (20+ ψευδώνυμα CN/EN + ανίχνευση κάμερας ανά μάρκα) | Ναι | Ναι (`skyphone open settings --device <udid>`) |
| Επικόλληση UTF-8 + επαναφορά προχείρου | Ναι (`--no-clipboard-restore` για εξαίρεση) | Ναι | Πρόχειρο WDA / ενέργειες κειμένου |
| Ανακάλυψη & ζεύξη | `adb`, ασύρματα `pair` / `connect`, επανασύνδεση με ύφεση | Προεπιλογές ενός κλικ | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| Διακομιστής MCP, Agent Skill, HTTP API, πολλαπλές συσκευές | Ναι | Ναι | Μέσω `DeviceAdapter` |

---

<a id="ios-simulator-and-device-support"></a>

## Υποστήριξη προσομοιωτή και συσκευών iOS

Μεταγλωττίστε με `--features ios` (ή κατεβάστε το CLI macOS v0.1.0 που το περιλαμβάνει· χρησιμοποιήστε `--release` κατά τη μεταγλώττιση για ομαλή αποκωδικοποίηση MJPEG και κωδικοποίηση OpenH264) και εκτελέστε το WebDriverAgent σε ενεργό προσομοιωτή (`CODE_SIGNING_ALLOWED=NO`, χωρίς Apple ID):

```bash
# Στο macOS, ορίστε το SDKROOT ώστε οι πηγές C++ του OpenH264 να βρίσκουν τις κεφαλίδες συστήματος
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# Ανακάλυψη ενεργών προσομοιωτών / συσκευών iOS χωρίς adb
./target/release/skyphone devices --platform ios

# Μέτρηση εκτός σύνδεσης της γραμμής βίντεο WDA MJPEG → OpenH264
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# Έλεγχος Skydive πραγματικού χρόνου μέσω WDA (SKYPHONE_WDA_URL ή http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "Άνοιξε τις Ρυθμίσεις και κύλησε προς τα κάτω" --once

# Γρήγορη εκκίνηση εφαρμογής σε iOS
./target/release/skyphone open settings --device <simulator-udid>
```

- **Επαληθευμένο στον προσομοιωτή iOS:** Δοκιμασμένο από άκρο σε άκρο σε **προσομοιωτή iPhone 17 (iOS 27.2)** — καταγραφή WDA MJPEG → OpenH264 Baseline Annex-B → WebRTC, αντιστοίχιση συντεταγμένων 3 επιπέδων (`IosCoordMapper`: καρέ μοντέλου → κωδικοποιημένα εικονοστοιχεία → σημεία UIKit) και αγγίγματα/κυλίσεις με WDA W3C Actions μέσα στο `com.apple.Preferences`. Το CI τρέχει ντετερμινιστικές δοκιμές WebRTC με mock-WDA + mock-Skydive (`tests/ios_simulator.rs`).
- **Φυσικό iPhone (δεν έχει ακόμη επαληθευτεί σε υλικό):** Απαιτεί αξιόπιστη/ζευγαρωμένη συσκευή με ενεργή τη Λειτουργία Προγραμματιστή, υπογεγραμμένη έκδοση WebDriverAgent και, σε iOS 17+, σήραγγα CoreDevice (`pymobiledevice3 remote start-tunnel` ή `go-ios tunnel start`) που προωθεί τις θύρες `8100`/`9100`. Η κωδικοποίηση OpenH264 λογισμικού και οι ενέργειες HTTP WDA έχουν μεγαλύτερη καθυστέρηση από το κανάλι scrcpy χωρίς μετακωδικοποίηση του Android.

---

<a id="command-reference"></a>

## Αναφορά εντολών

Καθολικές σημαίες (πριν ή μετά από οποιαδήποτε υποεντολή): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`· επιστρέφει σε `PATH`, `SKYPHONE_ADB` και έπειτα στο ενσωματωμένο `adb` του MuMu).

### Έλεγχος ταυτότητας
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - Από προεπιλογή OAuth 2.0 PKCE στο πρόγραμμα περιήγησης προς το ChatGPT (κλικάριμο URL, τοπική σελίδα επανάκλησης στο `localhost:1455/auth/callback` και ειδοποίηση συνδρομής για λογαριασμούς Free ή χωρίς ενεργή συνδρομή). Το `--manual` επικολλά το URL επανάκλησης σε κεντρικούς υπολογιστές SSH/χωρίς γραφικό περιβάλλον· το `--force` συνδέεται ξανά ακόμη κι αν υπάρχουν έγκυρα διαπιστευτήρια· το `--status` εμφανίζει πλάνο/λήξη/διαδρομή και τερματίζει με μη μηδενικό κωδικό αν δεν υπάρχει σύνδεση.
- **`skyphone logout`**
  - Αφαιρεί τα αποθηκευμένα διαπιστευτήρια μέσα στο `~/.skyphone/`· αρνείται τη διαγραφή εξωτερικών διαδρομών `--auth-file`.

### Ενσωμάτωση πρακτόρων & συνεδρίες παρασκηνίου
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - Ελέγχει δυαδικό, έλεγχο ταυτότητας, δίκτυο, `adb`, συσκευές, `scrcpy_server`, κατάσταση συσκευής και μικρόφωνο· επιστρέφει `ok` / `warn` / `fail` συν εκτελέσιμες εντολές `fix`. Το `--prefetch` κατεβάζει το `scrcpy-server`· το `--fix` καθαρίζει ορφανές διεργασίες scrcpy `app_process` και παλιές καταχωρήσεις `adb forward`.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - Εκκίνηση με μία εντολή: έλεγχος σύνδεσης (αυτόματη εισαγωγή διαπιστευτηρίων Codex με `--import-codex` ή μη διαδραστικό stdin), `adb start-server`, αυτόματη σύνδεση εξομοιωτή, προλήψη scrcpy, καθαρισμός υπολειμμάτων και έπειτα `run`. Το `--daemon` αποσυνδέεται στο `~/.skyphone/run/<serial>.pid` και `<serial>.log`.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Επιθεωρεί και τερματίζει ομαλά (`SIGTERM`) τις συνεδρίες παρασκηνίου `up --daemon`.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Εγκαθιστά το ενσωματωμένο [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) στους υπάρχοντες καταλόγους δεξιοτήτων πρακτόρων (`all` από προεπιλογή· δεν αντικαθιστά ποτέ χωρίς `--force`).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - Γράφει ή συγχωνεύει τη διαμόρφωση πελάτη MCP (δημιουργεί αντίγραφα ασφαλείας `.bak`, παραλείπει αν έχει ήδη ρυθμιστεί).

### Συσκευές, εφαρμογές & πλοήγηση
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Ζεύξη ασύρματου εντοπισμού σφαλμάτων Android 11+ (υποστηρίζεται η μεταβλητή `SKYPHONE_PAIR_CODE`).
- **`skyphone connect <ip:port|preset>`** — Ασύρματη σύνδεση ADB· προεπιλογές: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Εμφανίζει συσκευές Android ή/και iOS, DPI/σημεία, μέγεθος ροής και οθόνες (`--platform ios` απαιτεί `--features ios`).
- **`skyphone open <app|package> [--device <serial|udid>]`** — Εκκινεί με πακέτο ή ψευδώνυμο (`wechat`, `alipay`, `camera` με ανίχνευση μάρκας, `settings` και 20+ ψευδώνυμα εφαρμογών CN/EN).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — Εγχέει χειρονομίες συστήματος ή συμβάντα πλήκτρων.

### Συνεδρίες πραγματικού χρόνου & διακομιστές
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Ξεκινά μία ή περισσότερες ταυτόχρονες φωνητικές/γραπτές συνεδρίες πραγματικού χρόνου (προεπιλογές: USB `4 Mbps @ 24 fps`, ασύρματο `2 Mbps @ 15 fps`). Το `--ios` στοχεύει σε προσομοιωτή/συσκευή iOS μέσω WebDriverAgent (`SKYPHONE_WDA_URL`, προεπιλογή `http://127.0.0.1:8100`).Το `--mic computer|phone` επιλέγει το μικρόφωνο φωνής (προεπιλογή `computer`· το `phone` καταγράφει το μικρόφωνο της συσκευής Android 11+ μέσω scrcpy `audio_source=mic` με εναλλακτική υποστήριξη `mic-voice-communication` / `mic-voice-recognition`, αποκλείεται με το `--phone-audio` και δεν υποστηρίζεται στο `--ios`).
  - **Κωδικοποιητής & εφεδρεία:** Το Skydive (`/realtime/sd`) διαπραγματεύεται προς το παρόν **μόνο H.264**· το `--video-codec h265` προορίζεται για `--dry-run` ή τελικά σημεία των οποίων η απάντηση SDP διαπραγματεύεται H.265. Αν το H.264 κολλήσει, η αυτόματη εφεδρεία μεταβαίνει σε H.265 μόνο όταν το απομακρυσμένο SDP διαπραγματεύτηκε H.265 (αλλιώς επανεκκινείται η καταγραφή H.264)· το `--no-codec-fallback` απενεργοποιεί αυτή την αυτόματη εφεδρεία/επανεκκίνηση.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Εκτελεί τον διακομιστή MCP stdio JSON-RPC 2.0 για Claude Code, Codex, Cursor και άλλους πελάτες MCP.Το `start_session` δέχεται `"mic": "computer|phone"` (μη έγκυρες τιμές επιστρέφουν σφάλμα).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - Τοπικό HTTP API: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` ή `{}` για όλες).

---

<a id="prerequisites-and-limits"></a>

## Προαπαιτούμενα και όρια

- **scrcpy-server v5.1:** Κατεβαίνει αυτόματα στην πρώτη χρήση στο `~/.skyphone/bin/scrcpy-server-v5.1` με επαλήθευση SHA-256 (`SKYPHONE_SCRCPY_SERVER` για παράκαμψη ή `skyphone doctor --prefetch`).
- **Συνδρομή ChatGPT:** **ChatGPT Plus, Pro και ProMax** υποστηρίζονται όλα για συνεδρίες `/realtime/sd`· απαιτείται ενεργή συνδρομή επί πληρωμή ChatGPT (οι λογαριασμοί Free δεν υποστηρίζουν έλεγχο Skydive σε πραγματικό χρόνο).
- **Κωδικοποιητής βίντεο Skydive:** Οι απαντήσεις SDP του `/realtime/sd` διαπραγματεύονται προς το παρόν **μόνο H.264** — κρατήστε `--video-codec h264` για συνεδρίες Skydive. Το H.265 υποστηρίζεται για `--dry-run` και τελικά σημεία που διαπραγματεύονται H.265 στην απάντηση SDP.
- **Ρυθμίσεις ασφαλείας κατασκευαστών Android (το βίντεο δουλεύει, τα αγγίγματα όχι):**
  - **Xiaomi / Redmi / POCO:** ενεργοποιήστε *Εντοπισμός σφαλμάτων USB (Ρυθμίσεις ασφαλείας)* στις Επιλογές προγραμματιστή.
  - **OPPO / OnePlus / realme:** ενεργοποιήστε τα προσομοιωμένα αγγίγματα USB και *Απενεργοποίηση παρακολούθησης αδειών* στις Επιλογές προγραμματιστή.
  - **vivo / iQOO:** ενεργοποιήστε *Προσομοιωμένα κλικ USB* στις Επιλογές προγραμματιστή.
  - Το `skyphone` εντοπίζει αποτυχίες `INJECT_EVENTS` / `SecurityException` και καταγράφει οδηγίες ανά μάρκα χωρίς να τερματίζει τη συνεδρία.
- **Οθόνες `FLAG_SECURE`:** Οι σελίδες τραπεζών, πληρωμών και κωδικών πρόσβασης εμφανίζουν μαύρα καρέ λόγω της σχεδίασης του Android. Το `skyphone` καταγράφει μια μη εμποδιστική υπόδειξη (`--secure-hint false` για σίγαση)· εισαγάγετε τα διαπιστευτήρια χειροκίνητα στο τηλέφωνο και η συνεδρία συνεχίζεται αυτόματα μόλις κλείσει η ασφαλής σελίδα.
- **Μικρόφωνο macOS:** Παραχωρήστε άδεια Μικροφώνου στο τερματικό / IDE σας στις *Ρυθμίσεις Συστήματος → Απόρρητο & Ασφάλεια → Μικρόφωνο*, ή χρησιμοποιήστε `--text`.
- **Χωρίς ενσωματωμένο φραγμό ενεργειών:** Δεν υπάρχουν παράθυρα επιβεβαίωσης, λίστες επιτρεπόμενων/αποκλεισμένων εφαρμογών ή όρια συχνότητας. Τα μέσα διακοπής είναι `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop` και MCP `stop_session`.

---

<a id="faq"></a>

## Συχνές Ερωτήσεις

<details>
<summary><strong>Μπορώ να χρησιμοποιήσω το skyphone με ChatGPT Plus ή κλειδί API;</strong></summary>

Ναι — **ChatGPT Plus, Pro και ProMax** λειτουργούν όλα με ενεργή συνδρομή επί πληρωμή ChatGPT. Ο έλεγχος πραγματικού χρόνου καλεί το τελικό σημείο `/realtime/sd` του ChatGPT χρησιμοποιώντας τη σύνδεσή σας στο ChatGPT (OAuth προγράμματος περιήγησης ή εισαγόμενα διαπιστευτήρια Codex CLI), όχι κλειδί API πλατφόρμας. Οι λογαριασμοί Free χρειάζονται συνδρομή επί πληρωμή για συνεδρίες Skydive. Τα άμεσα εργαλεία MCP συσκευής (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) δεν χρησιμοποιούν Skydive και λειτουργούν χωρίς συνδρομή.
</details>

<details>
<summary><strong>Πώς συνδέομαι σε απομακρυσμένο διακομιστή ή μέσα στο Codex CLI;</strong></summary>

Μέσα στο Codex (ή σε οποιοδήποτε μηχάνημα με `~/.codex/auth.json`), εκτελέστε `skyphone login --import-codex` — ή `skyphone up`, το οποίο εισάγει αυτόματα τα διαπιστευτήρια Codex όταν το stdin δεν είναι διαδραστικό. Σε κεντρικούς υπολογιστές SSH/χωρίς γραφικό περιβάλλον, εκτελέστε `skyphone login --manual`, ανοίξτε το εμφανιζόμενο URL σε οποιοδήποτε πρόγραμμα περιήγησης και επικολλήστε πίσω στο τερματικό τη διεύθυνση ανακατεύθυνσης `http://localhost:1455/auth/callback?code=...&state=...` (είναι αναμενόμενο η σελίδα να μη φορτώνει στο πρόγραμμα περιήγησης).
</details>

<details>
<summary><strong>Γιατί μαυρίζει η οθόνη σε σελίδες πληρωμής ή κωδικού πρόσβασης;</strong></summary>

Αυτές οι εφαρμογές επισημαίνουν τα παράθυρά τους με `FLAG_SECURE` του Android, που απαγορεύει την καταγραφή οθόνης σε επίπεδο λειτουργικού συστήματος — το `scrcpy` λαμβάνει μαύρα καρέ. Ολοκληρώστε το ασφαλές βήμα χειροκίνητα στο τηλέφωνο· το `skyphone` κρατά τη συνεδρία WebRTC ανοιχτή και συνεχίζει μόλις επιστρέψουν τα κανονικά καρέ.
</details>

<details>
<summary><strong>Επιβεβαιώνει το skyphone πριν στείλει μηνύματα ή πραγματοποιήσει αγορές;</strong></summary>

Όχι. Το `skyphone` είναι σκόπιμα μη εμποδιστικό: οποιαδήποτε οθόνη μπορεί να κατοπτρίσει το ADB μπορεί να τη χειριστεί το μοντέλο. Χρησιμοποιήστε καλά οριοθετημένες προτροπές, δοκιμάστε πρώτα σε δευτερεύουσες συσκευές ή εξομοιωτές και διακόψτε αμέσως τις συνεδρίες με `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop` ή MCP `stop_session`.
</details>

---

<a id="contributing"></a>

## Συνεισφορά

Οι συνεισφορές είναι ευπρόσδεκτες — ιδιαίτερα αναφορές συμβατότητας πραγματικών συσκευών, ακραίες περιπτώσεις χειρονομιών/αναλύσεων και βελτιώσεις εργαλείων MCP. Εκτελέστε τους ίδιους ελέγχους με το [CI](../../.github/workflows/ci.yml) πριν ανοίξετε ένα pull request:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Τα στοιχεία επωνυμίας βρίσκονται στο [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (εικονίδιο εφαρμογής θαμπό γυαλί) και [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (μονόχρωμο πρότυπο γραμμής μενού / favicon).

## 🧩 Περισσότερα Έργα από τον [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — Ανοιχτού κώδικα μπλε άμυνα Counter-REA MCP &amp; CLI που προστατεύει τις κυκλοφορίες λογισμικού σας από πράκτορες αντίστροφης μηχανικής AI.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Εγγενής χώρος εργασίας επιφάνειας εργασίας και κινητού που ενώνει ρομπότ AI με αίθουσες συνεργασίας πολλαπλών πρακτόρων και τοπικό MCP με έγκριση.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Περιβάλλον εκτέλεσης πρακτόρων προγραμματισμού με έναν μικρό πυρήνα κρίσης.

<a id="license"></a>

## Άδεια

Τα ChatGPT και Skydive είναι εμπορικά σήματα της OpenAI.

Διατίθεται με διπλή άδεια, κατ' επιλογήν σας, υπό την [Άδεια MIT](../../LICENSE) ή την [Άδεια Apache, Έκδοση 2.0](../../LICENSE). Πνευματικά δικαιώματα των συντελεστών του skyphone.

## Ιστορικό αστεριών

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

Κοινότητα υποστήριξης: [LINUX DO](https://linux.do)

</div>
