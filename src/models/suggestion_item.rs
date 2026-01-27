//! Individual suggestion item with independent acceptance status.
//!
//! Used for list-type suggestions (tags, people, companies) where each item
//! can be independently accepted or rejected.

use super::SuggestionStatus;

/// Individual item within a list-type suggestion (tags, people, companies).
/// Each item can be independently accepted or rejected.
#[derive(Debug, Clone, PartialEq)]
pub struct SuggestionItem {
    /// The string value of this item (e.g., "rust", "Alice Smith")
    pub value: String,

    /// User's decision on this specific item
    pub status: SuggestionStatus,

    /// Whether this item was added by the user (custom) vs LLM-suggested
    pub source: ItemSource,
}

/// Origin of a suggestion item
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ItemSource {
    /// Suggested by the LLM
    #[default]
    LlmSuggested,
    /// Added manually by the user
    UserAdded,
    /// Already existed in frontmatter
    Existing,
}

impl SuggestionItem {
    /// Create a new LLM-suggested item
    pub fn suggested(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            status: SuggestionStatus::Pending,
            source: ItemSource::LlmSuggested,
        }
    }

    /// Create a user-added item (pre-accepted)
    pub fn custom(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            status: SuggestionStatus::Accepted,
            source: ItemSource::UserAdded,
        }
    }

    /// Create from existing frontmatter (preserved)
    pub fn existing(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            status: SuggestionStatus::Accepted,
            source: ItemSource::Existing,
        }
    }

    /// Accept this item
    pub fn accept(&mut self) {
        self.status = SuggestionStatus::Accepted;
    }

    /// Reject this item
    pub fn reject(&mut self) {
        self.status = SuggestionStatus::Rejected;
    }

    /// Check if accepted or edited
    pub fn is_accepted(&self) -> bool {
        matches!(
            self.status,
            SuggestionStatus::Accepted | SuggestionStatus::Edited
        )
    }

    /// Check if pending review
    pub fn is_pending(&self) -> bool {
        matches!(self.status, SuggestionStatus::Pending)
    }

    /// Check if rejected
    pub fn is_rejected(&self) -> bool {
        matches!(self.status, SuggestionStatus::Rejected)
    }

    /// Check if this is a user-added item
    pub fn is_custom(&self) -> bool {
        matches!(self.source, ItemSource::UserAdded)
    }

    /// Check if this already existed in frontmatter
    pub fn is_existing(&self) -> bool {
        matches!(self.source, ItemSource::Existing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_suggested_item() {
        let item = SuggestionItem::suggested("rust");
        assert_eq!(item.value, "rust");
        assert!(item.is_pending());
        assert!(!item.is_accepted());
        assert_eq!(item.source, ItemSource::LlmSuggested);
    }

    #[test]
    fn test_custom_item() {
        let item = SuggestionItem::custom("my-tag");
        assert_eq!(item.value, "my-tag");
        assert!(item.is_accepted());
        assert!(item.is_custom());
        assert_eq!(item.source, ItemSource::UserAdded);
    }

    #[test]
    fn test_existing_item() {
        let item = SuggestionItem::existing("existing-tag");
        assert_eq!(item.value, "existing-tag");
        assert!(item.is_accepted());
        assert!(item.is_existing());
        assert_eq!(item.source, ItemSource::Existing);
    }

    #[test]
    fn test_accept_reject() {
        let mut item = SuggestionItem::suggested("test");
        assert!(item.is_pending());

        item.accept();
        assert!(item.is_accepted());
        assert!(!item.is_rejected());

        item.reject();
        assert!(item.is_rejected());
        assert!(!item.is_accepted());
    }
}
