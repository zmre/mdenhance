//! Data models for the mdenhance application.
//!
//! This module contains all core data structures used throughout the application.

// Allow dead code in models as they define the public API surface
#![allow(dead_code)]

mod location;
mod markdown_file;
mod queue;
mod reference;
mod suggestion;

// Public API re-exports (some may not be used internally yet)
#[allow(unused_imports)]
pub use location::{AffectedReference, LocationSuggestion};
#[allow(unused_imports)]
pub use markdown_file::{AnalysisState, Frontmatter, MarkdownFile};
#[allow(unused_imports)]
pub use queue::{AnalysisQueue, QueueOutcome, QueueResult};
pub use reference::{FileReference, LinkKind, ReferenceKind};
pub use suggestion::{Suggestion, SuggestionField, SuggestionId, SuggestionStatus, SuggestionValue};
