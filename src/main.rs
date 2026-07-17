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
 * Provides a Command Line Interface (CLI) harness to test the `edit` library
 * and outputs structured JSON data suitable for Tauri or Electron integration.
 */

use edit::analyze;

/// Entry point for the CLI test harness.
/// Resolves silence and audio segments for a target media file and prints a JSON payload.
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("--- Testing 'edit' Library Module ---");

    // Execute the analysis on the test file
    let response = analyze("tests/pt_br/test_audio_01.wav", -30, 0.5, 9.98).await?;

    // Serialize the structured response into an elegant JSON string
    let json_output = serde_json::to_string_pretty(&response)?;
    println!("{}", json_output);

    Ok(())
}
