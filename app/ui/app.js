const $ = (id) => document.getElementById(id);
const params = new URLSearchParams(window.location.search);

if (/Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent)) {
  document.body.classList.add("is-macos");
}

const I18N = {
  en: {
    noDevice: "No device",
    devicesCount: (n) => `${n} ${n === 1 ? "device" : "devices"}`,
    listening: "Listening",
    online: "Online",
    unauthorized: "Unauthorized",
    offline: "Offline",
    emulator: "Emulator",
    simulator: "Simulator",
    wireless: "Wi-Fi",
    usb: "USB",
    phonePreview: "Phone preview",
    notConnected: "Not connected",
    portrait: "Portrait",
    landscape: "Landscape",
    onboardingTitleSignedOut: "Talk to your phone.",
    onboardingSubSignedOut: "Three quick steps to hand over taps, swipes, and typing.",
    onboardingTitleIdle: "Plug in your phone.",
    onboardingSubIdle: "You’re signed in. Connect an Android or iOS device to continue.",
    onboardingTitleReady: "Your phone is ready.",
    onboardingSubReady: "Start a live session to watch Skydive work in real time.",
    onboardingTitleError: "Let’s get you back on track.",
    onboardingSubError: "Resolve the note above, then start your session again.",
    stepAccountSignedOut: "Sign in to ChatGPT",
    stepAccountSignedOutDesc: "Uses your existing ChatGPT account with Skydive.",
    stepAccountSignedIn: "Signed in to ChatGPT",
    stepAccountSignedInDesc: "Your account is ready for live Skydive sessions.",
    stepAccountExpired: "Sign in to ChatGPT",
    stepAccountExpiredDesc: "Your previous session expired. Reconnect your account to continue.",
    stepAccountUnpaidDesc: "Live control needs a Plus, Pro, or ProMax subscription.",
    signIn: "Sign in with ChatGPT",
    importCodex: "Import from Codex CLI",
    oauthWaiting: "Finish sign-in in your browser…",
    cancel: "Cancel",
    stepDevice: "Connect a phone",
    stepDeviceDesc: "Android (USB / Wi-Fi) or iOS Simulator & iPhone.",
    tipAndroid: "Android: turn on Developer options → USB debugging.",
    tipIos: "iOS: boot a Simulator or trust this Mac on your iPhone.",
    unauthorizedHint: "Unlock phone and tap “Allow USB debugging”",
    unauthorizedShort: "USB debugging required",
    offlineHint: "Reconnect cable or wake device, then refresh",
    stepStart: "Start live control",
    stepStartLocked: "Sign in and connect a phone to begin.",
    stepStartNoDevice: "Waiting for an online phone…",
    stepStartReady: (name) => `Ready to stream from ${name}.`,
    stepStartAuto: "Auto-connects when a single phone is plugged in.",
    startSession: "Start session",
    retryConnection: "Retry connection",
    connecting: "Connecting…",
    screenSignedOutTitle: "Sign in to begin",
    screenSignedOutSub: "Your phone screen will appear here",
    screenIdleTitle: "Waiting for a phone",
    screenIdleSub: "Connect via USB, Wi-Fi, or boot a simulator",
    screenReadyTitle: "Ready to stream",
    screenReadySub: "Press Start session to see your phone live",
    screenConnecting: (name) => `Connecting to ${name}…`,
    screenConnectingSub: "Starting video bridge & Skydive session",
    screenErrorTitle: "Session paused",
    screenErrorSub: "Check the notice above and retry",
    screenPreviewTitle: "Waiting for preview",
    screenPreviewSub: "Unlock your phone to see its screen",
    loaderStarting: "Starting stream…",
    loaderPreview: "Waiting for video…",
    badgePreview: "PREVIEW",
    statePreviewOnly: "Local preview only",
    statePreviewOnlySub: "Voice and text control are paused",
    retryControl: "Retry remote control",
    retryingControl: "Retrying…",
    stateConnected: "Ready for instructions",
    stateConnectedSub: "Type below or turn on voice control",
    stateConnecting: "Connecting…",
    stateConnectingSub: "Setting up video and Skydive bridge",
    stateReconnecting: "Reconnecting…",
    stateReconnectingSub: "Keeping the last frame while the stream recovers",
    stateListening: "Listening to you",
    stateListeningSub: (mic) => `Speak naturally · ${mic}`,
    stateThinking: "Thinking…",
    stateThinkingSub: "Skydive is planning the next steps",
    stateActing: "Operating your phone",
    stateActingSub: "Skydive is tapping, swiping, and typing",
    taskLabel: "Task",
    metricLatency: "Latency",
    metricFps: "Frame rate",
    metricBitrate: "Bitrate",
    metricRes: "Resolution",
    activity: "Activity",
    streamEmptyTitle: "No actions yet",
    streamEmptySub: "Send an instruction and watch each tap, swipe, and keystroke here.",
    streamWaitingTitle: "Waiting for live stream…",
    streamWaitingSub: "Skydive’s actions will appear here once your phone connects.",
    streamReconnectTitle: "Stream reconnecting…",
    streamReconnectSub: "Activity resumes automatically when the connection recovers.",
    streamPreviewTitle: "Local preview active",
    streamPreviewSub: "Actions resume once remote control reconnects.",
    rawLogs: "Raw logs",
    promptLive: "Tell your phone what to do…",
    promptVoice: "Listening… or type an instruction…",
    promptOffline: "Connect a phone to send instructions…",
    promptPreviewOnly: "Local preview only — remote control unavailable",
    macMic: "Mac mic",
    phoneMic: "Phone mic",
    stop: "Stop",
    hintSend: "Send",
    hintNewline: "New line",
    hintFocus: "Focus input",
    hintSettings: "Settings",
    devicesTitle: "Devices",
    devicesFootnote: "A single online device connects automatically. Change this in Settings.",
    settingsTitle: "Settings",
    appearance: "Appearance",
    theme: "Theme",
    language: "Language",
    sessionSection: "Skydive session",
    speedTier: "Speed tier",
    reasoning: "Reasoning effort",
    micSource: "Microphone source",
    autoConnect: "Auto-connect single device",
    accountSection: "Account",
    signOut: "Sign out",
    speedDefaultHint: "Balanced latency and quota (sd-fast).",
    speedUltraHint: "Lowest latency (sd-ultrafast); up to 10× quota usage.",
    micComputerHint: "Uses your computer’s default microphone.",
    micPhoneHint: "Speak into your Android phone (Android 11+). Pauses phone audio capture.",
    micIosHint: "iOS doesn’t support phone mic capture yet; using your computer mic.",
    micIosDisabled: "Phone mic is not supported on iOS devices",
    sentToast: "Sent to your phone",
    codexToast: "Imported Codex CLI credentials",
    refreshedToast: "Device list refreshed",
    noOnlineDevices: "No online phones detected yet",
    actionTitle: {
      click: "Tapped screen",
      tap_text: "Tapped element by text",
      text: "Typed text",
      swipe: "Swiped screen",
      scroll: "Scrolled",
      drag: "Dragged",
      fling: "Swiped quickly",
      long_press: "Long-pressed",
      pinch: "Pinched to zoom",
      press: "Pressed key",
      wait: "Waited for screen",
      launch_app: "Opened app",
      stop: "Finished task",
      back: "Went back",
      home: "Went to Home",
      screenshot: "Captured screen",
      move: "Moved cursor",
      release: "Released touch",
      gesture: "Performed gesture",
    },
    actionDone: "Done",
    actionFailed: "Failed",
    errAuthTitle: "ChatGPT session expired",
    errAuthBody: "Sign in again to resume live Skydive control.",
    errAuthAction: "Sign in again",
    errPlanTitle: "Paid ChatGPT plan required",
    errPlanBody: "Live Skydive control needs ChatGPT Plus, Pro, or ProMax (HTTP 403). You can switch accounts or check your quota.",
    errPlanAction: "Switch account",
    errDeniedTitle: "Skydive denied remote control (HTTP 403)",
    errDeniedBody: "Skydive refused remote control. This does not necessarily indicate a plan issue; retry or check your network.",
    errDeniedRegion: "Skydive is unavailable in this region (HTTP 403).",
    errDeniedNetwork: "The network returned a web page instead of a Skydive response (HTTP 403). Check your network or proxy.",
    errDeniedModel: "The requested Skydive model is unavailable (HTTP 403).",
    noticePreviewTitle: "Local preview only — remote control unavailable",
    noticePreviewFoot: "Preview stays connected while you retry.",
    errUnauthTitle: "Allow USB debugging on your phone",
    errUnauthBody: "Unlock your Android phone and tap Allow on the USB debugging prompt, then refresh.",
    errUnauthAction: "Refresh",
    errAdbTitle: "Android tools (adb) not found",
    errAdbBody: "Install Android platform-tools or start an emulator, then try again.",
    errWdaTitle: "iOS bridge not reachable",
    errWdaBody: "Make sure WebDriverAgent is running on port 8100 for this iPhone, then retry.",
    errPortTitle: "Local port already in use",
    errPortBody: "Another app is using the bridge port. Close it and retry.",
    errDisconnectTitle: "Phone disconnected",
    errDisconnectBody: "Check the USB cable or Wi-Fi connection, then reconnect.",
    errGenericTitle: "Couldn’t start the session",
    retry: "Reconnect",
    noticeFreeTitle: (plan) => `Signed in with ChatGPT ${plan}`,
    noticeFreeBody: "Live control requires ChatGPT Plus, Pro, or ProMax. You can still test device connection.",
    noticeReconnectTitle: (name) => `Reconnecting to ${name}…`,
    noticeReconnectBody: "The stream dropped temporarily. skyphone retries automatically.",
    dismiss: "Dismiss",
    switchMicTitle: "Switch microphone source",
    voiceOnTitle: (mic) => `${mic} · click to mute voice`,
    voiceOffTitle: (mic) => `${mic} · click to start voice control`,
  },
  zh: {
    noDevice: "未连接设备",
    devicesCount: (n) => `${n} 台设备`,
    listening: "正在聆听",
    online: "在线",
    unauthorized: "待授权",
    offline: "离线",
    emulator: "模拟器",
    simulator: "模拟器",
    wireless: "无线",
    usb: "USB",
    phonePreview: "手机画面预览",
    notConnected: "未连接",
    portrait: "竖屏",
    landscape: "横屏",
    onboardingTitleSignedOut: "用一句话操控手机。",
    onboardingSubSignedOut: "只需三步，把点击、滑动和输入交给 Skydive。",
    onboardingTitleIdle: "连接你的手机。",
    onboardingSubIdle: "你已登录，接入 Android 或 iOS 设备即可继续。",
    onboardingTitleReady: "手机已就绪。",
    onboardingSubReady: "开启实时会话，看 Skydive 一步步完成你的指令。",
    onboardingTitleError: "排查后即可继续。",
    onboardingSubError: "处理上方提示后，即可重新开始会话。",
    stepAccountSignedOut: "登录 ChatGPT 账号",
    stepAccountSignedOutDesc: "使用你现有的 ChatGPT 账号连接 Skydive。",
    stepAccountSignedIn: "已登录 ChatGPT",
    stepAccountSignedInDesc: "账号已就绪，可以进行实时控制。",
    stepAccountExpired: "登录 ChatGPT 账号",
    stepAccountExpiredDesc: "上一次登录已过期，重新连接账号即可继续。",
    stepAccountUnpaidDesc: "实时控制需要 Plus、Pro 或 ProMax 付费套餐。",
    signIn: "使用 ChatGPT 登录",
    importCodex: "从 Codex CLI 导入凭据",
    oauthWaiting: "请在浏览器中完成登录…",
    cancel: "取消",
    stepDevice: "连接手机",
    stepDeviceDesc: "支持 Android（USB / 无线）与 iOS 模拟器 / iPhone。",
    tipAndroid: "Android：开启「开发者选项」→「USB 调试」。",
    tipIos: "iOS：启动模拟器，或在 iPhone 上信任这台 Mac。",
    unauthorizedHint: "解锁手机并点按「允许 USB 调试」",
    unauthorizedShort: "需要允许 USB 调试",
    offlineHint: "重新插拔数据线或唤醒设备后刷新",
    stepStart: "开始实时控制",
    stepStartLocked: "完成登录并连接手机后即可开始。",
    stepStartNoDevice: "正在等待在线手机…",
    stepStartReady: (name) => `已准备好连接 ${name}。`,
    stepStartAuto: "接入单台手机时会自动连接。",
    startSession: "开始会话",
    retryConnection: "重新连接",
    connecting: "连接中…",
    screenSignedOutTitle: "登录后开始",
    screenSignedOutSub: "手机屏幕将实时显示在这里",
    screenIdleTitle: "等待手机接入",
    screenIdleSub: "通过 USB、无线或启动模拟器连接",
    screenReadyTitle: "准备就绪",
    screenReadySub: "点击「开始会话」查看实时画面",
    screenConnecting: (name) => `正在连接 ${name}…`,
    screenConnectingSub: "正在启动视频桥接与 Skydive 会话",
    screenErrorTitle: "会话已暂停",
    screenErrorSub: "查看上方提示并重试",
    screenPreviewTitle: "等待预览画面",
    screenPreviewSub: "解锁手机查看屏幕",
    loaderStarting: "正在建立画面…",
    loaderPreview: "等待画面…",
    badgePreview: "仅预览",
    statePreviewOnly: "仅本地预览",
    statePreviewOnlySub: "语音与文字控制暂不可用",
    retryControl: "重试远程控制",
    retryingControl: "正在重试…",
    stateConnected: "待命，随时听候指令",
    stateConnectedSub: "在下方输入指令，或开启语音控制",
    stateConnecting: "正在连接…",
    stateConnectingSub: "正在建立视频流与 Skydive 通道",
    stateReconnecting: "正在重连…",
    stateReconnectingSub: "保留最后一帧画面，恢复后自动继续",
    stateListening: "正在聆听",
    stateListeningSub: (mic) => `直接说出你的需求 · ${mic}`,
    stateThinking: "正在思考…",
    stateThinkingSub: "Skydive 正在规划下一步操作",
    stateActing: "正在操作手机",
    stateActingSub: "Skydive 正在点击、滑动或输入",
    taskLabel: "当前任务",
    metricLatency: "延迟",
    metricFps: "帧率",
    metricBitrate: "码率",
    metricRes: "分辨率",
    activity: "动作流",
    streamEmptyTitle: "还没有操作记录",
    streamEmptySub: "发送一条指令，每次点击、滑动和输入都会实时显示在这里。",
    streamWaitingTitle: "正在等待实时画面…",
    streamWaitingSub: "手机连接成功后，Skydive 的每一步操作都会显示在这里。",
    streamReconnectTitle: "正在恢复连接…",
    streamReconnectSub: "连接恢复后，动作流会自动继续更新。",
    streamPreviewTitle: "本地预览进行中",
    streamPreviewSub: "恢复远程控制后即可在此查看操作记录。",
    rawLogs: "原始日志",
    promptLive: "告诉手机要做什么…",
    promptVoice: "正在聆听… 也可以直接输入…",
    promptOffline: "连接手机后即可发送指令…",
    promptPreviewOnly: "仅本地预览，暂不可发送指令",
    macMic: "电脑麦克风",
    phoneMic: "手机麦克风",
    stop: "停止",
    hintSend: "发送",
    hintNewline: "换行",
    hintFocus: "聚焦输入",
    hintSettings: "设置",
    devicesTitle: "设备列表",
    devicesFootnote: "检测到单台在线设备时会自动连接，可在设置中更改。",
    settingsTitle: "设置",
    appearance: "外观",
    theme: "主题",
    language: "语言",
    sessionSection: "Skydive 会话",
    speedTier: "速度档位",
    reasoning: "推理强度",
    micSource: "麦克风来源",
    autoConnect: "单台设备自动连接",
    accountSection: "账号",
    signOut: "退出登录",
    speedDefaultHint: "兼顾延迟与额度消耗（sd-fast）。",
    speedUltraHint: "最低延迟（sd-ultrafast），额度消耗最高可达 10 倍。",
    micComputerHint: "使用电脑默认麦克风。",
    micPhoneHint: "对着 Android 手机说话（需 Android 11+），与手机声音采集互斥。",
    micIosHint: "iOS 暂不支持采集手机麦克风，请使用电脑麦克风。",
    micIosDisabled: "iOS 设备暂不支持手机麦克风",
    sentToast: "指令已发送到手机",
    codexToast: "已导入 Codex CLI 凭据",
    refreshedToast: "设备列表已刷新",
    noOnlineDevices: "暂未检测到在线手机",
    actionTitle: {
      click: "点击屏幕",
      tap_text: "按文本点击元素",
      text: "输入文字",
      swipe: "滑动屏幕",
      scroll: "滚动页面",
      drag: "拖拽",
      fling: "快速滑动",
      long_press: "长按",
      pinch: "双指缩放",
      press: "按下按键",
      wait: "等待页面响应",
      launch_app: "打开应用",
      stop: "完成任务",
      back: "返回上一页",
      home: "回到桌面",
      screenshot: "截取屏幕",
      move: "移动指针",
      release: "抬起触摸",
      gesture: "执行手势",
    },
    actionDone: "已完成",
    actionFailed: "失败",
    errAuthTitle: "ChatGPT 登录已过期",
    errAuthBody: "请重新登录以恢复 Skydive 实时控制。",
    errAuthAction: "重新登录",
    errPlanTitle: "需要付费版 ChatGPT 套餐",
    errPlanBody: "实时控制需要 ChatGPT Plus、Pro 或 ProMax（HTTP 403）。请检查额度或切换账号。",
    errPlanAction: "切换账号",
    errDeniedTitle: "Skydive 拒绝了远程控制（HTTP 403）",
    errDeniedBody: "Skydive 未允许控制会话，这不一定是套餐问题，可重试或检查网络。",
    errDeniedRegion: "Skydive 在当前地区不可用（HTTP 403）。",
    errDeniedNetwork: "网络返回了网页而非 Skydive 响应（HTTP 403），请检查网络或代理设置。",
    errDeniedModel: "请求的 Skydive 模型当前不可用（HTTP 403）。",
    noticePreviewTitle: "仅本地预览 · 远程控制不可用",
    noticePreviewFoot: "画面保持连接，可随时重试。",
    errUnauthTitle: "请在手机上允许 USB 调试",
    errUnauthBody: "解锁 Android 手机，在弹窗中点按「允许」，然后刷新设备。",
    errUnauthAction: "刷新设备",
    errAdbTitle: "未找到 Android 调试工具（adb）",
    errAdbBody: "请安装 Android platform-tools 或启动模拟器后重试。",
    errWdaTitle: "无法连接 iOS 桥接服务",
    errWdaBody: "请确认该 iPhone 的 8100 端口已启动 WebDriverAgent，然后重试。",
    errPortTitle: "本地端口被占用",
    errPortBody: "另一个应用正在占用桥接端口，关闭后重试即可。",
    errDisconnectTitle: "手机连接已断开",
    errDisconnectBody: "请检查数据线或无线连接，然后重新连接。",
    errGenericTitle: "无法启动会话",
    retry: "重新连接",
    noticeFreeTitle: (plan) => `当前登录为 ChatGPT ${plan}`,
    noticeFreeBody: "实时控制需要 Plus、Pro 或 ProMax 套餐，你仍可以测试设备连接。",
    noticeReconnectTitle: (name) => `正在重连 ${name}…`,
    noticeReconnectBody: "视频流暂时中断，skyphone 正在自动恢复。",
    dismiss: "关闭",
    switchMicTitle: "切换麦克风来源",
    voiceOnTitle: (mic) => `${mic} · 点击关闭语音`,
    voiceOffTitle: (mic) => `${mic} · 点击开启语音控制`,
  },
};

const uiPrefs = {
  theme: params.get("theme") || localStorage.getItem("skyphone.theme") || "system",
  lang:
    params.get("lang") ||
    localStorage.getItem("skyphone.lang") ||
    ((navigator.language || "en").toLowerCase().startsWith("zh") ? "zh" : "en"),
};

function t(key, ...args) {
  const dict = I18N[uiPrefs.lang] || I18N.en;
  const val = dict[key] ?? I18N.en[key] ?? key;
  return typeof val === "function" ? val(...args) : val;
}

function applyTheme() {
  document.documentElement.dataset.theme = uiPrefs.theme;
}

const els = {
  voiceStatusPill: $("voice-status-pill"),
  voiceStatusLabel: $("voice-status-label"),
  deviceTrigger: $("device-trigger"),
  devicePillDot: $("device-pill-dot"),
  devicePillIcon: $("device-pill-icon"),
  devicePillLabel: $("device-pill-label"),
  devicePillConn: $("device-pill-conn"),
  settingsBtn: $("settings-btn"),
  noticeBanner: $("notice-banner"),
  noticeIcon: $("notice-icon"),
  noticeTitle: $("notice-title"),
  noticeBody: $("notice-body"),
  noticeActionBtn: $("notice-action-btn"),
  noticeDismissBtn: $("notice-dismiss-btn"),
  stageDeviceName: $("stage-device-name"),
  stageDeviceDetail: $("stage-device-detail"),
  liveBadge: $("live-badge"),
  liveBadgeText: $("live-badge-text"),
  previewBounds: $("preview-bounds"),
  phoneFrame: $("phone-frame"),
  canvas: $("screen-canvas"),
  screenTitle: $("screen-state-title"),
  screenSub: $("screen-state-sub"),
  screenLoader: $("screen-loader"),
  screenLoaderLabel: $("screen-loader-label"),
  reconnectOverlay: $("reconnect-overlay"),
  tapIndicator: $("tap-indicator"),
  captionResolution: $("caption-resolution"),
  captionOrientation: $("caption-orientation"),
  onboardingPanel: $("onboarding-panel"),
  onboardingTitle: $("onboarding-title"),
  onboardingSubtitle: $("onboarding-subtitle"),
  stepAccount: $("step-account"),
  stepDevice: $("step-device"),
  stepStart: $("step-start"),
  stepAccountTitle: $("step-account-title"),
  stepAccountDesc: $("step-account-desc"),
  accountCheck: $("account-check"),
  authActions: $("auth-actions"),
  authErrorActions: $("auth-error-actions"),
  reauthBtn: $("reauth-btn"),
  loginBtn: $("login-btn"),
  loginLabel: $("login-label"),
  codexBtn: $("codex-btn"),
  oauthWaiting: $("oauth-waiting"),
  cancelOauth: $("cancel-oauth-btn"),
  accountSummary: $("account-summary"),
  accountInitial: $("account-initial"),
  accountEmail: $("account-email"),
  accountPlan: $("account-plan"),
  refreshDevicesBtn: $("refresh-devices-btn"),
  refreshIcon: $("refresh-icon"),
  deviceList: $("device-list"),
  deviceEmptyTips: $("device-empty-tips"),
  stepStartDesc: $("step-start-desc"),
  connectBtn: $("connect-btn"),
  connectLabel: $("connect-label"),
  sessionPanel: $("session-panel"),
  sessionStateCard: $("session-state-card"),
  sessionStateIcon: $("session-state-icon"),
  sessionStateTitle: $("session-state-title"),
  sessionStateSub: $("session-state-sub"),
  currentTask: $("current-task"),
  currentTaskText: $("current-task-text"),
  previewRetryRow: $("preview-retry-row"),
  retryControlBtn: $("retry-control-btn"),
  retryControlLabel: $("retry-control-label"),
  metricRtt: $("metric-rtt"),
  metricFps: $("metric-fps"),
  metricBitrate: $("metric-bitrate"),
  metricRes: $("metric-res"),
  actionCount: $("action-count"),
  actionStream: $("action-stream"),
  rawLogList: $("raw-log-list"),
  quickPrompts: $("quick-prompts"),
  composer: $("composer"),
  prompt: $("prompt-input"),
  sendBtn: $("send-btn"),
  voiceGroup: document.querySelector(".voice-group"),
  voiceBtn: $("voice-btn"),
  micSourceBtn: $("mic-source-btn"),
  micSourceLabel: $("mic-source-label"),
  stopBtn: $("stop-btn"),
  devicePopover: $("device-popover"),
  popoverRefreshBtn: $("popover-refresh-btn"),
  popoverDeviceList: $("popover-device-list"),
  settingsPopover: $("settings-popover"),
  closeSettingsBtn: $("close-settings-btn"),
  themeSegment: $("theme-segment"),
  langSegment: $("lang-segment"),
  speedSegment: $("speed-segment"),
  speedHint: $("speed-hint"),
  reasoningSegment: $("reasoning-segment"),
  micSegment: $("mic-segment"),
  micHint: $("mic-hint"),
  autoconnect: $("autoconnect-toggle"),
  settingsAccount: $("settings-account"),
  settingsInitial: $("settings-initial"),
  settingsEmail: $("settings-email"),
  settingsExpiry: $("settings-expiry"),
  settingsPlan: $("settings-plan"),
  logoutBtn: $("logout-btn"),
  toast: $("toast"),
};

const ctx = els.canvas.getContext("2d");
const tauri = window.__TAURI__ || null;
const mockMode = params.get("mock") || (tauri ? null : "signed_out");

let state = null;
let toastTimer = null;
let tapTimer = null;
let pendingFrame = null;
let decoding = false;
let previewGeneration = 0;
let prefs = { speed: "default", reasoning: "low", auto_connect: true, mic: "computer" };
let frameRatio = 480 / 1020;
let dismissedNoticeKey = null;
let currentNoticeKey = null;
let noticeActionHandler = null;
let lastInstructionSeen = null;
let instructionSentAt = 0;
let renderedActionKey = "";
let renderedLogKey = "";
let retryingControl = false;

function shortName(raw) {
  if (!raw) return uiPrefs.lang === "zh" ? "手机" : "Phone";
  const idx = raw.indexOf(" (");
  return (idx > 0 ? raw.slice(0, idx) : raw).trim();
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

function iconUse(id, cls = "icon icon-sm") {
  return `<svg class="${cls}" aria-hidden="true"><use href="#${id}" /></svg>`;
}

function showToast(message) {
  if (!message) return;
  els.toast.textContent = message;
  els.toast.classList.remove("hidden");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => els.toast.classList.add("hidden"), 3000);
}

async function invoke(cmd, args = {}) {
  if (mockMode) return mockInvoke(cmd, args);
  return window.__TAURI__.core.invoke(cmd, args);
}

function isOnline(d) {
  return d && (!d.status || d.status === "online");
}

function connectionLabel(d) {
  const conn = (d?.connection || "").toLowerCase();
  if (conn === "wireless") return t("wireless");
  if (conn === "emulator") return t("emulator");
  if (conn === "simulator") return t("simulator");
  if (conn === "usb") return t("usb");
  if (d?.is_simulator) return d.platform === "ios" ? t("simulator") : t("emulator");
  return d?.detail?.split("·").pop()?.trim() || t("usb");
}

function formatPlan(plan) {
  if (!plan || plan === "unknown") return "Free";
  const lower = plan.toLowerCase();
  if (lower === "promax" || lower === "pro_max" || lower === "pro-max") return "ProMax";
  return plan.charAt(0).toUpperCase() + plan.slice(1);
}

function fitPhoneFrame() {
  const rect = els.previewBounds.getBoundingClientRect();
  const availW = Math.max(120, rect.width - 28);
  const availH = Math.max(180, rect.height - 20);
  let h = Math.min(availH, 580);
  let w = h * frameRatio;
  if (w > availW) {
    w = availW;
    h = w / frameRatio;
  }
  els.phoneFrame.style.width = `${w.toFixed(2)}px`;
  els.phoneFrame.style.height = `${h.toFixed(2)}px`;
  els.phoneFrame.classList.toggle("is-landscape", frameRatio > 1);
}

if (typeof ResizeObserver !== "undefined") {
  new ResizeObserver(() => fitPhoneFrame()).observe(els.previewBounds);
}
window.addEventListener("resize", fitPhoneFrame);

async function drawJpegBuffer(buffer) {
  if (!state?.active_device) return;
  pendingFrame = buffer;
  if (decoding) return;
  decoding = true;
  try {
    while (pendingFrame) {
      const generation = previewGeneration;
      const blob = new Blob([pendingFrame], { type: "image/jpeg" });
      pendingFrame = null;
      let bitmap;
      try {
        bitmap = await createImageBitmap(blob);
        if (generation !== previewGeneration) continue;
        if (els.canvas.width !== bitmap.width || els.canvas.height !== bitmap.height) {
          els.canvas.width = bitmap.width;
          els.canvas.height = bitmap.height;
          frameRatio = (bitmap.width + 14) / (bitmap.height + 14);
          fitPhoneFrame();
        }
        ctx.drawImage(bitmap, 0, 0);
        els.canvas.setAttribute("aria-label", `Phone preview ${bitmap.width} × ${bitmap.height}`);
        document.body.classList.add("has-frames");
      } catch (err) {
        console.warn("frame decode failed", err);
      } finally {
        bitmap?.close();
      }
    }
  } finally {
    decoding = false;
  }
}

function clearFrames() {
  previewGeneration++;
  pendingFrame = null;
  els.canvas.removeAttribute("aria-label");
  document.body.classList.remove("has-frames");
  ctx.clearRect(0, 0, els.canvas.width, els.canvas.height);
  frameRatio = 480 / 1020;
  fitPhoneFrame();
}

function triggerTapRipple() {
  els.tapIndicator.classList.remove("hidden");
  els.tapIndicator.style.animation = "none";
  void els.tapIndicator.offsetWidth;
  els.tapIndicator.style.animation = "";
  clearTimeout(tapTimer);
  tapTimer = setTimeout(() => els.tapIndicator.classList.add("hidden"), 560);
}

function applyStaticLocale() {
  document.documentElement.lang = uiPrefs.lang === "zh" ? "zh-CN" : "en";
  const setText = (sel, text) => {
    const el = typeof sel === "string" ? document.querySelector(sel) : sel;
    if (el) el.textContent = text;
  };
  setText(".brand-chip", "Skydive");
  setText("#step-device-title", t("stepDevice"));
  setText("#step-device-desc", t("stepDeviceDesc"));
  setText("#step-start-title", t("stepStart"));
  setText("#login-label", t("signIn"));
  setText("#codex-btn span", t("importCodex"));
  setText("#oauth-waiting span:nth-child(2)", t("oauthWaiting"));
  setText("#cancel-oauth-btn", t("cancel"));
  setText("#reauth-btn span", t("errAuthAction"));
  const tips = document.querySelectorAll("#device-empty-tips .tip-row span");
  if (tips[0]) tips[0].textContent = t("tipAndroid");
  if (tips[1]) tips[1].textContent = t("tipIos");
  setText(".current-task-label", t("taskLabel"));
  setText("#retry-control-label", retryingControl ? t("retryingControl") : t("retryControl"));
  const metricLabels = document.querySelectorAll(".metric-label");
  [t("metricLatency"), t("metricFps"), t("metricBitrate"), t("metricRes")].forEach((v, i) => {
    if (metricLabels[i]) metricLabels[i].textContent = v;
  });
  setText(".stream-title", t("activity"));
  setText("#log-drawer summary span", t("rawLogs"));
  setText("#stop-btn span", t("stop"));
  setText('[data-i18n="hintSend"]', t("hintSend"));
  setText('[data-i18n="hintNewline"]', t("hintNewline"));
  setText('[data-i18n="hintFocus"]', t("hintFocus"));
  setText('[data-i18n="hintSettings"]', t("hintSettings"));
  setText('[data-i18n="devicesTitle"]', t("devicesTitle"));
  setText('[data-i18n="devicesFootnote"]', t("devicesFootnote"));
  setText('[data-i18n="settingsTitle"]', t("settingsTitle"));
  setText('[data-i18n="appearance"]', t("appearance"));
  setText('[data-i18n="theme"]', t("theme"));
  setText('[data-i18n="language"]', t("language"));
  setText('[data-i18n="sessionSection"]', t("sessionSection"));
  setText('[data-i18n="speedTier"]', t("speedTier"));
  setText('[data-i18n="reasoning"]', t("reasoning"));
  setText('[data-i18n="micSource"]', t("micSource"));
  setText('[data-i18n="autoConnect"]', t("autoConnect"));
  setText('[data-i18n="accountSection"]', t("accountSection"));
  setText("#logout-btn", t("signOut"));
  els.noticeDismissBtn.setAttribute("aria-label", t("dismiss"));

  const segLabels = uiPrefs.lang === "zh"
    ? { system: "自动", light: "浅色", dark: "深色", default: "标准", ultrafast: "极速", low: "低", medium: "中", high: "高", xhigh: "最高", computer: t("macMic"), phone: t("phoneMic") }
    : { system: "System", light: "Light", dark: "Dark", default: "Default", ultrafast: "Ultrafast", low: "Low", medium: "Med", high: "High", xhigh: "Max", computer: "Computer mic", phone: "Phone mic" };
  for (const btn of document.querySelectorAll(".segmented button[data-value]")) {
    const v = btn.dataset.value;
    if (segLabels[v]) btn.textContent = segLabels[v];
  }

  const chips = uiPrefs.lang === "zh"
    ? [
        ["打开微信看看未读消息", "打开微信"],
        ["向下滑动", "向下滑动"],
        ["回到手机桌面", "回到桌面"],
        ["描述一下现在屏幕上的内容", "屏幕上有什么？"],
      ]
    : [
        ["Open WeChat and check unread messages", "Open WeChat"],
        ["Scroll down", "Scroll down"],
        ["Go back to the home screen", "Go home"],
        ["Describe what is on my screen right now", "What’s on screen?"],
      ];
  els.quickPrompts.innerHTML = chips
    .map(([prompt, label]) => `<button type="button" class="chip" data-prompt="${escapeHtml(prompt)}">${escapeHtml(label)}</button>`)
    .join("");
}

function setStepState(el, mode) {
  el.classList.toggle("is-current", mode === "current");
  el.classList.toggle("is-done", mode === "done");
  el.classList.toggle("is-dimmed", mode === "dimmed");
  el.classList.toggle("is-warning", mode === "warning");
}

function renderDeviceRows(container, next, isSession, compact) {
  const devices = next.devices || [];
  const selId = next.active_device?.id || next.selected_device;
  const key = JSON.stringify({
    devices: devices.map((d) => [d.id, d.name, d.detail, d.status, d.connection, d.platform]),
    selId,
    isSession,
    compact,
    lang: uiPrefs.lang,
  });
  if (container.dataset.renderKey === key) return;
  container.dataset.renderKey = key;
  container.innerHTML = "";

  if (!devices.length) {
    if (compact) {
      container.innerHTML = `<div class="popover-footnote">${escapeHtml(t("noOnlineDevices"))}</div>`;
    }
    return;
  }

  for (const d of devices) {
    const online = isOnline(d);
    const selected = d.id === selId;
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `device-item${selected ? " is-selected" : ""}${online ? "" : " is-unavailable"}`;
    btn.disabled = isSession || !online;
    const platformIcon = d.platform === "ios" ? "i-apple" : "i-android";
    const statusText = online
      ? selected
        ? iconUse("i-check", "icon icon-sm")
        : `<span class="status-tag">${escapeHtml(connectionLabel(d))}</span>`
      : `<span class="status-tag ${d.status === "unauthorized" ? "is-warning" : "is-muted"}">${escapeHtml(
          d.status === "unauthorized" ? t("unauthorized") : t("offline")
        )}</span>`;
    const detail = !online
      ? d.status === "unauthorized"
        ? t("unauthorizedShort")
        : t("offlineHint")
      : d.detail;
    btn.title = !online && d.status === "unauthorized" ? t("unauthorizedHint") : d.detail;
    btn.innerHTML = `
      <span class="device-item-icon">${iconUse(platformIcon, "icon")}</span>
      <span class="device-item-meta">
        <span class="device-item-name">${escapeHtml(d.name)}</span>
        <span class="device-item-detail">${escapeHtml(detail)}</span>
      </span>
      ${statusText}
    `;
    if (online && !isSession) {
      btn.addEventListener("click", async () => {
        await invoke("select_device", { deviceId: d.id });
        if (mockMode) {
          mockState = { ...mockState, selected_device: d.id };
          render(mockState);
        }
        if (compact) togglePopover("devices", false);
      });
    }
    container.appendChild(btn);
  }
}

function showNotice(key, variant, icon, title, body, actionLabel, onAction) {
  currentNoticeKey = key;
  if (key && key === dismissedNoticeKey) {
    els.noticeBanner.classList.add("hidden");
    document.body.classList.remove("has-notice");
    return;
  }
  els.noticeBanner.className = `notice-banner is-${variant}`;
  document.body.classList.add("has-notice");
  els.noticeIcon.innerHTML = iconUse(icon, "icon");
  els.noticeTitle.textContent = title;
  els.noticeBody.textContent = body || "";
  els.noticeBody.classList.toggle("hidden", !body);
  if (actionLabel && onAction) {
    els.noticeActionBtn.textContent = actionLabel;
    els.noticeActionBtn.classList.remove("hidden");
    noticeActionHandler = onAction;
  } else {
    els.noticeActionBtn.classList.add("hidden");
    noticeActionHandler = null;
  }
}

function describeHandshakeError(msg) {
  const raw = msg || "";
  const lower = raw.toLowerCase();
  if (lower.includes("403")) {
    if (lower.includes("region")) return t("errDeniedRegion");
    if (lower.includes("web page")) return t("errDeniedNetwork");
    if (lower.includes("model")) return t("errDeniedModel");
    return t("errDeniedBody");
  }
  if (lower.includes("401")) return `${t("errAuthBody")} (HTTP 401)`;
  return raw;
}

function updateNotice(next, isSession, signedIn) {
  const errKind = next.error_kind || classifyErrorClient(next.error || "");
  if (next.phase === "preview_only") {
    const reason = describeHandshakeError(next.error);
    const body = reason ? `${reason} ${t("noticePreviewFoot")}` : t("noticePreviewFoot");
    showNotice(
      `preview:${errKind}:${next.error}`,
      "warning",
      "i-alert",
      t("noticePreviewTitle"),
      body,
      retryingControl ? t("retryingControl") : t("retryControl"),
      retryRemoteControl
    );
    els.noticeActionBtn.disabled = retryingControl;
    return;
  }
  if (next.phase === "error") {
    const map = {
      auth_expired: [t("errAuthTitle"), t("errAuthBody"), t("errAuthAction"), () => invoke("start_oauth")],
      plan_required: [t("errPlanTitle"), t("errPlanBody"), t("errPlanAction"), () => invoke("logout")],
      access_denied: [t("errDeniedTitle"), describeHandshakeError(next.error), t("retry"), () => reconnect()],
      unauthorized: [t("errUnauthTitle"), t("errUnauthBody"), t("errUnauthAction"), () => refreshDevices()],
      adb_missing: [t("errAdbTitle"), next.error, null, null],
      wda_unreachable: [t("errWdaTitle"), next.error, t("retry"), () => reconnect()],
      port_in_use: [t("errPortTitle"), next.error, t("retry"), () => reconnect()],
      device_disconnected: [t("errDisconnectTitle"), next.error || t("errDisconnectBody"), t("retry"), () => reconnect()],
    };
    const [title, body, actionLabel, handler] = map[errKind] || [
      t("errGenericTitle"),
      next.error || "",
      t("retry"),
      () => reconnect(),
    ];
    const warning = errKind === "auth_expired" || errKind === "plan_required" || errKind === "access_denied";
    showNotice(`err:${errKind}:${next.error}`, warning ? "warning" : "danger", "i-alert", title, body, actionLabel, handler);
    return;
  }
  if (isSession) {
    currentNoticeKey = null;
    els.noticeBanner.classList.add("hidden");
    document.body.classList.remove("has-notice");
    return;
  }
  const unauth = (next.devices || []).find((d) => d.status === "unauthorized");
  if (signedIn && unauth) {
    showNotice("unauth-device", "warning", "i-usb", t("errUnauthTitle"), t("errUnauthBody"), t("errUnauthAction"), () => refreshDevices());
    return;
  }
  if (signedIn && !next.auth?.is_paid) {
    const planText = formatPlan(next.auth?.plan);
    showNotice(`free:${planText}`, "warning", "i-info", t("noticeFreeTitle", planText), t("noticeFreeBody"), null, null);
    return;
  }
  currentNoticeKey = null;
  els.noticeBanner.classList.add("hidden");
  document.body.classList.remove("has-notice");
}

function classifyErrorClient(msg) {
  const lower = (msg || "").toLowerCase();
  if (lower.includes("paid chatgpt subscription") || lower.includes("plan_required") || lower.includes("quota")) return "plan_required";
  if (lower.includes("403") || lower.includes("forbidden")) return "access_denied";
  if (lower.includes("401") || lower.includes("expired") || lower.includes("sign in again")) return "auth_expired";
  if (lower.includes("unauthorized")) return "unauthorized";
  if (lower.includes("adb")) return "adb_missing";
  if (lower.includes("webdriveragent") || lower.includes("8100")) return "wda_unreachable";
  if (lower.includes("disconnected") || lower.includes("offline")) return "device_disconnected";
  return "generic";
}

function normalizeClientActionKind(raw) {
  const stripped = String(raw || "").replace(/^computer\./, "");
  const map = {
    Click: "click", TapText: "tap_text", Text: "text", Swipe: "swipe", Scroll: "scroll",
    Drag: "drag", Fling: "fling", LongPress: "long_press", Pinch: "pinch", Press: "press",
    Wait: "wait", Sleep: "wait", LaunchApp: "launch_app", Stop: "stop", Back: "back", Home: "home",
  };
  return map[stripped] || stripped;
}

function actionIcon(kind) {
  if (["click", "tap_text", "long_press"].includes(kind)) return "i-tap";
  if (["swipe", "scroll", "drag", "fling", "gesture"].includes(kind)) return "i-swipe";
  if (kind === "text") return "i-type";
  if (kind === "wait") return "i-clock";
  if (["press", "back", "home"].includes(kind)) return "i-key";
  if (kind === "launch_app") return "i-rocket";
  if (kind === "stop") return "i-check-circle";
  return "i-sparkle";
}

function formatTime(ts) {
  const d = ts ? new Date(ts) : new Date();
  return d.toLocaleTimeString(uiPrefs.lang === "zh" ? "zh-CN" : "en-US", { hour12: false });
}

function renderActivity(next, prev) {
  const instruction = next.current_instruction || null;
  if (instruction && instruction !== lastInstructionSeen) {
    lastInstructionSeen = instruction;
    instructionSentAt = Date.now();
  } else if (!instruction && lastInstructionSeen && !next.phase?.match(/streaming|controlling|connecting/)) {
    lastInstructionSeen = null;
  }

  const backendActions = (next.actions || []).map((a) => ({
    ...a,
    kind: a.kind || normalizeClientActionKind(a.raw_type),
  }));

  const items = [];
  if (instruction) {
    items.push({ type: "task", id: `task-${instructionSentAt}`, text: instruction, ts: instructionSentAt });
  }
  for (const a of backendActions) {
    if (a.kind === "move") continue;
    items.push({ type: "action", ...a });
  }

  const newest = backendActions[backendActions.length - 1];
  if (newest && newest.id !== prev?.actions?.[prev.actions.length - 1]?.id) {
    if (["click", "tap_text", "long_press"].includes(newest.kind)) triggerTapRipple();
  }

  els.actionCount.textContent = String(backendActions.length);
  const key = JSON.stringify(items.map((i) => [i.id, i.kind, i.status, i.text])) + uiPrefs.lang + (items.length ? "" : `|${next.phase}`);
  if (renderedActionKey !== key) {
    renderedActionKey = key;
    if (!items.length) {
      const emptyIcon =
        next.phase === "connecting" || next.phase === "reconnecting"
          ? "i-clock"
          : next.phase === "preview_only"
            ? "i-phone"
            : "i-sparkle";
      const emptyTitle =
        next.phase === "connecting"
          ? t("streamWaitingTitle")
          : next.phase === "reconnecting"
            ? t("streamReconnectTitle")
            : next.phase === "preview_only"
              ? t("streamPreviewTitle")
              : t("streamEmptyTitle");
      const emptySub =
        next.phase === "connecting"
          ? t("streamWaitingSub")
          : next.phase === "reconnecting"
            ? t("streamReconnectSub")
            : next.phase === "preview_only"
              ? t("streamPreviewSub")
              : t("streamEmptySub");
      els.actionStream.innerHTML = `
        <div class="stream-empty">
          ${iconUse(emptyIcon, "icon")}
          <div class="stream-empty-title">${escapeHtml(emptyTitle)}</div>
          <div>${escapeHtml(emptySub)}</div>
        </div>
      `;
    } else {
      els.actionStream.innerHTML = items
        .slice()
        .reverse()
        .map((item) => {
          if (item.type === "task") {
            return `
              <div class="timeline-item is-task">
                <span class="timeline-icon">${iconUse("i-message")}</span>
                <div class="timeline-copy">
                  <div class="timeline-title">${escapeHtml(item.text)}</div>
                  <div class="timeline-meta"><span class="mono">${escapeHtml(formatTime(item.ts))}</span></div>
                </div>
              </div>
            `;
          }
          const failed = item.status && item.status !== "succeeded";
          const title = t("actionTitle")[item.kind] || item.kind;
          return `
            <div class="timeline-item${failed ? " is-failed" : ""}">
              <span class="timeline-icon">${iconUse(actionIcon(item.kind))}</span>
              <div class="timeline-copy">
                <div class="timeline-title">${escapeHtml(title)}</div>
                <div class="timeline-meta">
                  <span class="mono">${escapeHtml(formatTime(item.timestamp_ms))}</span>
                  <span>·</span>
                  <span class="timeline-status">${escapeHtml(failed ? t("actionFailed") : t("actionDone"))}</span>
                </div>
              </div>
            </div>
          `;
        })
        .join("");
    }
  }

  const logs = next.activity_log || [];
  const logKey = logs.join("\n") + `|${next.last_action || ""}`;
  if (renderedLogKey !== logKey) {
    renderedLogKey = logKey;
    const lines = logs.length ? logs : next.last_action ? [next.last_action] : [];
    els.rawLogList.textContent = lines.join("\n") || "—";
    els.rawLogList.scrollTop = els.rawLogList.scrollHeight;
  }
}

function render(next) {
  const prev = state;
  const prevPhase = state?.phase;
  const prevDevice = state?.active_device?.id;
  state = next;
  prefs = next.preferences || prefs;

  const phase = next.phase;
  const signedIn = !!next.auth?.signed_in;
  const active = next.active_device;
  const devices = next.devices || [];
  const isLive = phase === "streaming" || phase === "controlling" || phase === "reconnecting";
  const isConnecting = phase === "connecting";
  const previewOnly = phase === "preview_only";
  const isSession = isLive || isConnecting || previewOnly;
  const isReconnecting = phase === "reconnecting";

  if ((prevDevice && prevDevice !== active?.id) || (!isSession && document.body.classList.contains("has-frames"))) {
    clearFrames();
  }

  const targetDevice = active || devices.find((d) => d.id === next.selected_device) || devices.find(isOnline) || devices[0];
  const onlineDevices = devices.filter(isOnline);
  const selectedOnline = isOnline(targetDevice) ? targetDevice : onlineDevices[0];
  const targetIsIos = targetDevice?.platform === "ios";
  const effectiveMic = targetIsIos ? "computer" : next.mic_source || prefs.mic || "computer";
  const micLabel = effectiveMic === "phone" ? t("phoneMic") : t("macMic");
  const voiceActive = !!next.voice_enabled && isLive && !isReconnecting;
  const errKind = next.error_kind || (phase === "error" || previewOnly ? classifyErrorClient(next.error || "") : null);
  const authExpired = phase === "error" && errKind === "auth_expired";
  const unpaid = signedIn && !next.auth?.is_paid;
  const taskThinking =
    !!next.current_instruction &&
    phase === "streaming" &&
    !voiceActive &&
    (next.actions || []).length === 0 &&
    Date.now() - instructionSentAt < 15000;

  document.body.classList.toggle("is-live", isLive);
  document.body.classList.toggle("is-connecting", isConnecting);
  document.body.classList.toggle("is-acting", phase === "controlling");
  document.body.classList.toggle("is-reconnecting", isReconnecting);
  document.body.classList.toggle("is-preview-only", previewOnly);

  // Toolbar device pill
  const pillName = active
    ? shortName(active.name)
    : targetDevice
      ? shortName(targetDevice.name)
      : devices.length > 1
        ? t("devicesCount", devices.length)
        : t("noDevice");
  els.devicePillLabel.textContent = pillName;
  els.devicePillIcon.innerHTML = `<use href="#${targetDevice?.platform === "ios" ? "i-apple" : targetDevice ? "i-android" : "i-phone"}" />`;
  let dotCls = "dot dot-idle";
  if (isLive) dotCls = "dot dot-live";
  else if (isConnecting || next.refreshing) dotCls = "dot dot-connecting";
  else if (previewOnly) dotCls = "dot dot-warning";
  else if (phase === "error") dotCls = "dot dot-error";
  else if (targetDevice && !isOnline(targetDevice)) dotCls = "dot dot-warning";
  else if (selectedOnline) dotCls = "dot dot-online";
  els.devicePillDot.className = dotCls;
  if (targetDevice) {
    els.devicePillConn.textContent = connectionLabel(targetDevice);
    els.devicePillConn.classList.remove("hidden");
  } else {
    els.devicePillConn.classList.add("hidden");
  }

  // Toolbar voice pill
  els.voiceStatusPill.classList.toggle("hidden", !voiceActive);
  els.voiceStatusLabel.textContent = `${t("listening")} · ${micLabel}`;

  // Notice banner
  updateNotice(next, isSession, signedIn);

  // Stage header & phone empty/overlay states
  els.stageDeviceName.textContent = targetDevice ? shortName(targetDevice.name) : t("phonePreview");
  els.stageDeviceDetail.textContent = targetDevice ? targetDevice.detail : t("notConnected");
  els.liveBadge.classList.toggle("hidden", !isLive && !previewOnly);
  els.liveBadge.classList.toggle("is-preview", previewOnly);
  els.liveBadgeText.textContent = previewOnly
    ? t("badgePreview")
    : isReconnecting
      ? "RECONNECTING"
      : phase === "controlling"
        ? "ACTING"
        : voiceActive
          ? "VOICE"
          : "LIVE";
  els.reconnectOverlay.classList.toggle("hidden", !isReconnecting);

  const tele = next.telemetry || {};
  const resW = tele.width || active?.width || targetDevice?.width || 0;
  const resH = tele.height || active?.height || targetDevice?.height || 0;
  els.captionResolution.textContent = resW && resH ? `${resW} × ${resH}` : "— × —";
  els.captionOrientation.textContent = resW > resH && resH > 0 ? t("landscape") : t("portrait");

  if (!isSession && !document.body.classList.contains("has-frames") && targetDevice?.width && targetDevice?.height) {
    frameRatio = (targetDevice.width + 14) / (targetDevice.height + 14);
    fitPhoneFrame();
  }

  if (phase === "signed_out") {
    els.screenTitle.textContent = t("screenSignedOutTitle");
    els.screenSub.textContent = t("screenSignedOutSub");
    els.screenLoader.classList.add("hidden");
  } else if (phase === "idle") {
    els.screenTitle.textContent = t("screenIdleTitle");
    els.screenSub.textContent = t("screenIdleSub");
    els.screenLoader.classList.add("hidden");
  } else if (phase === "device_found") {
    els.screenTitle.textContent = selectedOnline ? shortName(selectedOnline.name) : t("screenIdleTitle");
    els.screenSub.textContent = selectedOnline ? t("screenReadySub") : t("screenIdleSub");
    els.screenLoader.classList.add("hidden");
  } else if (isConnecting) {
    els.screenTitle.textContent = t("screenConnecting", shortName(active?.name));
    els.screenSub.textContent = t("screenConnectingSub");
    els.screenLoaderLabel.textContent = t("loaderStarting");
    els.screenLoader.classList.remove("hidden");
  } else if (previewOnly) {
    els.screenTitle.textContent = t("screenPreviewTitle");
    els.screenSub.textContent = t("screenPreviewSub");
    els.screenLoaderLabel.textContent = t("loaderPreview");
    els.screenLoader.classList.remove("hidden");
  } else if (phase === "error") {
    els.screenTitle.textContent = t("screenErrorTitle");
    els.screenSub.textContent = t("screenErrorSub");
    els.screenLoader.classList.add("hidden");
  }

  // Onboarding vs Live session panel
  els.onboardingPanel.classList.toggle("hidden", isSession);
  els.sessionPanel.classList.toggle("hidden", !isSession);

  // Account step
  els.stepAccountTitle.textContent = authExpired
    ? t("stepAccountExpired")
    : signedIn
      ? t("stepAccountSignedIn")
      : t("stepAccountSignedOut");
  els.stepAccountDesc.textContent = authExpired
    ? t("stepAccountExpiredDesc")
    : unpaid
      ? t("stepAccountUnpaidDesc")
      : signedIn
        ? t("stepAccountSignedInDesc")
        : t("stepAccountSignedOutDesc");
  els.stepAccountDesc.classList.toggle("always-show", unpaid || authExpired);
  els.accountCheck.classList.toggle("hidden", !signedIn || authExpired);
  els.authActions.classList.toggle("hidden", signedIn || authExpired);
  els.authErrorActions.classList.toggle("hidden", !authExpired);
  els.oauthWaiting.classList.toggle("hidden", !next.auth?.oauth_waiting);
  els.loginBtn.classList.toggle("hidden", !!next.auth?.oauth_waiting);
  els.codexBtn.classList.toggle("hidden", !next.auth?.codex_available || !!next.auth?.oauth_waiting);
  els.accountSummary.classList.toggle("hidden", !signedIn || authExpired);

  if (signedIn) {
    const email = next.auth.email || next.auth.account_id || "ChatGPT";
    const initial = (email[0] || "S").toUpperCase();
    const planText = formatPlan(next.auth.plan);
    els.accountEmail.textContent = email;
    els.accountInitial.textContent = initial;
    els.accountPlan.textContent = planText;
    els.accountPlan.classList.toggle("unpaid", unpaid);
    els.settingsAccount.classList.remove("hidden");
    els.settingsInitial.textContent = initial;
    els.settingsEmail.textContent = email;
    els.settingsExpiry.textContent = next.auth.expires_at || "";
    els.settingsPlan.textContent = planText;
    els.settingsPlan.classList.toggle("unpaid", unpaid);
  } else {
    els.settingsAccount.classList.add("hidden");
  }

  // Device & start steps
  if (authExpired) {
    els.onboardingTitle.textContent = t("onboardingTitleError");
    els.onboardingSubtitle.textContent = t("onboardingSubError");
    setStepState(els.stepAccount, "warning");
    setStepState(els.stepDevice, "dimmed");
    setStepState(els.stepStart, "dimmed");
    els.stepStartDesc.textContent = t("stepStartLocked");
  } else if (!signedIn) {
    els.onboardingTitle.textContent = t("onboardingTitleSignedOut");
    els.onboardingSubtitle.textContent = t("onboardingSubSignedOut");
    setStepState(els.stepAccount, "current");
    setStepState(els.stepDevice, "dimmed");
    setStepState(els.stepStart, "dimmed");
    els.stepStartDesc.textContent = t("stepStartLocked");
  } else if (!selectedOnline) {
    els.onboardingTitle.textContent = phase === "error" ? t("onboardingTitleError") : t("onboardingTitleIdle");
    els.onboardingSubtitle.textContent = phase === "error" ? t("onboardingSubError") : t("onboardingSubIdle");
    setStepState(els.stepAccount, unpaid ? "warning" : "done");
    setStepState(els.stepDevice, "current");
    setStepState(els.stepStart, "dimmed");
    els.stepStartDesc.textContent = t("stepStartNoDevice");
  } else {
    els.onboardingTitle.textContent = phase === "error" ? t("onboardingTitleError") : t("onboardingTitleReady");
    els.onboardingSubtitle.textContent = phase === "error" ? t("onboardingSubError") : t("onboardingSubReady");
    setStepState(els.stepAccount, unpaid ? "warning" : "done");
    setStepState(els.stepDevice, "done");
    setStepState(els.stepStart, "current");
    els.stepStartDesc.textContent = isConnecting
      ? t("screenConnectingSub")
      : phase === "error"
        ? t("stepStartReady", shortName(selectedOnline.name))
        : prefs.auto_connect !== false && onlineDevices.length === 1
          ? t("stepStartAuto")
          : t("stepStartReady", shortName(selectedOnline.name));
  }

  renderDeviceRows(els.deviceList, next, isSession, false);
  renderDeviceRows(els.popoverDeviceList, next, isSession, true);
  els.deviceEmptyTips.classList.toggle("hidden", devices.length > 0);
  els.refreshIcon.classList.toggle("is-spinning", !!next.refreshing);
  els.popoverRefreshBtn.querySelector(".icon").classList.toggle("is-spinning", !!next.refreshing);
  els.refreshDevicesBtn.disabled = !!next.refreshing;
  els.popoverRefreshBtn.disabled = !!next.refreshing;

  els.connectBtn.disabled = isConnecting || !signedIn || !selectedOnline || authExpired;
  els.connectLabel.textContent = isConnecting
    ? t("connecting")
    : phase === "error"
      ? t("retryConnection")
      : t("startSession");

  // Live session panel state & metrics
  let stateMode = "ready";
  let stateIcon = "i-check-circle";
  let stateTitle = t("stateConnected");
  let stateSub = t("stateConnectedSub");
  if (isConnecting) {
    stateMode = "connecting";
    stateIcon = "i-refresh";
    stateTitle = t("stateConnecting");
    stateSub = t("stateConnectingSub");
  } else if (isReconnecting) {
    stateMode = "reconnecting";
    stateIcon = "i-refresh";
    stateTitle = t("stateReconnecting");
    stateSub = t("stateReconnectingSub");
  } else if (previewOnly) {
    stateMode = "preview";
    stateIcon = "i-phone";
    stateTitle = t("statePreviewOnly");
    stateSub = t("statePreviewOnlySub");
  } else if (phase === "controlling") {
    stateMode = "acting";
    stateIcon = "i-tap";
    stateTitle = t("stateActing");
    stateSub = t("stateActingSub");
  } else if (voiceActive) {
    stateMode = "listening";
    stateIcon = "i-mic";
    stateTitle = t("stateListening");
    stateSub = t("stateListeningSub", micLabel);
  } else if (taskThinking) {
    stateMode = "thinking";
    stateIcon = "i-brain";
    stateTitle = t("stateThinking");
    stateSub = t("stateThinkingSub");
  }
  els.sessionStateCard.className = `session-state-card is-${stateMode}`;
  els.sessionStateIcon.innerHTML = isConnecting || isReconnecting
    ? '<span class="spinner"></span>'
    : iconUse(stateIcon, "icon");
  els.sessionStateTitle.textContent = stateTitle;
  els.sessionStateSub.textContent = stateSub;
  els.currentTask.classList.toggle("hidden", !next.current_instruction);
  els.currentTaskText.textContent = next.current_instruction || "";
  els.previewRetryRow.classList.toggle("hidden", !previewOnly);
  els.retryControlBtn.disabled = retryingControl;
  els.retryControlLabel.textContent = retryingControl ? t("retryingControl") : t("retryControl");

  els.metricRtt.textContent = tele.rtt_ms && tele.rtt_ms > 0 ? String(Math.round(tele.rtt_ms)) : "—";
  els.metricFps.textContent = isLive && !isReconnecting && tele.fps ? String(Math.max(0, Math.round(tele.fps))) : "—";
  els.metricBitrate.textContent = isLive && !isReconnecting && tele.bitrate_kbps > 0 ? (tele.bitrate_kbps / 1000).toFixed(1) : "—";
  els.metricRes.textContent = resW && resH ? `${resW}×${resH}` : "—";

  renderActivity(next, prev);

  // Composer
  const canType = phase === "streaming" || phase === "controlling";
  els.composer.classList.toggle("is-disabled", !isSession);
  els.prompt.disabled = !canType;
  els.prompt.placeholder = voiceActive
    ? t("promptVoice")
    : canType
      ? t("promptLive")
      : previewOnly
        ? t("promptPreviewOnly")
        : t("promptOffline");
  els.sendBtn.disabled = !canType || !els.prompt.value.trim();
  els.quickPrompts.classList.toggle("hidden", !canType || !!next.current_instruction || !!els.prompt.value.trim());

  els.voiceBtn.disabled = !isLive || isReconnecting;
  els.voiceBtn.classList.toggle("is-listening", voiceActive);
  els.voiceBtn.setAttribute("aria-pressed", String(voiceActive));
  els.voiceGroup.classList.toggle("is-listening", voiceActive);
  els.voiceBtn.title = voiceActive ? t("voiceOnTitle", micLabel) : t("voiceOffTitle", micLabel);
  els.voiceBtn.setAttribute("aria-label", els.voiceBtn.title);
  els.micSourceBtn.disabled = !isLive || targetIsIos;
  els.micSourceLabel.textContent = voiceActive ? `${t("listening")} · ${micLabel}` : micLabel;
  els.micSourceBtn.title = targetIsIos ? t("micIosHint") : t("switchMicTitle");
  els.stopBtn.classList.toggle("hidden", !isSession);

  // Settings values
  setSegment(els.themeSegment, uiPrefs.theme);
  setSegment(els.langSegment, uiPrefs.lang);
  setSegment(els.speedSegment, prefs.speed);
  setSegment(els.reasoningSegment, prefs.reasoning);
  setSegment(els.micSegment, effectiveMic);
  for (const btn of els.micSegment.querySelectorAll("button")) {
    const isPhoneBtn = btn.dataset.value === "phone";
    btn.disabled = isPhoneBtn && targetIsIos;
    btn.title = isPhoneBtn && targetIsIos ? t("micIosDisabled") : "";
  }
  els.micHint.textContent = targetIsIos
    ? t("micIosHint")
    : effectiveMic === "phone"
      ? t("micPhoneHint")
      : t("micComputerHint");
  els.autoconnect.checked = prefs.auto_connect !== false;
  els.speedHint.textContent = prefs.speed === "ultrafast" ? t("speedUltraHint") : t("speedDefaultHint");

  if (prevPhase && prevPhase !== "error" && phase === "error" && next.error) {
    showToast(next.error);
  }
}

function setSegment(container, value) {
  for (const btn of container.querySelectorAll("button")) {
    const active = btn.dataset.value === value;
    btn.classList.toggle("active", active);
    btn.setAttribute("aria-pressed", String(active));
  }
}

function autoGrowPrompt() {
  els.prompt.style.height = "auto";
  els.prompt.style.height = `${Math.min(els.prompt.scrollHeight, 116)}px`;
}

function togglePopover(which, force) {
  const target = which === "devices" ? els.devicePopover : els.settingsPopover;
  const trigger = which === "devices" ? els.deviceTrigger : els.settingsBtn;
  const other = which === "devices" ? els.settingsPopover : els.devicePopover;
  const otherTrigger = which === "devices" ? els.settingsBtn : els.deviceTrigger;
  const open = typeof force === "boolean" ? force : target.classList.contains("hidden");
  other.classList.add("hidden");
  otherTrigger.setAttribute("aria-expanded", "false");
  target.classList.toggle("hidden", !open);
  trigger.setAttribute("aria-expanded", String(open));
}

async function reconnect() {
  try {
    dismissedNoticeKey = null;
    await invoke("connect_device", { deviceId: state?.active_device?.id || state?.selected_device || null });
  } catch (err) {
    showToast(String(err));
  }
}

async function retryRemoteControl() {
  if (retryingControl) return;
  retryingControl = true;
  dismissedNoticeKey = null;
  els.retryControlBtn.disabled = true;
  els.retryControlLabel.textContent = t("retryingControl");
  els.noticeActionBtn.disabled = true;
  try {
    await invoke("connect_device", { deviceId: state?.active_device?.id || state?.selected_device || null });
  } catch (err) {
    showToast(String(err));
  } finally {
    retryingControl = false;
    els.retryControlBtn.disabled = false;
    els.retryControlLabel.textContent = t("retryControl");
    els.noticeActionBtn.disabled = false;
  }
}

async function refreshDevices() {
  try {
    if (state) render({ ...state, refreshing: true });
    await invoke("refresh_devices");
  } catch (err) {
    showToast(String(err));
  } finally {
    if (state?.refreshing) render({ ...state, refreshing: false });
  }
}

async function sendInstruction() {
  const text = els.prompt.value.trim();
  if (!text || els.prompt.disabled) return;
  try {
    await invoke("send_instruction", { text });
    els.prompt.value = "";
    autoGrowPrompt();
    els.sendBtn.disabled = true;
    els.quickPrompts.classList.add("hidden");
    if (mockMode) {
      mockState = { ...mockState, current_instruction: text };
      render(mockState);
    }
    showToast(t("sentToast"));
  } catch (err) {
    showToast(String(err));
  }
}

async function setMicSource(value) {
  if (!value || value === prefs.mic) return;
  const nextPrefs = { ...prefs, mic: value };
  try {
    await invoke("update_preferences", { prefs: nextPrefs });
    prefs = nextPrefs;
    if (state) render({ ...state, preferences: prefs, mic_source: value });
  } catch (err) {
    showToast(String(err));
    if (state) render(state);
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
els.reauthBtn.addEventListener("click", async () => {
  try {
    await invoke("start_oauth");
  } catch (err) {
    showToast(String(err));
  }
});

els.codexBtn.addEventListener("click", async () => {
  try {
    await invoke("import_codex");
    showToast(t("codexToast"));
  } catch (err) {
    showToast(String(err));
  }
});

els.connectBtn.addEventListener("click", reconnect);
els.retryControlBtn.addEventListener("click", retryRemoteControl);

els.stopBtn.addEventListener("click", async () => {
  try {
    await invoke("disconnect_device");
  } catch (err) {
    showToast(String(err));
  }
});

els.sendBtn.addEventListener("click", sendInstruction);
els.prompt.addEventListener("input", () => {
  autoGrowPrompt();
  const hasText = !!els.prompt.value.trim();
  els.sendBtn.disabled = els.prompt.disabled || !hasText;
  els.quickPrompts.classList.toggle("hidden", els.prompt.disabled || hasText || !!state?.current_instruction);
});
els.prompt.addEventListener("keydown", (e) => {
  if (e.key === "Enter" && !e.shiftKey && !e.isComposing) {
    e.preventDefault();
    sendInstruction();
  }
});

els.quickPrompts.addEventListener("click", (e) => {
  const chip = e.target.closest(".chip");
  if (!chip || els.prompt.disabled) return;
  els.prompt.value = chip.dataset.prompt || chip.textContent;
  autoGrowPrompt();
  els.prompt.focus();
  els.sendBtn.disabled = !els.prompt.value.trim();
  els.quickPrompts.classList.add("hidden");
});

els.voiceBtn.addEventListener("click", async () => {
  try {
    await invoke("set_voice", { enabled: !state?.voice_enabled });
  } catch (err) {
    showToast(String(err));
  }
});

els.voiceStatusPill.addEventListener("click", async () => {
  try {
    await invoke("set_voice", { enabled: false });
  } catch (err) {
    showToast(String(err));
  }
});

els.micSourceBtn.addEventListener("click", () => {
  const current = state?.mic_source || prefs.mic || "computer";
  setMicSource(current === "phone" ? "computer" : "phone");
});

els.deviceTrigger.addEventListener("click", (e) => {
  e.stopPropagation();
  togglePopover("devices");
});
els.settingsBtn.addEventListener("click", (e) => {
  e.stopPropagation();
  togglePopover("settings");
});
els.closeSettingsBtn.addEventListener("click", () => togglePopover("settings", false));
els.refreshDevicesBtn.addEventListener("click", refreshDevices);
els.popoverRefreshBtn.addEventListener("click", refreshDevices);

els.noticeActionBtn.addEventListener("click", async () => {
  if (!noticeActionHandler) return;
  try {
    await noticeActionHandler();
  } catch (err) {
    showToast(String(err));
  }
});
els.noticeDismissBtn.addEventListener("click", () => {
  dismissedNoticeKey = currentNoticeKey;
  els.noticeBanner.classList.add("hidden");
  document.body.classList.remove("has-notice");
});

document.addEventListener("click", (e) => {
  if (!els.settingsPopover.classList.contains("hidden") && !els.settingsPopover.contains(e.target) && !els.settingsBtn.contains(e.target)) {
    togglePopover("settings", false);
  }
  if (!els.devicePopover.classList.contains("hidden") && !els.devicePopover.contains(e.target) && !els.deviceTrigger.contains(e.target)) {
    togglePopover("devices", false);
  }
});

document.addEventListener("keydown", (e) => {
  const mod = e.metaKey || e.ctrlKey;
  if (mod && e.key === ",") {
    e.preventDefault();
    togglePopover("settings");
  } else if (mod && e.key === "/") {
    e.preventDefault();
    if (!els.prompt.disabled) els.prompt.focus();
  } else if (e.key === "Escape") {
    if (!els.settingsPopover.classList.contains("hidden")) {
      togglePopover("settings", false);
    } else if (!els.devicePopover.classList.contains("hidden")) {
      togglePopover("devices", false);
    } else if (state?.phase && ["streaming", "controlling", "connecting", "reconnecting", "preview_only"].includes(state.phase)) {
      invoke("disconnect_device");
    }
  }
});

els.themeSegment.addEventListener("click", (e) => {
  const value = e.target?.dataset?.value;
  if (!value) return;
  uiPrefs.theme = value;
  localStorage.setItem("skyphone.theme", value);
  applyTheme();
  setSegment(els.themeSegment, value);
});

els.langSegment.addEventListener("click", (e) => {
  const value = e.target?.dataset?.value;
  if (!value) return;
  uiPrefs.lang = value;
  localStorage.setItem("skyphone.lang", value);
  applyStaticLocale();
  if (state) render(state);
});

els.speedSegment.addEventListener("click", (e) => {
  const value = e.target?.dataset?.value;
  if (!value) return;
  prefs = { ...prefs, speed: value };
  invoke("update_preferences", { prefs });
  if (state) render({ ...state, preferences: prefs });
});

els.reasoningSegment.addEventListener("click", (e) => {
  const value = e.target?.dataset?.value;
  if (!value) return;
  prefs = { ...prefs, reasoning: value };
  invoke("update_preferences", { prefs });
  if (state) render({ ...state, preferences: prefs });
});

els.micSegment.addEventListener("click", (e) => {
  const value = e.target?.dataset?.value;
  if (value) setMicSource(value);
});

els.autoconnect.addEventListener("change", () => {
  prefs = { ...prefs, auto_connect: els.autoconnect.checked };
  invoke("update_preferences", { prefs });
  if (state) render({ ...state, preferences: prefs });
});

els.logoutBtn.addEventListener("click", async () => {
  togglePopover("settings", false);
  try {
    await invoke("logout");
  } catch (err) {
    showToast(String(err));
  }
});

// Realistic warm-paper mock phone screen for headless UI verification
function mockPhoneSvg(landscape = false) {
  if (landscape) {
    return `<svg xmlns="http://www.w3.org/2000/svg" width="1006" height="480" viewBox="0 0 1006 480">
      <defs>
        <linearGradient id="lbg" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0%" stop-color="#efe9dc"/>
          <stop offset="100%" stop-color="#d6e7df"/>
        </linearGradient>
      </defs>
      <rect width="1006" height="480" fill="url(#lbg)"/>
      <rect x="36" y="28" width="934" height="424" rx="24" fill="#ffffff" fill-opacity="0.82" stroke="#1d1c19" stroke-opacity="0.08"/>
      <rect x="64" y="56" width="540" height="368" rx="18" fill="#0f766e"/>
      <circle cx="334" cy="240" r="52" fill="#ffffff" fill-opacity="0.18"/>
      <path d="M320 214l42 26-42 26z" fill="#ffffff"/>
      <text x="636" y="108" fill="#706d64" font-family="-apple-system,sans-serif" font-size="16" font-weight="600">NOW PLAYING</text>
      <text x="636" y="152" fill="#1d1c19" font-family="-apple-system,sans-serif" font-size="30" font-weight="700">Porcelain &amp; Celadon</text>
      <text x="636" y="186" fill="#55534c" font-family="-apple-system,sans-serif" font-size="18">Landscape orientation · 1006 × 480</text>
      <rect x="636" y="238" width="290" height="6" rx="3" fill="#e8e4db"/>
      <rect x="636" y="238" width="168" height="6" rx="3" fill="#0f766e"/>
      <text x="636" y="274" fill="#706d64" font-family="-apple-system,sans-serif" font-size="14">02:14</text>
      <text x="880" y="274" fill="#706d64" font-family="-apple-system,sans-serif" font-size="14">04:02</text>
      <rect x="470" y="466" width="66" height="5" rx="2.5" fill="#1d1c19" fill-opacity="0.5"/>
    </svg>`;
  }
  return `<svg xmlns="http://www.w3.org/2000/svg" width="480" height="1006" viewBox="0 0 480 1006">
    <defs>
      <linearGradient id="pbg" x1="0" y1="0" x2="0.8" y2="1">
        <stop offset="0%" stop-color="#f4f1e8"/>
        <stop offset="55%" stop-color="#e7efe9"/>
        <stop offset="100%" stop-color="#d5e6de"/>
      </linearGradient>
      <linearGradient id="wg" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="#0f766e"/>
        <stop offset="100%" stop-color="#149688"/>
      </linearGradient>
    </defs>
    <rect width="480" height="1006" fill="url(#pbg)"/>
    <circle cx="420" cy="180" r="180" fill="#ffffff" fill-opacity="0.42"/>
    <circle cx="60" cy="760" r="220" fill="#0f766e" fill-opacity="0.06"/>
    <text x="44" y="46" fill="#1d1c19" font-family="-apple-system,sans-serif" font-size="21" font-weight="700">09:41</text>
    <g fill="#1d1c19" opacity="0.85">
      <rect x="362" y="28" width="24" height="12" rx="3"/>
      <rect x="394" y="25" width="36" height="18" rx="5" fill="none" stroke="#1d1c19" stroke-width="2"/>
      <rect x="398" y="29" width="24" height="10" rx="2"/>
    </g>
    <text x="40" y="142" fill="#55534c" font-family="-apple-system,sans-serif" font-size="22" font-weight="500">Monday, December 21</text>
    <text x="36" y="236" fill="#1d1c19" font-family="-apple-system,sans-serif" font-size="96" font-weight="300" letter-spacing="-3">09:41</text>

    <rect x="32" y="284" width="416" height="124" rx="28" fill="url(#wg)"/>
    <circle cx="80" cy="336" r="20" fill="#ffffff" fill-opacity="0.2"/>
    <path d="M80 324c.5 5.8 4.2 9.5 10 10-5.8.5-9.5 4.2-10 10-.5-5.8-4.2-9.5-10-10 5.8-.5 9.5-4.2 10-10z" fill="#ffffff"/>
    <text x="114" y="334" fill="#ffffff" font-family="-apple-system,sans-serif" font-size="20" font-weight="600">Skydive is ready</text>
    <text x="114" y="364" fill="#e3f1ed" font-family="-apple-system,sans-serif" font-size="16">Tap, swipe, and type with a sentence</text>
    <rect x="56" y="386" width="132" height="5" rx="2.5" fill="#ffffff" fill-opacity="0.55"/>

    <g font-family="-apple-system,sans-serif" font-size="15" fill="#1d1c19" text-anchor="middle">
      <rect x="46" y="462" width="76" height="76" rx="19" fill="#22c55e"/>
      <path d="M68 490 h28 a8 8 0 0 1 0 16 h-16 l-10 8 v-8 h-2 a8 8 0 0 1 0-16z" fill="#fff"/>
      <text x="84" y="564">WeChat</text>

      <rect x="150" y="462" width="76" height="76" rx="19" fill="#1d1c19"/>
      <circle cx="188" cy="500" r="17" fill="none" stroke="#fff" stroke-width="3.5"/>
      <path d="M188 489v11l7 5" stroke="#fff" stroke-width="3.5" stroke-linecap="round" fill="none"/>
      <text x="188" y="564">Clock</text>

      <rect x="254" y="462" width="76" height="76" rx="19" fill="#e8e4db"/>
      <circle cx="292" cy="500" r="15" fill="none" stroke="#55534c" stroke-width="5" stroke-dasharray="7 4"/>
      <text x="292" y="564">Settings</text>

      <rect x="358" y="462" width="76" height="76" rx="19" fill="#f5b942"/>
      <rect x="374" y="488" width="44" height="28" rx="6" fill="none" stroke="#fff" stroke-width="3.5"/>
      <circle cx="396" cy="502" r="7" fill="#fff"/>
      <text x="396" y="564">Camera</text>

      <rect x="46" y="602" width="76" height="76" rx="19" fill="#e76f51"/>
      <circle cx="84" cy="640" r="16" fill="none" stroke="#fff" stroke-width="3.5"/>
      <text x="84" y="704">Photos</text>

      <rect x="150" y="602" width="76" height="76" rx="19" fill="#ffffff"/>
      <path d="M174 646l14-28 14 28z" fill="#e76f51"/>
      <text x="188" y="704">Music</text>

      <rect x="254" y="602" width="76" height="76" rx="19" fill="#ffffff"/>
      <path d="M272 634h40M272 646h28" stroke="#0f766e" stroke-width="4" stroke-linecap="round"/>
      <text x="292" y="704">Notes</text>

      <rect x="358" y="602" width="76" height="76" rx="19" fill="#ffffff"/>
      <circle cx="396" cy="640" r="16" fill="#0f766e" fill-opacity="0.85"/>
      <text x="396" y="704">Maps</text>
    </g>

    <rect x="40" y="874" width="400" height="92" rx="28" fill="#ffffff" fill-opacity="0.72"/>
    <circle cx="102" cy="920" r="24" fill="#22c55e"/>
    <circle cx="188" cy="920" r="24" fill="#0f766e"/>
    <circle cx="274" cy="920" r="24" fill="#f5b942"/>
    <circle cx="360" cy="920" r="24" fill="#e76f51"/>
    <rect x="180" y="986" width="120" height="5" rx="2.5" fill="#1d1c19" fill-opacity="0.55"/>
  </svg>`;
}

async function drawMockScreen(landscape = false) {
  const svg = mockPhoneSvg(landscape);
  const img = new Image();
  img.src = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(svg);
  await new Promise((resolve, reject) => {
    img.onload = resolve;
    img.onerror = reject;
  });
  const w = landscape ? 1006 : 480;
  const h = landscape ? 480 : 1006;
  els.canvas.width = w;
  els.canvas.height = h;
  frameRatio = (w + 14) / (h + 14);
  fitPhoneFrame();
  ctx.drawImage(img, 0, 0);
  document.body.classList.add("has-frames");
}

let mockState = null;

function baseMockAuth(signedIn = true, plan = "Pro") {
  return {
    signed_in: signedIn,
    email: signedIn ? "alex@skyphone.dev" : null,
    account_id: signedIn ? "acct-demo" : null,
    plan,
    is_paid: plan !== "Free",
    codex_available: true,
    oauth_waiting: false,
    expires_at: signedIn ? "Renews automatically" : null,
  };
}

const MOCK_ANDROID = {
  id: "cd198c0",
  platform: "android",
  name: "PHY110",
  detail: "Android 15 · USB",
  is_simulator: false,
  width: 480,
  height: 1006,
  status: "online",
  connection: "usb",
};

function buildMockScenario(mode) {
  const base = {
    phase: "signed_out",
    auth: baseMockAuth(false),
    devices: [],
    selected_device: null,
    active_device: null,
    telemetry: {},
    voice_enabled: false,
    preferences: { speed: "default", reasoning: "low", auto_connect: true, mic: "computer" },
    mic_source: "computer",
    mic_label: "Computer mic",
    last_action: null,
    actions: [],
    activity_log: [],
    current_instruction: null,
    error: null,
    error_kind: null,
    refreshing: false,
  };
  if (mode === "signed_out") return base;
  if (mode === "waiting") {
    base.auth = { ...baseMockAuth(false), oauth_waiting: true };
    return base;
  }
  base.auth = baseMockAuth(true, mode === "error_plan" ? "Free" : "Pro");
  if (mode === "idle") {
    base.phase = "idle";
    return base;
  }
  if (mode === "devices") {
    base.phase = "device_found";
    base.devices = [
      MOCK_ANDROID,
      {
        id: "R58M-unauth",
        platform: "android",
        name: "Pixel 9 Pro",
        detail: "USB debugging not authorized · USB",
        is_simulator: false,
        width: 0,
        height: 0,
        status: "unauthorized",
        connection: "usb",
      },
      {
        id: "ios-sim-1",
        platform: "ios",
        name: "iPhone 16 Pro",
        detail: "iOS 18.2 · Simulator",
        is_simulator: true,
        width: 393,
        height: 852,
        status: "online",
        connection: "simulator",
      },
    ];
    base.selected_device = "cd198c0";
    return base;
  }
  if (mode === "error_401") {
    base.phase = "error";
    base.error_kind = "auth_expired";
    base.error = "Your ChatGPT session expired. Please sign in again.";
    return base;
  }
  if (mode === "error_403" || mode === "error_plan") {
    base.phase = "error";
    base.devices = [MOCK_ANDROID];
    base.selected_device = MOCK_ANDROID.id;
    if (mode === "error_plan") {
      base.error_kind = "plan_required";
      base.error = "Live Skydive control requires an active paid ChatGPT subscription (Plus, Pro, or ProMax) (received HTTP 403).";
    } else {
      base.error_kind = "access_denied";
      base.error = "Skydive denied remote control. (HTTP 403)";
    }
    return base;
  }
  if (mode === "preview_only" || mode === "preview_only_waiting" || mode === "preview_region") {
    base.phase = "preview_only";
    base.devices = [MOCK_ANDROID];
    base.selected_device = MOCK_ANDROID.id;
    base.active_device = MOCK_ANDROID;
    base.error_kind = "access_denied";
    base.error =
      mode === "preview_region"
        ? "Skydive is unavailable in this region. (HTTP 403)"
        : "Skydive denied remote control. (HTTP 403)";
    base.activity_log = [
      "Connecting to PHY110 (Android 15 · USB)…",
      `Local preview only · ${base.error}`,
    ];
    return base;
  }
  if (mode === "preview_retry") {
    base.phase = "connecting";
    base.devices = [MOCK_ANDROID];
    base.selected_device = MOCK_ANDROID.id;
    base.active_device = MOCK_ANDROID;
    base.activity_log = [
      "Connecting to PHY110 (Android 15 · USB)…",
      "Local preview only · Skydive denied remote control. (HTTP 403)",
      "Retrying Skydive remote control…",
    ];
    return base;
  }
  if (mode === "connecting") {
    base.phase = "connecting";
    base.devices = [MOCK_ANDROID];
    base.selected_device = MOCK_ANDROID.id;
    base.active_device = MOCK_ANDROID;
    base.activity_log = ["Connecting to PHY110 (Android 15 · USB)…"];
    return base;
  }

  const landscape = mode === "landscape";
  const activeDev = landscape
    ? { ...MOCK_ANDROID, width: 1006, height: 480 }
    : MOCK_ANDROID;
  base.phase = mode === "acting" ? "controlling" : mode === "reconnecting" ? "reconnecting" : "streaming";
  base.devices = [MOCK_ANDROID];
  base.selected_device = MOCK_ANDROID.id;
  base.active_device = activeDev;
  base.telemetry = {
    fps: 24,
    bitrate_kbps: 4000,
    rtt_ms: 38,
    width: activeDev.width,
    height: activeDev.height,
    actions_executed: 4,
    frames_received: 412,
  };
  base.activity_log = [
    "Connecting to PHY110 (Android 15 · USB)…",
    "Live stream connected",
    ...(mode === "acting"
      ? [
          "instruction · Open WeChat and send good morning to Mom",
          "launch_app · succeeded",
          "wait · succeeded",
          "tap_text · succeeded",
          "text · succeeded",
        ]
      : []),
    ...(mode === "reconnecting" ? ["Stream interrupted · reconnecting…"] : []),
  ];
  const zh = uiPrefs.lang === "zh";
  if (mode === "thinking") {
    base.current_instruction = zh ? "打开设置并开启深色模式" : "Open Settings and turn on Dark mode";
    base.activity_log.push(`instruction · ${base.current_instruction}`);
  }
  if (mode === "acting") {
    const now = Date.now();
    base.current_instruction = zh ? "打开微信，给妈妈发一条早安问候" : "Open WeChat and send good morning to Mom";
    base.actions = [
      { id: "a1", kind: "launch_app", raw_type: "computer.launch_app", status: "succeeded", timestamp_ms: now - 4200 },
      { id: "a2", kind: "wait", raw_type: "computer.wait", status: "succeeded", timestamp_ms: now - 3100 },
      { id: "a3", kind: "tap_text", raw_type: "computer.tap_text", status: "succeeded", timestamp_ms: now - 1600 },
      { id: "a4", kind: "text", raw_type: "computer.text", status: "succeeded", timestamp_ms: now - 400 },
    ];
  }
  if (mode === "voice") {
    base.voice_enabled = true;
  }
  return base;
}

async function mockInvoke(cmd, args) {
  if (cmd === "get_state") return mockState;
  if (cmd === "send_instruction") {
    mockState = { ...mockState, phase: "controlling", current_instruction: args.text };
    render(mockState);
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
  if (cmd === "refresh_devices") {
    await new Promise((r) => setTimeout(r, 150));
    mockState = { ...mockState, refreshing: false };
    render(mockState);
    return null;
  }
  if (cmd === "disconnect_device") {
    mockState = buildMockScenario("devices");
    clearFrames();
    render(mockState);
    return null;
  }
  if (cmd === "connect_device") {
    if (mockState?.phase === "preview_only") {
      mockState = {
        ...mockState,
        phase: "connecting",
        error: null,
        error_kind: null,
        activity_log: [...(mockState.activity_log || []), "Retrying Skydive remote control…"],
      };
      render(mockState);
      return null;
    }
    mockState = buildMockScenario("connecting");
    clearFrames();
    render(mockState);
    return null;
  }
  if (cmd === "logout") {
    mockState = buildMockScenario("signed_out");
    clearFrames();
    render(mockState);
    return null;
  }
  if (cmd === "start_oauth") {
    mockState = { ...mockState, auth: { ...mockState.auth, oauth_waiting: true } };
    render(mockState);
    return null;
  }
  if (cmd === "cancel_oauth") {
    mockState = { ...mockState, auth: { ...mockState.auth, oauth_waiting: false } };
    render(mockState);
    return null;
  }
  return null;
}

async function init() {
  applyTheme();
  applyStaticLocale();
  fitPhoneFrame();

  if (mockMode) {
    mockState = buildMockScenario(mockMode);
    if (mockState.current_instruction) {
      lastInstructionSeen = mockState.current_instruction;
      instructionSentAt = mockMode === "thinking" ? Date.now() - 1500 : Date.now() - 5000;
    }
    render(mockState);
    if (["connected", "acting", "voice", "reconnecting", "thinking", "preview_only", "preview_region", "preview_retry"].includes(mockMode)) {
      await drawMockScreen(false);
    } else if (mockMode === "landscape") {
      await drawMockScreen(true);
    }
    if (params.get("panel") === "settings") togglePopover("settings", true);
    if (params.get("panel") === "devices") togglePopover("devices", true);
    if (params.get("logs") === "open") $("log-drawer").open = true;
    return;
  }

  const { core, event } = window.__TAURI__;
  await event.listen("skyphone://state", (e) => render(e.payload));
  render(await core.invoke("get_state"));
  const channel = new core.Channel();
  channel.onmessage = (buf) => drawJpegBuffer(buf);
  await core.invoke("subscribe_frames", { channel });
}

init().catch((err) => {
  console.error(err);
  showToast("Failed to initialize skyphone UI");
});
