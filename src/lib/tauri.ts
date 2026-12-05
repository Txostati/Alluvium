// Typed Tauri IPC wrappers
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  MediaInfo,
  PlaylistEntry,
  DownloadJob,
  DownloadConfig,
  HistoryItem,
  AppSettings,
  BinaryVersions,
  BinaryUpdateInfo,
  DownloadProgressEvent,
  DownloadCompleteEvent,
  DownloadErrorEvent,
  SubtitleProgressEvent,
  SubtitleCompleteEvent,
} from "@/types/download";

// ─── Media Info ────────────────────────────────────────────────────────────────
export const fetchMediaInfo = (url: string) =>
  invoke<MediaInfo>("fetch_media_info", { url });

export const fetchPlaylistInfo = (url: string) =>
  invoke<PlaylistEntry[]>("fetch_playlist_info", { url });

// ─── Queue ─────────────────────────────────────────────────────────────────────
export const addToQueue = (
  url: string,
  config: DownloadConfig,
  title: string,
  thumbnail: string | undefined,
  platform: string
) => invoke<string>("add_to_queue", { url, config, title, thumbnail, platform });

export const getQueue = () => invoke<DownloadJob[]>("get_queue");

export const cancelJob = (jobId: string) =>
  invoke<void>("cancel_job", { jobId });

// ─── History ───────────────────────────────────────────────────────────────────
export const getHistory = (page: number, limit: number) =>
  invoke<HistoryItem[]>("get_history", { page, limit });

export const clearHistory = () => invoke<void>("clear_history");

export const deleteHistoryItem = (id: string) =>
  invoke<void>("delete_history_item", { id });

export const searchHistoryItems = (query: string) =>
  invoke<HistoryItem[]>("search_history", { query });

// ─── Settings ──────────────────────────────────────────────────────────────────
export const getSettings = () => invoke<AppSettings>("get_settings");

export const saveSettings = (settings: AppSettings) =>
  invoke<void>("save_settings", { settings });

export const openFolder = (path: string) =>
  invoke<void>("open_folder", { path });

export interface PlatformInfo {
  os: "windows" | "macos" | "linux" | string;
  desktop?: string | null;
}

export const getPlatformInfo = () =>
  invoke<PlatformInfo>("get_platform_info");

// ─── Binaries ──────────────────────────────────────────────────────────────────
export const checkBinaryVersions = () =>
  invoke<BinaryVersions>("check_binary_versions");

export const checkBinaryUpdates = () =>
  invoke<BinaryUpdateInfo[]>("check_binary_updates");

export const updateYtdlp = () => invoke<void>("update_ytdlp");

export const downloadYtdlp = () => invoke<string>("download_ytdlp");
export const downloadFfmpeg = () => invoke<string>("download_ffmpeg");
export const downloadAria2c = () => invoke<string>("download_aria2c");
export const downloadWhisperCpp = () => invoke<string>("download_whisper_cpp");

// ─── AI Subtitles ──────────────────────────────────────────────────────────────
export const generateLocalSubtitles = (videoPath: string, model: string, language?: string) =>
  invoke<string>("generate_local_subtitles", { videoPath, model, language });


// ─── Event Listeners ───────────────────────────────────────────────────────────
export const onDownloadProgress = (
  cb: (event: DownloadProgressEvent) => void
): Promise<UnlistenFn> =>
  listen<DownloadProgressEvent>("download:progress", (e) => cb(e.payload));

export const onDownloadComplete = (
  cb: (event: DownloadCompleteEvent) => void
): Promise<UnlistenFn> =>
  listen<DownloadCompleteEvent>("download:complete", (e) => cb(e.payload));

export const onDownloadError = (
  cb: (event: DownloadErrorEvent) => void
): Promise<UnlistenFn> =>
  listen<DownloadErrorEvent>("download:error", (e) => cb(e.payload));

export const onSubtitleProgress = (
  cb: (event: SubtitleProgressEvent) => void
): Promise<UnlistenFn> =>
  listen<SubtitleProgressEvent>("subtitle_generator:progress", (e) => cb(e.payload));

export const onSubtitleComplete = (
  cb: (event: SubtitleCompleteEvent) => void
): Promise<UnlistenFn> =>
  listen<SubtitleCompleteEvent>("subtitle_generator:complete", (e) => cb(e.payload));

