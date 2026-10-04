import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Settings, Folder, Cpu, Globe, Bot, Save, CheckCircle } from "lucide-react";
import { useSettingsStore } from "@/store/useSettingsStore";
import { checkBinaryVersions, updateYtdlp } from "@/lib/tauri";
import type { AppSettings, BinaryVersions } from "@/types/download";
import { cn } from "@/lib/utils";
import i18n from "@/i18n";
import { Toggle } from "@/components/ui/Toggle";

type Tab = "general" | "metadata" | "network" | "binaries";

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
    i18n.changeLanguage(lang);
    localStorage.setItem("alluvium-language", lang);
    update({ language: lang });
  };

  const tabs: { id: Tab; label: string; icon: React.ElementType }[] = [
    { id: "general", label: t("settings.tabs.general"), icon: Settings },
    { id: "metadata", label: t("settings.tabs.metadata"), icon: Bot },
    { id: "network", label: t("settings.tabs.network"), icon: Globe },
    { id: "binaries", label: t("settings.tabs.binaries"), icon: Cpu },
  ];

  return (
    <div className="flex flex-col h-full bg-background">
      {/* Header */}
      <div className="flex items-center justify-between px-8 py-5 border-b border-border">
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
          <div className="max-w-3xl w-full space-y-8">
            
            {tab === "general" && (
              <>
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
                    <select
                      value={settings.theme}
                      onChange={(e) => patch({ theme: e.target.value as "dark" | "light" | "system" })}
                      className="field-input max-w-[200px] w-full"
                    >
                      <option value="dark">{t("settings.general.theme_dark")}</option>
                      <option value="light">{t("settings.general.theme_light")}</option>
                      <option value="system">{t("settings.general.theme_system")}</option>
                    </select>
                  </SettingRow>

                  <SettingRow label={t("settings.general.language")}>
                    <select
                      value={settings.language}
                      onChange={(e) => handleLanguageChange(e.target.value)}
                      className="field-input max-w-[200px] w-full"
                    >
                      <option value="en">English</option>
                      <option value="tr">Türkçe</option>
                    </select>
                  </SettingRow>
                  
                  <SettingRow label={t("settings.general.accent_color") || "Accent Color"}>
                    <select
                      value={settings.accentColor || "turquoise"}
                      onChange={(e) => patch({ accentColor: e.target.value })}
                      className="field-input max-w-[200px] w-full"
                    >
                      <option value="turquoise">{t("settings.colors.turquoise") || "Turquoise"}</option>
                      <option value="violet">{t("settings.colors.violet") || "Violet"}</option>
                      <option value="blue">{t("settings.colors.blue") || "Blue"}</option>
                      <option value="emerald">{t("settings.colors.emerald") || "Emerald"}</option>
                      <option value="amber">{t("settings.colors.amber") || "Amber"}</option>
                      <option value="rose">{t("settings.colors.rose") || "Rose"}</option>
                    </select>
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
              </>
            )}

            {tab === "metadata" && (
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
            )}

            {tab === "network" && (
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
              </Section>
            )}

            {tab === "binaries" && (
              <Section title={t("settings.tabs.binaries")}>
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
            )}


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
      <div className="bg-card border border-border rounded-xl shadow-sm overflow-hidden">
        {children}
      </div>
    </section>
  );
}

function SettingRow({ label, hint, children }: { label: string; hint?: string; children: React.ReactNode }) {
  return (
    <div className="flex items-center justify-between p-4 border-b border-border last:border-0 hover:bg-muted/10 transition-colors">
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
