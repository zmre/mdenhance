//! Model metadata for available LLM models.
//!
//! This module defines the `ModelInfo` struct that represents metadata
//! about an available LLM model in the curated model library.

/// Metadata about an LLM model available for selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelInfo {
    /// Unique model identifier (e.g., "qwen2.5-3b")
    pub id: String,

    /// User-friendly display name (e.g., "Qwen 2.5 3B")
    pub display_name: String,

    /// Parameter count description (e.g., "3B", "1.5B")
    pub parameters: String,

    /// Brief description of the model's strengths
    pub description: String,

    /// Whether this is the default model
    pub is_default: bool,

    /// Minimum RAM required in GB (approximate)
    pub min_ram_gb: u32,

    /// Minimum VRAM required in GB for GPU inference (approximate)
    pub min_vram_gb: u32,

    /// Whether the model requires HuggingFace authentication
    pub requires_auth: bool,

    /// GGUF filename for local cache (e.g., "qwen2.5-3b-instruct-q4_k_m.gguf")
    pub gguf_filename: String,

    /// HuggingFace repo for GGUF download (e.g., "Qwen/Qwen2.5-3B-Instruct-GGUF")
    pub gguf_repo: String,

    /// Specific file within the repo to download
    pub gguf_file_in_repo: String,

    /// Default context size for this model
    pub context_size: u32,
}

impl ModelInfo {
    /// Create a new ModelInfo with all fields.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: impl Into<String>,
        display_name: impl Into<String>,
        parameters: impl Into<String>,
        description: impl Into<String>,
        is_default: bool,
        min_ram_gb: u32,
        min_vram_gb: u32,
        requires_auth: bool,
        gguf_filename: impl Into<String>,
        gguf_repo: impl Into<String>,
        gguf_file_in_repo: impl Into<String>,
        context_size: u32,
    ) -> Self {
        Self {
            id: id.into(),
            display_name: display_name.into(),
            parameters: parameters.into(),
            description: description.into(),
            is_default,
            min_ram_gb,
            min_vram_gb,
            requires_auth,
            gguf_filename: gguf_filename.into(),
            gguf_repo: gguf_repo.into(),
            gguf_file_in_repo: gguf_file_in_repo.into(),
            context_size,
        }
    }

    /// Get the local cache path for this model's GGUF file.
    pub fn cache_path(&self) -> std::path::PathBuf {
        let cache_dir = dirs::cache_dir()
            .unwrap_or_else(|| std::path::PathBuf::from("."))
            .join("mdenhance")
            .join("models");
        cache_dir.join(&self.gguf_filename)
    }

    /// Check if the GGUF file exists in the local cache.
    pub fn is_cached(&self) -> bool {
        self.cache_path().exists()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_info_new() {
        let model = ModelInfo::new(
            "qwen2.5-3b",
            "Qwen 2.5 3B",
            "3B",
            "Best quality/size ratio",
            true,
            8,
            4,
            false,
            "qwen2.5-3b-instruct-q4_k_m.gguf",
            "Qwen/Qwen2.5-3B-Instruct-GGUF",
            "qwen2.5-3b-instruct-q4_k_m.gguf",
            32768,
        );

        assert_eq!(model.id, "qwen2.5-3b");
        assert_eq!(model.display_name, "Qwen 2.5 3B");
        assert_eq!(model.parameters, "3B");
        assert!(model.is_default);
        assert_eq!(model.min_ram_gb, 8);
        assert_eq!(model.min_vram_gb, 4);
        assert!(!model.requires_auth);
        assert_eq!(model.gguf_filename, "qwen2.5-3b-instruct-q4_k_m.gguf");
        assert_eq!(model.context_size, 32768);
    }

    #[test]
    fn test_model_info_equality() {
        let model1 = ModelInfo::new(
            "test-model",
            "Test Model",
            "1B",
            "Test",
            false,
            4,
            2,
            false,
            "test.gguf",
            "test/repo",
            "test.gguf",
            4096,
        );
        let model2 = model1.clone();

        assert_eq!(model1, model2);
    }

    #[test]
    fn test_cache_path() {
        let model = ModelInfo::new(
            "test-model",
            "Test Model",
            "1B",
            "Test",
            false,
            4,
            2,
            false,
            "test-model.gguf",
            "test/repo",
            "test-model.gguf",
            4096,
        );

        let cache_path = model.cache_path();
        assert!(cache_path.ends_with("test-model.gguf"));
        assert!(cache_path.to_string_lossy().contains("mdenhance"));
    }
}
