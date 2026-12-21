import { cn } from "@/lib/utils";

export function Skeleton({ className, ...props }: React.HTMLAttributes<HTMLDivElement>) {
  return (
    <div
      className={cn(
        "animate-pulse rounded-md bg-gradient-to-r from-muted via-zinc-200/70 to-muted bg-[length:200%_100%] dark:via-zinc-800/70",
        className,
      )}
      {...props}
    />
  );
}
