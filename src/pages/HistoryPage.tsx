import { useState, useEffect, useCallback } from "react";
import { useTranslation } from "react-i18next";
import { History, Search, Trash2, RotateCcw, FolderOpen } from "lucide-react";
import { getHistory, clearHistory, searchHistoryItems, openFolder, onDownloadComplete } from "@/lib/tauri";
import type { HistoryItem } from "@/types/download";
import { formatDuration } from "@/types/download";
import { platformIcon, platformColor, relativeTime } from "@/lib/utils";

export function HistoryPage() {
  const { t } = useTranslation();
  const [items, setItems] = useState<HistoryItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [query, setQuery] = useState("");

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

  const handleClear = async () => {
    if (!confirm(t("history.clear_confirm"))) return;
    await clearHistory();
    setItems([]);
  };

  return (
    <div className="flex flex-col h-full">
      {/* Header */}
      <div className="flex items-center justify-between px-6 h-16 shrink-0 border-b border-border">
        <div className="flex items-center gap-3">
          <div className="w-8 h-8 rounded-lg bg-primary/10 flex items-center justify-center">
            <History className="w-4 h-4 text-primary" />
          </div>
          <h1 className="text-lg font-semibold text-foreground">{t("history.title")}</h1>
        </div>
        {items.length > 0 && (
          <button
            onClick={handleClear}
            className="flex items-center gap-1.5 text-xs text-muted-foreground hover:text-red-400 transition-colors"
          >
            <Trash2 className="w-3.5 h-3.5" />
            {t("history.clear_all")}
          </button>
        )}
      </div>

      {/* Search */}
      <div className="px-6 py-3">
        <div className="relative">
          <Search className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-muted-foreground" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={t("history.search_placeholder")}
            className="w-full pl-10 pr-4 py-2 bg-background border border-input rounded-lg text-sm text-foreground placeholder:text-muted-foreground focus:outline-none focus:border-primary/50 transition-colors"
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
        ) : (
          items.map((item) => (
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
                    onClick={() => openFolder(item.outputPath)}
                    className="p-1.5 rounded-md text-muted-foreground hover:text-primary hover:bg-muted transition-colors"
                    title={t("queue.actions.open_folder")}
                  >
                    <FolderOpen className="w-3.5 h-3.5" />
                  </button>
                )}
                <button
                  className="p-1.5 rounded-md text-muted-foreground hover:text-primary hover:bg-muted transition-colors"
                  title={t("history.redownload")}
                >
                  <RotateCcw className="w-3.5 h-3.5" />
                </button>
              </div>
            </div>
          ))
        )}
      </div>
    </div>
  );
}
