import { useRef } from "react";
import { useTranslation } from "react-i18next";
import { Layers, Film, Music, Magnet } from "lucide-react";
import { cn } from "@/lib/utils";
import type { DownloadCategory } from "@/store/useQueueStore";

export interface CategoryCounts {
  all: number;
  video: number;
  audio: number;
  torrent: number;
}

interface Props {
  value: DownloadCategory;
  onChange: (category: DownloadCategory) => void;
  counts: CategoryCounts;
  ariaLabel: string;
}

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

export function CategoryFilterBar({ value, onChange, counts, ariaLabel }: Props) {
  const { t } = useTranslation();
  const tabRefs = useRef<(HTMLButtonElement | null)[]>([]);

  const handleKeyDown = (e: React.KeyboardEvent<HTMLButtonElement>, index: number) => {
    let nextIndex: number | null = null;
    if (e.key === "ArrowRight") {
      nextIndex = (index + 1) % CATEGORIES.length;
    } else if (e.key === "ArrowLeft") {
      nextIndex = (index - 1 + CATEGORIES.length) % CATEGORIES.length;
    } else if (e.key === "Home") {
      nextIndex = 0;
    } else if (e.key === "End") {
      nextIndex = CATEGORIES.length - 1;
    }

    if (nextIndex !== null) {
      e.preventDefault();
      const target = tabRefs.current[nextIndex];
      onChange(CATEGORIES[nextIndex].id);
      target?.focus();
      target?.scrollIntoView({ block: "nearest", inline: "nearest" });
    }
  };

  return (
    <div
      role="tablist"
      aria-label={ariaLabel}
      className="flex items-center gap-1 flex-nowrap overflow-x-auto no-scrollbar min-w-0"
    >
      {CATEGORIES.map((cat, idx) => {
        const Icon = cat.icon;
        const isSelected = value === cat.id;
        const count = counts[cat.id];

        return (
          <button
            key={cat.id}
            ref={(el) => {
              tabRefs.current[idx] = el;
            }}
            type="button"
            role="tab"
            aria-selected={isSelected}
            tabIndex={isSelected ? 0 : -1}
            onClick={(e) => {
              onChange(cat.id);
              e.currentTarget.scrollIntoView({ block: "nearest", inline: "nearest" });
            }}
            onKeyDown={(e) => handleKeyDown(e, idx)}
            className={cn(
              "filter-tab shrink-0 flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-xs font-medium transition-colors select-none",
              "text-muted-foreground hover:text-foreground hover:bg-muted/50",
              "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary"
            )}
          >
            <Icon className={cn("w-3.5 h-3.5 shrink-0", isSelected ? "text-primary" : "text-muted-foreground")} />
            <span>{t(cat.labelKey, cat.fallback)}</span>
            {count > 0 && (
              <span
                className={cn(
                  "text-[10px] px-1.5 py-0.25 rounded-full min-w-[18px] text-center leading-tight font-mono",
                  isSelected
                    ? "bg-primary/20 text-primary"
                    : "bg-muted text-muted-foreground"
                )}
              >
                {count}
              </span>
            )}
          </button>
        );
      })}
    </div>
  );
}
