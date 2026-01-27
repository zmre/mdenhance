# Data Model: TUI UX Improvements

**Feature**: 003-tui-ux-improvements
**Date**: 2026-01-26

## Entity Definitions

### 1. SuggestionItem (NEW)

An individual element within a list suggestion with independent acceptance status.

**Location**: `src/models/suggestion_item.rs`

```rust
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
        matches!(self.status, SuggestionStatus::Accepted | SuggestionStatus::Edited)
    }
}
```

**Validation Rules**:
- `value` must be non-empty after trimming
- Duplicate detection is case-insensitive

**State Transitions**:
```
                ┌──────────┐
    ┌──────────►│ Pending  │◄──────────┐
    │           └────┬─────┘           │
    │                │                 │
    │        ┌───────┴───────┐         │
    │        ▼               ▼         │
    │   ┌─────────┐    ┌──────────┐    │
    │   │Accepted │    │ Rejected │    │
    │   └────┬────┘    └──────────┘    │
    │        │                         │
    │        ▼                         │
    │   ┌─────────┐                    │
    └───│ Edited  │────────────────────┘
        └─────────┘
```

---

### 2. ListSuggestion (NEW)

Extended suggestion for list-type fields with item-level control.

**Location**: `src/models/suggestion.rs` (extend existing module)

```rust
/// A suggestion for a list-type field (tags, people, companies)
/// with item-level acceptance control.
#[derive(Debug, Clone)]
pub struct ListSuggestion {
    /// Which list field this affects
    pub field: SuggestionField,

    /// Individual items with independent status
    pub items: Vec<SuggestionItem>,

    /// Currently focused item index for navigation
    pub focused_index: usize,

    /// Whether the list is expanded in the UI
    pub expanded: bool,
}

impl ListSuggestion {
    /// Create from LLM-suggested values, incorporating existing values
    pub fn from_suggested(
        field: SuggestionField,
        suggested: Vec<String>,
        existing: Vec<String>,
    ) -> Self {
        let mut items: Vec<SuggestionItem> = existing
            .into_iter()
            .map(SuggestionItem::existing)
            .collect();

        for value in suggested {
            // Skip if already exists (case-insensitive)
            if !items.iter().any(|i| i.value.eq_ignore_ascii_case(&value)) {
                items.push(SuggestionItem::suggested(value));
            }
        }

        Self {
            field,
            items,
            focused_index: 0,
            expanded: false,
        }
    }

    /// Add a custom item
    pub fn add_custom(&mut self, value: String) {
        if !value.trim().is_empty()
            && !self.items.iter().any(|i| i.value.eq_ignore_ascii_case(&value))
        {
            self.items.push(SuggestionItem::custom(value));
        }
    }

    /// Accept all pending items
    pub fn accept_all(&mut self) {
        for item in &mut self.items {
            if matches!(item.status, SuggestionStatus::Pending) {
                item.accept();
            }
        }
    }

    /// Get count of pending items
    pub fn pending_count(&self) -> usize {
        self.items.iter().filter(|i| matches!(i.status, SuggestionStatus::Pending)).count()
    }

    /// Get accepted values for frontmatter
    pub fn accepted_values(&self) -> Vec<String> {
        self.items
            .iter()
            .filter(|i| i.is_accepted())
            .map(|i| i.value.clone())
            .collect()
    }

    /// Navigate to next item
    pub fn next_item(&mut self) {
        if !self.items.is_empty() {
            self.focused_index = (self.focused_index + 1) % self.items.len();
        }
    }

    /// Navigate to previous item
    pub fn prev_item(&mut self) {
        if !self.items.is_empty() {
            self.focused_index = self.focused_index.checked_sub(1)
                .unwrap_or(self.items.len() - 1);
        }
    }

    /// Get currently focused item
    pub fn focused_item(&self) -> Option<&SuggestionItem> {
        self.items.get(self.focused_index)
    }

    /// Get mutable reference to focused item
    pub fn focused_item_mut(&mut self) -> Option<&mut SuggestionItem> {
        self.items.get_mut(self.focused_index)
    }
}
```

---

### 3. BackgroundTask (NEW)

Tracks async operations for model loading and file analysis.

**Location**: `src/models/background_task.rs`

```rust
/// Type of background operation
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskType {
    /// Loading a model from disk/network
    ModelLoading { model_id: String },
    /// Analyzing a file for suggestions
    FileAnalysis { path: PathBuf },
    /// Switching to a different model
    ModelSwitch { from: String, to: String },
}

/// State of a background task
#[derive(Debug, Clone)]
pub enum TaskState {
    /// Task is running
    Running {
        task_type: TaskType,
        started_at: Instant,
        progress: Option<f32>,
        message: Option<String>,
    },
    /// Task completed successfully
    Completed {
        task_type: TaskType,
        duration: Duration,
    },
    /// Task failed with error
    Failed {
        task_type: TaskType,
        error: String,
    },
    /// No task running
    Idle,
}

impl TaskState {
    pub fn is_running(&self) -> bool {
        matches!(self, Self::Running { .. })
    }

    pub fn progress_display(&self) -> Option<String> {
        match self {
            Self::Running { progress, message, .. } => {
                let pct = progress.map(|p| format!("{:.0}%", p * 100.0));
                match (pct, message) {
                    (Some(p), Some(m)) => Some(format!("{} - {}", p, m)),
                    (Some(p), None) => Some(p),
                    (None, Some(m)) => Some(m.clone()),
                    (None, None) => Some("Processing...".to_string()),
                }
            }
            Self::Failed { error, .. } => Some(format!("Error: {}", error)),
            _ => None,
        }
    }
}
```

---

### 4. PreviewRequest (NEW)

Debounced preview loading request.

**Location**: `src/ui/preview.rs` (extend existing)

```rust
/// Request to load a preview, with debouncing support
#[derive(Debug, Clone)]
pub struct PreviewRequest {
    /// Path to the file to preview
    pub path: PathBuf,
    /// When the request was made
    pub requested_at: Instant,
}

/// Debounce duration for preview requests
pub const PREVIEW_DEBOUNCE_MS: u64 = 50;

impl PreviewRequest {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            requested_at: Instant::now(),
        }
    }

    /// Check if enough time has passed for debounce
    pub fn is_ready(&self) -> bool {
        self.requested_at.elapsed() >= Duration::from_millis(PREVIEW_DEBOUNCE_MS)
    }
}
```

---

### 5. CustomEntryState (NEW)

State for the custom item entry dialog.

**Location**: `src/ui/custom_entry.rs`

```rust
/// Target field for custom entry
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomEntryTarget {
    Tags,
    People,
    Companies,
}

/// State for the custom item entry overlay
#[derive(Debug, Clone)]
pub struct CustomEntryState {
    /// Whether the dialog is visible
    pub visible: bool,
    /// Target field for the entry
    pub target: CustomEntryTarget,
    /// Current input text
    pub input: String,
    /// Cursor position in input
    pub cursor: usize,
}

impl CustomEntryState {
    pub fn new() -> Self {
        Self {
            visible: false,
            target: CustomEntryTarget::Tags,
            input: String::new(),
            cursor: 0,
        }
    }

    /// Open the dialog for a specific field
    pub fn open(&mut self, target: CustomEntryTarget) {
        self.visible = true;
        self.target = target;
        self.input.clear();
        self.cursor = 0;
    }

    /// Close and clear the dialog
    pub fn close(&mut self) {
        self.visible = false;
        self.input.clear();
        self.cursor = 0;
    }

    /// Get the entered value (trimmed)
    pub fn value(&self) -> &str {
        self.input.trim()
    }

    /// Check if input is valid (non-empty)
    pub fn is_valid(&self) -> bool {
        !self.value().is_empty()
    }
}
```

---

## Entity Relationships

```
┌─────────────────────────────────────────────────────────────┐
│                        AppState                              │
├─────────────────────────────────────────────────────────────┤
│ file_tree: FileTree                                          │
│ preview_state: PreviewState                                  │
│ preview_request: Option<PreviewRequest>  ◄── NEW             │
│ suggestions_panel: SuggestionsPanel                          │
│ list_suggestions: Vec<ListSuggestion>    ◄── NEW             │
│ custom_entry: CustomEntryState           ◄── NEW             │
│ background_task: TaskState               ◄── NEW             │
│ llm_service: LlmService                                      │
└─────────────────────────────────────────────────────────────┘
           │
           │ contains
           ▼
┌─────────────────────────────────────────────────────────────┐
│                     ListSuggestion                           │
├─────────────────────────────────────────────────────────────┤
│ field: SuggestionField                                       │
│ items: Vec<SuggestionItem>                                   │
│ focused_index: usize                                         │
│ expanded: bool                                               │
└─────────────────────────────────────────────────────────────┘
           │
           │ contains
           ▼
┌─────────────────────────────────────────────────────────────┐
│                    SuggestionItem                            │
├─────────────────────────────────────────────────────────────┤
│ value: String                                                │
│ status: SuggestionStatus                                     │
│ source: ItemSource                                           │
└─────────────────────────────────────────────────────────────┘
```

## Migration Notes

The existing `Suggestion` struct and `SuggestionValue::List` remain for backward compatibility with single-value fields (Title, Description). The new `ListSuggestion` is used specifically for Tags, People, and Companies to enable item-level control.

During analysis:
1. LLM returns `MetadataResponse` (unchanged)
2. Convert to `Suggestion` for Title/Description (unchanged)
3. Convert to `ListSuggestion` for Tags/People/Companies (new path)

During save:
1. Apply `Suggestion` for single values (unchanged)
2. Apply `ListSuggestion.accepted_values()` for lists (new merge logic)
