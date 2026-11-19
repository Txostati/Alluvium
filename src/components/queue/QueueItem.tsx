import { useTranslation } from "react-i18next";
import { cn } from "@/lib/utils";
import type { DownloadJob } from "@/types/download";
import { useQueueStore } from "@/store/useQueueStore";
import { openFolder } from "@/lib/tauri";
import { X, FolderOpen, CheckCircle, XCircle, Loader2, Clock } from "lucide-react";
import { platformIcon, platformColor } from "@/lib/utils";

interface Props {
  job: DownloadJob;
}

const STATUS_ICONS: Record<string, React.ElementType> = {
  queued: Clock,
  fetchingInfo: Loader2,
  downloading: Loader2,
  postProcessing: Loader2,
  complete: CheckCircle,
  failed: XCircle,
  cancelled: XCircle,
};

export function QueueItem({ job }: Props) {
  const { t } = useTranslation();
  const { cancelJobAction, removeJob } = useQueueStore();

  const isActive = ["queued", "fetchingInfo", "downloading", "postProcessing"].includes(job.status);
  const Icon = STATUS_ICONS[job.status] ?? Clock;
  const isSpinning = ["fetchingInfo", "downloading", "postProcessing"].includes(job.status);

  return (
    <div className={cn(
      "group relative flex gap-3 p-3 rounded-xl border transition-all duration-200",
      "bg-card border-border hover:border-primary/30",
      job.status === "complete" && "border-emerald-900/30 bg-emerald-950/10",
      job.status === "failed" && "border-red-900/30 bg-red-950/10",
    )}>
      {/* Thumbnail */}
      <div className="relative w-24 h-14 rounded-lg overflow-hidden bg-muted shrink-0">
        {job.thumbnail ? (
          <img src={job.thumbnail} alt="" className="w-full h-full object-cover" />
        ) : (
          <div className="w-full h-full flex items-center justify-center text-2xl">
            {platformIcon(job.platform)}
          </div>
        )}
      </div>

      {/* Content */}
      <div className="flex-1 min-w-0">
        {/* Title row */}
        <div className="flex items-start gap-2">
          <p className="text-sm font-medium text-foreground line-clamp-1 flex-1">{job.title}</p>
          <span className={cn(
            "shrink-0 text-[10px] font-semibold px-1.5 py-0.5 rounded-full capitalize",
            `status-${job.status}`
          )}>
            {t(`queue.status.${job.status.replace("P", "_p").toLowerCase()}`)}
          </span>
        </div>

        {/* Platform + meta */}
        <div className="flex items-center gap-2 mt-0.5 text-[11px] text-muted-foreground">
          <span className={cn("capitalize font-medium", platformColor(job.platform))}>
            {job.platform}
          </span>
          {job.speed && <span>· {job.speed}</span>}
          {job.eta && <span>· ETA {job.eta}</span>}
          {job.fileSize && <span>· {job.fileSize}</span>}
        </div>

        {/* Progress bar */}
        {isActive && (
          <div className="mt-2.5 progress-track">
            {job.progress > 0 ? (
              <div
                className="progress-fill"
                style={{ width: `${Math.min(job.progress, 100)}%` }}
              />
            ) : (
              <div className="progress-indeterminate" />
            )}
          </div>
        )}
        {isActive && (
          <div className="flex items-center justify-between text-[11px] text-muted-foreground/90 mt-1.5 font-medium">
            <span className={cn(job.progress === 0 && "text-teal-400 font-medium")}>
              {job.progress > 0
                ? `${job.progress.toFixed(1)}%${job.fileSize ? ` of ${job.fileSize}` : ""}`
                : (job.config.downloadType === "torrent" ? (job.speed || "Connecting to swarm & discovering peers...") : "Starting download...")
              }
            </span>
            {job.progress > 0 && job.speed && (
              <span className="font-mono text-xs text-foreground/90 font-semibold px-1.5 py-0.5 rounded bg-white/5 border border-white/5">
                {job.speed}
              </span>
            )}
          </div>
        )}

        {/* Error */}
        {job.error && (
          <p className="text-[11px] text-red-400 mt-1.5 p-1.5 rounded bg-red-950/20 border border-red-900/30 line-clamp-2">
            {job.error}
          </p>
        )}
      </div>

      {/* Actions */}
      <div className="flex flex-col gap-1 shrink-0">
        {isActive ? (
          <button
            onClick={() => cancelJobAction(job.id)}
            title={t("queue.actions.cancel")}
            className="w-7 h-7 flex items-center justify-center rounded-md text-muted-foreground hover:text-destructive hover:bg-destructive/10 transition-colors"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        ) : (
          <button
            onClick={() => removeJob(job.id)}
            title={t("queue.actions.remove")}
            className="w-7 h-7 flex items-center justify-center rounded-md text-muted-foreground/70 hover:text-foreground hover:bg-muted transition-colors opacity-0 group-hover:opacity-100"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        )}
        {job.status === "complete" && (job.outputPath || job.config?.outputDir) && (
          <button
            onClick={() => {
              const target = job.outputPath || job.config?.outputDir;
              if (target) openFolder(target);
            }}
            title={t("queue.actions.open_folder")}
            className="w-7 h-7 flex items-center justify-center rounded-md text-muted-foreground hover:text-primary hover:bg-primary/10 transition-colors"
          >
            <FolderOpen className="w-3.5 h-3.5" />
          </button>
        )}
      </div>

      {/* Spinning indicator on active */}
      {isSpinning && (
        <div className="absolute top-2 right-2">
          <Icon className={cn("w-3.5 h-3.5 text-primary", isSpinning && "animate-spin")} />
        </div>
      )}
    </div>
  );
}
