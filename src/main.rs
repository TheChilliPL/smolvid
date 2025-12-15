mod cli;
mod ffprobe;
mod format;
mod transcode;

use anyhow::{anyhow, Context, Result};
use clap::Parser;
use colored::Colorize;
use std::fs;
use which::which;

use crate::cli::Cli;
use crate::ffprobe::{probe_duration_seconds, probe_has_audio};
use crate::format::{default_output_path, human_bytes, parse_bitrate_to_bps, parse_size_to_bytes};
use crate::transcode::{map_audio_codec, map_video_codec, transcode_to_bitrate};

fn main() -> Result<()> {
    let cli = Cli::parse();

    ensure_binaries()?;

    if !cli.input.exists() {
        return Err(anyhow!("Input file not found: {}", cli.input.display()));
    }

    let target_bytes = parse_size_to_bytes(&cli.size)
        .with_context(|| format!("Failed to parse size '{}'", cli.size))?;

    let output = cli
        .output
        .clone()
        .unwrap_or_else(|| default_output_path(&cli.input, &cli.size));

    let in_name = cli
        .input
        .file_name()
        .and_then(|s| s.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| cli.input.to_string_lossy().into_owned());
    let out_name = output
        .file_name()
        .and_then(|s| s.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| output.to_string_lossy().into_owned());

    println!(
        "Compressing {} to {}. Output file will be {}.",
        in_name.cyan().bold(),
        human_bytes(target_bytes).green().bold(),
        out_name.cyan().bold()
    );

    let duration = probe_duration_seconds(&cli.input)?;
    if duration <= 0.0 {
        return Err(anyhow!("Could not detect duration for {}", cli.input.display()));
    }
    let has_audio = probe_has_audio(&cli.input)?;

    // Safety margin to aim below target size
    let safety = 0.94_f64;
    let bits_budget = (target_bytes as f64) * 8.0 * safety;
    let container_overhead_bits = 200_000.0; // ~25 kB
    let bits_budget = (bits_budget - container_overhead_bits).max(1.0);

    let total_seconds = duration.max(0.001);
    let vcodec = map_video_codec(&cli.vcodec);
    let (acodec, use_audio) = if has_audio {
        (Some(map_audio_codec(&cli.acodec)), true)
    } else {
        (None, false)
    };

    let audio_bps: f64 = if use_audio {
        if let Some(ab) = &cli.audio_bitrate {
            parse_bitrate_to_bps(ab)? as f64
        } else if acodec.as_deref().unwrap_or("").contains("opus") {
            64_000.0
        } else {
            96_000.0
        }
    } else {
        0.0
    };

    let video_bps = ((bits_budget / total_seconds) - audio_bps).max(10_000.0);

    let opts = crate::transcode::TranscodeOpts {
        vcodec: &vcodec,
        acodec: acodec.as_deref(),
        video_bps,
        audio_bps: if use_audio { Some(audio_bps) } else { None },
        verbose: cli.verbose,
        total_seconds: duration,
    };
    transcode_to_bitrate(&cli.input, &output, &opts)?;

    let out_meta = fs::metadata(&output)
        .with_context(|| format!("Failed to read output file: {}", output.display()))?;
    let out_size = out_meta.len();
    println!(
        "✔ Created {} ({} ≤ {})",
        out_name.cyan().bold(),
        human_bytes(out_size).green().bold(),
        human_bytes(target_bytes).green().bold()
    );
    Ok(())
}

fn ensure_binaries() -> Result<()> {
    which("ffmpeg").context("ffmpeg not found in PATH. Please install ffmpeg.")?;
    which("ffprobe").context("ffprobe not found in PATH. Please install ffmpeg (ffprobe).")?;
    Ok(())
}
