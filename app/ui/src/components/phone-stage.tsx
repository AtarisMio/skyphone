import * as React from "react";
import { Loader2, LockKeyhole, Smartphone } from "lucide-react";
import { toast } from "sonner";
import { StatusPill } from "@/components/motion/status-pill";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { fitPreviewLocal } from "@/lib/bridge";
import type { SkyphoneBridge } from "@/lib/bridge";
import type { DesktopState, PreviewLayout } from "@/lib/types";
import { localizeError, translate } from "@/lib/i18n";
import { framePoint, tapTarget } from "@/lib/preview-input";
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
  const press = React.useRef<{
    deviceId: string;
    pointer: number;
    x: number;
    y: number;
    width: number;
    height: number;
  } | null>(null);
  const [pulse, setPulse] = React.useState<{ key: number; left: number; top: number } | null>(null);
  const [slowTap, setSlowTap] = React.useState<number | null>(null);
  const waiting = slowTap === pulse?.key;

  React.useEffect(() => {
    press.current = null;
    setPulse(null);
  }, [deviceId]);

  const startTap = (event: React.PointerEvent<HTMLCanvasElement>) => {
    if (!deviceId || waiting || !event.isPrimary || event.button !== 0 || event.ctrlKey) return;
    const canvas = event.currentTarget;
    const { width, height } = canvas;
    const { clientX: x, clientY: y } = event;
    if (!framePoint(canvas.getBoundingClientRect(), width, height, x, y)) return;
    press.current = { deviceId, pointer: event.pointerId, x, y, width, height };
  };

  const cancelDrag = (event: React.PointerEvent<HTMLCanvasElement>) => {
    const start = press.current;
    if (start?.pointer === event.pointerId && Math.hypot(event.clientX - start.x, event.clientY - start.y) > 5) {
      press.current = null;
    }
  };

  const finishTap = (event: React.PointerEvent<HTMLCanvasElement>) => {
    cancelDrag(event);
    const start = press.current;
    if (start?.pointer !== event.pointerId) return;
    press.current = null;
    const canvas = event.currentTarget;
    if (deviceId !== start.deviceId || event.button !== 0) return;
    if (canvas.width !== start.width || canvas.height !== start.height) return;
    const rect = canvas.getBoundingClientRect();
    const point = framePoint(rect, canvas.width, canvas.height, event.clientX, event.clientY);
    if (!point) return;
    const key = event.timeStamp;
    setPulse({ key, left: event.clientX - rect.left, top: event.clientY - rect.top });
    const timer = window.setTimeout(() => setSlowTap(key), 500);
    void bridge.invoke<void>("preview_tap", { deviceId, ...point }).catch((error) => {
      const notify = error?.code === "preview_tap_expired" ? toast.info : toast.error;
      notify(localizeError(error, state.i18n));
    }).finally(() => {
      window.clearTimeout(timer);
      setSlowTap((current) => current === key ? null : current);
    });
  };

  const [localLayout, setLocalLayout] = React.useState<PreviewLayout>(() =>
    fitPreviewLocal(480, 560, 480, 1056),
  );

  const streamW = hasFrames ? frameSize.width : stage.width || 480;
  const streamH = hasFrames ? frameSize.height : stage.height || 1056;

  const recompute = React.useCallback(async () => {
    const el = boundsRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    if (bridge.isMock) {
      setLocalLayout(fitPreviewLocal(rect.width, rect.height, streamW, streamH));
      return;
    }
    try {
      const next = await bridge.invoke<PreviewLayout>("fit_preview_frame", {
        boundsW: rect.width,
        boundsH: rect.height,
        streamW,
        streamH,
      });
      if (next && typeof next.width === "number") {
        setLocalLayout(next);
      } else {
        setLocalLayout(fitPreviewLocal(rect.width, rect.height, streamW, streamH));
      }
    } catch {
      setLocalLayout(fitPreviewLocal(rect.width, rect.height, streamW, streamH));
    }
  }, [bridge, streamW, streamH]);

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
    ? "preview"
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
        className="flex min-h-0 flex-1 items-center justify-center px-6 py-3"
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
                onPointerDown={startTap}
                onPointerMove={cancelDrag}
                onPointerUp={finishTap}
                onPointerLeave={() => { press.current = null; }}
                onPointerCancel={() => { press.current = null; }}
                className={cn(
                  "absolute inset-0 h-full w-full object-contain transition-opacity duration-200",
                  hasFrames ? "block" : "hidden",
                  deviceId && (waiting ? "cursor-wait" : "cursor-pointer"),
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

              {pulse && (
                <span
                  key={`local-${pulse.key}`}
                  aria-hidden="true"
                  style={{ left: pulse.left, top: pulse.top }}
                  className="pointer-events-none absolute z-10"
                >
                  {waiting ? (
                    <span className="absolute -translate-x-1/2 -translate-y-1/2 rounded-full bg-black/65 p-1.5 text-white">
                      <Loader2 className="size-4 animate-spin" />
                    </span>
                  ) : (
                    <span className="tap-ripple absolute h-6 w-6 rounded-full border-2 border-white/90 bg-sky-500/40 shadow" />
                  )}
                </span>
              )}

              {tapPulse > 0 && (
                <span
                  key={tapPulse}
                  aria-hidden="true"
                  className="tap-ripple pointer-events-none absolute left-1/2 top-[45%] z-10 h-9 w-9 rounded-full border-2 border-zinc-900/50 bg-zinc-900/15 dark:border-white/70 dark:bg-white/20"
                />
              )}
            </div>
          </div>
        </div>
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
