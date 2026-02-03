# Tasks: Smart Folder Recommendations

**Feature**: 004-folder-recommendations
**Generated**: 2026-01-27
**Source**: [plan.md](./plan.md), [spec.md](./spec.md)

## Task Summary

| User Story | Tasks | Status |
|------------|-------|--------|
| US1 - View and Accept AI Folder Recommendation | 8 | Complete |
| US2 - Preview Move Impact Before Execution | 4 | Complete |
| US3 - Execute Move with Automatic Link Updates | 5 | Complete |
| US4 - Edit or Specify Custom Destination | 4 | Complete |
| US5 - View Folder Structure Context | 2 | Complete |
| Testing & Integration | 4 | Complete |

**Total Tasks**: 27

---

## Dependency Graph

```
US1 (Core infrastructure)
 ├── T1.1 BackgroundMessage variants
 ├── T1.2 MoveStep enum
 ├── T1.3 AnalysisPhase enum
 ├── T1.4 generate_folder_tree()
 ├── T1.5 start_location_analysis()
 ├── T1.6 handle location messages
 ├── T1.7 SuggestionsPanel location display
 └── T1.8 Keybinding handling
        │
        ▼
US2 (Move preview)
 ├── T2.1 MovePreviewState
 ├── T2.2 MovePreviewModal widget
 ├── T2.3 Modal key handling
 └── T2.4 FileMover integration
        │
        ▼
US3 (Move execution) ←──────────────────┐
 ├── T3.1 Execute move command          │
 ├── T3.2 Progress display              │
 ├── T3.3 Handle MoveComplete           │
 ├── T3.4 Handle MoveError              │
 └── T3.5 Success/error messaging       │
        │                               │
        ▼                               │
US4 (Path editing) ─────────────────────┤
 ├── T4.1 PathEditor struct             │
 ├── T4.2 Tab completion                │
 ├── T4.3 Path editor rendering         │
 └── T4.4 Manual destination key        │
        │                               │
        ▼                               │
US5 (Folder context) ───────────────────┘
 ├── T5.1 Folder tree panel
 └── T5.2 Folder selection
        │
        ▼
Testing
 ├── T6.1 Unit tests - folder_tree
 ├── T6.2 Unit tests - location
 ├── T6.3 Unit tests - path_editor
 └── T6.4 Integration tests - move workflow
```

---

## US1: View and Accept AI Folder Recommendation [P1]

Core infrastructure for two-phase analysis and location suggestion display.

### Tasks

- [x] **T1.1** [P1] [US1] Add LocationAnalysis* and Move* message variants to `BackgroundMessage` enum in `src/models/background_task.rs`
  - Add `LocationAnalysisStarted { path: PathBuf }`
  - Add `LocationAnalysisComplete { path: PathBuf, suggestion: Option<LocationSuggestion> }`
  - Add `LocationAnalysisError { path: PathBuf, error: String }`
  - Add `MoveStarted { source: PathBuf, destination: PathBuf }`
  - Add `MoveProgress { step: MoveStep, total_steps: usize }`
  - Add `MoveComplete { result: MoveResult }`
  - Add `MoveError { error: String, rolled_back: bool }`

- [x] **T1.2** [P1] [US1] Add `MoveStep` enum to `src/models/background_task.rs`
  - Variants: `UpdatingReferences`, `MovingFile`, `MovingAssets`, `UpdatingAssetReferences`
  - Implement `Display` trait for status text

- [x] **T1.3** [P1] [US1] Add `AnalysisPhase` enum and state fields to `src/app.rs`
  - Add `AnalysisPhase` enum: `Idle`, `AnalyzingMetadata`, `AnalyzingLocation`
  - Add `location_suggestion: Option<LocationSuggestion>` to AppState
  - Add `analysis_phase: AnalysisPhase` to AppState

- [x] **T1.4** [P1] [US1] Implement `generate_folder_tree()` function in `src/services/file_scanner.rs`
  - Create `generate_folder_tree(root: &Path, max_depth: usize) -> String`
  - Create recursive helper function
  - Filter hidden directories (starting with `.`)
  - Sort entries alphabetically
  - Limit depth to prevent context overflow

- [x] **T1.5** [P1] [US1] Implement `start_location_analysis()` in `src/app.rs`
  - Call `generate_folder_tree()` with depth 3
  - Get title/tags from current suggestions for prompt context
  - Spawn async task with `tokio::spawn`
  - Use `Arc::clone(&self.llm_service)` pattern
  - Send result via mpsc channel
  - **Depends on**: T1.1, T1.3, T1.4

- [x] **T1.6** [P1] [US1] Add location message handlers to `handle_background_message()` in `src/app.rs`
  - Handle `LocationAnalysisComplete`: store suggestion, update phase to Idle
  - Handle `LocationAnalysisError`: store error, update phase to Idle
  - Verify path matches current file before updating state
  - **Depends on**: T1.1, T1.3

- [x] **T1.7** [P1] [US1] Extend `SuggestionsPanel` to display location suggestion in `src/ui/suggestions.rs`
  - Add `location_suggestion: Option<LocationSuggestion>` field
  - Add `set_location_suggestion()` method
  - Add `render_location_suggestion()` method
  - Show current path in red, suggested path in green
  - Show reasoning in dim/italic style
  - Include in navigation index calculation
  - **Depends on**: T1.3

- [x] **T1.8** [P1] [US1] Handle `y`/`n` keybindings for location suggestion in `src/app.rs`
  - `y` on location: set status to Accepted, trigger move preview (T2.2)
  - `n` on location: set status to Rejected, clear suggestion
  - Integrate with existing suggestion navigation
  - **Depends on**: T1.7

---

## US2: Preview Move Impact Before Execution [P2]

Move preview modal showing affected files and assets.

### Tasks

- [x] **T2.1** [P2] [US2] Create `MovePreviewState` struct in `src/ui/move_preview.rs`
  - Fields: `operation: MoveOperation`, `scroll_offset: usize`, `is_executing: bool`
  - Add `move_preview: Option<MovePreviewState>` to AppState

- [x] **T2.2** [P2] [US2] Implement `MovePreviewModal` widget in `src/ui/move_preview.rs`
  - Create new file `src/ui/move_preview.rs`
  - Export from `src/ui/mod.rs`
  - Render modal overlay with `Clear` widget
  - Show source → destination paths
  - Show list of files with links to update
  - Show list of assets moving with file
  - Show "Press Enter to confirm, Esc to cancel"
  - Support scrolling with j/k
  - **Depends on**: T2.1

- [x] **T2.3** [P2] [US2] Handle move preview modal key events in `src/app.rs`
  - `Enter`: confirm move, trigger execution (T3.1)
  - `Esc`: close modal, return to review
  - `j`/`k` or arrow keys: scroll content
  - **Depends on**: T2.2

- [x] **T2.4** [P2] [US2] Integrate `FileMover::prepare_move()` for preview in `src/app.rs`
  - When location accepted, call `FileMover::prepare_move()`
  - Populate `MovePreviewState` with resulting `MoveOperation`
  - Handle errors gracefully (show error, don't open modal)
  - **Depends on**: T1.8, T2.1

---

## US3: Execute Move with Automatic Link Updates [P3]

Move execution with progress tracking and error handling.

### Tasks

- [x] **T3.1** [P3] [US3] Implement move execution command in `src/app.rs`
  - Spawn async task for `FileMover::execute()`
  - Send progress messages via channel
  - Set `is_executing: true` during execution
  - **Depends on**: T2.3, T2.4

- [x] **T3.2** [P3] [US3] Display move progress in status bar in `src/app.rs`
  - Handle `MoveProgress` messages
  - Map `MoveStep` to status text ("Updating references...", etc.)
  - Show spinner or progress indicator
  - **Depends on**: T1.2, T3.1

- [x] **T3.3** [P3] [US3] Handle `MoveComplete` message in `src/app.rs`
  - Close move preview modal
  - Update file list to reflect new location
  - Navigate to moved file's new location
  - Clear location suggestion
  - **Depends on**: T3.1

- [x] **T3.4** [P3] [US3] Handle `MoveError` message in `src/app.rs`
  - Show error message with details
  - Indicate whether rollback occurred
  - Close move preview modal
  - Keep suggestion in pending state
  - **Depends on**: T3.1

- [x] **T3.5** [P3] [US3] Add success/error toast messages in `src/ui/` or `src/app.rs`
  - Show success message with summary (files updated, assets moved)
  - Show error message with details and rollback status
  - Auto-dismiss after timeout or on keypress
  - **Depends on**: T3.3, T3.4

---

## US4: Edit or Specify Custom Destination [P4]

Path editor with tab completion for custom destinations.

### Tasks

- [x] **T4.1** [P4] [US4] Create `PathEditor` struct in `src/ui/path_editor.rs`
  - Create new file `src/ui/path_editor.rs`
  - Export from `src/ui/mod.rs`
  - Fields: `input`, `cursor`, `completions`, `completion_index`, `base_dir`
  - Implement `new()` with initial path
  - Implement `handle_key()` returning `PathEditorAction`
  - Implement `get_value()` returning current path

- [x] **T4.2** [P4] [US4] Implement tab completion in `PathEditor` in `src/ui/path_editor.rs`
  - `update_completions()`: scan directory for matching folders
  - `cycle_completion()`: cycle through completion options on Tab
  - Filter completions by current input prefix
  - **Depends on**: T4.1

- [x] **T4.3** [P4] [US4] Render path editor inline in `SuggestionsPanel` in `src/ui/suggestions.rs`
  - Add `path_editor: Option<PathEditor>` to state
  - When active, replace location line with editable input
  - Show cursor position
  - Show completion preview (if any)
  - **Depends on**: T4.1, T1.7

- [x] **T4.4** [P4] [US4] Handle `e` (edit) and `m` (manual set) keybindings in `src/app.rs`
  - `e` on location: open path editor with suggested path
  - `m` when no location: open path editor with current directory
  - `Enter` in editor: validate and accept custom path
  - `Esc` in editor: close without changes
  - **Depends on**: T4.3

---

## US5: View Folder Structure Context [P5]

Folder tree panel for contextual navigation.

### Tasks

- [x] **T5.1** [P5] [US5] Create folder tree panel widget (optional enhancement)
  - Show directory structure with highlighting
  - Highlight current location in red
  - Highlight suggested location in green
  - Support scrolling for deep trees
  - **Depends on**: T1.4

- [x] **T5.2** [P5] [US5] Allow folder selection from tree panel
  - Navigate with j/k or arrow keys
  - Select with Enter to set as destination
  - Close with Esc
  - **Depends on**: T5.1, T4.1

---

## Testing & Integration [P1-P3]

Tests to verify correctness of implementation.

### Tasks

- [x] **T6.1** [P1] [Testing] Add unit tests for `generate_folder_tree()` in `tests/folder_tree_test.rs`
  - Test depth limiting
  - Test hidden folder filtering
  - Test empty directory handling
  - Test alphabetical sorting
  - **Depends on**: T1.4

- [x] **T6.2** [P2] [Testing] Add unit tests for location suggestion in `tests/location_test.rs`
  - Test status transitions (pending → accepted/rejected)
  - Test path validation
  - Test affected reference calculations
  - **Depends on**: T1.7

- [x] **T6.3** [P4] [Testing] Add unit tests for `PathEditor` in `tests/path_editor_test.rs`
  - Test input handling (chars, backspace)
  - Test cursor movement
  - Test completion cycling
  - Test edge cases (empty input, root path)
  - **Depends on**: T4.1, T4.2

- [x] **T6.4** [P3] [Testing] Add integration tests for move workflow in `tests/file_move_test.rs`
  - Set up test directory with markdown files and links
  - Execute move operation
  - Verify file moved to correct location
  - Verify all links updated correctly
  - Verify assets relocated properly
  - Verify rollback on failure
  - **Depends on**: T3.1, T3.3, T3.4

---

## Implementation Order

**Phase 1: Core Infrastructure (US1)** - T1.1 → T1.2 → T1.3 → T1.4 → T1.5 → T1.6 → T1.7 → T1.8

**Phase 2: Move Preview (US2)** - T2.1 → T2.2 → T2.4 → T2.3

**Phase 3: Move Execution (US3)** - T3.1 → T3.2 → T3.3 → T3.4 → T3.5

**Phase 4: Path Editing (US4)** - T4.1 → T4.2 → T4.3 → T4.4

**Phase 5: Folder Context (US5)** - T5.1 → T5.2 (optional, lower priority)

**Testing** - T6.1 (after T1.4), T6.2 (after T1.7), T6.3 (after T4.2), T6.4 (after T3.4)

---

## Files to Create

| File | Task | Description |
|------|------|-------------|
| `src/ui/move_preview.rs` | T2.1, T2.2 | Move preview modal widget |
| `src/ui/path_editor.rs` | T4.1, T4.2 | Inline path editor with completion |
| `tests/folder_tree_test.rs` | T6.1 | Folder tree generation tests |
| `tests/location_test.rs` | T6.2 | Location suggestion tests |
| `tests/path_editor_test.rs` | T6.3 | Path editor tests |
| `tests/file_move_test.rs` | T6.4 | End-to-end move tests |

## Files to Modify

| File | Tasks | Changes |
|------|-------|---------|
| `src/models/background_task.rs` | T1.1, T1.2 | Add message variants and MoveStep enum |
| `src/services/file_scanner.rs` | T1.4 | Add generate_folder_tree() function |
| `src/app.rs` | T1.3, T1.5, T1.6, T1.8, T2.3, T2.4, T3.1-T3.5, T4.4 | Analysis workflow, message handlers, keybindings |
| `src/ui/suggestions.rs` | T1.7, T4.3 | Location display, path editor integration |
| `src/ui/mod.rs` | T2.2, T4.1 | Export new modules |
