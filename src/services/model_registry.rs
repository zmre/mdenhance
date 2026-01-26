//! Model registry with curated LLM models.
//!
//! This module provides a registry of curated GGUF models optimized for
//! markdown metadata extraction and summarization tasks.
//!
//! Models are available in two tiers:
//! - **3B Tier**: Higher quality, ~4GB VRAM (Qwen2.5-3B, Phi-3.5-mini, Llama-3.2-3B)
//! - **1.5-2B Tier**: Faster/lighter, ~2GB VRAM (SmolLM2-1.7B, Qwen2.5-1.5B, DeepSeek-1.5B)

use crate::models::ModelInfo;

/// Registry of available models.
#[derive(Debug, Clone)]
pub struct ModelRegistry {
    models: Vec<ModelInfo>,
}

impl Default for ModelRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ModelRegistry {
    /// Create the default registry with curated GGUF models.
    pub fn new() -> Self {
        Self {
            models: vec![
                // ===== 3B Tier (Higher Quality) =====
                ModelInfo::new(
                    "qwen2.5-3b",
                    "Qwen 2.5 3B",
                    "3B",
                    "Best quality/size ratio, 128K context",
                    true, // is_default
                    8,    // min_ram_gb
                    4,    // min_vram_gb
                    false,
                    "qwen2.5-3b-instruct-q4_k_m.gguf",
                    "Qwen/Qwen2.5-3B-Instruct-GGUF",
                    "qwen2.5-3b-instruct-q4_k_m.gguf",
                    32768, // context_size
                ),
                ModelInfo::new(
                    "phi-3.5-mini",
                    "Phi 3.5 Mini",
                    "3.8B",
                    "128K context, excellent for long docs",
                    false,
                    8,
                    4,
                    false,
                    "Phi-3.5-mini-instruct-Q4_K_M.gguf",
                    "bartowski/Phi-3.5-mini-instruct-GGUF",
                    "Phi-3.5-mini-instruct-Q4_K_M.gguf",
                    131072, // 128K context
                ),
                ModelInfo::new(
                    "llama-3.2-3b",
                    "Llama 3.2 3B",
                    "3B",
                    "Multilingual, 8 languages",
                    false,
                    8,
                    4,
                    true, // requires HF auth for Llama models
                    "Llama-3.2-3B-Instruct-Q4_K_M.gguf",
                    "bartowski/Llama-3.2-3B-Instruct-GGUF",
                    "Llama-3.2-3B-Instruct-Q4_K_M.gguf",
                    131072, // 128K context
                ),
                // ===== 1.5-2B Tier (Faster/Lighter) =====
                ModelInfo::new(
                    "smollm2-1.7b",
                    "SmolLM2 1.7B",
                    "1.7B",
                    "Summarization-optimized, fast",
                    false,
                    4,
                    2,
                    false,
                    "SmolLM2-1.7B-Instruct-Q4_K_M.gguf",
                    "bartowski/SmolLM2-1.7B-Instruct-GGUF",
                    "SmolLM2-1.7B-Instruct-Q4_K_M.gguf",
                    8192, // 8K context
                ),
                ModelInfo::new(
                    "qwen2.5-1.5b",
                    "Qwen 2.5 1.5B",
                    "1.5B",
                    "Good all-rounder, 32K context",
                    false,
                    4,
                    2,
                    false,
                    "qwen2.5-1.5b-instruct-q4_k_m.gguf",
                    "Qwen/Qwen2.5-1.5B-Instruct-GGUF",
                    "qwen2.5-1.5b-instruct-q4_k_m.gguf",
                    32768, // 32K context
                ),
                ModelInfo::new(
                    "deepseek-1.5b",
                    "DeepSeek 1.5B",
                    "1.5B",
                    "Reasoning-focused, R1 distilled",
                    false,
                    4,
                    2,
                    false,
                    "DeepSeek-R1-Distill-Qwen-1.5B-Q4_K_M.gguf",
                    "bartowski/DeepSeek-R1-Distill-Qwen-1.5B-GGUF",
                    "DeepSeek-R1-Distill-Qwen-1.5B-Q4_K_M.gguf",
                    32768, // 32K context
                ),
            ],
        }
    }

    /// Get all available models.
    pub fn all(&self) -> &[ModelInfo] {
        &self.models
    }

    /// Get the default model.
    ///
    /// # Panics
    /// Panics if no default model is configured (should never happen).
    pub fn default_model(&self) -> &ModelInfo {
        self.models
            .iter()
            .find(|m| m.is_default)
            .expect("Registry should always have a default model")
    }

    /// Find a model by HuggingFace ID.
    pub fn find(&self, id: &str) -> Option<&ModelInfo> {
        self.models.iter().find(|m| m.id == id)
    }

    /// Find a model by display name (case-insensitive).
    pub fn find_by_name(&self, name: &str) -> Option<&ModelInfo> {
        let name_lower = name.to_lowercase();
        self.models
            .iter()
            .find(|m| m.display_name.to_lowercase() == name_lower)
    }

    /// Get the number of models in the registry.
    pub fn len(&self) -> usize {
        self.models.len()
    }

    /// Check if the registry is empty.
    pub fn is_empty(&self) -> bool {
        self.models.is_empty()
    }

    /// Get the default model ID.
    pub fn default_model_id(&self) -> &str {
        &self.default_model().id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_has_six_models() {
        let registry = ModelRegistry::default();
        assert_eq!(registry.len(), 6);
    }

    #[test]
    fn test_registry_not_empty() {
        let registry = ModelRegistry::default();
        assert!(!registry.is_empty());
    }

    #[test]
    fn test_default_model_is_qwen() {
        let registry = ModelRegistry::default();
        let default = registry.default_model();
        assert_eq!(default.id, "qwen2.5-3b");
        assert!(default.is_default);
        assert!(!default.requires_auth); // Default should not require auth
    }

    #[test]
    fn test_find_by_id() {
        let registry = ModelRegistry::default();

        let model = registry.find("qwen2.5-3b");
        assert!(model.is_some());
        assert_eq!(model.unwrap().display_name, "Qwen 2.5 3B");

        let model = registry.find("phi-3.5-mini");
        assert!(model.is_some());
        assert_eq!(model.unwrap().display_name, "Phi 3.5 Mini");

        let model = registry.find("nonexistent-model");
        assert!(model.is_none());
    }

    #[test]
    fn test_find_by_name() {
        let registry = ModelRegistry::default();

        let model = registry.find_by_name("Qwen 2.5 3B");
        assert!(model.is_some());
        assert_eq!(model.unwrap().id, "qwen2.5-3b");

        // Case insensitive
        let model = registry.find_by_name("qwen 2.5 3b");
        assert!(model.is_some());

        let model = registry.find_by_name("QWEN 2.5 3B");
        assert!(model.is_some());

        let model = registry.find_by_name("NonExistent Model");
        assert!(model.is_none());
    }

    #[test]
    fn test_all_models() {
        let registry = ModelRegistry::default();
        let models = registry.all();

        assert_eq!(models.len(), 6);

        // Verify all expected models are present
        let ids: Vec<&str> = models.iter().map(|m| m.id.as_str()).collect();
        assert!(ids.contains(&"qwen2.5-3b"));
        assert!(ids.contains(&"phi-3.5-mini"));
        assert!(ids.contains(&"llama-3.2-3b"));
        assert!(ids.contains(&"smollm2-1.7b"));
        assert!(ids.contains(&"qwen2.5-1.5b"));
        assert!(ids.contains(&"deepseek-1.5b"));
    }

    #[test]
    fn test_exactly_one_default() {
        let registry = ModelRegistry::default();
        let default_count = registry.all().iter().filter(|m| m.is_default).count();
        assert_eq!(default_count, 1);
    }

    #[test]
    fn test_llama_requires_auth() {
        let registry = ModelRegistry::default();
        let llama = registry.find("llama-3.2-3b").unwrap();
        assert!(llama.requires_auth);
    }

    #[test]
    fn test_most_models_no_auth() {
        let registry = ModelRegistry::default();
        let auth_required_count = registry.all().iter().filter(|m| m.requires_auth).count();
        // Only Llama should require auth
        assert_eq!(auth_required_count, 1);
    }

    #[test]
    fn test_default_model_id() {
        let registry = ModelRegistry::default();
        assert_eq!(registry.default_model_id(), "qwen2.5-3b");
    }

    #[test]
    fn test_smallest_model() {
        let registry = ModelRegistry::default();
        let smallest = registry.find("deepseek-1.5b").unwrap();
        assert_eq!(smallest.min_ram_gb, 4);
        assert_eq!(smallest.min_vram_gb, 2);
    }

    #[test]
    fn test_gguf_filenames() {
        let registry = ModelRegistry::default();

        let qwen = registry.find("qwen2.5-3b").unwrap();
        assert_eq!(qwen.gguf_filename, "qwen2.5-3b-instruct-q4_k_m.gguf");
        assert_eq!(qwen.gguf_repo, "Qwen/Qwen2.5-3B-Instruct-GGUF");

        let smollm = registry.find("smollm2-1.7b").unwrap();
        assert_eq!(smollm.gguf_filename, "SmolLM2-1.7B-Instruct-Q4_K_M.gguf");
    }

    #[test]
    fn test_context_sizes() {
        let registry = ModelRegistry::default();

        let qwen = registry.find("qwen2.5-3b").unwrap();
        assert_eq!(qwen.context_size, 32768);

        let phi = registry.find("phi-3.5-mini").unwrap();
        assert_eq!(phi.context_size, 131072); // 128K

        let smollm = registry.find("smollm2-1.7b").unwrap();
        assert_eq!(smollm.context_size, 8192); // 8K
    }
}
