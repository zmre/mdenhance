# Research: TUI UX Improvements

**Feature**: 003-tui-ux-improvements
**Date**: 2026-01-26

## Research Tasks

### 1. Non-Blocking Async Pattern for Ratatui + Tokio

**Context**: Need to ensure UI remains responsive during model loading and inference operations.

**Decision**: Use tokio channels (`mpsc`) to communicate between background tasks and the main event loop.

**Rationale**:
- The existing codebase already uses tokio with `event-stream` feature in crossterm
- Current `handle_events()` awaits synchronously on each operation
- Model loading in `initialize()` and analysis in `analyze()` block the event loop
- Solution: Spawn background tasks with `tokio::spawn()`, use channels for progress/completion

**Implementation Pattern**:
```rust
// In AppState
background_task: Option<tokio::task::JoinHandle<Result<T>>>,
result_rx: Option<mpsc::Receiver<BackgroundResult>>,

// In event loop
async fn handle_events(&mut self) -> Result<()> {
    tokio::select! {
        // Handle user input (always responsive)
        event = self.event_stream.next().fuse() => { ... }

        // Check for background task completion (non-blocking)
        result = async {
            if let Some(rx) = &mut self.result_rx {
                rx.recv().await
            } else {
                std::future::pending().await
            }
        } => { ... }
    }
}
```

**Alternatives Considered**:
- `spawn_blocking` for CPU-bound work: Good for inference, but model loading involves network I/O
- Separate thread with crossbeam channels: Adds complexity, tokio channels are sufficient
- Arc<Mutex<>> shared state: More complex synchronization, channels are cleaner

**Best Practices**:
1. Use `tokio::select!` for multiplexing events and background results
2. Track task state in `ModelLoadingState` enum
3. Allow cancellation via `JoinHandle::abort()` when switching files
4. Debounce rapid operations (preview updates)

---

### 2. Preview-on-Focus Pattern

**Context**: Currently preview only updates on Enter press. Need to update on j/k navigation.

**Decision**: Trigger preview update in file tree focus change handler with debouncing.

**Rationale**:
- File tree already tracks focused item separately from selected item
- Focus change occurs on j/k, Enter commits selection
- Preview should follow focus for browsing, not just selection

**Implementation Pattern**:
```rust
// In file_tree focus change
fn on_focus_change(&mut self, new_focus: &Path) {
    self.preview_request = Some(PreviewRequest {
        path: new_focus.to_path_buf(),
        requested_at: Instant::now(),
    });
}

// In event loop (with debounce)
if let Some(req) = &self.preview_request {
    if req.requested_at.elapsed() > PREVIEW_DEBOUNCE_MS {
        self.load_preview(&req.path)?;
        self.preview_request = None;
    }
}
```

**Debounce Strategy**:
- 50ms debounce for rapid j/k navigation
- Cancel pending preview if new focus change occurs
- Skip preview load if preview pane is hidden

---

### 3. Item-Level Suggestion Selection

**Context**: Current `Suggestion` model stores entire lists. Need individual item status.

**Decision**: Introduce `SuggestionItem` struct for list elements with independent status.

**Rationale**:
- `SuggestionValue::List(Vec<String>)` treats list as atomic unit
- Need per-item accept/reject for tags, people, companies
- Title/Description remain single-value (no change needed)

**Data Model**:
```rust
/// Individual item within a list suggestion
pub struct SuggestionItem {
    pub value: String,
    pub status: SuggestionStatus,
    pub is_custom: bool,  // User-added vs LLM-suggested
}

/// Extended suggestion for list fields
pub struct ListSuggestion {
    pub field: SuggestionField,
    pub items: Vec<SuggestionItem>,
    pub current_values: Vec<String>,  // Existing frontmatter values
}
```

**Navigation Model**:
- Two-level navigation: suggestion-level (Tab) and item-level (j/k within expanded list)
- Visual: Expand/collapse list suggestions to show individual items
- Accept All: Bulk accept all pending items across all suggestions

---

### 4. Markdown Preview Rendering Quality

**Context**: Need attractive markdown preview with syntax highlighting.

**Decision**: Leverage existing `tui-markdown` crate with custom theme integration.

**Findings**:
- `tui-markdown` (already a dependency) provides basic rendering
- Current fallback renderer in `preview.rs` is minimal
- tui-markdown supports headings, lists, code blocks, emphasis, links

**Enhancements**:
1. Configure tui-markdown with theme colors from `theme.rs`
2. Add frontmatter rendering as key-value block with distinct styling
3. Ensure proper line wrapping and scroll handling

**Alternative Considered**:
- `termimad`: More features but heavier dependency
- Custom pulldown-cmark renderer: More control but reinventing wheel
- `syntect` for syntax highlighting: Overkill for preview, adds complexity

---

### 5. Frontmatter Merge Logic

**Context**: Current `apply_suggestions` replaces entire lists. Need to merge.

**Decision**: Modify `apply_suggestions` to merge new items with existing, avoiding duplicates.

**Implementation**:
```rust
pub fn apply_suggestions_merged(
    frontmatter: &mut Frontmatter,
    suggestions: &[ListSuggestion]
) -> usize {
    for suggestion in suggestions {
        let accepted_items: Vec<String> = suggestion.items
            .iter()
            .filter(|item| item.status.is_accepted())
            .map(|item| item.value.clone())
            .collect();

        // Merge with existing, deduplicate
        let existing = match suggestion.field {
            SuggestionField::Tags => &mut frontmatter.tags,
            SuggestionField::People => &mut frontmatter.people,
            SuggestionField::Companies => &mut frontmatter.companies,
            _ => continue,
        };

        for item in accepted_items {
            if !existing.iter().any(|e| e.eq_ignore_ascii_case(&item)) {
                existing.push(item);
            }
        }
    }
}
```

**Key Points**:
1. Case-insensitive duplicate detection
2. Preserve original order (existing first, then new)
3. Custom items treated same as LLM items once accepted

---

### 6. Mock Mode Detection and Display

**Context**: Need to show "MOCK" indicator when running with mock-llm feature.

**Decision**: Expose mock mode state through `LlmService::is_mock()` and display in status bar.

**Implementation**:
- `LlmService` already has `is_mock()` method
- Pass mock state to `StatusBar` during render
- Display "MOCK" in bright color when active

```rust
// In status bar render
if llm_service.is_mock() {
    spans.push(Span::styled(
        " MOCK ",
        Style::default().fg(Color::Yellow).bg(Color::Red).bold()
    ));
}
```

---

### 7. LLM Prompt for Tag Count

**Context**: Need to instruct LLM to suggest 3-5 tags.

**Decision**: Update system prompt in `llm.rs` to specify tag count constraint.

**Current Prompt** (line 1001-1022):
```
Guidelines:
- Tags: lowercase, hyphenated, relevant to content (max 10)
```

**Updated Prompt**:
```
Guidelines:
- Tags: lowercase, hyphenated, relevant to content (suggest 3-5 tags, no more)
- People: Full names mentioned in the content (no limit)
- Companies: Organization, project, or product names (no limit)
```

---

## Resolved Unknowns

| Unknown | Resolution |
|---------|------------|
| Async pattern for model ops | tokio channels + select! |
| Preview trigger point | Focus change in file tree |
| Item-level data model | New SuggestionItem struct |
| Markdown rendering approach | Enhanced tui-markdown usage |
| Merge vs replace for frontmatter | Merge with deduplication |
| Mock mode detection | LlmService::is_mock() already exists |
| Tag count in prompt | Update system prompt guideline |

## Dependencies and Risks

| Dependency | Risk | Mitigation |
|------------|------|------------|
| tui-markdown rendering quality | May not meet aesthetic goals | Fallback to enhanced custom renderer |
| tokio::select! complexity | Event handling bugs | Thorough integration testing |
| Backward compatibility | Existing suggestions format | Migration handled in UI layer |

## Next Steps

1. Create `data-model.md` with entity definitions
2. Define internal API contracts in `contracts/`
3. Generate `quickstart.md` for implementation guidance
