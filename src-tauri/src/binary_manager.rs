// Alluvium — binary_manager.rs
// Discovers and version-checks yt-dlp, ffmpeg, ffprobe on the system PATH 
// or user-specified custom paths from settings.

use crate::types::BinaryVersions;
use std::process::Command;

fn expand_tilde(path: &str) -> String {
    if path.starts_with("~/") {
        if let Ok(home) = std::env::var("HOME") {
            return format!("{}{}", home, &path[1..]);
        }
    }
    path.to_string()
}

/// Resolve an executable: prefer user-provided path, fall back to local app dir, then PATH lookup.
pub fn resolve_binary(name: &str, user_path: Option<&str>, local_dir: Option<&std::path::Path>) -> Option<String> {
    if let Some(path) = user_path {
        if !path.is_empty() {
            let expanded = expand_tilde(path);
            if std::path::Path::new(&expanded).exists() {
                return Some(expanded);
            }
            if let Ok(resolved) = which::which(&expanded) {
                return Some(resolved.to_string_lossy().to_string());
            }
        }
    }
    if let Some(dir) = local_dir {
        let local_path = dir.join(name);
        if local_path.exists() {
            return Some(local_path.to_string_lossy().to_string());
        }
        let local_path_exe = dir.join(format!("{}.exe", name));
        if local_path_exe.exists() {
            return Some(local_path_exe.to_string_lossy().to_string());
        }
    }
    which::which(name).ok().map(|p| p.to_string_lossy().to_string())
}

pub fn get_ytdlp_path(user_path: Option<&str>, local_dir: Option<&std::path::Path>) -> Option<String> {
    resolve_binary("yt-dlp", user_path, local_dir)
}

pub fn get_ffmpeg_path(user_path: Option<&str>, local_dir: Option<&std::path::Path>) -> Option<String> {
    resolve_binary("ffmpeg", user_path, local_dir)
        .or_else(|| resolve_binary("ffmpeg.exe", None, local_dir))
}

pub fn get_ffprobe_path(user_path: Option<&str>, local_dir: Option<&std::path::Path>) -> Option<String> {
    resolve_binary("ffprobe", user_path, local_dir)
        .or_else(|| resolve_binary("ffprobe.exe", None, local_dir))
}

pub fn get_whisper_path(user_path: Option<&str>, local_dir: Option<&std::path::Path>) -> Option<String> {
    resolve_binary("whisper", user_path, local_dir)
        .or_else(|| resolve_binary("whisper.cpp", None, local_dir))
        .or_else(|| resolve_binary("faster-whisper", None, local_dir))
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
    local_dir: Option<&std::path::Path>,
) -> BinaryVersions {
    let ytdlp = get_ytdlp_path(ytdlp_path, local_dir)
        .and_then(|p| run_version_cmd(&p, &["--version"]));

    let ffmpeg = get_ffmpeg_path(ffmpeg_path, local_dir)
        .and_then(|p| run_version_cmd(&p, &["-version"]));

    let ffprobe = get_ffprobe_path(ffprobe_path, local_dir)
        .and_then(|p| run_version_cmd(&p, &["-version"]));

    // whisper.cpp might not have --version, so we just check if it exists
    let whisper = get_whisper_path(whisper_path, local_dir)
        .map(|_| "installed".to_string());

    BinaryVersions { ytdlp, ffmpeg, ffprobe, whisper }
}
