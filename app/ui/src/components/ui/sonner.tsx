import { Toaster as Sonner } from "sonner";

export function Toaster({ theme }: { theme: "light" | "dark" }) {
  return (
    <Sonner
      theme={theme}
      position="bottom-center"
      offset={108}
      gap={8}
      toastOptions={{
        classNames: {
          toast:
            "!rounded-xl !border !border-border !bg-popover/95 !px-3.5 !py-2.5 !text-[12px] !font-medium !text-foreground !shadow-[var(--shadow-popover)] !backdrop-blur-xl",
          description: "!text-muted-foreground !text-[11px]",
          error: "!border-danger/30",
          success: "!border-border",
        },
      }}
    />
  );
}
