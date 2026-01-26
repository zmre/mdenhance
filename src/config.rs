//! Configuration loading and management.
//!
//! Supports loading configuration from:
//! 1. ~/.config/mdenhance/config.toml (file)
//! 2. Command-line arguments (override file settings)

use crate::error::{AppError, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Default model ID constant (Qwen 2.5 3B - best quality/size ratio, no auth required).
pub const DEFAULT_MODEL_ID: &str = "qwen2.5-3b";

/// Application configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Model to use for LLM inference (HuggingFace ID or local path).
    /// Deprecated: Use selected_model instead.
    pub model: String,

    /// Selected model ID from the curated model list.
    pub selected_model: String,

    /// Quantization level for model loading.
    pub quantization: String,

    /// Compute device (auto, cpu, cuda, metal).
    pub device: String,

    /// Show hidden files and directories.
    pub show_hidden: bool,

    /// Request timeout in seconds.
    pub timeout: u64,

    /// Disable Unicode characters (use ASCII only).
    pub no_unicode: bool,

    /// Default root directory.
    pub default_path: Option<PathBuf>,

    /// Theme variant (dark or light).
    pub theme: String,

    /// Enable verbose debug logging.
    #[serde(default)]
    pub verbose: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            model: DEFAULT_MODEL_ID.to_string(),
            selected_model: DEFAULT_MODEL_ID.to_string(),
            quantization: "q4k".to_string(),
            device: "auto".to_string(),
            show_hidden: false,
            timeout: 120,
            no_unicode: false,
            default_path: None,
            theme: "dark".to_string(),
            verbose: false,
        }
    }
}

impl Config {
    /// Load configuration from the default config file location.
    ///
    /// Returns default config if file doesn't exist.
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path()?;

        if config_path.exists() {
            Self::load_from_path(&config_path)
        } else {
            Ok(Self::default())
        }
    }

    /// Load configuration from a specific path.
    pub fn load_from_path(path: &PathBuf) -> Result<Self> {
        let content =
            std::fs::read_to_string(path).map_err(|e| AppError::file_read(path.clone(), e))?;

        toml::from_str(&content)
            .map_err(|e| AppError::Config(format!("Failed to parse config: {}", e)))
    }

    /// Get the default config file path.
    ///
    /// Returns ~/.config/mdenhance/config.toml
    pub fn config_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| AppError::Config("Could not determine config directory".to_string()))?;

        Ok(config_dir.join("mdenhance").join("config.toml"))
    }

    /// Create a default config file if it doesn't exist.
    #[allow(dead_code)]
    pub fn create_default_if_missing() -> Result<()> {
        let config_path = Self::config_path()?;

        if !config_path.exists() {
            if let Some(parent) = config_path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| AppError::file_write(parent.to_path_buf(), e))?;
            }

            let default_config = Self::default();
            let content = toml::to_string_pretty(&default_config)
                .map_err(|e| AppError::Config(format!("Failed to serialize config: {}", e)))?;

            std::fs::write(&config_path, content)
                .map_err(|e| AppError::file_write(config_path.clone(), e))?;
        }

        Ok(())
    }

    /// Merge command-line arguments into config (CLI takes precedence).
    pub fn merge_with_args(&mut self, args: &crate::Args) {
        // CLI arguments override config file values
        // model is deprecated, only update if CLI provided one (for backward compatibility)
        if let Some(ref model) = args.model {
            self.model = model.clone();
        }
        self.quantization = args.quantization.clone();
        self.device = args.device.clone();
        self.show_hidden = args.show_hidden;
        self.timeout = args.timeout;
        self.no_unicode = args.no_unicode;
        self.theme = args.theme.clone();
        self.verbose = args.verbose;
        // Note: selected_model is handled separately via --model flag resolution in main.rs
    }

    /// Save the configuration to the default config file.
    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_path()?;

        // Create parent directory if it doesn't exist
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| AppError::file_write(parent.to_path_buf(), e))?;
        }

        let content = toml::to_string_pretty(self)
            .map_err(|e| AppError::Config(format!("Failed to serialize config: {}", e)))?;

        std::fs::write(&config_path, content)
            .map_err(|e| AppError::file_write(config_path.clone(), e))?;

        Ok(())
    }

    /// Update the selected model and save to config file.
    pub fn set_selected_model(&mut self, model_id: &str) -> Result<()> {
        self.selected_model = model_id.to_string();
        self.save()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.model, DEFAULT_MODEL_ID);
        assert_eq!(config.selected_model, DEFAULT_MODEL_ID);
        assert_eq!(config.quantization, "q4k");
        assert_eq!(config.device, "auto");
        assert!(!config.show_hidden);
        assert_eq!(config.timeout, 120);
        assert!(!config.no_unicode);
    }

    #[test]
    fn test_config_serialization() {
        let config = Config::default();
        let toml_str = toml::to_string_pretty(&config).unwrap();
        let parsed: Config = toml::from_str(&toml_str).unwrap();
        assert_eq!(config.model, parsed.model);
        assert_eq!(config.selected_model, parsed.selected_model);
    }

    #[test]
    fn test_default_model_id() {
        assert_eq!(DEFAULT_MODEL_ID, "qwen2.5-3b");
    }
}
