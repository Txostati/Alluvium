use crate::error::AppError;
use crate::state::AppState;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tauri::{AppHandle, Emitter, State};
use tokio::io::AsyncBufReadExt;
use tokio::process::Command;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleProgressEvent {
    pub id: String,
    pub stage: String,
    pub percent: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleCompleteEvent {
    pub id: String,
    pub srt_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleErrorEvent {
    pub id: String,
    pub error: String,
}

pub struct GeneratorPipeline {
    pub job_id: String,
    pub video_path: String,
    pub model: String,
    pub language: Option<String>,
    pub app_handle: AppHandle,
    pub whisper_path: Option<String>,
    pub ffprobe_path: Option<String>,
}

fn parse_timestamp(line: &str) -> Option<f64> {
    let start = line.find('[')?;
    let end_arrow = line.find("-->")?;
    let end_bracket = line.find(']')?;
    
    if start < end_arrow && end_arrow < end_bracket {
        let end_time_str = line[end_arrow + 3..end_bracket].trim();
        let parts: Vec<&str> = end_time_str.split(':').collect();
        let mut seconds = 0.0;
        if parts.len() == 2 {
            let m: f64 = parts[0].parse().ok()?;
            let s: f64 = parts[1].parse().ok()?;
            seconds = m * 60.0 + s;
        } else if parts.len() == 3 {
            let h: f64 = parts[0].parse().ok()?;
            let m: f64 = parts[1].parse().ok()?;
            let s: f64 = parts[2].parse().ok()?;
            seconds = h * 3600.0 + m * 60.0 + s;
        }
        return Some(seconds);
    }
    None
}

fn get_video_duration(video_path: &str, ffprobe_path: Option<&str>, local_dir: Option<&std::path::Path>) -> f64 {
    let ffprobe_bin = crate::binary_manager::get_ffprobe_path(ffprobe_path, local_dir).unwrap_or_else(|| "ffprobe".to_string());
    let output = std::process::Command::new(ffprobe_bin)
        .args(&[
            "-v", "error",
            "-show_entries", "format=duration",
            "-of", "default=noprint_wrappers=1:nokey=1",
            video_path,
        ])
        .output()
        .ok();
    
    if let Some(out) = output {
        let stdout = String::from_utf8_lossy(&out.stdout);
        return stdout.trim().parse::<f64>().unwrap_or(0.0);
    }
    0.0
}

impl GeneratorPipeline {
    pub async fn run(&self) -> Result<(), AppError> {
        self.emit_progress("Preparing", None);
        
        let local_dir = crate::downloader::get_binaries_dir(&self.app_handle);
        let whisper_bin = crate::binary_manager::get_whisper_path(self.whisper_path.as_deref(), Some(&local_dir))
            .ok_or_else(|| AppError::BinaryNotFound("whisper".to_string()))?;

        let video_path = Path::new(&self.video_path);
        let out_dir = video_path.parent().unwrap_or(Path::new(".")).to_string_lossy().to_string();
        // We detect if it's faster-whisper (python) or whisper.cpp
        let is_cpp = whisper_bin.ends_with("whisper") || whisper_bin.ends_with("main") || whisper_bin.ends_with("whisper.cpp") || whisper_bin.ends_with("whisper-cli");
        
        let total_duration = get_video_duration(&self.video_path, self.ffprobe_path.as_deref(), Some(&local_dir));
        
        let mut whisper_cmd = whisper_bin.clone();
        let mut final_args;
        
        let mut child = if is_cpp {
            // whisper.cpp needs a temporary wav file
            let wav_path = out_dir.clone() + "/temp_audio.wav";
            self.emit_progress("Extracting audio...", Some(0.0));
            crate::ffmpeg_processor::extract_audio_mono(self.ffprobe_path.as_deref(), Some(&local_dir), &self.video_path, &wav_path)
                .map_err(|e| AppError::Unknown(format!("Failed to extract audio: {}", e)))?;
                
            let model_path = local_dir.join(format!("ggml-{}.bin", self.model));
            
            final_args = vec![
                "-m".to_string(),
                model_path.to_string_lossy().to_string(),
                "-f".to_string(),
                wav_path.clone(),
                "-osrt".to_string(),
                "-of".to_string(),
                out_dir.clone() + "/temp_audio",
                "-p".to_string(), "1".to_string(),
            ];
            
            if let Some(lang) = &self.language {
                final_args.push("-l".to_string());
                final_args.push(lang.clone());
            }
            
            self.emit_progress("Generating subtitles (this may take a while...)", Some(0.0));
            Command::new(&whisper_cmd)
                .args(&final_args)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|e| AppError::Io(e.to_string()))?
        } else {
            // faster-whisper (python) or purfview binary
            final_args = vec![
                self.video_path.clone(),
                "--model".to_string(),
                self.model.clone(),
                "--output_dir".to_string(),
                out_dir.clone(),
                "--output_format".to_string(),
                "srt".to_string(),
                "--device".to_string(),
                "cpu".to_string(),
                "--verbose".to_string(),
                "True".to_string(),
            ];
            
            if let Some(lang) = &self.language {
                final_args.push("--language".to_string());
                final_args.push(lang.clone());
            }
            
            if let Ok(content) = std::fs::read_to_string(&whisper_bin) {
                if content.starts_with("#!") && content.contains("python") {
                    if let Some(first_line) = content.lines().next() {
                        if let Some(python_path) = first_line[2..].split_whitespace().next() {
                            whisper_cmd = python_path.to_string();
                            final_args.insert(0, "-u".to_string());
                            final_args.insert(1, whisper_bin.clone());
                        }
                    }
                }
            }
            
            self.emit_progress("Generating subtitles (this may take a while...)", Some(0.0));
            Command::new(&whisper_cmd)
                .env("PYTHONUNBUFFERED", "1")
                .args(&final_args)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|e| AppError::Io(e.to_string()))?
        };

        let stdout = child.stdout.take().unwrap();
        let stderr = child.stderr.take().unwrap();
        
        let mut stdout_reader = tokio::io::BufReader::new(stdout).lines();
        let mut stderr_reader = tokio::io::BufReader::new(stderr).lines();

        let mut current_percent = 0.0;
        let mut logs = std::collections::VecDeque::new();
        
        loop {
            tokio::select! {
                line = stdout_reader.next_line() => {
                    match line {
                        Ok(Some(line)) => {
                            logs.push_back(line.clone());
                            if logs.len() > 10 { logs.pop_front(); }
                            
                            if let Some(timestamp) = parse_timestamp(&line) {
                                if total_duration > 0.0 {
                                    let percent = (timestamp / total_duration * 100.0).clamp(0.0, 100.0);
                                    if percent - current_percent >= 1.0 || percent == 100.0 {
                                        current_percent = percent;
                                        self.emit_progress(&format!("Generating subtitles..."), Some(percent));
                                    }
                                }
                            }
                        }
                        _ => break,
                    }
                }
                line = stderr_reader.next_line() => {
                    match line {
                        Ok(Some(line)) => {
                            logs.push_back(line.clone());
                            if logs.len() > 10 { logs.pop_front(); }
                            
                            if let Some(timestamp) = parse_timestamp(&line) {
                                if total_duration > 0.0 {
                                    let percent = (timestamp / total_duration * 100.0).clamp(0.0, 100.0);
                                    if percent - current_percent >= 1.0 || percent == 100.0 {
                                        current_percent = percent;
                                        self.emit_progress(&format!("Generating subtitles..."), Some(percent));
                                    }
                                }
                            }
                        }
                        _ => {} // Continue until stdout is also done, but usually we just wait on child
                    }
                }
            }
        }

        let status = child.wait().await.map_err(|e| AppError::Io(e.to_string()))?;
        
        let is_cpp = whisper_bin.ends_with("whisper") || whisper_bin.ends_with("main") || whisper_bin.ends_with("whisper.cpp") || whisper_bin.ends_with("whisper-cli");
        if is_cpp {
            let wav_path = out_dir.clone() + "/temp_audio.wav";
            std::fs::remove_file(&wav_path).ok();
        }
        
        if !status.success() {
            return Err(AppError::Unknown("Whisper process failed".to_string()));
        }

        let expected_srt = if is_cpp {
            PathBuf::from(&out_dir).join("temp_audio.srt")
        } else {
            let base_name = video_path.file_stem().unwrap().to_string_lossy();
            PathBuf::from(&out_dir).join(format!("{}.srt", base_name))
        };
        
        let final_srt = PathBuf::from(&out_dir).join(format!("{}.srt", video_path.file_stem().unwrap().to_string_lossy()));
        
        if expected_srt.exists() {
            if is_cpp {
                std::fs::rename(&expected_srt, &final_srt).ok();
            }
            self.emit_complete(final_srt.to_string_lossy().to_string());
        } else {
            let log_text = logs.into_iter().collect::<Vec<_>>().join("\n");
            let error_msg = if log_text.is_empty() {
                "SRT file was not created by Whisper".to_string()
            } else {
                format!("Whisper failed unexpectedly:\n{}", log_text)
            };
            return Err(AppError::Unknown(error_msg));
        }

        Ok(())
    }

    fn emit_progress(&self, stage: &str, percent: Option<f64>) {
        let _ = self.app_handle.emit(
            "subtitle_generator:progress",
            SubtitleProgressEvent {
                id: self.job_id.clone(),
                stage: stage.to_string(),
                percent,
            },
        );
    }

    fn emit_complete(&self, srt_path: String) {
        let _ = self.app_handle.emit(
            "subtitle_generator:complete",
            SubtitleCompleteEvent {
                id: self.job_id.clone(),
                srt_path,
            },
        );
    }

    fn emit_error(&self, error: &str) {
        let _ = self.app_handle.emit(
            "subtitle_generator:error",
            SubtitleErrorEvent {
                id: self.job_id.clone(),
                error: error.to_string(),
            },
        );
    }
}

#[tauri::command]
pub async fn generate_local_subtitles(
    video_path: String,
    model: String,
    language: Option<String>,
    state: State<'_, AppState>,
    app_handle: AppHandle,
) -> Result<String, AppError> {
    let (whisper_path, ffprobe_path) = {
        let s = state.settings.read().unwrap();
        (s.whisper_path.clone(), s.ffprobe_path.clone())
    };
    
    // Fail immediately if whisper is not found
    let local_dir = crate::downloader::get_binaries_dir(&app_handle);
    let _ = crate::binary_manager::get_whisper_path(whisper_path.as_deref(), Some(&local_dir))
        .ok_or_else(|| AppError::BinaryNotFound("whisper".to_string()))?;
    
    let job_id = Uuid::new_v4().to_string();
    let pipeline = GeneratorPipeline {
        job_id: job_id.clone(),
        video_path,
        model,
        language,
        app_handle,
        whisper_path,
        ffprobe_path,
    };
    
    tokio::spawn(async move {
        if let Err(e) = pipeline.run().await {
            pipeline.emit_error(&e.to_string());
        }
    });
    
    Ok(job_id)
}
