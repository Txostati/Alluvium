import { useState, useEffect, useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { History, Search, Trash2, FolderOpen, X } from "lucide-react";
import {
  getHistory,
  clearHistory,
  deleteHistoryItem,
  searchHistoryItems,
  openFolder,
  onDownloadComplete,
} from "@/lib/tauri";
import type { HistoryItem } from "@/types/download";
import { formatDuration } from "@/types/download";
import { platformIcon, platformColor, relativeTime } from "@/lib/utils";
import { useQueueStore, type DownloadCategory } from "@/store/useQueueStore";
import { useSettingsStore } from "@/store/useSettingsStore";
import { CategoryFilterBar, type CategoryCounts } from "@/components/ui/CategoryFilterBar";

function getHistoryCategory(item: HistoryItem): Exclude<DownloadCategory, "all"> {
  if (item.platform?.toLowerCase() === "bittorrent") return "torrent";
  if (item.configJson) {
    try {
      const parsed = JSON.parse(item.configJson);
      if (parsed?.downloadType === "audio") return "audio";
      if (parsed?.downloadType === "torrent") return "torrent";
    } catch {
      // Fallback to video
    }
  }
  return "video";
}

export function HistoryPage() {
  const { t } = useTranslation();
  const [items, setItems] = useState<HistoryItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [query, setQuery] = useState("");

  const category = useQueueStore((s) => s.historyCategoryFilter);
  const setCategory = useQueueStore((s) => s.setHistoryCategoryFilter);
  const setHistoryCategoryCounts = useQueueStore((s) => s.setHistoryCategoryCounts);
  const isVertical = useSettingsStore((s) => s.settings?.navLayout === "vertical");

  const load = useCallback(async (showSkeleton = true) => {
    if (showSkeleton) setLoading(true);
    try {
      const data = query.trim()
        ? await searchHistoryItems(query)
        : await getHistory(0, 100);
      setItems(data);
    } catch { /* ignore */ }
    finally { setLoading(false); }
  }, [query]);

  useEffect(() => { load(items.length === 0); }, [load]);

  useEffect(() => {
    const unsub = onDownloadComplete(() => {
      load(false);
    });
    return () => {
      unsub.then((fn) => fn());
    };
  }, [load]);

  const counts = useMemo<CategoryCounts>(() => {
    const c: CategoryCounts = { all: items.length, video: 0, audio: 0, torrent: 0 };
    for (const item of items) {
      c[getHistoryCategory(item)] += 1;
    }
    return c;
  }, [items]);

  // Sync live history category counts to the shared store for the Left Sidebar
  useEffect(() => {
    setHistoryCategoryCounts(counts);
  }, [counts, setHistoryCategoryCounts]);

  const filteredItems = useMemo(() => {
    if (category === "all") return items;
    return items.filter((item) => getHistoryCategory(item) === category);
  }, [items, category]);

  const handleClear = async () => {
    if (!confirm(t("history.clear_confirm"))) return;
    await clearHistory();
    setItems([]);
  };

  const handleDeleteItem = async (id: string) => {
    try {
      await deleteHistoryItem(id);
      setItems((prev) => prev.filter((item) => item.id !== id));
    } catch { /* ignore */ }
  };

  return (
    <div className="flex flex-col h-full">
      {/* Header */}
      <div className="flex items-center justify-between px-6 h-14 shrink-0">
        <div className="flex items-center gap-3">
          <div className="w-8 h-8 rounded-lg bg-primary/10 flex items-center justify-center">
            <History className="w-4 h-4 text-primary" />
          </div>
          <div className="flex items-center gap-2">
            <h1 className="text-lg font-semibold text-foreground">{t("history.title")}</h1>
            {isVertical && category !== "all" && (
              <span className="text-[11px] font-medium px-2 py-0.5 rounded-full bg-primary/15 text-primary">
                {t(`categories.${category}`, category)}
              </span>
            )}
          </div>
        </div>
        {items.length > 0 && (
          <button
            type="button"
            onClick={handleClear}
            className="flex items-center gap-1.5 text-xs text-muted-foreground hover:text-red-400 transition-colors"
          >
            <Trash2 className="w-3.5 h-3.5" />
            {t("history.clear_all")}
          </button>
        )}
      </div>

      {/* Category filter (horizontal mode only) + Search */}
      <div className="px-6 py-2 space-y-2 shrink-0">
        {!isVertical && (
          <CategoryFilterBar
            value={category}
            onChange={setCategory}
            counts={counts}
            ariaLabel={t("categories.filter_history", "Filter history by category")}
          />
        )}
        <div className="relative">
          <Search className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-muted-foreground" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={t("history.search_placeholder")}
            className="w-full pl-10 pr-4 py-1.5 bg-background border border-input rounded-lg text-sm text-foreground placeholder:text-muted-foreground focus:outline-none focus:border-primary/50 transition-colors"
          />
        </div>
      </div>

      <div className="flex-1 overflow-y-auto px-4 py-3 space-y-1.5">
        {loading ? (
          Array.from({ length: 5 }).map((_, i) => (
            <div key={i} className="h-16 rounded-xl skeleton" />
          ))
        ) : items.length === 0 ? (
          <div className="flex flex-col items-center justify-center py-16 text-center">
            <History className="w-10 h-10 text-zinc-700 mb-3" />
            <p className="text-muted-foreground text-sm">{t("history.empty")}</p>
            <p className="text-muted-foreground/70 text-xs mt-1">{t("history.empty_subtitle")}</p>
          </div>
        ) : filteredItems.length === 0 ? (
          <div className="flex flex-col items-center justify-center py-16 text-center">
            <p className="text-muted-foreground text-sm font-medium">
              {t("categories.empty_history", {
                defaultValue: `No ${category} items in history`,
                category: t(`categories.${category}`, category),
              })}
            </p>
            <button
              type="button"
              onClick={() => setCategory("all")}
              className="mt-3 px-3.5 py-1.5 rounded-lg bg-secondary hover:bg-secondary/80 text-secondary-foreground text-xs font-medium transition-colors"
            >
              {t("categories.show_all", "Show All")}
            </button>
          </div>
        ) : (
          filteredItems.map((item) => (
            <div key={item.id} className="flex gap-3 p-3 rounded-xl bg-card border border-border hover:border-primary/30 transition-all group">
              <div className="w-16 h-10 rounded-md overflow-hidden bg-muted shrink-0">
                {item.thumbnail ? (
                  <img src={item.thumbnail} alt="" className="w-full h-full object-cover" />
                ) : (
                  <div className="w-full h-full flex items-center justify-center text-xl">
                    {platformIcon(item.platform)}
                  </div>
                )}
              </div>
              <div className="flex-1 min-w-0">
                <p className="text-sm font-medium text-foreground line-clamp-1">{item.title}</p>
                <div className="flex items-center gap-2 text-[11px] text-muted-foreground mt-0.5">
                  <span className={platformColor(item.platform)}>{item.platform}</span>
                  <span>· {relativeTime(item.completedAt)}</span>
                  {item.duration && <span>· {formatDuration(item.duration)}</span>}
                </div>
              </div>
              <div className="flex items-center gap-1 opacity-0 group-hover:opacity-100 transition-opacity">
                {item.outputPath && (
                  <button
                    type="button"
                    onClick={() => openFolder(item.outputPath)}
                    className="p-1.5 rounded-md text-muted-foreground hover:text-primary hover:bg-muted transition-colors"
                    title={t("queue.actions.open_folder")}
                  >
                    <FolderOpen className="w-3.5 h-3.5" />
                  </button>
                )}
                <button
                  type="button"
                  onClick={() => handleDeleteItem(item.id)}
                  className="p-1.5 rounded-md text-muted-foreground hover:text-destructive hover:bg-destructive/10 transition-colors"
                  title={t("queue.actions.remove")}
                >
                  <X className="w-3.5 h-3.5" />
                </button>
              </div>
            </div>
          ))
        )}
      </div>
    </div>
  );
}
