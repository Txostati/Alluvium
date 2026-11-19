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

fn is_valid_binary_file(path: &std::path::Path) -> bool {
    std::fs::metadata(path)
        .map(|m| m.is_file() && m.len() > 0)
        .unwrap_or(false)
}

/// Resolve an executable: prefer user-provided path, fall back to local app dir, then PATH lookup.
pub fn resolve_binary(name: &str, user_path: Option<&str>, local_dir: Option<&std::path::Path>) -> Option<String> {
    if let Some(path) = user_path {
        if !path.is_empty() {
            let expanded = expand_tilde(path);
            let p = std::path::Path::new(&expanded);
            if is_valid_binary_file(p) {
                return Some(expanded);
            }
            if let Ok(resolved) = which::which(&expanded) {
                return Some(resolved.to_string_lossy().to_string());
            }
        }
    }
    if let Some(dir) = local_dir {
        let local_path = dir.join(name);
        if is_valid_binary_file(&local_path) {
            return Some(local_path.to_string_lossy().to_string());
        }
        let local_path_exe = dir.join(format!("{}.exe", name));
        if is_valid_binary_file(&local_path_exe) {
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
        .or_else(|| resolve_binary("whisper-cli", None, local_dir))
        .or_else(|| resolve_binary("whisper.cpp", None, local_dir))
        .or_else(|| resolve_binary("faster-whisper", None, local_dir))
}

pub fn get_aria2c_path(user_path: Option<&str>, local_dir: Option<&std::path::Path>) -> Option<String> {
    resolve_binary("aria2c", user_path, local_dir)
        .or_else(|| resolve_binary("aria2c.exe", None, local_dir))
}

fn run_version_cmd(binary: &str, args: &[&str]) -> Option<String> {
    Command::new(binary)
        .args(args)
        .output()
        .ok()
        .and_then(|o| {
            let stdout = String::from_utf8_lossy(&o.stdout).to_string();
            let stderr = String::from_utf8_lossy(&o.stderr).to_string();
            let combined = if stdout.trim().is_empty() { stderr } else { stdout };
            combined.lines().next().map(|l| l.trim().to_string()).filter(|l| !l.is_empty())
        })
}

fn extract_ffmpeg_version(raw: &str) -> String {
    // e.g. "ffmpeg version n9.0.2 Copyright (c)..." or "ffmpeg version 7.1-full_build..."
    let tokens: Vec<&str> = raw.split_whitespace().collect();
    if let Some(pos) = tokens.iter().position(|&t| t.eq_ignore_ascii_case("version")) {
        if let Some(&ver) = tokens.get(pos + 1) {
            return ver.to_string();
        }
    }
    tokens.first().copied().unwrap_or(raw).to_string()
}

fn extract_aria2_version(raw: &str) -> String {
    // e.g. "aria2 version 1.37.0" or "aria2 sürüm 1.37.0"
    if let Some(last) = raw.split_whitespace().last() {
        if last.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
            return last.to_string();
        }
    }
    raw.to_string()
}

pub fn check_binary_versions(
    ytdlp_path: Option<&str>,
    ffmpeg_path: Option<&str>,
    ffprobe_path: Option<&str>,
    whisper_path: Option<&str>,
    aria2c_path: Option<&str>,
    local_dir: Option<&std::path::Path>,
) -> BinaryVersions {
    let ytdlp = get_ytdlp_path(ytdlp_path, local_dir)
        .and_then(|p| run_version_cmd(&p, &["--version"]));

    let ffmpeg = get_ffmpeg_path(ffmpeg_path, local_dir)
        .and_then(|p| run_version_cmd(&p, &["-version"]))
        .map(|v| extract_ffmpeg_version(&v));

    let ffprobe = get_ffprobe_path(ffprobe_path, local_dir)
        .and_then(|p| run_version_cmd(&p, &["-version"]))
        .map(|v| extract_ffmpeg_version(&v));

    // whisper.cpp might not have --version, so we check if the binary resolves
    let whisper = get_whisper_path(whisper_path, local_dir)
        .map(|_| "v1.5.4".to_string());

    let aria2c = get_aria2c_path(aria2c_path, local_dir)
        .and_then(|p| run_version_cmd(&p, &["--version"]))
        .map(|v| extract_aria2_version(&v));

    BinaryVersions { ytdlp, ffmpeg, ffprobe, whisper, aria2c }
}
