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
        self.id == other.id
            && self.field == other.field
            && self.status == other.status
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
            Self::Accepted => "\u{2713}",  // checkmark
            Self::Rejected => "\u{2717}",  // x mark
            Self::Edited => "\u{270E}",    // pencil
        }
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
}
