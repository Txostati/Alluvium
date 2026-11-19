import { useEffect, useRef, useState, useCallback } from "react";
import { listen } from "@tauri-apps/api/event";
import { useTranslation } from "react-i18next";
import {
  CheckCircle2,
  DownloadCloud,
  Loader2,
  AlertCircle,
  ArrowUpCircle,
  X,
  Sparkles,
} from "lucide-react";
import {
  checkBinaryVersions,
  checkBinaryUpdates,
  downloadYtdlp,
  downloadFfmpeg,
  downloadAria2c,
  downloadWhisperCpp,
} from "@/lib/tauri";
import type { BinaryUpdateInfo } from "@/types/download";

interface DownloadProgress {
  id: string;
  percent: number;
  status: string;
}

type PopupMode =
  | "hidden"
  | "update-available"
  | "downloading"
  | "done"
  | "up-to-date"
  | "error";

export function SetupWizardModal() {
  const { t } = useTranslation();
  const [mode, setMode] = useState<PopupMode>("hidden");
  const [updates, setUpdates] = useState<BinaryUpdateInfo[]>([]);
  const [activeTask, setActiveTask] = useState<{
    id: string;
    name: string;
    percent: number;
    status: string;
  } | null>(null);
  const [doneMessage, setDoneMessage] = useState<string>("");
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [liveAnnouncement, setLiveAnnouncement] = useState<string>("");
  const [isPaused, setIsPaused] = useState(false);

  const popoverRef = useRef<HTMLDivElement | null>(null);
  const priorFocusRef = useRef<HTMLElement | null>(null);
  const dismissTimerRef = useRef<number | null>(null);

  const announce = useCallback((visibleText: string, hasActions: boolean) => {
    const message = hasActions ? `${visibleText}. Actions available.` : visibleText;
    setLiveAnnouncement(message);
    if (typeof document !== "undefined" && "ariaNotify" in document) {
      try {
        (document as any).ariaNotify(message);
      } catch {
        // Fallback to live region
      }
    }
  }, []);

  // Show/hide native top-layer popover when mode changes
  useEffect(() => {
    const el = popoverRef.current;
    if (!el) return;
    const supportsPopover =
      typeof HTMLElement !== "undefined" &&
      Object.prototype.hasOwnProperty.call(HTMLElement.prototype, "popover");

    if (mode !== "hidden") {
      if (document.activeElement instanceof HTMLElement) {
        priorFocusRef.current = document.activeElement;
      }
      if (supportsPopover) {
        try {
          if (!el.matches(":popover-open")) {
            el.showPopover();
          }
        } catch {
          el.classList.add(":popover-open");
        }
      } else {
        el.classList.add(":popover-open");
      }
    } else {
      if (supportsPopover) {
        try {
          if (el.matches(":popover-open")) {
            el.hidePopover();
          }
        } catch {
          el.classList.remove(":popover-open");
        }
      } else {
        el.classList.remove(":popover-open");
      }
    }
  }, [mode]);

  // Auto-dismiss for transient states ("done", "up-to-date"), paused while focused/hovered
  useEffect(() => {
    if (dismissTimerRef.current) {
      window.clearTimeout(dismissTimerRef.current);
      dismissTimerRef.current = null;
    }
    if ((mode === "done" || mode === "up-to-date") && !isPaused) {
      dismissTimerRef.current = window.setTimeout(() => {
        handleDismiss(false);
      }, 3800);
    }
    return () => {
      if (dismissTimerRef.current) {
        window.clearTimeout(dismissTimerRef.current);
      }
    };
  }, [mode, isPaused]);

  const handleDismiss = (wasManual: boolean) => {
    const hadFocusInside =
      popoverRef.current &&
      document.activeElement &&
      popoverRef.current.contains(document.activeElement);

    setMode("hidden");
    setErrorMessage(null);

    if (wasManual && hadFocusInside && priorFocusRef.current) {
      priorFocusRef.current.focus();
    }
  };

  const runBinaryInstaller = async (id: string, name: string) => {
    if (id === "ytdlp") {
      await downloadYtdlp();
    } else if (id === "ffmpeg") {
      await downloadFfmpeg();
    } else if (id === "aria2c") {
      await downloadAria2c();
    } else if (id === "whisper") {
      await downloadWhisperCpp();
    } else {
      throw new Error(`Unknown binary: ${name}`);
    }
  };

  const installOrUpdateItems = async (
    items: { id: string; name: string }[],
    completionText: string
  ) => {
    setErrorMessage(null);
    setMode("downloading");

    const unlisten = await listen<DownloadProgress>(
      "binary-download-progress",
      (event) => {
        const { id, percent, status } = event.payload;
        setActiveTask((prev) => ({
          id,
          name: prev?.id === id ? prev.name : id,
          percent,
          status,
        }));
      }
    );

    try {
      for (const item of items) {
        setActiveTask({
          id: item.id,
          name: item.name,
          percent: 0,
          status: `Starting ${item.name}...`,
        });
        await runBinaryInstaller(item.id, item.name);
      }

      setDoneMessage(completionText);
      setMode("done");
      announce(completionText, false);
      window.dispatchEvent(new CustomEvent("alluvium:binaries-updated"));
    } catch (e: any) {
      const msg = e?.toString() || "Download failed";
      setErrorMessage(msg);
      setMode("error");
      announce(`Error updating components: ${msg}`, false);
    } finally {
      unlisten();
    }
  };

  const checkStartupAndUpdates = useCallback(
    async (manual = false) => {
      try {
        // Defer if a modal dialog is open unless triggered manually
        if (!manual && document.querySelector('[role="dialog"]')) {
          return;
        }

        // 1. Fast local check for required core components (yt-dlp, ffmpeg+ffprobe, aria2c)
        const versions = await checkBinaryVersions();
        const missingRequired: { id: string; name: string }[] = [];

        if (!versions.ytdlp) {
          missingRequired.push({ id: "ytdlp", name: "yt-dlp" });
        }
        if (!versions.ffmpeg || !versions.ffprobe) {
          missingRequired.push({ id: "ffmpeg", name: "FFmpeg" });
        }
        if (!versions.aria2c) {
          missingRequired.push({ id: "aria2c", name: "aria2c" });
        }

        if (missingRequired.length > 0) {
          const names = missingRequired.map((m) => m.name).join(", ");
          announce(`Setting up required components: ${names}`, false);
          await installOrUpdateItems(
            missingRequired,
            t("updates.setup_complete", "Core components installed and ready!")
          );
          return;
        }

        // 2. Background check for available updates
        const report = await checkBinaryUpdates();
        const availableUpdates = report.filter((item) => item.updateAvailable);

        if (availableUpdates.length > 0) {
          setUpdates(availableUpdates);
          setMode("update-available");
          const summary = availableUpdates
            .map((u) =>
              u.currentVersion && u.latestVersion
                ? `${u.name} ${u.currentVersion} to ${u.latestVersion}`
                : u.name
            )
            .join(", ");
          announce(
            `${t("updates.available_title", "Update available")}: ${summary}`,
            true
          );
        } else if (manual) {
          const upToDateMsg = t(
            "updates.all_up_to_date",
            "All components are up to date!"
          );
          setDoneMessage(upToDateMsg);
          setMode("up-to-date");
          announce(upToDateMsg, false);
        }
      } catch (e: any) {
        if (manual) {
          setErrorMessage(e?.toString() || "Failed to check for updates");
          setMode("error");
        }
      }
    },
    [announce, t]
  );

  useEffect(() => {
    // Run automatic background check shortly after app opens
    const timer = window.setTimeout(() => {
      checkStartupAndUpdates(false);
    }, 600);

    const onManualCheck = (e: Event) => {
      const custom = e as CustomEvent<{ manual?: boolean }>;
      checkStartupAndUpdates(custom.detail?.manual ?? true);
    };

    const onInstallSingle = (e: Event) => {
      const custom = e as CustomEvent<{ id: string; name: string }>;
      if (custom.detail?.id) {
        installOrUpdateItems(
          [{ id: custom.detail.id, name: custom.detail.name }],
          t("updates.updated_single", {
            defaultValue: `${custom.detail.name} is ready!`,
            name: custom.detail.name,
          })
        );
      }
    };

    window.addEventListener("alluvium:check-updates", onManualCheck);
    window.addEventListener("alluvium:install-binary", onInstallSingle);

    return () => {
      window.clearTimeout(timer);
      window.removeEventListener("alluvium:check-updates", onManualCheck);
      window.removeEventListener("alluvium:install-binary", onInstallSingle);
    };
  }, [checkStartupAndUpdates, t]);

  const handleApplyUpdates = () => {
    if (updates.length === 0) return;
    const targets = updates.map((u) => ({ id: u.id, name: u.name }));
    const label = targets.map((t) => t.name).join(", ");
    installOrUpdateItems(
      targets,
      t("updates.update_success", {
        defaultValue: `Updated ${label} to latest version!`,
      })
    );
  };

  return (
    <div role="region" aria-label="Notifications">
      <p className="sr-only">Screen reader announcements</p>
      <div
        id="notification-live-region"
        aria-live="assertive"
        className="sr-only"
      >
        {liveAnnouncement}
      </div>

      <div
        ref={popoverRef}
        id="alluvium-status-toast"
        {...({ popover: "manual" } as any)}
        onMouseEnter={() => setIsPaused(true)}
        onMouseLeave={() => setIsPaused(false)}
        onFocusCapture={() => setIsPaused(true)}
        onBlurCapture={(e) => {
          if (!e.currentTarget.contains(e.relatedTarget as Node | null)) {
            setIsPaused(false);
          }
        }}
        className={`toast-popup z-50 ${mode === "hidden" ? "pointer-events-none" : ""}`}
      >
        {mode !== "hidden" && (
          <div className="bg-card/95 backdrop-blur-md border border-border/80 rounded-xl shadow-2xl p-3.5 flex flex-col gap-2.5 ring-1 ring-white/5">
            {/* 1. Update Available State */}
            {mode === "update-available" && (
              <div className="flex items-start gap-3">
                <div className="w-8 h-8 rounded-lg bg-primary/15 border border-primary/25 flex items-center justify-center shrink-0 mt-0.5">
                  <ArrowUpCircle className="w-4 h-4 text-primary" />
                </div>

                <div className="flex-1 min-w-0">
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-xs font-semibold text-foreground tracking-tight">
                      {t("updates.available_title", "Component Update Available")}
                    </span>
                    <button
                      type="button"
                      {...({
                        popovertarget: "alluvium-status-toast",
                        popovertargetaction: "hide",
                      } as any)}
                      onClick={() => handleDismiss(true)}
                      aria-label={t("common.close", "Close")}
                      className="text-muted-foreground hover:text-foreground p-0.5 rounded-md hover:bg-muted/60 transition-colors"
                    >
                      <X className="w-3.5 h-3.5" />
                    </button>
                  </div>

                  <div className="mt-1 space-y-1">
                    {updates.map((u) => (
                      <div
                        key={u.id}
                        className="flex items-center justify-between text-[11px] text-muted-foreground bg-muted/40 px-2 py-1 rounded-md border border-border/40"
                      >
                        <span className="font-medium text-foreground/90">
                          {u.name}
                        </span>
                        <span className="font-mono text-[10px] text-primary font-semibold">
                          {u.currentVersion ? `${u.currentVersion} → ` : ""}
                          {u.latestVersion ?? "latest"}
                        </span>
                      </div>
                    ))}
                  </div>

                  <div className="mt-2.5 flex items-center justify-end gap-2">
                    <button
                      type="button"
                      onClick={() => handleDismiss(true)}
                      className="px-2.5 py-1 rounded-md text-[11px] font-medium text-muted-foreground hover:text-foreground hover:bg-muted/60 transition-colors"
                    >
                      {t("updates.later", "Later")}
                    </button>
                    <button
                      type="button"
                      onClick={handleApplyUpdates}
                      className="flex items-center gap-1.5 px-3 py-1 rounded-md bg-primary hover:bg-primary/90 text-primary-foreground text-[11px] font-semibold shadow-sm transition-all active:scale-95"
                    >
                      <Sparkles className="w-3 h-3" />
                      {t("updates.update_now", "Update Now")}
                    </button>
                  </div>
                </div>
              </div>
            )}

            {/* 2. Downloading / Auto-Setup State */}
            {mode === "downloading" && activeTask && (
              <div className="flex flex-col gap-2">
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-2 min-w-0">
                    <Loader2 className="w-4 h-4 text-primary animate-spin shrink-0" />
                    <span className="text-xs font-semibold text-foreground truncate">
                      {activeTask.name}
                    </span>
                  </div>
                  <span className="text-[11px] font-mono font-semibold text-primary shrink-0">
                    {Math.round(activeTask.percent)}%
                  </span>
                </div>

                <div className="progress-track !h-1.5">
                  {activeTask.percent > 0 ? (
                    <div
                      className="progress-fill"
                      style={{
                        width: `${Math.max(Math.min(activeTask.percent, 100), 3)}%`,
                      }}
                    />
                  ) : (
                    <div className="progress-indeterminate" />
                  )}
                </div>

                <div className="flex items-center justify-between text-[11px] text-muted-foreground">
                  <span className="truncate">{activeTask.status}</span>
                  <DownloadCloud className="w-3.5 h-3.5 text-muted-foreground/60 shrink-0 ml-2" />
                </div>
              </div>
            )}

            {/* 3. Completed / Up-to-date State */}
            {(mode === "done" || mode === "up-to-date") && (
              <div className="flex items-center justify-between gap-3">
                <div className="flex items-center gap-2.5 min-w-0">
                  <div className="w-7 h-7 rounded-lg bg-emerald-500/15 border border-emerald-500/25 flex items-center justify-center shrink-0">
                    <CheckCircle2 className="w-4 h-4 text-emerald-400" />
                  </div>
                  <span className="text-xs font-medium text-foreground truncate">
                    {doneMessage}
                  </span>
                </div>
                <button
                  type="button"
                  {...({
                    popovertarget: "alluvium-status-toast",
                    popovertargetaction: "hide",
                  } as any)}
                  onClick={() => handleDismiss(true)}
                  aria-label={t("common.close", "Close")}
                  className="text-muted-foreground hover:text-foreground p-1 rounded-md hover:bg-muted/60 transition-colors shrink-0"
                >
                  <X className="w-3.5 h-3.5" />
                </button>
              </div>
            )}

            {/* 4. Error State */}
            {mode === "error" && (
              <div className="flex items-start justify-between gap-2.5">
                <div className="flex items-start gap-2.5 min-w-0">
                  <AlertCircle className="w-4 h-4 text-destructive shrink-0 mt-0.5" />
                  <div className="text-xs text-destructive break-words leading-snug">
                    {errorMessage}
                  </div>
                </div>
                <button
                  type="button"
                  {...({
                    popovertarget: "alluvium-status-toast",
                    popovertargetaction: "hide",
                  } as any)}
                  onClick={() => handleDismiss(true)}
                  aria-label={t("common.close", "Close")}
                  className="text-muted-foreground hover:text-foreground p-0.5 rounded-md hover:bg-muted/60 transition-colors shrink-0"
                >
                  <X className="w-3.5 h-3.5" />
                </button>
              </div>
            )}
          </div>
        )}
      </div>
    </div>
  );
}
