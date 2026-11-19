import { useTranslation } from "react-i18next";
import { cn } from "@/lib/utils";
import * as Slider from "@radix-ui/react-slider";
import { Scissors, Clock, Sparkles } from "lucide-react";
import type { MediaInfo, DownloadConfig, DownloadType, Container, Resolution, VideoCodec, Fps, AudioBitrate } from "@/types/download";

interface Props {
  mediaInfo: MediaInfo;
  config: DownloadConfig;
  setConfig: (c: DownloadConfig) => void;
}

function formatSecondsToTimestamp(seconds: number): string {
  const s = Math.max(0, Math.floor(seconds));
  const hrs = Math.floor(s / 3600);
  const mins = Math.floor((s % 3600) / 60);
  const secs = s % 60;
  if (hrs > 0) {
    return `${hrs.toString().padStart(2, "0")}:${mins.toString().padStart(2, "0")}:${secs.toString().padStart(2, "0")}`;
  }
  return `${mins.toString().padStart(2, "0")}:${secs.toString().padStart(2, "0")}`;
}

function parseTimestampToSeconds(val?: string): number | null {
  if (!val) return null;
  const str = val.trim();
  if (!str) return null;
  if (!isNaN(Number(str))) {
    return Math.max(0, parseFloat(str));
  }
  const parts = str.split(":").map(Number);
  if (parts.some(isNaN)) return null;
  if (parts.length === 3) {
    return parts[0] * 3600 + parts[1] * 60 + parts[2];
  } else if (parts.length === 2) {
    return parts[0] * 60 + parts[1];
  }
  return null;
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

export function QualityStep({ mediaInfo, config, setConfig }: Props) {
  const { t } = useTranslation();
  const patch = (p: Partial<DownloadConfig>) => setConfig({ ...config, ...p });
  const isVideo = config.downloadType === "video";

  const maxDuration = Math.max(
    mediaInfo.duration && mediaInfo.duration > 0 ? Math.round(mediaInfo.duration) : 300,
    1
  );

  const parsedStart = parseTimestampToSeconds(config.trim?.startTime);
  const parsedEnd = parseTimestampToSeconds(config.trim?.endTime);
  const sliderStart = Math.min(Math.max(parsedStart ?? 0, 0), maxDuration - 1);
  const sliderEnd = Math.max(Math.min(parsedEnd ?? maxDuration, maxDuration), sliderStart + 1);
  const selectedDuration = Math.max(0, sliderEnd - sliderStart);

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

      {/* Interactive Timeframe Bar (Trim) */}
      <div className="p-3.5 rounded-xl bg-zinc-900/60 border border-zinc-700/40 space-y-3">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <Scissors className="w-3.5 h-3.5 text-primary" />
            <p className="text-xs font-semibold text-zinc-300">{t("download.trim.label")}</p>
          </div>
          <label className="flex items-center gap-2 cursor-pointer select-none">
            <input
              type="checkbox"
              checked={!!config.trim}
              onChange={(e) =>
                patch({
                  trim: e.target.checked
                    ? {
                        startTime: "00:00",
                        endTime: formatSecondsToTimestamp(maxDuration),
                      }
                    : undefined,
                })
              }
              className="accent-primary rounded cursor-pointer"
            />
            <span className="text-xs text-zinc-400 font-medium hover:text-zinc-200 transition-colors">
              {t("download.trim.enabled")}
            </span>
          </label>
        </div>

        {config.trim && (
          <div className="space-y-3 pt-1">
            {/* Range Timeline Slider */}
            <div className="px-1 pt-1">
              <Slider.Root
                className="relative flex items-center select-none touch-none w-full h-6 cursor-pointer group"
                value={[sliderStart, sliderEnd]}
                min={0}
                max={maxDuration}
                step={1}
                minStepsBetweenThumbs={1}
                onValueChange={([newStart, newEnd]) => {
                  patch({
                    trim: {
                      startTime: formatSecondsToTimestamp(newStart),
                      endTime: formatSecondsToTimestamp(newEnd),
                    },
                  });
                }}
              >
                <Slider.Track className="bg-zinc-800/90 relative grow rounded-full h-2.5 overflow-hidden border border-zinc-700/50 shadow-inner">
                  <Slider.Range className="absolute bg-gradient-to-r from-primary via-purple-500 to-primary rounded-full h-full shadow-[0_0_12px_hsl(var(--primary)/0.6)]" />
                </Slider.Track>
                <Slider.Thumb
                  className="block w-4.5 h-4.5 bg-white rounded-full shadow-lg ring-2 ring-primary ring-offset-2 ring-offset-zinc-950 focus:outline-none cursor-grab active:cursor-grabbing hover:scale-125 transition-transform"
                  aria-label="Start time"
                />
                <Slider.Thumb
                  className="block w-4.5 h-4.5 bg-white rounded-full shadow-lg ring-2 ring-primary ring-offset-2 ring-offset-zinc-950 focus:outline-none cursor-grab active:cursor-grabbing hover:scale-125 transition-transform"
                  aria-label="End time"
                />
              </Slider.Root>

              {/* Timeline duration markers */}
              <div className="flex justify-between items-center text-[10px] text-zinc-500 font-mono mt-1 px-0.5">
                <span>00:00</span>
                <span>{formatSecondsToTimestamp(maxDuration * 0.25)}</span>
                <span>{formatSecondsToTimestamp(maxDuration * 0.5)}</span>
                <span>{formatSecondsToTimestamp(maxDuration * 0.75)}</span>
                <span>{formatSecondsToTimestamp(maxDuration)}</span>
              </div>
            </div>

            {/* Time Indicators & Selected Duration Badge */}
            <div className="flex items-center justify-between text-xs bg-zinc-800/50 px-3 py-1.5 rounded-lg border border-zinc-700/30">
              <div className="flex items-center gap-1.5 text-zinc-300">
                <Clock className="w-3.5 h-3.5 text-primary" />
                <span className="text-[11px] text-zinc-400">Selected:</span>
                <span className="font-mono font-semibold text-primary">
                  {formatSecondsToTimestamp(selectedDuration)}
                </span>
              </div>
              <div className="text-[11px] text-zinc-400 font-mono">
                Total: <span className="text-zinc-200">{formatSecondsToTimestamp(maxDuration)}</span>
              </div>
            </div>

            {/* Quick Presets */}
            <div className="flex items-center gap-1.5 flex-wrap">
              <span className="text-[11px] text-zinc-500 font-medium mr-1 flex items-center gap-1">
                <Sparkles className="w-3 h-3 text-zinc-500" />
                Presets:
              </span>
              <button
                type="button"
                onClick={() =>
                  patch({
                    trim: {
                      startTime: "00:00",
                      endTime: formatSecondsToTimestamp(maxDuration),
                    },
                  })
                }
                className="px-2 py-0.5 text-[11px] font-medium rounded-md bg-zinc-800/80 hover:bg-zinc-700/80 text-zinc-300 border border-zinc-700/40 transition-colors"
              >
                Full
              </button>
              <button
                type="button"
                onClick={() =>
                  patch({
                    trim: {
                      startTime: "00:00",
                      endTime: formatSecondsToTimestamp(Math.min(30, maxDuration)),
                    },
                  })
                }
                className="px-2 py-0.5 text-[11px] font-medium rounded-md bg-zinc-800/80 hover:bg-zinc-700/80 text-zinc-300 border border-zinc-700/40 transition-colors"
              >
                First 30s
              </button>
              <button
                type="button"
                onClick={() =>
                  patch({
                    trim: {
                      startTime: "00:00",
                      endTime: formatSecondsToTimestamp(Math.min(60, maxDuration)),
                    },
                  })
                }
                className="px-2 py-0.5 text-[11px] font-medium rounded-md bg-zinc-800/80 hover:bg-zinc-700/80 text-zinc-300 border border-zinc-700/40 transition-colors"
              >
                First 1m
              </button>
              {maxDuration > 60 && (
                <button
                  type="button"
                  onClick={() =>
                    patch({
                      trim: {
                        startTime: formatSecondsToTimestamp(Math.max(0, maxDuration - 30)),
                        endTime: formatSecondsToTimestamp(maxDuration),
                      },
                    })
                  }
                  className="px-2 py-0.5 text-[11px] font-medium rounded-md bg-zinc-800/80 hover:bg-zinc-700/80 text-zinc-300 border border-zinc-700/40 transition-colors"
                >
                  Last 30s
                </button>
              )}
            </div>

            {/* Fine-tune Text Inputs */}
            <div className="grid grid-cols-2 gap-2.5 pt-1">
              <div>
                <label className="text-[11px] font-medium text-zinc-400 mb-1 block">
                  {t("download.trim.start")}
                </label>
                <input
                  placeholder="00:00"
                  value={config.trim.startTime ?? ""}
                  onChange={(e) => patch({ trim: { ...config.trim!, startTime: e.target.value } })}
                  className="w-full px-2.5 py-1.5 bg-zinc-800/90 border border-zinc-700/60 rounded-md text-xs text-zinc-100 placeholder:text-zinc-600 focus:outline-none focus:border-primary font-mono shadow-sm"
                />
              </div>
              <div>
                <label className="text-[11px] font-medium text-zinc-400 mb-1 block">
                  {t("download.trim.end")}
                </label>
                <input
                  placeholder={formatSecondsToTimestamp(maxDuration)}
                  value={config.trim.endTime ?? ""}
                  onChange={(e) => patch({ trim: { ...config.trim!, endTime: e.target.value } })}
                  className="w-full px-2.5 py-1.5 bg-zinc-800/90 border border-zinc-700/60 rounded-md text-xs text-zinc-100 placeholder:text-zinc-600 focus:outline-none focus:border-primary font-mono shadow-sm"
                />
              </div>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
