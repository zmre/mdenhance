//! Markdown file representation with frontmatter and analysis state.

use super::{FileReference, LocationSuggestion, Suggestion};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Represents a markdown document with its metadata and analysis state.
#[derive(Debug, Clone)]
pub struct MarkdownFile {
    /// Absolute path to the file.
    pub path: PathBuf,

    /// Parsed YAML frontmatter (may be empty/default).
    pub frontmatter: Frontmatter,

    /// Markdown body content (preserved exactly).
    pub body: String,

    /// Whether file originally had frontmatter.
    pub had_frontmatter: bool,

    /// Current analysis state.
    pub analysis_state: AnalysisState,

    /// References to other files/images.
    pub references: Vec<FileReference>,

    /// Files that reference this file.
    pub incoming_references: Vec<PathBuf>,
}

impl MarkdownFile {
    /// Create a new MarkdownFile from parsed content.
    pub fn new(path: PathBuf, frontmatter: Frontmatter, body: String, had_frontmatter: bool) -> Self {
        Self {
            path,
            frontmatter,
            body,
            had_frontmatter,
            analysis_state: AnalysisState::Pending,
            references: Vec::new(),
            incoming_references: Vec::new(),
        }
    }

    /// Get the file name without extension.
    pub fn file_stem(&self) -> Option<&str> {
        self.path.file_stem().and_then(|s| s.to_str())
    }

    /// Get the file name with extension.
    pub fn file_name(&self) -> Option<&str> {
        self.path.file_name().and_then(|s| s.to_str())
    }

    /// Check if the file has been analyzed.
    pub fn is_analyzed(&self) -> bool {
        matches!(self.analysis_state, AnalysisState::Analyzed { .. })
    }

    /// Check if analysis is in progress.
    pub fn is_analyzing(&self) -> bool {
        matches!(self.analysis_state, AnalysisState::Analyzing)
    }

    /// Check if analysis failed.
    pub fn has_error(&self) -> bool {
        matches!(self.analysis_state, AnalysisState::Error(_))
    }
}

/// Current analysis state for a markdown file.
#[derive(Debug, Clone, PartialEq)]
pub enum AnalysisState {
    /// Not yet analyzed.
    Pending,

    /// LLM analysis in progress.
    Analyzing,

    /// Analysis complete with suggestions.
    Analyzed {
        suggestions: Vec<Suggestion>,
        location_suggestion: Option<LocationSuggestion>,
    },

    /// Analysis failed.
    Error(String),
}

impl Default for AnalysisState {
    fn default() -> Self {
        Self::Pending
    }
}

/// YAML metadata at the top of a markdown file.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Frontmatter {
    /// Document title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    /// Brief description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Categorization tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,

    /// People mentioned in the document.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub people: Vec<String>,

    /// Companies/organizations mentioned.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub companies: Vec<String>,

    /// Preserve unknown fields for round-trip fidelity.
    #[serde(flatten)]
    pub extra: HashMap<String, serde_yml::Value>,
}

impl Frontmatter {
    /// Create a new empty frontmatter.
    pub fn new() -> Self {
        Self::default()
    }

    /// Check if frontmatter is empty (no meaningful content).
    pub fn is_empty(&self) -> bool {
        self.title.is_none()
            && self.description.is_none()
            && self.tags.is_empty()
            && self.people.is_empty()
            && self.companies.is_empty()
            && self.extra.is_empty()
    }

    /// Check if the frontmatter has a title.
    pub fn has_title(&self) -> bool {
        self.title.as_ref().is_some_and(|t| !t.is_empty())
    }

    /// Check if the frontmatter has a description.
    pub fn has_description(&self) -> bool {
        self.description.as_ref().is_some_and(|d| !d.is_empty())
    }

    /// Check if the frontmatter has any tags.
    pub fn has_tags(&self) -> bool {
        !self.tags.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frontmatter_default() {
        let fm = Frontmatter::default();
        assert!(fm.is_empty());
        assert!(!fm.has_title());
        assert!(!fm.has_description());
        assert!(!fm.has_tags());
    }

    #[test]
    fn test_frontmatter_with_title() {
        let fm = Frontmatter {
            title: Some("Test Title".to_string()),
            ..Default::default()
        };
        assert!(!fm.is_empty());
        assert!(fm.has_title());
    }

    #[test]
    fn test_markdown_file_new() {
        let file = MarkdownFile::new(
            PathBuf::from("/test/file.md"),
            Frontmatter::default(),
            "# Content".to_string(),
            false,
        );
        assert_eq!(file.file_name(), Some("file.md"));
        assert_eq!(file.file_stem(), Some("file"));
        assert!(!file.is_analyzed());
        assert!(!file.is_analyzing());
    }

    #[test]
    fn test_analysis_state_default() {
        let state = AnalysisState::default();
        assert_eq!(state, AnalysisState::Pending);
    }
}
