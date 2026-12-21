import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { cn } from "@/lib/utils";

interface StatusPillProps {
  label: string;
  tone?: "live" | "acting" | "voice" | "reconnecting" | "preview" | "neutral";
  pulse?: boolean;
  className?: string;
}

export function StatusPill({
  label,
  tone = "live",
  pulse = false,
  className,
}: StatusPillProps) {
  const reduceMotion = useReducedMotion();
  return (
    <div
      className={cn(
        "inline-flex shrink-0 items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-[10px] font-semibold tracking-wide",
        tone === "live" && "border-success/25 bg-success-soft text-success",
        tone === "acting" && "border-zinc-900/20 bg-zinc-900 text-white dark:border-white/20 dark:bg-white dark:text-zinc-950",
        tone === "voice" && "border-border bg-card text-foreground",
        tone === "reconnecting" && "border-warning/25 bg-warning-soft text-warning",
        tone === "preview" && "border-warning/25 bg-warning-soft text-warning",
        tone === "neutral" && "border-border bg-secondary text-muted-foreground",
        className,
      )}
    >
      <span className="relative flex h-1.5 w-1.5">
        {pulse && !reduceMotion && (
          <span className="absolute inline-flex h-full w-full animate-ping rounded-full bg-current opacity-50" />
        )}
        <span className="relative inline-flex h-1.5 w-1.5 rounded-full bg-current" />
      </span>
      <AnimatePresence mode="wait" initial={false}>
        <motion.span
          key={label}
          initial={reduceMotion ? false : { opacity: 0, y: 3 }}
          animate={{ opacity: 1, y: 0 }}
          exit={reduceMotion ? undefined : { opacity: 0, y: -3 }}
          transition={{ duration: 0.16, ease: "easeOut" }}
          className="tabular"
        >
          {label}
        </motion.span>
      </AnimatePresence>
    </div>
  );
}
