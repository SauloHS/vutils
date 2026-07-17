/*
 * silence_detect.rs
 *
 * Copyright (c) 2026 Saulo Henrique.
 *
 * This program is free software; see the source code for copying conditions.
 * There is NO WARRANTY; not even for MERCHANTABILITY or FITNESS FOR A
 * PARTICULAR PURPOSE.
 *
 * Purpose:
 * Implements non-blocking, asynchronous media silence detection using FFmpeg streams
 * and tokenizes boundaries using optimized regular expressions.
 */

//! # Silence Detection Module
//!
//! This module provides capabilities to detect silent periods inside any audio or video file
//! supported by FFmpeg, computing both the exact silence intervals and the inverse sounding blocks.

use regex::Regex;
use serde::Serialize;
use std::path::Path;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

/// Represents a precise timing window inside a media asset timeline.
#[derive(Clone, Debug, Serialize)]
pub struct Interval {
    /// Start timestamp of the segment in seconds.
    pub start: f64,
    /// End timestamp of the segment in seconds.
    pub end: f64,
}

/// Structured API data layout returned upon completing media stream execution.
#[derive(Serialize, Debug)]
pub struct BackendResponse {
    /// Calculated or specified full stream boundary runtime in seconds.
    pub file_duration: f64,
    /// Vector enclosing all discovered active conversational/audio intervals.
    pub sound_segments: Vec<Interval>,
    /// Vector enclosing all discovered dead/silent intervals.
    pub silence_segments: Vec<Interval>,
}

/// Asynchronously parses a media asset file to map coordinates of active audio versus absolute silence.
///
/// # Parameters
///
/// * `file_path` - OS filesystem string reference locating the source audio or video clip.
/// * `noise_db` - Maximum noise amplitude threshold in decibels (dB) below which signals are classified as absolute silence (e.g., `-30`).
/// * `min_duration` - Minimum sustained length in seconds a silent pocket must last to trigger segmentation boundaries (e.g., `0.5`).
/// * `start_time` - Time in seconds to start the analysis (e.g, `0.0`)
/// * `end_time` - Time in seconds to end the analysis (e.g, `5.0`)
///
/// # Errors
///
/// Returns a standard dynamic trait error boxed wrapper if the child process fails to spawn,
/// if the system path cannot locate an active operational `ffmpeg` binary environment installation,
/// or if token matching pipes fracture ungracefully mid-stream.
///
/// # Examples
///
/// ```no_run
/// use vutils::analyze;
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>>{
///     let outcome = analyze("audio.wav", -30, 0.5, 0.0, 5.0).await;
///     assert!(outcome.is_ok());
///     Ok(())
/// }
/// ```
pub async fn analyze(
    file_path: &str,
    noise_db: i32,
    min_duration: f64,
    start_time: f64,
    end_time: f64,
) -> Result<BackendResponse, Box<dyn std::error::Error>> {
    if !Path::new(file_path).exists() {
        return Err(format!("Input file does not exist: {}", file_path).into());
    }
    let duration_to_analyze = end_time - start_time;
    let mut child = Command::new("ffmpeg")
        .args([
            "-loglevel",
            "info",
            "-ss",
            &start_time.to_string(),
            "-i",
            file_path,
            "-t",
            &duration_to_analyze.to_string(),
            "-af",
            &format!("silencedetect=noise={}dB:d={}", noise_db, min_duration),
            "-f",
            "null",
            "-",
        ])
        .stderr(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()?;

    let stderr = child
        .stderr
        .take()
        .ok_or("Failed to open FFmpeg stderr pipe handle")?;
    let mut reader = BufReader::new(stderr).lines();

    let re_start = Regex::new(r"silence_start:\s*([\d\.]+)")?;
    let re_end = Regex::new(r"silence_end:\s*([\d\.]+)")?;

    let mut silences = Vec::new();
    let mut current_start: Option<f64> = None;

    while let Some(line) = reader.next_line().await? {
        if let Some(captures) = re_start.captures(&line) {
            if let Ok(start_val) = captures[1].parse::<f64>() {
                current_start = Some(start_val + start_time);
            }
        } else if let Some(captures) = re_end.captures(&line)
            && let (Ok(end_val), Some(start_val)) = (captures[1].parse::<f64>(), current_start)
        {
            silences.push(Interval {
                start: start_val,
                end: end_val + start_time,
            });
            current_start = None;
        }
    }
    child.wait().await?;

    if let Some(start_val) = current_start {
        silences.push(Interval {
            start: start_val,
            end: end_time,
        });
    }

    let mut sounds = Vec::new();
    let mut time_pointer = start_time;

    for silence in &silences {
        if silence.start > time_pointer {
            sounds.push(Interval {
                start: time_pointer,
                end: silence.start,
            });
        }
        time_pointer = silence.end;
    }

    if time_pointer < end_time {
        sounds.push(Interval {
            start: time_pointer,
            end: end_time,
        });
    }

    Ok(BackendResponse {
        file_duration: duration_to_analyze,
        sound_segments: sounds,
        silence_segments: silences,
    })
}

// ---------------------------------------------------------------------------
// Claude's task:
//   - Fixed doctest at line 65: removed stray `?` operator that shadowed the
//     Result type, so `.is_ok()` compiles correctly.
// ---------------------------------------------------------------------------
