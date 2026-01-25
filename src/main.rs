//! mdenhance - TUI markdown analyzer and organizer.
//!
//! A terminal user interface for organizing markdown files with LLM-powered
//! analysis, tag suggestions, and file location recommendations.

use clap::Parser;
use std::path::PathBuf;

mod app;
mod config;
mod error;
mod input;
mod models;
mod services;
mod ui;

use app::App;
use config::Config;
use error::Result;

/// TUI markdown analyzer and organizer.
///
/// Browse markdown files, get LLM-powered suggestions for tags, titles,
/// descriptions, and file organization.
#[derive(Parser, Debug)]
#[command(name = "mdenhance")]
#[command(about = "TUI markdown analyzer and organizer")]
#[command(version)]
#[command(author)]
pub struct Args {
    /// Root directory to scan for markdown files.
    #[arg(default_value = ".")]
    pub path: PathBuf,

    /// Model to use for LLM inference (HuggingFace ID or local path).
    #[arg(short, long, default_value = "THUDM/glm-4-9b-chat")]
    pub model: String,

    /// Quantization level for model loading.
    #[arg(short, long, default_value = "q4k")]
    pub quantization: String,

    /// Compute device (auto, cpu, cuda, metal).
    #[arg(short, long, default_value = "auto")]
    pub device: String,

    /// Show hidden files and directories.
    #[arg(long, default_value = "false")]
    pub show_hidden: bool,

    /// Request timeout in seconds.
    #[arg(long, default_value = "120")]
    pub timeout: u64,

    /// Disable Unicode characters (use ASCII only).
    #[arg(long)]
    pub no_unicode: bool,

    /// Color theme (dark or light).
    #[arg(long, default_value = "dark")]
    pub theme: String,

    /// Path to custom config file.
    #[arg(long)]
    pub config: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    // Install color-eyre error handler for nice panic messages
    color_eyre::install()?;

    // Install panic hook BEFORE initializing terminal to ensure cleanup
    install_panic_hook();

    // Parse CLI arguments
    let args = Args::parse();

    // Load and merge configuration
    let mut config = if let Some(ref config_path) = args.config {
        Config::load_from_path(config_path)?
    } else {
        Config::load()?
    };
    config.merge_with_args(&args);

    // Resolve the root path
    let root_path = resolve_path(&args.path)?;

    // Validate the root path exists and is a directory
    if !root_path.exists() {
        return Err(error::AppError::FileNotFound(root_path).into());
    }
    if !root_path.is_dir() {
        return Err(error::AppError::InvalidArgument(format!(
            "Path is not a directory: {}",
            root_path.display()
        ))
        .into());
    }

    // Initialize and run the TUI application
    let terminal = ratatui::init();
    let result = App::new(root_path, config).run(terminal).await;
    ratatui::restore();

    result.map_err(Into::into)
}

/// Install a panic hook that restores the terminal before displaying panic info.
///
/// This ensures that even if the application panics, the terminal is left in a
/// usable state (cursor visible, normal mode, etc.).
fn install_panic_hook() {
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        // Restore terminal state before showing panic message
        // This ensures the terminal is usable even after a panic
        ratatui::restore();

        // Call the original panic hook to display the panic message
        original_hook(panic_info);
    }));
}

/// Resolve a path to an absolute path.
fn resolve_path(path: &PathBuf) -> Result<PathBuf> {
    if path.is_absolute() {
        Ok(path.clone())
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .map_err(|e| error::AppError::PathResolution(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_args_default_values() {
        let args = Args::parse_from(["mdenhance"]);
        assert_eq!(args.path, PathBuf::from("."));
        assert_eq!(args.model, "THUDM/glm-4-9b-chat");
        assert_eq!(args.quantization, "q4k");
        assert_eq!(args.device, "auto");
        assert!(!args.show_hidden);
        assert_eq!(args.timeout, 120);
        assert!(!args.no_unicode);
    }

    #[test]
    fn test_args_custom_path() {
        let args = Args::parse_from(["mdenhance", "/some/path"]);
        assert_eq!(args.path, PathBuf::from("/some/path"));
    }

    #[test]
    fn test_args_all_flags() {
        let args = Args::parse_from([
            "mdenhance",
            "/path",
            "--model",
            "custom-model",
            "--quantization",
            "q8",
            "--device",
            "cuda",
            "--show-hidden",
            "--timeout",
            "60",
            "--no-unicode",
        ]);
        assert_eq!(args.path, PathBuf::from("/path"));
        assert_eq!(args.model, "custom-model");
        assert_eq!(args.quantization, "q8");
        assert_eq!(args.device, "cuda");
        assert!(args.show_hidden);
        assert_eq!(args.timeout, 60);
        assert!(args.no_unicode);
    }
}
