# Quickstart: TUI UX Improvements Implementation

**Feature**: 003-tui-ux-improvements
**Date**: 2026-01-26

## Overview

This guide provides the implementation order and key patterns for the TUI UX improvements feature. Follow the phases in order; each builds on the previous.

## Implementation Phases

### Phase 1: Data Model Foundation (No UI Changes)

**Goal**: Introduce new types without breaking existing functionality.

1. **Create `SuggestionItem` model** (`src/models/suggestion_item.rs`)
   - Define `SuggestionItem` struct
   - Define `ItemSource` enum
   - Add unit tests
   - Export from `src/models/mod.rs`

2. **Create `ListSuggestion` model** (extend `src/models/suggestion.rs`)
   - Define `ListSuggestion` struct
   - Implement navigation methods
   - Implement acceptance methods
   - Add unit tests

3. **Create `BackgroundMessage` and `TaskState`** (`src/models/background_task.rs`)
   - Define message enum
   - Define task state enum
   - Export from `src/models/mod.rs`

4. **Run tests**: `cargo test`

### Phase 2: Async Infrastructure (Internal Changes)

**Goal**: Enable non-blocking operations without changing UI behavior.

1. **Add channel fields to AppState** (`src/app.rs`)
   ```rust
   pub struct AppState {
       // ... existing fields ...
       bg_tx: mpsc::Sender<BackgroundMessage>,
       bg_rx: mpsc::Receiver<BackgroundMessage>,
       task_state: TaskState,
   }
   ```

2. **Refactor event loop to use `select!`**
   - Replace synchronous `next().await` with `select!`
   - Add branch for background message handling
   - Preserve all existing key handling

3. **Create background task spawning functions**
   - `start_model_loading()` - spawns model load task
   - `start_file_analysis()` - spawns analysis task
   - Both send progress/completion via channel

4. **Wire up model loading to use background task**
   - Remove `await` from `initialize()` in main flow
   - Use channel for completion notification

5. **Test**: Verify UI remains responsive during model load

### Phase 3: Preview-on-Focus (UI Behavior Change)

**Goal**: Preview updates when navigating, not just on Enter.

1. **Add preview request tracking to AppState**
   ```rust
   preview_request: Option<PreviewRequest>,
   ```

2. **Modify file tree focus handling**
   - On j/k navigation, set `preview_request`
   - Include timestamp for debouncing

3. **Add debounce check in event loop**
   - Check `preview_request.is_ready()` in select loop
   - Load preview when ready, clear request

4. **Skip preview if pane hidden**
   - Check `preview_state.is_visible()` before loading

5. **Test**: Navigate quickly with j/k, verify no jank

### Phase 4: Suggestions Refactor (Core Feature)

**Goal**: Enable item-level acceptance for list suggestions.

1. **Convert list suggestions to new model**
   - After analysis, create `ListSuggestion` for Tags/People/Companies
   - Preserve existing `Suggestion` for Title/Description

2. **Update SuggestionsPanel rendering**
   - Detect list vs single suggestions
   - Render list items with individual status icons
   - Show expand/collapse indicator

3. **Add list navigation mode**
   - Track expanded state
   - j/k within expanded list navigates items
   - a/y on item accepts that item only
   - Tab exits list, moves to next suggestion

4. **Update "Accept All" to include list items**
   - `A` key accepts all pending items in all lists

5. **Test**: Accept some tags, reject others, verify partial save

### Phase 5: Frontmatter Merge Logic

**Goal**: Preserve existing values when applying suggestions.

1. **Create `apply_suggestions_merged`** (`src/services/frontmatter.rs`)
   - Take both single and list suggestions
   - Merge list values with existing
   - Deduplicate case-insensitively

2. **Update save flow to use new function**
   - Collect accepted values from `ListSuggestion`
   - Pass to merge function

3. **Test**: File with existing tags, accept new tag, verify both present

### Phase 6: Custom Entry

**Goal**: Allow users to add their own items.

1. **Create `CustomEntryState`** (`src/ui/custom_entry.rs`)
   - Dialog state management
   - Text input handling (reuse editor patterns)

2. **Create custom entry widget rendering**
   - Popup dialog with field selector
   - Text input with cursor

3. **Add keybinding** (suggest `+` key)
   - When in suggestions panel, opens custom entry
   - Target field based on focused suggestion

4. **Handle confirmation**
   - Add item to appropriate `ListSuggestion`
   - Mark as custom source, pre-accepted

5. **Test**: Add custom tag, verify in save output

### Phase 7: Polish and Indicators

**Goal**: Visual polish and status indicators.

1. **Mock mode indicator** (`src/ui/status.rs`)
   - Check `llm_service.is_mock()`
   - Display "MOCK" badge in status bar

2. **Background task progress** (status bar)
   - Show loading spinner/progress
   - Show task description

3. **Help overlay completeness** (verify)
   - Ensure `s` save shortcut is listed (already present)
   - Add new shortcuts (`+` for custom entry)

4. **Preview rendering polish** (`src/ui/preview.rs`)
   - Review tui-markdown output
   - Adjust theme colors if needed

5. **Update LLM prompt** (`src/services/llm.rs`)
   - Change tag guideline to "3-5 tags"

### Phase 8: Integration Testing

1. **Create integration tests**
   - `tests/integration/async_operations.rs`
   - Test UI responsiveness during operations

2. **Manual testing scenarios**
   - Start app, navigate while model loads
   - Analyze file, switch file mid-analysis
   - Accept some tags, add custom, save
   - Verify existing metadata preserved

3. **Quality gates**
   - `cargo clippy -- -D warnings`
   - `cargo fmt --check`
   - `cargo test`

## Key Patterns

### Async Task Spawning

```rust
// Spawn background task
let (tx, rx) = mpsc::channel(16);
let handle = tokio::spawn(async move {
    let result = llm_service.analyze(&file).await;
    let _ = tx.send(BackgroundMessage::AnalysisComplete { ... }).await;
});
self.bg_rx = Some(rx);
```

### Event Loop Select

```rust
tokio::select! {
    event = self.event_stream.next().fuse() => {
        // Handle input immediately
    }
    msg = async { self.bg_rx.as_mut()?.recv().await } => {
        // Handle background completion
    }
}
```

### Debounced Preview

```rust
if let Some(req) = &self.preview_request {
    if req.is_ready() {
        self.load_preview(&req.path)?;
        self.preview_request = None;
    }
}
```

### List Item Navigation

```rust
// In list mode
match key.code {
    KeyCode::Char('j') => self.list_suggestion.next_item(),
    KeyCode::Char('k') => self.list_suggestion.prev_item(),
    KeyCode::Char('a') => self.list_suggestion.accept_focused(),
    KeyCode::Tab => self.exit_list_mode(),
    _ => {}
}
```

## Testing Commands

```bash
# Run all tests
cargo test

# Run with mock LLM (faster)
cargo test --features mock-llm

# Run specific test
cargo test test_list_suggestion_navigation

# Check lints
cargo clippy -- -D warnings

# Format check
cargo fmt --check
```

## Common Pitfalls

1. **Don't block in select!** - All branches must be async or instant
2. **Handle channel disconnect** - Sender may be dropped if task panics
3. **Clear old requests** - Cancel stale preview/analysis requests
4. **Case-insensitive dedup** - Tags should compare case-insensitively
5. **Preserve order** - Existing items should stay in original order

## Files Changed Summary

| File | Type | Changes |
|------|------|---------|
| `src/models/suggestion_item.rs` | NEW | SuggestionItem, ItemSource |
| `src/models/background_task.rs` | NEW | BackgroundMessage, TaskState |
| `src/ui/custom_entry.rs` | NEW | CustomEntryState, render |
| `src/models/suggestion.rs` | MODIFY | Add ListSuggestion |
| `src/app.rs` | MODIFY | Async event loop, channels |
| `src/services/frontmatter.rs` | MODIFY | Merge logic |
| `src/services/llm.rs` | MODIFY | Tag count prompt |
| `src/ui/suggestions.rs` | MODIFY | Item-level rendering |
| `src/ui/status.rs` | MODIFY | Mock indicator |
| `src/ui/preview.rs` | MODIFY | Debounced loading |
| `src/ui/help.rs` | MODIFY | Add new shortcuts |
| `src/input/keybindings.rs` | MODIFY | New key actions |
