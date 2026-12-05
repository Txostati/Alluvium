import { useState, useEffect } from "react";

import { MessageSquare, Upload, Play, CheckCircle2, Loader2, AlertCircle } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { checkBinaryVersions, downloadWhisperCpp, generateLocalSubtitles, onSubtitleProgress, onSubtitleComplete } from "@/lib/tauri";
import { open } from "@tauri-apps/plugin-dialog";
import { cn } from "@/lib/utils";
import { Select } from "@/components/ui/Select";
export function SubtitleGeneratorPage() {
  const [videoPath, setVideoPath] = useState<string | null>(null);
  const [model, setModel] = useState("base");
  const [language, setLanguage] = useState<string>("");
  const [status, setStatus] = useState<"idle" | "running" | "success" | "error">("idle");
  const [stage, setStage] = useState("");
  const [percent, setPercent] = useState<number | null>(null);
  const [srtPath, setSrtPath] = useState<string | null>(null);
  const [errorMsg, setErrorMsg] = useState("");

  useEffect(() => {
    const unsubProgress = onSubtitleProgress((e) => {
      setStatus("running");
      setStage(e.stage);
      if (e.percent !== undefined) setPercent(e.percent);
    });
    const unsubComplete = onSubtitleComplete((e) => {
      setStatus("success");
      setSrtPath(e.srtPath);
    });
    
    // Listen for error events
    const unsubError = listen<any>("subtitle_generator:error", (e) => {
      setStatus("error");
      setErrorMsg(e.payload.error || "An unknown error occurred");
    });

    // Listen for binary/model download progress events
    const unsubBinary = listen<{ id: string; percent: number; status: string }>(
      "binary-download-progress",
      (e) => {
        const { id, percent: dlPercent, status: dlStatus } = e.payload;
        if (id === "whisper" || id.startsWith("model-")) {
          setPercent(dlPercent);
          setStage(dlStatus);
        }
      }
    );

    return () => {
      unsubProgress.then(fn => fn());
      unsubComplete.then(fn => fn());
      unsubError.then(fn => fn());
      unsubBinary.then(fn => fn());
    };
  }, []);

  const handleSelectVideo = async () => {
    const selected = await open({
      multiple: false,
      filters: [{ name: "Video", extensions: ["mp4", "mkv", "webm", "avi", "mov"] }]
    });
    if (selected && typeof selected === "string") {
      setVideoPath(selected);
      setStatus("idle");
      setSrtPath(null);
      setErrorMsg("");
      setPercent(null);
    }
  };

  const handleGenerate = async () => {
    if (!videoPath) return;
    try {
      setStatus("running");
      setStage("Checking local Whisper engine...");
      setErrorMsg("");
      setSrtPath(null);
      setPercent(null);

      const versions = await checkBinaryVersions();
      if (!versions.whisper) {
        setStage("Installing Whisper.cpp engine (first-time setup)...");
        await downloadWhisperCpp();
      }
      
      setStage(`Downloading/verifying model 'ggml-${model}.bin'...`);
      await invoke("download_whisper_model", { model });
      
      setPercent(0);
      setStage("Starting local Whisper...");
      await generateLocalSubtitles(videoPath, model, language || undefined);
    } catch (e: any) {
      setStatus("error");
      setErrorMsg(e.toString());
    }
  };

  return (
    <div className="flex flex-col h-full bg-background">
      <div className="flex items-center gap-3 px-6 h-16 shrink-0 border-b border-border">
        <div className="w-8 h-8 rounded-lg bg-primary/10 flex items-center justify-center">
          <MessageSquare className="w-4 h-4 text-primary" />
        </div>
        <h1 className="text-lg font-semibold text-foreground">Subtitle Generator</h1>
      </div>

      <div className="flex-1 overflow-y-auto p-6 flex justify-center">
        <div className="max-w-xl w-full space-y-6">
          
          <div className="bg-card border border-border rounded-xl p-6 shadow-sm space-y-6">
            
            <div>
              <label className="block text-sm font-medium text-foreground mb-2">Video File</label>
              <div className="flex gap-2">
                <input 
                  type="text" 
                  readOnly 
                  value={videoPath || ""} 
                  placeholder="Select a video file..." 
                  className="field-input flex-1"
                />
                <button 
                  onClick={handleSelectVideo}
                  className="px-4 py-2 bg-secondary hover:bg-secondary/80 text-secondary-foreground rounded-lg transition-colors border border-border flex items-center gap-2"
                >
                  <Upload className="w-4 h-4" />
                  Select
                </button>
              </div>
            </div>

            <div className="grid grid-cols-2 gap-4">
              <div>
                <label className="block text-sm font-medium text-foreground mb-2">Whisper Model</label>
                <Select
                  value={model}
                  onChange={(val) => setModel(val)}
                  disabled={status === "running"}
                  options={[
                    { value: "tiny", label: "Tiny (Fastest, lowest accuracy)" },
                    { value: "base", label: "Base" },
                    { value: "small", label: "Small" },
                    { value: "medium", label: "Medium" },
                    { value: "large-v3", label: "Large (Slowest, highest accuracy)" }
                  ]}
                />
              </div>
              
              <div>
                <label className="block text-sm font-medium text-foreground mb-2">Language (Optional)</label>
                <input 
                  type="text" 
                  value={language}
                  onChange={(e) => setLanguage(e.target.value)}
                  placeholder="e.g. en, tr"
                  className="field-input w-full"
                  disabled={status === "running"}
                />
                <p className="text-xs text-muted-foreground mt-1">Leave empty to auto-detect</p>
              </div>
            </div>

            <button
              onClick={handleGenerate}
              disabled={!videoPath || status === "running"}
              className={cn(
                "w-full py-3 rounded-lg font-medium flex items-center justify-center gap-2 transition-all",
                !videoPath || status === "running"
                  ? "bg-muted text-muted-foreground cursor-not-allowed"
                  : "bg-primary text-primary-foreground hover:bg-primary/90"
              )}
            >
              {status === "running" ? (
                <>
                  <Loader2 className="w-5 h-5 animate-spin" />
                  Generating...
                </>
              ) : (
                <>
                  <Play className="w-5 h-5" />
                  Generate Subtitles
                </>
              )}
            </button>
          </div>

          {status === "running" && (
            <div className="bg-primary/10 border border-primary/20 rounded-xl p-8 flex flex-col items-center justify-center gap-4 animate-in fade-in zoom-in-95">
              {percent !== null ? (
                <div className="relative w-24 h-24">
                  <svg className="w-full h-full transform -rotate-90" viewBox="0 0 100 100">
                    <circle cx="50" cy="50" r="40" className="stroke-primary/20 fill-none" strokeWidth="8" />
                    <circle 
                      cx="50" 
                      cy="50" 
                      r="40" 
                      className="stroke-primary fill-none transition-all duration-300" 
                      strokeWidth="8" 
                      strokeDasharray="251.2" 
                      strokeDashoffset={251.2 - (251.2 * percent) / 100}
                      strokeLinecap="round" 
                    />
                  </svg>
                  <div className="absolute inset-0 flex items-center justify-center">
                    <span className="text-xl font-bold text-primary">{Math.round(percent)}%</span>
                  </div>
                </div>
              ) : (
                <Loader2 className="w-10 h-10 text-primary animate-spin" />
              )}
              <p className="text-sm font-medium text-primary text-center">{stage}</p>
            </div>
          )}

          {status === "success" && srtPath && (
            <div className="bg-emerald-500/10 border border-emerald-500/20 rounded-xl p-4 flex items-start gap-3 animate-in fade-in zoom-in-95">
              <CheckCircle2 className="w-5 h-5 text-emerald-500 mt-0.5 shrink-0" />
              <div>
                <p className="text-sm font-medium text-emerald-500">Subtitles generated successfully!</p>
                <p className="text-xs text-emerald-600/70 mt-1 font-mono break-all">{srtPath}</p>
              </div>
            </div>
          )}

          {status === "error" && (
            <div className="bg-destructive/10 border border-destructive/20 rounded-xl p-4 flex items-start gap-3 animate-in fade-in zoom-in-95">
              <AlertCircle className="w-5 h-5 text-destructive mt-0.5 shrink-0" />
              <div>
                <p className="text-sm font-medium text-destructive">Failed to generate subtitles</p>
                <p className="text-xs text-destructive/70 mt-1">{errorMsg}</p>
              </div>
            </div>
          )}

        </div>
      </div>
    </div>
  );
}
