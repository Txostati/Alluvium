import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Settings, Folder, Cpu, Globe, FileText, Save, CheckCircle, Shield } from "lucide-react";
import { useSettingsStore } from "@/store/useSettingsStore";
import { checkBinaryVersions, updateYtdlp } from "@/lib/tauri";
import type { AppSettings, BinaryVersions } from "@/types/download";
import { cn } from "@/lib/utils";
import i18n from "@/i18n";
import { Toggle } from "@/components/ui/Toggle";
import { Select } from "@/components/ui/Select";

type Tab = "general" | "metadata" | "network" | "binaries" | "sponsorblock";

export function SettingsPage() {
  const { t } = useTranslation();
  const { settings, update } = useSettingsStore();
  const [tab, setTab] = useState<Tab>("general");
  const [saved, setSaved] = useState(false);
  const [versions, setVersions] = useState<BinaryVersions | null>(null);
  const [checkingVersions, setCheckingVersions] = useState(false);

  if (!settings) return null;

  const handleSave = async () => {
    await update(settings);
    setSaved(true);
    setTimeout(() => setSaved(false), 2000);
  };

  const patch = (p: Partial<AppSettings>) => update(p);

  const handleCheckVersions = async () => {
    setCheckingVersions(true);
    try {
      const v = await checkBinaryVersions();
      setVersions(v);
    } finally {
      setCheckingVersions(false);
    }
  };

  const handleLanguageChange = (lang: string) => {
    const activeLang = lang === "system" ? navigator.language.split("-")[0] : lang;
    i18n.changeLanguage(activeLang);
    localStorage.setItem("alluvium-language", lang);
    update({ language: lang });
  };

  const tabs: { id: Tab; label: string; icon: React.ElementType }[] = [
    { id: "general", label: t("settings.tabs.general"), icon: Settings },
    { id: "metadata", label: t("settings.tabs.metadata"), icon: FileText },
    { id: "network", label: t("settings.tabs.network"), icon: Globe },
    { id: "binaries", label: t("settings.tabs.binaries"), icon: Cpu },
    { id: "sponsorblock", label: t("settings.tabs.sponsorblock"), icon: Shield },
  ];

  return (
    <div className="flex flex-col h-full bg-background">
      {/* Header */}
      <div className="flex items-center justify-between px-8 h-[88px] shrink-0 border-b border-border">
        <div className="flex items-center gap-3">
          <div className="w-8 h-8 rounded-lg bg-primary/10 flex items-center justify-center">
            <Settings className="w-4 h-4 text-primary" />
          </div>
          <h1 className="text-xl font-semibold text-foreground">{t("settings.title")}</h1>
        </div>
        <button
          onClick={handleSave}
          className="flex items-center gap-2 px-5 py-2.5 rounded-lg bg-primary hover:bg-primary/90 text-primary-foreground text-sm font-medium transition-all shadow-sm"
        >
          {saved ? <CheckCircle className="w-4 h-4" /> : <Save className="w-4 h-4" />}
          {saved ? t("settings.saved") : t("common.save")}
        </button>
      </div>

      <div className="flex flex-1 overflow-hidden">
        {/* Sidebar */}
        <div className="w-64 shrink-0 border-r border-border p-4 space-y-1">
          {tabs.map(({ id, label, icon: Icon }) => (
            <button
              key={id}
              onClick={() => setTab(id)}
              className={cn(
                "w-full flex items-center gap-3 px-3 py-2.5 rounded-lg text-sm font-medium transition-all duration-200 select-none",
                tab === id
                  ? "bg-primary text-primary-foreground shadow-sm"
                  : "text-muted-foreground hover:text-foreground hover:bg-muted/50"
              )}
            >
              <Icon className={cn("w-4 h-4 shrink-0")} />
              <span className="truncate">{label}</span>
            </button>
          ))}
        </div>

        {/* Content Area */}
        <div className="flex-1 overflow-y-auto px-10 py-8 bg-background">
          <div className="max-w-3xl w-full grid">
            
            <div className={cn("col-start-1 row-start-1 space-y-8 transition-opacity duration-200", tab === "general" ? "opacity-100 z-10" : "opacity-0 z-0 pointer-events-none")}>
                <Section title={t("settings.tabs.general")}>
                  <SettingRow label={t("settings.general.output_dir")} hint={t("settings.general.output_dir_hint")}>
                    <div className="flex gap-2 max-w-[280px] w-full">
                      <input
                        value={settings.outputDir}
                        onChange={(e) => patch({ outputDir: e.target.value })}
                        className="flex-1 field-input"
                      />
                      <button className="px-3 py-2 rounded-lg bg-secondary text-secondary-foreground hover:bg-secondary/80 transition-colors border border-border">
                        <Folder className="w-4 h-4" />
                      </button>
                    </div>
                  </SettingRow>

                  <SettingRow label={t("settings.general.theme")}>
                    <Select
                      value={settings.theme}
                      onChange={(val) => patch({ theme: val as "dark" | "light" | "system" })}
                      className="w-56"
                      options={[
                        { value: "dark", label: t("settings.general.theme_dark") },
                        { value: "light", label: t("settings.general.theme_light") },
                        { value: "system", label: t("settings.general.theme_system") }
                      ]}
                    />
                  </SettingRow>

                  <SettingRow label={t("settings.general.language")}>
                    <Select
                      value={settings.language}
                      onChange={(val) => handleLanguageChange(val)}
                      className="w-56"
                      options={[
                        { value: "system", label: t("settings.general.theme_system") || "System" },
                        { value: "en", label: "English" },
                        { value: "zh", label: "Chinese" },
                        { value: "fr", label: "French" },
                        { value: "de", label: "German" },
                        { value: "it", label: "Italian" },
                        { value: "ja", label: "Japanese" },
                        { value: "ko", label: "Korean" },
                        { value: "pl", label: "Polish" },
                        { value: "pt", label: "Portuguese" },
                        { value: "ru", label: "Russian" },
                        { value: "es", label: "Spanish" },
                        { value: "tr", label: "Türkçe" }
                      ]}
                    />
                  </SettingRow>
                  
                  <SettingRow label={t("settings.general.accent_color") || "Accent Color"}>
                    <Select
                      value={settings.accentColor || "blue"}
                      onChange={(val) => patch({ accentColor: val })}
                      className="w-56"
                      options={[
                        { value: "blue", label: t("settings.colors.blue") || "Blue" },
                        { value: "turquoise", label: t("settings.colors.turquoise") || "Turquoise" },
                        { value: "violet", label: t("settings.colors.violet") || "Violet" },
                        { value: "amber", label: t("settings.colors.amber") || "Amber" },
                        { value: "rose", label: t("settings.colors.rose") || "Rose" },
                        { value: "emerald", label: t("settings.colors.emerald") || "Emerald" }
                      ]}
                    />
                  </SettingRow>
                </Section>
                <Section title={t("settings.general.downloads_concurrency")}>
                  <SettingRow label={t("settings.general.max_concurrent")}>
                    <input
                      type="number" min={1} max={10}
                      value={settings.maxConcurrent}
                      onChange={(e) => patch({ maxConcurrent: parseInt(e.target.value) || 1 })}
                      className="field-input w-24 text-center"
                    />
                  </SettingRow>
                  <SettingRow label={t("settings.general.fragment_concurrency")}>
                    <input
                      type="number" min={1} max={32}
                      value={settings.fragmentConcurrency}
                      onChange={(e) => patch({ fragmentConcurrency: parseInt(e.target.value) || 4 })}
                      className="field-input w-24 text-center"
                    />
                  </SettingRow>
                  <SettingRow label={t("settings.general.filename_template")} hint={t("settings.general.filename_hint")}>
                    <input
                      value={settings.writeFilenameTemplate}
                      onChange={(e) => patch({ writeFilenameTemplate: e.target.value })}
                      className="field-input font-mono text-xs w-72"
                    />
                  </SettingRow>
                </Section>
            </div>

            <div className={cn("col-start-1 row-start-1 space-y-8 transition-opacity duration-200", tab === "metadata" ? "opacity-100 z-10" : "opacity-0 z-0 pointer-events-none")}>
              <Section title={t("download.metadata.label")}>
                <SettingRow label={t("download.metadata.embed_metadata")}>
                  <Toggle 
                    checked={settings.defaultMetadata?.embedMetadata ?? true}
                    onChange={(checked) => patch({ defaultMetadata: { ...settings.defaultMetadata, embedMetadata: checked } })}
                  />
                </SettingRow>
                <SettingRow label={t("download.metadata.embed_chapters")}>
                  <Toggle 
                    checked={settings.defaultMetadata?.embedChapters ?? true}
                    onChange={(checked) => patch({ defaultMetadata: { ...settings.defaultMetadata, embedChapters: checked } })}
                  />
                </SettingRow>
                <SettingRow label={t("download.metadata.split_chapters")} hint={t("download.metadata.split_chapters_hint")}>
                  <Toggle 
                    checked={settings.defaultMetadata?.splitChapters ?? false}
                    onChange={(checked) => patch({ defaultMetadata: { ...settings.defaultMetadata, splitChapters: checked } })}
                  />
                </SettingRow>
                <SettingRow label={t("download.metadata.embed_thumbnail")}>
                  <Toggle 
                    checked={settings.defaultMetadata?.embedThumbnail ?? false}
                    onChange={(checked) => patch({ defaultMetadata: { ...settings.defaultMetadata, embedThumbnail: checked } })}
                  />
                </SettingRow>
                <SettingRow label={t("download.metadata.export_description")}>
                  <Toggle 
                    checked={settings.defaultMetadata?.exportDescription ?? false}
                    onChange={(checked) => patch({ defaultMetadata: { ...settings.defaultMetadata, exportDescription: checked } })}
                  />
                </SettingRow>
              </Section>
            </div>

            <div className={cn("col-start-1 row-start-1 space-y-8 transition-opacity duration-200", tab === "network" ? "opacity-100 z-10" : "opacity-0 z-0 pointer-events-none")}>
              <Section title={t("settings.tabs.network")}>
                <SettingRow label={t("settings.network.proxy")} hint={t("settings.network.proxy_placeholder")}>
                  <input
                    value={settings.proxy ?? ""}
                    onChange={(e) => patch({ proxy: e.target.value || undefined })}
                    placeholder="http://host:port"
                    className="field-input max-w-[280px] w-full"
                  />
                </SettingRow>
                <SettingRow label={t("settings.network.speed_limit")} hint={t("settings.network.speed_limit_placeholder")}>
                  <input
                    value={settings.speedLimit ?? ""}
                    onChange={(e) => patch({ speedLimit: e.target.value || undefined })}
                    placeholder="e.g. 5M, 500K"
                    className="field-input max-w-[200px] w-full"
                  />
                </SettingRow>
                <SettingRow label={t("settings.network.rate_limit")}>
                  <Toggle 
                    checked={settings.rateLimitRequests}
                    onChange={(checked) => patch({ rateLimitRequests: checked })}
                  />
                </SettingRow>
                
                <SettingRow label={t("download.cookies.label")} hint={t("download.cookies.browser_hint")}>
                  <div className="flex gap-2 w-full">
                    <Select
                      value={
                        settings.cookies?.source && "browser" in settings.cookies.source
                          ? settings.cookies.source.browser
                          : settings.cookies?.source && "file" in settings.cookies.source
                          ? "file"
                          : "none"
                      }
                      onChange={(val) => {
                        if (val === "none") {
                          patch({ cookies: undefined });
                        } else if (val === "file") {
                          patch({ cookies: { source: { file: "" } } });
                        } else {
                          patch({ cookies: { source: { browser: val } } });
                        }
                      }}
                      className="w-48"
                      options={[
                        { value: "none", label: "None" },
                        { value: "firefox", label: "Firefox" },
                        { value: "chrome", label: "Chrome" },
                        { value: "brave", label: "Brave" },
                        { value: "edge", label: "Edge" },
                        { value: "safari", label: "Safari" },
                        { value: "opera", label: "Opera" },
                        { value: "vivaldi", label: "Vivaldi" },
                        { value: "file", label: t("download.cookies.from_file") }
                      ]}
                    />
                    
                    {settings.cookies?.source && "file" in settings.cookies.source && (
                      <input
                        value={settings.cookies.source.file}
                        onChange={(e) => patch({ cookies: { source: { file: e.target.value } } })}
                        placeholder="/path/to/cookies.txt"
                        className="flex-1 field-input min-w-[200px]"
                      />
                    )}
                  </div>
                </SettingRow>
              </Section>
            </div>

            <div className={cn("col-start-1 row-start-1 space-y-8 transition-opacity duration-200", tab === "sponsorblock" ? "opacity-100 z-10" : "opacity-0 z-0 pointer-events-none")}>
              <Section title={t("settings.sponsorblock.description")}>
                <div className="space-y-3">
                  {[
                    "sponsor",
                    "intro",
                    "outro",
                    "selfpromo",
                    "interaction",
                    "music_offtopic",
                    "preview",
                    "filler"
                  ].map((category) => {
                    const removeCategories = settings.sponsorBlockDefault?.removeCategories || [];
                    const markCategories = settings.sponsorBlockDefault?.markCategories || [];
                    
                    const val = removeCategories.includes(category)
                      ? "remove"
                      : markCategories.includes(category)
                      ? "mark"
                      : "ignore";

                    return (
                      <div key={category} className="flex items-center justify-between p-3 rounded-lg bg-secondary/20 border border-border">
                        <span className="text-sm font-medium text-foreground">
                          {t(`download.sponsor_block.${category}`)}
                        </span>
                        <Select
                          value={val}
                          onChange={(newVal) => {
                            let newRemove = removeCategories.filter(c => c !== category);
                            let newMark = markCategories.filter(c => c !== category);
                            
                            if (newVal === "remove") newRemove.push(category);
                            if (newVal === "mark") newMark.push(category);
                            
                            patch({
                              sponsorBlockDefault: {
                                removeCategories: newRemove,
                                markCategories: newMark
                              }
                            });
                          }}
                          className="w-40"
                          options={[
                            { value: "ignore", label: "Ignore" },
                            { value: "remove", label: t("settings.sponsorblock.action_remove") },
                            { value: "mark", label: t("settings.sponsorblock.action_mark") }
                          ]}
                        />
                      </div>
                    );
                  })}
                </div>
              </Section>
            </div>

            <div className={cn("col-start-1 row-start-1 space-y-8 transition-opacity duration-200", tab === "binaries" ? "opacity-100 z-10" : "opacity-0 z-0 pointer-events-none")}>
              <Section title={t("settings.tabs.binaries")}>
                <div className="p-4 mb-2 bg-primary/5 border-b border-border/50 text-sm text-foreground/80 leading-relaxed">
                  Alluvium <strong>automatically downloads and manages</strong> all required components (yt-dlp, FFmpeg, Whisper) out of the box. 
                  You only need to specify paths below if you want to override the built-in components with your own custom installations. 
                  <strong>Leave these fields empty to use the auto-managed binaries!</strong>
                </div>
                {(["ytdlpPath", "ffmpegPath", "ffprobePath", "whisperPath"] as const).map((key) => {
                  const labelKey = key.replace("Path", "_path").replace(/([A-Z])/g, (m) => `_${m.toLowerCase()}`);
                  const versionKey = key.replace("Path", "").replace("ytdlp", "ytdlp").toLowerCase() as keyof BinaryVersions;
                  
                  return (
                    <div key={key} className="flex flex-col gap-2 py-3 border-b border-border/50 last:border-0">
                      <div className="flex items-center justify-between">
                        <span className="text-sm font-medium text-foreground">
                          {t(`settings.binaries.${labelKey.replace("ytdlp", "ytdlp")}`)}
                        </span>
                        {versions && (
                          <span className={cn(
                            "text-xs font-semibold px-2 py-1 rounded-md",
                            versions[versionKey] ? "bg-emerald-500/10 text-emerald-500" : "bg-destructive/10 text-destructive"
                          )}>
                            {versions[versionKey]
                              ? t("settings.binaries.version_ok", { version: versions[versionKey]?.split(" ")[0] })
                              : t("settings.binaries.version_not_found")}
                          </span>
                        )}
                      </div>
                      <input
                        value={(settings[key] as string | undefined) ?? ""}
                        onChange={(e) => patch({ [key]: e.target.value || undefined })}
                        placeholder={t("settings.binaries.binary_hint")}
                        className="field-input font-mono text-xs w-full"
                      />
                    </div>
                  );
                })}
                <div className="flex items-center gap-3 pt-4">
                  <button
                    onClick={handleCheckVersions}
                    disabled={checkingVersions}
                    className="px-4 py-2 rounded-lg bg-secondary hover:bg-secondary/80 text-secondary-foreground text-sm font-medium transition-colors"
                  >
                    {t("settings.binaries.check_versions")}
                  </button>
                  <button
                    onClick={updateYtdlp}
                    className="px-4 py-2 rounded-lg bg-secondary hover:bg-secondary/80 text-secondary-foreground text-sm font-medium transition-colors"
                  >
                    {t("settings.binaries.update_ytdlp")}
                  </button>
                </div>
              </Section>
            </div>


          </div>
        </div>
      </div>
    </div>
  );
}

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section className="mb-10">
      <h2 className="text-sm font-semibold text-primary mb-4 uppercase tracking-wider">{title}</h2>
      <div className="bg-card border border-border rounded-xl shadow-sm">
        {children}
      </div>
    </section>
  );
}

function SettingRow({ label, hint, children }: { label: string; hint?: string; children: React.ReactNode }) {
  return (
    <div className="flex items-center justify-between p-4 border-b border-border last:border-0 hover:bg-muted/10 transition-colors first:rounded-t-xl last:rounded-b-xl">
      <div className="flex flex-col gap-1 pr-6 flex-1">
        <label className="text-sm font-medium text-foreground">{label}</label>
        {hint && <p className="text-[12px] text-muted-foreground">{hint}</p>}
      </div>
      <div className="shrink-0 flex items-center justify-end">
        {children}
      </div>
    </div>
  );
}
