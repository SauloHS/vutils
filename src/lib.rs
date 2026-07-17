/*
 * lib.rs
 *
 * Copyright (c) 2026 Saulo Henrique.
 *
 * This program is free software; see the source code for copying conditions.
 * There is NO WARRANTY; not even for MERCHANTABILITY or FITNESS FOR A
 * PARTICULAR PURPOSE.
 *
 * Purpose:
 * Root module of the `vutils` crate. Exposes high-performance video and audio
 * automation utilities such as silence detection.
 */

//! # Vutils Crate
//!
//! `vutils` is a high-performance, open-source backend library designed for
//! video and audio editing automation. It leverages FFmpeg under the hood
//! to perform complex media analysis and returns structured, developer-friendly data structures.

pub mod silence_detect;
pub mod utils;
pub use silence_detect::{BackendResponse, Interval, analyze};
pub use utils::{average_decibels, file_duration};
