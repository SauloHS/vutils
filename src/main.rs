/*
 * main.rs
 *
 * Copyright (c) 2026 Saulo Henrique.
 *
 * This program is free software; see the source code for copying conditions.
 * There is NO WARRANTY; not even for MERCHANTABILITY or FITNESS FOR A
 * PARTICULAR PURPOSE.
 *
 * Purpose:
 * Provides implementations for future Electron integration.
 */


use tokio::process::Command;
use std::process::Stdio;
use tokio::io::{BufReader, AsyncBufReadExt};
use regex::Regex;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    //tokio command call
    let mut child = Command::new("ffmpeg")
        .args(&[
            "-loglevel", "info",
            "-i", "audio_teste.wav",
            "-af", "silencedetect=noise=-30dB:d=0.5",
            "-f", "null",
            "-",
        ])
        .stderr(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()?;

    let stderr = child.stderr.take().ok_or("Failed to open FFmpeg stderr")?;
    let mut reader = BufReader::new(stderr).lines(); // tokio bufreader

    //regex thing
    let re_start = Regex::new(r"silence_start:\s*([\d\.]+)")?;
    let re_end = Regex::new(r"silence_end:\s*([\d\.]+)")?;

    let mut current_start: Option<f64> = None;

    // trying to get the start or end of the silence
    while let Some(line) = reader.next_line().await? {
        if let Some(captures) = re_start.captures(&line) {
            if let Ok(start_val) = captures[1].parse::<f64>() {
                current_start = Some(start_val);
                println!("[Detected] Silence started at: {:.2}s", start_val);
            }
        }
        // silence end
        else if let Some(captures) = re_end.captures(&line) {
            if let Ok(end_val) = captures[1].parse::<f64>() {
                if let Some(start_val) = current_start {
                    let duration = end_val - start_val;
                    println!("[Detected] Silence finished at: {:.2}s (Duration: {:.2}s)", end_val, duration);
                    current_start = None;
                }
            }
        }
    }
    child.wait().await?;
    println!("Finished");

    Ok(())
}