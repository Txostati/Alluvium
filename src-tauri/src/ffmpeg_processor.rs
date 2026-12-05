// Alluvium — ffmpeg_processor.rs
// Wraps ffmpeg for post-processing: subtitle burn-in, container conversion,
// thumbnail embedding, audio extraction, and video trimming.

#![allow(dead_code)]

use crate::binary_manager::get_ffmpeg_path;
use crate::error::AppError;
use std::path::Path;
use std::process::Command;

fn run_ffmpeg(
    ffmpeg_path: Option<&str>,
    local_dir: Option<&Path>,
    args: &[&str],
) -> Result<(), AppError> {
    let binary = get_ffmpeg_path(ffmpeg_path, local_dir)
        .ok_or_else(|| AppError::BinaryNotFound("ffmpeg".to_string()))?;

    let output = Command::new(&binary).args(args).output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(AppError::Ffmpeg(stderr));
    }
    Ok(())
}

/// Burn subtitles into video (hardcode/hardsub).
/// Produces a new output file with subtitles permanently baked in.
pub fn burn_subtitles(
    ffmpeg_path: Option<&str>,
    local_dir: Option<&Path>,
    input_video: &str,
    srt_path: &str,
    output_path: &str,
) -> Result<(), AppError> {
    // Escape path for ffmpeg subtitle filter
    let escaped = srt_path.replace('\\', "/").replace(':', "\\:");
    let vf = format!("subtitles='{escaped}'");
    run_ffmpeg(
        ffmpeg_path,
        local_dir,
        &[
            "-i",
            input_video,
            "-vf",
            &vf,
            "-c:a",
            "copy",
            "-c:v",
            "libx264",
            "-preset",
            "fast",
            "-crf",
            "18",
            "-y",
            output_path,
        ],
    )
}

/// Re-mux or transcode video to a different container format.
/// Uses stream copy when possible (no re-encoding).
pub fn convert_container(
    ffmpeg_path: Option<&str>,
    local_dir: Option<&Path>,
    input: &str,
    output: &str,
) -> Result<(), AppError> {
    run_ffmpeg(
        ffmpeg_path,
        local_dir,
        &["-i", input, "-c", "copy", "-y", output],
    )
}

/// Trim a video to [start_time, end_time] using stream copy (no re-encode).
/// Times are in HH:MM:SS or seconds format.
pub fn trim_video(
    ffmpeg_path: Option<&str>,
    local_dir: Option<&Path>,
    input: &str,
    start_time: Option<&str>,
    end_time: Option<&str>,
    output: &str,
) -> Result<(), AppError> {
    let mut args = vec!["-i", input];
    if let Some(start) = start_time {
        args.extend_from_slice(&["-ss", start]);
    }
    if let Some(end) = end_time {
        args.extend_from_slice(&["-to", end]);
    }
    args.extend_from_slice(&["-c", "copy", "-y", output]);
    run_ffmpeg(ffmpeg_path, local_dir, &args)
}

/// Extract 16kHz mono WAV audio from a video file for Whisper STT.
pub fn extract_audio_mono(
    ffmpeg_path: Option<&str>,
    local_dir: Option<&Path>,
    input: &str,
    output: &str,
) -> Result<(), AppError> {
    run_ffmpeg(
        ffmpeg_path,
        local_dir,
        &[
            "-i",
            input,
            "-vn",
            "-ar",
            "16000",
            "-ac",
            "1",
            "-c:a",
            "pcm_s16le",
            "-y",
            output,
        ],
    )
}

/// Embed a thumbnail image as cover art into a video/audio file.
pub fn embed_thumbnail(
    ffmpeg_path: Option<&str>,
    local_dir: Option<&Path>,
    input: &str,
    thumbnail: &str,
    output: &str,
) -> Result<(), AppError> {
    run_ffmpeg(
        ffmpeg_path,
        local_dir,
        &[
            "-i",
            input,
            "-i",
            thumbnail,
            "-map",
            "0",
            "-map",
            "1",
            "-c",
            "copy",
            "-disposition:v:1",
            "attached_pic",
            "-y",
            output,
        ],
    )
}

/// Embed a .srt subtitle file as a soft subtitle track into an MP4/MKV.
pub fn embed_subtitle_track(
    ffmpeg_path: Option<&str>,
    local_dir: Option<&Path>,
    input_video: &str,
    srt_path: &str,
    language: Option<&str>,
    output: &str,
) -> Result<(), AppError> {
    let lang = language.unwrap_or("und");
    run_ffmpeg(
        ffmpeg_path,
        local_dir,
        &[
            "-i",
            input_video,
            "-i",
            srt_path,
            "-c",
            "copy",
            "-c:s",
            "mov_text",
            "-metadata:s:s:0",
            &format!("language={lang}"),
            "-disposition:s:0",
            "default",
            "-y",
            output,
        ],
    )
}

/// Convert a thumbnail to JPG format (needed for certain containers).
pub fn convert_thumbnail_to_jpg(
    ffmpeg_path: Option<&str>,
    local_dir: Option<&Path>,
    input: &str,
    output: &str,
) -> Result<(), AppError> {
    run_ffmpeg(
        ffmpeg_path,
        local_dir,
        &["-i", input, "-vf", "scale=640:-1", "-q:v", "2", "-y", output],
    )
}

/// Generate a temp output path by appending a suffix before the extension.
pub fn with_suffix(path: &str, suffix: &str) -> String {
    let p = Path::new(path);
    let stem = p.file_stem().unwrap_or_default().to_string_lossy();
    let ext = p.extension().unwrap_or_default().to_string_lossy();
    let parent = p.parent().unwrap_or(Path::new(".")).to_string_lossy();
    format!("{parent}/{stem}{suffix}.{ext}")
}
