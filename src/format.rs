use anyhow::{anyhow, Result};
use std::path::{Path, PathBuf};

pub fn human_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    let n = bytes as f64;
    if n >= GIB {
        trim_float(n / GIB) + " GiB"
    } else if n >= MIB {
        trim_float(n / MIB) + " MiB"
    } else if n >= KIB {
        trim_float(n / KIB) + " KiB"
    } else {
        format!("{} B", bytes)
    }
}

fn trim_float(v: f64) -> String {
    // Show up to 2 decimals, trim trailing zeros and dot
    let s = format!("{:.2}", v);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn parse_size_to_bytes(input: &str) -> Result<u64> {
    // Strict: number first, optional space(s), then a mandatory unit (e.g., B, KB, KiB, MB, MiB, GB, GiB)
    let (val, unit) = parse_num_and_unit(input, false).map_err(|e| anyhow!("{}", e))?;
    let mult = match unit.as_str() {
        "b" => 1.0,
        "k" | "kb" | "kib" => 1024.0,
        "m" | "mb" | "mib" => 1024.0 * 1024.0,
        "g" | "gb" | "gib" => 1024.0 * 1024.0 * 1024.0,
        other => return Err(anyhow!("unknown size unit: {}", other)),
    };
    Ok((val * mult) as u64)
}

pub fn parse_bitrate_to_bps(s: &str) -> Result<u64> {
    let (val, unit) = parse_num_and_unit(s, true).map_err(|e| anyhow!("{}", e))?;
    let mult = match unit.as_str() {
        "" | "b" | "bps" => 1.0,
        "k" | "kb" | "kbps" => 1_000.0,
        "m" | "mb" | "mbps" => 1_000_000.0,
        other => return Err(anyhow!("unknown bitrate unit: {}", other)),
    };
    Ok((val * mult) as u64)
}

// Shared numeric + unit parser used by size and bitrate parsing.
// - Expects: <number>[.<fraction>][whitespace]<unit_letters>
// - allow_empty_unit: if true, unit may be empty; otherwise unit must be non-empty
fn parse_num_and_unit(input: &str, allow_empty_unit: bool) -> Result<(f64, String)> {
    let s = input.trim();
    if s.is_empty() {
        return Err(anyhow!("empty value"));
    }
    let mut i = 0usize;
    let bytes = s.as_bytes();
    let mut dot_seen = false;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c.is_ascii_digit() {
            i += 1;
        } else if c == '.' {
            if dot_seen {
                break;
            } else {
                dot_seen = true;
                i += 1;
            }
        } else {
            break;
        }
    }
    if i == 0 {
        return Err(anyhow!("invalid value: expected a number at start: {}", input));
    }
    let num_str = &s[..i];
    let mut j = i;
    while j < bytes.len() && (bytes[j] as char).is_ascii_whitespace() {
        j += 1;
    }
    let unit_str = &s[j..];
    if unit_str.is_empty() && !allow_empty_unit {
        return Err(anyhow!("missing unit: {}", input));
    }
    if unit_str.chars().any(|c| !c.is_ascii_alphabetic()) {
        return Err(anyhow!("invalid unit: {}", input));
    }
    let val: f64 = num_str
        .parse()
        .map_err(|_| anyhow!("invalid number: {}", input))?;
    Ok((val, unit_str.to_ascii_lowercase()))
}

pub fn default_output_path(input: &Path, size_str: &str) -> PathBuf {
    let parent = input.parent().unwrap_or_else(|| Path::new("."));
    let stem = input.file_stem().and_then(|s| s.to_str()).unwrap_or("output");
    let ext = input.extension().and_then(|s| s.to_str()).unwrap_or("mp4");
    let size_clean = size_str.to_ascii_lowercase();
    parent.join(format!("{}.{}.{}", stem, size_clean, ext))
}
