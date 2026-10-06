// All shared TypeScript types — mirrors Rust types.rs

export type JobStatus =
  | "queued"
  | "fetchingInfo"
  | "downloading"
  | "postProcessing"
  | "complete"
  | "failed"
  | "cancelled"
  | "paused";

export type Container = "mp4" | "mkv" | "webm" | "mov" | "mp3" | "m4a" | "opus" | "flac" | "wav";
export type Resolution = "best" | "4320p" | "2160p" | "1440p" | "1080p" | "720p" | "480p" | "360p";
export type VideoCodec = "h264" | "vp9" | "av1" | "hevc" | "best";
export type Fps = "60" | "30" | "best";
export type AudioFormat = "mp3" | "m4a" | "opus" | "flac" | "wav" | "best";
export type AudioBitrate = "320k" | "256k" | "192k" | "128k" | "best";
export type SubtitleMode = "embed" | "burnIn" | "sidecar";
export type SubtitleFormat = "srt" | "vtt" | "ass";
export type DownloadType = "video" | "audio" | "playlist";
export type Theme = "dark" | "light" | "system";
export interface SubtitleConfig {
  enabled: boolean;
  languages: string[];
  includeAuto: boolean;
  mode: SubtitleMode;
  format: SubtitleFormat;
}

export interface MetadataConfig {
  embedMetadata: boolean;
  embedChapters: boolean;
  embedThumbnail: boolean;
  exportThumbnail: boolean;
  exportDescription: boolean;
  exportInfoJson: boolean;
  splitChapters: boolean;
}

export interface TrimConfig {
  startTime?: string;
  endTime?: string;
}

export interface SponsorBlockConfig {
  removeCategories: string[];
  markCategories: string[];
}

export interface CookieConfig {
  source: { browser: string } | { file: string };
}

export interface DownloadConfig {
  outputDir: string;
  downloadType: DownloadType;
  container: Container;
  resolution?: Resolution;
  videoCodec?: VideoCodec;
  fps?: Fps;
  audioFormat?: AudioFormat;
  audioBitrate?: AudioBitrate;
  audioTrackId?: string;
  subtitles: SubtitleConfig;
  metadata: MetadataConfig;
  trim?: TrimConfig;
  sponsorBlock?: SponsorBlockConfig;

  cookies?: CookieConfig;
  proxy?: string;
  speedLimit?: string;
  aria2c: boolean;
  fragmentConcurrency?: number;
  playlistItems?: number[];
}

export interface DownloadJob {
  id: string;
  url: string;
  title: string;
  thumbnail?: string;
  platform: string;
  status: JobStatus;
  progress: number;
  speed?: string;
  eta?: string;
  fileSize?: string;
  outputPath?: string;
  config: DownloadConfig;
  error?: string;
  createdAt: number;
  completedAt?: number;
}

export interface MediaFormat {
  formatId: string;
  ext: string;
  resolution?: string;
  width?: number;
  height?: number;
  fps?: number;
  vcodec?: string;
  acodec?: string;
  filesize?: number;
  tbr?: number;
  abr?: number;
  vbr?: number;
  formatNote?: string;
}

export interface SubtitleTrack {
  ext: string;
  url?: string;
  name?: string;
}

export interface Chapter {
  title: string;
  startTime: number;
  endTime: number;
}

export interface PlaylistEntry {
  id: string;
  title: string;
  url: string;
  thumbnail?: string;
  duration?: number;
  uploader?: string;
  index: number;
}

export interface MediaInfo {
  id: string;
  url: string;
  title: string;
  description?: string;
  thumbnail: string;
  duration?: number;
  uploader?: string;
  platform: string;
  formats: MediaFormat[];
  subtitles: Record<string, SubtitleTrack[]>;
  autoSubtitles: Record<string, SubtitleTrack[]>;
  chapters?: Chapter[];
  isPlaylist: boolean;
  entries?: PlaylistEntry[];
}

export interface HistoryItem {
  id: string;
  url: string;
  title: string;
  thumbnail?: string;
  platform: string;
  outputPath: string;
  fileSize?: number;
  duration?: number;
  completedAt: number;
  configJson: string;
}

export interface AppSettings {
  outputDir: string;
  maxConcurrent: number;
  fragmentConcurrency: number;
  theme: Theme;
  language: string;
  ytdlpPath?: string;
  ffmpegPath?: string;
  ffprobePath?: string;
  whisperPath?: string;

  proxy?: string;
  speedLimit?: string;
  sponsorBlockDefault?: SponsorBlockConfig;
  cookies?: CookieConfig;

  writeFilenameTemplate: string;
  rateLimitRequests: boolean;
  accentColor: string;
  defaultMetadata: MetadataConfig;
}

export interface BinaryVersions {
  ytdlp?: string;
  ffmpeg?: string;
  ffprobe?: string;
  whisper?: string;

}

// Event payloads
export interface DownloadProgressEvent {
  id: string;
  percent: number;
  speed?: string;
  eta?: string;
  fileSize?: string;
  fragmentIndex?: number;
  fragmentCount?: number;
}

export interface DownloadCompleteEvent {
  id: string;
  outputPath: string;
  fileSize?: number;
}

export interface DownloadErrorEvent {
  id: string;
  message: string;
}

export interface SubtitleProgressEvent {
  id: string;
  stage: string;
  percent?: number;
}

export interface SubtitleCompleteEvent {
  id: string;
  srtPath: string;
}

// Default configs
export const defaultSubtitleConfig = (): SubtitleConfig => ({
  enabled: false,
  languages: [],
  includeAuto: false,
  mode: "embed",
  format: "srt",
});

export const defaultMetadataConfig = (): MetadataConfig => ({
  embedMetadata: true,
  embedChapters: true,
  embedThumbnail: false,
  exportThumbnail: false,
  exportDescription: false,
  exportInfoJson: false,
  splitChapters: false,
});

export const defaultDownloadConfig = (
  outputDir: string, 
  defaultMetadata?: MetadataConfig,
  sponsorBlockDefault?: SponsorBlockConfig,
  cookies?: CookieConfig
): DownloadConfig => ({
  outputDir,
  downloadType: "video",
  container: "mp4",
  resolution: "1080p",
  videoCodec: "best",
  fps: "best",
  audioBitrate: "best",
  subtitles: defaultSubtitleConfig(),
  metadata: defaultMetadata ?? defaultMetadataConfig(),
  sponsorBlock: sponsorBlockDefault,
  cookies: cookies,
  aria2c: false,
});

export function formatDuration(seconds?: number): string {
  if (!seconds) return "--:--";
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = Math.floor(seconds % 60);
  if (h > 0) return `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  return `${m}:${String(s).padStart(2, "0")}`;
}

export function formatBytes(bytes?: number): string {
  if (!bytes) return "";
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
  return `${(bytes / 1024 / 1024 / 1024).toFixed(2)} GB`;
}
