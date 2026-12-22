import { AlertTriangle, Info, RotateCw, ShieldAlert, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { DesktopState, NoticeView } from "@/lib/types";
import { translate } from "@/lib/i18n";
import { cn } from "@/lib/utils";

interface NoticeBannerProps {
  state: DesktopState;
  dismissedKey: string | null;
  onDismiss: (key: string) => void;
  onAction: (command: NonNullable<NoticeView["action_command"]>) => void;
}

export function NoticeBanner({ state, dismissedKey, onDismiss, onAction }: NoticeBannerProps) {
  const notice = state.view.notice;
  if (!notice || notice.key === dismissedKey) return null;
  const Icon =
    notice.variant === "danger" ? ShieldAlert : notice.variant === "warning" ? AlertTriangle : Info;

  return (
    <div
      id="notice-banner"
      role="alert"
      className={cn(
        "relative z-20 mx-4 mt-2.5 flex shrink-0 items-start gap-3 rounded-xl border px-3.5 py-2.5 animate-in fade-in-0 slide-in-from-top-1 duration-200 ease-out",
        notice.variant === "danger" && "border-danger/25 bg-danger-soft",
        notice.variant === "warning" && "border-warning/25 bg-warning-soft",
        notice.variant === "info" && "border-border bg-card",
      )}
    >
      <Icon
        className={cn(
          "mt-0.5 h-4 w-4 shrink-0",
          notice.variant === "danger" && "text-danger",
          notice.variant === "warning" && "text-warning",
          notice.variant === "info" && "text-foreground",
        )}
      />
      <div className="min-w-0 flex-1">
        <div className="text-[12px] font-semibold leading-snug text-foreground">{notice.title}</div>
        <div className="mt-0.5 break-words text-[11.5px] leading-relaxed text-muted-foreground">
          {notice.body}
        </div>
      </div>
      <div className="flex shrink-0 items-center gap-1.5">
        {notice.action_label &&
          notice.action_command &&
          (state.view.phase !== "preview_only" || notice.action_command === "use_default") && (
            <Button
              id="notice-action-btn"
              size="sm"
              variant="secondary"
              onClick={() => onAction(notice.action_command!)}
              className="h-7 gap-1.5 whitespace-nowrap bg-background/90"
            >
              {notice.action_command === "retry_session" && <RotateCw className="h-3 w-3" />}
              {notice.action_label}
            </Button>
          )}
        <Button
          id="notice-dismiss-btn"
          variant="ghost"
          size="icon-sm"
          onClick={() => onDismiss(notice.key)}
          aria-label={translate(state.i18n, "toolbar.dismiss")}
        >
          <X />
        </Button>
      </div>
    </div>
  );
}
