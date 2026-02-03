# Implementation Plan: Smart Folder Recommendations

**Branch**: `004-folder-recommendations` | **Date**: 2026-01-27 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `/specs/004-folder-recommendations/spec.md`

## Summary

Implement AI-powered folder location recommendations for markdown files. The LLM analyzes file content and folder structure to suggest better locations. Key requirements from user input:
- **Separate LLM call** for location analysis (distinct from metadata extraction) with folder hierarchy in prompt
- **Async execution** so UI remains responsive during LLM calls
- **Sequential analysis**: metadata suggestions (title/tags/description) complete BEFORE location suggestion
- File-specific assets move with files; shared assets stay in place; all links update automatically

## Technical Context

**Language/Version**: Rust 2024 edition (1.75+)
**Primary Dependencies**: ratatui 0.30, crossterm 0.29, tokio 1.40, llama-cpp-2 0.1
**Storage**: Filesystem (markdown files, config at ~/.config/mdenhance/config.toml)
**Testing**: cargo test (unit + integration)
**Target Platform**: macOS/Linux terminal (CUDA optional)
**Project Type**: Single TUI application
**Performance Goals**: 60fps UI, async LLM calls, non-blocking file operations
**Constraints**: Small LLM context windows (constrained prompts), responsive UI during inference
**Scale/Scope**: Single user, local filesystem, unlimited markdown files

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Code Quality Standards | ✅ PASS | Existing patterns followed; clippy pedantic |
| II. Testing Requirements | ✅ PASS | Unit tests for new functions; integration tests for move workflow |
| III. User Experience Consistency | ✅ PASS | Same keybindings (y/n/e) as metadata suggestions |
| IV. Performance Requirements | ✅ PASS | Async LLM calls; UI non-blocking; channel communication |
| Rust & Ratatui Specific | ✅ PASS | PathBuf for paths; crossterm events; clean shutdown |

**Post-Phase-1 Re-check**: All gates pass. Design uses existing async patterns and extends current suggestion infrastructure.

## Project Structure

### Documentation (this feature)

```text
specs/004-folder-recommendations/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output (N/A - TUI, no API)
└── tasks.md             # Phase 2 output (/speckit.tasks)
```

### Source Code (repository root)

```text
src/
├── models/
│   ├── location.rs          # LocationSuggestion (EXISTS - extend)
│   ├── suggestion.rs        # SuggestionField::Location (ADD variant)
│   └── background_task.rs   # LocationAnalysisComplete message (ADD)
├── services/
│   ├── llm.rs               # analyze_location() (EXISTS - modify)
│   ├── file_mover.rs        # (EXISTS - use as-is)
│   ├── file_scanner.rs      # generate_folder_tree() (ADD function)
│   └── asset_tracker.rs     # (EXISTS - use as-is)
├── ui/
│   ├── suggestions.rs       # Location display (EXTEND)
│   ├── move_preview.rs      # Impact preview modal (NEW)
│   └── path_editor.rs       # Inline path editing (NEW)
└── app.rs                   # Two-phase analysis workflow (MODIFY)

tests/
├── integration/
│   └── file_move_test.rs    # End-to-end move tests (ADD)
└── unit/
    ├── location_test.rs     # Location suggestion tests (ADD)
    └── folder_tree_test.rs  # Folder tree generation tests (ADD)
```

**Structure Decision**: Single project following existing src/models, src/services, src/ui organization. New UI components for move preview and path editing.

## Complexity Tracking

> No Constitution violations. Design extends existing patterns.

| Decision | Rationale | Alternative Considered |
|----------|-----------|------------------------|
| Two-phase async analysis | Small LLM context windows; metadata needed for location prompt | Single combined call (rejected: too large for small models) |
| Separate BackgroundMessage variants | Clear separation of concerns; easier state management | Reuse existing AnalysisComplete (rejected: conflates metadata and location) |

---

## Architecture Overview

### Two-Phase Analysis Workflow

```
User selects file → Phase 1: Metadata Analysis (async)
                        ↓
                   Metadata suggestions displayed
                        ↓
                   Phase 2: Location Analysis (async, uses metadata)
                        ↓
                   Location suggestion added to panel
```

**Key Insight**: Location analysis uses title/tags from Phase 1 in its prompt, enabling better suggestions with minimal context window usage.

### Message Flow

```
┌──────────────────────────────────────────────────────────────┐
│                        App (main loop)                       │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │  tokio::select!                                         │ │
│  │    ├── Terminal events → handle_key_event()             │ │
│  │    ├── BackgroundMessage::AnalysisComplete              │ │
│  │    │     → display metadata → spawn location analysis   │ │
│  │    └── BackgroundMessage::LocationAnalysisComplete      │ │
│  │          → add location suggestion to panel             │ │
│  └─────────────────────────────────────────────────────────┘ │
└──────────────────────────────────────────────────────────────┘
         ↕ mpsc channel                    ↕ mpsc channel
┌────────────────────────┐        ┌─────────────────────────────┐
│   Metadata Analysis    │        │    Location Analysis        │
│   (tokio::spawn)       │        │    (tokio::spawn)           │
│                        │        │                             │
│  llm.analyze(&file)    │        │  generate_folder_tree()     │
│                        │        │  llm.analyze_location()     │
└────────────────────────┘        └─────────────────────────────┘
```

### UI State Transitions

```
Browse → [r key] → Analyzing Metadata → AnalysisComplete
                        ↓
                   Analyzing Location → LocationComplete
                        ↓
                      Review Mode
                        ↓
           [y on location] → Move Preview Modal
                        ↓
              [Enter confirm] → Executing Move
                        ↓
                   Move Complete → Browse (file at new location)
```

---

## Implementation Components

### 1. Extended BackgroundMessage Enum

```rust
// In src/models/background_task.rs
pub enum BackgroundMessage {
    // Existing...
    AnalysisComplete { path: PathBuf, suggestions: Vec<Suggestion> },
    AnalysisError { path: PathBuf, error: String },

    // NEW: Location-specific messages
    LocationAnalysisStarted { path: PathBuf },
    LocationAnalysisComplete {
        path: PathBuf,
        suggestion: Option<LocationSuggestion>
    },
    LocationAnalysisError { path: PathBuf, error: String },

    // NEW: Move execution messages
    MoveStarted { source: PathBuf, destination: PathBuf },
    MoveProgress { step: MoveStep, total_steps: usize },
    MoveComplete { result: MoveResult },
    MoveError { error: String, rolled_back: bool },
}

pub enum MoveStep {
    UpdatingReferences,
    MovingFile,
    MovingAssets,
    UpdatingAssetReferences,
}
```

### 2. Two-Phase Analysis in App

```rust
// In src/app.rs

/// Phase 1: Start metadata analysis
fn start_file_analysis(&mut self, file: MarkdownFile) {
    // Existing implementation spawns metadata analysis
    // On completion, handle_analysis_complete triggers Phase 2
}

/// Handle metadata analysis completion - trigger location analysis
fn handle_analysis_complete(&mut self, path: PathBuf, suggestions: Vec<Suggestion>) {
    // 1. Validate path matches current file
    // 2. Update suggestions panel with metadata
    // 3. Start location analysis (Phase 2)
    self.start_location_analysis(path.clone());
}

/// Phase 2: Start location analysis (separate LLM call)
fn start_location_analysis(&mut self, path: PathBuf) {
    let file = /* get current file */;
    let root = self.state.root_dir.clone();
    let llm_service = Arc::clone(&self.llm_service);
    let bg_tx = self.bg_tx.clone();

    // Generate folder tree (sync, fast)
    let folder_tree = generate_folder_tree(&root, 3);

    // Get metadata from current suggestions for context
    let title = self.state.suggestions_panel.get_accepted_title();
    let tags = self.state.suggestions_panel.get_accepted_tags();

    tokio::spawn(async move {
        let result = {
            let service = llm_service.lock().await;
            service.analyze_location(&file, &folder_tree, &root).await
        };

        match result {
            Ok(suggestion) => {
                let _ = bg_tx.send(BackgroundMessage::LocationAnalysisComplete {
                    path,
                    suggestion,
                }).await;
            }
            Err(e) => {
                let _ = bg_tx.send(BackgroundMessage::LocationAnalysisError {
                    path,
                    error: e.to_string(),
                }).await;
            }
        }
    });
}
```

### 3. Folder Tree Generation

```rust
// In src/services/file_scanner.rs

/// Generate a text representation of the folder structure for LLM context.
///
/// Depth-limited to preserve LLM context window.
pub fn generate_folder_tree(root: &Path, max_depth: usize) -> String {
    let mut result = String::new();
    generate_folder_tree_recursive(root, root, 0, max_depth, &mut result);
    result
}

fn generate_folder_tree_recursive(
    root: &Path,
    current: &Path,
    depth: usize,
    max_depth: usize,
    result: &mut String,
) {
    if depth > max_depth {
        return;
    }

    let indent = "  ".repeat(depth);
    let name = current.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| ".".to_string());

    result.push_str(&format!("{}{}/\n", indent, name));

    // Read directory entries, sorted alphabetically
    if let Ok(entries) = std::fs::read_dir(current) {
        let mut dirs: Vec<_> = entries
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().ok().map(|t| t.is_dir()).unwrap_or(false))
            .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
            .collect();

        dirs.sort_by_key(|e| e.file_name());

        for entry in dirs {
            generate_folder_tree_recursive(root, &entry.path(), depth + 1, max_depth, result);
        }
    }
}
```

### 4. Location Suggestion Display

```rust
// In src/ui/suggestions.rs - extend render logic

impl SuggestionsPanel {
    /// Add location suggestion to display (called after location analysis)
    pub fn set_location_suggestion(&mut self, suggestion: Option<LocationSuggestion>) {
        self.location_suggestion = suggestion;
    }

    /// Render location as final suggestion item
    fn render_location_suggestion(&self, lines: &mut Vec<Line>) {
        if let Some(ref loc) = self.location_suggestion {
            let is_focused = self.focused_index == self.suggestions.len();
            let status_symbol = match loc.status {
                SuggestionStatus::Accepted => "✓",
                SuggestionStatus::Rejected => "✗",
                SuggestionStatus::Pending => " ",
            };

            // Header line
            let header = if is_focused {
                Line::from(vec![
                    Span::styled("> ", Style::default().fg(Color::Cyan)),
                    Span::styled(format!("[{}] ", status_symbol), Style::default()),
                    Span::styled("Location", Style::default().bold().fg(Color::Cyan)),
                ])
            } else {
                Line::from(format!("  [{}] Location", status_symbol))
            };
            lines.push(header);

            // Current path
            let current = loc.current_path.display().to_string();
            lines.push(Line::styled(
                format!("    - {}", current),
                Style::default().fg(Color::Red),
            ));

            // Suggested path
            let suggested = loc.suggested_path.display().to_string();
            lines.push(Line::styled(
                format!("    + {}", suggested),
                Style::default().fg(Color::Green),
            ));

            // Reasoning (dim, wrapped)
            lines.push(Line::styled(
                format!("    {}", loc.reasoning),
                Style::default().fg(Color::DarkGray).italic(),
            ));
        }
    }
}
```

### 5. Move Preview Modal

```rust
// NEW: src/ui/move_preview.rs

pub struct MovePreviewModal {
    operation: MoveOperation,
    scroll_offset: usize,
    confirmed: bool,
}

impl MovePreviewModal {
    pub fn new(operation: MoveOperation) -> Self {
        Self {
            operation,
            scroll_offset: 0,
            confirmed: false,
        }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        // Render modal overlay
        let block = Block::default()
            .title(" Move Preview ")
            .borders(Borders::ALL)
            .style(Style::default().bg(Color::Black));

        let inner = block.inner(area);
        frame.render_widget(Clear, area);
        frame.render_widget(block, area);

        let mut lines = vec![];

        // Source → Destination
        lines.push(Line::styled("Moving:", Style::default().bold()));
        lines.push(Line::styled(
            format!("  From: {}", self.operation.source.display()),
            Style::default().fg(Color::Red),
        ));
        lines.push(Line::styled(
            format!("  To:   {}", self.operation.destination.display()),
            Style::default().fg(Color::Green),
        ));
        lines.push(Line::raw(""));

        // Affected references
        if !self.operation.affected_references.is_empty() {
            lines.push(Line::styled(
                format!("Files with links to update ({}):",
                    self.operation.affected_references.len()),
                Style::default().bold(),
            ));
            for affected in &self.operation.affected_references {
                let name = affected.source_file_name().unwrap_or("unknown");
                lines.push(Line::styled(
                    format!("  • {}", name),
                    Style::default().fg(Color::Yellow),
                ));
            }
            lines.push(Line::raw(""));
        }

        // Assets to move
        if !self.operation.assets_to_move.is_empty() {
            lines.push(Line::styled(
                format!("Assets moving with file ({}):",
                    self.operation.assets_to_move.len()),
                Style::default().bold(),
            ));
            for asset in &self.operation.assets_to_move {
                let name = asset.source.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "unknown".to_string());
                lines.push(Line::styled(
                    format!("  • {}", name),
                    Style::default().fg(Color::Blue),
                ));
            }
            lines.push(Line::raw(""));
        }

        // Instructions
        lines.push(Line::raw(""));
        lines.push(Line::styled(
            "Press Enter to confirm, Esc to cancel",
            Style::default().fg(Color::DarkGray),
        ));

        let paragraph = Paragraph::new(lines)
            .scroll((self.scroll_offset as u16, 0));
        frame.render_widget(paragraph, inner);
    }
}
```

### 6. Path Editor Component

```rust
// NEW: src/ui/path_editor.rs

pub struct PathEditor {
    input: String,
    cursor: usize,
    completions: Vec<PathBuf>,
    completion_index: Option<usize>,
    base_dir: PathBuf,
}

impl PathEditor {
    pub fn new(initial_path: &Path, base_dir: PathBuf) -> Self {
        let input = initial_path.display().to_string();
        Self {
            cursor: input.len(),
            input,
            completions: vec![],
            completion_index: None,
            base_dir,
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> PathEditorAction {
        match key.code {
            KeyCode::Enter => PathEditorAction::Confirm(PathBuf::from(&self.input)),
            KeyCode::Esc => PathEditorAction::Cancel,
            KeyCode::Tab => {
                self.cycle_completion();
                PathEditorAction::Continue
            }
            KeyCode::Char(c) => {
                self.insert_char(c);
                self.update_completions();
                PathEditorAction::Continue
            }
            KeyCode::Backspace => {
                self.delete_char();
                self.update_completions();
                PathEditorAction::Continue
            }
            KeyCode::Left => {
                self.move_cursor_left();
                PathEditorAction::Continue
            }
            KeyCode::Right => {
                self.move_cursor_right();
                PathEditorAction::Continue
            }
            _ => PathEditorAction::Continue,
        }
    }

    fn update_completions(&mut self) {
        let partial = PathBuf::from(&self.input);
        let parent = partial.parent().unwrap_or(&self.base_dir);

        self.completions = std::fs::read_dir(parent)
            .ok()
            .map(|entries| {
                entries
                    .filter_map(|e| e.ok())
                    .filter(|e| e.file_type().ok().map(|t| t.is_dir()).unwrap_or(false))
                    .map(|e| e.path())
                    .filter(|p| {
                        p.to_string_lossy()
                            .starts_with(&self.input)
                    })
                    .collect()
            })
            .unwrap_or_default();

        self.completion_index = None;
    }
}

pub enum PathEditorAction {
    Continue,
    Confirm(PathBuf),
    Cancel,
}
```

---

## Testing Strategy

### Unit Tests

1. **Folder tree generation** (`tests/unit/folder_tree_test.rs`)
   - Max depth limiting
   - Hidden folder filtering
   - Empty directory handling

2. **Location suggestion** (`tests/unit/location_test.rs`)
   - Status transitions (pending → accepted/rejected)
   - Affected reference calculations
   - Path validation

3. **Path editor** (`tests/unit/path_editor_test.rs`)
   - Input handling
   - Completion cycling
   - Edge cases (empty, root path)

### Integration Tests

1. **Full move workflow** (`tests/integration/file_move_test.rs`)
   - Setup test directory with markdown files and links
   - Execute move operation
   - Verify: file moved, links updated, assets relocated
   - Verify: rollback on failure

2. **Two-phase analysis** (`tests/integration/analysis_test.rs`)
   - Mock LLM responses
   - Verify metadata completes before location
   - Verify location prompt includes metadata

---

## Key Keybindings

| Key | Context | Action |
|-----|---------|--------|
| `r` | Browse, file selected | Start analysis (Phase 1 → Phase 2) |
| `y` | Review, location focused | Accept location suggestion → show preview |
| `n` | Review, location focused | Reject location suggestion |
| `e` | Review, location focused | Edit destination path |
| `m` | Review, no location | Manually set destination |
| `Enter` | Move preview | Confirm and execute move |
| `Esc` | Move preview | Cancel, return to review |
| `j/k` | Move preview | Scroll preview content |

---

## Risk Mitigation

| Risk | Mitigation |
|------|------------|
| LLM suggests non-existent folder | FileMover creates directories; validation in preview |
| LLM context overflow | Folder tree depth-limited to 3; prompt carefully sized |
| UI freezes during LLM call | All LLM calls are async with channel communication |
| Move operation partially fails | FileMover already has rollback; enhanced error messages |
| User confusion about two-phase | Status shows "Analyzing metadata..." then "Analyzing location..." |
