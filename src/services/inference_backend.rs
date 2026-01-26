//! Inference backend trait for LLM abstraction.
//!
//! This module defines the `InferenceBackend` trait that abstracts over
//! different LLM inference implementations (llama.cpp, etc.).

use crate::error::Result;
use crate::models::ComputeDevice;
use async_trait::async_trait;
use std::path::Path;

/// Configuration for loading a model.
#[derive(Debug, Clone)]
pub struct ModelConfig {
    /// Path to the GGUF model file.
    pub model_path: std::path::PathBuf,

    /// Number of GPU layers to offload (-1 for all).
    pub n_gpu_layers: i32,

    /// Context size (number of tokens).
    pub context_size: u32,

    /// Compute device to use.
    pub compute_device: ComputeDevice,

    /// Enable verbose logging.
    pub verbose: bool,
}

impl Default for ModelConfig {
    fn default() -> Self {
        Self {
            model_path: std::path::PathBuf::new(),
            n_gpu_layers: -1, // Use all layers on GPU
            context_size: 4096,
            compute_device: ComputeDevice::default(),
            verbose: false,
        }
    }
}

impl ModelConfig {
    /// Create a new ModelConfig with the given model path.
    pub fn new(model_path: impl Into<std::path::PathBuf>) -> Self {
        Self {
            model_path: model_path.into(),
            ..Default::default()
        }
    }

    /// Set the number of GPU layers.
    pub fn with_gpu_layers(mut self, n_gpu_layers: i32) -> Self {
        self.n_gpu_layers = n_gpu_layers;
        self
    }

    /// Set the context size.
    pub fn with_context_size(mut self, context_size: u32) -> Self {
        self.context_size = context_size;
        self
    }

    /// Set the compute device.
    pub fn with_compute_device(mut self, device: ComputeDevice) -> Self {
        self.compute_device = device;
        self
    }

    /// Enable verbose logging.
    pub fn with_verbose(mut self, verbose: bool) -> Self {
        self.verbose = verbose;
        self
    }
}

/// Generation parameters for inference.
#[derive(Debug, Clone)]
pub struct GenerationParams {
    /// Maximum number of tokens to generate.
    pub max_tokens: usize,

    /// Temperature for sampling (0.0 = greedy, higher = more random).
    pub temperature: f32,

    /// Top-p (nucleus) sampling threshold.
    pub top_p: f32,

    /// Stop sequences.
    pub stop_sequences: Vec<String>,
}

impl Default for GenerationParams {
    fn default() -> Self {
        Self {
            max_tokens: 512,
            temperature: 0.7,
            top_p: 0.9,
            stop_sequences: vec![],
        }
    }
}

/// Trait for LLM inference backends.
///
/// This trait abstracts over different inference implementations,
/// allowing the application to swap backends without changing the core logic.
#[async_trait]
pub trait InferenceBackend: Send + Sync {
    /// Load a model from the given path.
    ///
    /// # Arguments
    /// * `model_path` - Path to the GGUF model file
    /// * `config` - Model configuration
    ///
    /// # Errors
    /// Returns an error if the model fails to load.
    async fn load_model(&mut self, model_path: &Path, config: &ModelConfig) -> Result<()>;

    /// Generate a response given system and user prompts.
    ///
    /// # Arguments
    /// * `system_prompt` - The system prompt setting context/behavior
    /// * `user_prompt` - The user's message/query
    /// * `params` - Generation parameters
    ///
    /// # Errors
    /// Returns an error if generation fails.
    async fn generate(
        &self,
        system_prompt: &str,
        user_prompt: &str,
        params: &GenerationParams,
    ) -> Result<String>;

    /// Check if a model is currently loaded.
    fn is_loaded(&self) -> bool;

    /// Unload the current model to free resources.
    fn unload(&mut self);

    /// Get the name of this backend.
    fn backend_name(&self) -> &'static str;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_config_default() {
        let config = ModelConfig::default();
        assert_eq!(config.n_gpu_layers, -1);
        assert_eq!(config.context_size, 4096);
    }

    #[test]
    fn test_model_config_builder() {
        let config = ModelConfig::new("/path/to/model.gguf")
            .with_gpu_layers(32)
            .with_context_size(8192)
            .with_verbose(true);

        assert_eq!(config.model_path.to_str().unwrap(), "/path/to/model.gguf");
        assert_eq!(config.n_gpu_layers, 32);
        assert_eq!(config.context_size, 8192);
        assert!(config.verbose);
    }

    #[test]
    fn test_generation_params_default() {
        let params = GenerationParams::default();
        assert_eq!(params.max_tokens, 512);
        assert!((params.temperature - 0.7).abs() < 0.01);
        assert!((params.top_p - 0.9).abs() < 0.01);
    }
}
