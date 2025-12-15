use anyhow::{anyhow, Context, Result};
use indicatif::{ProgressBar, ProgressStyle};
use std::ffi::OsString;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::{fs, thread};

#[cfg(unix)]
use nix::{self, sys::signal as nix_signal, unistd::Pid};
#[cfg(unix)]
use signal_hook::consts::signal::{SIGINT, SIGTERM};

pub fn map_video_codec(s: &str) -> String {
    match s.to_ascii_lowercase().as_str() {
        "h.264" | "h264" => "libx264".to_string(),
        "h.265" | "h265" | "hevc" => "libx265".to_string(),
        other => other.to_string(),
    }
}

pub fn map_audio_codec(s: &str) -> String {
    match s.to_ascii_lowercase().as_str() {
        "aac" => "aac".to_string(),
        "opus" => "libopus".to_string(),
        other => other.to_string(),
    }
}

pub struct TranscodeOpts<'a> {
    pub vcodec: &'a str,
    pub acodec: Option<&'a str>,
    pub video_bps: f64,
    pub audio_bps: Option<f64>,
    pub verbose: bool,
    pub total_seconds: f64,
}

pub fn transcode_to_bitrate(input: &Path, output: &Path, opts: &TranscodeOpts<'_>) -> Result<()> {
    let mut args: Vec<OsString> = Vec::new();
    args.push("-y".into());
    args.push("-i".into());
    args.push(input.as_os_str().to_owned());

    // Video settings
    args.push("-c:v".into());
    args.push(OsString::from(opts.vcodec));
    args.push("-b:v".into());
    args.push(OsString::from(format!("{}k", (opts.video_bps / 1000.0) as u64)));
    args.push("-maxrate".into());
    args.push(OsString::from(format!("{}k", (opts.video_bps / 1000.0) as u64)));
    args.push("-bufsize".into());
    args.push(OsString::from(format!("{}k", (opts.video_bps / 500.0) as u64))); // ~2s buffer

    // Reasonable presets
    if opts.vcodec == "libx264" {
        args.push("-preset".into());
        args.push("medium".into());
        args.push("-movflags".into());
        args.push("+faststart".into());
    } else if opts.vcodec == "libx265" {
        args.push("-preset".into());
        args.push("medium".into());
    }

    // Audio settings
    if let Some(a) = opts.acodec {
        args.push("-c:a".into());
        args.push(OsString::from(a));
        if let Some(abps) = opts.audio_bps && abps > 0.0 {
            args.push("-b:a".into());
            args.push(OsString::from(format!("{}k", (abps / 1000.0) as u64)));
        }
    } else {
        args.push("-an".into());
    }

    // Progress reporting
    args.push("-progress".into());
    args.push("pipe:1".into());

    args.push(output.as_os_str().to_owned());

    let pb = make_progress_bar(opts.total_seconds);
    let mut cmd = Command::new("ffmpeg");
    cmd.args(args)
        .stdout(Stdio::piped())
        .stdin(Stdio::null());
    if opts.verbose {
        cmd.stderr(Stdio::inherit());
    } else {
        cmd.stderr(Stdio::null());
    }

    let mut child = cmd.spawn().context("Failed to spawn ffmpeg. Is it installed?")?;

    // On Unix, listen for SIGTERM/SIGINT and forward SIGTERM to ffmpeg for graceful shutdown.
    // We spawn a tiny helper thread so the main thread can continue driving the progress bar.
    #[cfg(unix)]
    {
        let pid: i32 = child.id() as i32;
        thread::spawn(move || {
            // Create a blocking signal iterator for SIGTERM and SIGINT
            if let Ok(mut signals) = signal_hook::iterator::Signals::new([SIGTERM, SIGINT]) {
                // Wait for the first termination signal
                if signals.forever().next().is_some() {
                    // Try to gracefully terminate ffmpeg
                    let _ = nix_signal::kill(Pid::from_raw(pid), nix_signal::Signal::SIGTERM);
                }
            }
        });
    }
    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        for line in reader.lines() {
            let Ok(line) = line else { break };
            if let Some(ms) = parse_out_time_us(&line) {
                let secs = ms as f64 / 1_000_000.0; // out_time_ms is actually in microseconds
                pb.set_position((secs * 1000.0) as u64);
            } else if line.trim() == "progress=end" {
                break;
            }
        }
    }
    let status = child.wait()?;
    pb.finish_and_clear();

    if !status.success() {
        // Remove partially written output on failure or termination
        let _ = fs::remove_file(output);
        return Err(anyhow!("ffmpeg failed with status: {}", status));
    }
    Ok(())
}

fn parse_out_time_us(line: &str) -> Option<u64> {
    if let Some(rest) = line.strip_prefix("out_time_ms=") {
        return rest.trim().parse::<u64>().ok();
    }
    None
}

fn make_progress_bar(total_seconds: f64) -> ProgressBar {
    let pb = ProgressBar::new((total_seconds * 1000.0) as u64);
    pb.set_style(
        ProgressStyle::with_template(
            "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {percent:>3}% ({eta_precise})",
        )
        .unwrap()
        .progress_chars("█▉▊▋▌▍▎▏  "),
    );
    pb
}
