smolvid
========

smolvid is a tiny Rust CLI tool that compresses a video down to a specific maximum size using ffmpeg.

It computes a total bitrate from your target size and the video duration, allocates audio/video bitrates, and runs ffmpeg with a clean progress bar. ffmpeg output is hidden by default (enable with --verbose). Filenames are shown in blue and sizes in green for readability.

Requirements
------------
- ffmpeg and ffprobe available in your PATH
- Rust toolchain (for building from source)

Build
-----
Clone and build with Cargo:

```sh
git clone https://github.com/TheChilliPL/smolvid.git
cd smolvid
cargo build
```

The binary will be at `target/debug/smolvid` (or `target/release/smolvid` if you run `cargo build --release`).

Usage
-----

```
smolvid <INPUT> [SIZE] [OPTIONS]
```

- `INPUT`: path to the input video file,
- `SIZE`: target size such as `8MB`, `8 MiB`, `500kB`, `1.5GB`. If omitted, defaults to `8MB`.

Options
-------
- `-o, --output <FILE>`  Output file path. Defaults to `<name>.<size-lowercase>.<ext>` next to the source (e.g., `video.8mb.mp4`).
- `-v, --video-codec <CODEC>`  Video codec to use. Default: `H.264` (mapped to `libx264`). Accepts any ffmpeg codec string (e.g., `libx265`, `libaom-av1`). Can be set via env `SMOLVID_VIDEO_CODEC`.
- `-a, --audio-codec <CODEC>`  Audio codec to use. Default: `AAC` (mapped to `aac`). `opus` maps to `libopus`. Ignored if the input has no audio. Can be set via env `SMOLVID_AUDIO_CODEC`.
- `--ab <BITRATE>`  Force a specific audio bitrate (e.g., `128k`, `64k`). If omitted, the tool allocates a reasonable audio bitrate from the size budget. Can be set via env `SMOLVID_AUDIO_BITRATE`.
- `--verbose`  Show ffmpeg output (stderr). By default, ffmpeg output is hidden.
- `-h, --help`  Show help.
- `-V, --version`  Show version.

Environment variables
---------------------
You can set defaults for commonly used options via environment variables (these are also shown in `--help` output):

```sh
export SMOLVID_VIDEO_CODEC=libx265
export SMOLVID_AUDIO_CODEC=opus
export SMOLVID_AUDIO_BITRATE=64k
```

With these set, you can omit the corresponding flags when running `smolvid`.

Examples
--------
- Compress to 8 MB with an explicit output file:
  ```sh
  smolvid video.mp4 8MB -o output.mp4
  ```

- Compress to 12 MB (default-named output `video.12mb.mp4` in the same folder) to H.264 using NVIDIA hardware acceleration:
  ```sh
  smolvid video.mov 12mb -v h264_nvenc
  ```

- Use HEVC video and Opus audio at 64 kbps, target under 7.5 MiB:
  ```sh
  smolvid input.mp4 7.5 MiB -v libx265 -a opus --ab 64k
  ```

- Inspect encoding details with ffmpeg output enabled:
  ```sh
  smolvid input.mp4 8MB --verbose
  ```

How it works (brief)
--------------------
1. Uses ffprobe to get the input duration and detect whether audio exists.
2. Computes a total bitrate budget from the target size, with a small safety margin and container overhead so the result lands at or under the target.
3. Allocates an audio bitrate (either from `--ab` or a sensible default), then assigns the remainder to video.
4. Invokes ffmpeg with the chosen codecs and bitrates, showing a smooth progress bar.

Notes
-----
- If the input has no audio track, no audio stream is created.
- Default output naming keeps the original extension and inserts the lowercased size before it: `<stem>.<size>.<ext>`.
- Size strings are parsed strictly: a unit is required (e.g., `8MB` is valid, `8` is not).
