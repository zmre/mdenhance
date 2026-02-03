# Quickstart: Smart Folder Recommendations

**Feature**: 004-folder-recommendations
**Date**: 2026-01-27

## Overview

This feature adds AI-powered folder recommendations to mdenhance. After analyzing a file's metadata, the system makes a second LLM call to suggest a better folder location based on file content and the existing directory structure.

---

## Prerequisites

- Rust 1.75+ with 2024 edition
- Working mdenhance development environment
- Model loaded (or mock mode enabled)

```bash
# Verify environment
cargo build
cargo test
```

---

## Key Files to Modify

### Phase 1: Core Infrastructure

| File | Change | Priority |
|------|--------|----------|
| `src/models/background_task.rs` | Add LocationAnalysis* and Move* message variants | HIGH |
| `src/services/file_scanner.rs` | Add `generate_folder_tree()` function | HIGH |
| `src/app.rs` | Add two-phase analysis workflow | HIGH |

### Phase 2: UI Components

| File | Change | Priority |
|------|--------|----------|
| `src/ui/suggestions.rs` | Extend to display location suggestion | HIGH |
| `src/ui/move_preview.rs` | New file - move impact modal | MEDIUM |
| `src/ui/path_editor.rs` | New file - inline path editing | MEDIUM |
| `src/ui/mod.rs` | Export new modules | LOW |

### Phase 3: Integration

| File | Change | Priority |
|------|--------|----------|
| `src/app.rs` | Handle new message types, modal states | HIGH |
| `src/services/llm.rs` | Verify/adjust location prompt for metadata context | MEDIUM |

---

## Development Workflow

### Step 1: Add Background Messages

```rust
// src/models/background_task.rs

// Add to BackgroundMessage enum:
LocationAnalysisStarted { path: PathBuf },
LocationAnalysisComplete { path: PathBuf, suggestion: Option<LocationSuggestion> },
LocationAnalysisError { path: PathBuf, error: String },
MoveStarted { source: PathBuf, destination: PathBuf },
MoveProgress { step: MoveStep, total_steps: usize },
MoveComplete { result: MoveResult },
MoveError { error: String, rolled_back: bool },

// Add new enum:
pub enum MoveStep {
    UpdatingReferences,
    MovingFile,
    MovingAssets,
    UpdatingAssetReferences,
}
```

### Step 2: Add Folder Tree Generation

```rust
// src/services/file_scanner.rs

pub fn generate_folder_tree(root: &Path, max_depth: usize) -> String {
    let mut result = String::new();
    generate_folder_tree_recursive(root, root, 0, max_depth, &mut result);
    result
}

// Test with:
#[test]
fn test_folder_tree_depth() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(temp.path().join("a/b/c/d")).unwrap();

    let tree = generate_folder_tree(temp.path(), 2);
    assert!(tree.contains("a/"));
    assert!(tree.contains("b/"));
    assert!(!tree.contains("c/")); // Depth limited
}
```

### Step 3: Extend Analysis Workflow

```rust
// src/app.rs - modify handle_analysis_complete()

fn handle_analysis_complete(&mut self, path: PathBuf, suggestions: Vec<Suggestion>) {
    // Existing code: validate path, update suggestions panel
    // ...

    // NEW: Trigger location analysis after metadata completes
    self.start_location_analysis(path);
}

// NEW function:
fn start_location_analysis(&mut self, path: PathBuf) {
    self.state.analysis_phase = AnalysisPhase::AnalyzingLocation;
    self.state.status.set_loading(true, Some("Analyzing location..."));

    let file = /* get current file */;
    let root = self.state.root_dir.clone();
    let folder_tree = generate_folder_tree(&root, 3);
    let llm_service = Arc::clone(&self.llm_service);
    let bg_tx = self.bg_tx.clone();

    tokio::spawn(async move {
        let result = {
            let service = llm_service.lock().await;
            service.analyze_location(&file, &folder_tree, &root).await
        };

        let msg = match result {
            Ok(suggestion) => BackgroundMessage::LocationAnalysisComplete { path, suggestion },
            Err(e) => BackgroundMessage::LocationAnalysisError { path, error: e.to_string() },
        };
        let _ = bg_tx.send(msg).await;
    });
}
```

### Step 4: Handle Location Messages

```rust
// src/app.rs - add to handle_background_message()

BackgroundMessage::LocationAnalysisComplete { path, suggestion } => {
    if self.state.current_file_path() == Some(&path) {
        self.state.location_suggestion = suggestion;
        self.state.analysis_phase = AnalysisPhase::Idle;
        self.state.status.set_loading(false, None);
    }
}

BackgroundMessage::LocationAnalysisError { path, error } => {
    if self.state.current_file_path() == Some(&path) {
        self.state.analysis_error = Some(error);
        self.state.analysis_phase = AnalysisPhase::Idle;
        self.state.status.set_loading(false, None);
    }
}
```

### Step 5: Display Location in Suggestions Panel

```rust
// src/ui/suggestions.rs - add field and render method

pub struct SuggestionsPanel {
    // ... existing fields
    location_suggestion: Option<LocationSuggestion>,
}

impl SuggestionsPanel {
    pub fn set_location_suggestion(&mut self, suggestion: Option<LocationSuggestion>) {
        self.location_suggestion = suggestion;
    }

    // In render(), after metadata suggestions:
    fn render_location_suggestion(&self, lines: &mut Vec<Line>) {
        // See plan.md for full implementation
    }
}
```

---

## Testing Commands

```bash
# Run all tests
cargo test

# Run specific test modules
cargo test folder_tree
cargo test location

# Run with mock LLM
cargo run --features mock-llm -- /path/to/notes

# Run with real LLM and verbose logging
cargo run -- --verbose /path/to/notes
```

---

## Verification Checklist

- [ ] Two-phase analysis: metadata completes before location starts
- [ ] Status bar shows "Analyzing metadata..." then "Analyzing location..."
- [ ] Location suggestion appears in suggestions panel (if recommended)
- [ ] `y` on location shows move preview modal
- [ ] Preview shows affected files and assets
- [ ] `Enter` in preview executes move
- [ ] Links update correctly after move
- [ ] Assets relocate with file (if file-specific)
- [ ] `e` on location opens path editor
- [ ] Tab completion works in path editor
- [ ] Rollback works if move fails

---

## Common Issues

### "Model not loaded" error
- Ensure `service.initialize()` completes before analysis
- Check model download completed successfully
- Try mock mode: `--features mock-llm`

### Location suggestion never appears
- Verify location analysis is triggered after metadata
- Check for errors in `LocationAnalysisError` handler
- In mock mode, only files with "meeting" in name get suggestions

### UI freezes during analysis
- Ensure all LLM calls use `tokio::spawn`
- Check that mutex isn't held across await points
- Verify channel capacity (default: 32)

### Links broken after move
- Check `FileMover::find_affected_references()` finds all links
- Verify `calculate_relative_path()` handles edge cases
- Run integration tests with complex link structures
