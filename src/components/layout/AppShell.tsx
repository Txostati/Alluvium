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
  const renderPage = () => {
    switch (view) {
      case "queue":        return <QueuePage />;
      case "history":     return <HistoryPage />;
      case "subtitle-generator": return <SubtitleGeneratorPage />;
      case "settings":    return <SettingsPage />;
    }
  };

  return (
    <div className="flex flex-col h-screen bg-background select-none overflow-hidden">
      <TitleBar />
      <div className="flex flex-1 overflow-hidden">
        <Sidebar view={view} setView={setView} />
        <main className="flex-1 overflow-y-auto overflow-x-hidden bg-background">
          <div className="animate-fade-in">
            {renderPage()}
          </div>
        </main>
      </div>
    </div>
  );
}
