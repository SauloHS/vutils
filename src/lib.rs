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
 * Root module of the `edit` crate. Exposes high-performance video and audio
 * automation utilities such as silence detection.
 */

//! # Edit Crate
//!
//! `edit` is a high-performance, open-source backend library designed for 
//! video and audio editing automation. It leverages FFmpeg under the hood 
//! to perform complex media analysis and returns structured, developer-friendly data structures.

pub mod silence_detect;

pub use silence_detect::{analyze, Interval, BackendResponse};