//! Location suggestion types for file reorganization.

use super::SuggestionStatus;
use std::path::PathBuf;

/// A proposed new location for a file in the hierarchy.
#[derive(Debug, Clone)]
pub struct LocationSuggestion {
    /// Current file path.
    pub current_path: PathBuf,

    /// Suggested new path.
    pub suggested_path: PathBuf,

    /// LLM's reasoning for this suggestion.
    pub reasoning: String,

    /// Files that reference this file and would need updates.
    pub affected_references: Vec<AffectedReference>,

    /// Images that would move with the file (file-specific only).
    pub assets_to_move: Vec<PathBuf>,

    /// User's decision.
    pub status: SuggestionStatus,
}

impl LocationSuggestion {
    /// Create a new location suggestion.
    pub fn new(
        current_path: PathBuf,
        suggested_path: PathBuf,
        reasoning: impl Into<String>,
    ) -> Self {
        Self {
            current_path,
            suggested_path,
            reasoning: reasoning.into(),
            affected_references: Vec::new(),
            assets_to_move: Vec::new(),
            status: SuggestionStatus::Pending,
        }
    }

    /// Add affected references.
    pub fn with_affected_references(mut self, refs: Vec<AffectedReference>) -> Self {
        self.affected_references = refs;
        self
    }

    /// Add assets to move.
    pub fn with_assets(mut self, assets: Vec<PathBuf>) -> Self {
        self.assets_to_move = assets;
        self
    }

    /// Check if the file would change directories.
    pub fn changes_directory(&self) -> bool {
        self.current_path.parent() != self.suggested_path.parent()
    }

    /// Get the new directory (parent of suggested path).
    pub fn new_directory(&self) -> Option<&std::path::Path> {
        self.suggested_path.parent()
    }

    /// Get the current directory (parent of current path).
    pub fn current_directory(&self) -> Option<&std::path::Path> {
        self.current_path.parent()
    }

    /// Check if there are any affected references.
    pub fn has_affected_references(&self) -> bool {
        !self.affected_references.is_empty()
    }

    /// Check if there are any assets to move.
    pub fn has_assets_to_move(&self) -> bool {
        !self.assets_to_move.is_empty()
    }

    /// Get the count of affected references.
    pub fn affected_count(&self) -> usize {
        self.affected_references.len()
    }

    /// Accept the suggestion.
    pub fn accept(&mut self) {
        self.status = SuggestionStatus::Accepted;
    }

    /// Reject the suggestion.
    pub fn reject(&mut self) {
        self.status = SuggestionStatus::Rejected;
    }

    /// Check if accepted.
    pub fn is_accepted(&self) -> bool {
        matches!(self.status, SuggestionStatus::Accepted)
    }

    /// Check if reviewed.
    pub fn is_reviewed(&self) -> bool {
        !matches!(self.status, SuggestionStatus::Pending)
    }
}

impl PartialEq for LocationSuggestion {
    fn eq(&self, other: &Self) -> bool {
        self.current_path == other.current_path
            && self.suggested_path == other.suggested_path
            && self.status == other.status
    }
}

/// Information about a file that references the file being moved.
#[derive(Debug, Clone, PartialEq)]
pub struct AffectedReference {
    /// File containing the reference.
    pub source_file: PathBuf,

    /// Current link text in that file.
    pub current_link: String,

    /// What the link would become after move.
    pub updated_link: String,
}

impl AffectedReference {
    /// Create a new affected reference.
    pub fn new(
        source_file: PathBuf,
        current_link: impl Into<String>,
        updated_link: impl Into<String>,
    ) -> Self {
        Self {
            source_file,
            current_link: current_link.into(),
            updated_link: updated_link.into(),
        }
    }

    /// Check if the link would change.
    pub fn link_changes(&self) -> bool {
        self.current_link != self.updated_link
    }

    /// Get the source file name.
    pub fn source_file_name(&self) -> Option<&str> {
        self.source_file.file_name().and_then(|s| s.to_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_location_suggestion_new() {
        let suggestion = LocationSuggestion::new(
            PathBuf::from("/docs/file.md"),
            PathBuf::from("/docs/archive/file.md"),
            "Better organization",
        );

        assert_eq!(suggestion.current_path, PathBuf::from("/docs/file.md"));
        assert_eq!(suggestion.suggested_path, PathBuf::from("/docs/archive/file.md"));
        assert_eq!(suggestion.reasoning, "Better organization");
        assert!(suggestion.changes_directory());
        assert!(!suggestion.has_affected_references());
    }

    #[test]
    fn test_location_suggestion_same_directory() {
        let suggestion = LocationSuggestion::new(
            PathBuf::from("/docs/old-name.md"),
            PathBuf::from("/docs/new-name.md"),
            "Rename only",
        );

        assert!(!suggestion.changes_directory());
    }

    #[test]
    fn test_affected_reference() {
        let affected = AffectedReference::new(
            PathBuf::from("/docs/index.md"),
            "./file.md",
            "../archive/file.md",
        );

        assert!(affected.link_changes());
        assert_eq!(affected.source_file_name(), Some("index.md"));
    }

    #[test]
    fn test_affected_reference_no_change() {
        let affected = AffectedReference::new(
            PathBuf::from("/docs/other.md"),
            "/absolute/path.md",
            "/absolute/path.md",
        );

        assert!(!affected.link_changes());
    }

    #[test]
    fn test_location_suggestion_accept_reject() {
        let mut suggestion = LocationSuggestion::new(
            PathBuf::from("/a.md"),
            PathBuf::from("/b/a.md"),
            "Move it",
        );

        assert!(!suggestion.is_reviewed());
        assert!(!suggestion.is_accepted());

        suggestion.accept();
        assert!(suggestion.is_reviewed());
        assert!(suggestion.is_accepted());

        suggestion.reject();
        assert!(suggestion.is_reviewed());
        assert!(!suggestion.is_accepted());
    }
}
