//! # Clipboard Sanitizer CLI
//!
//! This is the executable entry point. It reads text from the clipboard,
//! sanitizes it using the library, and writes the sanitized text back.

use clipboard_sanitizer::sanitize;
use arboard::Clipboard;
use std::process;


fn main() {
    // Try to open the system clipboard
    let mut clipboard = match Clipboard::new() {
        Ok(cb) => cb,  // Successfully accessed clipboard
        Err(e) => {
            // Print error and exit if clipboard cannot be accessed
            eprintln!("Failed to open clipboard: {}", e);
            process::exit(1);
        }
    };

    // Try to get/read text from the clipboard
    let original = match clipboard.get_text() {
        Ok(text) => text, // Successfully read text
        Err(e) => {
            // Print error and exit if clipboard does not contain text
            eprintln!("Failed to read clipboard text: {}", e);
            process::exit(1);
        }
    };

    // Sanitize the clipboard content
    let cleaned = sanitize(&original);

    // If the sanitized text is identical to the original, do nothing
    if cleaned == original {
        println!("Clipboard already clean. No changes made.");
        return;
    }

    // Attempt to write the sanitized text back to the clipboard
    if let Err(e) = clipboard.set_text(cleaned.clone()) {
        eprintln!("Failed to write to clipboard: {}", e);
        process::exit(1)
    }

    // Print the sanitized text for confirmation
    println!("Sanitized clipboard:");
    println!("{}", cleaned);
}
