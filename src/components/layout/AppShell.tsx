import { type View } from "@/App";
import { TitleBar } from "./TitleBar";
import { Sidebar } from "./Sidebar";
import { QueuePage } from "@/pages/QueuePage";
import { HistoryPage } from "@/pages/HistoryPage";
import { SettingsPage } from "@/pages/SettingsPage";
import { SubtitleGeneratorPage } from "@/pages/SubtitleGeneratorPage";
import { useSettingsStore } from "@/store/useSettingsStore";
import { cn } from "@/lib/utils";

interface Props {
  view: View;
  setView: (v: View) => void;
}

export function AppShell({ view, setView }: Props) {
  const navLayout = useSettingsStore((s) => s.settings?.navLayout ?? "horizontal");
  const isVertical = navLayout === "vertical";

  return (
    <div className="flex flex-col h-screen bg-background select-none overflow-hidden">
      <TitleBar />
      <div
        className={cn(
          "flex flex-1 min-h-0 overflow-hidden",
          isVertical ? "flex-row" : "flex-col"
        )}
      >
        <Sidebar view={view} setView={setView} layout={navLayout} />
        <main className="flex-1 min-w-0 min-h-0 overflow-hidden bg-background relative pr-3 pb-1.5">
          <div className={view === "queue" ? "h-full animate-fade-in" : "hidden"}>
            <QueuePage />
          </div>
          {view === "history" && (
            <div className="h-full animate-fade-in">
              <HistoryPage />
            </div>
          )}
          <div className={view === "subtitle-generator" ? "h-full animate-fade-in" : "hidden"}>
            <SubtitleGeneratorPage />
          </div>
          {view === "settings" && (
            <div className="h-full animate-fade-in">
              <SettingsPage />
            </div>
          )}
        </main>
      </div>
    </div>
  );
}
