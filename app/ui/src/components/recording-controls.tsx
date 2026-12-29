import * as React from "react";
import { CircleAlert, CircleDot, FolderOpen, Loader2, Square } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { translate } from "@/lib/i18n";
import { recordingTime } from "@/lib/preview-input";
import type { AppSnapshot, LocaleBundle } from "@/lib/types";

interface RecordingControlsProps {
  i18n: LocaleBundle;
  recording: AppSnapshot["recording"];
  deviceId: string | null;
  onCommand: (
    command: "start_recording" | "stop_recording" | "show_recording",
    args?: { deviceId: string },
  ) => Promise<unknown>;
}

function Elapsed({ start }: { start: number }) {
  const [now, setNow] = React.useState(Date.now);
  React.useEffect(() => {
    const timer = window.setInterval(() => setNow(Date.now()), 1000);
    return () => window.clearInterval(timer);
  }, []);
  return <span className="font-mono tabular-nums">{recordingTime(now - start)}</span>;
}

export function RecordingControls({ i18n, recording, deviceId, onCommand }: RecordingControlsProps) {
  const t = (key: string) => translate(i18n, "recording." + key);
  const [pending, setPending] = React.useState(false);
  const run = async (...args: Parameters<RecordingControlsProps["onCommand"]>) => {
    setPending(true);
    try {
      await onCommand(...args);
    } finally {
      setPending(false);
    }
  };

  if (recording?.phase === "recording") {
    return (
      <Button
        type="button" size="sm" variant="outline"
        className="shrink-0 border-danger/25 bg-danger-soft text-danger hover:bg-danger/15 hover:text-danger"
        disabled={pending}
        onClick={() => void run("stop_recording")}
      >
        <span className="size-2 rounded-full bg-current motion-safe:animate-pulse" />
        <Elapsed start={recording.started_at_ms} />
        <Square className="!size-2.5 fill-current" />{t("stop")}
      </Button>
    );
  }
  if (recording?.phase === "saving") {
    return (
      <span role="status" className="flex h-7 shrink-0 items-center gap-1.5">
        <Loader2 className="size-3.5 animate-spin" />{t("saving")}
      </span>
    );
  }
  return (
    <div className="flex min-w-0 items-center gap-2 text-foreground">
      {recording?.phase === "saved" && (
        <Button type="button" size="sm" variant="ghost" title={recording.name}
          disabled={pending} onClick={() => void run("show_recording")}>
          <FolderOpen />{t("show")}
        </Button>
      )}
      {recording?.phase === "failed" && (
        <span role="alert" className="flex min-w-0 items-center gap-1 text-danger">
          <CircleAlert className="size-3.5 shrink-0" />{translate(i18n, "errors.recording_failed")}
        </span>
      )}
      {deviceId && (
        <Tooltip>
          <TooltipTrigger asChild>
            <Button type="button" size="sm" variant="outline"
              disabled={pending} onClick={() => void run("start_recording", { deviceId })}>
              <CircleDot className="text-danger" />{t("start")}
            </Button>
          </TooltipTrigger>
          <TooltipContent align="end">{t("hint")}</TooltipContent>
        </Tooltip>
      )}
    </div>
  );
}
