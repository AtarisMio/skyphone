import * as React from "react";
import { cn } from "@/lib/utils";

interface SpotlightCardProps extends React.HTMLAttributes<HTMLDivElement> {
  active?: boolean;
}

/** 21st.dev-style pointer spotlight using CSS variables (zero React state churn). */
export const SpotlightCard = React.forwardRef<HTMLDivElement, SpotlightCardProps>(
  ({ className, children, active = true, onMouseMove, ...props }, ref) => {
    const handleMouseMove = (event: React.MouseEvent<HTMLDivElement>) => {
      if (active) {
        const rect = event.currentTarget.getBoundingClientRect();
        event.currentTarget.style.setProperty("--spot-x", `${event.clientX - rect.left}px`);
        event.currentTarget.style.setProperty("--spot-y", `${event.clientY - rect.top}px`);
      }
      onMouseMove?.(event);
    };

    return (
      <div
        ref={ref}
        onMouseMove={handleMouseMove}
        className={cn("group relative overflow-hidden", className)}
        {...props}
      >
        {active && (
          <div
            aria-hidden="true"
            className="pointer-events-none absolute inset-0 opacity-0 transition-opacity duration-200 ease-out group-hover:opacity-100"
            style={{
              background:
                "radial-gradient(240px circle at var(--spot-x, 50%) var(--spot-y, 0%), rgba(9,9,11,0.045), transparent 75%)",
            }}
          />
        )}
        <div className="relative z-10 h-full">{children}</div>
      </div>
    );
  },
);
SpotlightCard.displayName = "SpotlightCard";
