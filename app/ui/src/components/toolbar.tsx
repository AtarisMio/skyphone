import {
  Check,
  ChevronDown,
  Globe,
  Laptop,
  Moon,
  RefreshCw,
  Settings2,
  Smartphone,
  Sun,
} from "lucide-react";
import { Badge } from "@/components/ui/badge";
import logoUrl from "../../assets/logo.svg?url";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { translate } from "@/lib/i18n";
import type { DesktopState } from "@/lib/types";
import { cn } from "@/lib/utils";

interface ToolbarProps {
  state: DesktopState;
  isMac: boolean;
  showModels: boolean;
  settingsOpen: boolean;
  langMenuOpen?: boolean;
  onLangMenuOpenChange?: (open: boolean) => void;
  onOpenSettings: () => void;
  onSelectDevice: (id: string) => void;
  onRefreshDevices: () => void;
  onMuteVoice: () => void;
  onSetLocale: (locale: string | null) => void;
  onSetTheme: (theme: string) => void;
}

export function Toolbar({
  state,
  isMac,
  showModels,
  settingsOpen,
  langMenuOpen,
  onLangMenuOpenChange,
  onOpenSettings,
  onSelectDevice,
  onRefreshDevices,
  onMuteVoice,
  onSetLocale,
  onSetTheme,
}: ToolbarProps) {
  const { i18n, view } = state;
  const t = (key: string) => translate(i18n, key);
  const { toolbar, onboarding } = view;
  const { ai } = view.settings;
  const modelsTitle = t("models.title");
  const modelLabel = ai?.provider === "omlx"
    ? `oMLX · ${ai.model.split("/").at(-1)}`
    : state.snapshot.cloud_active ? "Skydive" : modelsTitle;
  const currentLocale =
    i18n.locales.find((l) => l.code === i18n.locale)?.native_name || "English";

  const dotColor = {
    idle: "bg-zinc-400 dark:bg-zinc-600",
    online: "bg-zinc-700 dark:bg-zinc-300",
    live: "bg-success",
    connecting: "bg-warning animate-pulse",
    warning: "bg-warning",
    error: "bg-danger",
  }[toolbar.dot];

  return (
    <header
      data-tauri-drag-region
      className={cn(
        "drag-region relative z-30 flex h-12 shrink-0 items-center justify-between gap-3 border-b border-border bg-background/85 px-4 backdrop-blur-xl",
        isMac && "pl-[84px]",
      )}
    >
      <div data-tauri-drag-region className="flex min-w-0 items-center gap-2.5">
        <img
          src={logoUrl}
          alt=""
          width={24}
          height={24}
          draggable={false}
          className="h-6 w-6 shrink-0 select-none rounded-[6px] object-contain"
        />
        <span className="text-[14.5px] font-semibold tracking-[-0.02em] text-foreground">
          skyphone
        </span>
        {showModels ? (
          <button
            type="button"
            id="models-btn"
            aria-haspopup="dialog"
            aria-label={`${modelsTitle} · ${ai?.provider === "omlx" ? modelLabel : "Skydive"}`}
            aria-expanded={settingsOpen}
            title={ai?.provider === "omlx" ? modelLabel : `${modelsTitle} · Skydive`}
            onClick={onOpenSettings}
            className="no-drag inline-flex h-6 min-w-0 max-w-[232px] items-center gap-1.5 rounded-full border border-border bg-card px-2.5 text-[11px] font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground"
          >
            {(view.settings.ai_busy || state.snapshot.cloud_active) && (
              <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-success" />
            )}
            <span className="truncate">{modelLabel}</span>
            <ChevronDown className="h-3 w-3 shrink-0" />
          </button>
        ) : state.snapshot.cloud_active && (
          <Badge variant="outline" className="hidden text-[10px] font-medium sm:inline-flex">
            Skydive
          </Badge>
        )}
      </div>

      <div className="no-drag flex min-w-0 items-center gap-1.5">
        {toolbar.voice_active && (
          <button
            type="button"
            onClick={onMuteVoice}
            className="hidden h-7 max-w-[180px] items-center gap-2 truncate rounded-full border border-border bg-card px-2.5 text-[11px] font-medium text-foreground shadow-sm transition-colors hover:bg-accent md:inline-flex"
          >
            <span className="flex items-center gap-[2px] text-foreground" aria-hidden="true">
              {[0, 1, 2, 3].map((i) => (
                <span
                  key={i}
                  className="wave-bar"
                  style={{ animationDelay: `${i * 0.14}s`, height: `${6 + (i % 2) * 5}px` }}
                />
              ))}
            </span>
            <span className="truncate">{toolbar.voice_label}</span>
          </button>
        )}

        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <button
              id="device-trigger"
              type="button"
              className="inline-flex h-7 max-w-[210px] items-center gap-1.5 rounded-lg border border-border bg-card px-2.5 text-[11.5px] font-medium text-foreground shadow-[0_1px_2px_rgba(0,0,0,0.03)] transition-colors duration-150 hover:bg-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
            >
              <span className={cn("h-1.5 w-1.5 shrink-0 rounded-full", dotColor)} />
              <Smartphone className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
              <span id="device-pill-label" className="truncate">
                {toolbar.device_label}
              </span>
              {toolbar.connection_label && (
                <span className="hidden shrink-0 rounded bg-secondary px-1 py-px font-mono text-[9.5px] text-muted-foreground lg:inline">
                  {toolbar.connection_label}
                </span>
              )}
              <ChevronDown className="h-3 w-3 shrink-0 text-muted-foreground" />
            </button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end" className="w-72" aria-label={t("toolbar.devices")}>
            <div className="flex items-center justify-between pr-1">
              <DropdownMenuLabel>{t("toolbar.devices")}</DropdownMenuLabel>
              <Button
                variant="ghost"
                size="icon-sm"
                disabled={onboarding.refreshing}
                onClick={(e) => {
                  e.preventDefault();
                  onRefreshDevices();
                }}
                aria-label={t("toolbar.refresh")}
              >
                <RefreshCw className={cn(onboarding.refreshing && "animate-spin")} />
              </Button>
            </div>
            {onboarding.devices.length === 0 ? (
              <div className="px-2.5 py-3 text-[11.5px] text-muted-foreground">
                {t("toast.noOnlineDevices")}
              </div>
            ) : (
              onboarding.devices.map((d) => (
                <DropdownMenuItem
                  key={d.id}
                  disabled={!d.selectable}
                  onSelect={() => d.selectable && onSelectDevice(d.id)}
                  className="flex items-start gap-2.5 py-2"
                >
                  <Smartphone className="mt-0.5 h-4 w-4 text-muted-foreground" />
                  <div className="min-w-0 flex-1">
                    <div className="truncate font-medium text-foreground">{d.name}</div>
                    <div className="truncate text-[11px] text-muted-foreground">{d.detail}</div>
                  </div>
                  {d.is_selected ? (
                    <Check className="mt-0.5 h-3.5 w-3.5 text-foreground" />
                  ) : (
                    <Badge
                      variant={
                        d.status === "unauthorized"
                          ? "warning"
                          : d.is_online
                            ? "secondary"
                            : "outline"
                      }
                      className="mt-0.5 shrink-0 text-[9.5px]"
                    >
                      {d.is_online ? d.connection_label : d.status_label}
                    </Badge>
                  )}
                </DropdownMenuItem>
              ))
            )}
            <DropdownMenuSeparator />
            <p className="px-2.5 py-1 text-[10.5px] leading-relaxed text-muted-foreground">
              {t("device.popoverFootnote")}
            </p>
          </DropdownMenuContent>
        </DropdownMenu>

        <DropdownMenu open={langMenuOpen} onOpenChange={onLangMenuOpenChange}>
          <Tooltip>
            <TooltipTrigger asChild>
              <DropdownMenuTrigger asChild>
                <button
                  id="language-trigger"
                  type="button"
                  aria-label={t("toolbar.language")}
                  className="inline-flex h-7 items-center gap-1 rounded-lg border border-transparent px-2 text-[11.5px] font-medium text-muted-foreground transition-colors duration-150 hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
                >
                  <Globe className="h-3.5 w-3.5" />
                  <span className="hidden max-w-[72px] truncate xl:inline">{currentLocale}</span>
                  <ChevronDown className="h-3 w-3 opacity-70" />
                </button>
              </DropdownMenuTrigger>
            </TooltipTrigger>
            <TooltipContent>{t("toolbar.language")}</TooltipContent>
          </Tooltip>
          <DropdownMenuContent
            id="language-menu"
            align="end"
            className="w-52"
            aria-label={t("toolbar.language")}
          >
            <DropdownMenuLabel>{t("toolbar.language")}</DropdownMenuLabel>
            <DropdownMenuCheckboxItem
              checked={!i18n.preference || i18n.preference === "system"}
              onCheckedChange={() => onSetLocale(null)}
            >
              <span className="truncate">
                {translate(i18n, "settings.languageAuto", { language: currentLocale })}
              </span>
            </DropdownMenuCheckboxItem>
            <DropdownMenuSeparator />
            {i18n.locales.map((loc) => (
              <DropdownMenuCheckboxItem
                key={loc.code}
                lang={loc.bcp47}
                data-lang={loc.code}
                checked={i18n.preference === loc.code}
                onCheckedChange={() => onSetLocale(loc.code)}
              >
                <span className="flex w-full items-center justify-between gap-2">
                  <span>{loc.native_name}</span>
                  <span className="font-mono text-[10px] uppercase text-muted-foreground">
                    {loc.code}
                  </span>
                </span>
              </DropdownMenuCheckboxItem>
            ))}
          </DropdownMenuContent>
        </DropdownMenu>

        <DropdownMenu>
          <Tooltip>
            <TooltipTrigger asChild>
              <DropdownMenuTrigger asChild>
                <Button
                  variant="ghost"
                  size="icon"
                  className="h-7 w-7"
                  aria-label={t("toolbar.theme")}
                >
                  {view.settings.theme === "dark" ? (
                    <Moon className="h-3.5 w-3.5" />
                  ) : view.settings.theme === "light" ? (
                    <Sun className="h-3.5 w-3.5" />
                  ) : (
                    <Laptop className="h-3.5 w-3.5" />
                  )}
                </Button>
              </DropdownMenuTrigger>
            </TooltipTrigger>
            <TooltipContent>{t("toolbar.theme")}</TooltipContent>
          </Tooltip>
          <DropdownMenuContent align="end" className="w-40">
            <DropdownMenuLabel>{t("toolbar.theme")}</DropdownMenuLabel>
            {(["light", "dark", "system"] as const).map((mode) => (
              <DropdownMenuItem key={mode} onSelect={() => onSetTheme(mode)}>
                {mode === "light" ? (
                  <Sun />
                ) : mode === "dark" ? (
                  <Moon />
                ) : (
                  <Laptop />
                )}
                <span className="flex-1">{t(`settings.themeOptions.${mode}`)}</span>
                {view.settings.theme === mode && <Check />}
              </DropdownMenuItem>
            ))}
          </DropdownMenuContent>
        </DropdownMenu>

        <Tooltip>
          <TooltipTrigger asChild>
            <Button
              id="settings-btn"
              variant="ghost"
              size="icon"
              onClick={onOpenSettings}
              aria-label={t("toolbar.settings")}
              aria-expanded={settingsOpen}
              className={cn("h-7 w-7", settingsOpen && "bg-accent text-foreground")}
            >
              <Settings2 className="h-4 w-4" />
            </Button>
          </TooltipTrigger>
          <TooltipContent>{t("toolbar.settings")} (⌘,)</TooltipContent>
        </Tooltip>
      </div>
    </header>
  );
}
