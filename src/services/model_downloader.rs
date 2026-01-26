//! Model download infrastructure for GGUF models.
//!
//! This module provides functionality to download GGUF model files from
//! HuggingFace repositories to the local cache.

use crate::error::{AppError, Result};
use crate::models::ModelInfo;
use std::path::PathBuf;

/// Get the default model cache directory.
pub fn cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("mdenhance")
        .join("models")
}

/// Ensure the cache directory exists.
pub fn ensure_cache_dir() -> Result<PathBuf> {
    let dir = cache_dir();
    if !dir.exists() {
        std::fs::create_dir_all(&dir)
            .map_err(|e| AppError::ModelDownload(format!("Failed to create cache dir: {}", e)))?;
    }
    Ok(dir)
}

/// Check if a model is already downloaded.
pub fn is_model_cached(model: &ModelInfo) -> bool {
    model.cache_path().exists()
}

/// Download progress callback type.
pub type ProgressCallback = Box<dyn Fn(u64, u64) + Send + Sync>;

/// Download a model from HuggingFace if not already cached.
///
/// Returns the path to the cached GGUF file.
#[cfg(feature = "real-llm")]
pub fn download_model(
    model: &ModelInfo,
    _progress_callback: Option<ProgressCallback>,
) -> Result<PathBuf> {
    use hf_hub::api::sync::Api;

    // Ensure cache directory exists
    let cache_dir = ensure_cache_dir()?;
    let model_path = cache_dir.join(&model.gguf_filename);

    // Return early if already cached
    if model_path.exists() {
        return Ok(model_path);
    }

    // Create HuggingFace API client
    let api = Api::new().map_err(|e| AppError::ModelDownload(format!("HF API error: {}", e)))?;

    // Get the repo
    let repo = api.model(model.gguf_repo.clone());

    // Download the file
    let downloaded_path = repo.get(&model.gguf_file_in_repo).map_err(|e| {
        let error_msg = e.to_string();
        if error_msg.contains("401") || error_msg.contains("403") {
            AppError::AuthRequired(model.id.clone())
        } else if error_msg.contains("404") {
            AppError::ModelDownload(format!("Model file not found: {}", model.gguf_file_in_repo))
        } else {
            AppError::ModelDownload(format!("Download failed: {}", e))
        }
    })?;

    // Copy to our cache directory with the standardized name
    std::fs::copy(&downloaded_path, &model_path)
        .map_err(|e| AppError::ModelDownload(format!("Failed to copy model to cache: {}", e)))?;

    Ok(model_path)
}

/// Download a model asynchronously.
#[cfg(feature = "real-llm")]
pub async fn download_model_async(
    model: &ModelInfo,
    progress_callback: Option<ProgressCallback>,
) -> Result<PathBuf> {
    let model = model.clone();
    tokio::task::spawn_blocking(move || download_model(&model, progress_callback))
        .await
        .map_err(|e| AppError::ModelDownload(format!("Download task failed: {}", e)))?
}

/// Mock download for testing.
#[cfg(feature = "mock-llm")]
pub fn download_model(
    model: &ModelInfo,
    _progress_callback: Option<ProgressCallback>,
) -> Result<PathBuf> {
    // In mock mode, just return the expected path without downloading
    Ok(model.cache_path())
}

/// Mock async download for testing.
#[cfg(feature = "mock-llm")]
pub async fn download_model_async(
    model: &ModelInfo,
    progress_callback: Option<ProgressCallback>,
) -> Result<PathBuf> {
    download_model(model, progress_callback)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_dir() {
        let dir = cache_dir();
        assert!(dir.to_string_lossy().contains("mdenhance"));
        assert!(dir.to_string_lossy().contains("models"));
    }

    #[test]
    #[ignore] // Requires write access to user cache dir, fails in nix sandbox
    fn test_ensure_cache_dir() {
        // This test may create the directory
        let result = ensure_cache_dir();
        assert!(result.is_ok());
    }
}
