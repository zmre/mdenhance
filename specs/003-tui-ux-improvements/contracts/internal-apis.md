# Internal API Contracts: TUI UX Improvements

**Feature**: 003-tui-ux-improvements
**Date**: 2026-01-26

## Overview

This document defines the internal API contracts between modules for the TUI UX improvements. These are Rust function signatures and trait definitions, not REST APIs.

---

## 1. Async Task Management API

### Location: `src/app.rs`

```rust
/// Message types for background task communication
pub enum BackgroundMessage {
    /// Model loading progress update
    ModelProgress { progress: f32, message: String },
    /// Model loading completed
    ModelReady { model_id: String, load_time_secs: f32 },
    /// Model loading failed
    ModelError { model_id: String, error: String },
    /// File analysis completed
    AnalysisComplete { path: PathBuf, suggestions: Vec<Suggestion> },
    /// File analysis failed
    AnalysisError { path: PathBuf, error: String },
}

/// Start model loading in background
/// Returns immediately, sends progress via channel
pub fn start_model_loading(
    &mut self,
    model_id: &str,
) -> Result<()>;

/// Start file analysis in background
/// Returns immediately, sends result via channel
pub fn start_file_analysis(
    &mut self,
    file: MarkdownFile,
) -> Result<()>;

/// Cancel any in-flight analysis (e.g., when switching files)
pub fn cancel_analysis(&mut self);

/// Check if a background task is running
pub fn is_background_task_running(&self) -> bool;
```

### Event Loop Integration

```rust
/// Modified event loop with select!
pub async fn handle_events(&mut self) -> Result<()> {
    tokio::select! {
        // User input - highest priority
        event = self.event_stream.next().fuse() => {
            if let Some(Ok(Event::Key(key))) = event {
                self.handle_key_event(key).await?;
            }
        }

        // Background task messages
        msg = self.bg_rx.recv() => {
            if let Some(msg) = msg {
                self.handle_background_message(msg).await?;
            }
        }

        // Preview debounce timer
        _ = self.preview_timer() => {
            self.process_preview_request()?;
        }
    }
    Ok(())
}
```

---

## 2. Preview-on-Focus API

### Location: `src/ui/file_tree.rs`

```rust
/// Callback type for focus change events
pub type OnFocusChange = Box<dyn Fn(&Path) + Send>;

impl FileTree {
    /// Register a callback for focus changes
    pub fn on_focus_change(&mut self, callback: OnFocusChange);

    /// Get the currently focused path (may differ from selected)
    pub fn focused_path(&self) -> Option<&Path>;

    /// Check if focus changed since last check
    pub fn take_focus_change(&mut self) -> Option<PathBuf>;
}
```

### Location: `src/ui/preview.rs`

```rust
impl PreviewState {
    /// Request a preview load (debounced)
    pub fn request_preview(&mut self, path: PathBuf);

    /// Process pending request if debounce elapsed
    /// Returns path to load if ready
    pub fn take_ready_request(&mut self) -> Option<PathBuf>;

    /// Cancel any pending request
    pub fn cancel_request(&mut self);

    /// Check if preview pane is visible
    pub fn is_visible(&self) -> bool;
}
```

---

## 3. Item-Level Suggestion API

### Location: `src/models/suggestion.rs`

```rust
impl ListSuggestion {
    // Navigation
    pub fn next_item(&mut self);
    pub fn prev_item(&mut self);
    pub fn focused_item(&self) -> Option<&SuggestionItem>;
    pub fn focused_item_mut(&mut self) -> Option<&mut SuggestionItem>;

    // Actions on focused item
    pub fn accept_focused(&mut self) -> bool;
    pub fn reject_focused(&mut self) -> bool;

    // Bulk actions
    pub fn accept_all(&mut self);
    pub fn reject_all_pending(&mut self);

    // Custom entries
    pub fn add_custom(&mut self, value: String) -> bool;

    // Queries
    pub fn pending_count(&self) -> usize;
    pub fn accepted_values(&self) -> Vec<String>;
    pub fn has_changes(&self) -> bool;
}
```

### Location: `src/ui/suggestions.rs`

```rust
impl SuggestionsPanel {
    /// Get the currently focused list suggestion (if a list field is focused)
    pub fn focused_list(&self) -> Option<&ListSuggestion>;
    pub fn focused_list_mut(&mut self) -> Option<&mut ListSuggestion>;

    /// Check if we're navigating within a list (expanded state)
    pub fn is_in_list_mode(&self) -> bool;

    /// Enter list navigation mode
    pub fn enter_list_mode(&mut self);

    /// Exit list navigation mode
    pub fn exit_list_mode(&mut self);

    /// Navigate within list
    pub fn list_next(&mut self);
    pub fn list_prev(&mut self);

    /// Accept/reject current item
    pub fn accept_current(&mut self);
    pub fn reject_current(&mut self);

    /// Open custom entry for current list
    pub fn open_custom_entry(&mut self) -> Option<CustomEntryTarget>;
}
```

---

## 4. Custom Entry API

### Location: `src/ui/custom_entry.rs`

```rust
impl CustomEntryState {
    // Lifecycle
    pub fn open(&mut self, target: CustomEntryTarget);
    pub fn close(&mut self);
    pub fn is_visible(&self) -> bool;

    // Input handling
    pub fn insert_char(&mut self, c: char);
    pub fn backspace(&mut self);
    pub fn delete(&mut self);
    pub fn move_cursor_left(&mut self);
    pub fn move_cursor_right(&mut self);
    pub fn move_cursor_start(&mut self);
    pub fn move_cursor_end(&mut self);

    // Result
    pub fn value(&self) -> &str;
    pub fn is_valid(&self) -> bool;
    pub fn target(&self) -> CustomEntryTarget;
    pub fn take_value(&mut self) -> Option<(CustomEntryTarget, String)>;
}
```

---

## 5. Frontmatter Merge API

### Location: `src/services/frontmatter.rs`

```rust
/// Apply suggestions with merge semantics (preserves existing values)
///
/// # Arguments
/// * `frontmatter` - Mutable reference to frontmatter to update
/// * `single_suggestions` - Title/Description suggestions (replace semantics)
/// * `list_suggestions` - Tags/People/Companies suggestions (merge semantics)
///
/// # Returns
/// Number of changes applied
pub fn apply_suggestions_merged(
    frontmatter: &mut Frontmatter,
    single_suggestions: &[Suggestion],
    list_suggestions: &[ListSuggestion],
) -> usize;

/// Merge new values into existing list, avoiding duplicates
///
/// # Arguments
/// * `existing` - Current values in frontmatter
/// * `new_values` - Values to add
///
/// # Returns
/// Number of items added
fn merge_list_values(existing: &mut Vec<String>, new_values: &[String]) -> usize {
    let mut added = 0;
    for value in new_values {
        if !existing.iter().any(|e| e.eq_ignore_ascii_case(value)) {
            existing.push(value.clone());
            added += 1;
        }
    }
    added
}
```

---

## 6. LLM Service Extensions

### Location: `src/services/llm.rs`

```rust
impl LlmService {
    /// Check if running in mock mode
    pub fn is_mock(&self) -> bool;  // Already exists

    /// Get current model ID (for display)
    pub fn current_model_id(&self) -> Option<&str>;

    /// Analyze with callback for progress (non-blocking wrapper)
    pub fn analyze_nonblocking(
        &self,
        file: MarkdownFile,
        progress_tx: mpsc::Sender<BackgroundMessage>,
    ) -> JoinHandle<()>;
}
```

### Updated System Prompt (Tag Count)

```rust
pub fn system_prompt() -> &'static str {
    r#"You are a metadata extraction assistant for markdown files...

Guidelines:
- Tags: lowercase, hyphenated, relevant to content (suggest exactly 3-5 tags)
- People: Full names mentioned in the content (suggest all found, no limit)
- Companies: Organization, project, or product names (suggest all found, no limit)
..."#
}
```

---

## 7. Status Bar Extensions

### Location: `src/ui/status.rs`

```rust
/// Context for rendering the status bar
pub struct StatusContext<'a> {
    pub mode: AppMode,
    pub file_count: usize,
    pub selected_count: usize,
    pub suggestion_summary: Option<SuggestionSummary>,
    pub model_state: &'a ModelLoadingState,
    pub background_task: &'a TaskState,
    pub is_mock_mode: bool,  // NEW
}

pub struct SuggestionSummary {
    pub total: usize,
    pub pending: usize,
    pub accepted: usize,
    pub rejected: usize,
}

impl StatusBar {
    /// Render the status bar with all context
    pub fn render(&self, frame: &mut Frame, area: Rect, ctx: &StatusContext);
}
```

---

## 8. Help Overlay Completeness

### Location: `src/ui/help.rs`

```rust
/// Get all keybindings including new ones
pub fn get_keybindings() -> Vec<KeyBinding> {
    vec![
        // ... existing bindings ...

        // NEW: Custom entry
        KeyBinding {
            keys: "+",
            description: "Add custom tag/person/company",
            category: KeyCategory::Review,
        },

        // NEW: List navigation (when in list mode)
        KeyBinding {
            keys: "j/k (in list)",
            description: "Navigate within list",
            category: KeyCategory::Review,
        },

        // Ensure save is documented (already present but verify)
        KeyBinding {
            keys: "s / Ctrl+s",
            description: "Save changes",
            category: KeyCategory::Application,
        },
    ]
}
```

---

## Error Handling Contracts

### New Error Variants

```rust
// In src/error.rs
pub enum AppError {
    // ... existing variants ...

    /// Background task was cancelled
    TaskCancelled,

    /// Background task timed out
    TaskTimeout { task: String, timeout_secs: u64 },

    /// Duplicate item in list
    DuplicateItem { field: String, value: String },
}
```

---

## Testing Contracts

### Unit Test Requirements

```rust
#[cfg(test)]
mod tests {
    // SuggestionItem tests
    #[test] fn test_suggestion_item_accept_reject();
    #[test] fn test_suggestion_item_sources();

    // ListSuggestion tests
    #[test] fn test_list_suggestion_navigation();
    #[test] fn test_list_suggestion_accept_all();
    #[test] fn test_list_suggestion_custom_entry();
    #[test] fn test_list_suggestion_duplicate_detection();

    // Frontmatter merge tests
    #[test] fn test_merge_preserves_existing();
    #[test] fn test_merge_deduplicates();
    #[test] fn test_merge_case_insensitive();
}
```

### Integration Test Requirements

```rust
#[tokio::test]
async fn test_ui_responsive_during_model_load();

#[tokio::test]
async fn test_preview_updates_on_focus();

#[tokio::test]
async fn test_analysis_cancellation();
```
