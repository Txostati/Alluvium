import { useState } from "react";
import { useTranslation } from "react-i18next";
import { X, Loader2, ChevronRight, ChevronLeft, Download } from "lucide-react";
import { cn } from "@/lib/utils";
import { useSettingsStore } from "@/store/useSettingsStore";
import { useQueueStore } from "@/store/useQueueStore";
import { fetchMediaInfo, addToQueue } from "@/lib/tauri";
import type { MediaInfo, DownloadConfig } from "@/types/download";
import { defaultDownloadConfig, isTorrentSource, extractTorrentTitle } from "@/types/download";
import { URLStep } from "./steps/URLStep";
import { QualityStep } from "./steps/QualityStep";
import { SubtitleStep } from "./steps/SubtitleStep";
import { MetadataStep } from "./steps/MetadataStep";
import { ReviewStep } from "./steps/ReviewStep";

interface Props {
  open: boolean;
  onClose: () => void;
  prefillUrl?: string;
}

const STEPS = ["url", "quality", "subtitles", "metadata", "review"] as const;
type Step = typeof STEPS[number];

export function AddDownloadDialog({ open, onClose, prefillUrl }: Props) {
  const { t } = useTranslation();
  const { settings } = useSettingsStore();
  const { addJob } = useQueueStore();

  const [step, setStep] = useState<Step>("url");
  const [url, setUrl] = useState(prefillUrl ?? "");
  const [fetching, setFetching] = useState(false);
  const [fetchError, setFetchError] = useState<string | null>(null);
  const [mediaInfo, setMediaInfo] = useState<MediaInfo | null>(null);
  const [config, setConfig] = useState<DownloadConfig>(
    defaultDownloadConfig(
      settings?.outputDir ?? "", 
      settings?.defaultMetadata,
      settings?.sponsorBlockDefault,
      settings?.cookies,
      settings ?? undefined
    )
  );
  const [submitting, setSubmitting] = useState(false);

  if (!open) return null;

  const stepIndex = STEPS.indexOf(step);
  const isTorrent = config.downloadType === "torrent";
  const displaySteps = isTorrent ? (["url", "review"] as const) : STEPS;
  const displayIndex = displaySteps.indexOf(step as any);

  const canGoBack = step !== "url" && mediaInfo !== null;
  const canGoNext = mediaInfo !== null;

  const handleFetch = async (targetUrl?: string) => {
    const rawUrl = (typeof targetUrl === "string" ? targetUrl : url).trim();
    if (!rawUrl) return;
    setFetching(true);
    setFetchError(null);

    // Check if it's a torrent or magnet link
    if (isTorrentSource(rawUrl)) {
      const torrentTitle = extractTorrentTitle(rawUrl);
      const torrentInfo: MediaInfo = {
        id: "torrent-" + Date.now(),
        url: rawUrl,
        title: torrentTitle,
        thumbnail: "",
        uploader: "BitTorrent",
        platform: "bittorrent",
        formats: [],
        subtitles: {},
        autoSubtitles: {},
        isPlaylist: false,
      };

      setMediaInfo(torrentInfo);
      setConfig({
        ...defaultDownloadConfig(
          settings?.outputDir ?? "", 
          settings?.defaultMetadata,
          settings?.sponsorBlockDefault,
          settings?.cookies,
          settings ?? undefined
        ),
        downloadType: "torrent",
      });
      setStep("review");
      setFetching(false);
      return;
    }

    try {
      const info = await fetchMediaInfo(rawUrl);
      setMediaInfo(info);
      setConfig(defaultDownloadConfig(
        settings?.outputDir ?? "", 
        settings?.defaultMetadata,
        settings?.sponsorBlockDefault,
        settings?.cookies,
        settings ?? undefined
      ));
      setStep("quality");
    } catch (e: unknown) {
      setFetchError(e instanceof Error ? e.message : String(e));
    } finally {
      setFetching(false);
    }
  };

  const handleNext = () => {
    if (isTorrent) {
      setStep("review");
      return;
    }
    const nextIdx = stepIndex + 1;
    if (nextIdx < STEPS.length) setStep(STEPS[nextIdx]);
  };

  const handleBack = () => {
    if (isTorrent) {
      setStep("url");
      return;
    }
    const prevIdx = stepIndex - 1;
    if (prevIdx >= 0) setStep(STEPS[prevIdx]);
  };

  const handleSubmit = async () => {
    if (!mediaInfo) return;
    setSubmitting(true);
    const downloadUrl = (mediaInfo.url || url).trim();
    try {
      const jobId = await addToQueue(
        downloadUrl,
        config,
        mediaInfo.title,
        mediaInfo.thumbnail,
        mediaInfo.platform
      );
      // Optimistically add to store
      addJob({
        id: jobId,
        url: downloadUrl,
        title: mediaInfo.title,
        thumbnail: mediaInfo.thumbnail,
        platform: mediaInfo.platform,
        status: "queued",
        progress: 0,
        config,
        createdAt: Date.now() / 1000,
      });
      onClose();
      resetDialog();
    } catch (e) {
      console.error("Failed to queue download", e);
    } finally {
      setSubmitting(false);
    }
  };

  const resetDialog = () => {
    setStep("url");
    setUrl(prefillUrl ?? "");
    setMediaInfo(null);
    setFetchError(null);
    setConfig(defaultDownloadConfig(settings?.outputDir ?? "", settings?.defaultMetadata));
  };

  const handleClose = () => {
    onClose();
    resetDialog();
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
      {/* Backdrop */}
      <div
        className="absolute inset-0 bg-black/70 backdrop-blur-sm"
        onClick={handleClose}
      />

      {/* Dialog */}
      <div className="relative z-10 w-full max-w-2xl bg-card border border-border rounded-2xl shadow-2xl overflow-hidden flex flex-col max-h-[85vh]">
        {/* Header */}
        <div className="flex items-center justify-between px-6 py-4 border-b border-zinc-800">
          <div>
            <h2 className="text-base font-semibold text-foreground">{t("download.add")}</h2>
            {/* Step indicator */}
            <div className="flex items-center gap-1 mt-1.5">
              {displaySteps.map((s, i) => (
                <div key={s} className="flex items-center gap-1">
                  <div className={cn(
                    "w-1.5 h-1.5 rounded-full transition-colors",
                    i <= displayIndex ? "bg-primary" : "bg-zinc-700"
                  )} />
                </div>
              ))}
              <span className="ml-2 text-[11px] text-muted-foreground capitalize">
                {t(`download.steps.${step}`)}
              </span>
            </div>
          </div>
          <button
            onClick={handleClose}
            className="w-8 h-8 flex items-center justify-center rounded-lg text-muted-foreground hover:text-foreground hover:bg-muted transition-colors"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* Media info preview (when fetched) */}
        {mediaInfo && step !== "url" && (
          <div className="flex items-center gap-3 px-6 py-3 bg-muted/30 border-b border-border">
            {mediaInfo.thumbnail ? (
              <img
                src={mediaInfo.thumbnail}
                alt=""
                className="w-12 h-8 rounded object-cover bg-muted shrink-0"
              />
            ) : (
              <div className="w-12 h-8 rounded bg-teal-500/10 border border-teal-500/20 flex items-center justify-center text-sm shrink-0">
                🧲
              </div>
            )}
            <div className="min-w-0">
              <p className="text-sm font-medium text-foreground line-clamp-1">{mediaInfo.title}</p>
              <p className="text-[11px] text-muted-foreground">{mediaInfo.uploader} · {mediaInfo.platform}</p>
            </div>
          </div>
        )}

        {/* Step content */}
        <div className="flex-1 overflow-y-auto px-6 py-5">
          {step === "url" && (
            <URLStep
              url={url}
              setUrl={setUrl}
              fetching={fetching}
              error={fetchError}
              onFetch={handleFetch}
            />
          )}
          {step === "quality" && mediaInfo && (
            <QualityStep
              mediaInfo={mediaInfo}
              config={config}
              setConfig={setConfig}
            />
          )}
          {step === "subtitles" && mediaInfo && (
            <SubtitleStep
              mediaInfo={mediaInfo}
              config={config}
              setConfig={setConfig}
            />
          )}
          {step === "metadata" && (
            <MetadataStep config={config} setConfig={setConfig} />
          )}
          {step === "review" && mediaInfo && (
            <ReviewStep
              mediaInfo={mediaInfo}
              config={config}
              url={url}
            />
          )}
        </div>

        {/* Footer nav */}
        <div className="flex items-center justify-between px-6 py-4 border-t border-border bg-card">
          <button
            onClick={handleBack}
            disabled={!canGoBack}
            className={cn(
              "flex items-center gap-1.5 px-3 py-2 rounded-lg text-sm font-medium transition-colors",
              canGoBack
                ? "text-muted-foreground hover:text-foreground hover:bg-muted"
                : "text-muted-foreground/30 cursor-not-allowed"
            )}
          >
            <ChevronLeft className="w-4 h-4" />
            {t("common.back")}
          </button>

          {step === "review" ? (
            <button
              onClick={handleSubmit}
              disabled={submitting}
              className="flex items-center gap-2 px-5 py-2 rounded-lg bg-primary hover:bg-primary text-white text-sm font-medium transition-all disabled:opacity-50"
            >
              {submitting ? (
                <Loader2 className="w-4 h-4 animate-spin" />
              ) : (
                <Download className="w-4 h-4" />
              )}
              {t("download.start")}
            </button>
          ) : step === "url" ? (
            <button
              onClick={() => handleFetch()}
              disabled={fetching || !url.trim()}
              className="flex items-center gap-2 px-5 py-2 rounded-lg bg-primary hover:bg-primary text-white text-sm font-medium transition-all disabled:opacity-50"
            >
              {fetching && <Loader2 className="w-4 h-4 animate-spin" />}
              {fetching ? t("download.fetching") : t("download.fetch")}
            </button>
          ) : (
            <button
              onClick={handleNext}
              disabled={!canGoNext}
              className="flex items-center gap-1.5 px-5 py-2 rounded-lg bg-primary hover:bg-primary text-white text-sm font-medium transition-all"
            >
              {t("common.next")}
              <ChevronRight className="w-4 h-4" />
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
