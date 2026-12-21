<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · **ไทย** · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · [Português (Brasil)](README_pt-BR.md) · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="โลโก้ skyphone" width="88" />

# skyphone

### **ChatGPT Skydive → โทรศัพท์ Android ของคุณ พูดหรือพิมพ์เข้าไป สั่งแตะหน้าจอได้ในระดับมิลลิวินาที**

**แอป CLI ที่เขียนด้วย Rust นำ ChatGPT Skydive มาสู่โทรศัพท์ Android เอมูเลเตอร์ หรือ iPhone เครื่องใดก็ได้ — ส่ง H.264 ที่เข้ารหัสจากฮาร์ดแวร์ตรงผ่าน WebRTC โดยไม่แปลงรหัสซ้ำ ควบคุมอัตโนมัติตามความละเอียด และตั้งค่า MCP &amp; Skill สำหรับเอเจนต์ AI ได้ในคลิกเดียว**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/%E0%B8%A3%E0%B8%B8%E0%B9%88%E0%B8%99%E0%B8%A5%E0%B9%88%E0%B8%B2%E0%B8%AA%E0%B8%B8%E0%B8%94-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/%E0%B8%A7%E0%B8%B4%E0%B8%94%E0%B8%B5%E0%B9%82%E0%B8%AD-H.264_%E0%B9%84%E0%B8%A1%E0%B9%88%E0%B8%95%E0%B9%89%E0%B8%AD%E0%B8%87%E0%B9%81%E0%B8%9B%E0%B8%A5%E0%B8%87%E0%B8%A3%E0%B8%AB%E0%B8%B1%E0%B8%AA%E0%B8%8B%E0%B9%89%E0%B8%B3-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_%E0%B9%80%E0%B8%84%E0%B8%A3%E0%B8%B7%E0%B9%88%E0%B8%AD%E0%B8%87%E0%B8%A1%E0%B8%B7%E0%B8%AD-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/%E0%B8%81%E0%B8%B2%E0%B8%A3%E0%B8%97%E0%B8%94%E0%B8%AA%E0%B8%AD%E0%B8%9A-120%2B_%E0%B8%AD%E0%B8%B1%E0%B8%95%E0%B9%82%E0%B8%99%E0%B8%A1%E0%B8%B1%E0%B8%95%E0%B8%B4-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/%E0%B8%AA%E0%B8%B1%E0%B8%8D%E0%B8%8D%E0%B8%B2%E0%B8%AD%E0%B8%99%E0%B8%B8%E0%B8%8D%E0%B8%B2%E0%B8%95-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 เว็บไซต์ทางการ](https://skyphone.timoz.me) · [⬇️ ดาวน์โหลด v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 คู่มือคำสั่ง](#command-reference) · [⚖️ สัญญาอนุญาต](#license)**

[ตั้งค่าด้วยประโยคเดียว](#one-sentence-setup) · [เริ่มต้นใช้งานด่วน](#quick-start) · [แอปเดสก์ท็อป](#desktop-app) · [ใช้งานกับเอเจนต์ AI](#use-with-ai-agents) · [หลักการทำงาน](#how-skyphone-works) · [ระดับความเร็วและความหน่วง](#speed-tiers-and-latency) · [ตารางเปรียบเทียบฟีเจอร์](#feature-matrix) · [การรองรับ iOS](#ios-simulator-and-device-support) · [คำสั่ง](#command-reference) · [ข้อจำกัด](#prerequisites-and-limits) · [คำถามที่พบบ่อย](#faq)

</div>

---

> [!IMPORTANT]
> **แพ็กเกจที่ต้องใช้:** การควบคุม Skydive แบบเรียลไทม์ต้องใช้ **การสมัครสมาชิก ChatGPT แบบเสียเงินที่ใช้งานได้ — Plus, Pro และ ProMax ใช้ได้ทั้งหมด** ลงชื่อเข้าใช้ด้วยบัญชี ChatGPT ของคุณ (OAuth ผ่านเบราว์เซอร์หรือข้อมูลรับรอง Codex CLI); บัญชี Free ต้องอัปเกรดสำหรับเซสชันเรียลไทม์ ส่วนเครื่องมือ MCP โดยตรง (`screenshot`, `tap`, `swipe`, `launch_app`) ทำงานได้โดยไม่ต้องใช้ Skydive
>
> **ใช้เฉพาะกับสิ่งที่ได้รับอนุญาตเท่านั้น:** `skyphone` ไม่มีหน้าต่างยืนยัน ไม่มีรายชื่อแอปที่อนุญาต และไม่จำกัดความถี่ — หาก ADB สะท้อนหน้าจอได้ โมเดลก็สั่งงานหน้าจอนั้นได้ โปรดใช้เฉพาะบนอุปกรณ์และบัญชีที่คุณเป็นเจ้าของหรือได้รับอนุญาต และเตรียม `Ctrl+C` / `skyphone stop` ไว้ใกล้มือเสมอ

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — Skydive บนโทรศัพท์ Android ของคุณ แอป CLI ที่เขียนด้วย Rust นำการควบคุมด้วยเสียงและข้อความของ ChatGPT Skydive มาสู่ Android และ iPhone ผ่าน WebRTC H.264 โดยไม่ต้องแปลงรหัสซ้ำ" width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 สั่งเอเจนต์ AI ตั้งค่าด้วยประโยคเดียว

ใช้ Codex หรือ Claude Code อยู่แล้ว? คัดลอกบรรทัดเดียวด้านล่างส่งให้เอเจนต์ของคุณ เพื่อติดตั้ง ตรวจสอบการเชื่อมต่อ และเริ่มใช้งานอัตโนมัติ:

```text
ช่วยติดตั้งและเริ่มใช้งาน https://github.com/qybaihe/skyphone (ติดตั้งทั้ง CLI และ Agent Skill/MCP) ตรวจสอบ ADB และการเชื่อมต่อโทรศัพท์ของฉัน ใช้ข้อมูลล็อกอิน Codex ในเครื่องก่อนผ่าน skyphone login --import-codex (ถ้าไม่มีให้ใช้ skyphone login ผ่านเบราว์เซอร์) เมื่อเชื่อมต่อสำเร็จให้ตอบว่า "ยืนยันการเริ่มใช้งาน" และถามฉันว่าต้องการกด Star ให้โปรเจกต์นี้บน GitHub ไหม
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ WebRTC แบบไม่แปลงรหัสซ้ำ
`scrcpy-server` v5.1 (ดาวน์โหลดอัตโนมัติพร้อมตรวจสอบ SHA-256) เข้ารหัส H.264 เพียงครั้งเดียวด้วย MediaCodec ฮาร์ดแวร์ของโทรศัพท์ `skyphone` จัดแพ็กเกจ Annex-B เป็น RTP (`STAP-A` / `FU-A` / `AP`) โดยตรง ใช้ **CPU เพียง ~2%** ที่ความเร็ววัดจริง **17–24 fps** และรองรับการสลับสำรองไป H.265 ที่ตรวจสอบผ่าน SDP

</td>
<td width="33%" valign="top">

### 🎯 เรขาคณิตแบบอะตอมมิก รองรับทุกหน้าจอ
ไม่ฝังค่าความละเอียดตายตัว สตรีมจะปรับขนาดจาก `wm size` ไปเป็นเฟรมที่จัดแนว 16px (`--max-long-edge 1056`) ผ่านสแนปช็อตอะตอมมิก 3 ชั้น (**เชิงตรรกะ → วิดีโอ → พิกเซล**) สลับแนวตั้ง แนวนอน และจอพับได้ทันที หรือควบคุมโทรศัพท์หลายเครื่องพร้อมกันด้วย `scid` และพอร์ตที่แยกอิสระ

</td>
<td width="33%" valign="top">

### 🤖 ออกแบบมาเพื่อเอเจนต์ตั้งแต่แรก
`skyphone skill install` และ `skyphone mcp install` เชื่อมต่อ Codex, Claude Code และ Cursor ในขั้นตอนเดียว เอเจนต์ตรวจวินิจฉัยตัวเองผ่าน `skyphone doctor --json` (พร้อมคำสั่ง `fix` ที่รันได้จริง) รันงานแบบจำกัดเวลาด้วย `run --once` หรือทำงานเบื้องหลังต่อเนื่องด้วย `up --daemon`

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## เริ่มต้นใช้งานด่วน

**สิ่งที่ต้องเตรียม:** `adb`, `libopus` + `pkg-config` (เมื่อคอมไพล์จากซอร์สโค้ด; Rust **1.85+**) อุปกรณ์หรือเอมูเลเตอร์ Android ที่เปิด USB ดีบัก แล้ว และ **การสมัครสมาชิก ChatGPT แบบเสียเงินที่ใช้งานได้ (Plus, Pro หรือ ProMax)**

### 1. การติดตั้ง

**ตัวเลือก A — ดาวน์โหลดไบนารีสำเร็จรูป v0.1.0** ([รุ่นทั้งหมดและ `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)):

| แพลตฟอร์ม | แอปเดสก์ท็อป (แถบเมนู / ถาดระบบ + ภาพพรีวิวสด) | CLI ไฟล์เดียว |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *(รวมการรองรับ iOS)* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *(รวมการรองรับ iOS)* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> บิลด์ v0.1.0 ยังไม่ได้เซ็นโค้ดหรือผ่านการ รับรองความปลอดภัย บน macOS ให้คลิกขวาที่ `skyphone.app` → **เปิด** ในการเปิดครั้งแรก (หรือรัน `xattr -dr com.apple.quarantine /Applications/skyphone.app`) บน Windows หากพบ SmartScreen ให้คลิก **ข้อมูลเพิ่มเติม → เรียกใช้งานต่อไป** การควบคุม Android ต้องมี `adb` ([Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)) อยู่ใน `PATH`

**ตัวเลือก B — คอมไพล์จากซอร์สโค้ด** (Rust **1.85+**):

```bash
# แพ็กเกจที่ระบบ macOS ต้องใช้
brew install opus pkg-config android-platform-tools

# แพ็กเกจที่ระบบ Ubuntu / Debian ต้องใช้
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# คอมไพล์และติดตั้ง CLI ไฟล์เดียว (เพิ่ม `--features ios` หากต้องการรองรับ iOS โปรแกรมจำลอง)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. ลงชื่อเข้าใช้

```bash
skyphone login                   # แนะนำ: เปิดเบราว์เซอร์ + หน้า รับผลตอบกลับ บน localhost
skyphone login --import-codex    # หรือใช้ข้อมูลล็อกอินของ Codex CLI ซ้ำ (~/.codex/auth.json หรือระบุพาธเอง)
skyphone login --manual          # SSH / ไม่มีหน้าจอ: เปิด URL ในเบราว์เซอร์ใดก็ได้ แล้ววาง URL รับผลตอบกลับ ที่ถูกเปลี่ยนเส้นทางกลับมา

skyphone login --status          # ตรวจสอบแพ็กเกจ วันหมดอายุ และพาธข้อมูลรับรอง (ไม่แสดงโทเทนเด็ดขาด)
skyphone login --force           # สลับบัญชี / ยืนยันตัวตนใหม่
skyphone logout                  # ลบ ~/.skyphone/auth.json (จะไม่ลบพาธภายนอกที่ระบุด้วย --auth-file)
```

ข้อมูลรับรองจะบันทึกไว้ที่ `~/.skyphone/auth.json` (`0600` ต่ออายุอัตโนมัติ) เปลี่ยนพาธได้ด้วย `--auth-file <path>` หรือ `SKYPHONE_AUTH_FILE`

### 3. พูดคุย เขียนสคริปต์ หรือเริ่มในคำสั่งเดียว

```bash
# วิธีคลาสสิกสองคำสั่ง: พูดคุยกับโทรศัพท์ของคุณ (ค่าเริ่มต้นเป็นเสียง พิมพ์ข้อความในเทอร์มินัลได้ตลอดเวลา)
skyphone run

# หรือตั้งค่าและเริ่มในคำสั่งเดียว: ล็อกอินอัตโนมัติ เริ่ม adb เชื่อมต่อเอมูเลเตอร์อัตโนมัติ ดาวน์โหลดล่วงหน้า และล้างของค้าง
skyphone up --voice
skyphone up --voice --mic phone   # พูดเข้าไมโครโฟนของโทรศัพท์ Android 11+ แทนไมโครโฟนคอมพิวเตอร์
skyphone up --voice --speed ultrafast   # ระดับเสียงความหน่วงต่ำสุด (ใช้โควตาสูงสุด 10 เท่า)

# รันคำสั่งเดียวแบบจำกัดเวลา แล้วออกอัตโนมัติเมื่อเสร็จ
skyphone run --once --max-duration 60 --text "เปิดการตั้งค่าและตรวจสอบการใช้งานแบตเตอรี่"

# ทดสอบวิดีโอ scrcpy + เสียงจากโทรศัพท์ในเครื่องโดยไม่ต้องลงชื่อเข้าใช้
skyphone run --dry-run --phone-audio
```

### 4. ADB ไร้สายและค่าพรีเซ็ตเอมูเลเตอร์

```bash
# ดีบักไร้สาย Android 11+ (พิมพ์รหัสจับคู่แบบไม่แสดงตัวอักษร)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# พรีเซ็ตเอมูเลเตอร์คลิกเดียว
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox: 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# ตรวจสอบอุปกรณ์ จอพับ และขนาดสตรีมที่เจรจาได้
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ แอปเดสก์ท็อป (macOS & Windows)

<div align="center">

<img src="../assets/app-connected.png" alt="แอป skyphone แสดงหน้าจอมือถือแบบเรียลไทม์พร้อมการควบคุมด้วยเสียงและข้อความ" width="920" />

ชอบดูหน้าจอมากกว่าพิมพ์ในเทอร์มินัล? แอปเนทีฟผสานไอคอนเมนูบาร์ / ถาดระบบเข้ากับหน้าจอพรีวิวมือถือแบบเรียลไทม์ —— ลงชื่อเข้าใช้ ChatGPT เชื่อมต่อผ่าน USB, ADB ไร้สาย หรือเอมูเลเตอร์ แล้วพูดหรือพิมพ์เพื่อดู Skydive ควบคุมหน้าจอมือถือของคุณได้ทันที **[ดาวน์โหลดแอปเดสก์ท็อป v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="หน้าลงชื่อเข้าใช้ผ่าน ChatGPT หรือนำเข้าข้อมูลจาก Codex CLI" width="440" /> <img src="../assets/app-idle.png" alt="หน้าสแกนหาอุปกรณ์ USB, ADB ไร้สาย และ iOS Simulator โดยอัตโนมัติ" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## ใช้งานร่วมกับเอเจนต์ AI

ลงทะเบียน [สกิล `skyphone`](../../skills/skyphone/SKILL.md) ที่แนบมาและเซิร์ฟเวอร์ MCP แบบ stdio เพียงครั้งเดียว จากนั้นให้เอเจนต์เขียนโค้ดของคุณวินิจฉัยและควบคุมโทรศัพท์ได้ด้วยตัวเอง:

```bash
# 1. ติดตั้ง SKILL.md ลงในโฟลเดอร์เอเจนต์ที่มีอยู่ (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# ตัวเลือก: --agent codex|claude|agents|all · --dir <พาธ> · --print · --force

# 2. ลงทะเบียนเซิร์ฟเวอร์ MCP ของ skyphone (สำรองค่าเดิมเป็น .bak)
skyphone mcp install --agent codex      # เขียน ~/.codex/config.toml
skyphone mcp install --agent claude     # รวมเข้ากับ ./.mcp.json
skyphone mcp install --agent cursor     # รวมเข้ากับ ./.mcp.json

# 3. รันการตรวจสุขภาพระบบสำหรับเอเจนต์ (JSON checks[] พร้อมคำสั่ง `fix` ที่รันได้)
skyphone doctor --json
```

จากนั้นสั่งงานเอเจนต์ด้วยภาษาธรรมชาติ เช่น *"เชื่อมต่อโทรศัพท์ฉันแล้วเปิดการตั้งค่าเพื่อดูการใช้แบตเตอรี่"* เอเจนต์จะทำดังนี้:

1. **ซ่อมแซมการตั้งค่าด้วยตัวเอง:** รัน `skyphone doctor --json` และสั่งรันคำสั่ง `fix` ของรายการที่ไม่ผ่าน (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch` หรือ `skyphone doctor --fix`)
2. **ลงมือและตรวจสอบ:** รันงานแบบจำกัดขอบเขต (`skyphone run --text "..." --once --max-duration 60`) หรือเรียกใช้เครื่องมือ MCP โดยตรง (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`)
3. **ทำงานเบื้องหลังเมื่อสั่ง:** เปิด `skyphone up --voice --daemon` ตรวจสอบด้วย `skyphone status --json` และปิดทำความสะอาดด้วย `skyphone stop --all`

### เครื่องมือ MCP ที่มาพร้อมกัน (`skyphone mcp`, โปรโตคอล `2024-11-05`)

| เครื่องมือ | หน้าที่ | ต้องล็อกอิน Skydive ไหม? |
| :--- | :--- | :---: |
| `list_devices` | แสดงรายการอุปกรณ์ออนไลน์ รุ่น เวอร์ชัน OS ความละเอียด และจอแสดงผล | ไม่ใช่ |
| `screenshot` | จับภาพหน้าจอปัจจุบันเป็นไฟล์ PNG | ไม่ใช่ |
| `tap` / `swipe` | แตะตามพิกัดหรือปัดแบบกำหนดเวลา โดยแมปผ่าน `GeometrySnapshot` | ไม่ใช่ |
| `tap_text` | ค้นหาองค์ประกอบ UIAutomator จากข้อความ / content-desc แล้วแตะตรงกลาง | ไม่ใช่ |
| `launch_app` | เปิดแอปด้วยชื่อแพ็กเกจหรือชื่อเล่น (`wechat`, `camera`, `settings`, ...) | ไม่ใช่ |
| `nav` | การนำทางระบบ (`back`, `home`, `recents`, `notifications`) | ไม่ใช่ |
| `start_session` | เริ่มเซสชัน Skydive แบบเรียลไทม์ (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | ใช่ |
| `send_instruction` | ส่งข้อความสั่งงานต่อเนื่องเข้าเซสชันที่กำลังรัน | ใช่ |
| `stop_session` | หยุดเซสชันของอุปกรณ์เครื่องหนึ่งหรือทุกเซสชันที่ทำงานอยู่ | — |

---

<a id="how-skyphone-works"></a>

## skyphone ทำงานอย่างไร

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

| เสาหลัก | กลไก | ประโยชน์ที่ได้ |
| :--- | :--- | :--- |
| **สตรีมมีเดียไม่แปลงรหัสซ้ำ** | MediaCodec ของโทรศัพท์เข้ารหัสเพียงครั้งเดียว `skyphone` จัดแพ็กเกจ NALU แบบ Annex-B เป็น RTP พร้อมการรีเซ็ตคีย์เฟรม PLI/FIR แบบ ป้องกันการส่งซ้ำถี่เกิน และ รักษาการเชื่อมต่อ IDR | ไม่ต้องใช้วงจรถอดรหัส-เข้ารหัสใหม่ด้วย FFmpeg/GStreamer บนเครื่องโฮสต์ ใช้ CPU ~2% และความหน่วงจากหน้าจอถึงโมเดลต่ำกว่าหนึ่งวินาที |
| **เรขาคณิตอะตอมมิก 3 ชั้น** | `ArcSwap<GeometrySnapshot>` ผูกขนาดเชิงตรรกะของโมเดล ขนาดวิดีโอที่เข้ารหัส และรอบการหมุนจอ เข้ากับพิกเซลจริงแบบอะตอมมิก | การแตะของโมเดลแม่นยำระดับพิกเซลแม้หมุนจอ สลับจอพับ หรือปรับขนาดความละเอียด |
| **เซสชันที่คืนตัวได้ดี** | `--reconnect-policy never\|scrcpy-only\|always` (ค่าเริ่มต้น `always` ในโหมดโต้ตอบ, `never` เมื่อใช้ `--once`), `--max-retries 6` พร้อม แบบทวีคูณ การรอถอยหลัง | `scrcpy-only` จะรีสตาร์ตสตรีมโทรศัพท์ที่หลุดโดยยังคงเซสชัน WebRTC ไว้ |
| **การแยกอุปกรณ์หลายเครื่อง** | `scid` สุ่มต่ออุปกรณ์ (`localabstract:scrcpy_<scid>`) พอร์ต `adb forward` แบบไดนามิก `GeometryTracker` และรายการใน `SessionRegistry` | `--device A --device B` รันเซสชันพร้อมกันโดยไม่ชนกันทั้งซ็อกเก็ตและพิกัด |
| **การสั่งงานและพิมพ์อย่างเป็นธรรมชาติ** | ปัดจากขอบเพื่อย้อนกลับ/โฮม/แอปล่าสุด หยีกสองนิ้วเพื่อซูม ปัดเร็วแบบมีแรงเฉื่อย กดค้าง และวางข้อความ UTF-8 ผ่านคลิปบอร์ดพร้อมคืนค่าคลิปบอร์ดเดิมอัตโนมัติ | รองรับการนำทางด้วยท่าทางสมัยใหม่และข้อความที่ไม่ใช่ ASCII ได้ทันที |

---

<a id="speed-tiers-and-latency"></a>

## ระดับความเร็วและความหน่วง

เลือก `--speed` ใน `run` / `up` / `serve` (หรือ `speed` ใน MCP `start_session`) เพื่อเลือกสมดุลระหว่างความหน่วงกับโควตา:

| แฟล็ก | `session.model` | พฤติกรรม | ผลต่อโควตา |
| :--- | :--- | :--- | :--- |
| `--speed default` *(ค่าเริ่มต้น)* | `sd-fast` | การตอบสนองสมดุล เหมาะสำหรับ QA ระบบอัตโนมัติ และเซสชันยาว | 1× ระดับฐาน |
| `--speed ultrafast` | `sd-ultrafast` | ความหน่วงตอบสนองต่ำสุดสำหรับการสั่งงานด้วยเสียงแบบโต้ตอบ | ใช้โควตา**สูงสุด 10×** (ตามข้อมูลของ OpenAI) |
| `--model <slug>` | `<slug>` | ระบุโมเดลโดยตรง (มีความสำคัญเหนือ `--speed`; ต้องตรงกับ `^[a-z0-9][a-z0-9_-]{0,63}$`) | ขึ้นอยู่กับโมเดล |

ใช้ร่วมกับ `--reasoning low|medium|high|xhigh` (ค่าเริ่มต้น `low`) เพื่อปรับระดับการคิดวิเคราะห์ในแต่ละขั้นตอน

### ประสิทธิภาพที่วัดได้และการตรวจสอบ

| ตัวชี้วัด | ค่าที่วัดได้ / ค่าเริ่มต้น | ขอบเขตและหมายเหตุ |
| :--- | :--- | :--- |
| **จากเริ่มต้นจนเซสชันพร้อม** | **~1.4–2.3 s** | อุปกรณ์ Android ในเครื่อง + การจับมือ WebRTC บนฮาร์ดแวร์/เครือข่ายที่ทดสอบ |
| **ช่วงเวลาเฉลี่ยมัธยฐานต่อการกระทำ** | **~0.93 s** | วงจรครบวงจรจากคำสั่งโมเดลถึงการสั่งงาน scrcpy |
| **CPU วิดีโอ Android / อัตราเฟรม** | **~2% CPU · 17–24 fps** | ส่งผ่าน H.264 จากฮาร์ดแวร์โดยตรง ไม่ถอดรหัสวิดีโอบนโฮสต์ |
| **การส่งคำสั่งควบคุม Android** | **~2 ms** | การเขียนลงซ็อกเก็ตควบคุม scrcpy ในเครื่อง |
| **ระดับสตรีม USB / ไร้สาย** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | ปรับบิตเรตอัตโนมัติตามการสูญเสีย RTCP และ RTT (`--no-adaptive-bitrate` เพื่อปิด) |
| **ไปป์ไลน์ iOS โปรแกรมจำลอง** | **~19.7 fps · ~49 ms capture+encode** | iPhone 17 โปรแกรมจำลอง (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; HTTP RTT ของการแตะ W3C ~0.58 วินาที |
| **การตรวจสอบอัตโนมัติ** | **120+ การทดสอบ · CI บน Ubuntu + macOS** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([เวิร์กโฟลว์](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## ตารางเปรียบเทียบฟีเจอร์

| ความสามารถ | Android (USB / ไร้สาย) | เอมูเลเตอร์ (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| สตรีมขาขึ้นวิดีโอ H.264 (`packetization-mode=1`) | **ไม่แปลงรหัสซ้ำ** (`scrcpy` v5.1) | **ไม่แปลงรหัสซ้ำ** | WDA MJPEG → OpenH264 (**ทดสอบบน โปรแกรมจำลอง แล้ว**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` หรือปลายทางที่เจรจา H.265 ผ่าน SDP; สลับสำรองอัตโนมัติโดยดูจาก SDP (`--no-codec-fallback` เพื่อปิด) | ใช่ | ไม่ใช่ |
| การปรับตัวตามความละเอียด / การหมุน / จอพับ | ใช่ (`--displays`, `--display`, ติดตามจอที่ใช้งานอัตโนมัติ) | ใช่ | แมปพอยต์ UIKit @2x/@3x ทั้งแนวตั้งและแนวนอน |
| แตะ ลาก เลื่อน ท่าทาง หยีก ปัดเร็ว | ใช่ (การควบคุม scrcpy แบบหลายพอยน์เตอร์ 32B) | ใช่ | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| รับเสียงพูด (`cpal` + Opus 48 kHz) | ใช่ (ค่าเริ่มต้นใน `run` แบบโต้ตอบ) | ใช่ | ใช่ (`run --ios`) |
| รับเสียงจากไมโครโฟนโทรศัพท์ (`--mic phone`, Android 11+) | ใช่ (scrcpy `audio_source=mic` Opus) | ใช่ | ไม่ใช่ |
| สตรีมเสียงจากโทรศัพท์ (`--phone-audio`, Android 11+) | ใช่ (ซ็อกเก็ต Opus ของ scrcpy มิกซ์กับไมโครโฟน) | ใช่ | ไม่ใช่ |
| การอ้างอิงตำแหน่งผสม UIAutomator (`--uiautomator`, `tap_text`) | ใช่ | ใช่ | ไม่ใช่ |
| เปิดแอปด่วน (`skyphone open`, `launch_app`) | ใช่ (ชื่อเล่น CN/EN 20+ รายการ + ค้นหาแอปกล้องตามยี่ห้อ) | ใช่ | ใช่ (`skyphone open settings --device <udid>`) |
| วาง UTF-8 + คืนค่าคลิปบอร์ด | ใช่ (`--no-clipboard-restore` เพื่อไม่คืนค่า) | ใช่ | คลิปบอร์ด WDA / การกระทำข้อความ |
| การค้นหาและจับคู่ | `adb`, `pair` / `connect` ไร้สาย, เชื่อมต่อใหม่แบบ การรอถอยหลัง | พรีเซ็ตคลิกเดียว | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| เซิร์ฟเวอร์ MCP, Agent Skill, HTTP API, หลายอุปกรณ์ | ใช่ | ใช่ | ผ่าน `DeviceAdapter` |

---

<a id="ios-simulator-and-device-support"></a>

## การรองรับ iOS โปรแกรมจำลอง และอุปกรณ์จริง

คอมไพล์ด้วย `--features ios` (หรือดาวน์โหลด CLI สำหรับ macOS v0.1.0 ที่รวมไว้แล้ว; ใช้ `--release` ตอนคอมไพล์เพื่อการถอดรหัส MJPEG และเข้ารหัส OpenH264 ที่ลื่นไหล) แล้วรัน WebDriverAgent บน โปรแกรมจำลอง ที่บูตอยู่ (`CODE_SIGNING_ALLOWED=NO` ไม่ต้องใช้ Apple ID):

```bash
# บน macOS ตั้งค่า SDKROOT เพื่อให้ซอร์ส C++ ของ OpenH264 ค้นหาเฮดเดอร์ระบบเจอ
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# ค้นหา iOS โปรแกรมจำลอง / อุปกรณ์ที่บูตอยู่โดยไม่ต้องใช้ adb
./target/release/skyphone devices --platform ios

# วัดไปป์ไลน์วิดีโอ WDA MJPEG → OpenH264 แบบออฟไลน์
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# ควบคุม Skydive แบบเรียลไทม์ผ่าน WDA (SKYPHONE_WDA_URL หรือ http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "เปิดการตั้งค่าแล้วเลื่อนลง" --once

# เปิดแอปด่วนบน iOS
./target/release/skyphone open settings --device <simulator-udid>
```

- **ทดสอบแล้วบน iOS โปรแกรมจำลอง:** ทดสอบครบวงจรบน **iPhone 17 โปรแกรมจำลอง (iOS 27.2)** — จับภาพ WDA MJPEG → OpenH264 Baseline Annex-B → WebRTC การแมปพิกัด 3 ชั้น (`IosCoordMapper`: เฟรมโมเดล → พิกเซลที่เข้ารหัส → พอยต์ UIKit) และการแตะ/เลื่อนด้วย WDA W3C Actions ภายใน `com.apple.Preferences` CI จะรันการทดสอบ WebRTC แบบกำหนดผลลัพธ์ได้ด้วย mock-WDA + mock-Skydive (`tests/ios_simulator.rs`)
- **iPhone เครื่องจริง (ยังไม่ได้ทดสอบบนฮาร์ดแวร์จริง):** ต้องใช้อุปกรณ์ที่เชื่อถือและจับคู่แล้วซึ่งเปิดโหมดนักพัฒนา บิลด์ WebDriverAgent ที่เซ็นชื่อแล้ว และบน iOS 17+ ต้องมีอุโมงค์ CoreDevice (`pymobiledevice3 remote start-tunnel` หรือ `go-ios tunnel start`) ส่งต่อพอร์ต `8100`/`9100` การเข้ารหัส OpenH264 ด้วยซอฟต์แวร์และคำสั่ง HTTP ของ WDA มีความหน่วงสูงกว่าช่องทาง scrcpy ที่ไม่แปลงรหัสซ้ำของ Android

---

<a id="command-reference"></a>

## คู่มือคำสั่ง

แฟล็กส่วนกลาง (วางก่อนหรือหลังคำสั่งย่อยก็ได้): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`; จะค้นหาตามลำดับ `PATH`, `SKYPHONE_ADB` แล้วจึงใช้ `adb` ที่มากับ MuMu)

### การยืนยันตัวตน
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - ค่าเริ่มต้นใช้ OAuth 2.0 PKCE ผ่านเบราว์เซอร์กับ ChatGPT (ลิงก์คลิกได้ หน้ารับผลตอบกลับบน `localhost:1455/auth/callback` และแจ้งเตือนหากใช้บัญชี Free หรือยังไม่ได้สมัครสมาชิกแบบเสียเงิน) `--manual` ให้วาง URL บนโฮสต์ SSH/ไร้หน้าจอ `--force` ล็อกอินใหม่แม้ข้อมูลรับรองยังใช้ได้ `--status` แสดงแพ็กเกจ/วันหมดอายุ/พาธ และออกด้วยรหัสไม่ใช่ศูนย์หากยังไม่ได้ล็อกอิน
- **`skyphone logout`**
  - ลบข้อมูลรับรองที่บันทึกใน `~/.skyphone/` และจะปฏิเสธการลบพาธภายนอกจาก `--auth-file`

### การติดตั้งเอเจนต์และเซสชันเบื้องหลัง
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - ตรวจสอบไบนารี การยืนยันตัวตน เครือข่าย `adb` อุปกรณ์ `scrcpy_server` สถานะอุปกรณ์ และไมโครโฟน คืนค่า `ok` / `warn` / `fail` พร้อมคำสั่ง `fix` ที่รันได้ `--prefetch` ดาวน์โหลด `scrcpy-server` `--fix` ล้าง `app_process` ของ scrcpy ที่ค้างอยู่และรายการ `adb forward` เก่า
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - เริ่มต้นในคำสั่งเดียว: ตรวจล็อกอิน (นำเข้าข้อมูลรับรอง Codex อัตโนมัติเมื่อใช้ `--import-codex` หรือ stdin ไม่โต้ตอบ), `adb start-server`, เชื่อมต่อเอมูเลเตอร์อัตโนมัติ, โหลด scrcpy ล่วงหน้า, ล้างของค้าง แล้วรัน `run` `--daemon` จะแยกไปทำงานเบื้องหลังที่ `~/.skyphone/run/<serial>.pid` และ `<serial>.log`
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - ตรวจสอบและหยุดเซสชันเบื้องหลัง `up --daemon` อย่างนุ่มนวล (`SIGTERM`)
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - ติดตั้ง [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) ที่แนบมาลงในโฟลเดอร์สกิลของเอเจนต์ที่มีอยู่ (ค่าเริ่มต้น `all`; จะไม่เขียนทับหากไม่ระบุ `--force`)
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - เขียนหรือรวมการตั้งค่าไคลเอนต์ MCP (สำรองไฟล์เดิมเป็น `.bak` และข้ามหากตั้งค่าไว้แล้ว)

### อุปกรณ์ แอป และการนำทาง
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — จับคู่ดีบักไร้สาย Android 11+ (รองรับตัวแปรสภาพแวดล้อม `SKYPHONE_PAIR_CODE`)
- **`skyphone connect <ip:port|preset>`** — เชื่อมต่อ ADB ไร้สาย; พรีเซ็ต: `mumu`, `ldplayer`, `nox`, `bluestacks`
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — แสดงอุปกรณ์ Android และ/หรือ iOS, DPI/พอยต์, ขนาดสตรีม และจอแสดงผล (`--platform ios` ต้องคอมไพล์ด้วย `--features ios`)
- **`skyphone open <app|package> [--device <serial|udid>]`** — เปิดด้วยแพ็กเกจหรือชื่อเล่น (`wechat`, `alipay`, `camera` ค้นหาตามยี่ห้อ, `settings` และชื่อเล่นแอป CN/EN อีก 20+ รายการ)
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — ส่งท่าทางระบบหรืออีเวนต์ปุ่มกด

### เซสชันเรียลไทม์และเซิร์ฟเวอร์
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - เริ่มเซสชันเสียง/ข้อความแบบเรียลไทม์พร้อมกันหนึ่งรายการขึ้นไป (ค่าเริ่มต้น: USB `4 Mbps @ 24 fps`, ไร้สาย `2 Mbps @ 15 fps`) `--ios` มุ่งเป้าไปที่ โปรแกรมจำลอง/อุปกรณ์ iOS ผ่าน WebDriverAgent (`SKYPHONE_WDA_URL`, ค่าเริ่มต้น `http://127.0.0.1:8100`)`--mic computer|phone` เลือกไมโครโฟนสำหรับเสียงพูด (ค่าเริ่มต้น `computer`; `phone` บันทึกไมโครโฟนอุปกรณ์ Android 11+ ผ่าน scrcpy `audio_source=mic` และสลับสำรองไปที่ `mic-voice-communication` / `mic-voice-recognition` อัตโนมัติ ใช้ร่วมกับ `--phone-audio` ไม่ได้ และ `--ios` ยังไม่รองรับ)
  - **ตัวแปลงสัญญาณและการสลับสำรอง:** Skydive (`/realtime/sd`) ปัจจุบันเจรจาเฉพาะ **H.264 เท่านั้น**; `--video-codec h265` ใช้สำหรับ `--dry-run` หรือปลายทางที่ตอบ SDP เป็น H.265 หาก H.264 หยุดชะงัก ระบบจะสลับไป H.265 อัตโนมัติเฉพาะเมื่อ SDP ปลายทางเจรจา H.265 ไว้ (มิฉะนั้นจะรีสตาร์ตการจับภาพ H.264) `--no-codec-fallback` ปิดการสลับสำรอง/รีสตาร์ตอัตโนมัตินี้
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - รันเซิร์ฟเวอร์ MCP แบบ stdio JSON-RPC 2.0 สำหรับ Claude Code, Codex, Cursor และไคลเอนต์ MCP อื่น ๆ`start_session` รองรับ `"mic": "computer|phone"` (ค่าที่ไม่ถูกต้องจะคืนข้อผิดพลาด)
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - HTTP API ในเครื่อง: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` หรือ `{}` สำหรับทั้งหมด)

---

<a id="prerequisites-and-limits"></a>

## สิ่งที่ต้องเตรียมและข้อจำกัด

- **scrcpy-server v5.1:** ดาวน์โหลดอัตโนมัติเมื่อใช้ครั้งแรกไปที่ `~/.skyphone/bin/scrcpy-server-v5.1` พร้อมตรวจสอบ SHA-256 (เปลี่ยนพาธได้ด้วย `SKYPHONE_SCRCPY_SERVER` หรือใช้ `skyphone doctor --prefetch`)
- **แพ็กเกจ ChatGPT:** เซสชัน `/realtime/sd` รองรับ **ChatGPT Plus, Pro และ ProMax** ทั้งหมด โดยต้องมีการสมัครสมาชิก ChatGPT แบบเสียเงินที่ใช้งานได้ (บัญชี Free ไม่รองรับการควบคุม Skydive แบบเรียลไทม์)
- **ตัวแปลงสัญญาณวิดีโอของ Skydive:** คำตอบ SDP ของ `/realtime/sd` ปัจจุบันเจรจาเฉพาะ **H.264 เท่านั้น** — คงค่า `--video-codec h264` ไว้สำหรับเซสชัน Skydive ส่วน H.265 รองรับ `--dry-run` และปลายทางที่เจรจา H.265 ในคำตอบ SDP
- **การตั้งค่าความปลอดภัยของผู้ผลิต Android (วิดีโอขึ้นแต่แตะแล้วไม่ติด):**
  - **Xiaomi / Redmi / POCO:** เปิด *USB ดีบัก (Security settings)* ในตัวเลือกสำหรับนักพัฒนา
  - **OPPO / OnePlus / realme:** เปิดการแตะจำลองผ่าน USB และ *ปิดการตรวจสอบสิทธิ์* ในตัวเลือกสำหรับนักพัฒนา
  - **vivo / iQOO:** เปิด *การคลิกจำลองผ่าน USB* ในตัวเลือกสำหรับนักพัฒนา
  - `skyphone` ตรวจจับข้อผิดพลาด `INJECT_EVENTS` / `SecurityException` และบันทึกคำแนะนำเฉพาะยี่ห้อโดยไม่ปิดเซสชัน
- **หน้าจอ `FLAG_SECURE`:** หน้าธนาคาร การชำระเงิน และรหัสผ่านจะส่งเฟรมสีดำตามการออกแบบของ Android `skyphone` จะบันทึกคำเตือนแบบไม่ขัดขวาง (`--secure-hint false` เพื่อปิดเสียง); กรอกข้อมูลรับรองด้วยตนเองบนโทรศัพท์ แล้วเซสชันจะกลับมาทำงานอัตโนมัติเมื่อปิดหน้าที่ปลอดภัยนั้น
- **ไมโครโฟนบน macOS:** อนุญาตสิทธิ์ไมโครโฟนให้เทอร์มินัล / IDE ใน *การตั้งค่าระบบ → ความเป็นส่วนตัวและความปลอดภัย → ไมโครโฟน* หรือใช้ `--text`
- **ไม่มีการคัดกรองการกระทำในตัว:** ไม่มีกล่องยืนยัน รายชื่ออนุญาต/บล็อกแอป หรือการจำกัดความถี่ วิธีหยุดการทำงานคือ `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop` และ MCP `stop_session`

---

<a id="faq"></a>

## คำถามที่พบบ่อย

<details>
<summary><strong>ใช้ skyphone กับ ChatGPT Plus หรือ API key ได้ไหม?</strong></summary>

ได้ — **ChatGPT Plus, Pro และ ProMax** ใช้งานได้ทั้งหมดเมื่อมีการสมัครสมาชิก ChatGPT แบบเสียเงินที่ใช้งานได้ การควบคุมแบบเรียลไทม์เรียกใช้ปลายทาง `/realtime/sd` ของ ChatGPT ด้วยการลงชื่อเข้าใช้ ChatGPT ของคุณ (OAuth ผ่านเบราว์เซอร์หรือข้อมูลรับรอง Codex CLI ที่นำเข้า) ไม่ใช่ API key ของแพลตฟอร์ม บัญชี Free ต้องสมัครสมาชิกแบบเสียเงินสำหรับเซสชัน Skydive ส่วนเครื่องมือ MCP โดยตรง (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) ไม่ใช้ Skydive และทำงานได้โดยไม่ต้องสมัครสมาชิก
</details>

<details>
<summary><strong>จะลงชื่อเข้าใช้บนเซิร์ฟเวอร์ระยะไกลหรือใน Codex CLI ได้อย่างไร?</strong></summary>

ภายใน Codex (หรือเครื่องใดก็ตามที่มี `~/.codex/auth.json`) ให้รัน `skyphone login --import-codex` — หรือ `skyphone up` ซึ่งจะนำเข้าข้อมูลรับรอง Codex อัตโนมัติเมื่อ stdin ไม่ได้โต้ตอบ บนโฮสต์ SSH/ไร้หน้าจอ ให้รัน `skyphone login --manual` เปิด URL ที่พิมพ์ออกมาในเบราว์เซอร์ใดก็ได้ แล้ววางที่อยู่ `http://localhost:1455/auth/รับผลตอบกลับ?code=...&state=...` ที่ถูกเปลี่ยนเส้นทางกลับเข้าเทอร์มินัล (การที่หน้าเบราว์เซอร์โหลดไม่ขึ้นเป็นเรื่องปกติ)
</details>

<details>
<summary><strong>ทำไมหน้าจอถึงดำเมื่ออยู่ในหน้าชำระเงินหรือใส่รหัสผ่าน?</strong></summary>

แอปเหล่านั้นตั้งค่าหน้าต่างด้วย `FLAG_SECURE` ของ Android ซึ่งห้ามการจับภาพหน้าจอในระดับระบบปฏิบัติการ `scrcpy` จึงได้รับเฟรมสีดำ โปรดทำขั้นตอนความปลอดภัยด้วยตนเองบนโทรศัพท์ `skyphone` จะเปิดเซสชัน WebRTC ค้างไว้และทำงานต่อทันทีที่เฟรมปกติกลับมา
</details>

<details>
<summary><strong>skyphone จะขอยืนยันก่อนส่งข้อความหรือชำระเงินหรือไม่?</strong></summary>

ไม่ `skyphone` ถูกออกแบบมาให้ไม่หยุดรอโดยเจตนา: หน้าจอใดก็ตามที่ ADB สะท้อนได้ โมเดลสามารถสั่งงานได้ โปรดใช้คำสั่งที่จำกัดขอบเขตชัดเจน ทดสอบบนอุปกรณ์สำรองหรือเอมูเลเตอร์ก่อน และหยุดเซสชันทันทีด้วย `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop` หรือ MCP `stop_session`
</details>

---

<a id="contributing"></a>

## การมีส่วนร่วมพัฒนา

ยินดีต้อนรับทุกการมีส่วนร่วม — โดยเฉพาะรายงานความเข้ากันได้บนอุปกรณ์จริง กรณีขอบเขตของท่าทาง/ความละเอียด และการปรับปรุงเครื่องมือ MCP โปรดรันการตรวจสอบแบบเดียวกับ [CI](../../.github/workflows/ci.yml) ก่อนเปิด pull request:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

ไฟล์ออกแบบแบรนด์อยู่ที่ [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (ไอคอนแอปกระจกฝ้า) และ [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (เทมเพลตสีเดียวสำหรับแถบเมนู / favicon)

## 🧩 โปรเจกต์อื่น ๆ จาก [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — MCP &amp; CLI โอเพนซอร์สด้านป้องกันฝ่ายบลู Counter-REA ที่ปกป้องซอฟต์แวร์ที่เผยแพร่ของคุณจากเอเจนต์วิศวกรรมย้อนกลับ AI
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — พื้นที่ทำงานเนทีฟบนเดสก์ท็อปและมือถือ รวมบอท AI เข้ากับห้องทำงานร่วมกันแบบหลายเอเจนต์ และ MCP ในเครื่องที่ต้องอนุมัติก่อนใช้
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — แฮร์เนสสำหรับเอเจนต์เขียนโค้ดที่มีเคอร์เนลตัดสินใจขนาดจิ๋ว

<a id="license"></a>

## สัญญาอนุญาต

ChatGPT และ Skydive เป็นเครื่องหมายการค้าของ OpenAI

เผยแพร่ภายใต้สัญญาอนุญาตคู่ โดยเลือกใช้ [สัญญาอนุญาต MIT](../../LICENSE) หรือ [สัญญาอนุญาต Apache เวอร์ชัน 2.0](../../LICENSE) ลิขสิทธิ์เป็นของผู้มีส่วนร่วมในโปรเจกต์ skyphone

## ประวัติดาว (Star history)

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

ชุมชนสนับสนุน: [LINUX DO](https://linux.do)

</div>
