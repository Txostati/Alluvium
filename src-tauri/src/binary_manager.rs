// Alluvium — binary_manager.rs
// Discovers and version-checks yt-dlp, ffmpeg, ffprobe on the system PATH 
// or user-specified custom paths from settings.

use crate::error::AppError;
use crate::types::BinaryVersions;
use std::process::Command;

/// Resolve an executable: prefer user-provided path, fall back to PATH lookup.
pub fn resolve_binary(name: &str, user_path: Option<&str>) -> Option<String> {
    if let Some(path) = user_path {
        if !path.is_empty() && std::path::Path::new(path).exists() {
            return Some(path.to_string());
        }
    }
    which::which(name).ok().map(|p| p.to_string_lossy().to_string())
}

pub fn get_ytdlp_path(user_path: Option<&str>) -> Option<String> {
    resolve_binary("yt-dlp", user_path)
}

pub fn get_ffmpeg_path(user_path: Option<&str>) -> Option<String> {
    resolve_binary("ffmpeg", user_path)
        .or_else(|| resolve_binary("ffmpeg.exe", None))
}

pub fn get_ffprobe_path(user_path: Option<&str>) -> Option<String> {
    resolve_binary("ffprobe", user_path)
        .or_else(|| resolve_binary("ffprobe.exe", None))
}

pub fn get_whisper_path(user_path: Option<&str>) -> Option<String> {
    resolve_binary("whisper", user_path)
        .or_else(|| resolve_binary("whisper.cpp", None))
        .or_else(|| resolve_binary("faster-whisper", None))
}

fn run_version_cmd(binary: &str, args: &[&str]) -> Option<String> {
    Command::new(binary)
        .args(args)
        .output()
        .ok()
        .and_then(|o| {
            let stdout = String::from_utf8_lossy(&o.stdout).to_string();
            let stderr = String::from_utf8_lossy(&o.stderr).to_string();
            let combined = if stdout.is_empty() { stderr } else { stdout };
            combined.lines().next().map(|l| l.trim().to_string())
        })
}

pub fn check_binary_versions(
    ytdlp_path: Option<&str>,
    ffmpeg_path: Option<&str>,
    ffprobe_path: Option<&str>,
    whisper_path: Option<&str>,
) -> BinaryVersions {
    let ytdlp = get_ytdlp_path(ytdlp_path)
        .and_then(|p| run_version_cmd(&p, &["--version"]));

    let ffmpeg = get_ffmpeg_path(ffmpeg_path)
        .and_then(|p| run_version_cmd(&p, &["-version"]));

    let ffprobe = get_ffprobe_path(ffprobe_path)
        .and_then(|p| run_version_cmd(&p, &["-version"]));

    let whisper = get_whisper_path(whisper_path)
        .and_then(|p| run_version_cmd(&p, &["--version"]));

    BinaryVersions { ytdlp, ffmpeg, ffprobe, whisper }
}
