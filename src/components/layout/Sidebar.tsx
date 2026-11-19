import {
  Download,
  History,

  Settings,
  BadgeCheck,
  MessageSquare,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import { cn } from "@/lib/utils";
import { useQueueStore } from "@/store/useQueueStore";
import type { View } from "@/App";

interface NavItem {
  id: View;
  icon: React.ElementType;
  labelKey: string;
}

const NAV_ITEMS: NavItem[] = [
  { id: "queue",         icon: Download,   labelKey: "sidebar.queue" },
  { id: "history",      icon: History,    labelKey: "sidebar.history" },
  { id: "subtitle-generator", icon: MessageSquare, labelKey: "sidebar.subtitle_generator" },
  { id: "settings",     icon: Settings,   labelKey: "sidebar.settings" },
];

interface Props {
  view: View;
  setView: (v: View) => void;
}

export function Sidebar({ view, setView }: Props) {
  const { t } = useTranslation();
  const activeCount = useQueueStore((s) => s.activeCount());

  return (
    <nav className="flex flex-row w-full shrink-0 bg-background px-4 pb-3 pt-1 gap-2 items-center">
      {NAV_ITEMS.map((item) => {
        const Icon = item.icon;
        const isActive = view === item.id;
        const showBadge = item.id === "queue" && activeCount > 0;

        return (
          <button
            key={item.id}
            onClick={() => setView(item.id)}
            className={cn("nav-item !py-2", isActive && "active")}
          >
            <Icon className={cn("w-4 h-4 shrink-0", isActive ? "text-primary" : "text-muted-foreground")} />
            <span className="text-[13px]">{t(item.labelKey)}</span>
            {showBadge && (
              <span className="ml-1 text-[10px] font-bold px-1.5 py-0.5 rounded-full bg-primary text-primary-foreground min-w-[18px] text-center leading-tight">
                {activeCount}
              </span>
            )}
          </button>
        );
      })}

      {/* Version on the far right */}
      <div className="ml-auto hidden sm:flex">
        <div className="flex items-center gap-1.5 text-muted-foreground/60 text-[11px] pr-2">
          <BadgeCheck className="w-3 h-3" />
          <span>v0.1.0</span>
        </div>
      </div>
    </nav>
  );
}
