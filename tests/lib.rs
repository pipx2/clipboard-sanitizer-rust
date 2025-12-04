//! # Tests for Clipboard Sanitizer
//!
//! This file contains simple unit tests for the sanitizer logic in `lib.rs`.

use clipboard_sanitizer::sanitize;

#[test]
fn test_basic_whitespace() {
    let input = "Hello,\n  world!\t";
    let expected = "Hello, world!";
    assert_eq!(sanitize(input), expected);
}

#[test]
fn test_leading_trailing_whitespace() {
    let input = "   leading and trailing   ";
    let expected = "leading and trailing";
    assert_eq!(sanitize(input), expected);
}

#[test]
fn test_multiple_spaces() {
    let input = "multiple    spaces    here";
    let expected = "multiple spaces here";
    assert_eq!(sanitize(input), expected);
}

#[test]
fn test_empty_string() {
    let input = "";
    let expected = "";
    assert_eq!(sanitize(input), expected);
}

#[test]
fn test_only_whitespace() {
    let input = "   \n\t  ";
    let expected = "";
    assert_eq!(sanitize(input), expected);
}

