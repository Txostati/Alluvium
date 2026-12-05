import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Plus, Download, Trash2 } from "lucide-react";
import { useQueueStore, type DownloadCategory } from "@/store/useQueueStore";
import { useSettingsStore } from "@/store/useSettingsStore";
import { AddDownloadDialog } from "@/components/download/AddDownloadDialog";
import { QueueItem } from "@/components/queue/QueueItem";
import { CategoryFilterBar, type CategoryCounts } from "@/components/ui/CategoryFilterBar";
import type { DownloadJob } from "@/types/download";

function getJobCategory(job: DownloadJob): Exclude<DownloadCategory, "all"> {
  const type = job.config?.downloadType;
  if (type === "audio") return "audio";
  if (type === "torrent" || job.platform?.toLowerCase() === "bittorrent") return "torrent";
  return "video";
}

export function QueuePage() {
  const { t } = useTranslation();
  const [dialogOpen, setDialogOpen] = useState(false);
  const jobsMap = useQueueStore((s) => s.jobs);
  const categoryFilter = useQueueStore((s) => s.categoryFilter);
  const setCategoryFilter = useQueueStore((s) => s.setCategoryFilter);
  const clearCompletedJobs = useQueueStore((s) => s.clearCompletedJobs);
  const isVertical = useSettingsStore((s) => s.settings?.navLayout === "vertical");
  const jobs = Object.values(jobsMap);

  const counts = useMemo<CategoryCounts>(() => {
    const c: CategoryCounts = { all: jobs.length, video: 0, audio: 0, torrent: 0 };
    for (const job of jobs) {
      c[getJobCategory(job)] += 1;
    }
    return c;
  }, [jobs]);

  const completedCount = useMemo(
    () => jobs.filter((j) => ["complete", "failed", "cancelled"].includes(j.status)).length,
    [jobs]
  );

  // Sort: active first, then by created time desc, filtered by active category
  const filtered = useMemo(() => {
    const list =
      categoryFilter === "all"
        ? jobs
        : jobs.filter((job) => getJobCategory(job) === categoryFilter);

    const activeStatuses = ["downloading", "postProcessing", "fetchingInfo", "queued"];
    return [...list].sort((a, b) => {
      const aActive = activeStatuses.includes(a.status);
      const bActive = activeStatuses.includes(b.status);
      if (aActive && !bActive) return -1;
      if (!aActive && bActive) return 1;
      return b.createdAt - a.createdAt;
    });
  }, [jobs, categoryFilter]);

  return (
    <div className="flex flex-col h-full">
      {/* Header */}
      <div className="flex items-center justify-between px-6 h-14 shrink-0">
        <div className="flex items-center gap-3">
          <div className="w-8 h-8 rounded-lg bg-primary/10 flex items-center justify-center">
            <Download className="w-4 h-4 text-primary" />
          </div>
          <div>
            <div className="flex items-center gap-2">
              <h1 className="text-lg font-semibold text-foreground">{t("queue.title")}</h1>
              {isVertical && categoryFilter !== "all" && (
                <span className="text-[11px] font-medium px-2 py-0.5 rounded-full bg-primary/15 text-primary">
                  {t(`categories.${categoryFilter}`, categoryFilter)}
                </span>
              )}
            </div>
            {jobs.length > 0 && (
              <p className="text-[11px] text-muted-foreground">
                {jobs.length} {jobs.length === 1 ? "download" : "downloads"}
              </p>
            )}
          </div>
        </div>
        <div className="flex items-center gap-2">
          {isVertical && completedCount > 0 && (
            <button
              type="button"
              onClick={clearCompletedJobs}
              className="flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-xs font-medium text-muted-foreground hover:text-foreground hover:bg-muted/60 transition-colors"
              title={t("queue.clear_completed", "Clear Completed")}
            >
              <Trash2 className="w-3.5 h-3.5" />
              <span className="hidden sm:inline">{t("queue.clear_completed", "Clear Completed")}</span>
            </button>
          )}
          <button
            type="button"
            onClick={() => setDialogOpen(true)}
            className="flex items-center gap-2 px-3.5 py-1.5 rounded-lg bg-primary hover:bg-primary/90 text-white text-xs font-medium transition-all duration-150 hover:shadow-lg hover:shadow-primary/20 active:scale-95"
          >
            <Plus className="w-3.5 h-3.5" />
            {t("download.add")}
          </button>
        </div>
      </div>

      {/* Category Filter Bar (shown in main area only for Horizontal top-bar layout) */}
      {!isVertical && (
        <div className="flex items-center justify-between gap-2 px-6 py-1.5 shrink-0">
          <CategoryFilterBar
            value={categoryFilter}
            onChange={setCategoryFilter}
            counts={counts}
            ariaLabel={t("categories.filter_queue", "Filter queue by category")}
          />
          {completedCount > 0 && (
            <button
              type="button"
              onClick={clearCompletedJobs}
              className="shrink-0 flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-[11px] font-medium text-muted-foreground hover:text-foreground hover:bg-muted/60 transition-colors"
              title={t("queue.clear_completed", "Clear Completed")}
            >
              <Trash2 className="w-3.5 h-3.5" />
              <span className="hidden sm:inline">{t("queue.clear_completed", "Clear Completed")}</span>
            </button>
          )}
        </div>
      )}

      {/* Job list */}
      <div className="flex-1 overflow-y-auto px-4 py-3 space-y-2">
        {jobs.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-full text-center py-16">
            <div className="w-16 h-16 rounded-2xl bg-primary/40 flex items-center justify-center mb-4 border border-primary/30">
              <Download className="w-8 h-8 text-primary/60" />
            </div>
            <p className="text-muted-foreground font-medium">{t("queue.empty")}</p>
            <p className="text-muted-foreground/70 text-sm mt-1">{t("queue.empty_subtitle")}</p>
            <button
              type="button"
              onClick={() => setDialogOpen(true)}
              className="mt-6 px-5 py-2.5 rounded-lg bg-primary/20 hover:bg-primary/30 text-primary text-sm font-medium border border-primary/30 transition-colors"
            >
              {t("download.add")}
            </button>
          </div>
        ) : filtered.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-full text-center py-16">
            <p className="text-muted-foreground text-sm font-medium">
              {t("categories.empty_category", {
                defaultValue: `No ${categoryFilter} items in queue`,
                category: t(`categories.${categoryFilter}`, categoryFilter),
              })}
            </p>
            <button
              type="button"
              onClick={() => setCategoryFilter("all")}
              className="mt-3 px-3.5 py-1.5 rounded-lg bg-secondary hover:bg-secondary/80 text-secondary-foreground text-xs font-medium transition-colors"
            >
              {t("categories.show_all", "Show All")}
            </button>
          </div>
        ) : (
          filtered.map((job) => <QueueItem key={job.id} job={job} />)
        )}
      </div>

      <AddDownloadDialog open={dialogOpen} onClose={() => setDialogOpen(false)} />
    </div>
  );
}
