import { useEffect, useState } from "react";
import { useQueueStore } from "@/store/useQueueStore";
import { useSettingsStore } from "@/store/useSettingsStore";

import { AppShell } from "@/components/layout/AppShell";
import { SetupWizardModal } from "@/components/layout/SetupWizardModal";
import { getCurrentWindow } from "@tauri-apps/api/window";
import i18n from "@/i18n";

export type View = "queue" | "history" | "settings" | "subtitle-generator";

export default function App() {
  const [view, setView] = useState<View>("queue");
  const { initListeners } = useQueueStore();

  const { load: loadSettings, settings } = useSettingsStore();

  useEffect(() => {
    let disposed = false;
    let cleanup: (() => void) | undefined;
    let resizeTimer: number | undefined;

    const init = async () => {
      await loadSettings();
      if (disposed) return;

      const unlistenQueue = await initListeners();
      if (disposed) {
        unlistenQueue();
        return;
      }

      const appWindow = getCurrentWindow();

      const checkMaximized = async () => {
        try {
          const maximized = await appWindow.isMaximized();
          if (!disposed) {
            document.getElementById("root")?.classList.toggle("maximized", maximized);
          }
        } catch (e) {
          console.error("Failed to check maximized state", e);
        }
      };

      const debouncedCheck = () => {
        if (resizeTimer !== undefined) window.clearTimeout(resizeTimer);
        resizeTimer = window.setTimeout(checkMaximized, 120);
      };

      const unlistenResize = await appWindow.onResized(debouncedCheck);
      if (disposed) {
        unlistenQueue();
        unlistenResize();
        return;
      }

      await checkMaximized();

      cleanup = () => {
        unlistenQueue();
        unlistenResize();
      };
    };
    init();

    return () => {
      disposed = true;
      if (resizeTimer !== undefined) window.clearTimeout(resizeTimer);
      cleanup?.();
    };
  }, []);

  useEffect(() => {
    if (!settings) return;
    
    // Apply theme
    const mediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
    const applyTheme = () => {
      const isDark =
        settings.theme === "dark" ||
        (settings.theme === "system" && mediaQuery.matches);
      document.documentElement.classList.toggle("light", !isDark);
    };
    applyTheme();
    mediaQuery.addEventListener("change", applyTheme);

    // Apply language
    const langPref = settings.language || "system";
    const activeLang =
      langPref === "system" ? navigator.language.split("-")[0] : langPref;
    if (i18n.language !== activeLang) {
      i18n.changeLanguage(activeLang);
    }

    // Apply accent color
    const root = document.documentElement;
    if (!settings.accentColor || settings.accentColor === "blue") {
      root.style.removeProperty("--primary");
      root.style.removeProperty("--ring");
    } else {
      const colors: Record<string, string> = {
        turquoise: "174 72% 56%",
        violet: "263 70% 60%",
        blue: "217 91% 60%",
        emerald: "142 71% 45%",
        rose: "346 87% 60%",
        amber: "38 92% 50%",
      };
      const c = colors[settings.accentColor];
      if (c) {
        root.style.setProperty("--primary", c);
        root.style.setProperty("--ring", c);
      }
    }

    return () => mediaQuery.removeEventListener("change", applyTheme);
  }, [settings?.theme, settings?.accentColor, settings?.language]);

  return (
    <>
      <SetupWizardModal />
      <AppShell view={view} setView={setView} />
    </>
  );
}
