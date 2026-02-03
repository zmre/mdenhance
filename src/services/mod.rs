//! Core services for file operations, parsing, and LLM integration.

// Allow dead code in services - these define the public API
#![allow(dead_code)]

mod asset_tracker;
mod file_cache;
mod file_mover;
mod file_scanner;
mod frontmatter;
mod inference_backend;
mod llama_backend;
mod llm;
mod markdown;
mod model_downloader;
mod model_registry;

pub use asset_tracker::{AssetUsageMap, scan_assets};
#[allow(unused_imports)]
pub use file_cache::FileCache;
pub use file_mover::FileMover;
#[allow(unused_imports)]
pub use file_mover::{AssetMove, MoveOperation, MoveResult};
pub use file_scanner::{FileScanner, generate_folder_tree};
#[allow(unused_imports)]
pub use frontmatter::{
    apply_suggestions, apply_suggestions_merged, combine_document, has_empty_body,
    merge_list_values, parse_document, parse_frontmatter, prepare_document_for_save,
    serialize_frontmatter, split_document,
};
#[allow(unused_imports)]
pub use inference_backend::{GenerationParams, InferenceBackend, ModelConfig};
#[cfg(feature = "real-llm")]
#[allow(unused_imports)]
pub use llama_backend::LlamaInferenceBackend;
#[cfg(feature = "mock-llm")]
#[allow(unused_imports)]
pub use llama_backend::MockInferenceBackend;
#[allow(unused_imports)]
pub use llm::{LlmConfig, LlmService, LocationResponse, MetadataResponse, Quantization};
#[allow(unused_imports)]
pub use markdown::{extract_references, update_references};
#[allow(unused_imports)]
pub use model_downloader::{cache_dir, download_model, download_model_async, ensure_cache_dir};
#[allow(unused_imports)]
pub use model_registry::ModelRegistry;
