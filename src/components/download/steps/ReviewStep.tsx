import { CheckCircle } from "lucide-react";
import type { MediaInfo, DownloadConfig } from "@/types/download";
import { formatDuration } from "@/types/download";

interface Props {
  mediaInfo: MediaInfo;
  config: DownloadConfig;
  url?: string;
}

export function ReviewStep({ mediaInfo, config }: Props) {

  const rows: { label: string; value: string }[] = [
    { label: "Type", value: config.downloadType },
    { label: "Container", value: config.container.toUpperCase() },
    ...(config.downloadType === "video" ? [
      { label: "Resolution", value: config.resolution ?? "best" },
      { label: "Video Codec", value: config.videoCodec ?? "best" },
      { label: "FPS", value: config.fps ?? "best" },
    ] : [
      { label: "Bitrate", value: config.audioBitrate ?? "best" },
    ]),
    ...(config.subtitles.enabled ? [
      { label: "Subtitles", value: `${config.subtitles.languages.join(", ")} (${config.subtitles.mode})` },
    ] : []),
    { label: "Metadata", value: [
      config.metadata.embedMetadata && "tags",
      config.metadata.embedThumbnail && "thumbnail",
      config.metadata.embedChapters && "chapters",
    ].filter(Boolean).join(", ") || "none" },
    ...(config.trim ? [
      { label: "Trim", value: `${config.trim.startTime || "0"} → ${config.trim.endTime || "end"}` },
    ] : []),
    { label: "Output", value: config.outputDir },
  ];

  return (
    <div className="space-y-4">
      {/* Media preview */}
      <div className="flex gap-3 p-3 rounded-xl bg-zinc-800/30 border border-zinc-700/30">
        <img
          src={mediaInfo.thumbnail}
          alt=""
          className="w-20 h-14 rounded-lg object-cover bg-zinc-700 shrink-0"
        />
        <div className="min-w-0">
          <p className="text-sm font-semibold text-zinc-100 line-clamp-2">{mediaInfo.title}</p>
          <p className="text-xs text-zinc-500 mt-0.5">
            {mediaInfo.uploader && `${mediaInfo.uploader} · `}
            {mediaInfo.platform}
            {mediaInfo.duration && ` · ${formatDuration(mediaInfo.duration)}`}
          </p>
        </div>
      </div>

      {/* Config summary */}
      <div className="rounded-xl border border-zinc-700/30 overflow-hidden">
        {rows.filter(r => r.value).map((row, i) => (
          <div key={i} className="flex items-center justify-between px-4 py-2.5 border-b border-zinc-800/60 last:border-b-0 even:bg-zinc-800/20">
            <span className="text-xs text-zinc-500">{row.label}</span>
            <span className="text-xs font-medium text-zinc-300 text-right max-w-[60%] truncate font-mono">{row.value}</span>
          </div>
        ))}
      </div>

      <div className="flex items-center gap-2 text-xs text-emerald-400">
        <CheckCircle className="w-3.5 h-3.5" />
        <span>Ready to download. Click "Start Download" to begin.</span>
      </div>
    </div>
  );
}
