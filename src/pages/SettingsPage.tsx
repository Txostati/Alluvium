import { useState, useEffect, useCallback } from "react";
import { useTranslation } from "react-i18next";
import { Settings, Folder, Cpu, Globe, Save, CheckCircle, Shield, Download, Wrench, RefreshCw } from "lucide-react";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { useSettingsStore } from "@/store/useSettingsStore";
import { checkBinaryVersions } from "@/lib/tauri";
import type { AppSettings, BinaryVersions } from "@/types/download";
import { cn } from "@/lib/utils";
import i18n from "@/i18n";
import { Toggle } from "@/components/ui/Toggle";
import { Select } from "@/components/ui/Select";

type Tab = "general" | "downloads" | "connection" | "converter" | "sponsorblock" | "binaries";

export function SettingsPage() {
  const { t } = useTranslation();
  const { settings, update } = useSettingsStore();
  const [tab, setTab] = useState<Tab>("general");
  const [saved, setSaved] = useState(false);
  const [versions, setVersions] = useState<BinaryVersions | null>(null);
  const [checkingVersions, setCheckingVersions] = useState(false);

  const handleCheckVersions = useCallback(async () => {
    setCheckingVersions(true);
    try {
      const v = await checkBinaryVersions();
      setVersions(v);
    } finally {
      setCheckingVersions(false);
    }
  }, []);

  useEffect(() => {
    handleCheckVersions();
    const onUpdated = () => handleCheckVersions();
    window.addEventListener("alluvium:binaries-updated", onUpdated);
    return () => window.removeEventListener("alluvium:binaries-updated", onUpdated);
  }, [handleCheckVersions]);

  if (!settings) return null;

  const handleSave = async () => {
    await update(settings);
    setSaved(true);
    setTimeout(() => setSaved(false), 2000);
  };

  const patch = (p: Partial<AppSettings>) => update(p);

  const handleLanguageChange = (lang: string) => {
    const activeLang = lang === "system" ? navigator.language.split("-")[0] : lang;
    i18n.changeLanguage(activeLang);
    localStorage.setItem("alluvium-language", lang);
    update({ language: lang });
  };

  const tabs: { id: Tab; label: string; icon: React.ElementType }[] = [
    { id: "general", label: t("settings.tabs.general"), icon: Settings },
    { id: "downloads", label: t("settings.tabs.downloads"), icon: Download },
    { id: "connection", label: t("settings.tabs.connection"), icon: Globe },
    { id: "converter", label: t("settings.tabs.converter"), icon: Wrench },
    { id: "sponsorblock", label: t("settings.tabs.sponsorblock"), icon: Shield },
    { id: "binaries", label: t("settings.tabs.binaries"), icon: Cpu },
  ];

  return (
    <div className="flex flex-col h-full bg-background">
      {/* Header */}
      <div className="flex items-center justify-between px-6 h-14 shrink-0">
        <div className="flex items-center gap-3">
          <div className="w-8 h-8 rounded-lg bg-primary/10 flex items-center justify-center">
            <Settings className="w-4 h-4 text-primary" />
          </div>
          <h1 className="text-lg font-semibold text-foreground">{t("settings.title")}</h1>
        </div>
        <button
          type="button"
          onClick={handleSave}
          className="flex items-center gap-2 px-3.5 py-1.5 rounded-lg bg-primary hover:bg-primary/90 text-primary-foreground text-xs font-medium transition-all shadow-sm"
        >
          {saved ? <CheckCircle className="w-3.5 h-3.5" /> : <Save className="w-3.5 h-3.5" />}
          {saved ? t("settings.saved") : t("common.save")}
        </button>
      </div>

      {/* Horizontal Settings Sub-Tabs (eliminates double-sidebar squeeze) */}
      <div
        role="tablist"
        aria-label={t("settings.title")}
        className="flex items-center gap-1 px-6 pb-2 pt-0.5 shrink-0 flex-nowrap overflow-x-auto no-scrollbar"
      >
        {tabs.map(({ id, label, icon: Icon }) => {
          const isSelected = tab === id;
          return (
            <button
              key={id}
              type="button"
              role="tab"
              aria-selected={isSelected}
              onClick={(e) => {
                setTab(id);
                e.currentTarget.scrollIntoView({ block: "nearest", inline: "nearest" });
              }}
              className={cn(
                "filter-tab shrink-0 flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium transition-colors select-none",
                "text-muted-foreground hover:text-foreground hover:bg-muted/50",
                "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary"
              )}
            >
              <Icon aria-hidden="true" className={cn("w-3.5 h-3.5 shrink-0", isSelected ? "text-primary" : "text-muted-foreground")} />
              <span>{label}</span>
            </button>
          );
        })}
      </div>

      {/* Full-Width Content Area */}
      <div className="flex-1 overflow-y-auto px-6 py-4 bg-background">
        <div className="max-w-3xl w-full mx-auto">

            {/* ═══ GENERAL TAB ═══ */}
            <div className={cn("space-y-6", tab === "general" ? "block animate-fade-in" : "hidden")}>
              <Section title={t("settings.tabs.general")}>
                <SettingRow label={t("settings.general.output_dir")} hint={t("settings.general.output_dir_hint")}>
                  <div className="flex gap-2 max-w-[280px] w-full">
                    <input
                      value={settings.outputDir}
                      onChange={(e) => patch({ outputDir: e.target.value })}
                      className="flex-1 field-input"
                    />
                    <button
                      type="button"
                      onClick={async () => {
                        const selected = await openDialog({ directory: true, multiple: false, defaultPath: settings.outputDir || undefined });
                        if (selected && typeof selected === "string") {
                          patch({ outputDir: selected });
                        }
                      }}
                      className="px-3 py-2 rounded-lg bg-secondary text-secondary-foreground hover:bg-secondary/80 transition-colors border border-border"
                    >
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
                <SettingRow
                  label={t("settings.general.nav_layout", "Navigation Layout")}
                  hint={t("settings.general.nav_layout_hint", "Choose between top horizontal tabs or a vertical left sidebar")}
                >
                  <Select
                    value={settings.navLayout || "horizontal"}
                    onChange={(val) => patch({ navLayout: val as "horizontal" | "vertical" })}
                    className="w-56"
                    options={[
                      { value: "horizontal", label: t("settings.general.nav_horizontal", "Top Bar (Horizontal)") },
                      { value: "vertical", label: t("settings.general.nav_vertical", "Left Sidebar (Vertical)") }
                    ]}
                  />
                </SettingRow>
                <SettingRow label={t("settings.general.prevent_suspend")} hint={t("settings.general.prevent_suspend_hint")}>
                  <Toggle checked={settings.preventSuspend ?? false} onChange={(checked) => patch({ preventSuspend: checked })} />
                </SettingRow>
                <SettingRow label={t("settings.general.history_retention")} hint={t("settings.general.history_retention_hint")}>
                  <Select
                    value={settings.historyRetention ?? "oneWeek"}
                    onChange={(val) => patch({ historyRetention: val as AppSettings["historyRetention"] })}
                    className="w-48"
                    options={[
                      { value: "oneDay", label: t("settings.history_retention_options.oneDay") },
                      { value: "oneWeek", label: t("settings.history_retention_options.oneWeek") },
                      { value: "oneMonth", label: t("settings.history_retention_options.oneMonth") },
                      { value: "threeMonths", label: t("settings.history_retention_options.threeMonths") },
                      { value: "sixMonths", label: t("settings.history_retention_options.sixMonths") },
                      { value: "oneYear", label: t("settings.history_retention_options.oneYear") },
                      { value: "forever", label: t("settings.history_retention_options.forever") }
                    ]}
                  />
                </SettingRow>
                <SettingRow label={t("settings.general.receive_preview")} hint={t("settings.general.receive_preview_hint")}>
                  <Toggle checked={settings.receivePreviewUpdates ?? false} onChange={(checked) => patch({ receivePreviewUpdates: checked })} />
                </SettingRow>
              </Section>
              <Section title={t("settings.general.downloads_concurrency")}>
                <SettingRow label={t("settings.general.max_concurrent")}>
                  <NumberStepper value={settings.maxConcurrent} min={1} max={10} onChange={(val) => patch({ maxConcurrent: val })} />
                </SettingRow>
                <SettingRow label={t("settings.general.fragment_concurrency")}>
                  <NumberStepper value={settings.fragmentConcurrency} min={1} max={32} onChange={(val) => patch({ fragmentConcurrency: val })} />
                </SettingRow>
                <SettingRow label={t("settings.general.filename_template")} hint={t("settings.general.filename_hint")}>
                  <input value={settings.writeFilenameTemplate} onChange={(e) => patch({ writeFilenameTemplate: e.target.value })} className="field-input font-mono text-xs w-72" />
                </SettingRow>
              </Section>
            </div>

            {/* ═══ DOWNLOADS TAB ═══ */}
            <div className={cn("space-y-6", tab === "downloads" ? "block animate-fade-in" : "hidden")}>
              <Section title={t("settings.downloads.file_handling")}>
                <SettingRow label={t("settings.downloads.overwrite_existing")}>
                  <Toggle checked={settings.overwriteExisting ?? true} onChange={(checked) => patch({ overwriteExisting: checked })} />
                </SettingRow>
                <SettingRow label={t("settings.downloads.limit_filename")} hint={t("settings.downloads.limit_filename_hint")}>
                  <Toggle checked={settings.limitFilenameCharacters ?? false} onChange={(checked) => patch({ limitFilenameCharacters: checked })} />
                </SettingRow>
                <SettingRow label={t("settings.downloads.include_media_id")} hint={t("settings.downloads.include_media_id_hint")}>
                  <Toggle checked={settings.includeMediaId ?? true} onChange={(checked) => patch({ includeMediaId: checked })} />
                </SettingRow>
                <SettingRow label={t("settings.downloads.use_part_files")} hint={t("settings.downloads.use_part_files_hint")}>
                  <Toggle checked={settings.usePartFiles ?? true} onChange={(checked) => patch({ usePartFiles: checked })} />
                </SettingRow>
              </Section>
              <Section title={t("settings.downloads.default_preferences")}>
                <SettingRow label={t("settings.downloads.include_auto_subs")} hint={t("settings.downloads.include_auto_subs_hint")}>
                  <Toggle checked={settings.includeAutoGeneratedSubs ?? false} onChange={(checked) => patch({ includeAutoGeneratedSubs: checked })} />
                </SettingRow>
                <SettingRow label={t("settings.downloads.include_super_resolution")} hint={t("settings.downloads.include_super_resolution_hint")}>
                  <Toggle checked={settings.includeSuperResolution ?? false} onChange={(checked) => patch({ includeSuperResolution: checked })} />
                </SettingRow>
                <SettingRow label={t("settings.downloads.preferred_video_codec")} hint={t("settings.downloads.preferred_video_codec_hint")}>
                  <Select value={settings.preferredVideoCodec ?? "any"} onChange={(val) => patch({ preferredVideoCodec: val === "any" ? undefined : val })} className="w-48"
                    options={[
                      { value: "any", label: t("settings.downloads.any") },
                      { value: "h264", label: t("download.codec.h264") },
                      { value: "vp9", label: t("download.codec.vp9") },
                      { value: "av1", label: t("download.codec.av1") },
                      { value: "hevc", label: t("download.codec.hevc") }
                    ]}
                  />
                </SettingRow>
                <SettingRow label={t("settings.downloads.preferred_audio_codec")} hint={t("settings.downloads.preferred_audio_codec_hint")}>
                  <Select value={settings.preferredAudioCodec ?? "any"} onChange={(val) => patch({ preferredAudioCodec: val === "any" ? undefined : val })} className="w-48"
                    options={[
                      { value: "any", label: t("settings.downloads.any") },
                      { value: "mp3", label: t("download.audio_format.mp3") },
                      { value: "m4a", label: t("download.audio_format.m4a") },
                      { value: "opus", label: t("download.audio_format.opus") },
                      { value: "flac", label: t("download.audio_format.flac") },
                      { value: "wav", label: t("download.audio_format.wav") }
                    ]}
                  />
                </SettingRow>
                <SettingRow label={t("settings.downloads.preferred_subtitle_format")} hint={t("settings.downloads.preferred_subtitle_format_hint")}>
                  <Select value={settings.preferredSubtitleFormat ?? "any"} onChange={(val) => patch({ preferredSubtitleFormat: val === "any" ? undefined : val })} className="w-48"
                    options={[
                      { value: "any", label: t("settings.downloads.any") },
                      { value: "srt", label: "SRT" },
                      { value: "vtt", label: "VTT" },
                      { value: "ass", label: "ASS" }
                    ]}
                  />
                </SettingRow>
                <SettingRow label={t("settings.downloads.preferred_frame_rate")} hint={t("settings.downloads.preferred_frame_rate_hint")}>
                  <Select value={settings.preferredFrameRate ?? "any"} onChange={(val) => patch({ preferredFrameRate: val === "any" ? undefined : val })} className="w-48"
                    options={[
                      { value: "any", label: t("settings.downloads.any") },
                      { value: "60", label: t("download.fps.60") },
                      { value: "30", label: t("download.fps.30") }
                    ]}
                  />
                </SettingRow>
              </Section>
            </div>

            {/* ═══ CONNECTION TAB ═══ */}
            <div className={cn("space-y-6", tab === "connection" ? "block animate-fade-in" : "hidden")}>
              <Section title={t("settings.connection.description")}>
                <SettingRow label={t("settings.network.proxy")} hint={t("settings.network.proxy_placeholder")}>
                  <input value={settings.proxy ?? ""} onChange={(e) => patch({ proxy: e.target.value || undefined })} placeholder="http://host:port" className="field-input max-w-[280px] w-full" />
                </SettingRow>
                <SettingRow label={t("settings.network.speed_limit")} hint={t("settings.network.speed_limit_placeholder")}>
                  <input value={settings.speedLimit ?? ""} onChange={(e) => patch({ speedLimit: e.target.value || undefined })} placeholder="e.g. 5M, 500K" className="field-input max-w-[200px] w-full" />
                </SettingRow>
                <SettingRow label={t("settings.network.rate_limit")}>
                  <Toggle checked={settings.rateLimitRequests} onChange={(checked) => patch({ rateLimitRequests: checked })} />
                </SettingRow>
                <SettingRow label={t("download.cookies.label")} hint={t("download.cookies.browser_hint")}>
                  <div className="flex gap-2 w-full">
                    <Select
                      value={settings.cookies?.source && "browser" in settings.cookies.source ? settings.cookies.source.browser : settings.cookies?.source && "file" in settings.cookies.source ? "file" : "none"}
                      onChange={(val) => {
                        if (val === "none") patch({ cookies: undefined });
                        else if (val === "file") patch({ cookies: { source: { file: "" } } });
                        else patch({ cookies: { source: { browser: val } } });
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
                      <input value={settings.cookies.source.file} onChange={(e) => patch({ cookies: { source: { file: e.target.value } } })} placeholder="/path/to/cookies.txt" className="flex-1 field-input min-w-[200px]" />
                    )}
                  </div>
                </SettingRow>
                <SettingRow label={t("settings.connection.use_aria2c")}>
                  <Toggle checked={settings.useAria2c ?? false} onChange={(checked) => patch({ useAria2c: checked })} />
                </SettingRow>
              </Section>
              <Section title="aria2c">
                <div className="p-4 mb-0 text-sm text-foreground/70 leading-relaxed border-b border-border/50">
                  {t("settings.connection.aria2c_description")}
                </div>
                <SettingRow label={t("settings.connection.aria2c_max_connections")}>
                  <NumberStepper value={settings.aria2cMaxConnections ?? 16} min={1} max={64} onChange={(val) => patch({ aria2cMaxConnections: val })} />
                </SettingRow>
                <SettingRow label={t("settings.connection.aria2c_min_split_size")} hint={t("settings.connection.aria2c_min_split_size_hint")}>
                  <NumberStepper value={settings.aria2cMinSplitSize ?? 20} min={1} max={1024} onChange={(val) => patch({ aria2cMinSplitSize: val })} />
                </SettingRow>
              </Section>
              <Section title={t("settings.connection.advanced")}>
                <div className="p-4 mb-0 text-sm text-foreground/70 leading-relaxed border-b border-border/50">
                  {t("settings.connection.advanced_description")}
                </div>
                <SettingRow label={t("settings.connection.discovery_args")}>
                  <input value={settings.ytdlpDiscoveryArgs ?? ""} onChange={(e) => patch({ ytdlpDiscoveryArgs: e.target.value || undefined })} className="field-input font-mono text-xs w-72" />
                </SettingRow>
                <SettingRow label={t("settings.connection.download_args")}>
                  <input value={settings.ytdlpDownloadArgs ?? ""} onChange={(e) => patch({ ytdlpDownloadArgs: e.target.value || undefined })} className="field-input font-mono text-xs w-72" />
                </SettingRow>
              </Section>
            </div>

            {/* ═══ CONVERTER TAB ═══ */}
            <div className={cn("space-y-6", tab === "converter" ? "block animate-fade-in" : "hidden")}>
              <Section title={t("settings.converter.description")}>
                <SettingRow label={t("download.metadata.embed_metadata")}>
                  <Toggle checked={settings.defaultMetadata?.embedMetadata ?? true} onChange={(checked) => patch({ defaultMetadata: { ...settings.defaultMetadata, embedMetadata: checked } })} />
                </SettingRow>
                <SettingRow label={t("settings.converter.remove_source_data")} hint={t("settings.converter.remove_source_data_hint")}>
                  <Toggle checked={settings.removeSourceData ?? false} onChange={(checked) => patch({ removeSourceData: checked })} />
                </SettingRow>
                <SettingRow label={t("download.metadata.embed_thumbnail")}>
                  <Toggle checked={settings.defaultMetadata?.embedThumbnail ?? false} onChange={(checked) => patch({ defaultMetadata: { ...settings.defaultMetadata, embedThumbnail: checked } })} />
                </SettingRow>
                <SettingRow label={t("settings.converter.crop_audio_thumbnails")} hint={t("settings.converter.crop_audio_thumbnails_hint")}>
                  <Toggle checked={settings.cropAudioThumbnails ?? false} onChange={(checked) => patch({ cropAudioThumbnails: checked })} />
                </SettingRow>
                <SettingRow label={t("download.metadata.embed_chapters")}>
                  <Toggle checked={settings.defaultMetadata?.embedChapters ?? true} onChange={(checked) => patch({ defaultMetadata: { ...settings.defaultMetadata, embedChapters: checked } })} />
                </SettingRow>
                <SettingRow label={t("settings.converter.embed_subtitles")} hint={t("settings.converter.embed_subtitles_hint")}>
                  <Toggle checked={settings.embedSubtitlesDefault ?? true} onChange={(checked) => patch({ embedSubtitlesDefault: checked })} />
                </SettingRow>
                <SettingRow label={t("download.metadata.split_chapters")} hint={t("download.metadata.split_chapters_hint")}>
                  <Toggle checked={settings.defaultMetadata?.splitChapters ?? false} onChange={(checked) => patch({ defaultMetadata: { ...settings.defaultMetadata, splitChapters: checked } })} />
                </SettingRow>
                <SettingRow label={t("download.metadata.export_description")}>
                  <Toggle checked={settings.defaultMetadata?.exportDescription ?? false} onChange={(checked) => patch({ defaultMetadata: { ...settings.defaultMetadata, exportDescription: checked } })} />
                </SettingRow>
                <SettingRow label={t("settings.converter.ffmpeg_threads")} hint={t("settings.converter.ffmpeg_threads_hint")}>
                  <NumberStepper value={settings.ffmpegThreads ?? 0} min={0} max={64} onChange={(val) => patch({ ffmpegThreads: val })} />
                </SettingRow>
              </Section>
            </div>

            {/* ═══ SPONSORBLOCK TAB ═══ */}
            <div className={cn("space-y-6", tab === "sponsorblock" ? "block animate-fade-in" : "hidden")}>
              <Section title={t("settings.sponsorblock.description")}>
                <div className="space-y-3">
                  {["sponsor","intro","outro","selfpromo","interaction","music_offtopic","preview","filler"].map((category) => {
                    const removeCategories = settings.sponsorBlockDefault?.removeCategories || [];
                    const markCategories = settings.sponsorBlockDefault?.markCategories || [];
                    const val = removeCategories.includes(category) ? "remove" : markCategories.includes(category) ? "mark" : "ignore";
                    return (
                      <div key={category} className="flex items-center justify-between p-3 rounded-lg bg-secondary/20 border border-border">
                        <span className="text-sm font-medium text-foreground">{t(`download.sponsor_block.${category}`)}</span>
                        <Select
                          value={val}
                          onChange={(newVal) => {
                            let newRemove = removeCategories.filter(c => c !== category);
                            let newMark = markCategories.filter(c => c !== category);
                            if (newVal === "remove") newRemove.push(category);
                            if (newVal === "mark") newMark.push(category);
                            patch({ sponsorBlockDefault: { removeCategories: newRemove, markCategories: newMark } });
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

            {/* ═══ BINARIES TAB ═══ */}
            <div className={cn("space-y-6", tab === "binaries" ? "block animate-fade-in" : "hidden")}>
              <Section title={t("settings.tabs.binaries")}>
                <div className="p-4 mb-2 bg-primary/5 border-b border-border/50 text-sm text-foreground/80 leading-relaxed">
                  Alluvium <strong>automatically downloads and manages</strong> all required components (yt-dlp, FFmpeg, Whisper, aria2c) out of the box.
                  You only need to specify paths below if you want to override the built-in components with your own custom installations.
                  <strong> Leave these fields empty to use the auto-managed binaries!</strong>
                </div>
                {(["ytdlpPath", "ffmpegPath", "ffprobePath", "whisperPath", "aria2cPath"] as const).map((key) => {
                  const labelKey = key.replace("Path", "_path").replace(/([A-Z])/g, (m) => `_${m.toLowerCase()}`);
                  const versionKey = key.replace("Path", "").toLowerCase() as keyof BinaryVersions;
                  const installerMap: Record<string, { id: string; name: string }> = {
                    ytdlp: { id: "ytdlp", name: "yt-dlp" },
                    ffmpeg: { id: "ffmpeg", name: "FFmpeg" },
                    ffprobe: { id: "ffmpeg", name: "FFmpeg" },
                    whisper: { id: "whisper", name: "Whisper.cpp" },
                    aria2c: { id: "aria2c", name: "aria2c" },
                  };
                  const installer = installerMap[versionKey];
                  return (
                    <div key={key} className="flex flex-col gap-2 px-4 py-3 border-b border-border/50 last:border-0">
                      <div className="flex items-center justify-between gap-2">
                        <span className="text-sm font-medium text-foreground">{t(`settings.binaries.${labelKey}`)}</span>
                        <div className="flex items-center gap-2">
                          {versions && (
                            <span className={cn("text-xs font-semibold px-2 py-0.5 rounded-md", versions[versionKey] ? "bg-emerald-500/10 text-emerald-500" : "bg-amber-500/10 text-amber-400")}>
                              {versions[versionKey] ? t("settings.binaries.version_ok", { version: versions[versionKey]?.split(" ")[0] }) : t("settings.binaries.version_not_found")}
                            </span>
                          )}
                          {versions && !versions[versionKey] && installer && (
                            <button
                              type="button"
                              onClick={() =>
                                window.dispatchEvent(
                                  new CustomEvent("alluvium:install-binary", {
                                    detail: installer,
                                  })
                                )
                              }
                              className="px-2.5 py-0.5 rounded-md bg-primary/15 hover:bg-primary/25 text-primary text-xs font-semibold transition-colors"
                            >
                              {t("updates.install", "Install")}
                            </button>
                          )}
                        </div>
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
                <div className="flex flex-wrap items-center gap-2.5 p-4">
                  <button
                    type="button"
                    onClick={handleCheckVersions}
                    disabled={checkingVersions}
                    className="flex items-center gap-1.5 px-3.5 py-2 rounded-lg bg-secondary hover:bg-secondary/80 text-secondary-foreground text-xs font-medium transition-colors"
                  >
                    <RefreshCw className={cn("w-3.5 h-3.5", checkingVersions && "animate-spin")} />
                    {t("settings.binaries.check_versions")}
                  </button>
                  <button
                    type="button"
                    onClick={() =>
                      window.dispatchEvent(
                        new CustomEvent("alluvium:check-updates", {
                          detail: { manual: true },
                        })
                      )
                    }
                    className="px-3.5 py-2 rounded-lg bg-primary/15 hover:bg-primary/25 text-primary text-xs font-semibold transition-colors"
                  >
                    {t("updates.check_updates", "Check for Updates")}
                  </button>
                  <button
                    type="button"
                    onClick={() =>
                      window.dispatchEvent(
                        new CustomEvent("alluvium:install-binary", {
                          detail: { id: "ytdlp", name: "yt-dlp" },
                        })
                      )
                    }
                    className="px-3.5 py-2 rounded-lg bg-secondary hover:bg-secondary/80 text-secondary-foreground text-xs font-medium transition-colors"
                  >
                    {t("settings.binaries.update_ytdlp")}
                  </button>
                </div>
              </Section>
            </div>

        </div>
      </div>
    </div>
  );
}

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section className="mb-6">
      <h2 className="text-xs font-semibold text-primary mb-3 uppercase tracking-wider">{title}</h2>
      <div className="bg-card border border-border rounded-xl shadow-sm">{children}</div>
    </section>
  );
}

function SettingRow({ label, hint, children }: { label: string; hint?: string; children: React.ReactNode }) {
  return (
    <div className="flex flex-wrap sm:flex-nowrap items-center justify-between gap-3 p-3.5 border-b border-border/50 last:border-0 hover:bg-muted/10 transition-colors first:rounded-t-xl last:rounded-b-xl">
      <div className="flex flex-col gap-0.5 min-w-0 flex-1">
        <label className="text-sm font-medium text-foreground">{label}</label>
        {hint && <p className="text-[12px] text-muted-foreground leading-snug">{hint}</p>}
      </div>
      <div className="shrink-0 flex items-center justify-end">{children}</div>
    </div>
  );
}

function NumberStepper({ value, min, max, onChange }: { value: number; min: number; max: number; onChange: (val: number) => void }) {
  return (
    <div className="flex items-center gap-1">
      <span className="text-sm font-medium text-foreground w-10 text-center">{value}</span>
      <button
        onClick={() => onChange(Math.max(min, value - 1))}
        disabled={value <= min}
        className="w-8 h-8 flex items-center justify-center rounded-md bg-secondary hover:bg-secondary/80 text-secondary-foreground transition-colors disabled:opacity-40 disabled:cursor-not-allowed border border-border"
      >−</button>
      <button
        onClick={() => onChange(Math.min(max, value + 1))}
        disabled={value >= max}
        className="w-8 h-8 flex items-center justify-center rounded-md bg-secondary hover:bg-secondary/80 text-secondary-foreground transition-colors disabled:opacity-40 disabled:cursor-not-allowed border border-border"
      >+</button>
    </div>
  );
}
