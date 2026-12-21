import * as React from "react";
import { useReducedMotion, useSpring } from "motion/react";
import { cn } from "@/lib/utils";

interface NumberTickerProps {
  value: number | null;
  decimals?: number;
  placeholder?: string;
  className?: string;
}

export function NumberTicker({
  value,
  decimals = 0,
  placeholder = "—",
  className,
}: NumberTickerProps) {
  const reduceMotion = useReducedMotion();
  const spring = useSpring(value ?? 0, { stiffness: 220, damping: 28, mass: 0.5 });
  const [display, setDisplay] = React.useState<string>(() =>
    value === null ? placeholder : value.toFixed(decimals),
  );
  const prevTarget = React.useRef<number | null>(value);

  React.useEffect(() => {
    if (value === null) {
      prevTarget.current = null;
      setDisplay(placeholder);
      return;
    }
    if (reduceMotion || prevTarget.current === null) {
      spring.jump(value);
      setDisplay(value.toFixed(decimals));
    } else {
      spring.set(value);
    }
    prevTarget.current = value;
  }, [value, decimals, placeholder, reduceMotion, spring]);

  React.useEffect(() => {
    return spring.on("change", (latest) => {
      if (prevTarget.current !== null) {
        setDisplay(Math.max(0, latest).toFixed(decimals));
      }
    });
  }, [spring, decimals]);

  return <span className={cn("tabular", className)}>{display}</span>;
}
