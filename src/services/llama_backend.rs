//! llama.cpp backend implementation for LLM inference.
//!
//! This module provides the `LlamaBackend` implementation using llama-cpp-2
//! for local GGUF model inference with Metal/CUDA acceleration.

#[cfg(feature = "real-llm")]
mod implementation {
    use crate::error::{AppError, Result};
    use crate::services::inference_backend::{GenerationParams, InferenceBackend, ModelConfig};
    use async_trait::async_trait;
    use llama_cpp_2::context::params::LlamaContextParams;
    use llama_cpp_2::llama_backend::LlamaBackend as LlamaCppBackend;
    use llama_cpp_2::llama_batch::LlamaBatch;
    use llama_cpp_2::model::params::LlamaModelParams;
    use llama_cpp_2::model::{AddBos, LlamaModel};
    use llama_cpp_2::sampling::LlamaSampler;
    use std::num::NonZeroU32;
    use std::path::Path;
    use std::sync::Arc;
    use tracing::debug;

    /// llama.cpp backend for local LLM inference.
    pub struct LlamaInferenceBackend {
        /// The llama.cpp backend instance.
        backend: Option<LlamaCppBackend>,

        /// The loaded model.
        model: Option<Arc<LlamaModel>>,

        /// Model configuration.
        config: Option<ModelConfig>,

        /// Whether verbose logging is enabled.
        verbose: bool,
    }

    impl Default for LlamaInferenceBackend {
        fn default() -> Self {
            Self::new()
        }
    }

    impl LlamaInferenceBackend {
        /// Create a new LlamaBackend instance.
        pub fn new() -> Self {
            Self {
                backend: None,
                model: None,
                config: None,
                verbose: false,
            }
        }

        /// Create a new LlamaBackend with verbose logging.
        pub fn with_verbose(verbose: bool) -> Self {
            Self {
                backend: None,
                model: None,
                config: None,
                verbose,
            }
        }

        /// Build a chat prompt from system and user messages.
        ///
        /// Uses a simple ChatML-style format compatible with most instruction-tuned models.
        fn build_chat_prompt(&self, system_prompt: &str, user_prompt: &str) -> String {
            // ChatML format - widely supported by GGUF models
            format!(
                "<|im_start|>system\n{}<|im_end|>\n<|im_start|>user\n{}<|im_end|>\n<|im_start|>assistant\n",
                system_prompt, user_prompt
            )
        }

        /// Generate tokens using the model.
        fn generate_tokens(
            &self,
            model: &LlamaModel,
            backend: &LlamaCppBackend,
            prompt: &str,
            params: &GenerationParams,
        ) -> Result<String> {
            // Create context parameters
            let ctx_size = self
                .config
                .as_ref()
                .map(|c| c.context_size)
                .unwrap_or(4096);
            let ctx_params = LlamaContextParams::default()
                .with_n_ctx(NonZeroU32::new(ctx_size));

            // Create context
            let mut ctx = model
                .new_context(backend, ctx_params)
                .map_err(|e| AppError::ModelInit(format!("Failed to create context: {}", e)))?;

            // Tokenize the prompt
            let tokens = model
                .str_to_token(prompt, AddBos::Always)
                .map_err(|e| AppError::LlmInference(format!("Tokenization failed: {}", e)))?;

            debug!(token_count = tokens.len(), "Tokenized prompt");

            // Check if prompt fits in context
            if tokens.len() >= ctx_size as usize {
                return Err(AppError::LlmInference(format!(
                    "Prompt too long: {} tokens exceeds context size {}",
                    tokens.len(),
                    ctx_size
                )));
            }

            // Create batch and add prompt tokens
            let mut batch = LlamaBatch::new(ctx_size as usize, 1);
            let last_index = (tokens.len() - 1) as i32;

            for (i, token) in (0_i32..).zip(tokens.iter()) {
                batch
                    .add(*token, i, &[0], i == last_index)
                    .map_err(|e| AppError::LlmInference(format!("Batch add failed: {}", e)))?;
            }

            // Decode the prompt
            ctx.decode(&mut batch)
                .map_err(|e| AppError::LlmInference(format!("Prompt decode failed: {}", e)))?;

            // Set up sampler with temperature and top-p
            let mut sampler = if params.temperature < 0.01 {
                // Greedy sampling for very low temperature
                LlamaSampler::chain_simple([LlamaSampler::greedy()])
            } else {
                // Temperature + top-p sampling
                LlamaSampler::chain_simple([
                    LlamaSampler::top_p(params.top_p, 1),
                    LlamaSampler::temp(params.temperature),
                    LlamaSampler::dist(42), // Fixed seed for reproducibility
                ])
            };

            // Generate tokens
            let mut output = String::new();
            let mut n_cur = tokens.len() as i32;
            let n_max = n_cur + params.max_tokens as i32;

            while n_cur < n_max {
                // Sample next token
                let token = sampler.sample(&ctx, batch.n_tokens() - 1);
                sampler.accept(token);

                // Check for end of generation
                if model.is_eog_token(token) {
                    debug!("End of generation token reached");
                    break;
                }

                // Convert token to string
                let piece = model
                    .token_to_str(token, llama_cpp_2::model::Special::Tokenize)
                    .map_err(|e| {
                        AppError::LlmInference(format!("Token to string failed: {}", e))
                    })?;

                // Check for stop sequences
                let should_stop = params
                    .stop_sequences
                    .iter()
                    .any(|stop| output.ends_with(stop) || (output.clone() + &piece).contains(stop));

                if should_stop {
                    debug!("Stop sequence reached");
                    break;
                }

                output.push_str(&piece);

                // Prepare next batch
                batch.clear();
                batch
                    .add(token, n_cur, &[0], true)
                    .map_err(|e| AppError::LlmInference(format!("Batch add failed: {}", e)))?;

                // Decode
                ctx.decode(&mut batch)
                    .map_err(|e| AppError::LlmInference(format!("Decode failed: {}", e)))?;

                n_cur += 1;
            }

            debug!(
                tokens_generated = n_cur - tokens.len() as i32,
                output_chars = output.len(),
                "Generation complete"
            );

            Ok(output)
        }
    }

    #[async_trait]
    impl InferenceBackend for LlamaInferenceBackend {
        async fn load_model(&mut self, model_path: &Path, config: &ModelConfig) -> Result<()> {
            self.verbose = config.verbose;

            debug!("Initializing llama.cpp backend...");

            // Initialize the llama.cpp backend
            let mut backend = LlamaCppBackend::init().map_err(|e| {
                AppError::ModelInit(format!("Failed to initialize llama.cpp: {}", e))
            })?;

            // Suppress llama.cpp internal logging when not in verbose mode
            // This prevents log output from corrupting the TUI
            if !self.verbose {
                backend.void_logs();
            }

            debug!(path = ?model_path, gpu_layers = config.n_gpu_layers, "Loading model");

            // Set up model parameters
            let model_params =
                LlamaModelParams::default().with_n_gpu_layers(config.n_gpu_layers as u32);

            // Load the model
            let model = LlamaModel::load_from_file(&backend, model_path, &model_params).map_err(
                |e| {
                    let error_msg = format!("{}", e);
                    if error_msg.contains("memory") || error_msg.contains("alloc") {
                        AppError::InsufficientMemory {
                            model: model_path.display().to_string(),
                            required_gb: 0,
                            available_gb: 0,
                        }
                    } else {
                        AppError::ModelInit(format!("Failed to load model: {}", e))
                    }
                },
            )?;

            debug!("Model loaded successfully");

            self.backend = Some(backend);
            self.model = Some(Arc::new(model));
            self.config = Some(config.clone());

            Ok(())
        }

        async fn generate(
            &self,
            system_prompt: &str,
            user_prompt: &str,
            params: &GenerationParams,
        ) -> Result<String> {
            let model = self.model.as_ref().ok_or_else(|| {
                AppError::LlmInference("Model not loaded. Call load_model() first.".to_string())
            })?;

            let backend = self.backend.as_ref().ok_or_else(|| {
                AppError::LlmInference("Backend not initialized.".to_string())
            })?;

            // Build chat prompt
            let prompt = self.build_chat_prompt(system_prompt, user_prompt);

            debug!(prompt_len = prompt.len(), "Generating response");

            // Run generation synchronously since llama.cpp is not async
            // Note: In a production system with heavy load, consider spawn_blocking
            self.generate_tokens(model, backend, &prompt, params)
        }

        fn is_loaded(&self) -> bool {
            self.model.is_some()
        }

        fn unload(&mut self) {
            self.model = None;
            self.backend = None;
            self.config = None;
        }

        fn backend_name(&self) -> &'static str {
            "llama.cpp"
        }
    }
}

#[cfg(feature = "real-llm")]
pub use implementation::LlamaInferenceBackend;

/// Mock backend for testing without real LLM.
#[cfg(feature = "mock-llm")]
pub mod mock {
    use crate::error::Result;
    use crate::services::inference_backend::{GenerationParams, InferenceBackend, ModelConfig};
    use async_trait::async_trait;
    use std::path::Path;

    /// Mock inference backend that returns predefined responses.
    pub struct MockInferenceBackend {
        loaded: bool,
    }

    impl Default for MockInferenceBackend {
        fn default() -> Self {
            Self::new()
        }
    }

    impl MockInferenceBackend {
        pub fn new() -> Self {
            Self { loaded: false }
        }
    }

    #[async_trait]
    impl InferenceBackend for MockInferenceBackend {
        async fn load_model(&mut self, _model_path: &Path, _config: &ModelConfig) -> Result<()> {
            self.loaded = true;
            Ok(())
        }

        async fn generate(
            &self,
            _system_prompt: &str,
            _user_prompt: &str,
            _params: &GenerationParams,
        ) -> Result<String> {
            // Return a mock JSON response
            Ok(r#"{"title": "Mock Title", "description": "Mock description", "tags": ["mock", "test"], "people": [], "companies": []}"#.to_string())
        }

        fn is_loaded(&self) -> bool {
            self.loaded
        }

        fn unload(&mut self) {
            self.loaded = false;
        }

        fn backend_name(&self) -> &'static str {
            "mock"
        }
    }
}

#[cfg(feature = "mock-llm")]
pub use mock::MockInferenceBackend;

#[cfg(test)]
mod tests {
    #[cfg(feature = "mock-llm")]
    use super::mock::MockInferenceBackend;
    #[cfg(feature = "mock-llm")]
    use crate::services::inference_backend::{GenerationParams, InferenceBackend, ModelConfig};
    #[cfg(feature = "mock-llm")]
    use std::path::PathBuf;

    #[cfg(feature = "mock-llm")]
    #[tokio::test]
    async fn test_mock_backend() {
        let mut backend = MockInferenceBackend::new();
        assert!(!backend.is_loaded());

        let config = ModelConfig::new("/fake/path.gguf");
        backend
            .load_model(&PathBuf::from("/fake/path.gguf"), &config)
            .await
            .unwrap();
        assert!(backend.is_loaded());

        let response = backend
            .generate("system", "user", &GenerationParams::default())
            .await
            .unwrap();
        assert!(response.contains("Mock Title"));

        backend.unload();
        assert!(!backend.is_loaded());
    }
}
