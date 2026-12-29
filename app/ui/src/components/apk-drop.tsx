import * as React from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { FileWarning, PackagePlus } from "lucide-react";
import { toast } from "sonner";
import type { SkyphoneBridge } from "@/lib/bridge";
import { localizeError, translate } from "@/lib/i18n";
import { apkDropError, apkTarget } from "@/lib/preview-input";
import type { DesktopState } from "@/lib/types";

interface ApkDropProps {
  bridge: SkyphoneBridge;
  stateRef: React.RefObject<DesktopState | null>;
}

export function ApkDrop({ bridge, stateRef }: ApkDropProps) {
  const [overlay, setOverlay] = React.useState<{ label: string; invalid: boolean } | null>(null);

  React.useEffect(() => {
    if (bridge.isMock) return;
    let disposed = false;
    let installing = false;
    let enteredId: string | undefined;
    let unlisten: (() => void) | undefined;
    void getCurrentWindow().onDragDropEvent(async ({ payload }) => {
      const state = stateRef.current;
      if (disposed || !state || payload.type === "over") return;
      if (payload.type === "leave") {
        enteredId = undefined;
        setOverlay(null);
        return;
      }

      const { i18n, snapshot } = state;
      const device = apkTarget(snapshot);
      // Pin the destination while the file is over the window. A disconnect may
      // automatically select another phone between drag-enter and drop.
      if (payload.type === "enter") enteredId = device?.id;
      const issue = apkDropError(payload.paths, device?.id, enteredId, installing);
      if (payload.type === "enter") {
        setOverlay({
          label: translate(i18n, issue ?? "apk.drop", { name: device?.name ?? "" }),
          invalid: issue !== null,
        });
        return;
      }

      enteredId = undefined;
      setOverlay(null);
      if (issue || !device) {
        toast.error(translate(i18n, issue ?? "errors.apk_target"));
        return;
      }
      installing = true;
      const name = { name: device.name };
      const id = toast.loading(translate(i18n, "apk.installing", name));
      try {
        await bridge.invoke<void>("install_apk", { deviceId: device.id, path: payload.paths[0] });
        toast.success(translate(i18n, "apk.installed", name), { id });
      } catch (error) {
        toast.error(localizeError(error, i18n), { id });
      } finally {
        installing = false;
      }
    }).then((stop) => {
      if (disposed) stop();
      else unlisten = stop;
    }).catch((error) => {
      if (!disposed && stateRef.current) toast.error(localizeError(error, stateRef.current.i18n));
    });
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [bridge, stateRef]);

  if (!overlay) return null;
  const Icon = overlay.invalid ? FileWarning : PackagePlus;
  return (
    <div
      role="status"
      className="pointer-events-none fixed inset-3 z-[100] flex flex-col items-center justify-center gap-3 rounded-2xl border-2 border-dashed border-foreground/30 bg-background/90 p-8 text-center backdrop-blur-sm"
    >
      <Icon className={overlay.invalid ? "size-8 text-danger" : "size-8 text-foreground"} />
      <span className="max-w-md break-words text-base font-semibold">{overlay.label}</span>
    </div>
  );
}
