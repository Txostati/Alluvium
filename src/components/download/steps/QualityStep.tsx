import { useTranslation } from "react-i18next";
import { cn } from "@/lib/utils";
import type { MediaInfo, DownloadConfig, DownloadType, Container, Resolution, VideoCodec, Fps, AudioBitrate } from "@/types/download";

interface Props {
  mediaInfo: MediaInfo;
  config: DownloadConfig;
  setConfig: (c: DownloadConfig) => void;
}

function Select<T extends string>({
  label, value, onChange, options
}: {
  label: string;
  value: T;
  onChange: (v: T) => void;
  options: { value: T; label: string }[];
}) {
  return (
    <div>
      <label className="block text-xs font-medium text-zinc-400 mb-1.5">{label}</label>
      <select
        value={value}
        onChange={(e) => onChange(e.target.value as T)}
        className="w-full px-3 py-2 bg-zinc-800 border border-zinc-700 rounded-lg text-sm text-zinc-100 focus:outline-none focus:border-primary focus:ring-1 focus:ring-primary/30 transition-colors"
      >
        {options.map((o) => (
          <option key={o.value} value={o.value}>{o.label}</option>
        ))}
      </select>
    </div>
  );
}

export function QualityStep({ config, setConfig }: Props) {
  const { t } = useTranslation();
  const patch = (p: Partial<DownloadConfig>) => setConfig({ ...config, ...p });
  const isVideo = config.downloadType === "video";

  return (
    <div className="space-y-4">
      {/* Type selector */}
      <div>
        <p className="text-xs font-medium text-zinc-400 mb-2">{t("download.type.label")}</p>
        <div className="flex gap-2">
          {(["video", "audio"] as DownloadType[]).map((type) => (
            <button
              key={type}
              onClick={() => patch({ downloadType: type })}
              className={cn(
                "flex-1 py-2 rounded-lg text-sm font-medium border transition-all",
                config.downloadType === type
                  ? "bg-primary/20 border-primary/50 text-primary"
                  : "bg-zinc-800/50 border-zinc-700/50 text-zinc-400 hover:text-zinc-200"
              )}
            >
              {t(`download.type.${type}`)}
            </button>
          ))}
        </div>
      </div>

      {isVideo ? (
        <>
          <div className="grid grid-cols-2 gap-3">
            <Select<Container>
              label={t("download.container.label")}
              value={config.container}
              onChange={(v) => patch({ container: v })}
              options={[
                { value: "mp4", label: t("download.container.mp4") },
                { value: "mkv", label: t("download.container.mkv") },
                { value: "webm", label: t("download.container.webm") },
                { value: "mov", label: t("download.container.mov") },
              ]}
            />
            <Select<Resolution>
              label={t("download.resolution.label")}
              value={config.resolution ?? "best"}
              onChange={(v) => patch({ resolution: v })}
              options={[
                { value: "best", label: t("download.resolution.best") },
                { value: "2160p", label: t("download.resolution.2160p") },
                { value: "1440p", label: t("download.resolution.1440p") },
                { value: "1080p", label: t("download.resolution.1080p") },
                { value: "720p", label: t("download.resolution.720p") },
                { value: "480p", label: t("download.resolution.480p") },
                { value: "360p", label: t("download.resolution.360p") },
              ]}
            />
            <Select<VideoCodec>
              label={t("download.codec.label")}
              value={config.videoCodec ?? "best"}
              onChange={(v) => patch({ videoCodec: v })}
              options={[
                { value: "best", label: t("download.codec.best") },
                { value: "h264", label: t("download.codec.h264") },
                { value: "vp9", label: t("download.codec.vp9") },
                { value: "av1", label: t("download.codec.av1") },
                { value: "hevc", label: t("download.codec.hevc") },
              ]}
            />
            <Select<Fps>
              label={t("download.fps.label")}
              value={config.fps ?? "best"}
              onChange={(v) => patch({ fps: v })}
              options={[
                { value: "best", label: t("download.fps.best") },
                { value: "60", label: t("download.fps.60") },
                { value: "30", label: t("download.fps.30") },
              ]}
            />
          </div>
        </>
      ) : (
        <div className="grid grid-cols-2 gap-3">
          <Select<Container>
            label={t("download.container.label")}
            value={config.container}
            onChange={(v) => patch({ container: v })}
            options={[
              { value: "mp3", label: "MP3" },
              { value: "m4a", label: "M4A (AAC)" },
              { value: "opus", label: "Opus" },
              { value: "flac", label: "FLAC" },
              { value: "wav", label: "WAV" },
            ]}
          />
          <Select<AudioBitrate>
            label={t("download.audio_bitrate.label")}
            value={config.audioBitrate ?? "best"}
            onChange={(v) => patch({ audioBitrate: v })}
            options={[
              { value: "best", label: t("download.audio_bitrate.best") },
              { value: "320k", label: "320 kbps" },
              { value: "256k", label: "256 kbps" },
              { value: "192k", label: "192 kbps" },
              { value: "128k", label: "128 kbps" },
            ]}
          />
        </div>
      )}

      {/* Trim */}
      <div className="p-3 rounded-lg bg-zinc-800/30 border border-zinc-700/30">
        <div className="flex items-center justify-between mb-2">
          <p className="text-xs font-medium text-zinc-400">{t("download.trim.label")}</p>
          <label className="flex items-center gap-2 cursor-pointer">
            <input
              type="checkbox"
              checked={!!config.trim}
              onChange={(e) => patch({ trim: e.target.checked ? { startTime: "", endTime: "" } : undefined })}
              className="accent-primary"
            />
            <span className="text-xs text-zinc-500">{t("download.trim.enabled")}</span>
          </label>
        </div>
        {config.trim && (
          <div className="grid grid-cols-2 gap-2">
            <input
              placeholder={t("download.trim.start")}
              value={config.trim.startTime ?? ""}
              onChange={(e) => patch({ trim: { ...config.trim!, startTime: e.target.value } })}
              className="px-3 py-1.5 bg-zinc-800 border border-zinc-700 rounded-md text-xs text-zinc-100 placeholder:text-zinc-600 focus:outline-none focus:border-primary font-mono"
            />
            <input
              placeholder={t("download.trim.end")}
              value={config.trim.endTime ?? ""}
              onChange={(e) => patch({ trim: { ...config.trim!, endTime: e.target.value } })}
              className="px-3 py-1.5 bg-zinc-800 border border-zinc-700 rounded-md text-xs text-zinc-100 placeholder:text-zinc-600 focus:outline-none focus:border-primary font-mono"
            />
          </div>
        )}
      </div>
    </div>
  );
}
