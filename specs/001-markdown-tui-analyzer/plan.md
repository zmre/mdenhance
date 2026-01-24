# Implementation Plan: Markdown TUI Analyzer

**Branch**: `001-markdown-tui-analyzer` | **Date**: 2025-01-24 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `/specs/001-markdown-tui-analyzer/spec.md`

## Summary

Build a TUI application for markdown file organization and metadata enrichment. Users navigate a file tree with vim-like keybindings, select files for LLM-powered analysis (tags, title, description, people, companies), accept/edit suggestions, and optionally move files with automatic reference updates. Preview pane shows formatted markdown content.

## Technical Context

**Language/Version**: Rust 2024 edition (1.75+)
**Primary Dependencies**: ratatui 0.30, mistral.rs, pulldown-cmark, clap 4, tui-tree-widget, tui-markdown
**Storage**: File system (markdown files with YAML frontmatter)
**Testing**: cargo test (unit + integration)
**Target Platform**: macOS (Metal), Linux (CUDA/CPU), Windows (CPU)
**Project Type**: Single CLI application
**Performance Goals**: 60fps TUI, <200ms file selection, <100ms startup for 10k files
**Constraints**: <100MB memory baseline, async LLM inference, responsive UI during analysis
**Scale/Scope**: Directories with up to 10,000 markdown files

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Code Quality | ✅ PASS | thiserror for errors, clippy pedantic, cargo fmt |
| II. Testing | ✅ PASS | Unit tests for services, integration for workflows |
| III. UX Consistency | ✅ PASS | Vim keybindings, 60fps target, actionable errors |
| IV. Performance | ✅ PASS | Async I/O, streaming LLM, <100ms startup target |
| Rust/Ratatui Specific | ✅ PASS | PathBuf usage, clean terminal shutdown, crossterm async |

**No violations requiring justification.**

## Project Structure

### Documentation (this feature)

```text
specs/[###-feature]/
├── plan.md              # This file (/speckit.plan command output)
├── research.md          # Phase 0 output (/speckit.plan command)
├── data-model.md        # Phase 1 output (/speckit.plan command)
├── quickstart.md        # Phase 1 output (/speckit.plan command)
├── contracts/           # Phase 1 output (/speckit.plan command)
└── tasks.md             # Phase 2 output (/speckit.tasks command - NOT created by /speckit.plan)
```

### Source Code (repository root)

```text
src/
├── main.rs                 # Entry point, clap CLI parsing, app initialization
├── app.rs                  # AppState, main event loop, mode transitions
├── error.rs                # AppError enum with thiserror
├── config.rs               # Config file loading, Args merging
│
├── models/
│   ├── mod.rs
│   ├── markdown_file.rs    # MarkdownFile, Frontmatter, AnalysisState
│   ├── suggestion.rs       # Suggestion, SuggestionField, SuggestionStatus
│   ├── location.rs         # LocationSuggestion, AffectedReference
│   ├── reference.rs        # FileReference, ReferenceKind, LinkKind
│   └── queue.rs            # AnalysisQueue, QueueResult, QueueOutcome
│
├── services/
│   ├── mod.rs
│   ├── file_scanner.rs     # walkdir-based async file discovery
│   ├── frontmatter.rs      # YAML parsing with serde_yml
│   ├── markdown.rs         # pulldown-cmark link extraction
│   ├── llm.rs              # mistral.rs integration, streaming
│   ├── file_mover.rs       # Move files, update references
│   └── asset_tracker.rs    # AssetUsageMap for shared image detection
│
├── ui/
│   ├── mod.rs
│   ├── layout.rs           # Three-pane layout (tree | preview | suggestions)
│   ├── file_tree.rs        # tui-tree-widget wrapper, search filtering
│   ├── preview.rs          # tui-markdown rendering, scroll state
│   ├── suggestions.rs      # Diff-style suggestion display
│   ├── editor.rs           # Inline edit mode for suggestions
│   ├── help.rs             # Help overlay rendering
│   └── status.rs           # Status bar, loading indicators
│
└── input/
    ├── mod.rs
    ├── keybindings.rs      # Vim-style key mapping
    └── search.rs           # SearchState, fuzzy matching

tests/
├── integration/
│   ├── file_navigation.rs  # End-to-end navigation tests
│   ├── suggestion_flow.rs  # Accept/reject/edit workflow
│   └── file_move.rs        # Move with reference updates
└── unit/
    ├── frontmatter_test.rs # YAML parsing edge cases
    ├── markdown_test.rs    # Link extraction tests
    └── suggestion_test.rs  # Suggestion state transitions
```

**Structure Decision**: Single CLI application with clear separation between UI (ratatui widgets), services (file/LLM operations), and models (data structures). The `ui/preview.rs` module handles markdown preview rendering using tui-markdown. Input handling is isolated for testability.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| [e.g., 4th project] | [current need] | [why 3 projects insufficient] |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient] |
