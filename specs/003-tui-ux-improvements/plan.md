# Implementation Plan: TUI UX Improvements

**Branch**: `003-tui-ux-improvements` | **Date**: 2026-01-26 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `/specs/003-tui-ux-improvements/spec.md`

## Summary

This plan addresses TUI usability improvements: non-blocking async operations, instant preview on file focus, selective item-level suggestion acceptance, custom item entry, mock mode indicator, improved markdown rendering, and metadata preservation. The architecture uses tokio channels and spawn_blocking for true async model operations, a new `SuggestionItem` model for granular control, and merge-based frontmatter updates.

## Technical Context

**Language/Version**: Rust 2024 edition (1.75+)
**Primary Dependencies**: ratatui 0.30, crossterm 0.29, tokio 1.40, tui-markdown 0.3, llama-cpp-2
**Storage**: ~/.config/mdenhance/config.toml (config), markdown files (user data)
**Testing**: cargo test, integration tests with mock-llm feature
**Target Platform**: macOS (Metal), Linux (CPU/CUDA), cross-platform TUI
**Project Type**: Single CLI application
**Performance Goals**: 60fps UI, <100ms input response, <200ms preview update
**Constraints**: Non-blocking UI during model ops, memory-efficient large file handling
**Scale/Scope**: Single user, local files, 1-10k markdown files

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Code Quality | ✅ PASS | Will maintain zero warnings, clippy pedantic, cargo fmt |
| II. Testing | ✅ PASS | Unit tests for new models, integration tests for async flow |
| III. UX Consistency | ✅ PASS | Core feature - all requirements align with UX principles |
| IV. Performance | ✅ PASS | Async model ops + debounced preview directly address performance |
| Rust & Ratatui | ✅ PASS | Using existing patterns, tokio async, proper event handling |
| Quality Gates | ✅ PASS | All gates will be maintained |

## Project Structure

### Documentation (this feature)

```text
specs/003-tui-ux-improvements/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output (internal APIs)
└── tasks.md             # Phase 2 output
```

### Source Code (repository root)

```text
src/
├── main.rs              # CLI entry, mock mode flag parsing
├── app.rs               # MODIFY: async task management, preview-on-focus
├── config.rs            # No changes needed
├── error.rs             # ADD: new error variants for async ops
├── logging.rs           # No changes needed
├── input/
│   ├── mod.rs
│   ├── keybindings.rs   # ADD: custom item entry keys, list navigation
│   └── search.rs
├── models/
│   ├── mod.rs           # EXPORT: new SuggestionItem
│   ├── suggestion.rs    # ADD: SuggestionItem struct, item-level status
│   ├── suggestion_item.rs # NEW: individual list item with status
│   ├── markdown_file.rs
│   ├── model_loading_state.rs
│   ├── compute_device.rs
│   ├── location.rs
│   ├── model_info.rs
│   ├── queue.rs
│   └── reference.rs
├── services/
│   ├── mod.rs
│   ├── llm.rs           # MODIFY: prompt for 3-5 tags, expose mock_mode
│   ├── llama_backend.rs
│   ├── model_registry.rs
│   ├── model_downloader.rs
│   ├── frontmatter.rs   # MODIFY: merge-based apply_suggestions
│   ├── markdown.rs
│   ├── file_scanner.rs
│   ├── file_cache.rs
│   ├── file_mover.rs
│   ├── asset_tracker.rs
│   └── inference_backend.rs
└── ui/
    ├── mod.rs           # EXPORT: new components
    ├── layout.rs        # MODIFY: custom entry popup area
    ├── file_tree.rs     # MODIFY: trigger preview on focus change
    ├── preview.rs       # MODIFY: debounced loading, enhanced styling
    ├── suggestions.rs   # MODIFY: item-level display, navigation
    ├── help.rs          # VERIFY: all shortcuts documented
    ├── status.rs        # MODIFY: mock mode indicator, async progress
    ├── editor.rs        # REUSE: for custom item entry
    ├── model_selector.rs
    ├── theme.rs
    └── custom_entry.rs  # NEW: custom item entry widget

tests/
├── integration/
│   └── async_operations.rs  # NEW: test non-blocking behavior
└── unit/
    └── suggestion_item.rs   # NEW: test item-level acceptance
```

**Structure Decision**: Single project structure (Option 1). All changes are within existing module boundaries with two new files: `suggestion_item.rs` for the item model and `custom_entry.rs` for the custom entry widget.

## Complexity Tracking

> No constitution violations requiring justification.

| Design Decision | Rationale | Simpler Alternative Considered |
|-----------------|-----------|--------------------------------|
| Channel-based async | Enables true non-blocking; existing event loop already uses async | Polling - rejected due to CPU usage |
| SuggestionItem model | Clean separation for item-level status | Nested enums in Suggestion - rejected, harder to navigate |
| Debounced preview | Prevents rapid file reads during fast navigation | No debounce - rejected, causes jank |
