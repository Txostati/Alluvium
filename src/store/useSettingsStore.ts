import { create } from "zustand";
import type { AppSettings } from "@/types/download";
import { getSettings, saveSettings } from "@/lib/tauri";

interface SettingsStore {
  settings: AppSettings | null;
  loading: boolean;
  load: () => Promise<void>;
  update: (patch: Partial<AppSettings>) => Promise<void>;
}

const DEFAULT_SETTINGS: AppSettings = {
  outputDir: "",
  maxConcurrent: 3,
  fragmentConcurrency: 4,
  theme: "dark",
  language: "en",

  writeFilenameTemplate: "%(title)s.%(ext)s",
  rateLimitRequests: false,
  accentColor: "turquoise",
  defaultMetadata: {
    embedMetadata: true,
    embedChapters: true,
    embedThumbnail: false,
    exportThumbnail: false,
    exportDescription: false,
    exportInfoJson: false,
    splitChapters: false,
  },
};

export const useSettingsStore = create<SettingsStore>((set, get) => ({
  settings: null,
  loading: false,

  load: async () => {
    set({ loading: true });
    try {
      const settings = await getSettings();
      set({ settings, loading: false });
    } catch {
      set({ settings: DEFAULT_SETTINGS, loading: false });
    }
  },

  update: async (patch) => {
    const current = get().settings ?? DEFAULT_SETTINGS;
    const updated = { ...current, ...patch };
    set({ settings: updated });
    try {
      await saveSettings(updated);
    } catch (e) {
      console.error("Failed to save settings", e);
    }
  },
}));
