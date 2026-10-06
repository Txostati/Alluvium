// Alluvium — ytdlp_manager.rs
// Spawns yt-dlp for metadata fetching and media downloading.
// Streams stdout line-by-line, parses progress, and emits Tauri events.

use crate::binary_manager::get_ytdlp_path;
use crate::error::AppError;
use crate::types::{
    AudioBitrate, AudioFormat, Container, CookieSource, DownloadConfig, DownloadProgressEvent,
    DownloadType, Fps, MediaFormat, MediaInfo, PlaylistEntry, Resolution, SubtitleFormat,
    SubtitleMode, VideoCodec,
};
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter};
use tokio::sync::oneshot;

// ─── Progress Regex ────────────────────────────────────────────────────────────
// Matches: [download]  45.3% of ~  123.45MiB at  3.50MiB/s ETA 00:32
static PROGRESS_RE: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
    Regex::new(
        r"\[download\]\s+(\d+\.?\d*)%\s+of\s+~?\s*([\d.]+\w+)\s+at\s+([\d.]+\w+/s)\s+ETA\s+(\S+)",
    )
    .unwrap()
});

// Fragment progress: [download] Destination: frag 12/48
static FRAG_RE: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| {
    Regex::new(r"frag\s+(\d+)/(\d+)").unwrap()
});

// ─── Metadata Fetching ─────────────────────────────────────────────────────────

pub fn fetch_media_info(url: &str, ytdlp_path: Option<&str>, local_dir: Option<&std::path::Path>) -> Result<MediaInfo, AppError> {
    let binary = get_ytdlp_path(ytdlp_path, local_dir)
        .ok_or_else(|| AppError::BinaryNotFound("yt-dlp".to_string()))?;

    let output = Command::new(&binary)
        .args([
            "--dump-single-json",
            "--no-playlist",
            "--no-warnings",
            "--quiet",
            url,
        ])
        .output()?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(AppError::YtDlp(err));
    }

    let json: Value = serde_json::from_slice(&output.stdout)?;
    parse_media_info(&json, url)
}

pub fn fetch_playlist_info(
    url: &str,
    ytdlp_path: Option<&str>,
    local_dir: Option<&std::path::Path>,
) -> Result<Vec<PlaylistEntry>, AppError> {
    let binary = get_ytdlp_path(ytdlp_path, local_dir)
        .ok_or_else(|| AppError::BinaryNotFound("yt-dlp".to_string()))?;

    let output = Command::new(&binary)
        .args([
            "--flat-playlist",
            "--dump-json",
            "--no-warnings",
            "--quiet",
            url,
        ])
        .output()?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(AppError::YtDlp(err));
    }

    let entries = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let v: Value = serde_json::from_str(line).ok()?;
            Some(PlaylistEntry {
                id: v["id"].as_str().unwrap_or("").to_string(),
                title: v["title"].as_str().unwrap_or("Untitled").to_string(),
                url: v["url"].as_str()
                    .or_else(|| v["webpage_url"].as_str())
                    .unwrap_or("")
                    .to_string(),
                thumbnail: v["thumbnail"].as_str().map(|s| s.to_string()).or_else(|| {
                    v["thumbnails"].as_array().and_then(|t| {
                        t.last().and_then(|x| x["url"].as_str()).map(|s| s.to_string())
                    })
                }),
                duration: v["duration"].as_f64(),
                uploader: v["uploader"].as_str().map(|s| s.to_string()),
                index: v["playlist_index"].as_u64().unwrap_or(0) as u32,
            })
        })
        .collect();
    Ok(entries)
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
                    vcodec: f["vcodec"].as_str().filter(|&s| s != "none").map(|s| s.to_string()),
                    acodec: f["acodec"].as_str().filter(|&s| s != "none").map(|s| s.to_string()),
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
        entries: None, // populated separately for playlists
    })
}

fn parse_subtitle_map(
    json: &Value,
) -> HashMap<String, Vec<crate::types::SubtitleTrack>> {
    let mut map = HashMap::new();
    if let Some(obj) = json.as_object() {
        for (lang, tracks) in obj {
            if let Some(arr) = tracks.as_array() {
                let parsed = arr
                    .iter()
                    .map(|t| crate::types::SubtitleTrack {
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

fn parse_chapters(json: &Value) -> Option<Vec<crate::types::Chapter>> {
    let arr = json.as_array()?;
    Some(
        arr.iter()
            .filter_map(|c| {
                Some(crate::types::Chapter {
                    title: c["title"].as_str()?.to_string(),
                    start_time: c["start_time"].as_f64()?,
                    end_time: c["end_time"].as_f64()?,
                })
            })
            .collect(),
    )
}

// ─── Download Argument Builder ─────────────────────────────────────────────────

pub fn build_download_args(
    url: &str,
    config: &DownloadConfig,
    _job_id: &str,
) -> Vec<String> {
    let mut args: Vec<String> = Vec::new();

    // Output template
    args.push("-o".to_string());
    args.push(format!(
        "{}/%(title).100s [%(id)s].%(ext)s",
        config.output_dir
    ));

    // Format selection
    match &config.download_type {
        DownloadType::Audio => {
            args.push("-f".to_string());
            args.push("bestaudio/best".to_string());
            // Audio post-processing
            args.push("-x".to_string());
            let fmt = match &config.audio_format {
                Some(AudioFormat::Mp3)  => "mp3",
                Some(AudioFormat::M4a)  => "m4a",
                Some(AudioFormat::Opus) => "opus",
                Some(AudioFormat::Flac) => "flac",
                Some(AudioFormat::Wav)  => "wav",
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
            // Build video format selector
            let height_filter = match &config.resolution {
                Some(Resolution::P4320) => "[height<=4320]",
                Some(Resolution::P2160) => "[height<=2160]",
                Some(Resolution::P1440) => "[height<=1440]",
                Some(Resolution::P1080) => "[height<=1080]",
                Some(Resolution::P720)  => "[height<=720]",
                Some(Resolution::P480)  => "[height<=480]",
                Some(Resolution::P360)  => "[height<=360]",
                _ => "",
            };
            let vcodec_filter = match &config.video_codec {
                Some(VideoCodec::H264) => "[vcodec^=avc1]",
                Some(VideoCodec::Vp9)  => "[vcodec^=vp9]",
                Some(VideoCodec::Av1)  => "[vcodec^=av01]",
                Some(VideoCodec::Hevc) => "[vcodec^=hev1]",
                _ => "",
            };
            let fps_filter = match &config.fps {
                Some(Fps::F60) => "[fps<=60]",
                Some(Fps::F30) => "[fps<=30]",
                _ => "",
            };
            let video_filter = format!(
                "bestvideo{height_filter}{vcodec_filter}{fps_filter}+bestaudio/bestvideo{height_filter}+bestaudio/best"
            );
            args.push("-f".to_string());
            args.push(video_filter);

            // Container merge
            let container = match &config.container {
                Container::Mkv  => "mkv",
                Container::Webm => "webm",
                Container::Mov  => "mov",
                _               => "mp4",
            };
            args.push("--merge-output-format".to_string());
            args.push(container.to_string());
        }
    }

    // Subtitles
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
            SubtitleMode::Embed   => { args.push("--embed-subs".to_string()); }
            SubtitleMode::Sidecar => { args.push("--write-subs".to_string()); }
            SubtitleMode::BurnIn  => { args.push("--write-subs".to_string()); } // burn-in done via ffmpeg post-process
        }
    }

    // Metadata & thumbnails
    let m = &config.metadata;
    if m.embed_metadata  { args.push("--embed-metadata".to_string()); }
    if m.embed_chapters  { args.push("--embed-chapters".to_string()); }
    if m.embed_thumbnail { args.push("--embed-thumbnail".to_string()); args.push("--convert-thumbnails".to_string()); args.push("jpg".to_string()); }
    if m.export_thumbnail    { args.push("--write-thumbnail".to_string()); }
    if m.export_description  { args.push("--write-description".to_string()); }
    if m.export_info_json    { args.push("--write-info-json".to_string()); }
    if m.split_chapters      { args.push("--split-chapters".to_string()); }

    // Trim
    if let Some(trim) = &config.trim {
        if trim.start_time.is_some() || trim.end_time.is_some() {
            let start = trim.start_time.as_deref().unwrap_or("0");
            let end = trim.end_time.as_deref().unwrap_or("inf");
            args.push("--download-sections".to_string());
            args.push(format!("*{start}-{end}"));
            args.push("--force-keyframes-at-cuts".to_string());
        }
    }

    // SponsorBlock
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

    // Cookies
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

    // Network options
    if let Some(proxy) = &config.proxy {
        args.push("--proxy".to_string());
        args.push(proxy.clone());
    }
    if let Some(limit) = &config.speed_limit {
        args.push("--limit-rate".to_string());
        args.push(limit.clone());
    }

    // aria2c
    if config.aria2c {
        args.push("--downloader".to_string());
        args.push("aria2c".to_string());
        args.push("--downloader-args".to_string());
        args.push("aria2c:-x16 -s16 -k1M".to_string());
    } else if let Some(n) = config.fragment_concurrency {
        args.push("-N".to_string());
        args.push(n.to_string());
    }

    // Playlist items
    if let Some(items) = &config.playlist_items {
        if !items.is_empty() {
            let item_str: Vec<String> = items.iter().map(|i| i.to_string()).collect();
            args.push("--playlist-items".to_string());
            args.push(item_str.join(","));
        }
    }

    // Progress output
    args.push("--newline".to_string());
    args.push("--progress".to_string());
    args.push("--no-warnings".to_string());

    args.push(url.to_string());
    args
}

// ─── Async Download Execution ──────────────────────────────────────────────────

pub struct SpawnedDownload {
    pub child: Arc<Mutex<Child>>,
}

pub fn spawn_download(
    url: &str,
    config: &DownloadConfig,
    job_id: String,
    ytdlp_path: Option<&str>,
    app_handle: AppHandle,
    cancel_rx: oneshot::Receiver<()>,
) -> Result<SpawnedDownload, AppError> {
    let local_dir = crate::downloader::get_binaries_dir(&app_handle);
    let binary = get_ytdlp_path(ytdlp_path, Some(&local_dir))
        .ok_or_else(|| AppError::BinaryNotFound("yt-dlp".to_string()))?;

    let args = build_download_args(url, config, &job_id);

    let mut child = Command::new(&binary)
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let stdout = child.stdout.take().expect("Failed to capture stdout");
    let child_arc = Arc::new(Mutex::new(child));
    let _child_clone = child_arc.clone();
    let job_id_clone = job_id.clone();

    // Spawn reader thread
    std::thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            // Parse progress
            if let Some(caps) = PROGRESS_RE.captures(&line) {
                let percent: f64 = caps[1].parse().unwrap_or(0.0);
                let file_size = caps[2].to_string();
                let speed = caps[3].to_string();
                let eta = caps[4].to_string();

                let event = DownloadProgressEvent {
                    id: job_id_clone.clone(),
                    percent,
                    speed: Some(speed),
                    eta: Some(eta),
                    file_size: Some(file_size),
                    fragment_index: None,
                    fragment_count: None,
                };
                let _ = app_handle.emit("download:progress", event);
            }

            // Fragment progress
            if let Some(caps) = FRAG_RE.captures(&line) {
                let frag_idx: u32 = caps[1].parse().unwrap_or(0);
                let frag_total: u32 = caps[2].parse().unwrap_or(0);
                let event = DownloadProgressEvent {
                    id: job_id_clone.clone(),
                    percent: if frag_total > 0 {
                        (frag_idx as f64 / frag_total as f64) * 100.0
                    } else { 0.0 },
                    speed: None,
                    eta: None,
                    file_size: None,
                    fragment_index: Some(frag_idx),
                    fragment_count: Some(frag_total),
                };
                let _ = app_handle.emit("download:progress", event);
            }
        }
    });

    // Cancel handler
    let cancel_child = child_arc.clone();
    tokio::spawn(async move {
        if cancel_rx.await.is_ok() {
            if let Ok(mut c) = cancel_child.lock() {
                let _ = c.kill();
            }
        }
    });

    Ok(SpawnedDownload { child: child_arc })
}
