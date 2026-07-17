/*
 * silence_tests.rs
 *
 * Copyright (c) 2026 Saulo Henrique.
 *
 * This program is free software; see the source code for copying conditions.
 * There is NO WARRANTY; not even for MERCHANTABILITY or FITNESS FOR A
 * PARTICULAR PURPOSE.
 *
 * Purpose:
 * Integration tests for the `vutils` crate, validating silence detection
 * pipelines against dynamically generated WAV assets.
 */

use std::fs;
use std::path::PathBuf;
use vutils::analyze;

/// Helper function to locate the generated language folder inside `tests/`
fn get_test_assets_dir() -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("tests");

    // Read the directories inside tests/ to find our language folder (e.g., pt_br or en_us)
    let entries = fs::read_dir(&path)
        .expect("Failed to read tests directory")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect::<Vec<_>>();

    // Return the first language directory found, or fallback to the root tests dir
    entries.into_iter().next().unwrap_or(path)
}

/// Integration test that validates the silence detection algorithm
/// against all 15 generated audio files in the target environment directory.
#[tokio::test]
async fn test_analyze_on_generated_assets() {
    let assets_dir = get_test_assets_dir();
    println!("Scanning test assets inside: {:?}", assets_dir);

    // Read all files inside the language directory
    let mut dir_entries = fs::read_dir(assets_dir)
        .expect("Failed to open language assets directory")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().map_or(false, |ext| ext == "wav"))
        .collect::<Vec<_>>();

    // Sort files to guarantee sequential execution (test_audio_01, 02...)
    dir_entries.sort();

    // Ensure we actually have files to test
    assert!(
        !dir_entries.is_empty(),
        "No generated test WAV files found! Run your PowerShell script first."
    );

    // Iterate and test every single file found
    for file_path in dir_entries {
        let path_str = file_path.to_str().expect("Valid path string");

        let result = analyze(path_str, -30, 0.5, 0.0, 10.0).await;

        // Structural Assertions
        assert!(
            result.is_ok(),
            "Analysis pipeline fractured unexpectedly for file: {}",
            path_str
        );

        let data = result.unwrap();

        // The script generates audio with intermittent silence,
        // so we expect to find segments of both sound and silence!
        assert!(
            !data.sound_segments.is_empty(),
            "Failed to catch sound segments in asset: {}",
            path_str
        );
        assert!(
            !data.silence_segments.is_empty(),
            "Failed to catch silence segments in asset: {}",
            path_str
        );

        // Basic boundary verification
        assert_eq!(data.file_duration, 10.0);
    }

    let result = analyze("notafile.mp3", -30, 0.5, 0.0, 10.0).await;
    assert!(result.is_err());
    let error_message = result.unwrap_err().to_string();
    assert!(error_message.contains("Input file does not exist"));
}
