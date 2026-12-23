use crate::core::binary_manager::{get_ffmpeg_path, get_ytdlp_path};
use crate::core::error::AppError;
use crate::core::types::{
    AudioBitrate, AudioFormat, Chapter, Container, CookieSource, DownloadConfig,
    DownloadProgressEvent, DownloadType, Fps, MediaFormat, MediaInfo, Resolution, SubtitleFormat,
    SubtitleMode, SubtitleTrack, VideoCodec,
};
use crate::core::{emit, get_binaries_dir, AppEvent, EventSender};
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::oneshot;

const PROGRESS_EMIT_INTERVAL: Duration = Duration::from_millis(150);

static PROGRESS_RE: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
    Regex::new(
        r"\[download\]\s+(\d+\.?\d*)%(?:\s+of\s+~?\s*([\d.]+\w+))?(?:\s+at\s+([\d.]+\w+/s))?(?:.*?(?:ETA\s+(\S+)|in\s+(\S+)))?",
    )
    .unwrap()
});

static DEST_RE: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
    Regex::new(r#"\[(?:download|Merger|ExtractAudio)\]\s+(?:Destination:\s+|Merging formats into\s+"?)([^"\r\n]+)"?"#).unwrap()
});

static FFMPEG_TIME_RE: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
    Regex::new(r"time=(\d+:\d+:\d+\.?\d*|\d+\.?\d*)").unwrap()
});

static FFMPEG_SPEED_RE: once_cell::sync::Lazy<Regex> =
    once_cell::sync::Lazy::new(|| Regex::new(r"speed=\s*([\d.]+x)").unwrap());

static FFMPEG_SIZE_RE: once_cell::sync::Lazy<Regex> =
    once_cell::sync::Lazy::new(|| Regex::new(r"L?size=\s*([\d.]+\w+)").unwrap());

static FRAG_RE: once_cell::sync::Lazy<Regex> =
    once_cell::sync::Lazy::new(|| Regex::new(r"frag\s+(\d+)/(\d+)").unwrap());

pub fn parse_time_to_seconds(s: &str) -> Option<f64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    if let Ok(sec) = s.parse::<f64>() {
        return Some(sec);
    }
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() == 3 {
        let h: f64 = parts[0].parse().ok()?;
        let m: f64 = parts[1].parse().ok()?;
        let sec: f64 = parts[2].parse().ok()?;
        return Some(h * 3600.0 + m * 60.0 + sec);
    } else if parts.len() == 2 {
        let m: f64 = parts[0].parse().ok()?;
        let sec: f64 = parts[1].parse().ok()?;
        return Some(m * 60.0 + sec);
    }
    None
}

pub fn format_seconds_to_timestamp(sec: f64) -> String {
    let total = sec.max(0.0).floor() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{:02}:{:02}:{:02}", h, m, s)
    } else {
        format!("{:02}:{:02}", m, s)
    }
}

fn read_lines_cr_lf<R: Read, F: FnMut(&str)>(mut reader: R, mut on_line: F) {
    let mut buf = [0u8; 512];
    let mut line_bytes = Vec::with_capacity(256);

    while let Ok(n) = reader.read(&mut buf) {
        if n == 0 {
            break;
        }
        for &b in &buf[..n] {
            if b == b'\r' || b == b'\n' {
                if !line_bytes.is_empty() {
                    let line = String::from_utf8_lossy(&line_bytes);
                    on_line(line.trim());
                    line_bytes.clear();
                }
            } else {
                line_bytes.push(b);
            }
        }
    }

    if !line_bytes.is_empty() {
        let line = String::from_utf8_lossy(&line_bytes);
        on_line(line.trim());
    }
}

pub fn fetch_media_info(
    url: &str,
    ytdlp_path: Option<&str>,
    extra_discovery_args: Option<&str>,
    local_dir: Option<&std::path::Path>,
) -> Result<MediaInfo, AppError> {
    let binary = get_ytdlp_path(ytdlp_path, local_dir)
        .ok_or_else(|| AppError::BinaryNotFound("yt-dlp".to_string()))?;

    let mut args = vec![
        "--dump-single-json".to_string(),
        "--no-playlist".to_string(),
        "--no-warnings".to_string(),
        "--quiet".to_string(),
    ];
    if let Some(extra) = extra_discovery_args {
        for a in extra.split_whitespace() {
            args.push(a.to_string());
        }
    }
    args.push(url.to_string());

    let output = Command::new(&binary)
        .args(&args)
        .stdin(Stdio::null())
        .output()?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(AppError::YtDlp(err));
    }

    let json: Value = serde_json::from_slice(&output.stdout)?;
    parse_media_info(&json, url)
}

fn parse_media_info(json: &Value, original_url: &str) -> Result<MediaInfo, AppError> {
    let is_playlist = json["_type"].as_str() == Some("playlist");

    let formats = json["formats"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .map(|f| MediaFormat {
                    format_id: f["format_id"].as_str().unwrap_or("").to_string(),
                    ext: f["ext"].as_str().unwrap_or("").to_string(),
                    resolution: f["resolution"].as_str().map(|s| s.to_string()),
                    width: f["width"].as_u64().map(|v| v as u32),
                    height: f["height"].as_u64().map(|v| v as u32),
                    fps: f["fps"].as_f64(),
                    vcodec: f["vcodec"]
                        .as_str()
                        .filter(|&s| s != "none")
                        .map(|s| s.to_string()),
                    acodec: f["acodec"]
                        .as_str()
                        .filter(|&s| s != "none")
                        .map(|s| s.to_string()),
                    filesize: f["filesize"].as_i64(),
                    tbr: f["tbr"].as_f64(),
                    abr: f["abr"].as_f64(),
                    vbr: f["vbr"].as_f64(),
                    format_note: f["format_note"].as_str().map(|s| s.to_string()),
                })
                .collect()
        })
        .unwrap_or_default();

    let subtitles = parse_subtitle_map(&json["subtitles"]);
    let auto_subtitles = parse_subtitle_map(&json["automatic_captions"]);

    let platform = json["extractor_key"]
        .as_str()
        .or_else(|| json["ie_key"].as_str())
        .unwrap_or("Unknown")
        .to_string();

    Ok(MediaInfo {
        id: json["id"].as_str().unwrap_or("").to_string(),
        url: json["webpage_url"]
            .as_str()
            .unwrap_or(original_url)
            .to_string(),
        title: json["title"].as_str().unwrap_or("Untitled").to_string(),
        description: json["description"].as_str().map(|s| s.to_string()),
        thumbnail: json["thumbnail"].as_str().unwrap_or("").to_string(),
        duration: json["duration"].as_f64(),
        uploader: json["uploader"].as_str().map(|s| s.to_string()),
        platform,
        formats,
        subtitles,
        auto_subtitles,
        chapters: parse_chapters(&json["chapters"]),
        is_playlist,
        entries: None,
    })
}

fn parse_subtitle_map(json: &Value) -> HashMap<String, Vec<SubtitleTrack>> {
    let mut map = HashMap::new();
    if let Some(obj) = json.as_object() {
        for (lang, tracks) in obj {
            if let Some(arr) = tracks.as_array() {
                let parsed = arr
                    .iter()
                    .map(|t| SubtitleTrack {
                        ext: t["ext"].as_str().unwrap_or("vtt").to_string(),
                        url: t["url"].as_str().map(|s| s.to_string()),
                        name: t["name"].as_str().map(|s| s.to_string()),
                    })
                    .collect();
                map.insert(lang.clone(), parsed);
            }
        }
    }
    map
}

fn parse_chapters(json: &Value) -> Option<Vec<Chapter>> {
    let arr = json.as_array()?;
    Some(
        arr.iter()
            .filter_map(|c| {
                Some(Chapter {
                    title: c["title"].as_str()?.to_string(),
                    start_time: c["start_time"].as_f64()?,
                    end_time: c["end_time"].as_f64()?,
                })
            })
            .collect(),
    )
}

pub fn build_download_args(url: &str, config: &DownloadConfig) -> Vec<String> {
    let mut args: Vec<String> = Vec::new();

    args.push("-o".to_string());
    if let Some(ref tmpl) = config.filename_template {
        let trimmed = tmpl.trim();
        let is_default_tmpl = trimmed == "%(title)s.%(ext)s";
        if is_default_tmpl && config.include_media_id {
            args.push(format!(
                "{}/%(title).100s [%(id)s].%(ext)s",
                config.output_dir
            ));
        } else if !trimmed.is_empty() {
            args.push(format!("{}/{}", config.output_dir, trimmed));
        } else if config.include_media_id {
            args.push(format!(
                "{}/%(title).100s [%(id)s].%(ext)s",
                config.output_dir
            ));
        } else {
            args.push(format!("{}/%(title).100s.%(ext)s", config.output_dir));
        }
    } else if config.include_media_id {
        args.push(format!(
            "{}/%(title).100s [%(id)s].%(ext)s",
            config.output_dir
        ));
    } else {
        args.push(format!("{}/%(title).100s.%(ext)s", config.output_dir));
    }

    match &config.download_type {
        DownloadType::Audio => {
            args.push("-f".to_string());
            args.push("bestaudio/best".to_string());
            args.push("-x".to_string());
            let fmt = match &config.audio_format {
                Some(AudioFormat::Mp3) => "mp3",
                Some(AudioFormat::M4a) => "m4a",
                Some(AudioFormat::Opus) => "opus",
                Some(AudioFormat::Flac) => "flac",
                Some(AudioFormat::Wav) => "wav",
                _ => "best",
            };
            if fmt != "best" {
                args.push("--audio-format".to_string());
                args.push(fmt.to_string());
            }
            if let Some(bitrate) = &config.audio_bitrate {
                let kbps = match bitrate {
                    AudioBitrate::K320 => "320",
                    AudioBitrate::K256 => "256",
                    AudioBitrate::K192 => "192",
                    AudioBitrate::K128 => "128",
                    AudioBitrate::Best => "0",
                };
                args.push("--audio-quality".to_string());
                args.push(kbps.to_string());
            }
        }
        _ => {
            let height_filter = match &config.resolution {
                Some(Resolution::P4320) => "[height<=4320]",
                Some(Resolution::P2160) => "[height<=2160]",
                Some(Resolution::P1440) => "[height<=1440]",
                Some(Resolution::P1080) => "[height<=1080]",
                Some(Resolution::P720) => "[height<=720]",
                Some(Resolution::P480) => "[height<=480]",
                Some(Resolution::P360) => "[height<=360]",
                _ => "",
            };
            let vcodec_filter = match &config.video_codec {
                Some(VideoCodec::H264) => "[vcodec^=avc1]",
                Some(VideoCodec::Vp9) => "[vcodec^=vp9]",
                Some(VideoCodec::Av1) => "[vcodec^=av01]",
                Some(VideoCodec::Hevc) => "[vcodec^=hev1]",
                _ => "",
            };
            let fps_filter = match &config.fps {
                Some(Fps::F60) => "[fps<=60]",
                Some(Fps::F30) => "[fps<=30]",
                _ => "",
            };

            let container = match &config.container {
                Container::Mkv => "mkv",
                Container::Webm => "webm",
                Container::Mov => "mov",
                _ => "mp4",
            };

            // Prefer native MP4+AAC (m4a) streams for MP4/MOV so players don't lose audio on Opus-in-MP4
            let video_filter = match &config.container {
                Container::Mp4 | Container::Mov => {
                    if vcodec_filter.is_empty() {
                        format!(
                            "bestvideo{height_filter}{fps_filter}[ext=mp4]+bestaudio[ext=m4a]/bestvideo{height_filter}{fps_filter}+bestaudio[ext=m4a]/bestvideo{height_filter}{fps_filter}+bestaudio/bestvideo{height_filter}+bestaudio/best"
                        )
                    } else {
                        format!(
                            "bestvideo{height_filter}{vcodec_filter}{fps_filter}+bestaudio[ext=m4a]/bestvideo{height_filter}{vcodec_filter}{fps_filter}+bestaudio/bestvideo{height_filter}+bestaudio/best"
                        )
                    }
                }
                Container::Webm => {
                    if vcodec_filter.is_empty() {
                        format!(
                            "bestvideo{height_filter}{fps_filter}[ext=webm]+bestaudio[ext=webm]/bestvideo{height_filter}{fps_filter}+bestaudio/bestvideo{height_filter}+bestaudio/best"
                        )
                    } else {
                        format!(
                            "bestvideo{height_filter}{vcodec_filter}{fps_filter}+bestaudio[ext=webm]/bestvideo{height_filter}{vcodec_filter}{fps_filter}+bestaudio/bestvideo{height_filter}+bestaudio/best"
                        )
                    }
                }
                _ => format!(
                    "bestvideo{height_filter}{vcodec_filter}{fps_filter}+bestaudio/bestvideo{height_filter}+bestaudio/best"
                ),
            };
            args.push("-f".to_string());
            args.push(video_filter);

            args.push("--merge-output-format".to_string());
            args.push(container.to_string());
        }
    }

    if config.subtitles.enabled && !config.subtitles.languages.is_empty() {
        let langs = config.subtitles.languages.join(",");
        args.push("--sub-langs".to_string());
        args.push(langs);
        if config.subtitles.include_auto {
            args.push("--write-auto-subs".to_string());
        }
        let sub_fmt = match &config.subtitles.format {
            SubtitleFormat::Srt => "srt",
            SubtitleFormat::Vtt => "vtt",
            SubtitleFormat::Ass => "ass",
        };
        args.push("--sub-format".to_string());
        args.push(sub_fmt.to_string());

        match &config.subtitles.mode {
            SubtitleMode::Embed => args.push("--embed-subs".to_string()),
            SubtitleMode::Sidecar | SubtitleMode::BurnIn => args.push("--write-subs".to_string()),
        }
    }

    let m = &config.metadata;
    if m.embed_metadata {
        args.push("--embed-metadata".to_string());
    }
    if m.embed_chapters {
        args.push("--embed-chapters".to_string());
    }
    if m.embed_thumbnail {
        args.push("--embed-thumbnail".to_string());
        args.push("--convert-thumbnails".to_string());
        args.push("jpg".to_string());
    }
    if m.export_thumbnail {
        args.push("--write-thumbnail".to_string());
    }
    if m.export_description {
        args.push("--write-description".to_string());
    }
    if m.export_info_json {
        args.push("--write-info-json".to_string());
    }
    if m.split_chapters {
        args.push("--split-chapters".to_string());
    }

    if let Some(trim) = &config.trim {
        let start = trim
            .start_time
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("0");
        let end = trim
            .end_time
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("inf");
        let is_full = (start == "0" || start == "00:00" || start == "00:00:00")
            && (end == "inf" || end.is_empty());
        if !is_full {
            args.push("--download-sections".to_string());
            args.push(format!("*{start}-{end}"));
        }
    }

    if let Some(sb) = &config.sponsor_block {
        if !sb.remove_categories.is_empty() {
            args.push("--sponsorblock-remove".to_string());
            args.push(sb.remove_categories.join(","));
        }
        if !sb.mark_categories.is_empty() {
            args.push("--sponsorblock-mark".to_string());
            args.push(sb.mark_categories.join(","));
        }
    }

    if let Some(cookie) = &config.cookies {
        match &cookie.source {
            CookieSource::Browser(browser) => {
                args.push("--cookies-from-browser".to_string());
                args.push(browser.clone());
            }
            CookieSource::File(path) => {
                args.push("--cookies".to_string());
                args.push(path.clone());
            }
        }
    }

    if let Some(proxy) = &config.proxy {
        if !proxy.trim().is_empty() {
            args.push("--proxy".to_string());
            args.push(proxy.trim().to_string());
        }
    }
    if let Some(limit) = &config.speed_limit {
        if !limit.trim().is_empty() {
            args.push("--limit-rate".to_string());
            args.push(limit.trim().to_string());
        }
    }

    if config.aria2c {
        args.push("--downloader".to_string());
        args.push("aria2c".to_string());
        let x = config.aria2c_max_connections.unwrap_or(16);
        let k = config.aria2c_min_split_size.unwrap_or(20);
        args.push("--downloader-args".to_string());
        args.push(format!("aria2c:-x{} -s{} -k{}M", x, x, k));
    } else if let Some(n) = config.fragment_concurrency {
        args.push("-N".to_string());
        args.push(n.to_string());
    }

    if let Some(items) = &config.playlist_items {
        if !items.is_empty() {
            let item_str: Vec<String> = items.iter().map(|i| i.to_string()).collect();
            args.push("--playlist-items".to_string());
            args.push(item_str.join(","));
        }
    }

    if config.overwrite_existing {
        args.push("--force-overwrites".to_string());
    } else {
        args.push("--no-force-overwrites".to_string());
    }
    if config.limit_filename_characters {
        args.push("--windows-filenames".to_string());
    }
    if config.use_part_files {
        args.push("--part".to_string());
    } else {
        args.push("--no-part".to_string());
    }

    // Only crop square cover art for audio-only downloads, never for 16:9 video thumbnails
    if config.crop_audio_thumbnails
        && config.download_type == DownloadType::Audio
        && config.metadata.embed_thumbnail
    {
        args.push("--ppa".to_string());
        args.push(
            "ThumbnailsConvertor+ffmpeg_o:-vf \"crop=min(iw\\,ih):min(iw\\,ih)\" -q:v 2"
                .to_string(),
        );
    }
    if config.remove_source_data {
        args.push("--parse-metadata".to_string());
        args.push(":%(meta_comment)s".to_string());
        args.push("--parse-metadata".to_string());
        args.push(":%(meta_purl)s".to_string());
    }
    if config.ffmpeg_threads > 0 {
        args.push("--ppa".to_string());
        args.push(format!("FFmpeg:-threads {}", config.ffmpeg_threads));
    }

    if let Some(ref extra) = config.extra_download_args {
        for arg in extra.split_whitespace() {
            args.push(arg.to_string());
        }
    }

    args.push("--newline".to_string());
    args.push("--progress".to_string());
    args.push("--no-warnings".to_string());
    args.push("--no-quiet".to_string());
    args.push("--no-simulate".to_string());
    args.push("--print".to_string());
    args.push("after_move:ALLUVIUM_OUT:%(filepath)s".to_string());
    args.push(url.to_string());
    args
}

pub struct SpawnedDownload {
    pub child: Arc<Mutex<Child>>,
    pub detected_output_path: Arc<Mutex<Option<String>>>,
    pub last_error_line: Arc<Mutex<Option<String>>>,
    pub stdout_handle: Option<std::thread::JoinHandle<()>>,
    pub stderr_handle: Option<std::thread::JoinHandle<()>>,
}

pub fn spawn_download(
    url: &str,
    config: &DownloadConfig,
    job_id: String,
    ytdlp_path: Option<&str>,
    ffmpeg_path: Option<&str>,
    events: EventSender,
    cancel_rx: oneshot::Receiver<()>,
) -> Result<SpawnedDownload, AppError> {
    let local_dir = get_binaries_dir();
    let binary = get_ytdlp_path(ytdlp_path, Some(&local_dir))
        .ok_or_else(|| AppError::BinaryNotFound("yt-dlp".to_string()))?;

    let mut args = build_download_args(url, config);
    if let Some(ff) = get_ffmpeg_path(ffmpeg_path, Some(&local_dir)) {
        let loc = std::path::Path::new(&ff)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or(ff);
        let url_pos = args.len().saturating_sub(1);
        args.insert(url_pos, loc);
        args.insert(url_pos, "--ffmpeg-location".to_string());
    }

    let sep = if cfg!(windows) { ";" } else { ":" };
    let current_path = std::env::var("PATH").unwrap_or_default();
    let enhanced_path = format!("{}{}{}", local_dir.to_string_lossy(), sep, current_path);

    let mut child = Command::new(&binary)
        .args(&args)
        .env("PATH", enhanced_path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let stdout = child.stdout.take().expect("Failed to capture stdout");
    let stderr = child.stderr.take();
    let child_arc = Arc::new(Mutex::new(child));
    let detected_path = Arc::new(Mutex::new(None));
    let detected_path_clone = detected_path.clone();
    let last_err = Arc::new(Mutex::new(None));
    let last_err_clone = last_err.clone();

    let events_stdout = events.clone();
    let job_id_stdout = job_id.clone();
    let stdout_handle = std::thread::spawn(move || {
        let mut last_emit: Option<Instant> = None;
        read_lines_cr_lf(stdout, |line| {
            if line.is_empty() {
                return;
            }

            if let Some(final_path) = line.strip_prefix("ALLUVIUM_OUT:") {
                let trimmed = final_path.trim();
                if !trimmed.is_empty() {
                    *detected_path_clone.lock().unwrap() = Some(trimmed.to_string());
                }
                return;
            }

            if let Some(caps) = DEST_RE.captures(line) {
                if let Some(m) = caps.get(1) {
                    let path = m.as_str().trim().trim_matches('"').to_string();
                    if !path.ends_with(".part") && !path.ends_with(".ytdl") {
                        *detected_path_clone.lock().unwrap() = Some(path);
                    }
                }
            }

            // Detect post-processing phases so the UI switches from "100% Downloading" to "Post-processing"
            if let Some(stage) = detect_postprocess_stage(line) {
                emit(
                    &events_stdout,
                    AppEvent::DownloadStage {
                        id: job_id_stdout.clone(),
                        stage: stage.to_string(),
                    },
                );
                return;
            }

            if let Some(caps) = PROGRESS_RE.captures(line) {
                let percent: f64 = caps[1].parse().unwrap_or(0.0);
                let now = Instant::now();
                let should_emit = percent >= 100.0
                    || last_emit
                        .map(|t| now.duration_since(t) >= PROGRESS_EMIT_INTERVAL)
                        .unwrap_or(true);
                if should_emit {
                    last_emit = Some(now);
                    let file_size = caps.get(2).map(|m| m.as_str().to_string());
                    let speed = caps.get(3).map(|m| m.as_str().to_string());
                    let eta = caps.get(4).map(|m| m.as_str().to_string());

                    emit(
                        &events_stdout,
                        AppEvent::DownloadProgress(DownloadProgressEvent {
                            id: job_id_stdout.clone(),
                            percent,
                            speed,
                            eta,
                            file_size,
                            fragment_index: None,
                            fragment_count: None,
                        }),
                    );
                }
            } else if let Some(caps) = FRAG_RE.captures(line) {
                let frag_idx: u32 = caps[1].parse().unwrap_or(0);
                let frag_total: u32 = caps[2].parse().unwrap_or(0);
                let now = Instant::now();
                let should_emit = frag_idx >= frag_total
                    || last_emit
                        .map(|t| now.duration_since(t) >= PROGRESS_EMIT_INTERVAL)
                        .unwrap_or(true);
                if should_emit {
                    last_emit = Some(now);
                    emit(
                        &events_stdout,
                        AppEvent::DownloadProgress(DownloadProgressEvent {
                            id: job_id_stdout.clone(),
                            percent: if frag_total > 0 {
                                (frag_idx as f64 / frag_total as f64) * 100.0
                            } else {
                                0.0
                            },
                            speed: None,
                            eta: None,
                            file_size: None,
                            fragment_index: Some(frag_idx),
                            fragment_count: Some(frag_total),
                        }),
                    );
                }
            }
        });
    });

    let trim_duration_sec: Option<f64> = if let Some(trim) = &config.trim {
        let start_sec = trim
            .start_time
            .as_deref()
            .and_then(parse_time_to_seconds)
            .unwrap_or(0.0);
        let end_sec = trim.end_time.as_deref().and_then(parse_time_to_seconds);
        end_sec.and_then(|e| if e > start_sec { Some(e - start_sec) } else { None })
    } else {
        None
    };

    let stderr_handle = stderr.map(|err_pipe| {
        let events_stderr = events;
        let job_id_stderr = job_id;
        std::thread::spawn(move || {
            let mut last_emit: Option<Instant> = None;
            read_lines_cr_lf(err_pipe, |line| {
                if line.is_empty() {
                    return;
                }

                if line.starts_with("ERROR:") || line.starts_with("error:") {
                    *last_err_clone.lock().unwrap() = Some(line.to_string());
                    return;
                }

                if let Some(t_cap) = FFMPEG_TIME_RE.captures(line) {
                    let now = Instant::now();
                    if let Some(prev) = last_emit {
                        if now.duration_since(prev) < PROGRESS_EMIT_INTERVAL {
                            return;
                        }
                    }
                    if let Some(time_str) = t_cap.get(1).map(|m| m.as_str()) {
                        if let Some(current_sec) = parse_time_to_seconds(time_str) {
                            last_emit = Some(now);
                            let percent = if let Some(total_dur) = trim_duration_sec {
                                ((current_sec / total_dur) * 100.0).clamp(0.0, 99.5)
                            } else {
                                (current_sec / (current_sec + 20.0) * 100.0).clamp(1.0, 95.0)
                            };

                            let speed = FFMPEG_SPEED_RE
                                .captures(line)
                                .and_then(|c| c.get(1).map(|m| m.as_str().to_string()));

                            let speed_num = speed
                                .as_ref()
                                .and_then(|s| s.trim_end_matches('x').parse::<f64>().ok());

                            let eta = if let (Some(total_dur), Some(spd)) =
                                (trim_duration_sec, speed_num)
                            {
                                if spd > 0.05 {
                                    let remaining_secs = (total_dur - current_sec).max(0.0) / spd;
                                    let mins = (remaining_secs / 60.0).floor() as u64;
                                    let secs = (remaining_secs % 60.0).round() as u64;
                                    if mins > 0 {
                                        Some(format!("{:02}:{:02}", mins, secs))
                                    } else {
                                        Some(format!("00:{:02}", secs))
                                    }
                                } else {
                                    None
                                }
                            } else {
                                None
                            };

                            let file_size = FFMPEG_SIZE_RE
                                .captures(line)
                                .and_then(|c| c.get(1).map(|m| m.as_str().to_string()));

                            emit(
                                &events_stderr,
                                AppEvent::DownloadProgress(DownloadProgressEvent {
                                    id: job_id_stderr.clone(),
                                    percent,
                                    speed,
                                    eta,
                                    file_size,
                                    fragment_index: None,
                                    fragment_count: None,
                                }),
                            );
                        }
                    }
                }
            });
        })
    });

    let cancel_child = child_arc.clone();
    tokio::spawn(async move {
        if cancel_rx.await.is_ok() {
            if let Ok(mut c) = cancel_child.lock() {
                let _ = c.kill();
            }
        }
    });

    Ok(SpawnedDownload {
        child: child_arc,
        detected_output_path: detected_path,
        last_error_line: last_err,
        stdout_handle: Some(stdout_handle),
        stderr_handle,
    })
}

fn detect_postprocess_stage(line: &str) -> Option<&'static str> {
    if line.starts_with("[Merger]") {
        Some("Merging video & audio...")
    } else if line.starts_with("[ExtractAudio]") {
        Some("Extracting audio...")
    } else if line.starts_with("[VideoRemuxer]") || line.starts_with("[VideoConvertor]") {
        Some("Converting container...")
    } else if line.starts_with("[Metadata]") {
        Some("Embedding metadata...")
    } else if line.starts_with("[ThumbnailsConvertor]") || line.starts_with("[EmbedThumbnail]") {
        Some("Embedding thumbnail...")
    } else if line.starts_with("[EmbedSubtitle]") {
        Some("Embedding subtitles...")
    } else if line.starts_with("[ModifyChapters]") || line.starts_with("[SponsorBlock]") {
        Some("Applying SponsorBlock...")
    } else if line.starts_with("[SplitChapters]") {
        Some("Splitting chapters...")
    } else {
        None
    }
}
