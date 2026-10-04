import { useEffect, useState } from "react";
import { useQueueStore } from "@/store/useQueueStore";
import { useSettingsStore } from "@/store/useSettingsStore";

import { AppShell } from "@/components/layout/AppShell";

export type View = "queue" | "history" | "settings" | "subtitle-generator";

export default function App() {
  const [view, setView] = useState<View>("queue");
  const { initListeners } = useQueueStore();

  const { load: loadSettings, settings } = useSettingsStore();

  useEffect(() => {
    let cleanup: (() => void) | undefined;


    const init = async () => {
      await loadSettings();
      cleanup = await initListeners();

    };
    init();

    return () => {
      cleanup?.();

    };
  }, []);

  useEffect(() => {
    if (!settings) return;
    
    // Apply theme
    const isDark = settings.theme === "dark" || 
      (settings.theme === "system" && window.matchMedia("(prefers-color-scheme: dark)").matches);
    document.documentElement.classList.toggle("light", !isDark);

    // Apply accent color
    const root = document.documentElement;
    if (!settings.accentColor || settings.accentColor === "turquoise") {
      root.style.removeProperty("--primary");
      root.style.removeProperty("--ring");
    } else {
      const colors: Record<string, string> = {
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
  }, [settings?.theme, settings?.accentColor]);

  return <AppShell view={view} setView={setView} />;
}
