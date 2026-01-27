//! Suggestion types for metadata changes.

/// Unique identifier for a suggestion within a file's analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SuggestionId(pub usize);

impl SuggestionId {
    /// Create a new suggestion ID.
    pub fn new(id: usize) -> Self {
        Self(id)
    }

    /// Get the numeric value.
    pub fn value(&self) -> usize {
        self.0
    }
}

impl std::fmt::Display for SuggestionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A proposed change to frontmatter metadata.
#[derive(Debug, Clone)]
pub struct Suggestion {
    /// Unique identifier for this suggestion.
    pub id: SuggestionId,

    /// Which frontmatter field this affects.
    pub field: SuggestionField,

    /// Current value (None if field doesn't exist).
    pub current_value: Option<SuggestionValue>,

    /// Proposed new value.
    pub suggested_value: SuggestionValue,

    /// User's decision.
    pub status: SuggestionStatus,

    /// LLM's reasoning for this suggestion.
    pub reasoning: Option<String>,
}

impl Suggestion {
    /// Create a new suggestion.
    pub fn new(
        id: SuggestionId,
        field: SuggestionField,
        current_value: Option<SuggestionValue>,
        suggested_value: SuggestionValue,
    ) -> Self {
        Self {
            id,
            field,
            current_value,
            suggested_value,
            status: SuggestionStatus::Pending,
            reasoning: None,
        }
    }

    /// Create a new suggestion with reasoning.
    pub fn with_reasoning(mut self, reasoning: impl Into<String>) -> Self {
        self.reasoning = Some(reasoning.into());
        self
    }

    /// Check if this is a new field addition (no current value).
    pub fn is_addition(&self) -> bool {
        self.current_value.is_none()
    }

    /// Check if the suggestion has been reviewed.
    pub fn is_reviewed(&self) -> bool {
        !matches!(self.status, SuggestionStatus::Pending)
    }

    /// Check if the suggestion was accepted (including edited).
    pub fn is_accepted(&self) -> bool {
        matches!(
            self.status,
            SuggestionStatus::Accepted | SuggestionStatus::Edited
        )
    }

    /// Accept the suggestion.
    pub fn accept(&mut self) {
        self.status = SuggestionStatus::Accepted;
    }

    /// Reject the suggestion.
    pub fn reject(&mut self) {
        self.status = SuggestionStatus::Rejected;
    }

    /// Mark as edited (user modified the suggested value).
    pub fn mark_edited(&mut self, new_value: SuggestionValue) {
        self.suggested_value = new_value;
        self.status = SuggestionStatus::Edited;
    }
}

impl PartialEq for Suggestion {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.field == other.field && self.status == other.status
    }
}

/// Which frontmatter field a suggestion affects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SuggestionField {
    /// Document title.
    Title,
    /// Brief description.
    Description,
    /// Categorization tags.
    Tags,
    /// People mentioned.
    People,
    /// Companies/organizations mentioned.
    Companies,
}

impl SuggestionField {
    /// Get the display name for this field.
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Title => "Title",
            Self::Description => "Description",
            Self::Tags => "Tags",
            Self::People => "People",
            Self::Companies => "Companies",
        }
    }

    /// Check if this field expects a single value (vs list).
    pub fn is_single_value(&self) -> bool {
        matches!(self, Self::Title | Self::Description)
    }
}

impl std::fmt::Display for SuggestionField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

/// The value of a suggestion (single string or list).
#[derive(Debug, Clone, PartialEq)]
pub enum SuggestionValue {
    /// Single string value (title, description).
    Single(String),
    /// List of strings (tags, people, companies).
    List(Vec<String>),
}

impl SuggestionValue {
    /// Create a single value.
    pub fn single(value: impl Into<String>) -> Self {
        Self::Single(value.into())
    }

    /// Create a list value.
    pub fn list(values: Vec<String>) -> Self {
        Self::List(values)
    }

    /// Get as a single string (None if list).
    pub fn as_single(&self) -> Option<&str> {
        match self {
            Self::Single(s) => Some(s),
            Self::List(_) => None,
        }
    }

    /// Get as a list (empty if single).
    pub fn as_list(&self) -> &[String] {
        match self {
            Self::Single(_) => &[],
            Self::List(v) => v,
        }
    }

    /// Check if the value is empty.
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Single(s) => s.is_empty(),
            Self::List(v) => v.is_empty(),
        }
    }
}

impl std::fmt::Display for SuggestionValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Single(s) => write!(f, "{}", s),
            Self::List(v) => write!(f, "{}", v.join(", ")),
        }
    }
}

/// User's decision on a suggestion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SuggestionStatus {
    /// Not yet reviewed.
    #[default]
    Pending,
    /// User accepted the suggestion.
    Accepted,
    /// User rejected the suggestion.
    Rejected,
    /// User edited and accepted.
    Edited,
}

impl SuggestionStatus {
    /// Get a symbol for display (checkmark, x, pencil, etc.).
    pub fn symbol(&self) -> &'static str {
        match self {
            Self::Pending => " ",
            Self::Accepted => "v",
            Self::Rejected => "x",
            Self::Edited => "*",
        }
    }

    /// Get a Unicode symbol for display.
    pub fn unicode_symbol(&self) -> &'static str {
        match self {
            Self::Pending => " ",
            Self::Accepted => "\u{2713}", // checkmark
            Self::Rejected => "\u{2717}", // x mark
            Self::Edited => "\u{270E}",   // pencil
        }
    }
}

use super::{ItemSource, SuggestionItem};

/// A list-type suggestion (tags, people, companies) with individual item selection.
///
/// Unlike single-value suggestions, list suggestions contain multiple items that
/// can each be independently accepted or rejected.
#[derive(Debug, Clone)]
pub struct ListSuggestion {
    /// Which field this list represents.
    pub field: SuggestionField,

    /// Individual items in this list (LLM-suggested + user-added).
    pub items: Vec<SuggestionItem>,

    /// Currently focused item index for navigation.
    pub focused_index: usize,

    /// Whether the list is expanded (showing individual items).
    pub expanded: bool,
}

impl ListSuggestion {
    /// Create a new list suggestion from a suggestion field.
    pub fn new(field: SuggestionField) -> Self {
        Self {
            field,
            items: Vec::new(),
            focused_index: 0,
            expanded: false,
        }
    }

    /// Create from existing frontmatter values and LLM suggestions.
    ///
    /// Existing values are preserved, LLM suggestions that duplicate existing
    /// values are de-duplicated (case-insensitive).
    pub fn from_existing_and_suggestions(
        field: SuggestionField,
        existing: &[String],
        suggested: &[String],
    ) -> Self {
        let mut items = Vec::new();

        // Add existing items first (pre-accepted)
        for value in existing {
            items.push(SuggestionItem::existing(value.clone()));
        }

        // Add LLM suggestions, de-duplicating case-insensitively
        for value in suggested {
            let normalized = value.to_lowercase();
            let is_duplicate = items
                .iter()
                .any(|item| item.value.to_lowercase() == normalized);
            if !is_duplicate {
                items.push(SuggestionItem::suggested(value.clone()));
            }
        }

        Self {
            field,
            items,
            focused_index: 0,
            expanded: false,
        }
    }

    /// Check if there are any items.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Get the number of items.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Get the currently focused item.
    pub fn focused_item(&self) -> Option<&SuggestionItem> {
        self.items.get(self.focused_index)
    }

    /// Get the currently focused item mutably.
    pub fn focused_item_mut(&mut self) -> Option<&mut SuggestionItem> {
        self.items.get_mut(self.focused_index)
    }

    /// Move focus to the next item.
    pub fn next_item(&mut self) {
        if !self.items.is_empty() {
            self.focused_index = (self.focused_index + 1) % self.items.len();
        }
    }

    /// Move focus to the previous item.
    pub fn prev_item(&mut self) {
        if !self.items.is_empty() {
            self.focused_index = if self.focused_index == 0 {
                self.items.len() - 1
            } else {
                self.focused_index - 1
            };
        }
    }

    /// Accept the currently focused item.
    pub fn accept_focused(&mut self) {
        if let Some(item) = self.focused_item_mut() {
            item.accept();
        }
    }

    /// Reject the currently focused item.
    pub fn reject_focused(&mut self) {
        if let Some(item) = self.focused_item_mut() {
            item.reject();
        }
    }

    /// Accept all pending items.
    pub fn accept_all(&mut self) {
        for item in &mut self.items {
            if item.is_pending() {
                item.accept();
            }
        }
    }

    /// Reject all pending items.
    pub fn reject_all(&mut self) {
        for item in &mut self.items {
            if item.is_pending() {
                item.reject();
            }
        }
    }

    /// Add a custom user item.
    ///
    /// Returns true if added, false if duplicate.
    pub fn add_custom(&mut self, value: impl Into<String>) -> bool {
        let value = value.into();
        let normalized = value.to_lowercase();

        // Check for duplicates (case-insensitive)
        if self
            .items
            .iter()
            .any(|item| item.value.to_lowercase() == normalized)
        {
            return false;
        }

        self.items.push(SuggestionItem::custom(value));
        true
    }

    /// Toggle expansion state.
    pub fn toggle_expanded(&mut self) {
        self.expanded = !self.expanded;
    }

    /// Get all accepted values (for saving to frontmatter).
    pub fn accepted_values(&self) -> Vec<String> {
        self.items
            .iter()
            .filter(|item| item.is_accepted())
            .map(|item| item.value.clone())
            .collect()
    }

    /// Get count of pending items.
    pub fn pending_count(&self) -> usize {
        self.items.iter().filter(|item| item.is_pending()).count()
    }

    /// Get count of accepted items.
    pub fn accepted_count(&self) -> usize {
        self.items.iter().filter(|item| item.is_accepted()).count()
    }

    /// Check if any items are pending review.
    pub fn has_pending(&self) -> bool {
        self.items.iter().any(|item| item.is_pending())
    }

    /// Check if all items have been reviewed (none pending).
    pub fn is_reviewed(&self) -> bool {
        !self.has_pending()
    }

    /// Get items grouped by source for display.
    pub fn items_by_source(
        &self,
    ) -> (
        Vec<&SuggestionItem>,
        Vec<&SuggestionItem>,
        Vec<&SuggestionItem>,
    ) {
        let existing: Vec<_> = self
            .items
            .iter()
            .filter(|i| i.source == ItemSource::Existing)
            .collect();
        let suggested: Vec<_> = self
            .items
            .iter()
            .filter(|i| i.source == ItemSource::LlmSuggested)
            .collect();
        let custom: Vec<_> = self
            .items
            .iter()
            .filter(|i| i.source == ItemSource::UserAdded)
            .collect();
        (existing, suggested, custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_suggestion_id() {
        let id = SuggestionId::new(42);
        assert_eq!(id.value(), 42);
        assert_eq!(id.to_string(), "42");
    }

    #[test]
    fn test_suggestion_new() {
        let suggestion = Suggestion::new(
            SuggestionId::new(0),
            SuggestionField::Title,
            None,
            SuggestionValue::single("New Title"),
        );
        assert!(suggestion.is_addition());
        assert!(!suggestion.is_reviewed());
        assert!(!suggestion.is_accepted());
    }

    #[test]
    fn test_suggestion_accept_reject() {
        let mut suggestion = Suggestion::new(
            SuggestionId::new(0),
            SuggestionField::Tags,
            None,
            SuggestionValue::list(vec!["rust".to_string()]),
        );

        suggestion.accept();
        assert!(suggestion.is_accepted());
        assert!(suggestion.is_reviewed());

        suggestion.reject();
        assert!(!suggestion.is_accepted());
        assert!(suggestion.is_reviewed());
    }

    #[test]
    fn test_suggestion_field_display() {
        assert_eq!(SuggestionField::Title.display_name(), "Title");
        assert_eq!(SuggestionField::Tags.display_name(), "Tags");
        assert!(SuggestionField::Title.is_single_value());
        assert!(!SuggestionField::Tags.is_single_value());
    }

    #[test]
    fn test_suggestion_value() {
        let single = SuggestionValue::single("test");
        assert_eq!(single.as_single(), Some("test"));
        assert!(single.as_list().is_empty());

        let list = SuggestionValue::list(vec!["a".to_string(), "b".to_string()]);
        assert!(list.as_single().is_none());
        assert_eq!(list.as_list(), &["a", "b"]);
    }

    // ListSuggestion tests

    #[test]
    fn test_list_suggestion_new() {
        let list = ListSuggestion::new(SuggestionField::Tags);
        assert_eq!(list.field, SuggestionField::Tags);
        assert!(list.is_empty());
        assert_eq!(list.len(), 0);
        assert!(!list.expanded);
    }

    #[test]
    fn test_list_suggestion_from_existing_and_suggestions() {
        let existing = vec!["rust".to_string(), "cli".to_string()];
        let suggested = vec!["rust".to_string(), "tui".to_string()]; // "rust" is duplicate

        let list = ListSuggestion::from_existing_and_suggestions(
            SuggestionField::Tags,
            &existing,
            &suggested,
        );

        // Should have 3 items: rust, cli (existing), tui (suggested)
        assert_eq!(list.len(), 3);

        // First two should be existing (pre-accepted)
        assert!(list.items[0].is_existing());
        assert!(list.items[0].is_accepted());
        assert_eq!(list.items[0].value, "rust");

        // Third should be suggested (pending)
        assert!(!list.items[2].is_existing());
        assert!(list.items[2].is_pending());
        assert_eq!(list.items[2].value, "tui");
    }

    #[test]
    fn test_list_suggestion_case_insensitive_dedup() {
        let existing = vec!["Rust".to_string()];
        let suggested = vec!["rust".to_string(), "RUST".to_string()]; // both duplicate

        let list = ListSuggestion::from_existing_and_suggestions(
            SuggestionField::Tags,
            &existing,
            &suggested,
        );

        // Should have only 1 item (case-insensitive dedup)
        assert_eq!(list.len(), 1);
        assert_eq!(list.items[0].value, "Rust");
    }

    #[test]
    fn test_list_suggestion_navigation() {
        let mut list = ListSuggestion::from_existing_and_suggestions(
            SuggestionField::Tags,
            &["a".to_string(), "b".to_string(), "c".to_string()],
            &[],
        );

        assert_eq!(list.focused_index, 0);
        assert_eq!(list.focused_item().unwrap().value, "a");

        list.next_item();
        assert_eq!(list.focused_index, 1);
        assert_eq!(list.focused_item().unwrap().value, "b");

        list.next_item();
        list.next_item();
        // Should wrap around
        assert_eq!(list.focused_index, 0);

        list.prev_item();
        // Should wrap to end
        assert_eq!(list.focused_index, 2);
    }

    #[test]
    fn test_list_suggestion_accept_reject_focused() {
        let mut list = ListSuggestion::from_existing_and_suggestions(
            SuggestionField::Tags,
            &[],
            &["a".to_string(), "b".to_string()],
        );

        assert!(list.items[0].is_pending());

        list.accept_focused();
        assert!(list.items[0].is_accepted());

        list.next_item();
        list.reject_focused();
        assert!(list.items[1].is_rejected());
    }

    #[test]
    fn test_list_suggestion_accept_all() {
        let mut list = ListSuggestion::from_existing_and_suggestions(
            SuggestionField::Tags,
            &["existing".to_string()],
            &["a".to_string(), "b".to_string()],
        );

        assert_eq!(list.pending_count(), 2);
        assert_eq!(list.accepted_count(), 1); // existing is pre-accepted

        list.accept_all();

        assert_eq!(list.pending_count(), 0);
        assert_eq!(list.accepted_count(), 3);
    }

    #[test]
    fn test_list_suggestion_add_custom() {
        let mut list = ListSuggestion::from_existing_and_suggestions(
            SuggestionField::Tags,
            &["existing".to_string()],
            &[],
        );

        // Add new custom
        assert!(list.add_custom("custom"));
        assert_eq!(list.len(), 2);
        assert!(list.items[1].is_custom());
        assert!(list.items[1].is_accepted()); // Custom items are pre-accepted

        // Try to add duplicate (case-insensitive)
        assert!(!list.add_custom("CUSTOM"));
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn test_list_suggestion_accepted_values() {
        let mut list = ListSuggestion::from_existing_and_suggestions(
            SuggestionField::Tags,
            &["existing".to_string()],
            &["suggested".to_string()],
        );

        // Only existing is accepted initially
        let accepted = list.accepted_values();
        assert_eq!(accepted, vec!["existing".to_string()]);

        // Accept the suggested item
        list.next_item();
        list.accept_focused();

        let accepted = list.accepted_values();
        assert_eq!(
            accepted,
            vec!["existing".to_string(), "suggested".to_string()]
        );
    }

    #[test]
    fn test_list_suggestion_has_pending() {
        let mut list = ListSuggestion::from_existing_and_suggestions(
            SuggestionField::Tags,
            &["existing".to_string()],
            &["suggested".to_string()],
        );

        assert!(list.has_pending());
        assert!(!list.is_reviewed());

        list.accept_all();

        assert!(!list.has_pending());
        assert!(list.is_reviewed());
    }
}
