import { useMemo, useState } from "react";
import {
  Download,
  History,
  Settings,
  BadgeCheck,
  MessageSquare,
  PanelLeft,
  PanelTop,
  Layers,
  Film,
  Music,
  Magnet,
  ChevronDown,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import { cn } from "@/lib/utils";
import { useQueueStore, type DownloadCategory } from "@/store/useQueueStore";
import { useSettingsStore } from "@/store/useSettingsStore";
import type { View } from "@/App";

interface NavItem {
  id: View;
  icon: React.ElementType;
  labelKey: string;
}

const NAV_ITEMS: NavItem[] = [
  { id: "queue",              icon: Download,      labelKey: "sidebar.queue" },
  { id: "history",            icon: History,       labelKey: "sidebar.history" },
  { id: "subtitle-generator", icon: MessageSquare, labelKey: "sidebar.subtitle_generator" },
  { id: "settings",           icon: Settings,      labelKey: "sidebar.settings" },
];

const CATEGORIES: {
  id: DownloadCategory;
  icon: React.ElementType;
  labelKey: string;
  fallback: string;
}[] = [
  { id: "all",     icon: Layers, labelKey: "categories.all",     fallback: "All" },
  { id: "video",   icon: Film,   labelKey: "categories.video",   fallback: "Video" },
  { id: "audio",   icon: Music,  labelKey: "categories.audio",   fallback: "Audio" },
  { id: "torrent", icon: Magnet, labelKey: "categories.torrent", fallback: "Torrent" },
];

interface Props {
  view: View;
  setView: (v: View) => void;
  layout?: "horizontal" | "vertical";
}

export function Sidebar({ view, setView, layout = "horizontal" }: Props) {
  const { t } = useTranslation();
  const activeCount = useQueueStore((s) => s.activeCount());
  const jobsMap = useQueueStore((s) => s.jobs);
  const categoryFilter = useQueueStore((s) => s.categoryFilter);
  const setCategoryFilter = useQueueStore((s) => s.setCategoryFilter);
  const historyCategoryFilter = useQueueStore((s) => s.historyCategoryFilter);
  const setHistoryCategoryFilter = useQueueStore((s) => s.setHistoryCategoryFilter);
  const historyCategoryCounts = useQueueStore((s) => s.historyCategoryCounts);
  const updateSettings = useSettingsStore((s) => s.update);

  // Strictly manual expand/collapse per section — never opens or closes automatically
  const [expanded, setExpanded] = useState<{ queue: boolean; history: boolean }>({
    queue: false,
    history: false,
  });

  const isVertical = layout === "vertical";

  const queueCategoryCounts = useMemo(() => {
    const jobs = Object.values(jobsMap);
    const counts = { all: jobs.length, video: 0, audio: 0, torrent: 0 };
    for (const job of jobs) {
      const type = job.config?.downloadType;
      if (type === "audio") counts.audio += 1;
      else if (type === "torrent" || job.platform?.toLowerCase() === "bittorrent") counts.torrent += 1;
      else counts.video += 1;
    }
    return counts;
  }, [jobsMap]);

  const toggleGroup = (group: "queue" | "history") => {
    setExpanded((prev) => ({ ...prev, [group]: !prev[group] }));
  };

  const toggleLayout = () => {
    updateSettings({ navLayout: isVertical ? "horizontal" : "vertical" });
  };

  const toggleTitle = isVertical
    ? t("settings.general.switch_to_horizontal", "Switch to top tabs")
    : t("settings.general.switch_to_vertical", "Switch to left sidebar");

  return (
    <nav
      aria-label="Primary"
      data-layout={layout}
      className={cn(
        "shrink-0 bg-background flex",
        isVertical
          ? "flex-col w-44 px-2 py-2.5 gap-1 overflow-y-auto"
          : "flex-row w-full px-4 pb-2.5 pt-1 gap-1.5 items-center"
      )}
    >
      {NAV_ITEMS.map((item) => {
        const Icon = item.icon;
        const isActive = view === item.id;
        const showBadge = item.id === "queue" && activeCount > 0;
        const isCategoryParent = isVertical && (item.id === "queue" || item.id === "history");
        const groupId = item.id === "queue" || item.id === "history" ? item.id : null;
        const isExpanded = isCategoryParent && groupId !== null && expanded[groupId];

        const currentCat = item.id === "history" ? historyCategoryFilter : categoryFilter;
        const currentCounts = item.id === "history" ? historyCategoryCounts : queueCategoryCounts;

        return (
          <div key={item.id} className={cn(isVertical ? "flex flex-col gap-0.5" : "contents")}>
            <div className={cn(isVertical ? "flex items-center gap-0.5" : "contents")}>
              <button
                type="button"
                onClick={() => setView(item.id)}
                aria-current={isActive ? "page" : undefined}
                title={t(item.labelKey)}
                className={cn(
                  "nav-item",
                  isVertical
                    ? "nav-item-vertical flex-1 min-w-0 justify-start !px-2.5 !py-2"
                    : "nav-item-horizontal !py-2"
                )}
              >
                <Icon
                  aria-hidden="true"
                  className={cn(
                    "w-4 h-4 shrink-0",
                    isActive ? "text-primary" : "text-muted-foreground"
                  )}
                />
                <span className="text-[13px] truncate">{t(item.labelKey)}</span>

                {showBadge && (
                  <span
                    className={cn(
                      "text-[10px] font-bold px-1.5 py-0.5 rounded-full bg-primary text-primary-foreground min-w-[18px] text-center leading-tight",
                      isVertical ? "ml-auto" : "ml-1"
                    )}
                  >
                    {activeCount}
                  </span>
                )}
              </button>

              {isCategoryParent && groupId && (
                <button
                  type="button"
                  onClick={() => toggleGroup(groupId)}
                  aria-expanded={isExpanded}
                  aria-label={t(
                    groupId === "history" ? "categories.filter_history" : "categories.filter_queue",
                    "Toggle categories"
                  )}
                  className="w-7 h-7 shrink-0 flex items-center justify-center rounded-md text-muted-foreground/70 hover:text-foreground hover:bg-muted/60 transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary"
                >
                  <ChevronDown
                    aria-hidden="true"
                    className={cn(
                      "w-3.5 h-3.5 transition-transform duration-150",
                      isExpanded && "rotate-180 text-primary"
                    )}
                  />
                </button>
              )}
            </div>

            {/* Manually expanded category list (Downloads & History in vertical mode) */}
            {isExpanded && groupId && (
              <div
                role="group"
                aria-label={t(
                  groupId === "history" ? "categories.filter_history" : "categories.filter_queue",
                  "Filter by category"
                )}
                className="flex flex-col gap-0.5 pl-5 mt-0.5 mb-1 animate-fade-in"
              >
                {CATEGORIES.map((cat) => {
                  const CatIcon = cat.icon;
                  const isCatSelected = isActive && currentCat === cat.id;
                  const count = currentCounts[cat.id];
                  return (
                    <button
                      key={cat.id}
                      type="button"
                      onClick={() => {
                        if (groupId === "history") {
                          setHistoryCategoryFilter(cat.id);
                          if (view !== "history") setView("history");
                        } else {
                          setCategoryFilter(cat.id);
                          if (view !== "queue") setView("queue");
                        }
                      }}
                      className={cn(
                        "flex items-center gap-2 px-2 py-1 rounded-md text-[12px] transition-colors text-left focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary",
                        isCatSelected
                          ? "text-primary bg-primary/10 font-medium"
                          : "text-muted-foreground hover:text-foreground hover:bg-muted/50"
                      )}
                    >
                      <CatIcon
                        aria-hidden="true"
                        className={cn(
                          "w-3.5 h-3.5 shrink-0",
                          isCatSelected ? "text-primary" : "text-muted-foreground/80"
                        )}
                      />
                      <span className="truncate">{t(cat.labelKey, cat.fallback)}</span>
                      {count > 0 && (
                        <span className="ml-auto text-[10px] font-mono text-muted-foreground">
                          {count}
                        </span>
                      )}
                    </button>
                  );
                })}
              </div>
            )}
          </div>
        );
      })}

      {/* Footer / Far-right controls: layout switcher + version */}
      <div
        className={cn(
          "flex items-center gap-1.5",
          isVertical
            ? "mt-auto pt-2 justify-between px-1"
            : "ml-auto"
        )}
      >
        <button
          type="button"
          onClick={toggleLayout}
          title={toggleTitle}
          aria-label={toggleTitle}
          className="w-7 h-7 flex items-center justify-center rounded-md text-muted-foreground hover:text-foreground hover:bg-muted/60 transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary"
        >
          {isVertical ? (
            <PanelTop aria-hidden="true" className="w-3.5 h-3.5" />
          ) : (
            <PanelLeft aria-hidden="true" className="w-3.5 h-3.5" />
          )}
        </button>

        <div className="hidden sm:flex items-center gap-1.5 text-muted-foreground/60 text-[11px] pr-1">
          <BadgeCheck aria-hidden="true" className="w-3 h-3" />
          <span>v0.1.0</span>
        </div>
      </div>
    </nav>
  );
}
