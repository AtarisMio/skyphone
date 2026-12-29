import { KeyRound, Loader2, ShieldCheck, ShieldAlert } from "lucide-react";
import { Button } from "@/components/ui/button";
import { translate } from "@/lib/i18n";
import type { LocaleBundle, PrivateInputPhase } from "@/lib/types";

interface Props {
  phase: PrivateInputPhase;
  i18n: LocaleBundle;
  onEnter: () => void;
  onExit: () => void;
}

// No text input or credential is ever passed through this webview.
export function PrivacyScreen({ phase, i18n, onEnter, onExit }: Props) {
  const t = (key: string) => translate(i18n, "privacy." + key);
  const pending = phase === "entering" || phase === "stopping";
  const warning = ["busy", "no_target", "auth_failed", "failed"].includes(phase);
  const Icon = pending ? Loader2 : warning ? ShieldAlert : ShieldCheck;
  return (
    <main className="grid h-full place-items-center bg-background px-6 text-foreground">
      <section className="max-w-md text-center" aria-live="polite">
        <div className="mx-auto mb-5 grid size-14 place-items-center rounded-2xl bg-secondary">
          <Icon className={pending ? "size-7 animate-spin" : "size-7"} />
        </div>
        <h1 className="text-xl font-semibold tracking-tight">
          {t(phase === "busy" || phase === "stopping" ? "title" : "paused")}
        </h1>
        <p role="status" className="mt-3 text-sm leading-relaxed">{t(phase)}</p>
        {!pending && phase !== "busy" && (
          <p className="mt-3 text-xs leading-relaxed text-muted-foreground">{t("resumeHint")}</p>
        )}
        {!pending && (
          <div className="mt-7 flex flex-wrap justify-center gap-3">
            {phase === "ready" && (
              <Button type="button" onClick={onEnter}><KeyRound />{t("open")}</Button>
            )}
            <Button type="button" variant="outline" onClick={onExit}>{t("exit")}</Button>
          </div>
        )}
      </section>
    </main>
  );
}
