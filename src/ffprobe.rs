use anyhow::{anyhow, Context, Result};
use std::path::Path;
use std::process::{Command, Stdio};

pub fn probe_duration_seconds(input: &Path) -> Result<f64> {
    let out = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=nokey=1:noprint_wrappers=1",
            input
                .to_str()
                .ok_or_else(|| anyhow!("non-utf8 input path"))?,
        ])
        .stderr(Stdio::null())
        .output()
        .context("Failed to run ffprobe for duration")?;
    if !out.status.success() {
        return Err(anyhow!("ffprobe failed to get duration"));
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    s.parse::<f64>()
        .map_err(|_| anyhow!("Could not parse duration from '{}'", s))
}

pub fn probe_has_audio(input: &Path) -> Result<bool> {
    let out = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "a",
            "-show_entries",
            "stream=codec_type",
            "-of",
            "csv=p=0",
            input
                .to_str()
                .ok_or_else(|| anyhow!("non-utf8 input path"))?,
        ])
        .stderr(Stdio::null())
        .output()
        .context("Failed to run ffprobe for audio stream check")?;
    Ok(!out.stdout.is_empty())
}
