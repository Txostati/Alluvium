import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Plus, Download } from "lucide-react";
import { useQueueStore } from "@/store/useQueueStore";
import { AddDownloadDialog } from "@/components/download/AddDownloadDialog";
import { QueueItem } from "@/components/queue/QueueItem";

export function QueuePage() {
  const { t } = useTranslation();
  const [dialogOpen, setDialogOpen] = useState(false);
  const jobsMap = useQueueStore((s) => s.jobs);
  const jobs = Object.values(jobsMap);

  // Sort: active first, then by created time desc
  const sorted = [...jobs].sort((a, b) => {
    const activeStatuses = ["downloading", "postProcessing", "fetchingInfo", "queued"];
    const aActive = activeStatuses.includes(a.status);
    const bActive = activeStatuses.includes(b.status);
    if (aActive && !bActive) return -1;
    if (!aActive && bActive) return 1;
    return b.createdAt - a.createdAt;
  });

  return (
    <div className="flex flex-col h-full">
      {/* Header */}
      <div className="flex items-center justify-between px-6 py-4 border-b border-zinc-800/60">
        <div>
          <h1 className="text-lg font-semibold text-zinc-100">{t("queue.title")}</h1>
          {jobs.length > 0 && (
            <p className="text-xs text-zinc-500 mt-0.5">
              {jobs.length} {jobs.length === 1 ? "download" : "downloads"}
            </p>
          )}
        </div>
        <button
          onClick={() => setDialogOpen(true)}
          className="flex items-center gap-2 px-4 py-2 rounded-lg bg-primary hover:bg-primary text-white text-sm font-medium transition-all duration-150 hover:shadow-lg hover:shadow-primary/20 active:scale-95"
        >
          <Plus className="w-4 h-4" />
          {t("download.add")}
        </button>
      </div>

      {/* Job list */}
      <div className="flex-1 overflow-y-auto px-4 py-3 space-y-2">
        {sorted.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-full text-center py-20">
            <div className="w-16 h-16 rounded-2xl bg-primary/40 flex items-center justify-center mb-4 border border-primary/30">
              <Download className="w-8 h-8 text-primary/60" />
            </div>
            <p className="text-zinc-400 font-medium">{t("queue.empty")}</p>
            <p className="text-zinc-600 text-sm mt-1">{t("queue.empty_subtitle")}</p>
            <button
              onClick={() => setDialogOpen(true)}
              className="mt-6 px-5 py-2.5 rounded-lg bg-primary/20 hover:bg-primary/30 text-primary text-sm font-medium border border-primary/30 transition-colors"
            >
              {t("download.add")}
            </button>
          </div>
        ) : (
          sorted.map((job) => <QueueItem key={job.id} job={job} />)
        )}
      </div>

      <AddDownloadDialog open={dialogOpen} onClose={() => setDialogOpen(false)} />
    </div>
  );
}
