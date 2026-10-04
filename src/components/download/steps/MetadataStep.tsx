import { useTranslation } from "react-i18next";
import type { DownloadConfig } from "@/types/download";

interface Props {
  config: DownloadConfig;
  setConfig: (c: DownloadConfig) => void;
}

export function MetadataStep({ config, setConfig }: Props) {
  const { t } = useTranslation();
  const { metadata } = config;

  const patch = (p: Partial<typeof metadata>) =>
    setConfig({ ...config, metadata: { ...metadata, ...p } });

  const options: { key: keyof typeof metadata; labelKey: string }[] = [
    { key: "embedMetadata",     labelKey: "download.metadata.embed_metadata" },
    { key: "embedChapters",     labelKey: "download.metadata.embed_chapters" },
    { key: "embedThumbnail",    labelKey: "download.metadata.embed_thumbnail" },
    { key: "exportThumbnail",   labelKey: "download.metadata.export_thumbnail" },
    { key: "exportDescription", labelKey: "download.metadata.export_description" },
    { key: "exportInfoJson",    labelKey: "download.metadata.export_info_json" },
    { key: "splitChapters",     labelKey: "download.metadata.split_chapters" },
  ];

  return (
    <div className="space-y-2">
      <p className="text-xs font-medium text-zinc-400 mb-3">{t("download.metadata.label")}</p>
      {options.map(({ key, labelKey }) => (
        <label
          key={key}
          className="flex items-center gap-3 py-2.5 px-3 rounded-lg bg-zinc-800/30 hover:bg-zinc-800/60 border border-zinc-700/30 cursor-pointer transition-colors"
        >
          <input
            type="checkbox"
            checked={metadata[key] as boolean}
            onChange={(e) => patch({ [key]: e.target.checked })}
            className="accent-primary w-4 h-4 shrink-0"
          />
          <span className="text-sm text-zinc-300">{t(labelKey)}</span>
        </label>
      ))}

      {/* SponsorBlock section */}
      <div className="mt-4 pt-4 border-t border-zinc-800/60">
        <p className="text-xs font-medium text-zinc-400 mb-2">{t("download.sponsor_block.label")}</p>
        <div className="flex flex-wrap gap-1.5">
          {["sponsor", "intro", "outro", "selfpromo", "interaction"].map((cat) => (
            <button
              key={cat}
              onClick={() => {
                const remove = config.sponsorBlock?.removeCategories ?? [];
                const updated = remove.includes(cat)
                  ? remove.filter((c) => c !== cat)
                  : [...remove, cat];
                setConfig({
                  ...config,
                  sponsorBlock: updated.length
                    ? { removeCategories: updated, markCategories: config.sponsorBlock?.markCategories ?? [] }
                    : undefined,
                });
              }}
              className={`px-2.5 py-1 rounded-md text-xs border transition-all capitalize ${
                config.sponsorBlock?.removeCategories?.includes(cat)
                  ? "bg-amber-600/20 border-amber-600/50 text-amber-300"
                  : "bg-zinc-800/50 border-zinc-700/40 text-zinc-400 hover:text-zinc-200"
              }`}
            >
              {t(`download.sponsor_block.${cat}`)}
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
