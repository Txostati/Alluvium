import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, Copy, X, ChevronDown, ChevronUp, Maximize2, Minimize2 } from "lucide-react";
import { useTranslation } from "react-i18next";
import { getPlatformInfo, type PlatformInfo } from "@/lib/tauri";
import { cn } from "@/lib/utils";

function detectInitialPlatform(): PlatformInfo {
  const ua = typeof navigator !== "undefined" ? navigator.userAgent.toLowerCase() : "";
  if (ua.includes("mac")) return { os: "macos", desktop: null };
  if (ua.includes("win")) return { os: "windows", desktop: null };
  return { os: "linux", desktop: null };
}

export function TitleBar() {
  const { t } = useTranslation();
  const [platform, setPlatform] = useState<PlatformInfo>(detectInitialPlatform);
  const [isMaximized, setIsMaximized] = useState(false);

  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    let resizeTimer: number | undefined;

    getPlatformInfo()
      .then((info) => {
        if (!disposed) setPlatform(info);
      })
      .catch(() => { /* keep UA fallback */ });

    const appWindow = getCurrentWindow();
    const syncMax = async () => {
      try {
        const maximized = await appWindow.isMaximized();
        if (!disposed) setIsMaximized(maximized);
      } catch { /* ignore */ }
    };

    const debouncedSyncMax = () => {
      if (resizeTimer !== undefined) window.clearTimeout(resizeTimer);
      resizeTimer = window.setTimeout(syncMax, 120);
    };

    syncMax();
    appWindow.onResized(debouncedSyncMax).then((fn) => {
      if (disposed) {
        fn();
      } else {
        unlisten = fn;
      }
    });

    return () => {
      disposed = true;
      if (resizeTimer !== undefined) window.clearTimeout(resizeTimer);
      unlisten?.();
    };
  }, []);

  const handleMinimize = () => getCurrentWindow().minimize();
  const handleToggleMaximize = () => getCurrentWindow().toggleMaximize();
  const handleClose = () => getCurrentWindow().close();

  const isMac = platform.os === "macos";
  const isWindows = platform.os === "windows";
  const isKde = platform.os === "linux" && Boolean(platform.desktop?.includes("kde") || platform.desktop?.includes("plasma"));

  const noDragStyle = { WebkitAppRegion: "no-drag" } as React.CSSProperties;

  const wordmark = (
    <div className="flex items-center pointer-events-none select-none">
      <img
        src="/wordmark-dark-24.png"
        srcSet="/wordmark-dark-24.png 1x, /wordmark-dark-48.png 2x, /wordmark-dark-72.png 3x"
        width={108}
        height={24}
        alt="Alluvium"
        className="h-6 w-auto object-contain block [.light_&]:hidden"
      />
      <img
        src="/wordmark-light-24.png"
        srcSet="/wordmark-light-24.png 1x, /wordmark-light-48.png 2x, /wordmark-light-72.png 3x"
        width={108}
        height={24}
        alt="Alluvium"
        className="h-6 w-auto object-contain hidden [.light_&]:block"
      />
    </div>
  );

  // macOS: authentic left-aligned traffic lights + centered wordmark
  if (isMac) {
    return (
      <div
        data-tauri-drag-region
        onDoubleClick={handleToggleMaximize}
        className="relative flex items-center justify-between h-10 px-3.5 bg-background shrink-0"
      >
        <div
          className="group flex items-center gap-2 z-10"
          style={noDragStyle}
        >
          <button
            type="button"
            onClick={handleClose}
            title={t("titlebar.close")}
            aria-label={t("titlebar.close")}
            className="w-3 h-3 rounded-full bg-[#FF5F57] border border-black/15 flex items-center justify-center text-black/70 transition-transform active:scale-90"
          >
            <X className="w-2 h-2 stroke-[3] opacity-0 group-hover:opacity-100 transition-opacity" />
          </button>
          <button
            type="button"
            onClick={handleMinimize}
            title={t("titlebar.minimize")}
            aria-label={t("titlebar.minimize")}
            className="w-3 h-3 rounded-full bg-[#FEBC2E] border border-black/15 flex items-center justify-center text-black/70 transition-transform active:scale-90"
          >
            <Minus className="w-2 h-2 stroke-[3] opacity-0 group-hover:opacity-100 transition-opacity" />
          </button>
          <button
            type="button"
            onClick={handleToggleMaximize}
            title={t("titlebar.maximize")}
            aria-label={t("titlebar.maximize")}
            className="w-3 h-3 rounded-full bg-[#28C840] border border-black/15 flex items-center justify-center text-black/70 transition-transform active:scale-90"
          >
            {isMaximized ? (
              <Minimize2 className="w-2 h-2 stroke-[3] opacity-0 group-hover:opacity-100 transition-opacity" />
            ) : (
              <Maximize2 className="w-2 h-2 stroke-[3] opacity-0 group-hover:opacity-100 transition-opacity" />
            )}
          </button>
        </div>

        <div className="absolute inset-0 flex items-center justify-center pointer-events-none">
          {wordmark}
        </div>

        <div className="w-14" data-tauri-drag-region />
      </div>
    );
  }

  // Windows 10/11: flush full-height Fluent caption buttons on top-right
  if (isWindows) {
    return (
      <div
        data-tauri-drag-region
        onDoubleClick={handleToggleMaximize}
        className="flex items-center justify-between h-10 pl-4 bg-background shrink-0"
      >
        <div className="pl-1">{wordmark}</div>

        <div className="flex-1 h-full" data-tauri-drag-region />

        <div className="flex items-stretch h-full" style={noDragStyle}>
          <button
            type="button"
            onClick={handleMinimize}
            title={t("titlebar.minimize")}
            aria-label={t("titlebar.minimize")}
            className="w-[46px] h-full flex items-center justify-center text-foreground/75 hover:text-foreground hover:bg-foreground/10 transition-colors"
          >
            <Minus className="w-3.5 h-3.5 stroke-[1.5]" />
          </button>
          <button
            type="button"
            onClick={handleToggleMaximize}
            title={t("titlebar.maximize")}
            aria-label={t("titlebar.maximize")}
            className="w-[46px] h-full flex items-center justify-center text-foreground/75 hover:text-foreground hover:bg-foreground/10 transition-colors"
          >
            {isMaximized ? (
              <Copy className="w-3 h-3 stroke-[1.5] -scale-x-100" />
            ) : (
              <Square className="w-3 h-3 stroke-[1.5]" />
            )}
          </button>
          <button
            type="button"
            onClick={handleClose}
            title={t("titlebar.close")}
            aria-label={t("titlebar.close")}
            className={cn(
              "w-[46px] h-full flex items-center justify-center text-foreground/75 hover:text-white hover:bg-[#C42B1C] transition-colors",
              !isMaximized && "rounded-tr-xl"
            )}
          >
            <X className="w-4 h-4 stroke-[1.5]" />
          </button>
        </div>
      </div>
    );
  }

  // Linux: KDE Plasma (Breeze) vs GNOME / Libadwaita circular controls
  return (
    <div
      data-tauri-drag-region
      onDoubleClick={handleToggleMaximize}
      className="flex items-center justify-between h-10 px-4 bg-background shrink-0"
    >
      <div className="pl-1">{wordmark}</div>

      <div className="flex-1 h-full" data-tauri-drag-region />

      {isKde ? (
        // KDE Plasma / Breeze circular window buttons
        <div className="flex items-center gap-1.5" style={noDragStyle}>
          <button
            type="button"
            onClick={handleMinimize}
            title={t("titlebar.minimize")}
            aria-label={t("titlebar.minimize")}
            className="w-6 h-6 flex items-center justify-center rounded-full text-foreground/70 hover:text-foreground hover:bg-foreground/12 transition-colors"
          >
            <ChevronDown className="w-3.5 h-3.5 stroke-[2]" />
          </button>
          <button
            type="button"
            onClick={handleToggleMaximize}
            title={t("titlebar.maximize")}
            aria-label={t("titlebar.maximize")}
            className="w-6 h-6 flex items-center justify-center rounded-full text-foreground/70 hover:text-foreground hover:bg-foreground/12 transition-colors"
          >
            {isMaximized ? (
              <Minimize2 className="w-3 h-3 stroke-[2]" />
            ) : (
              <ChevronUp className="w-3.5 h-3.5 stroke-[2]" />
            )}
          </button>
          <button
            type="button"
            onClick={handleClose}
            title={t("titlebar.close")}
            aria-label={t("titlebar.close")}
            className="w-6 h-6 flex items-center justify-center rounded-full text-foreground/75 hover:text-white hover:bg-red-500 transition-colors"
          >
            <X className="w-3.5 h-3.5 stroke-[2]" />
          </button>
        </div>
      ) : (
        // GNOME / Libadwaita circular headerbar buttons (Parabolic & Varia style)
        <div className="flex items-center gap-2" style={noDragStyle}>
          <button
            type="button"
            onClick={handleMinimize}
            title={t("titlebar.minimize")}
            aria-label={t("titlebar.minimize")}
            className="w-6 h-6 flex items-center justify-center rounded-full bg-foreground/[0.06] text-foreground/75 hover:text-foreground hover:bg-foreground/[0.15] active:bg-foreground/[0.22] transition-colors"
          >
            <Minus className="w-3 h-3 stroke-[2.2]" />
          </button>
          <button
            type="button"
            onClick={handleToggleMaximize}
            title={t("titlebar.maximize")}
            aria-label={t("titlebar.maximize")}
            className="w-6 h-6 flex items-center justify-center rounded-full bg-foreground/[0.06] text-foreground/75 hover:text-foreground hover:bg-foreground/[0.15] active:bg-foreground/[0.22] transition-colors"
          >
            {isMaximized ? (
              <Copy className="w-2.5 h-2.5 stroke-[2.2] -scale-x-100" />
            ) : (
              <Square className="w-2.5 h-2.5 stroke-[2.2]" />
            )}
          </button>
          <button
            type="button"
            onClick={handleClose}
            title={t("titlebar.close")}
            aria-label={t("titlebar.close")}
            className="w-6 h-6 flex items-center justify-center rounded-full bg-foreground/[0.06] text-foreground/75 hover:text-foreground hover:bg-foreground/[0.15] active:bg-foreground/[0.22] transition-colors"
          >
            <X className="w-3 h-3 stroke-[2.2]" />
          </button>
        </div>
      )}
    </div>
  );
}
