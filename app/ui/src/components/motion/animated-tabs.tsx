import * as React from "react";
import { motion, useReducedMotion } from "motion/react";
import { cn } from "@/lib/utils";

export interface AnimatedTabOption {
  value: string;
  label: string;
  disabled?: boolean;
  title?: string;
}

interface AnimatedTabsProps {
  id: string;
  value: string;
  options: AnimatedTabOption[];
  onChange: (value: string) => void;
  className?: string;
  ariaLabel?: string;
}

export function AnimatedTabs({
  id,
  value,
  options,
  onChange,
  className,
  ariaLabel,
}: AnimatedTabsProps) {
  const reduceMotion = useReducedMotion();
  const layoutId = React.useId();
  const activeValue = options.some((o) => o.value === value && !o.disabled)
    ? value
    : options.find((o) => !o.disabled)?.value ?? value;

  const handleKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    const enabled = options.filter((o) => !o.disabled);
    if (!enabled.length) return;
    const idx = enabled.findIndex((o) => o.value === activeValue);
    let next = -1;
    if (event.key === "ArrowRight" || event.key === "ArrowDown") next = (idx + 1) % enabled.length;
    else if (event.key === "ArrowLeft" || event.key === "ArrowUp")
      next = (idx - 1 + enabled.length) % enabled.length;
    else if (event.key === "Home") next = 0;
    else if (event.key === "End") next = enabled.length - 1;
    if (next >= 0) {
      event.preventDefault();
      onChange(enabled[next].value);
    }
  };

  return (
    <div
      id={id}
      role="radiogroup"
      aria-label={ariaLabel}
      onKeyDown={handleKeyDown}
      style={{ gridTemplateColumns: `repeat(${options.length}, minmax(0, 1fr))` }}
      className={cn(
        "grid gap-0.5 rounded-lg border border-border bg-muted/80 p-0.5",
        className,
      )}
    >
      {options.map((option) => {
        const active = option.value === activeValue;
        return (
          <button
            key={option.value}
            type="button"
            role="radio"
            aria-checked={active}
            disabled={option.disabled}
            title={option.title}
            tabIndex={active ? 0 : -1}
            onClick={() => !option.disabled && onChange(option.value)}
            className={cn(
              "relative flex h-7 min-w-0 items-center justify-center rounded-[6px] px-1.5 text-[11.5px] font-medium transition-colors duration-150 ease-out focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-40",
              active ? "text-foreground" : "text-muted-foreground hover:text-foreground",
            )}
          >
            {active && (
              <motion.span
                layoutId={layoutId}
                transition={
                  reduceMotion
                    ? { duration: 0 }
                    : { type: "spring", stiffness: 520, damping: 38, mass: 0.6 }
                }
                className="absolute inset-0 rounded-[6px] bg-card shadow-[0_1px_2px_rgba(0,0,0,0.08),0_0_0_1px_rgba(0,0,0,0.03)] dark:shadow-[0_1px_2px_rgba(0,0,0,0.35),0_0_0_1px_rgba(255,255,255,0.06)]"
              />
            )}
            <span className="relative z-10 block w-full truncate text-center leading-tight">
              {option.label}
            </span>
          </button>
        );
      })}
    </div>
  );
}
