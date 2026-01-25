//! Core services for file operations, parsing, and LLM integration.

// Allow dead code in services - these define the public API
#![allow(dead_code)]

mod asset_tracker;
mod file_cache;
mod file_mover;
mod file_scanner;
mod frontmatter;
mod llm;
mod markdown;

pub use asset_tracker::{scan_assets, AssetUsageMap};
#[allow(unused_imports)]
pub use file_cache::FileCache;
pub use file_mover::FileMover;
#[allow(unused_imports)]
pub use file_mover::{MoveOperation, MoveResult};
pub use file_scanner::FileScanner;
#[allow(unused_imports)]
pub use frontmatter::{
    apply_suggestions, combine_document, has_empty_body, parse_document, parse_frontmatter,
    prepare_document_for_save, serialize_frontmatter, split_document,
};
#[allow(unused_imports)]
pub use llm::{LlmConfig, LlmService, LocationResponse, MetadataResponse, Quantization};
#[allow(unused_imports)]
pub use markdown::{extract_references, update_references};
