//! Compress a video to a target file size using two-pass H.264 via ffmpeg.
//!
//! The encoder picks a video bitrate from the duration and the target size,
//! encodes, measures the result, and retries with a lower bitrate if the file
//! is still too large.

use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use tokio::process::Command;

/// Audio bitrate used for the output, in kbit/s.
pub const AUDIO_KBPS: u64 = 128;
/// Share of the byte budget kept free for container overhead and rate jitter.
pub const SAFETY_MARGIN: f64 = 0.03;
/// Lowest video bitrate we will try, in kbit/s. Below this the result is unwatchable.
pub const MIN_VIDEO_KBPS: u64 = 50;
/// How many times to re-encode with a lower bitrate if the first output is too big.
pub const MAX_ATTEMPTS: u32 = 4;

/// Video bitrate (kbit/s) that should fit `target_bytes` for a clip of `duration_s`.
/// Returns `None` if the audio alone already exceeds the budget.
pub fn video_bitrate_kbps(target_bytes: u64, duration_s: f64) -> Option<u64> {
    if duration_s <= 0.0 || !duration_s.is_finite() {
        return None;
    }
    let total_kbps = (target_bytes as f64 * 8.0) / 1000.0 / duration_s * (1.0 - SAFETY_MARGIN);
    let video = total_kbps - AUDIO_KBPS as f64;
    if video < MIN_VIDEO_KBPS as f64 {
        return None;
    }
    Some(video as u64)
}

/// Parse the duration in seconds from `ffprobe -show_entries format=duration` output.
pub fn parse_duration(text: &str) -> Result<f64> {
    let d: f64 = text.trim().parse().context("ffprobe duration was not a number")?;
    if d <= 0.0 {
        bail!("input has zero or unknown duration");
    }
    Ok(d)
}

/// Options for one compression job.
#[derive(Debug, Clone)]
pub struct Job {
    pub input: PathBuf,
    pub output: PathBuf,
    pub target_bytes: u64,
}

/// Result of a finished job.
#[derive(Debug, Clone)]
pub struct Outcome {
    pub output_bytes: u64,
    pub video_kbps: u64,
    pub attempts: u32,
}

/// Probe the duration of `input` with ffprobe.
pub async fn probe_duration(input: &Path) -> Result<f64> {
    let out = Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0"])
        .arg(input)
        .output()
        .await
        .context("could not run ffprobe (is it on PATH?)")?;
    if !out.status.success() {
        bail!("ffprobe failed: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    parse_duration(&String::from_utf8_lossy(&out.stdout))
}

/// Compress `job.input` to about `job.target_bytes` and write it to `job.output`.
pub async fn compress_to_size(job: &Job) -> Result<Outcome> {
    let duration = probe_duration(&job.input).await?;
    let mut kbps = video_bitrate_kbps(job.target_bytes, duration).with_context(|| {
        format!(
            "target of {} bytes is too small for a {:.1}s clip",
            job.target_bytes, duration
        )
    })?;

    let work = tempfile::tempdir().context("could not create temp dir")?;
    let passlog = work.path().join("passlog");

    let mut last_size = 0u64;
    for attempt in 1..=MAX_ATTEMPTS {
        encode_two_pass(&job.input, &job.output, &passlog, kbps).await?;
        last_size = tokio::fs::metadata(&job.output).await?.len();
        if last_size <= job.target_bytes {
            return Ok(Outcome { output_bytes: last_size, video_kbps: kbps, attempts: attempt });
        }
        // Too big: scale the bitrate by the overshoot, with a little extra cut.
        let ratio = job.target_bytes as f64 / last_size as f64;
        let next = (kbps as f64 * ratio * 0.95) as u64;
        if next < MIN_VIDEO_KBPS {
            break;
        }
        kbps = next;
    }
    let _ = tokio::fs::remove_file(&job.output).await;
    bail!(
        "could not reach {} bytes after {} attempts (last output {} bytes)",
        job.target_bytes,
        MAX_ATTEMPTS,
        last_size
    )
}

async fn encode_two_pass(input: &Path, output: &Path, passlog: &Path, video_kbps: u64) -> Result<()> {
    let bitrate = format!("{video_kbps}k");
    let maxrate = format!("{}k", video_kbps * 12 / 10);
    let bufsize = format!("{}k", video_kbps * 2);
    let passlog_s = passlog.to_string_lossy().to_string();

    // Pass 1: analysis only, no audio, discarded output.
    let status = Command::new("ffmpeg")
        .args(["-y", "-v", "error", "-i"])
        .arg(input)
        .args(["-c:v", "libx264", "-preset", "medium", "-b:v", &bitrate])
        .args(["-maxrate", &maxrate, "-bufsize", &bufsize])
        .args(["-pass", "1", "-passlogfile", &passlog_s, "-an", "-f", "null", "-"])
        .status()
        .await
        .context("could not run ffmpeg (is it on PATH?)")?;
    if !status.success() {
        bail!("ffmpeg pass 1 failed");
    }

    // Pass 2: the real output.
    let status = Command::new("ffmpeg")
        .args(["-y", "-v", "error", "-i"])
        .arg(input)
        .args(["-c:v", "libx264", "-preset", "medium", "-b:v", &bitrate])
        .args(["-maxrate", &maxrate, "-bufsize", &bufsize])
        .args(["-pass", "2", "-passlogfile", &passlog_s])
        .args(["-c:a", "aac", "-b:a", &format!("{AUDIO_KBPS}k")])
        .args(["-movflags", "+faststart", "-f", "mp4"])
        .arg(output)
        .status()
        .await
        .context("could not run ffmpeg (is it on PATH?)")?;
    if !status.success() {
        bail!("ffmpeg pass 2 failed");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitrate_fits_budget() {
        // 10 MB for a 60 s clip: 10*8*1000/60 = ~1333 kbps total, minus margin and audio.
        let kbps = video_bitrate_kbps(10_000_000, 60.0).unwrap();
        assert!(kbps > 1000 && kbps < 1333, "got {kbps}");
    }

    #[test]
    fn too_small_target_is_rejected() {
        // 100 KB for a 600 s clip leaves almost nothing after audio.
        assert!(video_bitrate_kbps(100_000, 600.0).is_none());
    }

    #[test]
    fn bad_duration_is_rejected() {
        assert!(video_bitrate_kbps(1_000_000, 0.0).is_none());
        assert!(parse_duration("0.0").is_err());
        assert!(parse_duration("N/A").is_err());
        assert!((parse_duration("12.5\n").unwrap() - 12.5).abs() < 1e-9);
    }
}
