import { useState, useEffect } from "react";
import { useTranslation } from "react-i18next";
import { History, Search, Trash2, RotateCcw } from "lucide-react";
import { getHistory, clearHistory, searchHistoryItems } from "@/lib/tauri";
import type { HistoryItem } from "@/types/download";
import { formatDuration } from "@/types/download";
import { platformIcon, platformColor, relativeTime } from "@/lib/utils";

export function HistoryPage() {
  const { t } = useTranslation();
  const [items, setItems] = useState<HistoryItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [query, setQuery] = useState("");

  const load = async () => {
    setLoading(true);
    try {
      const data = query.trim()
        ? await searchHistoryItems(query)
        : await getHistory(0, 100);
      setItems(data);
    } catch { /* ignore */ }
    finally { setLoading(false); }
  };

  useEffect(() => { load(); }, [query]);

  const handleClear = async () => {
    if (!confirm(t("history.clear_confirm"))) return;
    await clearHistory();
    setItems([]);
  };

  return (
    <div className="flex flex-col h-full">
      <div className="flex items-center justify-between px-6 py-4 border-b border-zinc-800/60">
        <div className="flex items-center gap-2">
          <History className="w-5 h-5 text-zinc-400" />
          <h1 className="text-lg font-semibold text-zinc-100">{t("history.title")}</h1>
        </div>
        {items.length > 0 && (
          <button
            onClick={handleClear}
            className="flex items-center gap-1.5 text-xs text-zinc-500 hover:text-red-400 transition-colors"
          >
            <Trash2 className="w-3.5 h-3.5" />
            {t("history.clear_all")}
          </button>
        )}
      </div>

      {/* Search */}
      <div className="px-6 py-3 border-b border-zinc-800/40">
        <div className="relative">
          <Search className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-zinc-500" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={t("history.search_placeholder")}
            className="w-full pl-10 pr-4 py-2 bg-zinc-800/60 border border-zinc-700/60 rounded-lg text-sm text-zinc-100 placeholder:text-zinc-500 focus:outline-none focus:border-primary/50 transition-colors"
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
            <p className="text-zinc-400 text-sm">{t("history.empty")}</p>
            <p className="text-zinc-600 text-xs mt-1">{t("history.empty_subtitle")}</p>
          </div>
        ) : (
          items.map((item) => (
            <div key={item.id} className="flex gap-3 p-3 rounded-xl bg-zinc-900/50 border border-zinc-800/50 hover:border-zinc-700/50 transition-all group">
              <div className="w-16 h-10 rounded-md overflow-hidden bg-zinc-800 shrink-0">
                {item.thumbnail ? (
                  <img src={item.thumbnail} alt="" className="w-full h-full object-cover" />
                ) : (
                  <div className="w-full h-full flex items-center justify-center text-xl">
                    {platformIcon(item.platform)}
                  </div>
                )}
              </div>
              <div className="flex-1 min-w-0">
                <p className="text-sm font-medium text-zinc-200 line-clamp-1">{item.title}</p>
                <div className="flex items-center gap-2 text-[11px] text-zinc-500 mt-0.5">
                  <span className={platformColor(item.platform)}>{item.platform}</span>
                  <span>· {relativeTime(item.completedAt)}</span>
                  {item.duration && <span>· {formatDuration(item.duration)}</span>}
                </div>
              </div>
              <button
                className="opacity-0 group-hover:opacity-100 text-zinc-600 hover:text-primary transition-all"
                title={t("history.redownload")}
              >
                <RotateCcw className="w-3.5 h-3.5" />
              </button>
            </div>
          ))
        )}
      </div>
    </div>
  );
}
