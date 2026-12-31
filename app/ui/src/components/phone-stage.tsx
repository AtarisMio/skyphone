import * as React from "react";
import { Loader2, LockKeyhole, Smartphone } from "lucide-react";
import { toast } from "sonner";
import { PhoneControls } from "@/components/phone-controls";
import { StatusPill } from "@/components/motion/status-pill";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { fitPreviewLocal } from "@/lib/bridge";
import type { SkyphoneBridge } from "@/lib/bridge";
import type { DesktopState, PreviewLayout } from "@/lib/types";
import { localizeError, translate } from "@/lib/i18n";
import { buttonAction, framePoint, gestureAction, movedPastTap, phoneButtons, proposalMarker, tapTarget } from "@/lib/preview-input";
import type { PhoneButton, PreviewAction } from "@/lib/preview-input";
import { cn } from "@/lib/utils";

interface PhoneStageProps {
  state: DesktopState;
  bridge: SkyphoneBridge;
  canvasRef: React.RefCallback<HTMLCanvasElement>;
  frameSize: { width: number; height: number };
  hasFrames: boolean;
  tapPulse: number;
  onPrivateInput?: () => void;
  recordingControls?: React.ReactNode;
  layoutOverride?: PreviewLayout | null;
}

export function PhoneStage({
  state,
  bridge,
  canvasRef,
  frameSize,
  hasFrames,
  tapPulse,
  onPrivateInput,
  recordingControls,
  layoutOverride,
}: PhoneStageProps) {
  const { stage } = state.view;
  const boundsRef = React.useRef<HTMLDivElement>(null);
  const deviceId = tapTarget(state.snapshot, hasFrames);
  const active = state.snapshot.active_device;
  const buttons = deviceId && active ? phoneButtons(active) : [];
  const press = React.useRef<{
    pointerId: number;
    clientX: number;
    clientY: number;
    timeStamp: number;
    rect: DOMRect;
    width: number;
    height: number;
    dragged: boolean;
  } | null>(null);
  const [drag, setDrag] = React.useState<{ x1: number; y1: number; x2: number; y2: number } | null>(null);
  const [pulse, setPulse] = React.useState<{ key: number; left: number; top: number } | null>(null);
  const [waiting, setWaiting] = React.useState<PhoneButton | "screen" | null>(null);
  const pending = React.useRef<symbol | null>(null);

  const cancelPress = React.useCallback(() => {
    press.current = null;
    setDrag(null);
  }, []);

  React.useLayoutEffect(() => {
    cancelPress();
    setPulse(null);
  }, [deviceId, frameSize.width, frameSize.height, cancelPress]);

  React.useLayoutEffect(() => {
    setWaiting(null);
    window.addEventListener("blur", cancelPress);
    return () => {
      pending.current = null;
      window.removeEventListener("blur", cancelPress);
    };
  }, [deviceId, cancelPress]);

  const sendInput = (action: PreviewAction, source: PhoneButton | "screen") => {
    if (!deviceId || pending.current) return;
    if (source !== "screen") cancelPress();
    const request = Symbol();
    pending.current = request;
    // First use can involve signing and launching WDA. Never queue later input.
    const timer = window.setTimeout(() => {
      if (pending.current === request) setWaiting(source);
    }, 500);
    void bridge.invoke<void>("preview_input", {
      deviceId, width: frameSize.width, height: frameSize.height, action,
    }).catch((error) => {
      if (pending.current !== request) return;
      const notify = error?.code === "preview_tap_expired" ? toast.info : toast.error;
      notify(localizeError(error, state.i18n));
    }).finally(() => {
      window.clearTimeout(timer);
      if (pending.current === request) {
        pending.current = null;
        setWaiting(null);
      }
    });
  };

  const startPress = (event: React.PointerEvent<HTMLCanvasElement>) => {
    if (!deviceId || pending.current || !event.isPrimary || event.button !== 0 || event.ctrlKey) return;
    const canvas = event.currentTarget;
    const { width, height } = canvas;
    const rect = canvas.getBoundingClientRect();
    const { clientX, clientY, timeStamp, pointerId } = event;
    if (!framePoint(rect, width, height, clientX, clientY)) return;
    if (event.isTrusted) canvas.setPointerCapture(pointerId);
    press.current = { pointerId, clientX, clientY, timeStamp, rect, width, height, dragged: false };
  };

  const dragPress = (event: React.PointerEvent<HTMLCanvasElement>) => {
    const start = press.current;
    if (start?.pointerId !== event.pointerId || (!start.dragged && !movedPastTap(start, event))) return;
    start.dragged = true;
    const { left, top } = start.rect;
    setDrag({
      x1: start.clientX - left, y1: start.clientY - top,
      x2: event.clientX - left, y2: event.clientY - top,
    });
  };

  const finishPress = (event: React.PointerEvent<HTMLCanvasElement>) => {
    const start = press.current;
    if (start?.pointerId !== event.pointerId) return;
    cancelPress();
    const { width, height } = event.currentTarget;
    if (event.button !== 0 || width !== start.width || height !== start.height) return;
    const rect = event.currentTarget.getBoundingClientRect();
    if (rect.width !== start.rect.width || rect.height !== start.rect.height ||
        rect.left !== start.rect.left || rect.top !== start.rect.top) return;
    const action = gestureAction(rect, width, height, start, event, start.dragged);
    if (!action) return;
    setPulse({
      key: event.timeStamp,
      left: Math.max(0, Math.min(rect.width, event.clientX - rect.left)),
      top: Math.max(0, Math.min(rect.height, event.clientY - rect.top)),
    });
    sendInput(action, "screen");
  };

  const [localLayout, setLocalLayout] = React.useState<PreviewLayout>(() =>
    fitPreviewLocal(480, 560, 480, 1056),
  );

  const streamW = hasFrames ? frameSize.width : stage.width || 480;
  const streamH = hasFrames ? frameSize.height : stage.height || 1056;
  const proposal = state.view.settings.proposal;
  const marker = deviceId && proposal ? proposalMarker(proposal.action, streamW, streamH) : null;

  // Leave room for the 40px control rail and its 14px gap in landscape too.
  const controlsWidth = buttons.length ? 54 : 0;
  const recompute = React.useCallback(async () => {
    const el = boundsRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const boundsW = rect.width - controlsWidth;
    if (bridge.isMock) {
      setLocalLayout(fitPreviewLocal(boundsW, rect.height, streamW, streamH));
      return;
    }
    try {
      const next = await bridge.invoke<PreviewLayout>("fit_preview_frame", {
        boundsW,
        boundsH: rect.height,
        streamW,
        streamH,
      });
      if (next && typeof next.width === "number") {
        setLocalLayout(next);
      } else {
        setLocalLayout(fitPreviewLocal(boundsW, rect.height, streamW, streamH));
      }
    } catch {
      setLocalLayout(fitPreviewLocal(boundsW, rect.height, streamW, streamH));
    }
  }, [bridge, streamW, streamH, controlsWidth]);

  React.useEffect(() => {
    void recompute();
    const el = boundsRef.current;
    if (!el || typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(() => void recompute());
    observer.observe(el);
    return () => observer.disconnect();
  }, [recompute]);

  const layout = layoutOverride ?? localLayout;
  const badgeTone = state.view.is_preview_only
    ? "neutral"
    : state.view.phase === "reconnecting"
      ? "reconnecting"
      : state.view.phase === "controlling"
        ? "acting"
        : state.view.composer.voice_active
          ? "voice"
          : "live";

  return (
    <section
      aria-label={translate(state.i18n, "stage.phonePreview")}
      className="stage-canvas relative flex min-h-0 min-w-0 flex-col overflow-hidden rounded-2xl border border-border"
    >
      <div className="flex min-h-10 shrink-0 items-center justify-between gap-3 px-4 pt-3">
        <div className="flex min-w-0 items-baseline gap-2">
          <span className="truncate text-[12.5px] font-semibold tracking-tight text-foreground">
            {stage.device_name}
          </span>
          <span className="truncate text-[11px] text-muted-foreground">{stage.device_detail}</span>
        </div>
        {onPrivateInput && (
          <Button type="button" size="sm" variant="outline" className="ml-auto shrink-0"
            onClick={onPrivateInput}>
            <LockKeyhole />{translate(state.i18n, "privacy.title")}
          </Button>
        )}
        {stage.badge && (
          <StatusPill
            label={stage.badge}
            tone={badgeTone}
            pulse={state.view.phase === "controlling" || state.view.is_live}
          />
        )}
      </div>

      <div
        ref={boundsRef}
        id="preview-bounds"
        className="flex min-h-0 flex-1 items-center justify-center gap-[14px] px-3 py-3"
      >
        <div
          id="phone-frame"
          style={{ width: `${layout.width}px`, height: `${layout.height}px` }}
          className="relative transition-[width,height] duration-250 ease-out-expo"
        >
          <div
            className={cn(
              "phone-rim relative h-full w-full p-[7px]",
              layout.is_landscape ? "rounded-[28px]" : "rounded-[36px]",
            )}
          >
            {!layout.is_landscape && (
              <>
                <span className="absolute -right-[1.5px] top-[22%] h-[9%] w-[2px] rounded-full bg-zinc-600" />
                <span className="absolute -left-[1.5px] top-[18%] h-[13%] w-[2px] rounded-full bg-zinc-600" />
              </>
            )}
            <div
              className={cn(
                "relative h-full w-full overflow-hidden bg-zinc-950 shadow-[inset_0_0_0_1px_rgba(255,255,255,0.08)]",
                layout.is_landscape ? "rounded-[21px]" : "rounded-[29px]",
              )}
            >
              <canvas
                ref={canvasRef}
                id="screen-canvas"
                title={deviceId ? translate(state.i18n, "stage.tapHint") : undefined}
                onPointerDown={startPress}
                onPointerMove={dragPress}
                onPointerUp={finishPress}
                onPointerCancel={cancelPress}
                onLostPointerCapture={cancelPress}
                className={cn(
                  "absolute inset-0 h-full w-full object-contain transition-opacity duration-200",
                  hasFrames ? "block" : "hidden",
                  deviceId && "touch-none",
                  deviceId && (waiting ? "cursor-wait" : drag ? "cursor-grabbing" : "cursor-pointer"),
                  stage.show_reconnecting && "opacity-50 grayscale",
                )}
              />

              {!hasFrames && (
                <div className="absolute inset-0 flex flex-col items-center justify-center bg-gradient-to-b from-zinc-900 to-zinc-950 px-5 text-center">
                  {!layout.is_landscape && (
                    <div className="absolute left-1/2 top-2.5 h-3.5 w-14 -translate-x-1/2 rounded-full bg-black ring-1 ring-white/10" />
                  )}
                  <div className="relative mb-4 flex h-16 w-16 items-center justify-center">
                    <span
                      className={cn(
                        "absolute inset-0 rounded-full border border-white/10",
                        state.view.is_connecting && "animate-ping",
                      )}
                    />
                    <span className="absolute inset-2.5 rounded-full border border-white/15" />
                    <span className="flex h-10 w-10 items-center justify-center rounded-xl border border-white/10 bg-white/5 text-zinc-100">
                      <Smartphone className="h-5 w-5" strokeWidth={1.6} />
                    </span>
                  </div>
                  <div className="max-w-[220px] text-balance text-[13px] font-semibold leading-snug text-zinc-100">
                    {stage.empty_title}
                  </div>
                  <div className="mt-1.5 max-w-[210px] text-pretty text-[11px] leading-relaxed text-zinc-400">
                    {stage.empty_sub}
                  </div>
                  {stage.show_loader && (
                    <div className="mt-4 w-32 space-y-2">
                      <Skeleton className="h-1 w-full bg-white/10" />
                      <div className="inline-flex items-center gap-1.5 text-[10.5px] text-zinc-400">
                        <Loader2 className="h-3 w-3 animate-spin" />
                        <span>{translate(state.i18n, "stage.empty.connecting.loader")}</span>
                      </div>
                    </div>
                  )}
                </div>
              )}

              {stage.show_reconnecting && (
                <div className="absolute bottom-4 left-1/2 z-10 inline-flex -translate-x-1/2 items-center gap-2 whitespace-nowrap rounded-full border border-white/15 bg-zinc-900/90 px-3 py-1.5 text-[11px] font-medium text-zinc-100 shadow-lg backdrop-blur-md">
                  <Loader2 className="h-3 w-3 animate-spin text-zinc-300" />
                  <span>{translate(state.i18n, "stage.reconnecting")}</span>
                </div>
              )}

              {drag && (
                <svg aria-hidden="true" className="pointer-events-none absolute inset-0 size-full">
                  <line {...drag} stroke="black" strokeOpacity=".35" strokeWidth="4" strokeLinecap="round" />
                  <line {...drag} stroke="white" strokeWidth="2" strokeLinecap="round" />
                  <circle cx={drag.x2} cy={drag.y2} r="6" fill="#0ea5e9" stroke="white" strokeWidth="2" />
                </svg>
              )}

              {pulse && (
                <span
                  key={`local-${pulse.key}`}
                  aria-hidden="true"
                  style={{ left: pulse.left, top: pulse.top }}
                  className="pointer-events-none absolute z-10"
                >
                  {waiting === "screen" ? (
                    <span className="absolute -translate-x-1/2 -translate-y-1/2 rounded-full bg-black/65 p-1.5 text-white">
                      <Loader2 className="size-4 animate-spin" />
                    </span>
                  ) : (
                    <span className="tap-ripple absolute h-6 w-6 rounded-full border-2 border-white/90 bg-sky-500/40 shadow" />
                  )}
                </span>
              )}

              {tapPulse > 0 && state.view.settings.ai?.provider !== "omlx" && (
                <span
                  key={tapPulse}
                  aria-hidden="true"
                  className="tap-ripple pointer-events-none absolute left-1/2 top-[45%] z-10 h-9 w-9 rounded-full border-2 border-zinc-900/50 bg-zinc-900/15 dark:border-white/70 dark:bg-white/20"
                />
              )}
            </div>
            {marker && (
              <div aria-hidden="true" className="pointer-events-none absolute inset-[7px] z-20">
                <svg
                  id="proposal-marker"
                  className="size-full overflow-visible"
                  viewBox={`0 0 ${streamW} ${streamH}`}
                  preserveAspectRatio="xMidYMid meet"
                >
                  <ActionMarker marker={marker} radius={Math.max(streamW, streamH) / 30} />
                </svg>
              </div>
            )}
          </div>
        </div>
        {buttons.length > 0 && (
          <PhoneControls
            key={deviceId}
            i18n={state.i18n}
            buttons={buttons}
            waiting={waiting}
            onPress={(button) => sendInput(buttonAction(button), button)}
          />
        )}
      </div>

      <div className={cn(
        "flex shrink-0 items-center gap-2 pb-2.5 text-[10.5px] text-muted-foreground",
        recordingControls ? "justify-between px-4" : "justify-center",
      )}>
        <div className="flex min-w-0 items-center gap-2">
          <span className="tabular shrink-0 font-mono">{stage.resolution}</span>
          <span className="opacity-40">·</span>
          <span className="truncate">{stage.orientation}</span>
        </div>
        {recordingControls}
      </div>
    </section>
  );
}

function ActionMarker({ marker, radius }: {
  marker: NonNullable<ReturnType<typeof proposalMarker>>;
  radius: number;
}) {
  const { x, y, tip } = marker;
  const target = (
    <>
      {tip && <line x1={x} y1={y} x2={tip.x} y2={tip.y} />}
      <circle cx={x} cy={y} r={radius} />
      <circle cx={x} cy={y} r={radius * 0.15} />
    </>
  );
  return (
    <g fill="none" strokeLinecap="round">
      <g stroke="#18181b" strokeWidth={radius * 0.32}>{target}</g>
      <g stroke="#fbbf24" strokeWidth={radius * 0.18}>{target}</g>
      {tip && (
        <path
          transform={`translate(${tip.x} ${tip.y}) rotate(${tip.angle}) scale(${radius})`}
          d="M 0 0 L -1.25 -.65 L -1 .0 L -1.25 .65 Z"
          fill="#fbbf24" stroke="#18181b" strokeLinejoin="round" strokeWidth=".09"
        />
      )}
    </g>
  );
}
