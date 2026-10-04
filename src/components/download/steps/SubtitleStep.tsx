import { useTranslation } from "react-i18next";
import { cn } from "@/lib/utils";
import type { MediaInfo, DownloadConfig, SubtitleMode, SubtitleFormat } from "@/types/download";

interface Props {
  mediaInfo: MediaInfo;
  config: DownloadConfig;
  setConfig: (c: DownloadConfig) => void;
}

export function SubtitleStep({ mediaInfo, config, setConfig }: Props) {
  const { t } = useTranslation();
  const { subtitles } = config;
  const getLangName = (langCode: string) => {
    try {
      // e.g. "en" -> "English"
      const name = new Intl.DisplayNames(["en"], { type: "language" }).of(langCode);
      return name && name !== langCode ? `${name} (${langCode})` : langCode;
    } catch {
      return langCode;
    }
  };

  const allLangs = Object.keys({ ...mediaInfo.subtitles, ...mediaInfo.autoSubtitles }).sort((a, b) =>
    getLangName(a).localeCompare(getLangName(b))
  );

  const patchSubs = (p: Partial<typeof subtitles>) =>
    setConfig({ ...config, subtitles: { ...subtitles, ...p } });

  const toggleLang = (lang: string) => {
    const langs = subtitles.languages.includes(lang)
      ? subtitles.languages.filter((l) => l !== lang)
      : [...subtitles.languages, lang];
    patchSubs({ languages: langs });
  };

  return (
    <div className="space-y-4">
      {/* Enable toggle */}
      <label className="flex items-center gap-3 cursor-pointer group">
        <input
          type="checkbox"
          checked={subtitles.enabled}
          onChange={(e) => patchSubs({ enabled: e.target.checked })}
          className="accent-primary w-4 h-4"
        />
        <span className="text-sm font-medium text-zinc-200 group-hover:text-white transition-colors">
          {t("download.subtitles.enabled")}
        </span>
      </label>

      {subtitles.enabled && (
        <>
          {/* Language selector */}
          <div>
            <p className="text-xs font-medium text-zinc-400 mb-2">{t("download.subtitles.languages")}</p>
            {allLangs.length === 0 ? (
              <p className="text-sm text-zinc-600 italic">{t("download.subtitles.no_subtitles")}</p>
            ) : (
              <div className="flex flex-wrap gap-1.5">
                {allLangs.map((lang) => {
                  const isAuto = !mediaInfo.subtitles[lang] && !!mediaInfo.autoSubtitles[lang];
                  const selected = subtitles.languages.includes(lang);
                  return (
                    <button
                      key={lang}
                      onClick={() => toggleLang(lang)}
                      className={cn(
                        "px-2.5 py-1 rounded-md text-xs font-medium border transition-all",
                        selected
                          ? "bg-primary/30 border-primary/50 text-primary"
                          : "bg-zinc-800/50 border-zinc-700/40 text-zinc-400 hover:text-zinc-200"
                      )}
                    >
                      {getLangName(lang)}
                      {isAuto && <span className="ml-1 text-zinc-500">(auto)</span>}
                    </button>
                  );
                })}
              </div>
            )}
          </div>

          {/* Auto captions */}
          <label className="flex items-center gap-2 cursor-pointer">
            <input
              type="checkbox"
              checked={subtitles.includeAuto}
              onChange={(e) => patchSubs({ includeAuto: e.target.checked })}
              className="accent-primary"
            />
            <span className="text-xs text-zinc-400">{t("download.subtitles.include_auto")}</span>
          </label>

          {/* Mode */}
          <div>
            <p className="text-xs font-medium text-zinc-400 mb-2">{t("download.subtitles.mode")}</p>
            <div className="grid grid-cols-3 gap-2">
              {(["embed", "burnIn", "sidecar"] as SubtitleMode[]).map((mode) => (
                <button
                  key={mode}
                  onClick={() => patchSubs({ mode })}
                  className={cn(
                    "py-2 px-3 rounded-lg text-xs font-medium border transition-all text-center",
                    subtitles.mode === mode
                      ? "bg-primary/20 border-primary/50 text-primary"
                      : "bg-zinc-800/50 border-zinc-700/50 text-zinc-400 hover:text-zinc-200"
                  )}
                >
                  {t(`download.subtitles.${mode === "burnIn" ? "burn_in" : mode}`)}
                </button>
              ))}
            </div>
          </div>

          {/* Format */}
          <div>
            <p className="text-xs font-medium text-zinc-400 mb-2">{t("download.subtitles.format")}</p>
            <div className="flex gap-2">
              {(["srt", "vtt", "ass"] as SubtitleFormat[]).map((fmt) => (
                <button
                  key={fmt}
                  onClick={() => patchSubs({ format: fmt })}
                  className={cn(
                    "px-3 py-1.5 rounded-md text-xs font-medium border transition-all uppercase",
                    subtitles.format === fmt
                      ? "bg-primary/20 border-primary/50 text-primary"
                      : "bg-zinc-800/50 border-zinc-700/50 text-zinc-400 hover:text-zinc-200"
                  )}
                >
                  {fmt}
                </button>
              ))}
            </div>
          </div>
        </>
      )}
    </div>
  );
}
