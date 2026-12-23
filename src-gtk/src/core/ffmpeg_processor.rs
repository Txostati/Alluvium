#![allow(dead_code)]

use crate::core::binary_manager::get_ffmpeg_path;
use crate::core::error::AppError;
use std::path::Path;
use std::process::Command;

fn run_ffmpeg(
    ffmpeg_path: Option<&str>,
    local_dir: Option<&Path>,
    args: &[&str],
) -> Result<(), AppError> {
    let binary = get_ffmpeg_path(ffmpeg_path, local_dir)
        .ok_or_else(|| AppError::BinaryNotFound("ffmpeg".to_string()))?;

    let output = Command::new(&binary)
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(AppError::Ffmpeg(stderr));
    }
    Ok(())
}

pub fn burn_subtitles(
    ffmpeg_path: Option<&str>,
    local_dir: Option<&Path>,
    input_video: &str,
    srt_path: &str,
    output_path: &str,
) -> Result<(), AppError> {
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

pub fn with_suffix(path: &str, suffix: &str) -> String {
    let p = Path::new(path);
    let stem = p.file_stem().unwrap_or_default().to_string_lossy();
    let ext = p.extension().unwrap_or_default().to_string_lossy();
    let parent = p.parent().unwrap_or(Path::new(".")).to_string_lossy();
    format!("{parent}/{stem}{suffix}.{ext}")
}
