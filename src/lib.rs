//! mdenhance library - core functionality for the TUI markdown analyzer.
//!
//! This module exposes the public API for testing and potential library usage.
//! The main binary crate uses these components through `mod` declarations.

// Re-export modules for library usage
pub mod error;
pub mod models;
pub mod services;
pub mod ui;
