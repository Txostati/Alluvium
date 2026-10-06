import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, X } from "lucide-react";
import { useTranslation } from "react-i18next";

export function TitleBar() {
  const appWindow = getCurrentWindow();
  const { t } = useTranslation();

  return (
    <div
      data-tauri-drag-region
      className="flex items-center justify-between h-10 px-4 bg-background shrink-0"
    >
      {/* Left: App name + icon */}
      <div className="flex items-center gap-2.5 pointer-events-none pl-1">
        <img src="/logo.svg" alt="Alluvium Logo" className="w-7 h-7 rounded-xl drop-shadow-md border border-white/5" />
        <span className="text-base font-bold tracking-tight gradient-text">Alluvium</span>
      </div>

      {/* Center: drag region */}
      <div className="flex-1" data-tauri-drag-region />

      {/* Right: window controls */}
      <div className="flex items-center gap-0.5" style={{ WebkitAppRegion: "no-drag" } as React.CSSProperties}>
        <button
          onClick={() => appWindow.minimize()}
          title={t("titlebar.minimize")}
          className="w-8 h-8 flex items-center justify-center rounded-md text-zinc-500 hover:text-zinc-200 hover:bg-zinc-700/50 transition-colors"
        >
          <Minus className="w-3.5 h-3.5" />
        </button>
        <button
          onClick={() => appWindow.toggleMaximize()}
          title={t("titlebar.maximize")}
          className="w-8 h-8 flex items-center justify-center rounded-md text-zinc-500 hover:text-zinc-200 hover:bg-zinc-700/50 transition-colors"
        >
          <Square className="w-3 h-3" />
        </button>
        <button
          onClick={() => appWindow.close()}
          title={t("titlebar.close")}
          className="w-8 h-8 flex items-center justify-center rounded-md text-zinc-500 hover:text-white hover:bg-red-600/80 transition-colors"
        >
          <X className="w-3.5 h-3.5" />
        </button>
      </div>
    </div>
  );
}
