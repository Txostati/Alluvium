import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { BinaryVersions } from "@/types/download";
import { CheckCircle2, DownloadCloud, Loader2, AlertCircle } from "lucide-react";

interface DownloadProgress {
  id: string;
  percent: number;
  status: string;
}

export function SetupWizardModal() {
  const [isOpen, setIsOpen] = useState(false);
  const [, setIsChecking] = useState(true);
  const [binaries, setBinaries] = useState<{
    ytdlp: { status: 'pending' | 'downloading' | 'done' | 'error', percent: number, text: string };
    ffmpeg: { status: 'pending' | 'downloading' | 'done' | 'error', percent: number, text: string };
    whisper: { status: 'pending' | 'downloading' | 'done' | 'error', percent: number, text: string };
  }>({
    ytdlp: { status: 'pending', percent: 0, text: 'Waiting...' },
    ffmpeg: { status: 'pending', percent: 0, text: 'Waiting...' },
    whisper: { status: 'pending', percent: 0, text: 'Waiting...' },
  });
  
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    checkAndDownload();
  }, []);

  const checkAndDownload = async () => {
    try {
      setIsChecking(true);
      const versions = await invoke<BinaryVersions>("check_binary_versions");
      
      const missing = !versions.ytdlp || !versions.ffmpeg || !versions.whisper;
      if (!missing) {
        setIsOpen(false);
        setIsChecking(false);
        return;
      }

      setIsOpen(true);
      setIsChecking(false);

      if (versions.ytdlp) updateBinaryState("ytdlp", { status: 'done', percent: 100, text: 'Installed' });
      if (versions.ffmpeg) updateBinaryState("ffmpeg", { status: 'done', percent: 100, text: 'Installed' });
      if (versions.whisper) updateBinaryState("whisper", { status: 'done', percent: 100, text: 'Installed' });

      // Start downloads
      const unlisten = await listen<DownloadProgress>("binary-download-progress", (event) => {
        const { id, percent, status } = event.payload;
        if (id === 'ytdlp' || id === 'ffmpeg' || id === 'whisper') {
           updateBinaryState(id, {
             status: percent === 100 ? 'done' : 'downloading',
             percent,
             text: status
           });
        }
      });

      // Run sequentially to prevent overwhelming the network/disk
      if (!versions.ytdlp) {
        updateBinaryState("ytdlp", { status: 'downloading', percent: 0, text: 'Starting download...' });
        await invoke("download_ytdlp");
      }
      if (!versions.ffmpeg) {
        updateBinaryState("ffmpeg", { status: 'downloading', percent: 0, text: 'Starting download...' });
        await invoke("download_ffmpeg");
      }
      if (!versions.whisper) {
        updateBinaryState("whisper", { status: 'downloading', percent: 0, text: 'Starting download...' });
        await invoke("download_whisper_cpp");
      }

      unlisten();
      
      // Give a tiny delay before closing so user sees 100%
      setTimeout(() => setIsOpen(false), 1000);

    } catch (e: any) {
      setError(e.toString());
    }
  };

  const updateBinaryState = (id: keyof typeof binaries, update: any) => {
    setBinaries(prev => ({ ...prev, [id]: { ...prev[id], ...update } }));
  };

  if (!isOpen) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-sm transition-all duration-300">
      <div className="w-[480px] bg-card border border-border/50 rounded-2xl shadow-2xl p-6 flex flex-col items-center">
        
        <div className="w-16 h-16 rounded-full bg-primary/10 flex items-center justify-center mb-6 ring-4 ring-primary/5">
          <DownloadCloud className="w-8 h-8 text-primary" />
        </div>
        
        <h2 className="text-2xl font-bold text-card-foreground mb-2 text-center tracking-tight">Setting up Alluvium</h2>
        <p className="text-muted-foreground text-center mb-8 px-4 leading-relaxed">
          Downloading required core components so the app works perfectly out of the box. This only happens once.
        </p>

        {error && (
          <div className="w-full bg-destructive/10 border border-destructive/20 text-destructive px-4 py-3 rounded-lg mb-6 flex gap-3 text-sm">
            <AlertCircle className="w-5 h-5 shrink-0" />
            <div className="break-all">{error}</div>
          </div>
        )}

        <div className="w-full space-y-4">
          <DownloadItem title="YT-DLP (Video Engine)" state={binaries.ytdlp} />
          <DownloadItem title="FFmpeg (Media Processor)" state={binaries.ffmpeg} />
          <DownloadItem title="Whisper.cpp (Subtitle AI)" state={binaries.whisper} />
        </div>

      </div>
    </div>
  );
}

function DownloadItem({ title, state }: { title: string, state: any }) {
  return (
    <div className="bg-muted/30 border border-border/40 rounded-xl p-4 flex flex-col gap-3">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-3">
          {state.status === 'done' ? (
            <CheckCircle2 className="w-5 h-5 text-emerald-500" />
          ) : state.status === 'downloading' ? (
            <Loader2 className="w-5 h-5 text-primary animate-spin" />
          ) : (
            <div className="w-5 h-5 rounded-full border-2 border-muted-foreground/30" />
          )}
          <span className="font-medium text-foreground/90">{title}</span>
        </div>
        <span className="text-xs font-medium text-muted-foreground bg-muted px-2 py-1 rounded-md">
          {state.status === 'done' ? '100%' : `${Math.round(state.percent)}%`}
        </span>
      </div>
      
      <div className="w-full h-1.5 bg-muted rounded-full overflow-hidden">
        <div 
          className={`h-full rounded-full transition-all duration-300 ease-out ${state.status === 'done' ? 'bg-emerald-500' : 'bg-primary'}`}
          style={{ width: `${Math.max(state.percent, 2)}%` }}
        />
      </div>
      
      <div className="text-[11px] text-muted-foreground/70 truncate uppercase tracking-wider font-medium">
        {state.text}
      </div>
    </div>
  );
}
