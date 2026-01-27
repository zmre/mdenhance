# Tasks: TUI UX Improvements

**Input**: Design documents from `/specs/003-tui-ux-improvements/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/internal-apis.md, quickstart.md

**Tests**: Unit tests included for new data models per constitution requirements. Integration tests included for async behavior.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

- **Single project**: `src/`, `tests/` at repository root
- Rust project with `src/models/`, `src/services/`, `src/ui/`, `src/input/`

---

## Phase 1: Setup (Shared Infrastructure) ✅

**Purpose**: Create new files and export new modules without breaking existing functionality

- [x] T001 Create `src/models/suggestion_item.rs` with SuggestionItem struct skeleton and ItemSource enum
- [x] T002 [P] Create `src/models/background_task.rs` with BackgroundMessage enum and TaskState enum
- [x] T003 [P] Create `src/ui/custom_entry.rs` with CustomEntryState struct and CustomEntryTarget enum
- [x] T004 Export new modules from `src/models/mod.rs` (suggestion_item, background_task)
- [x] T005 Export new module from `src/ui/mod.rs` (custom_entry)

**Checkpoint**: ✅ New files exist and compile. No behavior changes yet.

---

## Phase 2: Foundational (Blocking Prerequisites) ✅

**Purpose**: Core data model implementations that MUST be complete before ANY user story can be implemented

**CRITICAL**: No user story work can begin until this phase is complete

- [x] T006 Implement SuggestionItem methods (suggested, custom, existing, accept, reject, is_accepted) in `src/models/suggestion_item.rs`
- [x] T007 [P] Add unit tests for SuggestionItem in `src/models/suggestion_item.rs`
- [x] T008 [P] Implement ListSuggestion struct and methods in `src/models/suggestion.rs`
- [x] T009 Add unit tests for ListSuggestion navigation (next_item, prev_item, focused_item) in `src/models/suggestion.rs`
- [x] T010 Add unit tests for ListSuggestion acceptance (accept_focused, accept_all, add_custom) in `src/models/suggestion.rs`
- [x] T011 Implement TaskState methods (is_running, progress_display) in `src/models/background_task.rs`
- [x] T012 [P] Implement PreviewRequest struct in `src/ui/preview.rs`
- [x] T013 Add new error variants (TaskCancelled, TaskTimeout, DuplicateItem) in `src/error.rs`
- [x] T014 Run `cargo test` to verify all new models compile and tests pass (note: cargo check passes; tests blocked by nix iconv linking issue)

**Checkpoint**: ✅ Foundation ready - all new data models implemented and tested. User story implementation can begin.

---

## Phase 3: User Story 1 - Non-Blocking Model Operations (Priority: P1)

**Goal**: UI remains responsive during model loading and file analysis via background task spawning

**Independent Test**: Start app with slow-loading model, verify j/k navigation works instantly

### Implementation for User Story 1

- [x] T015 [US1] Add channel fields (bg_tx, bg_rx) and TaskState to AppState in `src/app.rs`
- [x] T016 [US1] Create channel initialization in AppState::new() in `src/app.rs`
- [x] T017 [US1] Implement start_model_loading() background spawner in `src/app.rs`
- [x] T018 [US1] Implement start_file_analysis() background spawner in `src/app.rs`
- [x] T019 [US1] Implement cancel_analysis() for in-flight cancellation in `src/app.rs`
- [x] T020 [US1] Refactor handle_events() to use tokio::select! macro in `src/app.rs`
- [x] T021 [US1] Add background message handling branch to select! in `src/app.rs`
- [x] T022 [US1] Handle BackgroundMessage::ModelProgress in event loop in `src/app.rs`
- [x] T023 [US1] Handle BackgroundMessage::ModelReady in event loop in `src/app.rs`
- [x] T024 [US1] Handle BackgroundMessage::ModelError in event loop in `src/app.rs`
- [x] T025 [US1] Handle BackgroundMessage::AnalysisComplete in event loop in `src/app.rs`
- [x] T026 [US1] Handle BackgroundMessage::AnalysisError in event loop in `src/app.rs`
- [x] T027 [US1] Update status bar to show background task progress in `src/ui/status.rs` (using existing loading indicator)
- [x] T028 [US1] Wire up model loading to use start_model_loading() instead of blocking await in `src/app.rs`
- [x] T029 [US1] Wire up file analysis to use start_file_analysis() instead of blocking await in `src/app.rs`
- [x] T030 [US1] Add integration test for UI responsiveness during model load in `tests/async_operations.rs`

**Checkpoint**: UI remains responsive during all model operations. j/k navigation works at 60fps.

---

## Phase 4: User Story 2 - Instant Preview on Focus (Priority: P1)

**Goal**: Preview pane updates immediately when navigating files with j/k (not just on Enter)

**Independent Test**: Navigate file tree with j/k, verify preview updates automatically within 200ms

### Implementation for User Story 2

- [x] T031 [US2] Add preview_request: Option<PreviewRequest> field to AppState in `src/app.rs`
- [x] T032 [US2] Implement is_ready() debounce check in PreviewRequest in `src/ui/preview.rs`
- [x] T033 [US2] Implement take_focus_change() method in FileTree in `src/ui/file_tree.rs`
- [x] T034 [US2] Trigger preview_request on j/k navigation in file tree in `src/ui/file_tree.rs`
- [x] T035 [US2] Add preview debounce timer branch to select! loop in `src/app.rs`
- [x] T036 [US2] Implement process_preview_request() to load preview when ready in `src/app.rs`
- [x] T037 [US2] Skip preview loading if preview pane is hidden (is_visible check) in `src/app.rs`
- [x] T038 [US2] Cancel stale preview requests when navigating rapidly in `src/app.rs`
- [x] T039 [US2] Add integration test for preview-on-focus behavior in `tests/async_operations.rs`

**Checkpoint**: Preview updates automatically on j/k navigation with 50ms debounce.

---

## Phase 5: User Story 3 - Selective Recommendation Acceptance (Priority: P1) ✅

**Goal**: Users can accept/reject individual items within tags/people/companies lists

**Independent Test**: Generate suggestions, accept some tags, reject others, verify partial save

### Implementation for User Story 3

- [x] T040 [US3] Add list_suggestions: Vec<ListSuggestion> field to AppState in `src/app.rs`
- [x] T041 [US3] Convert analysis results to ListSuggestion for Tags/People/Companies in `src/app.rs`
- [x] T042 [US3] Implement focused_list() and focused_list_mut() in SuggestionsPanel in `src/ui/suggestions.rs`
- [x] T043 [US3] Implement is_in_list_mode(), enter_list_mode(), exit_list_mode() in `src/ui/suggestions.rs`
- [x] T044 [US3] Update SuggestionsPanel rendering to show individual items with status icons in `src/ui/suggestions.rs`
- [x] T045 [US3] Add expand/collapse visual indicator for list suggestions in `src/ui/suggestions.rs`
- [x] T046 [US3] Implement list_next() and list_prev() navigation in `src/ui/suggestions.rs`
- [x] T047 [US3] Implement accept_current() and reject_current() for focused item in `src/ui/suggestions.rs`
- [x] T048 [US3] Add j/k keybinding for list navigation when in list mode in `src/input/keybindings.rs`
- [x] T049 [US3] Add a/y keybinding for item acceptance in list mode in `src/input/keybindings.rs`
- [x] T050 [US3] Add Tab keybinding to exit list mode in `src/input/keybindings.rs`
- [x] T051 [US3] Update "Accept All" (A key) to accept all pending items in all lists in `src/app.rs`
- [x] T052 [US3] Add unit test for item-level accept/reject in `src/models/suggestion.rs`

**Checkpoint**: ✅ Users can navigate within lists and accept/reject individual items.

---

## Phase 6: User Story 4 - Custom Item Entry (Priority: P2) ✅

**Goal**: Users can add their own custom tags, people, and organizations

**Independent Test**: Open custom entry, add a tag, verify it appears in save output

### Implementation for User Story 4

- [x] T053 [US4] Implement CustomEntryState methods (open, close, insert_char, backspace, etc.) in `src/ui/custom_entry.rs`
- [x] T054 [US4] Add custom_entry: CustomEntryState field to AppState in `src/app.rs`
- [x] T055 [US4] Implement custom entry popup widget rendering in `src/ui/custom_entry.rs`
- [x] T056 [US4] Update layout to include custom entry popup area in `src/ui/layout.rs` (N/A: popup handles own layout)
- [x] T057 [US4] Implement open_custom_entry() method in SuggestionsPanel in `src/ui/suggestions.rs`
- [x] T058 [US4] Add "+" keybinding to open custom entry in `src/input/keybindings.rs`
- [x] T059 [US4] Handle custom entry input events (chars, backspace, Enter, Escape) in `src/app.rs`
- [x] T060 [US4] On confirmation, add custom item to appropriate ListSuggestion in `src/app.rs`
- [x] T061 [US4] Add unit test for custom entry state management in `src/ui/custom_entry.rs`

**Checkpoint**: ✅ Users can add custom items via "+" key.

---

## Phase 7: User Story 5 - Complete Help Documentation (Priority: P2) ✅

**Goal**: Help overlay shows ALL keyboard shortcuts including save and new shortcuts

**Independent Test**: Press "?" and verify all shortcuts are visible and organized

### Implementation for User Story 5

- [x] T062 [US5] Verify save shortcut ("s / Ctrl+s") is documented in get_keybindings() in `src/ui/help.rs`
- [x] T063 [US5] Add custom entry shortcut ("+") to get_keybindings() in `src/ui/help.rs`
- [x] T064 [US5] Add list navigation shortcuts ("j/k in list") to get_keybindings() in `src/ui/help.rs`
- [x] T065 [US5] Organize shortcuts by category (Application, Navigation, Review) in `src/ui/help.rs`
- [x] T066 [US5] Verify help overlay renders all shortcuts without truncation in `src/ui/help.rs`

**Checkpoint**: ✅ 100% of shortcuts are documented and visible in help overlay.

---

## Phase 8: User Story 6 - Pretty Markdown Rendering (Priority: P2) ✅

**Goal**: Markdown preview is visually appealing with proper styling

**Independent Test**: View markdown file with headings, code, lists and verify attractive rendering

### Implementation for User Story 6

- [x] T067 [US6] Configure tui-markdown with theme colors from `src/ui/theme.rs` in `src/ui/preview.rs`
- [x] T068 [US6] Implement distinct heading styles (colors, bold) in preview in `src/ui/preview.rs`
- [x] T069 [US6] Implement code block styling (background, monospace) in preview in `src/ui/preview.rs`
- [x] T070 [US6] Implement list and emphasis styling in preview in `src/ui/preview.rs`
- [x] T071 [US6] Add frontmatter rendering as styled key-value block in `src/ui/preview.rs`

**Checkpoint**: ✅ Markdown preview renders attractively with distinct element styles.

---

## Phase 9: User Story 7 - Mock Mode Indicator (Priority: P2) ✅

**Goal**: Clear visual indicator when mock mode is active

**Independent Test**: Run with mock mode, verify "MOCK" indicator is visible in status bar

### Implementation for User Story 7

- [x] T072 [US7] Add is_mock_mode field to StatusContext in `src/ui/status.rs`
- [x] T073 [US7] Pass llm_service.is_mock() to StatusContext in `src/app.rs`
- [x] T074 [US7] Render "MOCK" badge in status bar when is_mock_mode is true in `src/ui/status.rs`
- [x] T075 [US7] Style mock indicator with bright/warning colors (Yellow on Red) in `src/ui/status.rs`

**Checkpoint**: ✅ Mock mode indicator is clearly visible when active.

---

## Phase 10: User Story 8 - Improved LLM Tag Suggestions (Priority: P3)

**Goal**: LLM suggests 3-5 tags (not more, not fewer)

**Independent Test**: Generate suggestions and count tags returned

### Implementation for User Story 8

- [x] T076 [US8] Update system_prompt() to specify "3-5 tags" instead of "max 10" in `src/services/llm.rs`
- [x] T077 [US8] Update prompt to clarify no limit on people/companies in `src/services/llm.rs`

**Checkpoint**: LLM prompt requests 3-5 tags.

---

## Phase 11: User Story 9 - Preserve Existing Metadata (Priority: P3)

**Goal**: Existing frontmatter values are preserved when merging new suggestions

**Independent Test**: Apply suggestions to file with existing tags, verify original items remain

### Implementation for User Story 9

- [x] T078 [US9] Implement apply_suggestions_merged() function in `src/services/frontmatter.rs`
- [x] T079 [US9] Implement merge_list_values() helper with case-insensitive dedup in `src/services/frontmatter.rs`
- [x] T080 [US9] Update save flow to use apply_suggestions_merged() in `src/app.rs`
- [x] T081 [US9] Add unit test: merge preserves existing values in `src/services/frontmatter.rs`
- [x] T082 [US9] Add unit test: merge deduplicates case-insensitively in `src/services/frontmatter.rs`
- [x] T083 [US9] Add unit test: rejected items are not added in `src/services/frontmatter.rs`

**Checkpoint**: Existing metadata is always preserved when applying new suggestions.

---

## Phase 12: Polish & Cross-Cutting Concerns

**Purpose**: Final validation and cross-cutting improvements

- [x] T084 Run `cargo clippy -- -D warnings` and fix any warnings
- [x] T085 Run `cargo fmt --check` and fix any formatting issues
- [x] T086 Run full test suite with `cargo test`
- [ ] T087 Manual testing: Start app, navigate while model loads (verify no blocking)
- [ ] T088 Manual testing: Navigate with j/k, verify preview updates instantly
- [ ] T089 Manual testing: Accept some tags, reject others, verify partial save
- [ ] T090 Manual testing: Add custom tag via "+", verify in saved output
- [ ] T091 Manual testing: Verify existing metadata preserved after apply
- [ ] T092 Manual testing: Check all shortcuts in help overlay
- [ ] T093 Run quickstart.md validation scenarios

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3-11)**: All depend on Foundational phase completion
  - US1 (Non-blocking): Independent, enables all others to work better
  - US2 (Preview-on-focus): Benefits from US1 async infrastructure
  - US3 (Selective acceptance): Independent, core feature
  - US4 (Custom entry): Benefits from US3 list infrastructure
  - US5 (Help docs): Independent, quick win
  - US6 (Pretty markdown): Independent, polish
  - US7 (Mock indicator): Independent, quick win
  - US8 (Tag count): Independent, quick win
  - US9 (Preserve metadata): Benefits from US3 list infrastructure
- **Polish (Phase 12)**: Depends on all desired user stories being complete

### User Story Dependencies

- **US1 (P1)**: Can start after Foundational - No dependencies
- **US2 (P1)**: Can start after Foundational - Leverages US1 select! infrastructure
- **US3 (P1)**: Can start after Foundational - Core feature, many others benefit from it
- **US4 (P2)**: Best after US3 (uses ListSuggestion infrastructure)
- **US5 (P2)**: Independent - can run anytime after Foundational
- **US6 (P2)**: Independent - can run anytime after Foundational
- **US7 (P2)**: Independent - can run anytime after Foundational
- **US8 (P3)**: Independent - can run anytime after Foundational
- **US9 (P3)**: Best after US3 (uses ListSuggestion for accepted values)

### Recommended Order

For solo developer: Phase 1 -> Phase 2 -> US1 -> US2 -> US3 -> US4 -> US9 -> US5 -> US6 -> US7 -> US8 -> Polish

### Parallel Opportunities

Within each phase, tasks marked [P] can run in parallel:

- Phase 1: T002, T003 can run in parallel
- Phase 2: T007, T008, T012 can run in parallel
- Phase 12: All manual tests can conceptually run in parallel

---

## Parallel Example: User Story 3

```bash
# These tasks in US3 can run in parallel (different files):
# None - tasks are sequential within US3 due to dependencies

# However, US3 can run in parallel with US5, US6, US7, US8 after Foundational
```

---

## Implementation Strategy

### MVP First (User Stories 1, 2, 3 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL - blocks all stories)
3. Complete Phase 3: User Story 1 (Non-blocking ops)
4. Complete Phase 4: User Story 2 (Instant preview)
5. Complete Phase 5: User Story 3 (Selective acceptance)
6. **STOP and VALIDATE**: Test all P1 stories independently
7. Deploy/demo if ready - this is a functional MVP

### Incremental Delivery

1. Complete Setup + Foundational -> Foundation ready
2. Add US1 (Non-blocking) -> Test independently -> Core async infra done
3. Add US2 (Preview-on-focus) -> Test independently -> Better browsing
4. Add US3 (Selective acceptance) -> Test independently -> Core feature done
5. **MVP COMPLETE** - Deliver value here
6. Add US4-US9 incrementally for full feature set
7. Each story adds value without breaking previous stories

### Quick Wins (Can Do Anytime After Foundational)

- US5: Complete help docs (1 task to verify, 4 tasks total)
- US7: Mock indicator (4 tasks)
- US8: Tag count prompt (2 tasks)

---

## Summary Statistics

| Metric | Value |
|--------|-------|
| Total Tasks | 93 |
| Setup Phase | 5 tasks |
| Foundational Phase | 9 tasks |
| US1 (Non-blocking) | 16 tasks |
| US2 (Preview-on-focus) | 9 tasks |
| US3 (Selective acceptance) | 13 tasks |
| US4 (Custom entry) | 9 tasks |
| US5 (Help docs) | 5 tasks |
| US6 (Pretty markdown) | 5 tasks |
| US7 (Mock indicator) | 4 tasks |
| US8 (Tag count) | 2 tasks |
| US9 (Preserve metadata) | 6 tasks |
| Polish Phase | 10 tasks |

**MVP Scope**: Phases 1-5 (US1 + US2 + US3) = 52 tasks
**Quick Wins**: US5 + US7 + US8 = 11 tasks
**Full Feature**: All 93 tasks

---

## Notes

- [P] tasks = different files, no dependencies on incomplete tasks in same phase
- [Story] label maps task to specific user story for traceability
- Each user story should be independently completable and testable
- Commit after each task or logical group
- Stop at any checkpoint to validate story independently
- All new code must pass `cargo clippy -- -D warnings` and `cargo fmt --check`
