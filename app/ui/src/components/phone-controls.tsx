import {
  ArrowRightFromLine, ChevronLeft, House, Loader2, Lock, Power, Square, Volume1, Volume2,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { translate } from "@/lib/i18n";
import type { PhoneButton } from "@/lib/preview-input";
import type { LocaleBundle } from "@/lib/types";

const icons = {
  back: ChevronLeft,
  swipe_back: ArrowRightFromLine,
  home: House,
  recents: Square,
  volume_up: Volume2,
  volume_down: Volume1,
  power: Power,
  lock: Lock,
};

interface PhoneControlsProps {
  i18n: LocaleBundle;
  buttons: PhoneButton[];
  waiting: PhoneButton | "screen" | null;
  onPress: (button: PhoneButton) => void;
}

export function PhoneControls({ i18n, buttons, waiting, onPress }: PhoneControlsProps) {
  return (
    <div
      role="group"
      aria-label={translate(i18n, "stage.controls.group")}
      aria-busy={waiting !== null}
      className="flex max-h-full w-[40px] shrink-0 flex-col items-center gap-0.5 overflow-y-auto rounded-2xl border border-border bg-card/95 p-[4px] shadow-sm [scrollbar-width:none]"
    >
      {buttons.map((button) => {
        const label = translate(i18n, "stage.controls." + button);
        const Icon = icons[button];
        const separate = button === "volume_up" || button === "power" || button === "lock";
        return (
          <div key={button} className="shrink-0">
            {separate && <div aria-hidden="true" className="mx-1.5 my-1.5 h-px bg-border" />}
            <Tooltip>
              <TooltipTrigger asChild>
                <Button
                  type="button"
                  variant="ghost"
                  size="icon"
                  className="size-[30px] text-foreground/80 active:bg-accent [&_svg]:size-[16px]"
                  aria-label={label}
                  disabled={waiting !== null}
                  onClick={() => onPress(button)}
                >
                  {waiting === button ? <Loader2 className="animate-spin" /> : <Icon strokeWidth={1.8} />}
                </Button>
              </TooltipTrigger>
              <TooltipContent side="right">{label}</TooltipContent>
            </Tooltip>
          </div>
        );
      })}
    </div>
  );
}
