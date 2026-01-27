//! Application error types using thiserror.
//!
//! Follows IronCore error handling patterns with structured error variants
//! and proper source error chaining.

use std::path::PathBuf;
use thiserror::Error;

/// Application-level error type covering all failure modes.
#[derive(Debug, Error)]
#[allow(dead_code)]
pub enum AppError {
    /// Failed to read a file from disk.
    #[error("Failed to read file: {path}")]
    FileRead {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    /// Failed to write a file to disk.
    #[error("Failed to write file: {path}")]
    FileWrite {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    /// Failed to parse YAML frontmatter.
    #[error("Invalid frontmatter in {path}: {reason}")]
    FrontmatterParse { path: PathBuf, reason: String },

    /// Failed to serialize frontmatter to YAML.
    #[error("Failed to serialize frontmatter: {0}")]
    FrontmatterSerialize(String),

    /// LLM inference failed.
    #[error("LLM inference failed: {0}")]
    LlmInference(String),

    /// LLM model loading failed.
    #[error("Failed to load LLM model: {0}")]
    LlmModelLoad(String),

    /// File move operation failed.
    #[error("File move failed: {0}")]
    FileMove(String),

    /// Configuration error.
    #[error("Configuration error: {0}")]
    Config(String),

    /// Directory scanning error.
    #[error("Failed to scan directory: {path}")]
    DirectoryScan {
        path: PathBuf,
        #[source]
        source: walkdir::Error,
    },

    /// Terminal I/O error.
    #[error("Terminal I/O error: {0}")]
    Terminal(#[from] std::io::Error),

    /// Path resolution error.
    #[error("Failed to resolve path: {0}")]
    PathResolution(String),

    /// Invalid argument provided.
    #[error("Invalid argument: {0}")]
    InvalidArgument(String),

    /// File not found.
    #[error("File not found: {0}")]
    FileNotFound(PathBuf),

    /// Permission denied.
    #[error("Permission denied: {0}")]
    PermissionDenied(PathBuf),

    /// Markdown parsing error.
    #[error("Failed to parse markdown in {path}: {reason}")]
    MarkdownParse { path: PathBuf, reason: String },

    /// Reference update error.
    #[error("Failed to update reference in {path}: {reason}")]
    ReferenceUpdate { path: PathBuf, reason: String },

    /// Model download failed.
    #[error("Failed to download model: {0}")]
    ModelDownload(String),

    /// Model initialization failed.
    #[error("Failed to initialize model: {0}")]
    ModelInit(String),

    /// Invalid model ID.
    #[error("Unknown model: {0}")]
    UnknownModel(String),

    /// Insufficient memory for model.
    #[error(
        "Insufficient memory for model {model}: requires {required_gb}GB, available {available_gb}GB"
    )]
    InsufficientMemory {
        model: String,
        required_gb: u32,
        available_gb: u32,
    },

    /// HuggingFace authentication required.
    #[error("Model {0} requires HuggingFace authentication. Set HF_TOKEN environment variable.")]
    AuthRequired(String),

    /// Background task was cancelled.
    #[error("Task cancelled: {0}")]
    TaskCancelled(String),

    /// Background task timed out.
    #[error("Task timed out after {0} seconds")]
    TaskTimeout(u64),

    /// Duplicate item (e.g., adding existing tag).
    #[error("Duplicate item: {0}")]
    DuplicateItem(String),
}

/// Result type alias using AppError.
pub type Result<T> = std::result::Result<T, AppError>;

#[allow(dead_code)]
impl AppError {
    /// Create a file read error with source.
    pub fn file_read(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::FileRead {
            path: path.into(),
            source,
        }
    }

    /// Create a file write error with source.
    pub fn file_write(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::FileWrite {
            path: path.into(),
            source,
        }
    }

    /// Create a frontmatter parse error.
    pub fn frontmatter_parse(path: impl Into<PathBuf>, reason: impl Into<String>) -> Self {
        Self::FrontmatterParse {
            path: path.into(),
            reason: reason.into(),
        }
    }

    /// Create a directory scan error.
    pub fn directory_scan(path: impl Into<PathBuf>, source: walkdir::Error) -> Self {
        Self::DirectoryScan {
            path: path.into(),
            source,
        }
    }

    /// Create a markdown parse error.
    pub fn markdown_parse(path: impl Into<PathBuf>, reason: impl Into<String>) -> Self {
        Self::MarkdownParse {
            path: path.into(),
            reason: reason.into(),
        }
    }

    /// Create a reference update error.
    pub fn reference_update(path: impl Into<PathBuf>, reason: impl Into<String>) -> Self {
        Self::ReferenceUpdate {
            path: path.into(),
            reason: reason.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = AppError::FileNotFound(PathBuf::from("/test/file.md"));
        assert_eq!(err.to_string(), "File not found: /test/file.md");
    }

    #[test]
    fn test_frontmatter_parse_error() {
        let err = AppError::frontmatter_parse("/test/file.md", "invalid YAML");
        assert!(err.to_string().contains("Invalid frontmatter"));
        assert!(err.to_string().contains("/test/file.md"));
    }

    #[test]
    fn test_config_error() {
        let err = AppError::Config("missing field".to_string());
        assert_eq!(err.to_string(), "Configuration error: missing field");
    }
}
