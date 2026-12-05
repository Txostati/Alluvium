import { type View } from "@/App";
import { TitleBar } from "./TitleBar";
import { Sidebar } from "./Sidebar";
import { QueuePage } from "@/pages/QueuePage";
import { HistoryPage } from "@/pages/HistoryPage";
import { SettingsPage } from "@/pages/SettingsPage";
import { SubtitleGeneratorPage } from "@/pages/SubtitleGeneratorPage";

interface Props {
  view: View;
  setView: (v: View) => void;
}

export function AppShell({ view, setView }: Props) {
  return (
    <div className="flex flex-col h-screen bg-background select-none overflow-hidden">
      <TitleBar />
      <Sidebar view={view} setView={setView} />
      <main className="flex-1 overflow-hidden bg-background relative">
        <div className={view === "queue" ? "h-full animate-fade-in" : "hidden"}>
          <QueuePage />
        </div>
        <div className={view === "history" ? "h-full animate-fade-in" : "hidden"}>
          <HistoryPage />
        </div>
        <div className={view === "subtitle-generator" ? "h-full animate-fade-in" : "hidden"}>
          <SubtitleGeneratorPage />
        </div>
        <div className={view === "settings" ? "h-full animate-fade-in" : "hidden"}>
          <SettingsPage />
        </div>
      </main>
    </div>
  );
}
