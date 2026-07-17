/*
 * utils_tests.rs
 *
 * Copyright (c) 2026 Saulo Henrique.
 *
 * This program is free software; see the source code for copying conditions.
 * There is NO WARRANTY; not even for MERCHANTABILITY or FITNESS FOR A
 * PARTICULAR PURPOSE.
 *
 * Purpose:
 * Integration tests for the `vutils` utility functions
 * against real and nonexistent audio assets.
 */

use std::fs;
use std::path::PathBuf;
use vutils::{average_decibels, file_duration};

/// Helper: find the first language subdirectory under tests/
fn get_test_assets_dir() -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("tests");

    let entries = fs::read_dir(&path)
        .expect("Failed to read tests directory")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect::<Vec<_>>();

    entries.into_iter().next().unwrap_or(path)
}

/// Helper: build the full path to a named test asset
fn asset_path(filename: &str) -> String {
    let mut path = get_test_assets_dir();
    path.push(filename);
    path.to_str().expect("Valid UTF-8 path").to_string()
}

// ---------------------------------------------------------------------------
// file_duration tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_file_duration_valid_file() {
    let path = asset_path("test_audio_01.wav");
    let result = file_duration(&path).await;

    assert!(
        result.is_ok(),
        "file_duration should succeed on an existing file"
    );

    let duration = result.unwrap();
    assert!(
        duration > 0.0,
        "file_duration should return a positive value, got {duration}"
    );
}

#[tokio::test]
async fn test_file_duration_nonexistent_file() {
    let result = file_duration("nonexistent_audio_file.wav").await;

    assert!(
        result.is_err(),
        "file_duration should fail on a missing file"
    );
    let error_msg = result.unwrap_err().to_string();
    assert!(
        error_msg.to_lowercase().contains("does not exist"),
        "Error should mention 'does not exist', got: {error_msg}"
    );
}

// ---------------------------------------------------------------------------
// average_decibels tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_average_decibels_valid_file() {
    let path = asset_path("test_audio_01.wav");
    let result = average_decibels(&path).await;

    assert!(
        result.is_ok(),
        "average_decibels should succeed on an existing audio file"
    );

    let avg_db = result.unwrap();
    // The generated test files have silent gaps, so the average volume
    // should be a valid finite f64 — well below 0 dBFS.
    assert!(
        avg_db.is_finite(),
        "average_decibels should return a finite number, got {avg_db}"
    );
    assert!(
        avg_db <= 0.0,
        "Average dB should be <= 0.0 (silence is -inf / very low), got {avg_db}"
    );
}

#[tokio::test]
async fn test_average_decibels_nonexistent_file() {
    let result = average_decibels("nonexistent_audio_file.wav").await;

    assert!(
        result.is_err(),
        "average_decibels should fail on a missing file"
    );
    let error_msg = result.unwrap_err().to_string();
    assert!(
        error_msg.to_lowercase().contains("does not exist"),
        "Error should mention 'does not exist', got: {error_msg}"
    );
}

// ---------------------------------------------------------------------------
// Claude's task:
//   - Created this file with integration tests for file_duration and
//     average_decibels (valid file + nonexistent file paths).
// ---------------------------------------------------------------------------
