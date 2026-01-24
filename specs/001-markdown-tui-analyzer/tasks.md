# Tasks: Markdown TUI Analyzer

**Input**: Design documents from `/specs/001-markdown-tui-analyzer/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

Based on plan.md structure:
- **Source**: `src/` at repository root
- **Tests**: `tests/` at repository root
- **Modules**: `src/models/`, `src/services/`, `src/ui/`, `src/input/`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [ ] T001 Initialize Rust project with `cargo init` and configure Cargo.toml with all dependencies from research.md
- [ ] T002 [P] Create directory structure per plan.md: `src/models/`, `src/services/`, `src/ui/`, `src/input/`, `tests/unit/`, `tests/integration/`
- [ ] T003 [P] Configure rustfmt.toml and clippy.toml for formatting and linting
- [ ] T004 [P] Create src/error.rs with AppError enum using thiserror (FileRead, FrontmatterParse, LlmInference, FileMove, Config variants)
- [ ] T005 Create src/main.rs with clap argument parsing (Args struct with path, model, quantization, device, show_hidden, timeout, no_unicode)
- [ ] T006 [P] Create src/config.rs for loading ~/.config/mdenhance/config.toml and merging with CLI args

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**CRITICAL**: No user story work can begin until this phase is complete

### Core Models (Required by all stories)

- [ ] T007 [P] Create src/models/mod.rs with module exports
- [ ] T008 [P] Create src/models/markdown_file.rs with MarkdownFile struct (path, frontmatter, body, had_frontmatter, analysis_state, references, incoming_references) and AnalysisState enum
- [ ] T009 [P] Create src/models/suggestion.rs with Suggestion, SuggestionId, SuggestionField enum, SuggestionValue enum, SuggestionStatus enum
- [ ] T010 [P] Create src/models/reference.rs with FileReference, ReferenceKind enum, LinkKind enum
- [ ] T011 [P] Create src/models/location.rs with LocationSuggestion and AffectedReference structs
- [ ] T012 [P] Create src/models/queue.rs with AnalysisQueue, QueueResult, QueueOutcome structs

### Core Services (Required by all stories)

- [ ] T013 Create src/services/mod.rs with module exports
- [ ] T014 Create src/services/frontmatter.rs with Frontmatter struct (title, description, tags, people, companies, extra HashMap) and parse/serialize functions using serde_yml
- [ ] T015 Create src/services/markdown.rs with link extraction using pulldown-cmark (extract_links function returning Vec<FileReference>)
- [ ] T016 [P] Create src/services/file_scanner.rs with walkdir-based async file discovery (scan_directory function with channel for progress)

### Application State

- [ ] T017 Create src/app.rs with AppState struct (root_dir, file_tree, current_file, queue, asset_usage, mode, search, preview, dirty) and AppMode enum
- [ ] T018 Implement basic event loop skeleton in src/app.rs using crossterm event-stream

**Checkpoint**: Foundation ready - user story implementation can now begin

---

## Phase 3: User Story 1 - Browse and Select Files (Priority: P1) MVP

**Goal**: Navigate folder structure with vim keybindings to find and select markdown files

**Independent Test**: Launch app, navigate test folder using j/k/h/l keys, select file with Enter. Delivers immediate value as a fast file browser.

### Implementation for User Story 1

- [ ] T019 [P] [US1] Create src/ui/mod.rs with module exports
- [ ] T020 [P] [US1] Create src/input/mod.rs with module exports
- [ ] T021 [P] [US1] Create src/input/keybindings.rs with vim-style key mapping (j/k/h/l/gg/G/Enter/Space/Esc/q/?)
- [ ] T022 [US1] Create src/ui/file_tree.rs with FileTree struct wrapping tui-tree-widget (items, state, all_items, path_index HashMap)
- [ ] T023 [US1] Implement TreeState navigation methods in src/ui/file_tree.rs (key_up, key_down, key_left, key_right, toggle_selected, select_first, select_last)
- [ ] T024 [US1] Create src/ui/layout.rs with three-pane layout function (tree | preview | suggestions)
- [ ] T025 [P] [US1] Create src/ui/status.rs with status bar rendering (current mode, file count, loading indicator)
- [ ] T026 [US1] Create src/input/search.rs with SearchState struct (query, active, cursor) and search activation/clearing
- [ ] T027 [US1] Implement file filtering in src/ui/file_tree.rs using fuzzy-matcher crate
- [ ] T028 [US1] Create src/ui/preview.rs with PreviewState struct (visible, scroll_offset, content_height) and basic markdown preview using tui-markdown
- [ ] T029 [US1] Wire up file tree navigation in src/app.rs event loop (handle j/k/h/l/Enter/gg/G keys)
- [ ] T030 [US1] Wire up search mode in src/app.rs (handle / to activate, Esc to clear, filter tree on query change)
- [ ] T031 [US1] Implement file selection in src/app.rs (load MarkdownFile when Enter pressed on .md file)
- [ ] T032 [US1] Create src/ui/help.rs with help overlay showing all keybindings (triggered by ? key)
- [ ] T033 [US1] Implement quit handling in src/app.rs (q key, Ctrl+C, unsaved changes warning)

**Checkpoint**: User Story 1 complete - file navigation fully functional and independently testable

---

## Phase 4: User Story 2 - View and Accept LLM Suggestions (Priority: P2)

**Goal**: See AI-generated metadata suggestions and accept them with minimal keystrokes

**Independent Test**: Select a file, view suggestions panel, accept/reject suggestions. Delivers primary AI enhancement value.

### Implementation for User Story 2

- [ ] T034 [P] [US2] Create src/services/llm.rs with LlmService struct for mistral.rs integration
- [ ] T035 [US2] Implement model initialization in src/services/llm.rs (TextModelBuilder with ISQ quantization, paged attention)
- [ ] T036 [US2] Implement streaming inference in src/services/llm.rs using async channel for token delivery
- [ ] T037 [US2] Implement metadata extraction prompt in src/services/llm.rs per contracts/llm-prompts.md
- [ ] T038 [US2] Implement JSON response parsing in src/services/llm.rs (title, description, tags, people, companies)
- [ ] T039 [US2] Create src/ui/suggestions.rs with diff-style suggestion display (current vs proposed values)
- [ ] T040 [US2] Implement suggestion navigation in src/ui/suggestions.rs (Tab/Shift+Tab to move between suggestions)
- [ ] T041 [US2] Wire up suggestion accept (y key) in src/app.rs - set SuggestionStatus::Accepted
- [ ] T042 [US2] Wire up suggestion reject (n key) in src/app.rs - set SuggestionStatus::Rejected
- [ ] T043 [US2] Wire up accept all (Y key) in src/app.rs - accept all pending suggestions
- [ ] T044 [US2] Implement save changes (w key) in src/app.rs - write accepted suggestions to frontmatter
- [ ] T045 [US2] Update src/services/frontmatter.rs with apply_suggestions function to merge accepted changes
- [ ] T046 [US2] Implement loading indicator in src/ui/status.rs during LLM analysis
- [ ] T047 [US2] Handle LLM errors gracefully in src/app.rs (display error, allow manual editing)
- [ ] T048 [US2] Trigger LLM analysis automatically when file is selected in src/app.rs

**Checkpoint**: User Story 2 complete - AI-powered metadata suggestions working independently

---

## Phase 5: User Story 3 - Edit Suggestions Before Accepting (Priority: P3)

**Goal**: Edit proposed metadata values before accepting to refine AI suggestions

**Independent Test**: Focus suggestion, enter edit mode, modify value, save. Delivers control over AI output quality.

### Implementation for User Story 3

- [ ] T049 [US3] Create src/ui/editor.rs with inline edit mode rendering (cursor, text input display)
- [ ] T050 [US3] Implement edit mode activation in src/app.rs (e key on focused suggestion)
- [ ] T051 [US3] Implement text input handling in src/ui/editor.rs (character insertion, backspace, cursor movement)
- [ ] T052 [US3] Implement edit save in src/app.rs (Enter key - save edited value, set SuggestionStatus::Edited)
- [ ] T053 [US3] Implement edit cancel in src/app.rs (Esc key - exit edit mode without saving)
- [ ] T054 [US3] Update src/ui/suggestions.rs to show edited indicator for modified suggestions

**Checkpoint**: User Story 3 complete - edit workflow functional

---

## Phase 6: User Story 4 - Move Files to Suggested Locations (Priority: P4)

**Goal**: See suggested file locations and move files with automatic link updates

**Independent Test**: View location suggestion, accept it, verify file moves and links update correctly.

### Implementation for User Story 4

- [ ] T055 [P] [US4] Create src/services/asset_tracker.rs with AssetUsageMap struct (references HashMap, is_shared method)
- [ ] T056 [US4] Implement asset scanning on startup in src/services/file_scanner.rs - populate AssetUsageMap
- [ ] T057 [US4] Implement location suggestion prompt in src/services/llm.rs per contracts/llm-prompts.md
- [ ] T058 [US4] Parse location suggestion JSON response in src/services/llm.rs (should_move, suggested_path, reasoning)
- [ ] T059 [US4] Create src/services/file_mover.rs with move_file function skeleton
- [ ] T060 [US4] Implement reference discovery in src/services/file_mover.rs - find all files referencing the target
- [ ] T061 [US4] Implement reference update in src/services/file_mover.rs using pathdiff crate for path recomputation
- [ ] T062 [US4] Implement asset movement logic in src/services/file_mover.rs - move file-specific images only (use AssetUsageMap.is_shared)
- [ ] T063 [US4] Implement confirmation dialog in src/ui/layout.rs for move operations (show affected references, assets to move)
- [ ] T064 [US4] Wire up move command (m key) in src/app.rs - show confirmation, execute move on confirm
- [ ] T065 [US4] Handle move conflicts in src/services/file_mover.rs - prevent overwriting existing files
- [ ] T066 [US4] Create destination directories as needed in src/services/file_mover.rs
- [ ] T067 [US4] Update file tree state after move in src/app.rs - refresh tree, update current file path

**Checkpoint**: User Story 4 complete - file organization workflow functional

---

## Phase 7: User Story 5 - Batch Process Multiple Files (Priority: P5)

**Goal**: Queue multiple files for analysis and process them sequentially

**Independent Test**: Select multiple files, add to queue, process through them. Delivers productivity gains for power users.

### Implementation for User Story 5

- [ ] T068 [US5] Implement file marking in src/ui/file_tree.rs (Space key toggles mark, visual indicator for marked files)
- [ ] T069 [US5] Track marked files in AppState (marked_files: HashSet<PathBuf>)
- [ ] T070 [US5] Implement queue population in src/app.rs (Enter with marked files creates queue)
- [ ] T071 [US5] Implement queue processing in src/app.rs (auto-load next file on save/skip)
- [ ] T072 [US5] Create queue status display in src/ui/status.rs (X of Y files remaining)
- [ ] T073 [US5] Implement skip command in src/app.rs (:next or skip to next file without saving)
- [ ] T074 [US5] Implement queue cancel in src/app.rs (q during queue shows completion summary)
- [ ] T075 [US5] Track queue results in AnalysisQueue (completed Vec with QueueResult)

**Checkpoint**: User Story 5 complete - batch processing workflow functional

---

## Phase 8: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

### Performance & Optimization

- [ ] T076 [P] Implement lazy file tree loading in src/ui/file_tree.rs for large directories (>1000 files)
- [ ] T077 [P] Add file content caching in src/services/markdown.rs to avoid re-reading on navigation
- [ ] T078 Verify 60fps TUI performance during LLM analysis (async non-blocking)
- [ ] T079 Verify <200ms file selection response time
- [ ] T080 Verify <100MB memory baseline with 5000 file directory

### Error Handling & Edge Cases

- [ ] T081 [P] Handle files with no frontmatter in src/services/frontmatter.rs (create frontmatter section)
- [ ] T082 [P] Handle malformed frontmatter in src/services/frontmatter.rs (parse what possible, highlight errors)
- [ ] T083 [P] Handle files with no content beyond frontmatter in src/services/llm.rs
- [ ] T084 Implement terminal restoration on panic in src/main.rs (clean shutdown)

### User Experience

- [ ] T085 [P] Implement light/dark theme support in src/ui/ modules based on terminal colors
- [ ] T086 [P] Add ASCII fallback mode in src/ui/ when --no-unicode flag set
- [ ] T087 Add external editor integration in src/app.rs (v key opens $EDITOR/$VISUAL)

### Validation

- [ ] T088 Run quickstart.md validation - verify all documented commands work
- [ ] T089 Test with 10,000 file directory to verify startup time <500ms
- [ ] T090 Final clippy --pedantic pass and fix any warnings

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3-7)**: All depend on Foundational phase completion
  - US1 (Browse) must complete before US2-US5 can be meaningfully tested
  - US2 (Suggestions) must complete before US3 (Edit) and US4 (Move)
  - US5 (Batch) depends on US2 suggestion workflow
- **Polish (Phase 8)**: Depends on all user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2) - No dependencies on other stories
- **User Story 2 (P2)**: Can start after US1 basic file selection works
- **User Story 3 (P3)**: Depends on US2 suggestion infrastructure
- **User Story 4 (P4)**: Depends on US2 for suggestion display
- **User Story 5 (P5)**: Depends on US2 for save/skip workflow

### Parallel Opportunities

- All Setup tasks marked [P] can run in parallel
- All Foundational model tasks (T007-T012) can run in parallel
- T014, T015, T016 can run in parallel after T013
- Within each story, tasks marked [P] can run in parallel

---

## Parallel Example: Foundational Phase

```bash
# Launch all model files together:
Task: "Create src/models/markdown_file.rs"
Task: "Create src/models/suggestion.rs"
Task: "Create src/models/reference.rs"
Task: "Create src/models/location.rs"
Task: "Create src/models/queue.rs"
```

## Parallel Example: User Story 1

```bash
# Launch UI module scaffolding together:
Task: "Create src/ui/mod.rs"
Task: "Create src/input/mod.rs"
Task: "Create src/input/keybindings.rs"
Task: "Create src/ui/status.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 + 2)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL - blocks all stories)
3. Complete Phase 3: User Story 1 (Browse and Select)
4. **VALIDATE**: Test file navigation independently
5. Complete Phase 4: User Story 2 (LLM Suggestions)
6. **VALIDATE**: Test suggestion workflow
7. Deploy/demo if ready - this is the core MVP!

### Incremental Delivery

1. Setup + Foundational  Foundation ready
2. Add US1 (Browse)  Test independently  Usable file browser
3. Add US2 (Suggestions)  Test independently  Core AI feature
4. Add US3 (Edit)  Test independently  Enhanced control
5. Add US4 (Move)  Test independently  File organization
6. Add US5 (Batch)  Test independently  Power user feature
7. Polish phase  Production ready

---

## Notes

- [P] tasks = different files, no dependencies
- [Story] label maps task to specific user story for traceability
- Each user story should be independently completable and testable
- Commit after each task or logical group
- Stop at any checkpoint to validate story independently
- Avoid: vague tasks, same file conflicts, cross-story dependencies that break independence
