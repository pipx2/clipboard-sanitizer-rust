//! # Clipboard Sanitizer Library
//!
//! This module provides reusable functions for sanitizing text from the clipboard.
//! It can be used in other Rust projects or tested independently.

use regex::Regex;

/// Sanitize a string by collapsing all whitespace (spaces, tabs, newlines, etc.)
/// into a single space and trimming leading/trailing whitespace.
///
/// # Arguments
///
/// * `input` - The text to sanitize.
///
/// # Returns
///
/// A `String` containing the sanitized text.
///
/// # Example
///
/// ```
/// let text = "Hello,\n  world!\t";
/// let clean = clipboard_sanitizer::sanitize(text);
/// assert_eq!(clean, "Hello, world!");
/// ```
pub fn sanitize(input: &str) -> String {
    // Compile regex to match one or more whitespace characters
    let re = Regex::new(r"\s+").expect("failed to compile regex");

    // Replace all runs of whitespace with a single space, then trim ends
    re.replace_all(input, " ").trim().to_string()
}

