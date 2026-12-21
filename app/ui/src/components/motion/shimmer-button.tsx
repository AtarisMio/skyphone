import * as React from "react";
import { Loader2 } from "lucide-react";
import { Button, type ButtonProps } from "@/components/ui/button";
import { cn } from "@/lib/utils";

export interface ShimmerButtonProps extends ButtonProps {
  loading?: boolean;
}

export const ShimmerButton = React.forwardRef<HTMLButtonElement, ShimmerButtonProps>(
  ({ className, children, disabled, loading, ...props }, ref) => (
    <Button
      ref={ref}
      disabled={disabled || loading}
      className={cn(
        "shimmer-button border border-zinc-800/90 font-semibold tracking-tight disabled:border-border disabled:bg-muted disabled:text-muted-foreground disabled:before:hidden dark:border-zinc-100/20",
        className,
      )}
      {...props}
    >
      {loading ? <Loader2 className="h-3.5 w-3.5 animate-spin" /> : null}
      {children}
    </Button>
  ),
);
ShimmerButton.displayName = "ShimmerButton";
