//! Data models for the mdenhance application.
//!
//! This module contains all core data structures used throughout the application.

// Allow dead code in models as they define the public API surface
#![allow(dead_code)]

mod background_task;
mod compute_device;
mod location;
mod markdown_file;
mod model_info;
mod model_loading_state;
mod queue;
mod reference;
mod suggestion;
mod suggestion_item;

// Public API re-exports (some may not be used internally yet)
#[allow(unused_imports)]
pub use background_task::{BackgroundMessage, MoveStep, TaskState, TaskType};
#[allow(unused_imports)]
pub use compute_device::{ComputeDevice, detect_compute_device};
#[allow(unused_imports)]
pub use location::{AffectedReference, LocationSuggestion};
#[allow(unused_imports)]
pub use markdown_file::{AnalysisState, Frontmatter, MarkdownFile};
#[allow(unused_imports)]
pub use model_info::ModelInfo;
#[allow(unused_imports)]
pub use model_loading_state::ModelLoadingState;
#[allow(unused_imports)]
pub use queue::{AnalysisQueue, QueueOutcome, QueueResult};
pub use reference::{FileReference, LinkKind, ReferenceKind};
pub use suggestion::{
    ListSuggestion, Suggestion, SuggestionField, SuggestionId, SuggestionStatus, SuggestionValue,
};
#[allow(unused_imports)]
pub use suggestion_item::{ItemSource, SuggestionItem};
