import { useTranslation } from "react-i18next";
import { Link, AlertCircle, FileUp } from "lucide-react";
import { open as openFileDialog } from "@tauri-apps/plugin-dialog";

interface Props {
  url: string;
  setUrl: (v: string) => void;
  fetching: boolean;
  error: string | null;
  onFetch: (customUrl?: string) => void;
}

export function URLStep({ url, setUrl, fetching, error, onFetch }: Props) {
  const { t } = useTranslation();

  const handleBrowseTorrent = async () => {
    try {
      const selected = await openFileDialog({
        multiple: false,
        filters: [{ name: "BitTorrent File", extensions: ["torrent"] }],
      });
      if (selected && typeof selected === "string") {
        setUrl(selected);
        onFetch(selected);
      }
    } catch (err) {
      console.error("Failed to select torrent file", err);
    }
  };

  return (
    <div className="space-y-4">
      <div>
        <label className="block text-sm font-medium text-zinc-300 mb-2">
          {t("download.url_label")}
        </label>
        <div className="flex gap-2">
          <div className="relative flex-1">
            <Link className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-zinc-500" />
            <input
              type="text"
              value={url}
              onChange={(e) => setUrl(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && onFetch()}
              placeholder="https://... or magnet:?xt=... or local .torrent"
              className="w-full pl-10 pr-4 py-2.5 bg-zinc-800 border border-zinc-700 rounded-lg text-sm text-zinc-100 placeholder:text-zinc-500 focus:outline-none focus:border-primary focus:ring-1 focus:ring-primary/30 transition-colors font-mono"
              disabled={fetching}
              autoFocus
            />
          </div>
          <button
            type="button"
            onClick={handleBrowseTorrent}
            disabled={fetching}
            className="flex items-center gap-1.5 px-3 py-2.5 rounded-lg bg-zinc-800 hover:bg-zinc-700 border border-zinc-700 text-xs font-medium text-zinc-300 hover:text-white transition-colors shrink-0"
            title="Open local .torrent file"
          >
            <FileUp className="w-4 h-4 text-primary" />
            <span className="hidden sm:inline">.torrent</span>
          </button>
        </div>
      </div>

      {error && (
        <div className="flex items-start gap-2 p-3 rounded-lg bg-red-950/30 border border-red-900/40 text-sm text-red-400">
          <AlertCircle className="w-4 h-4 mt-0.5 shrink-0" />
          <span>{error}</span>
        </div>
      )}

      <div className="p-3 rounded-lg bg-zinc-800/40 border border-zinc-700/40">
        <p className="text-xs text-zinc-500 font-medium mb-1.5">Supported sources & platforms</p>
        <div className="flex flex-wrap gap-1.5">
          {["BitTorrent / Magnet", "YouTube", "Instagram", "Twitter/X", "TikTok", "Facebook", "Reddit", "Twitch", "Vimeo", "SoundCloud", "500+ more"].map((p) => (
            <span key={p} className="px-2 py-0.5 rounded-md bg-zinc-700/60 text-[11px] text-zinc-400">
              {p}
            </span>
          ))}
        </div>
      </div>
    </div>
  );
}
