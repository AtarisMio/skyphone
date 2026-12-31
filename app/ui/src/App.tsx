import * as React from "react";
import { toast } from "sonner";
import { ApkDrop } from "@/components/apk-drop";
import { Composer } from "@/components/composer";
import { NoticeBanner } from "@/components/notice-banner";
import { OnboardingFlow } from "@/components/onboarding/onboarding-flow";
import { OnboardingPanel } from "@/components/onboarding-panel";
import { PrivacyScreen } from "@/components/private-input";
import { privacyTarget, recordingControls, stopCommand, tapTarget } from "@/lib/preview-input";
import { PhoneStage } from "@/components/phone-stage";
import { RecordingControls } from "@/components/recording-controls";
import { SessionPanel } from "@/components/session-panel";
import { SettingsDialog } from "@/components/settings-dialog";
import { Toolbar } from "@/components/toolbar";
import { Skeleton } from "@/components/ui/skeleton";
import { Toaster } from "@/components/ui/sonner";
import { TooltipProvider } from "@/components/ui/tooltip";
import { createBridge } from "@/lib/bridge";
import { localizeError, translate } from "@/lib/i18n";
import { PreviewRenderer } from "@/lib/preview-renderer";
import type { DesktopState, NoticeView, Preferences } from "@/lib/types";
import { cn } from "@/lib/utils";

function resolveDark(theme: string): boolean {
  if (theme === "dark") return true;
  if (theme === "light") return false;
  return window.matchMedia?.("(prefers-color-scheme: dark)").matches ?? false;
}

export function App() {
  const bridge = React.useMemo(() => createBridge(), []);
  const params = React.useMemo(() => new URLSearchParams(window.location.search), []);
  const [state, setState] = React.useState<DesktopState | null>(null);
  const [fatalError, setFatalError] = React.useState<string | null>(null);
  const [settingsOpen, setSettingsOpen] = React.useState(params.get("panel") === "settings");
  const [langMenuOpen, setLangMenuOpen] = React.useState(params.get("langmenu") === "open");
  const [guideSession, setGuideSession] = React.useState(0);
  const [guideDismissed, setGuideDismissed] = React.useState(false);
  const [guideInitialStep, setGuideInitialStep] = React.useState<number | undefined>(() => {
    const raw = params.get("guide");
    return raw === "1" || raw === "2" || raw === "3" ? Number(raw) - 1 : undefined;
  });
  const introFreeze = React.useMemo(() => {
    const raw = params.get("introFreeze");
    if (raw === null) return null;
    const value = Number(raw);
    return Number.isFinite(value) ? Math.max(0, Math.min(1, value)) : null;
  }, [params]);
  const [dismissedNoticeKey, setDismissedNoticeKey] = React.useState<string | null>(null);
  const [systemDark, setSystemDark] = React.useState(() => resolveDark("system"));
  const [frameInfo, setFrameInfo] = React.useState({ hasFrames: false, width: 480, height: 1056 });
  const [tapPulse, setTapPulse] = React.useState(0);
  const canvasRef = React.useRef<HTMLCanvasElement>(null);
  const rendererRef = React.useRef<PreviewRenderer | null>(null);
  const attachCanvas = React.useCallback((el: HTMLCanvasElement | null) => {
    canvasRef.current = el;
    rendererRef.current?.attach(el);
  }, []);
  const inputRef = React.useRef<HTMLTextAreaElement>(null);
  const stateRef = React.useRef<DesktopState | null>(null);
  const prevPhaseRef = React.useRef<string | null>(null);
  const prevActionIdRef = React.useRef<string | null>(null);

  const isMac = React.useMemo(
    () => /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent),
    [],
  );

  React.useEffect(() => {
    const mq = window.matchMedia?.("(prefers-color-scheme: dark)");
    if (!mq) return;
    const handler = (e: MediaQueryListEvent) => setSystemDark(e.matches);
    mq.addEventListener("change", handler);
    return () => mq.removeEventListener("change", handler);
  }, []);

  React.useEffect(() => {
    const renderer = new PreviewRenderer((info) => setFrameInfo(info));
    rendererRef.current = renderer;
    renderer.attach(canvasRef.current);
    return () => renderer.destroy();
  }, []);

  const applyState = React.useCallback((next: DesktopState) => {
    const prev = stateRef.current;
    stateRef.current = next;
    setState(next);
    if (next.snapshot.private_input) {
      if (!prev?.snapshot.private_input) {
        inputRef.current?.blur();
        rendererRef.current?.syncDevice(null, false);
        rendererRef.current?.clear();
        setSettingsOpen(false);
        setLangMenuOpen(false);
        toast.dismiss();
      }
      return;
    }
    if (!prev && next.view.is_live && next.view.settings.speed === "ultrafast" &&
      next.view.settings.ai?.provider !== "omlx") {
      toast.info(next.view.settings.speed_hint);
    }
    if (next.snapshot.recording?.phase === "saved" && prev?.snapshot.recording?.phase !== "saved") {
      toast.success(translate(next.i18n, "recording.saved"), { description: next.snapshot.recording.name });
    }
    if (prev?.view.notice?.key !== next.view.notice?.key) setDismissedNoticeKey(null);

    rendererRef.current?.syncDevice(
      next.snapshot.active_device?.id ?? null,
      next.view.has_active_device,
    );

    if (
      prevPhaseRef.current &&
      prevPhaseRef.current !== "error" &&
      next.view.phase === "error" &&
      next.snapshot.error &&
      next.view.notice?.action_command !== "use_default"
    ) {
      toast.error(localizeError(next.snapshot.error, next.i18n));
    }
    prevPhaseRef.current = next.view.phase;

    const newestAction = next.view.session.timeline.find(
      (item) =>
        item.item_kind === "action" &&
        ["click", "tap_text", "long_press"].includes(item.action_kind ?? ""),
    );
    if (newestAction && newestAction.id !== prevActionIdRef.current) {
      prevActionIdRef.current = newestAction.id;
      if (prev) setTapPulse((n) => n + 1);
    }
  }, []);

  React.useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    (async () => {
      try {
        unlisten = await bridge.onState((next) => {
          if (!disposed) applyState(next);
        });
        const initial = await bridge.getState();
        if (disposed) return;
        applyState(initial);
        await bridge.subscribeFrames((bytes) => {
          if (!stateRef.current?.snapshot.private_input) rendererRef.current?.push(bytes);
        });
      } catch (err) {
        console.error(err);
        if (!disposed) setFatalError(String(err));
      }
    })();
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [bridge, applyState]);

  const themePref = state?.view.settings.theme ?? params.get("theme") ?? "light";
  const isDark = themePref === "system" ? systemDark : themePref === "dark";
  const showGuide = Boolean(
    state &&
      !guideDismissed &&
      (!state.snapshot.preferences.onboarding_completed ||
        guideSession > 0 ||
        params.get("guide") !== null ||
        introFreeze !== null),
  );

  React.useEffect(() => {
    const root = document.documentElement;
    root.dataset.theme = isDark ? "dark" : "light";
    root.classList.toggle("dark", isDark);
    root.classList.toggle("light", !isDark);
    document.body.classList.toggle("is-macos", isMac);
  }, [isDark, isMac]);

  React.useEffect(() => {
    if (state?.i18n.bcp47) {
      document.documentElement.lang = state.i18n.bcp47;
    }
  }, [state?.i18n.bcp47]);

  const runCommand = React.useCallback(
    async <T,>(command: string, args: Record<string, unknown> = {}): Promise<T | undefined> => {
      try {
        return await bridge.invoke<T>(command, args);
      } catch (err) {
        const bundle = stateRef.current?.i18n;
        toast.error(bundle ? localizeError(err, bundle) : String(err));
        return undefined;
      }
    },
    [bridge],
  );

  const handleSetLocale = React.useCallback(
    async (locale: string | null) => {
      const next = await runCommand<DesktopState>("set_locale", { locale });
      if (next) applyState(next);
    },
    [runCommand, applyState],
  );

  const handleSetTheme = React.useCallback(
    async (theme: string) => {
      const next = await runCommand<DesktopState>("set_theme", { theme });
      if (next) applyState(next);
    },
    [runCommand, applyState],
  );

  const handleUpdatePreferences = React.useCallback(
    async (patch: Partial<Preferences>) => {
      const current = stateRef.current?.snapshot.preferences;
      if (!current) return;
      const prefs = { ...current, ...patch };
      const next = await runCommand<DesktopState>("update_preferences", { prefs });
      if (next) applyState(next);
    },
    [runCommand, applyState],
  );

  const handleRefreshDevices = React.useCallback(async () => {
    await runCommand("refresh_devices");
  }, [runCommand]);

  const handleConnectDevice = React.useCallback(async () => {
    const current = stateRef.current;
    setDismissedNoticeKey(null);
    await runCommand("connect_device", {
      deviceId: current?.snapshot.active_device?.id ?? current?.snapshot.selected_device ?? null,
    });
  }, [runCommand]);

  const handleStartAction = React.useCallback(() => {
    if (stateRef.current?.view.onboarding.start_action === "start_oauth") {
      void runCommand("start_oauth");
    } else {
      void handleConnectDevice();
    }
  }, [runCommand, handleConnectDevice]);

  const handleNoticeAction = React.useCallback(
    (command: NonNullable<NoticeView["action_command"]>) => {
      if (command === "start_oauth") void runCommand("start_oauth");
      else if (command === "logout") void runCommand("logout");
      else if (command === "refresh_devices") void handleRefreshDevices();
      else if (command === "use_default") void handleUpdatePreferences({ speed: "default" });
      else if (command === "retry_session") void handleConnectDevice();
    },
    [runCommand, handleRefreshDevices, handleConnectDevice, handleUpdatePreferences],
  );

  const handleCompleteGuide = React.useCallback(async () => {
    setGuideDismissed(true);
    setGuideInitialStep(undefined);
    const next = await runCommand<DesktopState>("set_onboarding_completed", { completed: true });
    if (next) applyState(next);
  }, [runCommand, applyState]);

  const handleReplayGuide = React.useCallback(() => {
    setSettingsOpen(false);
    setGuideInitialStep(undefined);
    setGuideDismissed(false);
    setGuideSession((n) => n + 1);
  }, []);

  React.useEffect(() => {
    if (showGuide) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (stateRef.current?.snapshot.private_input) return;
      const mod = e.metaKey || e.ctrlKey;
      if (mod && e.key === ",") {
        e.preventDefault();
        setSettingsOpen((open) => !open);
      } else if (mod && e.key === "/") {
        e.preventDefault();
        if (stateRef.current?.view.composer.can_type) inputRef.current?.focus();
      } else if (e.key === "Escape" && !settingsOpen && !e.defaultPrevented &&
        !e.isComposing && e.keyCode !== 229 && !e.repeat) {
        const current = stateRef.current;
        if (current?.view.is_session) {
          void runCommand(stopCommand(current.snapshot, current.view.settings.ai_busy));
        }
      }
    };
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, [runCommand, settingsOpen, showGuide]);

  if (!state) {
    return (
      <div className="flex h-full flex-col bg-background">
        <div className="h-12 border-b border-border" />
        <div className="grid flex-1 grid-cols-[minmax(0,1fr)_340px] gap-4 p-4">
          <div className="flex items-center justify-center rounded-2xl border border-border bg-secondary/40">
            <Skeleton className="h-[440px] w-[212px] rounded-[36px]" />
          </div>
          <div className="space-y-3 rounded-2xl border border-border p-4">
            <Skeleton className="h-6 w-40" />
            <Skeleton className="h-24 w-full" />
            <Skeleton className="h-24 w-full" />
            <Skeleton className="h-20 w-full" />
          </div>
        </div>
        {fatalError && (
          <div className="px-6 pb-4 text-center text-[12px] text-danger">{fatalError}</div>
        )}
      </div>
    );
  }

  if (state.snapshot.private_input) {
    return (
      <>
        <PrivacyScreen
          phase={state.snapshot.private_input}
          i18n={state.i18n}
          onEnter={() => void runCommand("input_password")}
          onExit={() => void runCommand("exit_privacy")}
        />
        <Toaster theme={isDark ? "dark" : "light"} />
      </>
    );
  }

  const privateId = isMac && !bridge.isMock ? privacyTarget(state.snapshot) : null;
  const recorder = isMac && !bridge.isMock ? recordingControls(state.snapshot, frameInfo.hasFrames) : null;
  return (
    <TooltipProvider delayDuration={350}>
      <div
        className={cn(
          "flex h-full flex-col bg-background text-foreground transition-colors duration-200",
          isMac && "rounded-xl",
        )}
      >
        <Toolbar
          state={state}
          isMac={isMac}
          showModels={isMac && !bridge.isMock}
          settingsOpen={settingsOpen}
          langMenuOpen={langMenuOpen}
          onLangMenuOpenChange={setLangMenuOpen}
          onOpenSettings={() => setSettingsOpen(true)}
          onSelectDevice={(id) => void runCommand("select_device", { deviceId: id })}
          onRefreshDevices={() => void handleRefreshDevices()}
          onMuteVoice={() => void runCommand("set_voice", { enabled: false })}
          onSetLocale={(loc) => void handleSetLocale(loc)}
          onSetTheme={(theme) => void handleSetTheme(theme)}
        />

        <NoticeBanner
          state={state}
          dismissedKey={dismissedNoticeKey}
          onDismiss={setDismissedNoticeKey}
          onAction={handleNoticeAction}
        />

        <main
          id="workspace"
          className="grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_352px] gap-3.5 px-4 pb-1.5 pt-3 max-[1040px]:grid-cols-[minmax(0,1fr)_316px] max-[1040px]:gap-3 max-[1040px]:px-3"
        >
          <PhoneStage
            state={state}
            bridge={bridge}
            canvasRef={attachCanvas}
            frameSize={{ width: frameInfo.width, height: frameInfo.height }}
            hasFrames={frameInfo.hasFrames}
            tapPulse={tapPulse}
            recordingControls={recorder && (
              <RecordingControls {...recorder} i18n={state.i18n} onCommand={runCommand} />
            )}
            onPrivateInput={privateId
              ? () => void runCommand("enter_privacy", { deviceId: privateId })
              : undefined}
          />

          <aside className="flex min-h-0 min-w-0 flex-col overflow-hidden rounded-2xl border border-border bg-card shadow-[var(--shadow-card)]">
            {state.view.is_session ? (
              <SessionPanel
                state={state}
                onPreviewAction={handleNoticeAction}
                onCommand={runCommand}
                canConfirm={!!tapTarget(state.snapshot, frameInfo.hasFrames)}
              />
            ) : (
              <OnboardingPanel
                state={state}
                onStartOAuth={() => void runCommand("start_oauth")}
                onCancelOAuth={() => void runCommand("cancel_oauth")}
                onImportCodex={async () => {
                  const res = await runCommand("import_codex");
                  if (res !== undefined) toast.success(translate(state.i18n, "toast.codexImported"));
                }}
                onRefreshDevices={() => void handleRefreshDevices()}
                onSelectDevice={(id) => void runCommand("select_device", { deviceId: id })}
                onPreview={() => void handleConnectDevice()}
                onStartAction={handleStartAction}
                onUseDefault={() => void handleUpdatePreferences({ speed: "default" })}
              />
            )}
          </aside>
        </main>

        <Composer
          state={state}
          isMac={isMac}
          inputRef={inputRef}
          onRequestAuth={() => void runCommand("start_oauth")}
          onSend={async (text) => {
            const res = await runCommand("send_instruction", { text });
            if (res !== undefined || bridge.isMock) {
              if (state.view.settings.ai?.provider !== "omlx") {
                toast.success(translate(state.i18n, "toast.sent"));
              }
              return true;
            }
            return false;
          }}
          onToggleVoice={() =>
            void runCommand("set_voice", { enabled: !state.snapshot.auth.oauth_waiting && !state.view.composer.voice_active })
          }
          onSetMic={(mic) => void handleUpdatePreferences({ mic })}
          onStop={() => void runCommand(stopCommand(state.snapshot, state.view.settings.ai_busy))}
        />

        <SettingsDialog
          state={state}
          modelBridge={isMac && !bridge.isMock ? bridge : undefined}
          open={settingsOpen}
          onOpenChange={setSettingsOpen}
          onUpdatePreferences={handleUpdatePreferences}
          onSetLocale={(loc) => void handleSetLocale(loc)}
          onLogout={() => {
            setSettingsOpen(false);
            void runCommand("logout");
          }}
          onReplayGuide={handleReplayGuide}
        />

        {showGuide && (
          <OnboardingFlow
            key={guideSession}
            i18n={state.i18n}
            dark={isDark}
            isMac={isMac}
            initialStep={guideInitialStep}
            freezeIntroProgress={introFreeze}
            onComplete={() => void handleCompleteGuide()}
          />
        )}

        {!showGuide && !settingsOpen && <ApkDrop bridge={bridge} stateRef={stateRef} />}
        <Toaster theme={isDark ? "dark" : "light"} />
      </div>
    </TooltipProvider>
  );
}
