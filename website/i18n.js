(() => {
  'use strict';

  const STORAGE_KEY = 'skyphone-lang';
  const SCRIPT_BASE = (() => {
    try {
      const src = document.currentScript && document.currentScript.src;
      return src ? new URL('.', src).href : '/';
    } catch (_) {
      return '/';
    }
  })();

  const LOCALES = [
    { code: 'en', name: 'English', dir: 'ltr' },
    { code: 'zh', name: '简体中文', dir: 'ltr' },
    { code: 'zh-TW', name: '繁體中文', dir: 'ltr' },
    { code: 'ja', name: '日本語', dir: 'ltr' },
    { code: 'ko', name: '한국어', dir: 'ltr' },
    { code: 'de', name: 'Deutsch', dir: 'ltr' },
    { code: 'es', name: 'Español', dir: 'ltr' },
    { code: 'fr', name: 'Français', dir: 'ltr' },
    { code: 'it', name: 'Italiano', dir: 'ltr' },
    { code: 'pt-BR', name: 'Português (Brasil)', dir: 'ltr' },
    { code: 'ru', name: 'Русский', dir: 'ltr' },
    { code: 'uk', name: 'Українська', dir: 'ltr' },
    { code: 'pl', name: 'Polski', dir: 'ltr' },
    { code: 'tr', name: 'Türkçe', dir: 'ltr' },
    { code: 'vi', name: 'Tiếng Việt', dir: 'ltr' },
    { code: 'th', name: 'ไทย', dir: 'ltr' },
    { code: 'id', name: 'Bahasa Indonesia', dir: 'ltr' },
    { code: 'ro', name: 'Română', dir: 'ltr' },
    { code: 'el', name: 'Ελληνικά', dir: 'ltr' },
    { code: 'ml', name: 'മലയാളം', dir: 'ltr' },
    { code: 'ur-Latn', name: 'Urdu (Latin)', dir: 'ltr' },
    { code: 'ar', name: 'العربية', dir: 'rtl' },
    { code: 'fa', name: 'فارسی', dir: 'rtl' },
  ];

  const BY_LOWER = new Map(LOCALES.map((l) => [l.code.toLowerCase(), l]));
  const DICTS = { en: {
  "meta.title": "skyphone — Skydive, on your Android phone.",
  "meta.description": "A CLI app written in Rust that brings ChatGPT Skydive to any Android phone, emulator, or iPhone — hardware-encoded H.264 straight over zero-transcode WebRTC, resolution-adaptive control, and one-click MCP & Skill setup for AI agents.",
  "meta.ogTitle": "skyphone — Skydive, on your Android phone.",
  "meta.ogDescription": "ChatGPT Skydive → your Android phone. Voice or text in, millisecond touch out. Zero-transcode H.264 WebRTC at ~2% CPU, built in Rust.",
  "meta.ogImageAlt": "skyphone — ChatGPT Skydive voice and text flowing through the zero-transcode Rust WebRTC bridge into an Android phone.",
  "meta.twitterTitle": "skyphone — Skydive, on your Android phone.",
  "meta.twitterDescription": "A CLI app written in Rust bringing ChatGPT Skydive to Android and iPhone over zero-transcode H.264 WebRTC. Voice or text in, millisecond touch out.",
  "meta.jsonldDescription": "A CLI app written in Rust that brings ChatGPT Skydive voice and text control to any Android phone, emulator, or iPhone over zero-transcode H.264 WebRTC.",
  "a11y.skip": "Skip to content",
  "a11y.home": "skyphone home",
  "a11y.primaryNav": "Primary navigation",
  "nav.features": "Features",
  "nav.quickstart": "Quick start",
  "nav.desktopApp": "Desktop App",
  "nav.agents": "Agents",
  "nav.speed": "Speed",
  "nav.download": "Download",
  "a11y.toggleMenu": "Toggle navigation menu",
  "hero.pill": "SKYDIVE → ANDROID · RUST CLI & DESKTOP APP",
  "hero.title": "Skydive, on your <span class=\"text-gradient\">Android phone.<\/span>",
  "hero.lead": "<strong>Voice or text in, millisecond touch out.<\/strong> A Rust CLI and desktop app that brings ChatGPT Skydive to any Android phone, emulator, or iPhone — hardware-encoded H.264 over zero-transcode WebRTC, resolution-adaptive control, and one-click setup for AI agents.",
  "hero.ctaDownload": "Download for macOS · Windows",
  "hero.ctaStar": "Star on GitHub",
  "hero.copyAria": "Copy quick start command",
  "ui.copy": "Copy",
  "hero.note": "Works with <a href=\"#compatibility\">ChatGPT Plus, Pro, and ProMax<\/a> (active paid subscription required). Direct MCP tools work without sign-in.",
  "hero.metricsAria": "Measured performance metrics",
  "hero.mReady": "Session ready",
  "hero.mStep": "Median step",
  "hero.mStream": "Stream",
  "hero.mTouch": "Touch inject",
  "hero.mCpu": "Host CPU",
  "demo.stageAria": "Interactive Skydive to Android live session preview",
  "demo.modeAria": "Input mode preview",
  "demo.voice": "Voice",
  "demo.text": "Text",
  "demo.bridgeTitle": "H.264 Passthrough",
  "demo.reencode": "0x re-encode",
  "demo.tap": "~2ms tap",
  "demo.wechatApp": "WeChat",
  "demo.wechatTitle": "Opening WeChat",
  "demo.wechatChat": "Alice: I'm 5 min away",
  "demo.wechatMeta": "Delivered · just now",
  "demo.badgeRes": "Auto-res · Foldable",
  "demo.tryTask": "Try a task:",
  "demo.scenariosAria": "Demo scenarios",
  "demo.chipWechat": "Message Alice",
  "demo.chipBattery": "Check battery",
  "demo.chipCamera": "Open camera",
  "demo.wechatVoice": "“Open WeChat and tell Alice I'm 5 minutes away”",
  "demo.settingsApp": "Settings",
  "demo.batteryTitle": "Settings → Battery",
  "demo.batteryChat": "Battery 84% · Screen 3h 12m",
  "demo.batteryMeta": "Camera 18% · WeChat 11%",
  "demo.batteryVoice": "“Open Settings and check my battery usage”",
  "demo.cameraApp": "Camera",
  "demo.cameraTitle": "Opening Camera",
  "demo.cameraChat": "Switched to rear lens · 1×",
  "demo.cameraMeta": "Gesture focus · ~2ms tap",
  "demo.cameraVoice": "“Open the camera and switch to the rear lens”",
  "demo.wechatText": "$ skyphone run --text \"Message Alice on WeChat: 5 min away\" --once",
  "demo.batteryText": "$ skyphone run --text \"Open Settings and check battery usage\" --once",
  "demo.cameraText": "$ skyphone open camera && skyphone run --once",
  "features.eyebrow": "BUILT FOR REAL-TIME CONTROL",
  "features.title": "Zero-transcode speed. <br /><span class=\"text-gradient\">Pixel-perfect anywhere.<\/span>",
  "features.lead": "Most bridges decode video on your laptop, re-encode it, and guess screen coordinates. skyphone lets the phone's hardware encoder do the work once — and keeps coordinates exact across every display.",
  "features.f1Title": "H.264 Zero-Transcode WebRTC",
  "features.f1Desc": "<code>scrcpy-server<\/code> v5.1 (SHA-256 verified) encodes once in hardware MediaCodec. skyphone packetizes Annex-B straight into RTP (<code>STAP-A<\/code> / <code>FU-A<\/code>) at ~2% CPU and 17–24 fps — no FFmpeg decode/re-encode loop.",
  "features.f2Title": "Full-Res, Portrait, Landscape & Foldables",
  "features.f2Desc": "An atomic 3-layer <code>GeometrySnapshot<\/code> (Wire → Video → Pixel) maps model coordinates to physical pixels. Rotate, resize, or hot-swap foldable inner and outer displays without losing tap accuracy.",
  "features.f3Title": "Millisecond Touch & Gestures",
  "features.f3Desc": "32-byte multi-pointer scrcpy control writes in ~2 ms. Edge back/home gestures, two-finger pinch zoom, inertial flings, long-press, and UTF-8 clipboard paste (Chinese included) with automatic clipboard restore.",
  "features.f4Title": "Voice + Text Dual-Mode",
  "features.f4Desc": "Speak naturally at 48 kHz Opus with Android 11+ phone-audio mixing, type in the terminal anytime, or enable <code>--uiautomator<\/code> XML grounding so the model can tap exact UI elements by label.",
  "features.f5Title": "Concurrent Multi-Device",
  "features.f5Desc": "Drive several phones or emulators in parallel with <code>--device A --device B<\/code>. Random per-device <code>scid<\/code> sockets, dynamic ADB port forwarding, and isolated session registries prevent cross-talk.",
  "features.f6Title": "Wireless ADB & Emulator Presets",
  "features.f6Desc": "Pair Android 11+ wireless debugging in one command, auto-reconnect dropped streams while keeping WebRTC alive, and connect MuMu, LDPlayer, Nox, or BlueStacks with built-in port presets.",
  "features.pipeEyebrow": "UNDER THE HOOD",
  "features.pipeTitle": "Hardware H.264 in. Millisecond actions out.",
  "features.pipeLink": "Architecture docs",
  "features.pipeAlt": "Diagram of ChatGPT Skydive voice and text flowing via WebRTC into the skyphone Rust H.264 passthrough bridge, then diving into an Android phone with atomic geometry mapping and ~2ms touch.",
  "quick.eyebrow": "QUICK START",
  "quick.title": "Two commands to <span class=\"text-gradient\">take the controls.<\/span>",
  "quick.lead": "Install the single ~12 MiB binary (or grab a prebuilt desktop app from <a href=\"#download\">Download<\/a>), sign in with ChatGPT, and start talking to your phone.",
  "quick.s1Title": "Install",
  "quick.s1Desc": "Requires Rust 1.85+, <code>adb<\/code>, and <code>libopus<\/code>. Add <code>--features ios<\/code> for iOS Simulator support.",
  "quick.osAria": "Operating system install instructions",
  "quick.copyMacAria": "Copy macOS install commands",
  "quick.copyLinuxAria": "Copy Ubuntu and Debian install commands",
  "quick.copyWinAria": "Copy Windows install commands",
  "quick.cSysDeps": "# System dependencies",
  "quick.cBuild": "# Build & install the single-file CLI",
  "quick.cWinDeps": "# Install Rust 1.85+, LLVM/Clang, CMake & adb",
  "quick.cWinMsi": "# Desktop app (.msi): see Download below",
  "quick.s2Title": "Sign in with ChatGPT",
  "quick.s2Desc": "Browser OAuth 2.0 PKCE with auto-refreshing credentials stored at <code>~/.skyphone/auth.json<\/code> (<code>0600<\/code>). Reuse Codex CLI or sign in over SSH.",
  "quick.copyLoginAria": "Copy skyphone login command",
  "quick.cCodex": "# Or reuse Codex CLI (~/.codex/auth.json)",
  "quick.cSsh": "# SSH / headless: paste callback URL back",
  "quick.s3Title": "Run",
  "quick.s3Desc": "Talk by default, type anytime, or let <code>up<\/code> handle login, ADB startup, emulator auto-connect, and prefetch in one step.",
  "quick.copyRunAria": "Copy skyphone run command",
  "quick.cVoice": "# Voice + terminal text",
  "quick.cUp": "# One-command setup & launch",
  "quick.cOnce": "# Single bounded task",
  "quick.batteryPrompt": "Check battery usage",
  "quick.wirelessTitle": "No cable? Pair wireless ADB or launch an emulator.",
  "quick.wirelessDesc": "Android 11+ wireless debugging & one-tap emulator presets.",
  "quick.copyWirelessAria": "Copy wireless ADB and emulator commands",
  "quick.cPresets": "# or ldplayer · nox · bluestacks",
  "app.eyebrow": "DESKTOP APP · MACOS & WINDOWS",
  "app.title": "Talk to your phone. <br /><span class=\"text-gradient\">Watch it happen.<\/span>",
  "app.lead": "A native menu-bar / tray app built with Tauri and Rust. Sign in once, plug in any Android phone, emulator, or iOS Simulator, and watch ChatGPT Skydive tap, swipe, and type in a live preview.",
  "app.tabsAria": "Desktop app states",
  "app.tabConnected": "Live control",
  "app.tabSignin": "One-click sign in",
  "app.tabIdle": "Device discovery",
  "app.winConnected": "skyphone — Live device preview",
  "app.badge": "ZERO-TRANSCODE H.264",
  "app.altConnected": "skyphone desktop app connected to a phone with a live screen preview, frame rate and bitrate telemetry, and voice or text input controls",
  "app.altSignin": "skyphone desktop app sign-in screen with Sign in with ChatGPT and Import from Codex CLI options",
  "app.altIdle": "skyphone desktop app scanning for Android phones over USB or wireless ADB and iOS Simulator devices",
  "app.capConnectedTitle": "Real-time screen, voice & text in one window",
  "app.capConnectedDesc": "Watch ChatGPT Skydive tap, swipe, and type with live FPS and bitrate telemetry — speak naturally or type an instruction anytime.",
  "app.winSignin": "skyphone — Sign in with ChatGPT",
  "app.capSigninTitle": "Browser OAuth or Codex CLI import",
  "app.capSigninDesc": "Sign in with your ChatGPT account in one click, or reuse existing Codex CLI credentials — stored locally with auto-refresh.",
  "app.winIdle": "skyphone — Automatic device discovery",
  "app.capIdleTitle": "Plug in, pair wirelessly, or boot an emulator",
  "app.capIdleDesc": "Detects USB, wireless ADB, popular Android emulators, and booted iOS Simulators — your phone screen appears as soon as it connects.",
  "app.ctaTitle": "Ready for macOS & Windows",
  "app.ctaDesc": "Apple Silicon &amp; Intel <code>.dmg<\/code> · Windows x64 <code>.msi<\/code> / <code>.exe<\/code> · Works with ChatGPT Plus, Pro &amp; ProMax",
  "app.ctaDownload": "Download Desktop App v0.1.0",
  "app.ctaAll": "All installers",
  "agents.eyebrow": "AGENT-NATIVE BY DEFAULT",
  "agents.title": "Give Codex, Claude Code &amp; Cursor <br /><span class=\"text-gradient\">a pair of hands.<\/span>",
  "agents.lead": "Register the bundled Skill and stdio MCP server once. Your coding agent self-diagnoses setup issues, drives your phone with 10 MCP tools, or keeps a resident session running in the background.",
  "agents.setupTitle": "Agent onboarding — 4 commands",
  "agents.a1Title": "Install the Agent Skill",
  "agents.a1Desc": "Writes <code>SKILL.md<\/code> to <code>~/.codex<\/code>, <code>~/.claude<\/code> &amp; <code>~/.agents<\/code>",
  "agents.a1Copy": "Copy skyphone skill install",
  "agents.a2Title": "Register the MCP server (10 tools)",
  "agents.a2Desc": "Supports <code>--agent codex|claude|cursor<\/code> with automatic <code>.bak<\/code> backup",
  "agents.a2Copy": "Copy skyphone mcp install",
  "agents.a3Title": "Machine-readable self-healing doctor",
  "agents.a3Desc": "Returns JSON <code>checks[]<\/code> with executable <code>fix<\/code> commands",
  "agents.a3Copy": "Copy skyphone doctor json",
  "agents.a4Title": "Stay resident in the background",
  "agents.a4Desc": "Inspect with <code>skyphone status --json<\/code>, stop with <code>skyphone stop --all<\/code>",
  "agents.a4Copy": "Copy skyphone up daemon",
  "agents.mcpAria": "Bundled MCP tools",
  "agents.liveBadge": "LIVE EXAMPLE",
  "agents.you": "You",
  "agents.userMsg": "Connect to my MuMu emulator and check battery usage in Settings.",
  "agents.skillSub": "· skyphone skill",
  "agents.doctorOut": "1 warning: no emulator connected → fix: <code>skyphone connect mumu<\/code>",
  "agents.cmdPrompt": "Open Settings and check battery usage",
  "agents.connectOut": "Connected 127.0.0.1:16384 · session ready in 1.7s · 6 actions completed",
  "agents.summary": "Opened <strong>Settings → Battery<\/strong>: current charge <strong>84%<\/strong>, screen on for 3h 12m, top battery consumer is Camera (18%). Want me to turn on Battery Saver?",
  "speed.eyebrow": "SPEED TIERS & LATENCY",
  "speed.title": "Tune responsiveness <span class=\"text-gradient\">against quota.<\/span>",
  "speed.lead": "Pick <code>--speed<\/code> on <code>run<\/code>, <code>up<\/code>, or <code>serve<\/code> (or <code>speed<\/code> in MCP <code>start_session<\/code>), and combine it with <code>--reasoning<\/code> to balance per-step deliberation.",
  "speed.defaultBadge": "DEFAULT · 1× QUOTA",
  "speed.s1Title": "Balanced everyday control",
  "speed.s1Desc": "Crisp ~0.93s median per-step action intervals for mobile QA, UI automation, and long-running sessions.",
  "speed.s1Copy": "Copy default speed command",
  "speed.ultraBadge": "LOWEST LATENCY · UP TO 10× QUOTA",
  "speed.s2Title": "Real-time conversational voice",
  "speed.s2Desc": "Minimum model turnaround when speaking live to your phone. OpenAI notes <code>sd-ultrafast<\/code> can consume <strong>up to 10× more quota<\/strong> than the default tier.",
  "speed.s2Copy": "Copy ultrafast speed command",
  "speed.thFlag": "CLI flag",
  "speed.thBehavior": "Behavior",
  "speed.thQuota": "Quota impact",
  "speed.tagDefault": "default",
  "speed.r1Behavior": "Balanced responsiveness for QA, automation, and long sessions",
  "speed.r1Quota": "1× baseline",
  "speed.r2Behavior": "Lowest response latency for interactive voice control",
  "speed.r2Quota": "Up to 10× (per OpenAI)",
  "speed.r3Behavior": "Explicit model override; takes precedence over <code>--speed<\/code>",
  "speed.r3Quota": "Depends on model",
  "speed.reasonTitle": "Reasoning effort: <code>--reasoning low|medium|high|xhigh<\/code> (default <code>low<\/code>)",
  "speed.reasonDesc": "Keep <code>low<\/code> for fast tap-by-tap navigation and voice loops. Bump to <code>medium<\/code> or <code>high<\/code> when an agent needs to plan across complex, unfamiliar screens.",
  "compat.eyebrow": "COMPATIBILITY & REQUIREMENTS",
  "compat.title": "Real phones, emulators, <span class=\"text-gradient\">and iOS Simulator.<\/span>",
  "compat.lead": "Transparent about what works out of the box, what needs a system toggle, and where the platform boundaries are.",
  "compat.androidBadge": "ZERO-TRANSCODE",
  "compat.androidDesc": "USB & Wireless ADB via hardware MediaCodec H.264 (SDP-gated H.265 fallback). Auto-wakes screen and unlocks swipe lockscreens.",
  "compat.oemXiaomi": "<strong>Xiaomi / Redmi / POCO:<\/strong> enable <em>USB debugging (Security settings)<\/em>",
  "compat.oemOppo": "<strong>OPPO / OnePlus / realme:<\/strong> enable USB simulated taps &amp; <em>Disable permission monitoring<\/em>",
  "compat.oemVivo": "<strong>vivo / iQOO:<\/strong> enable <em>USB simulated clicks<\/em>",
  "compat.emuTitle": "Android Emulators",
  "compat.emuBadge": "ONE-CLICK PRESETS",
  "compat.emuDesc": "Auto-discovers and connects local emulator ADB ports — including MuMu's bundled <code>adb<\/code> fallback on macOS.",
  "compat.emuMuMu": "MuMu Player · 16384 / 5555",
  "compat.emuLd": "LDPlayer · 5555 / 5557",
  "compat.emuNox": "Nox · 62001 / 62025",
  "compat.emuBs": "BlueStacks · 5555",
  "compat.iosBadge": "VERIFIED · ~19.7 FPS",
  "compat.iosDesc": "Build with <code>--features ios<\/code> (use <code>--release<\/code>) and run unsigned WebDriverAgent on a booted simulator — no Apple ID required.",
  "compat.iosLi1": "Tested end-to-end on <strong>iPhone 17 Simulator<\/strong>",
  "compat.iosLi2": "WDA MJPEG → OpenH264 Baseline → WebRTC (~49 ms capture+encode)",
  "compat.iosLi3": "3-layer <code>IosCoordMapper<\/code> + WDA W3C Actions tap &amp; scroll",
  "compat.iphoneTitle": "Physical iPhone",
  "compat.iphoneBadge": "EXPERIMENTAL",
  "compat.iphoneDesc": "Supported through the same <code>--ios<\/code> WDA adapter, but not yet hardware-verified and higher latency than Android's zero-transcode channel.",
  "compat.iphoneLi1": "Trusted / paired iPhone with <strong>Developer Mode<\/strong> enabled",
  "compat.iphoneLi2": "Apple-signed <strong>WebDriverAgent<\/strong> build installed",
  "compat.iphoneLi3": "iOS 17+: CoreDevice tunnel (<code>pymobiledevice3<\/code> or <code>go-ios<\/code>) forwarding ports 8100 / 9100",
  "compat.planBadge": "PAID CHATGPT SUBSCRIPTION",
  "compat.planTitle": "Works with ChatGPT Plus, Pro & ProMax",
  "compat.planDesc": "Live Skydive control works with an <strong>active paid ChatGPT subscription<\/strong> — <strong>Plus, Pro, and ProMax<\/strong> are all supported. Sign in with your ChatGPT account (browser OAuth or imported Codex CLI credentials); Free accounts require an upgrade for realtime sessions. Direct MCP tools (<code>screenshot<\/code>, <code>tap<\/code>, <code>swipe<\/code>, <code>launch_app<\/code>) do not use Skydive and work without sign-in.",
  "compat.secureBadge": "ANDROID SYSTEM DESIGN",
  "compat.secureTitle": "<code>FLAG_SECURE<\/code> pages show black frames",
  "compat.secureDesc": "Banking, payment, and password screens (e.g. WeChat Pay) block screen capture at the Android OS level, so the model sees black frames. skyphone keeps the WebRTC session open and logs a non-blocking hint — complete the secure step manually on the phone and control resumes automatically.",
  "download.eyebrow": "DOWNLOAD",
  "download.title": "Ready on <span class=\"text-gradient\">macOS, Windows &amp; CLI.<\/span>",
  "download.lead": "Get the latest desktop installers and single-file Rust binaries from GitHub Releases, or build from source in one command.",
  "download.releaseFallback": "GitHub Releases",
  "download.releaseLatest": "Latest release · {tag}",
  "download.viewReleases": "View releases on GitHub",
  "download.macArm": "Apple Silicon",
  "download.macArmDetail": "M1 / M2 / M3 / M4 · <code>.dmg<\/code>",
  "download.macIntel": "Intel",
  "download.macIntelDetail": "x86_64 Mac · <code>.dmg<\/code>",
  "download.winTitle": "Windows 10 / 11",
  "download.winDetail": "64-bit installer · <code>.msi<\/code>",
  "download.cliOs": "CLI Binary",
  "download.cliTitle": "All platforms",
  "download.cliDetail": "~12 MiB · macOS · Linux · Windows",
  "download.sourceTitle": "Prefer <code>cargo install<\/code>?",
  "download.sourceDesc": "Build the latest CLI directly from source with Rust 1.85+.",
  "download.sourceCopy": "Copy build from source command",
  "faq.eyebrow": "FAQ",
  "faq.title": "Questions, <span class=\"text-gradient\">answered.<\/span>",
  "faq.q1": "Can I use skyphone with ChatGPT Plus or an API key?",
  "faq.a1": "Yes — <strong>ChatGPT Plus, Pro, and ProMax<\/strong> all work with an active paid ChatGPT subscription. Realtime control calls ChatGPT's <code>/realtime/sd<\/code> endpoint using your ChatGPT sign-in (browser OAuth or imported Codex CLI credentials), not a platform API key. Free accounts need an active paid subscription for Skydive sessions, while direct MCP device tools (<code>screenshot<\/code>, <code>tap<\/code>, <code>swipe<\/code>, <code>tap_text<\/code>, <code>launch_app<\/code>, <code>nav<\/code>) do not use Skydive and work without a plan.",
  "faq.q2": "Why does video work but taps do nothing on Xiaomi, OPPO, or vivo?",
  "faq.a2": "Chinese OEM ROMs gate simulated input behind a separate developer toggle. On <strong>Xiaomi / Redmi / POCO<\/strong>, enable <em>USB debugging (Security settings)<\/em>. On <strong>OPPO / OnePlus / realme<\/strong>, enable USB simulated taps and <em>Disable permission monitoring<\/em>. On <strong>vivo / iQOO<\/strong>, enable <em>USB simulated clicks<\/em>. skyphone detects <code>INJECT_EVENTS<\/code> errors and prints brand-specific instructions without killing your session.",
  "faq.q3": "Why does the screen go black on payment or password pages?",
  "faq.a3": "Those apps mark their windows with Android's <code>FLAG_SECURE<\/code>, which forbids screen capture at the OS level — <code>scrcpy<\/code> receives black frames. Complete the secure step manually on the phone; skyphone keeps the WebRTC session open and resumes as soon as normal frames return. Pass <code>--secure-hint false<\/code> to silence the console hint.",
  "faq.q4": "How do I sign in inside Codex CLI or on a headless SSH server?",
  "faq.a4": "Inside Codex (or any machine with <code>~/.codex/auth.json<\/code>), run <code>skyphone login --import-codex<\/code> — or <code>skyphone up<\/code>, which imports Codex credentials automatically on non-interactive stdin. On SSH/headless hosts, run <code>skyphone login --manual<\/code>, open the printed URL in any browser, and paste the redirected <code>http://localhost:1455/auth/callback?code=...&amp;state=...<\/code> URL back into the terminal.",
  "faq.q5": "Does skyphone ask for confirmation before sending messages or purchases?",
  "faq.a5": "No. skyphone is deliberately non-blocking: there are no confirmation prompts, app allowlists, or rate limits — any screen ADB can mirror can be operated by the model. Use bounded prompts, test on secondary devices or emulators first, and stop sessions anytime with <code>Ctrl+C<\/code>, <code>skyphone stop --all<\/code>, HTTP <code>POST /stop<\/code>, or MCP <code>stop_session<\/code>.",
  "footer.trademark": "ChatGPT and Skydive are trademarks of OpenAI.",
  "footer.backTop": "Back to top",
  "footer.tagline": "Voice or text in, millisecond touch out.<br />An open-source Rust bridge for real-time mobile control.",
  "footer.navAria": "Footer navigation",
  "footer.colProject": "Project",
  "footer.releases": "Releases",
  "footer.colExplore": "Explore",
  "footer.agents": "AI Agents & MCP",
  "footer.compat": "Compatibility",
  "footer.colResources": "Resources",
  "footer.skill": "Agent Skill",
  "footer.issues": "Issues",
  "footer.sitemap": "Sitemap",
  "footer.copyright": "Dual-licensed under <strong>MIT OR Apache-2.0<\/strong> · Copyright skyphone contributors",
  "footer.built": "<a href=\"https://skyphone.dev\">skyphone.dev<\/a> · Built in Rust · Zero-transcode WebRTC",
  "ui.copied": "Copied",
  "ui.toastCopied": "Copied to clipboard",
  "ui.toastFailed": "Copy failed — select the command manually",
  "notfound.title": "404 — Page not found | skyphone",
  "notfound.description": "This page drifted out of skyphone's orbit. Head back to the homepage or explore the project on GitHub.",
  "notfound.logoAlt": "skyphone logo",
  "notfound.heading": "Lost in the night sky.",
  "notfound.body": "The page you're looking for isn't here. Head back home to see how skyphone brings ChatGPT Skydive to your Android phone.",
  "notfound.home": "Back to homepage",
  "notfound.github": "View on GitHub",
  "a11y.selectLang": "Select language",
  "a11y.langList": "Language"
} };
  const pendingLoads = new Map();
  let currentLocale = 'en';

  const ALIASES = {
    'zh-cn': 'zh',
    'zh-sg': 'zh',
    'zh-my': 'zh',
    'zh-hans': 'zh',
    'zh-hans-cn': 'zh',
    'zh-tw': 'zh-TW',
    'zh-hk': 'zh-TW',
    'zh-mo': 'zh-TW',
    'zh-hant': 'zh-TW',
    'zh-hant-tw': 'zh-TW',
    'zh-hant-hk': 'zh-TW',
    'pt': 'pt-BR',
    'pt-br': 'pt-BR',
    'pt-pt': 'pt-BR',
    'ur': 'ur-Latn',
    'ur-latn': 'ur-Latn',
    'ur-pk': 'ur-Latn',
    'ur-in': 'ur-Latn',
  };

  function resolveLocale(tag) {
    if (!tag || typeof tag !== 'string') return null;
    const norm = tag.trim().toLowerCase().replace(/_/g, '-');
    if (!norm) return null;
    if (BY_LOWER.has(norm)) return BY_LOWER.get(norm).code;
    if (ALIASES[norm]) return ALIASES[norm];
    if (norm.startsWith('zh-hant')) return 'zh-TW';
    if (norm.startsWith('zh-hans')) return 'zh';
    const base = norm.split('-')[0];
    if (ALIASES[base]) return ALIASES[base];
    if (BY_LOWER.has(base)) return BY_LOWER.get(base).code;
    return null;
  }

  function detectInitialLocale() {
    try {
      const params = new URLSearchParams(window.location.search);
      const fromUrl = resolveLocale(params.get('lang'));
      if (fromUrl) return fromUrl;
    } catch (_) {}

    try {
      const saved = resolveLocale(window.localStorage.getItem(STORAGE_KEY));
      if (saved) return saved;
    } catch (_) {}

    const navLangs = Array.isArray(navigator.languages) && navigator.languages.length
      ? navigator.languages
      : [navigator.language];
    for (const tag of navLangs) {
      const matched = resolveLocale(tag);
      if (matched) return matched;
    }
    return 'en';
  }

  function getMeta(code) {
    return BY_LOWER.get(code.toLowerCase()) || LOCALES[0];
  }

  function t(key, vars) {
    const dict = DICTS[currentLocale] || DICTS.en;
    let value = dict[key];
    if (value === undefined) value = DICTS.en[key];
    if (value === undefined) return key;
    if (vars && typeof value === 'string') {
      return value.replace(/\{(\w+)\}/g, (m, name) => (vars[name] !== undefined ? String(vars[name]) : m));
    }
    return value;
  }

  function loadLocale(code) {
    if (DICTS[code]) return Promise.resolve(DICTS[code]);
    if (pendingLoads.has(code)) return pendingLoads.get(code);

    const promise = new Promise((resolve) => {
      const script = document.createElement('script');
      script.src = `${SCRIPT_BASE}i18n/${code}.js`;
      script.async = true;
      script.onload = () => {
        pendingLoads.delete(code);
        resolve(DICTS[code] || DICTS.en);
      };
      script.onerror = () => {
        pendingLoads.delete(code);
        resolve(DICTS.en);
      };
      document.head.appendChild(script);
    });
    pendingLoads.set(code, promise);
    return promise;
  }

  function setMetaContent(selector, value) {
    const el = document.querySelector(selector);
    if (el && value !== undefined) el.setAttribute('content', value);
  }

  function applyTranslations() {
    const meta = getMeta(currentLocale);
    const root = document.documentElement;
    root.lang = meta.code;
    root.dir = meta.dir;

    const isNotFound = Boolean(document.querySelector('[data-i18n="notfound.title"]'));
    const titleEl = document.querySelector('title');
    if (titleEl) {
      titleEl.textContent = isNotFound ? t('notfound.title') : t('meta.title');
    } else {
      document.title = isNotFound ? t('notfound.title') : t('meta.title');
    }

    if (!isNotFound) {
      setMetaContent('meta[name="description"]', t('meta.description'));
      setMetaContent('meta[property="og:title"]', t('meta.ogTitle'));
      setMetaContent('meta[property="og:description"]', t('meta.ogDescription'));
      setMetaContent('meta[property="og:image:alt"]', t('meta.ogImageAlt'));
      setMetaContent('meta[name="twitter:title"]', t('meta.twitterTitle'));
      setMetaContent('meta[name="twitter:description"]', t('meta.twitterDescription'));
      const jsonld = document.querySelector('script[type="application/ld+json"]');
      if (jsonld) {
        try {
          const data = JSON.parse(jsonld.textContent);
          data.description = t('meta.jsonldDescription');
          jsonld.textContent = JSON.stringify(data);
        } catch (_) {}
      }
    }

    document.querySelectorAll('[data-i18n]').forEach((el) => {
      const key = el.getAttribute('data-i18n');
      if (el.tagName === 'TITLE') return;
      el.textContent = t(key);
    });

    document.querySelectorAll('[data-i18n-html]').forEach((el) => {
      el.innerHTML = t(el.getAttribute('data-i18n-html'));
    });

    ['aria-label', 'alt', 'content', 'title'].forEach((attr) => {
      document.querySelectorAll(`[data-i18n-${attr}]`).forEach((el) => {
        el.setAttribute(attr, t(el.getAttribute(`data-i18n-${attr}`)));
      });
    });

    const currentLabel = document.getElementById('lang-current');
    if (currentLabel) currentLabel.textContent = meta.name;

    const menu = document.getElementById('lang-menu');
    if (menu) {
      menu.querySelectorAll('[data-lang-code]').forEach((btn) => {
        const selected = btn.getAttribute('data-lang-code') === meta.code;
        btn.classList.toggle('is-active', selected);
        btn.setAttribute('aria-selected', String(selected));
      });
    }

    window.dispatchEvent(new CustomEvent('skyphone:localechange', {
      detail: { locale: meta.code, dir: meta.dir },
    }));
  }

  async function setLocale(code, options = {}) {
    const resolved = resolveLocale(code) || 'en';
    const { persist = false, updateUrl = false } = options;

    if (persist) {
      try {
        window.localStorage.setItem(STORAGE_KEY, resolved);
      } catch (_) {}
    }
    if (updateUrl && window.history && typeof window.history.replaceState === 'function') {
      try {
        const url = new URL(window.location.href);
        url.searchParams.set('lang', resolved);
        window.history.replaceState({}, '', url.toString());
      } catch (_) {}
    }

    // Update chrome immediately; swap full dictionary once loaded.
    const meta = getMeta(resolved);
    document.documentElement.lang = meta.code;
    document.documentElement.dir = meta.dir;
    const currentLabel = document.getElementById('lang-current');
    if (currentLabel) currentLabel.textContent = meta.name;

    await loadLocale(resolved);
    currentLocale = DICTS[resolved] ? resolved : 'en';
    applyTranslations();
    return currentLocale;
  }

  function setupLanguagePicker() {
    const toggle = document.getElementById('lang-toggle');
    const menu = document.getElementById('lang-menu');
    if (!toggle || !menu) return;

    menu.innerHTML = '';
    const options = LOCALES.map((loc) => {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'lang-option';
      btn.setAttribute('role', 'option');
      btn.setAttribute('aria-selected', String(loc.code === currentLocale));
      btn.setAttribute('data-lang-code', loc.code);
      btn.lang = loc.code;
      btn.dir = loc.dir;
      if (loc.code === currentLocale) btn.classList.add('is-active');

      const name = document.createElement('span');
      name.className = 'lang-option-name';
      name.textContent = loc.name;
      const code = document.createElement('span');
      code.className = 'lang-option-code';
      code.textContent = loc.code;
      btn.append(name, code);

      btn.addEventListener('click', async () => {
        closeMenu(false);
        await setLocale(loc.code, { persist: true, updateUrl: true });
      });
      menu.appendChild(btn);
      return btn;
    });

    function openMenu() {
      const activeIndex = Math.max(0, LOCALES.findIndex((l) => l.code === currentLocale));
      menu.hidden = false;
      toggle.setAttribute('aria-expanded', 'true');
      document.querySelector('.lang-picker')?.classList.add('is-open');
      options.forEach((opt, i) => { opt.tabIndex = i === activeIndex ? 0 : -1; });
      options[activeIndex]?.focus();
    }

    function closeMenu(returnFocus = true) {
      if (menu.hidden) return;
      menu.hidden = true;
      toggle.setAttribute('aria-expanded', 'false');
      document.querySelector('.lang-picker')?.classList.remove('is-open');
      if (returnFocus) toggle.focus();
    }

    toggle.addEventListener('click', () => {
      if (menu.hidden) openMenu();
      else closeMenu(false);
    });

    toggle.addEventListener('keydown', (event) => {
      if (event.key === 'ArrowDown' || event.key === 'Enter' || event.key === ' ') {
        if (menu.hidden) {
          event.preventDefault();
          openMenu();
        }
      }
    });

    menu.addEventListener('keydown', (event) => {
      const idx = options.indexOf(document.activeElement);
      let next = null;
      if (event.key === 'ArrowDown') next = (idx + 1) % options.length;
      else if (event.key === 'ArrowUp') next = (idx - 1 + options.length) % options.length;
      else if (event.key === 'Home') next = 0;
      else if (event.key === 'End') next = options.length - 1;
      else if (event.key === 'Escape') {
        event.preventDefault();
        closeMenu(true);
        return;
      } else if (event.key === 'Tab') {
        closeMenu(false);
        return;
      }
      if (next !== null && next >= 0) {
        event.preventDefault();
        options.forEach((opt, i) => { opt.tabIndex = i === next ? 0 : -1; });
        options[next].focus();
      }
    });

    document.addEventListener('click', (event) => {
      if (!menu.hidden && !event.target.closest('.lang-picker')) closeMenu(false);
    });

    document.addEventListener('keydown', (event) => {
      if (event.key === 'Escape' && !menu.hidden) closeMenu(true);
    });
  }

  window.skyphoneRegisterLocale = (code, dict) => {
    const resolved = resolveLocale(code);
    if (resolved && dict && typeof dict === 'object') {
      DICTS[resolved] = Object.assign({}, DICTS.en, dict);
    }
  };

  window.skyphoneI18n = {
    locales: LOCALES,
    t,
    setLocale,
    resolveLocale,
    get locale() {
      return currentLocale;
    },
    get dir() {
      return getMeta(currentLocale).dir;
    },
    ready: null,
  };

  const initial = detectInitialLocale();
  // Reflect detected direction before paint to avoid RTL layout flash.
  const initialMeta = getMeta(initial);
  document.documentElement.lang = initialMeta.code;
  document.documentElement.dir = initialMeta.dir;
  if (initial !== 'en') loadLocale(initial);

  if (document.readyState === 'loading') {
    window.skyphoneI18n.ready = new Promise((resolve) => {
      document.addEventListener('DOMContentLoaded', async () => {
        setupLanguagePicker();
        await setLocale(initial);
        resolve(currentLocale);
      }, { once: true });
    });
  } else {
    setupLanguagePicker();
    window.skyphoneI18n.ready = setLocale(initial);
  }
})();
