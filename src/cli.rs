use std::path::PathBuf;

use clap::{ArgAction, Parser, ValueHint};
use clap::builder::styling::{Styles, AnsiColor, Effects, Style};

//pub(crate) const NOP: Style = Style::new();
pub(crate) const HEADER: Style = AnsiColor::Green.on_default().effects(Effects::BOLD);
pub(crate) const USAGE: Style = AnsiColor::Green.on_default().effects(Effects::BOLD);
pub(crate) const LITERAL: Style = AnsiColor::Cyan.on_default().effects(Effects::BOLD);
pub(crate) const PLACEHOLDER: Style = AnsiColor::Cyan.on_default();
pub(crate) const ERROR: Style = AnsiColor::Red.on_default().effects(Effects::BOLD);
//pub(crate) const WARN: Style = AnsiColor::Yellow.on_default().effects(Effects::BOLD);
//pub(crate) const NOTE: Style = AnsiColor::Cyan.on_default().effects(Effects::BOLD);
//pub(crate) const GOOD: Style = AnsiColor::Green.on_default().effects(Effects::BOLD);
pub(crate) const VALID: Style = AnsiColor::Cyan.on_default().effects(Effects::BOLD);
pub(crate) const INVALID: Style = AnsiColor::Yellow.on_default().effects(Effects::BOLD);

/// Cargo's color style
/// [source](https://github.com/crate-ci/clap-cargo/blob/master/src/style.rs)
pub(crate) const CARGO_STYLING: Styles = Styles::styled()
    .header(HEADER)
    .usage(USAGE)
    .literal(LITERAL)
    .placeholder(PLACEHOLDER)
    .error(ERROR)
    .valid(VALID)
    .invalid(INVALID);

#[derive(Parser, Debug)]
#[command(name = "smolvid", version, about = "Compress a video down to a specific size using ffmpeg")]
#[clap(styles = CARGO_STYLING)]
pub struct Cli {
    /// Input video file
    #[arg(value_hint = ValueHint::FilePath)]
    pub input: PathBuf,

    /// Target size, e.g., 8MB, 12mb, 500kB, 1.5GB (default 8MB)
    #[arg(default_value = "8MB")]
    pub size: String,

    /// Output file path. Defaults to <name>.<size-lowercase>.<ext> next to source
    #[arg(short = 'o', long = "output", value_hint = ValueHint::FilePath)]
    pub output: Option<PathBuf>,

    /// Video codec to use (e.g., H.264, libx264, libx265, libvpx-vp9, libaom-av1)
    #[arg(short = 'v', long = "video-codec", default_value = "H.264", env = "SMOLVID_VIDEO_CODEC")]
    pub vcodec: String,

    /// Audio codec to use (e.g., AAC, aac, libopus). Ignored if input has no audio.
    #[arg(short = 'a', long = "audio-codec", default_value = "AAC", env = "SMOLVID_AUDIO_CODEC")]
    pub acodec: String,

    /// Force a specific audio bitrate (e.g., 128k). If omitted, auto-allocates from target size.
    #[arg(long = "ab", env = "SMOLVID_AUDIO_BITRATE")]
    pub audio_bitrate: Option<String>,

    /// Show ffmpeg output
    #[arg(long = "verbose", action = ArgAction::SetTrue)]
    pub verbose: bool,
}
