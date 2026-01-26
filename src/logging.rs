//! Logging infrastructure for mdenhance.
//!
//! Provides tracing-based logging that works well with TUI applications.
//! In verbose mode, logs are written to a file to avoid interfering with the UI.

use std::path::PathBuf;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

/// Initialize the logging system.
///
/// When verbose is true, logs are written to ~/.cache/mdenhance/debug.log
/// When verbose is false, logging is disabled to avoid interfering with TUI.
///
/// Returns a guard that must be kept alive for the duration of the program
/// to ensure logs are flushed.
pub fn init(verbose: bool) -> Option<WorkerGuard> {
    if verbose {
        // Create log directory
        let log_dir = log_directory();
        if let Err(e) = std::fs::create_dir_all(&log_dir) {
            eprintln!("Warning: Could not create log directory: {}", e);
            return None;
        }

        // Create file appender
        let file_appender = tracing_appender::rolling::never(&log_dir, "debug.log");
        let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

        // Set up subscriber with file output
        let subscriber = tracing_subscriber::registry()
            .with(EnvFilter::new("mdenhance=debug,llama_cpp_2=debug"))
            .with(
                fmt::layer()
                    .with_writer(non_blocking)
                    .with_ansi(false)
                    .with_target(true)
                    .with_thread_ids(true)
                    .with_file(true)
                    .with_line_number(true),
            );

        if tracing::subscriber::set_global_default(subscriber).is_err() {
            // Subscriber already set, that's fine
        }

        Some(guard)
    } else {
        // In non-verbose mode, set up a no-op subscriber
        let subscriber = tracing_subscriber::registry()
            .with(EnvFilter::new("off"));

        if tracing::subscriber::set_global_default(subscriber).is_err() {
            // Subscriber already set, that's fine
        }

        None
    }
}

/// Get the log directory path.
pub fn log_directory() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("mdenhance")
}

/// Get the log file path.
#[allow(dead_code)] // Useful for debugging, may be used by users
pub fn log_file_path() -> PathBuf {
    log_directory().join("debug.log")
}
