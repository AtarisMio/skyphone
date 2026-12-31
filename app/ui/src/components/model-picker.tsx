import * as React from "react";
import { Check, Cloud, Download, Laptop, Loader2 } from "lucide-react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import type { SkyphoneBridge } from "@/lib/bridge";
import { localizeError, translate } from "@/lib/i18n";
import { downloadPercent, modelAction, modelSize } from "@/lib/models";
import type { AiChoice, DesktopState, ModelCatalog } from "@/lib/types";

interface ModelPickerProps {
  bridge: SkyphoneBridge;
  state: DesktopState;
  onSelect: (ai: AiChoice) => Promise<void>;
}

export function ModelPicker({ bridge, state, onSelect }: ModelPickerProps) {
  const { ai, ai_busy } = state.view.settings;
  const t = (key: string) => translate(state.i18n, `models.${key}`);
  const [catalog, setCatalog] = React.useState<ModelCatalog>();
  const [error, setError] = React.useState<unknown>();
  const [retry, setRetry] = React.useState(0);
  const [requested, setRequested] = React.useState<string>();
  const [saving, setSaving] = React.useState(false);
  const busy = ai_busy || state.snapshot.cloud_active;

  // Download ownership stays with the app when the settings popup closes.
  React.useEffect(() => {
    let disposed = false;
    let timer: number;
    const refresh = async () => {
      try {
        const next = await bridge.invoke<ModelCatalog>("model_catalog");
        if (disposed) return;
        setCatalog(next);
        setError(undefined);
        if (next.download || requested) timer = window.setTimeout(refresh, 1000);
      } catch (err) {
        if (!disposed) setError(err);
      }
    };
    void refresh();
    return () => {
      disposed = true;
      window.clearTimeout(timer);
    };
  }, [bridge, requested, retry]);

  const download = async (id: string) => {
    setRequested(id);
    try {
      await bridge.invoke("download_model", { id });
    } catch (err) {
      if (err && typeof err === "object" && "code" in err && err.code === "model_download_cancelled") return;
      toast.error(localizeError(err, state.i18n));
    } finally {
      setRequested(undefined);
    }
  };

  const cancel = async () => {
    try {
      await bridge.invoke("cancel_model_download");
    } catch (err) {
      toast.error(localizeError(err, state.i18n));
    }
  };

  const select = async (choice: AiChoice) => {
    setSaving(true);
    try {
      await onSelect(choice);
    } finally {
      setSaving(false);
    }
  };

  const active = (
    <span className="flex shrink-0 items-center gap-1 text-[11px] font-medium text-success">
      <Check className="h-3 w-3" />{t("active")}
    </span>
  );

  return (
    <section id="model-picker" className="space-y-2.5 border-b border-border pb-3 text-[11px] leading-relaxed text-muted-foreground">
      <div className="flex items-center justify-between gap-2">
        <h3 className="shrink-0 text-[10.5px] font-semibold uppercase tracking-wider">{t("title")}</h3>
        {busy && <span className="text-right text-warning">{t("busy")}</span>}
      </div>
      <div className="flex items-center gap-2.5 rounded-xl border border-border bg-secondary/30 px-2.5 py-2">
        <Cloud className="h-4 w-4 shrink-0" />
        <div className="min-w-0 flex-1">
          <div className="text-[12px] font-medium text-foreground">Skydive</div>
          <p>{t("cloud")}</p>
        </div>
        {ai?.provider === "omlx" ? (
          <Button
            id="use-skydive"
            size="sm"
            variant="outline"
            aria-label={`${t("use")} Skydive`}
            disabled={busy || saving}
            onClick={() => void select({ provider: "skydive" })}
          >
            {t("use")}
          </Button>
        ) : active}
      </div>
      <div>
        <h4 className="mb-1 flex items-center gap-1.5 text-[12px] font-medium text-foreground">
          <Laptop className="h-3.5 w-3.5" />{t("local")}
        </h4>
        {error ? (
          <div role="alert" className="flex items-center justify-between gap-2 text-danger">
            <span className="min-w-0 break-words">{localizeError(error, state.i18n)}</span>
            <Button size="sm" variant="outline" onClick={() => setRetry((n) => n + 1)}>{t("retry")}</Button>
          </div>
        ) : !catalog ? (
          <Loader2 className="h-4 w-4 animate-spin" />
        ) : !catalog.supported ? (
          <p>{t("unsupported")}</p>
        ) : (
          <>
            <p>{t("privacy")}</p>
            {!catalog.runtime_ready && <p>{t("setup")}</p>}
            <ul className="mt-2 divide-y divide-border rounded-xl border border-border bg-secondary/30">
              {catalog.models.map((model) => {
                const action = modelAction(catalog, model, ai);
                const progress = catalog.download?.id === model.id ? catalog.download : null;
                const percent = downloadPercent(progress);
                const disabled = action === "use" ? busy || saving : action !== "cancel" && !!(catalog.download || requested);
                return (
                  <li key={model.id} data-model={model.id} className="flex items-center gap-2 px-2.5 py-2">
                    <div className="min-w-0 flex-1">
                      <div className="break-words text-[11.5px] font-medium leading-snug text-foreground" title={model.id}>
                        {model.name}
                      </div>
                      {percent !== null && progress?.stage === "runtime" && <p>{t("runtime")}</p>}
                      {progress && percent !== null ? (
                        <div className="flex items-center gap-2">
                          <div role="progressbar" aria-label={model.name} aria-valuenow={percent} className="h-1 flex-1 overflow-hidden rounded-full bg-border">
                            <div className="h-full rounded-full bg-foreground transition-all" style={{ width: `${percent}%` }} />
                          </div>
                          <span className="tabular">{percent}% · {modelSize(progress.total)}</span>
                        </div>
                      ) : progress && progress.stage !== "weights" ? (
                        <span className="flex items-center gap-1.5" role="status">
                          <Loader2 className="h-3 w-3 animate-spin" />{t(progress.stage)}
                        </span>
                      ) : (
                        <span className="tabular">{modelSize(model.bytes)}{model.installed && ` · ${t("installed")}`}</span>
                      )}
                    </div>
                    {action === "active" ? active : (
                      <Button
                        size="sm"
                        variant={action === "use" ? "default" : "outline"}
                        className="shrink-0 gap-1.5 text-[11px] [&_svg]:size-3"
                        aria-label={`${t(action)} ${model.name}`}
                        disabled={disabled}
                        onClick={() => {
                          if (action === "cancel") void cancel();
                          else if (action === "use") void select({ provider: "omlx", model: model.id });
                          else void download(model.id);
                        }}
                      >
                        {action === "download" && <Download />}
                        {t(action)}
                      </Button>
                    )}
                  </li>
                );
              })}
            </ul>
          </>
        )}
      </div>
    </section>
  );
}
