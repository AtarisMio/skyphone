const $ = (id) => document.getElementById(id);

if (/Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent)) {
  document.body.classList.add("is-macos");
}

const els = {
  capsule: $("status-capsule"),
  statusLabel: $("status-label"),
  statusMetrics: $("status-metrics"),
  settingsBtn: $("settings-btn"),
  options: $("options-popover"),
  closeOptions: $("close-options-btn"),
  eyebrow: $("eyebrow-text"),
  heroTitle: $("hero-title"),
  heroSubtitle: $("hero-subtitle"),
  authActions: $("auth-actions"),
  loginBtn: $("login-btn"),
  loginLabel: $("login-label"),
  codexBtn: $("codex-btn"),
  oauthWaiting: $("oauth-waiting"),
  cancelOauth: $("cancel-oauth-btn"),
  deviceHint: $("device-hint"),
  deviceHintTitle: $("device-hint-title"),
  deviceHintSub: $("device-hint-sub"),
  errorCard: $("error-card"),
  errorText: $("error-text"),
  retryBtn: $("retry-btn"),
  accountSummary: $("account-summary"),
  accountInitial: $("account-initial"),
  accountEmail: $("account-email"),
  accountPlan: $("account-plan"),
  phoneFrame: $("phone-frame"),
  canvas: $("screen-canvas"),
  screenTitle: $("screen-state-title"),
  screenSub: $("screen-state-sub"),
  screenLoader: $("screen-loader"),
  liveBadge: $("live-badge"),
  liveBadgeText: $("live-badge-text"),
  actionToast: $("action-toast"),
  deviceCaption: $("device-caption"),
  captionName: $("caption-name"),
  captionDetail: $("caption-detail"),
  planBanner: $("plan-banner"),
  planBannerText: $("plan-banner-text"),
  prompt: $("prompt-input"),
  sendBtn: $("send-btn"),
  voiceBtn: $("voice-btn"),
  connectBtn: $("connect-btn"),
  connectLabel: $("connect-label"),
  deviceSelect: $("device-select"),
  speedSegment: $("speed-segment"),
  speedHint: $("speed-hint"),
  reasoningSegment: $("reasoning-segment"),
  micSegment: $("mic-segment"),
  micHint: $("mic-hint"),
  autoconnect: $("autoconnect-toggle"),
  optionsAccount: $("options-account"),
  optionsEmail: $("options-email"),
  optionsPlan: $("options-plan"),
  logoutBtn: $("logout-btn"),
  toast: $("toast"),
};

const ctx = els.canvas.getContext("2d");
const tauri = window.__TAURI__ || null;
const params = new URLSearchParams(window.location.search);
const mockMode = params.get("mock") || (tauri ? null : "signed_out");

let state = null;
let toastTimer = null;
let actionTimer = null;
let currentObjectUrl = null;
let renderedFrames = 0;
let prefs = { speed: "default", reasoning: "low", auto_connect: true, mic: "computer" };

function shortName(raw) {
  if (!raw) return "Phone";
  const idx = raw.indexOf(" (");
  return (idx > 0 ? raw.slice(0, idx) : raw).trim();
}

function showToast(message) {
  if (!message) return;
  els.toast.textContent = message;
  els.toast.classList.remove("hidden");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => els.toast.classList.add("hidden"), 3200);
}

async function invoke(cmd, args = {}) {
  if (mockMode) return mockInvoke(cmd, args);
  return window.__TAURI__.core.invoke(cmd, args);
}

async function drawJpegBuffer(buffer) {
  try {
    const blob = new Blob([buffer], { type: "image/jpeg" });
    const bitmap = await createImageBitmap(blob);
    if (els.canvas.width !== bitmap.width || els.canvas.height !== bitmap.height) {
      els.canvas.width = bitmap.width;
      els.canvas.height = bitmap.height;
      const w = bitmap.width + 14;
      const h = bitmap.height + 14;
      els.phoneFrame.style.aspectRatio = `${w} / ${h}`;
    }
    ctx.drawImage(bitmap, 0, 0);
    bitmap.close();
    renderedFrames += 1;
    document.body.classList.add("has-frames");
  } catch (err) {
    console.warn("frame decode failed", err);
  }
}

function clearFrames() {
  renderedFrames = 0;
  document.body.classList.remove("has-frames");
  ctx.clearRect(0, 0, els.canvas.width, els.canvas.height);
  els.phoneFrame.style.aspectRatio = "480 / 1020";
  if (currentObjectUrl) {
    URL.revokeObjectURL(currentObjectUrl);
    currentObjectUrl = null;
  }
}

function formatPlan(plan) {
  if (!plan || plan === "unknown") return "Unknown";
  const lower = plan.toLowerCase();
  if (lower === "promax" || lower === "pro_max" || lower === "pro-max") return "ProMax";
  return plan.charAt(0).toUpperCase() + plan.slice(1);
}

function render(next) {
  const prevPhase = state?.phase;
  const prevAction = state?.last_action;
  state = next;
  prefs = next.preferences || prefs;

  const phase = next.phase;
  const signedIn = next.auth?.signed_in;
  const active = next.active_device;
  const isLive = phase === "streaming" || phase === "controlling";
  const isConnecting = phase === "connecting";
  const isSession = isLive || isConnecting;

  if (!isSession && document.body.classList.contains("has-frames")) {
    clearFrames();
  }
  document.body.classList.toggle("is-live", isLive);

  // Top-right status capsule
  els.capsule.className = "status-capsule";
  let label = "未连接";
  let metrics = "";
  if (phase === "connecting") {
    els.capsule.classList.add("is-connecting");
    label = `连接中 · ${shortName(active?.name)}`;
  } else if (phase === "streaming" || phase === "controlling") {
    els.capsule.classList.add(phase === "controlling" ? "is-controlling" : "is-connected");
    label = `${phase === "controlling" ? "控制中" : "已连接"} · ${shortName(active?.name)}`;
    const t = next.telemetry || {};
    const fps = Math.max(0, Math.round(t.fps || 0));
    let rate = "";
    if (t.rtt_ms && t.rtt_ms > 0) {
      rate = `${Math.round(t.rtt_ms)} ms`;
    } else if (t.bitrate_kbps > 0) {
      rate = `${(t.bitrate_kbps / 1000).toFixed(1)} Mbps`;
    }
    metrics = rate ? `${fps} fps · ${rate}` : `${fps} fps`;
  } else if (phase === "error") {
    els.capsule.classList.add("is-error");
    label = "连接异常";
  } else if (phase === "device_found" && signedIn) {
    els.capsule.classList.add("is-idle");
    label = next.devices.length === 1 ? `待连接 · ${shortName(next.devices[0].name)}` : `发现 ${next.devices.length} 台设备`;
  } else {
    els.capsule.classList.add("is-idle");
    label = "未连接";
  }
  els.statusLabel.textContent = label;
  els.statusMetrics.textContent = metrics;
  els.statusMetrics.classList.toggle("hidden", !metrics);

  // Hero copy & onboarding states
  els.authActions.classList.toggle("hidden", signedIn || phase === "error");
  els.oauthWaiting.classList.toggle("hidden", !next.auth?.oauth_waiting);
  els.loginBtn.classList.toggle("hidden", !!next.auth?.oauth_waiting);
  els.codexBtn.classList.toggle(
    "hidden",
    !next.auth?.codex_available || !!next.auth?.oauth_waiting
  );
  els.deviceHint.classList.toggle("hidden", !signedIn || phase === "error");
  els.errorCard.classList.toggle("hidden", phase !== "error");
  els.accountSummary.classList.toggle("hidden", !signedIn);

  if (phase === "signed_out") {
    els.eyebrow.textContent = "VOICE & TEXT PHONE CONTROL";
    els.heroTitle.innerHTML = 'Talk to your phone.<br /><span class="grad-text">Watch it happen.</span>';
    els.heroSubtitle.textContent =
      "Sign in once, plug in any Android or iOS device, and let ChatGPT Skydive tap, swipe, and type in real time.";
    els.screenTitle.textContent = "Sign in to begin";
    els.screenSub.textContent = "Connects automatically once signed in";
    els.screenLoader.classList.add("hidden");
  } else if (phase === "idle") {
    els.eyebrow.textContent = "SIGNED IN · READY TO CONNECT";
    els.heroTitle.innerHTML = 'Plug in your phone.<br /><span class="grad-text">Just connect.</span>';
    els.heroSubtitle.textContent =
      "Enable USB debugging on Android or boot an iOS Simulator. skyphone detects your device and connects automatically.";
    els.deviceHintTitle.textContent = "Scanning for devices…";
    els.deviceHintSub.textContent = "USB · Wireless ADB · iOS Simulator · physical iPhone";
    els.screenTitle.textContent = "Waiting for device";
    els.screenSub.textContent = "Your phone screen appears here";
    els.screenLoader.classList.add("hidden");
  } else if (phase === "device_found") {
    const count = next.devices.length;
    const first = next.devices[0];
    els.eyebrow.textContent = count === 1 ? "DEVICE DETECTED" : `${count} DEVICES DETECTED`;
    els.heroTitle.innerHTML = `${escapeHtml(shortName(first?.name))} is ready.<br /><span class="grad-text">Let's dive in.</span>`;
    els.heroSubtitle.textContent =
      count === 1
        ? `${first?.detail || "Connected"} — press Connect below to start live control.`
        : "Choose a phone in Options, then press Connect below to start live control.";
    els.deviceHintTitle.textContent =
      count === 1 ? `${first?.name} detected` : `${count} devices online`;
    els.deviceHintSub.textContent = "Auto-connect runs whenever a single device is plugged in.";
    els.screenTitle.textContent = shortName(first?.name);
    els.screenSub.textContent = "Ready to stream";
    els.screenLoader.classList.add("hidden");
  } else if (phase === "connecting") {
    els.screenTitle.textContent = `Connecting to ${shortName(active?.name)}…`;
    els.screenSub.textContent = "Starting video bridge & Skydive session";
    els.screenLoader.classList.remove("hidden");
  } else if (phase === "error") {
    els.eyebrow.textContent = "CONNECTION PAUSED";
    els.heroTitle.innerHTML = 'Almost there.<br /><span class="grad-text">Let’s reconnect.</span>';
    els.heroSubtitle.textContent = "Check the note below, then retry or reconnect your device.";
    els.errorText.textContent = next.error || "Connection interrupted.";
    els.screenTitle.textContent = "Connection paused";
    els.screenSub.textContent = "Ready when you retry";
    els.screenLoader.classList.add("hidden");
  }

  // Account summary + paid-plan badge (amber banner only for Free/unsubscribed)
  if (signedIn) {
    const email = next.auth.email || next.auth.account_id || "ChatGPT account";
    els.accountEmail.textContent = email;
    els.accountInitial.textContent = (email[0] || "S").toUpperCase();
    const planText = formatPlan(next.auth.plan);
    els.accountPlan.textContent = planText;
    els.accountPlan.classList.toggle("unpaid", !next.auth.is_paid);
    els.optionsAccount.classList.remove("hidden");
    els.optionsEmail.textContent = email;
    els.optionsPlan.textContent = planText;
    els.optionsPlan.classList.toggle("unpaid", !next.auth.is_paid);

    if (!next.auth.is_paid) {
      els.planBanner.classList.remove("hidden");
      els.planBannerText.textContent = `You’re signed in with ChatGPT ${planText}. Live Skydive control requires an active paid ChatGPT subscription (Plus, Pro, or ProMax) — you can still preview and connect to check your setup.`;
    } else {
      els.planBanner.classList.add("hidden");
    }
  } else {
    els.optionsAccount.classList.add("hidden");
    els.planBanner.classList.add("hidden");
  }

  // Live overlays
  els.liveBadge.classList.toggle("hidden", !isLive);
  els.liveBadgeText.textContent = phase === "controlling" ? "ACTING" : "LIVE";
  els.deviceCaption.classList.toggle("hidden", !isSession);
  if (isSession && active) {
    els.captionName.textContent = active.name;
    const t = next.telemetry || {};
    const w = t.width || active.width;
    const h = t.height || active.height;
    els.captionDetail.textContent = w && h ? `${w} × ${h}` : active.detail;
  }

  if (next.last_action && next.last_action !== prevAction && isLive) {
    els.actionToast.textContent = next.last_action;
    els.actionToast.classList.remove("hidden");
    clearTimeout(actionTimer);
    actionTimer = setTimeout(() => els.actionToast.classList.add("hidden"), 2200);
  }

  // Bottom dock
  els.prompt.disabled = !isLive;
  els.prompt.placeholder = isLive
    ? "Tell your phone what to do…"
    : "Connect your phone to start…";
  els.sendBtn.disabled = !isLive || !els.prompt.value.trim();
  const targetDevice =
    active ||
    (next.devices || []).find((d) => d.id === next.selected_device) ||
    (next.devices || [])[0];
  const targetIsIos = targetDevice?.platform === "ios";
  const effectiveMic = targetIsIos ? "computer" : next.mic_source || prefs.mic || "computer";
  const micLabel = effectiveMic === "phone" ? "手机麦克风" : "电脑麦克风";
  const voiceTooltip = `${micLabel} · ${next.voice_enabled ? "关闭" : "开启"}语音控制`;
  els.voiceBtn.disabled = !isLive;
  els.voiceBtn.classList.toggle("is-active", !!next.voice_enabled);
  els.voiceBtn.setAttribute("aria-pressed", String(!!next.voice_enabled));
  els.voiceBtn.title = voiceTooltip;
  els.voiceBtn.setAttribute("aria-label", voiceTooltip);

  if (isSession) {
    els.connectBtn.disabled = false;
    els.connectBtn.classList.add("is-disconnect");
    els.connectLabel.textContent = "Disconnect";
  } else {
    els.connectBtn.classList.remove("is-disconnect");
    els.connectLabel.textContent = "Connect";
    els.connectBtn.disabled = !signedIn || next.devices.length === 0;
  }

  // Options popover values
  const currentDeviceOptions = Array.from(els.deviceSelect.options)
    .map((o) => `${o.value}:${o.textContent}`)
    .join("|");
  const nextDeviceOptions = (next.devices || [])
    .map((d) => `${d.id}:${d.name} (${d.platform === "ios" ? "iOS" : "Android"})`)
    .join("|");
  if (currentDeviceOptions !== nextDeviceOptions) {
    els.deviceSelect.innerHTML = "";
    if (!next.devices.length) {
      const opt = document.createElement("option");
      opt.value = "";
      opt.textContent = "No devices detected";
      els.deviceSelect.appendChild(opt);
    } else {
      for (const d of next.devices) {
        const opt = document.createElement("option");
        opt.value = d.id;
        opt.textContent = `${d.name} (${d.platform === "ios" ? "iOS" : "Android"})`;
        els.deviceSelect.appendChild(opt);
      }
    }
  }
  if (next.selected_device) {
    els.deviceSelect.value = next.selected_device;
  }
  els.deviceSelect.disabled = isSession || !next.devices.length;

  setSegment(els.speedSegment, prefs.speed);
  setSegment(els.reasoningSegment, prefs.reasoning);
  setSegment(els.micSegment, effectiveMic);
  for (const btn of els.micSegment.querySelectorAll("button")) {
    const isPhoneBtn = btn.dataset.value === "phone";
    btn.disabled = isPhoneBtn && targetIsIos;
    btn.title = isPhoneBtn && targetIsIos
      ? "iOS 暂不支持采集手机麦克风，请使用电脑麦克风"
      : "";
  }
  els.micHint.textContent = targetIsIos
    ? "iOS 暂不支持采集手机麦克风，请使用电脑麦克风。"
    : effectiveMic === "phone"
      ? "对着手机说话（需 Android 11+）；与手机播放声音采集互斥。"
      : "使用电脑默认麦克风。";
  els.autoconnect.checked = prefs.auto_connect !== false;
  els.speedHint.textContent =
    prefs.speed === "ultrafast"
      ? "Lowest latency (sd-ultrafast); up to 10× quota usage."
      : "Balanced latency and quota (sd-fast).";

  if (prevPhase && prevPhase !== "error" && phase === "error" && next.error) {
    showToast(next.error);
  }
}

function escapeHtml(s) {
  return String(s || "").replace(/[&<>"']/g, (c) => ({
    "&": "&amp;",
    "<": "&lt;",
    ">": "&gt;",
    '"': "&quot;",
    "'": "&#39;",
  })[c]);
}

function setSegment(container, value) {
  for (const btn of container.querySelectorAll("button")) {
    btn.classList.toggle("active", btn.dataset.value === value);
  }
}

function toggleOptions(force) {
  const open = typeof force === "boolean" ? force : els.options.classList.contains("hidden");
  els.options.classList.toggle("hidden", !open);
  els.settingsBtn.setAttribute("aria-expanded", String(open));
}

async function sendInstruction() {
  const text = els.prompt.value.trim();
  if (!text) return;
  try {
    await invoke("send_instruction", { text });
    els.prompt.value = "";
    els.sendBtn.disabled = true;
    showToast("Sent to your phone");
  } catch (err) {
    showToast(String(err));
  }
}

// Event wiring
els.loginBtn.addEventListener("click", async () => {
  try {
    await invoke("start_oauth");
  } catch (err) {
    showToast(String(err));
  }
});

els.cancelOauth.addEventListener("click", () => invoke("cancel_oauth"));

els.codexBtn.addEventListener("click", async () => {
  try {
    await invoke("import_codex");
    showToast("Imported Codex CLI credentials");
  } catch (err) {
    showToast(String(err));
  }
});

els.retryBtn.addEventListener("click", () => invoke("connect_device", { deviceId: null }));

els.connectBtn.addEventListener("click", async () => {
  try {
    if (state?.phase === "streaming" || state?.phase === "controlling" || state?.phase === "connecting") {
      await invoke("disconnect_device");
    } else {
      await invoke("connect_device", { deviceId: state?.selected_device || null });
    }
  } catch (err) {
    showToast(String(err));
  }
});

els.sendBtn.addEventListener("click", sendInstruction);
els.prompt.addEventListener("input", () => {
  els.sendBtn.disabled = els.prompt.disabled || !els.prompt.value.trim();
});
els.prompt.addEventListener("keydown", (e) => {
  if (e.key === "Enter" && !e.isComposing) {
    e.preventDefault();
    sendInstruction();
  }
});

els.voiceBtn.addEventListener("click", async () => {
  try {
    await invoke("set_voice", { enabled: !state?.voice_enabled });
  } catch (err) {
    showToast(String(err));
  }
});

els.settingsBtn.addEventListener("click", (e) => {
  e.stopPropagation();
  toggleOptions();
});
els.closeOptions.addEventListener("click", () => toggleOptions(false));
document.addEventListener("click", (e) => {
  if (!els.options.classList.contains("hidden") && !els.options.contains(e.target) && e.target !== els.settingsBtn) {
    toggleOptions(false);
  }
});

els.deviceSelect.addEventListener("change", () => {
  invoke("select_device", { deviceId: els.deviceSelect.value || null });
});

els.speedSegment.addEventListener("click", (e) => {
  const value = e.target?.dataset?.value;
  if (!value) return;
  prefs = { ...prefs, speed: value };
  invoke("update_preferences", { prefs });
  render({ ...state, preferences: prefs });
});

els.reasoningSegment.addEventListener("click", (e) => {
  const value = e.target?.dataset?.value;
  if (!value) return;
  prefs = { ...prefs, reasoning: value };
  invoke("update_preferences", { prefs });
  render({ ...state, preferences: prefs });
});

els.micSegment.addEventListener("click", async (e) => {
  const value = e.target?.dataset?.value;
  if (!value || value === (prefs.mic || "computer")) return;
  const nextPrefs = { ...prefs, mic: value };
  try {
    await invoke("update_preferences", { prefs: nextPrefs });
    prefs = nextPrefs;
    if (state) render({ ...state, preferences: prefs, mic_source: value });
  } catch (err) {
    showToast(String(err));
    if (state) render(state);
  }
});

els.autoconnect.addEventListener("change", () => {
  prefs = { ...prefs, auto_connect: els.autoconnect.checked };
  invoke("update_preferences", { prefs });
});

els.logoutBtn.addEventListener("click", async () => {
  toggleOptions(false);
  try {
    await invoke("logout");
  } catch (err) {
    showToast(String(err));
  }
});

// Realistic self-contained mock phone screen for headless UI verification (?mock=connected)
function mockPhoneSvg() {
  return `<svg xmlns="http://www.w3.org/2000/svg" width="480" height="1006" viewBox="0 0 480 1006">
  <defs>
    <linearGradient id="wp" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#0b1533"/>
      <stop offset="45%" stop-color="#16264d"/>
      <stop offset="100%" stop-color="#062a30"/>
    </linearGradient>
    <radialGradient id="aur1" cx="70%" cy="24%" r="55%">
      <stop offset="0%" stop-color="#38bdf8" stop-opacity="0.5"/>
      <stop offset="100%" stop-color="#38bdf8" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="aur2" cx="20%" cy="70%" r="60%">
      <stop offset="0%" stop-color="#6366f1" stop-opacity="0.45"/>
      <stop offset="100%" stop-color="#6366f1" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="wx" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#22c55e"/>
      <stop offset="100%" stop-color="#16a34a"/>
    </linearGradient>
  </defs>
  <rect width="480" height="1006" fill="url(#wp)"/>
  <rect width="480" height="1006" fill="url(#aur1)"/>
  <rect width="480" height="1006" fill="url(#aur2)"/>
  <text x="40" y="42" fill="#f8fafc" font-family="-apple-system,sans-serif" font-size="22" font-weight="700">09:41</text>
  <g fill="#f8fafc" opacity="0.9">
    <rect x="364" y="24" width="24" height="12" rx="3"/>
    <rect x="396" y="21" width="34" height="18" rx="5" fill="none" stroke="#f8fafc" stroke-width="2"/>
    <rect x="400" y="25" width="22" height="10" rx="2"/>
  </g>
  <text x="240" y="158" text-anchor="middle" fill="#e2e8f0" font-family="-apple-system,sans-serif" font-size="24" font-weight="500">Monday, December 21</text>
  <text x="240" y="246" text-anchor="middle" fill="#f8fafc" font-family="-apple-system,sans-serif" font-size="92" font-weight="250" letter-spacing="-3">09:41</text>

  <rect x="32" y="294" width="416" height="118" rx="28" fill="#0f172a" fill-opacity="0.55" stroke="#ffffff" stroke-opacity="0.12"/>
  <circle cx="78" cy="342" r="20" fill="#38bdf8" fill-opacity="0.25"/>
  <path d="M70 342 l8 -8 l8 8 l-8 8 z" fill="#7dd3fc"/>
  <text x="112" y="336" fill="#e0f2fe" font-family="-apple-system,sans-serif" font-size="20" font-weight="600">Skydive is ready</text>
  <text x="112" y="366" fill="#94a3b8" font-family="-apple-system,sans-serif" font-size="17">Say or type anything to control PHY110</text>
  <rect x="52" y="382" width="118" height="6" rx="3" fill="#2dd4bf" fill-opacity="0.65"/>

  <g font-family="-apple-system,sans-serif" font-size="16" fill="#f8fafc" text-anchor="middle">
    <rect x="44" y="466" width="80" height="80" rx="20" fill="url(#wx)"/>
    <path d="M68 496 h28 a8 8 0 0 1 0 16 h-16 l-10 8 v-8 h-2 a8 8 0 0 1 0-16z" fill="#fff"/>
    <text x="84" y="574">WeChat</text>

    <rect x="148" y="466" width="80" height="80" rx="20" fill="#2563eb"/>
    <circle cx="188" cy="506" r="18" fill="none" stroke="#fff" stroke-width="4"/>
    <path d="M188 494 v12 l8 6" stroke="#fff" stroke-width="4" stroke-linecap="round" fill="none"/>
    <text x="188" y="574">Clock</text>

    <rect x="252" y="466" width="80" height="80" rx="20" fill="#334155"/>
    <circle cx="292" cy="506" r="16" fill="none" stroke="#cbd5e1" stroke-width="5" stroke-dasharray="8 5"/>
    <text x="292" y="574">Settings</text>

    <rect x="356" y="466" width="80" height="80" rx="20" fill="#0ea5e9"/>
    <circle cx="396" cy="502" r="14" fill="none" stroke="#fff" stroke-width="4"/>
    <path d="M376 528 q20 -22 40 0" stroke="#fff" stroke-width="4" fill="none"/>
    <text x="396" y="574">Camera</text>

    <rect x="44" y="606" width="80" height="80" rx="20" fill="#f59e0b"/>
    <path d="M64 650 q20 -30 40 0" stroke="#fff" stroke-width="5" fill="none" stroke-linecap="round"/>
    <text x="84" y="714">Photos</text>

    <rect x="148" y="606" width="80" height="80" rx="20" fill="#ec4899"/>
    <path d="M176 650 l12 -24 l12 24 z" fill="#fff"/>
    <text x="188" y="714">Music</text>

    <rect x="252" y="606" width="80" height="80" rx="20" fill="#14b8a6"/>
    <path d="M272 642 h40 M272 652 h28" stroke="#fff" stroke-width="4" stroke-linecap="round"/>
    <text x="292" y="714">Notes</text>

    <rect x="356" y="606" width="80" height="80" rx="20" fill="#6366f1"/>
    <circle cx="396" cy="646" r="16" fill="#fff" fill-opacity="0.85"/>
    <text x="396" y="714">Maps</text>
  </g>

  <rect x="40" y="876" width="400" height="94" rx="30" fill="#0f172a" fill-opacity="0.62" stroke="#ffffff" stroke-opacity="0.1"/>
  <circle cx="102" cy="923" r="26" fill="#22c55e"/>
  <circle cx="188" cy="923" r="26" fill="#3b82f6"/>
  <circle cx="274" cy="923" r="26" fill="#0ea5e9"/>
  <circle cx="360" cy="923" r="26" fill="#a855f7"/>
  <rect x="180" y="986" width="120" height="6" rx="3" fill="#f8fafc" fill-opacity="0.85"/>
</svg>`;
}

async function drawMockScreen() {
  const svg = mockPhoneSvg();
  const img = new Image();
  const url = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(svg);
  await new Promise((resolve, reject) => {
    img.onload = resolve;
    img.onerror = reject;
    img.src = url;
  });
  els.canvas.width = 480;
  els.canvas.height = 1006;
  els.phoneFrame.style.aspectRatio = "494 / 1020";
  ctx.drawImage(img, 0, 0);
  document.body.classList.add("has-frames");
}

let mockState = null;
async function mockInvoke(cmd, args) {
  if (cmd === "get_state") return mockState;
  if (cmd === "send_instruction") {
    mockState = { ...mockState, phase: "controlling", last_action: "text · succeeded" };
    render(mockState);
    setTimeout(() => {
      mockState = { ...mockState, phase: "streaming", last_action: "click · succeeded" };
      render(mockState);
    }, 700);
    return null;
  }
  if (cmd === "set_voice") {
    mockState = { ...mockState, voice_enabled: args.enabled };
    render(mockState);
    return null;
  }
  if (cmd === "update_preferences") {
    mockState = {
      ...mockState,
      preferences: args.prefs,
      mic_source: args.prefs.mic || "computer",
    };
    render(mockState);
    return null;
  }
  if (cmd === "disconnect_device") {
    window.location.search = "?mock=idle";
    return null;
  }
  return null;
}

async function init() {
  if (mockMode) {
    if (mockMode === "connected") {
      mockState = {
        phase: "streaming",
        auth: {
          signed_in: true,
          email: "alex@skyphone.dev",
          account_id: "acct-demo",
          plan: "ProMax",
          is_paid: true,
          codex_available: true,
          oauth_waiting: false,
        },
        devices: [
          {
            id: "cd198c0",
            platform: "android",
            name: "PHY110",
            detail: "Android 15 · USB",
            is_simulator: false,
            width: 480,
            height: 1056,
          },
        ],
        selected_device: "cd198c0",
        active_device: {
          id: "cd198c0",
          platform: "android",
          name: "PHY110",
          detail: "Android 15 · USB",
          width: 480,
          height: 1006,
        },
        telemetry: {
          fps: 24,
          bitrate_kbps: 4000,
          rtt_ms: null,
          width: 480,
          height: 1006,
          actions_executed: 3,
          frames_received: 412,
        },
        voice_enabled: false,
        preferences: { speed: "default", reasoning: "low", auto_connect: true, mic: "computer" },
        mic_source: "computer",
        mic_label: "电脑麦克风",
        last_action: null,
        error: null,
      };
      await drawMockScreen();
      render(mockState);
      return;
    }
    mockState = {
      phase: mockMode === "idle" ? "idle" : "signed_out",
      auth: {
        signed_in: mockMode === "idle",
        email: mockMode === "idle" ? "alex@skyphone.dev" : null,
        plan: "Plus",
        is_paid: true,
        codex_available: true,
        oauth_waiting: mockMode === "waiting",
      },
      devices: [],
      selected_device: null,
      active_device: null,
      telemetry: {},
      voice_enabled: false,
      preferences: { speed: "default", reasoning: "low", auto_connect: true, mic: "computer" },
      mic_source: "computer",
      mic_label: "电脑麦克风",
      error: null,
    };
    render(mockState);
    return;
  }

  const { core, event } = window.__TAURI__;
  await event.listen("skyphone://state", (e) => render(e.payload));
  const channel = new core.Channel();
  channel.onmessage = (buf) => drawJpegBuffer(buf);
  await core.invoke("subscribe_frames", { channel });
  const initial = await core.invoke("get_state");
  render(initial);
}

init().catch((err) => {
  console.error(err);
  showToast("Failed to initialize skyphone UI");
});
