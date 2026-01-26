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
mod logging;
mod models;
mod services;
mod ui;

use app::App;
use config::Config;
use error::Result;
use services::ModelRegistry;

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

    /// Model to use for LLM inference (model ID or display name).
    ///
    /// Accepts either a model ID (e.g., "qwen2.5-3b", "phi-3.5-mini")
    /// or a display name (e.g., "Qwen 2.5 3B"). This overrides the saved preference.
    #[arg(short, long)]
    pub model: Option<String>,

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

    /// List available models and exit.
    #[arg(long)]
    pub list_models: bool,

    /// Enable verbose debug logging (shows LLM prompts and responses).
    #[arg(short, long)]
    pub verbose: bool,
}

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    // Install color-eyre error handler for nice panic messages
    color_eyre::install()?;

    // Parse CLI arguments
    let args = Args::parse();

    // Handle --list-models flag
    if args.list_models {
        print_available_models();
        return Ok(());
    }

    // Initialize logging (file-based in verbose mode to avoid TUI corruption)
    // Keep the guard alive for the duration of the program
    let _log_guard = logging::init(args.verbose);

    // Install panic hook BEFORE initializing terminal to ensure cleanup
    install_panic_hook();

    // Load and merge configuration
    let mut config = if let Some(ref config_path) = args.config {
        Config::load_from_path(config_path)?
    } else {
        Config::load()?
    };
    config.merge_with_args(&args);

    // Resolve CLI model argument (if provided)
    // Resolution order: CLI arg > config file > default
    if let Some(ref cli_model) = args.model {
        match resolve_model(cli_model) {
            Ok(model_id) => {
                config.selected_model = model_id;
            }
            Err(err_msg) => {
                eprintln!("{}", err_msg);
                eprintln!();
                print_available_models();
                std::process::exit(1);
            }
        }
    }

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

/// Print the list of available models to stdout.
fn print_available_models() {
    let registry = ModelRegistry::default();
    let models = registry.all();

    println!("Available models:");
    println!();

    for model in models {
        let default_marker = if model.is_default { " (default)" } else { "" };
        let auth_marker = if model.requires_auth { " [auth]" } else { "" };

        println!(
            "  {} ({}){}{}",
            model.display_name, model.parameters, default_marker, auth_marker
        );
        println!("    ID: {}", model.id);
        println!("    {}", model.description);
        println!(
            "    RAM: {}GB min | VRAM: {}GB min",
            model.min_ram_gb, model.min_vram_gb
        );
        println!();
    }

    println!("Usage: mdenhance --model \"Qwen 2.5 3B\" /path");
    println!("   or: mdenhance --model qwen2.5-3b /path");
}

/// Resolve a model string to a model ID.
///
/// Tries ID first, then display name lookup.
/// Returns Ok(model_id) on success, or Err(error_message) if not found.
fn resolve_model(model_str: &str) -> std::result::Result<String, String> {
    let registry = ModelRegistry::default();

    // First, try to find by ID
    if registry.find(model_str).is_some() {
        return Ok(model_str.to_string());
    }

    // Then, try to find by display name
    if let Some(model) = registry.find_by_name(model_str) {
        return Ok(model.id.clone());
    }

    // Not found - return error
    Err(format!("Error: Unknown model '{}'", model_str))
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
        assert!(args.model.is_none()); // Model now defaults to None (uses config)
        assert_eq!(args.quantization, "q4k");
        assert_eq!(args.device, "auto");
        assert!(!args.show_hidden);
        assert_eq!(args.timeout, 120);
        assert!(!args.no_unicode);
        assert!(!args.list_models);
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
        assert_eq!(args.model, Some("custom-model".to_string()));
        assert_eq!(args.quantization, "q8");
        assert_eq!(args.device, "cuda");
        assert!(args.show_hidden);
        assert_eq!(args.timeout, 60);
        assert!(args.no_unicode);
    }

    #[test]
    fn test_args_list_models() {
        let args = Args::parse_from(["mdenhance", "--list-models"]);
        assert!(args.list_models);
    }

    #[test]
    fn test_resolve_model_by_id() {
        let result = resolve_model("qwen2.5-3b");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "qwen2.5-3b");
    }

    #[test]
    fn test_resolve_model_by_name() {
        let result = resolve_model("Qwen 2.5 3B");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "qwen2.5-3b");
    }

    #[test]
    fn test_resolve_model_invalid() {
        let result = resolve_model("nonexistent-model");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Unknown model"));
    }
}
