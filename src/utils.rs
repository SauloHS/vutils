/*
 * utils.rs
 *
 * Copyright (c) 2026 Saulo Henrique.
 *
 * This program is free software; see the source code for copying conditions.
 * There is NO WARRANTY; not even for MERCHANTABILITY or FITNESS FOR A
 * PARTICULAR PURPOSE.
 *
 * Purpose:
 * Provide utilities for vutils crate.
 */

use regex::Regex;
use std::path::Path;
use std::process::Stdio;
use tokio::process::Command;

/// Return the file duration of a given file in seconds, or return a message
/// if given file does not exist.
///
/// # Parameters:
/// `file_path` - OS filesystem string reference locating the source audio or video clip.
///
/// # Example:
/// ```no_run
/// use vutils::file_duration;
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let duration = file_duration("myfile.wav").await?;
///     println!("File duration: {duration}");
///     Ok(())
/// }
/// ```
pub async fn file_duration(file_path: &str) -> Result<f64, Box<dyn std::error::Error>> {
    if !Path::new(&file_path).exists() {
        return Err("Input file does not exist.".into());
    }
    // tokio ffprobe async call
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            file_path,
        ])
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .output()
        .await?;

    let stdout_str = String::from_utf8(output.stdout)?;
    let duration: f64 = stdout_str.trim().parse()?;
    Ok(duration)
}

/// Return the average volume (mean dB) of a given audio file, or return an error
/// if the measurement cannot be determined.
///
/// Uses FFmpeg's `volumedetect` filter to parse the `mean_volume` value from
/// the analysis stderr output.
///
/// # Parameters:
/// `file_path` - OS filesystem string reference locating the source audio file.
///
/// # Errors:
/// Returns an error if the file does not exist, if the file is not a valid audio
/// stream, or if FFmpeg could not determine the mean volume.
///
/// # Example:
/// ```no_run
/// use vutils::average_decibels;
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let avg_db = average_decibels("myfile.wav").await?;
///     println!("Average volume: {avg_db} dB");
///     Ok(())
/// }
/// ```
pub async fn average_decibels(file_path: &str) -> Result<f64, Box<dyn std::error::Error>> {
    if !Path::new(file_path).exists() {
        return Err("Input file does not exist.".into());
    }

    let output = Command::new("ffmpeg")
        .args(["-i", file_path, "-af", "volumedetect", "-f", "null", "-"])
        .stderr(Stdio::piped())
        .stdout(Stdio::null())
        .output()
        .await?;

    let stderr_str = String::from_utf8_lossy(&output.stderr);

    let re_mean = Regex::new(r"mean_volume:\s*([\d\.-]+)")?;
    if let Some(captures) = re_mean.captures(&stderr_str) {
        if let Ok(mean_val) = captures[1].parse::<f64>() {
            return Ok(mean_val);
        }
    }

    Err("Could not find mean_volume. Is the file valid?".into())
}
