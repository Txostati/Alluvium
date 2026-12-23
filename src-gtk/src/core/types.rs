use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum JobStatus {
    Queued,
    FetchingInfo,
    Downloading,
    PostProcessing,
    Complete,
    Failed,
    Cancelled,
    Paused,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadJob {
    pub id: String,
    pub url: String,
    pub title: String,
    pub thumbnail: Option<String>,
    pub platform: String,
    pub status: JobStatus,
    pub progress: f64,
    pub speed: Option<String>,
    pub eta: Option<String>,
    pub file_size: Option<String>,
    pub output_path: Option<String>,
    pub config: DownloadConfig,
    pub error: Option<String>,
    pub created_at: i64,
    pub completed_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadConfig {
    pub output_dir: String,
    pub download_type: DownloadType,
    pub container: Container,
    pub resolution: Option<Resolution>,
    pub video_codec: Option<VideoCodec>,
    pub fps: Option<Fps>,
    pub audio_format: Option<AudioFormat>,
    pub audio_bitrate: Option<AudioBitrate>,
    pub audio_track_id: Option<String>,
    pub subtitles: SubtitleConfig,
    pub metadata: MetadataConfig,
    pub trim: Option<TrimConfig>,
    pub sponsor_block: Option<SponsorBlockConfig>,
    pub cookies: Option<CookieConfig>,
    pub proxy: Option<String>,
    pub speed_limit: Option<String>,
    pub aria2c: bool,
    pub fragment_concurrency: Option<u32>,
    pub playlist_items: Option<Vec<u32>>,

    #[serde(default = "default_true")]
    pub overwrite_existing: bool,
    #[serde(default)]
    pub limit_filename_characters: bool,
    #[serde(default = "default_true")]
    pub include_media_id: bool,
    #[serde(default)]
    pub filename_template: Option<String>,
    #[serde(default = "default_true")]
    pub use_part_files: bool,
    #[serde(default)]
    pub crop_audio_thumbnails: bool,
    #[serde(default)]
    pub remove_source_data: bool,
    #[serde(default)]
    pub ffmpeg_threads: u32,
    #[serde(default)]
    pub aria2c_max_connections: Option<u32>,
    #[serde(default)]
    pub aria2c_min_split_size: Option<u32>,
    #[serde(default)]
    pub extra_download_args: Option<String>,
}

impl DownloadConfig {
    pub fn from_settings(settings: &AppSettings) -> Self {
        let video_codec = settings.preferred_video_codec.as_deref().and_then(|s| match s {
            "h264" => Some(VideoCodec::H264),
            "vp9" => Some(VideoCodec::Vp9),
            "av1" => Some(VideoCodec::Av1),
            "hevc" => Some(VideoCodec::Hevc),
            _ => None,
        });
        let audio_format = settings.preferred_audio_codec.as_deref().and_then(|s| match s {
            "mp3" => Some(AudioFormat::Mp3),
            "m4a" => Some(AudioFormat::M4a),
            "opus" => Some(AudioFormat::Opus),
            "flac" => Some(AudioFormat::Flac),
            "wav" => Some(AudioFormat::Wav),
            _ => None,
        });
        let fps = settings.preferred_frame_rate.as_deref().and_then(|s| match s {
            "60" => Some(Fps::F60),
            "30" => Some(Fps::F30),
            _ => None,
        });
        let sub_fmt = match settings.preferred_subtitle_format.as_deref() {
            Some("vtt") => SubtitleFormat::Vtt,
            Some("ass") => SubtitleFormat::Ass,
            _ => SubtitleFormat::Srt,
        };
        Self {
            output_dir: settings.output_dir.clone(),
            download_type: DownloadType::Video,
            container: Container::Mp4,
            resolution: Some(Resolution::Best),
            video_codec: video_codec.or(Some(VideoCodec::Best)),
            fps: fps.or(Some(Fps::Best)),
            audio_format: audio_format.or(Some(AudioFormat::Mp3)),
            audio_bitrate: Some(AudioBitrate::Best),
            audio_track_id: None,
            subtitles: SubtitleConfig {
                enabled: false,
                languages: Vec::new(),
                include_auto: settings.include_auto_generated_subs,
                mode: if settings.embed_subtitles_default {
                    SubtitleMode::Embed
                } else {
                    SubtitleMode::Sidecar
                },
                format: sub_fmt,
            },
            metadata: settings.default_metadata.clone(),
            trim: None,
            sponsor_block: settings.sponsor_block_default.clone(),
            cookies: settings.cookies.clone(),
            proxy: settings.proxy.clone(),
            speed_limit: settings.speed_limit.clone(),
            aria2c: settings.use_aria2c,
            fragment_concurrency: Some(settings.fragment_concurrency),
            playlist_items: None,
            overwrite_existing: settings.overwrite_existing,
            limit_filename_characters: settings.limit_filename_characters,
            include_media_id: settings.include_media_id,
            filename_template: if settings.write_filename_template.trim().is_empty() {
                None
            } else {
                Some(settings.write_filename_template.clone())
            },
            use_part_files: settings.use_part_files,
            crop_audio_thumbnails: settings.crop_audio_thumbnails,
            remove_source_data: settings.remove_source_data,
            ffmpeg_threads: settings.ffmpeg_threads,
            aria2c_max_connections: Some(settings.aria2c_max_connections),
            aria2c_min_split_size: Some(settings.aria2c_min_split_size),
            extra_download_args: settings.ytdlp_download_args.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum DownloadType {
    Video,
    Audio,
    Playlist,
    Torrent,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Container {
    #[serde(rename = "mp4")]
    Mp4,
    #[serde(rename = "mkv")]
    Mkv,
    #[serde(rename = "webm")]
    Webm,
    #[serde(rename = "mov")]
    Mov,
    #[serde(rename = "mp3")]
    Mp3,
    #[serde(rename = "m4a")]
    M4a,
    #[serde(rename = "opus")]
    Opus,
    #[serde(rename = "flac")]
    Flac,
    #[serde(rename = "wav")]
    Wav,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Resolution {
    #[serde(rename = "best")]
    Best,
    #[serde(rename = "4320p")]
    P4320,
    #[serde(rename = "2160p")]
    P2160,
    #[serde(rename = "1440p")]
    P1440,
    #[serde(rename = "1080p")]
    P1080,
    #[serde(rename = "720p")]
    P720,
    #[serde(rename = "480p")]
    P480,
    #[serde(rename = "360p")]
    P360,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum VideoCodec {
    #[serde(rename = "h264")]
    H264,
    #[serde(rename = "vp9")]
    Vp9,
    #[serde(rename = "av1")]
    Av1,
    #[serde(rename = "hevc")]
    Hevc,
    #[serde(rename = "best")]
    Best,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Fps {
    #[serde(rename = "60")]
    F60,
    #[serde(rename = "30")]
    F30,
    #[serde(rename = "best")]
    Best,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AudioFormat {
    #[serde(rename = "mp3")]
    Mp3,
    #[serde(rename = "m4a")]
    M4a,
    #[serde(rename = "opus")]
    Opus,
    #[serde(rename = "flac")]
    Flac,
    #[serde(rename = "wav")]
    Wav,
    #[serde(rename = "best")]
    Best,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AudioBitrate {
    #[serde(rename = "320k")]
    K320,
    #[serde(rename = "256k")]
    K256,
    #[serde(rename = "192k")]
    K192,
    #[serde(rename = "128k")]
    K128,
    #[serde(rename = "best")]
    Best,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleConfig {
    pub enabled: bool,
    pub languages: Vec<String>,
    pub include_auto: bool,
    pub mode: SubtitleMode,
    pub format: SubtitleFormat,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum SubtitleMode {
    Embed,
    BurnIn,
    Sidecar,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SubtitleFormat {
    #[serde(rename = "srt")]
    Srt,
    #[serde(rename = "vtt")]
    Vtt,
    #[serde(rename = "ass")]
    Ass,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MetadataConfig {
    pub embed_metadata: bool,
    pub embed_chapters: bool,
    pub embed_thumbnail: bool,
    pub export_thumbnail: bool,
    pub export_description: bool,
    pub export_info_json: bool,
    pub split_chapters: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrimConfig {
    pub start_time: Option<String>,
    pub end_time: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SponsorBlockConfig {
    pub remove_categories: Vec<String>,
    pub mark_categories: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CookieConfig {
    pub source: CookieSource,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CookieSource {
    Browser(String),
    File(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    pub id: String,
    pub url: String,
    pub title: String,
    pub description: Option<String>,
    pub thumbnail: String,
    pub duration: Option<f64>,
    pub uploader: Option<String>,
    pub platform: String,
    pub formats: Vec<MediaFormat>,
    pub subtitles: HashMap<String, Vec<SubtitleTrack>>,
    pub auto_subtitles: HashMap<String, Vec<SubtitleTrack>>,
    pub chapters: Option<Vec<Chapter>>,
    pub is_playlist: bool,
    pub entries: Option<Vec<PlaylistEntry>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaFormat {
    pub format_id: String,
    pub ext: String,
    pub resolution: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub fps: Option<f64>,
    pub vcodec: Option<String>,
    pub acodec: Option<String>,
    pub filesize: Option<i64>,
    pub tbr: Option<f64>,
    pub abr: Option<f64>,
    pub vbr: Option<f64>,
    pub format_note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleTrack {
    pub ext: String,
    pub url: Option<String>,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Chapter {
    pub title: String,
    pub start_time: f64,
    pub end_time: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistEntry {
    pub id: String,
    pub title: String,
    pub url: String,
    pub thumbnail: Option<String>,
    pub duration: Option<f64>,
    pub uploader: Option<String>,
    pub index: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub output_dir: String,
    pub max_concurrent: u32,
    pub fragment_concurrency: u32,
    pub theme: Theme,
    pub language: String,
    pub ytdlp_path: Option<String>,
    pub ffmpeg_path: Option<String>,
    pub ffprobe_path: Option<String>,
    pub whisper_path: Option<String>,
    #[serde(default)]
    pub aria2c_path: Option<String>,

    pub proxy: Option<String>,
    pub speed_limit: Option<String>,
    pub sponsor_block_default: Option<SponsorBlockConfig>,
    pub cookies: Option<CookieConfig>,

    pub write_filename_template: String,
    pub rate_limit_requests: bool,
    #[serde(default = "default_accent_color")]
    pub accent_color: String,
    #[serde(default = "default_nav_layout")]
    pub nav_layout: String,
    #[serde(default = "default_metadata_config")]
    pub default_metadata: MetadataConfig,

    #[serde(default)]
    pub prevent_suspend: bool,
    #[serde(default = "default_history_retention")]
    pub history_retention: HistoryRetention,
    #[serde(default)]
    pub receive_preview_updates: bool,

    #[serde(default = "default_true")]
    pub overwrite_existing: bool,
    #[serde(default)]
    pub limit_filename_characters: bool,
    #[serde(default = "default_true")]
    pub include_media_id: bool,
    #[serde(default = "default_true")]
    pub use_part_files: bool,

    #[serde(default)]
    pub include_auto_generated_subs: bool,
    #[serde(default)]
    pub include_super_resolution: bool,
    #[serde(default)]
    pub preferred_video_codec: Option<String>,
    #[serde(default)]
    pub preferred_audio_codec: Option<String>,
    #[serde(default)]
    pub preferred_subtitle_format: Option<String>,
    #[serde(default)]
    pub preferred_frame_rate: Option<String>,

    #[serde(default)]
    pub use_aria2c: bool,
    #[serde(default = "default_aria2c_connections")]
    pub aria2c_max_connections: u32,
    #[serde(default = "default_aria2c_split_size")]
    pub aria2c_min_split_size: u32,

    #[serde(default)]
    pub crop_audio_thumbnails: bool,
    #[serde(default)]
    pub remove_source_data: bool,
    #[serde(default = "default_true")]
    pub embed_subtitles_default: bool,
    #[serde(default)]
    pub ffmpeg_threads: u32,

    #[serde(default)]
    pub ytdlp_discovery_args: Option<String>,
    #[serde(default)]
    pub ytdlp_download_args: Option<String>,
}

fn default_accent_color() -> String {
    "blue".into()
}
fn default_nav_layout() -> String {
    "horizontal".into()
}
fn default_metadata_config() -> MetadataConfig {
    MetadataConfig {
        embed_metadata: true,
        embed_chapters: true,
        embed_thumbnail: true,
        export_thumbnail: false,
        export_description: false,
        export_info_json: false,
        split_chapters: false,
    }
}
fn default_true() -> bool {
    true
}
fn default_history_retention() -> HistoryRetention {
    HistoryRetention::OneWeek
}
fn default_aria2c_connections() -> u32 {
    16
}
fn default_aria2c_split_size() -> u32 {
    20
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum HistoryRetention {
    OneDay,
    OneWeek,
    OneMonth,
    ThreeMonths,
    SixMonths,
    OneYear,
    Forever,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    Dark,
    Light,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryItem {
    pub id: String,
    pub url: String,
    pub title: String,
    pub thumbnail: Option<String>,
    pub platform: String,
    pub output_path: String,
    pub file_size: Option<i64>,
    pub duration: Option<f64>,
    pub completed_at: i64,
    pub config_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BinaryVersions {
    pub ytdlp: Option<String>,
    pub ffmpeg: Option<String>,
    pub ffprobe: Option<String>,
    pub whisper: Option<String>,
    pub aria2c: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BinaryUpdateInfo {
    pub id: String,
    pub name: String,
    pub current_version: Option<String>,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub is_missing: bool,
    pub is_required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgressEvent {
    pub id: String,
    pub percent: f64,
    pub speed: Option<String>,
    pub eta: Option<String>,
    pub file_size: Option<String>,
    pub fragment_index: Option<u32>,
    pub fragment_count: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadCompleteEvent {
    pub id: String,
    pub output_path: String,
    pub file_size: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadErrorEvent {
    pub id: String,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct BinaryDownloadProgress {
    pub id: String,
    pub percent: f64,
    pub status: String,
}

#[derive(Debug, Clone)]
pub struct SubtitleProgressEvent {
    pub stage: String,
    pub percent: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct SubtitleCompleteEvent {
    pub srt_path: String,
}

#[derive(Debug, Clone)]
pub struct SubtitleErrorEvent {
    pub error: String,
}
