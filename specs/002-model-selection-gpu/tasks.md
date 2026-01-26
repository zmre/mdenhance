# Tasks: Model Selection with GPU Acceleration

**Input**: Design documents from `/specs/002-model-selection-gpu/`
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
- **Modules**: `src/models/`, `src/services/`, `src/ui/`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project configuration and dependency updates

- [X] T001 Update Cargo.toml to add `metal` and `cuda` feature flags for mistralrs dependency
- [X] T002 [P] Add `async-trait` crate to Cargo.toml for ModelService trait
- [X] T003 [P] Create tests/unit/ directory structure if not exists

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**CRITICAL**: No user story work can begin until this phase is complete

### Core Types (Required by multiple stories)

- [X] T004 [P] Create src/models/model_info.rs with ModelInfo struct (id, display_name, parameters, description, is_default, min_ram_gb, min_vram_gb, requires_auth) per data-model.md
- [X] T005 [P] Create src/models/compute_device.rs with ComputeDevice enum (Cpu, Metal, Cuda, Rocm) and status_display() method per data-model.md
- [X] T006 [P] Create src/models/model_loading_state.rs with ModelLoadingState enum (Idle, Loading, Ready, Error) per data-model.md
- [X] T007 Update src/models/mod.rs to export ModelInfo, ComputeDevice, ModelLoadingState

### Error Types (Required by all stories)

- [X] T008 Add new error variants to src/error.rs: ModelDownload, ModelInit, UnknownModel, InsufficientMemory, AuthRequired per data-model.md

### Model Registry (Required by US1, US3, US5)

- [X] T009 Create src/services/model_registry.rs with ModelRegistry struct containing 7 curated models from plan.md
- [X] T010 Implement ModelRegistry::default(), all(), default_model(), find(), find_by_name() methods per data-model.md
- [X] T011 Update src/services/mod.rs to export model_registry module

**Checkpoint**: Foundation ready - user story implementation can now begin

---

## Phase 3: User Story 1 - Select LLM Model from UI (Priority: P1) MVP

**Goal**: Allow users to select which LLM model to use via keyboard overlay

**Independent Test**: Launch the app, press M key, model selection overlay appears with 7 models, navigate with j/k, select with Enter, overlay closes, status bar shows selected model

### Implementation for User Story 1

- [X] T012 [US1] Create src/ui/model_selector.rs with ModelSelectorState struct (models, selected_index, active_model_id, visible) per data-model.md
- [X] T013 [US1] Implement ModelSelectorState::new(), select_previous(), select_next(), selected_model() methods in src/ui/model_selector.rs
- [X] T014 [US1] Implement render function for model selection overlay in src/ui/model_selector.rs using ratatui (list with highlighting, descriptions)
- [X] T015 [US1] Update src/ui/mod.rs to export model_selector module
- [X] T016 [US1] Add model_selector: Option<ModelSelectorState> field to AppState in src/app.rs
- [X] T017 [US1] Add model_loading: ModelLoadingState field to AppState in src/app.rs
- [X] T018 [US1] Implement M key handler in src/app.rs to toggle model selector overlay visibility
- [X] T019 [US1] Implement j/k navigation handlers in src/app.rs when model selector is visible
- [X] T020 [US1] Implement Enter key handler in src/app.rs to confirm model selection and trigger model switch
- [X] T021 [US1] Implement Esc key handler in src/app.rs to close model selector without changing model
- [X] T022 [US1] Integrate model selector overlay rendering in main draw loop in src/app.rs (render on top of main UI when visible)
- [X] T023 [US1] Add loading indicator display in src/ui/model_selector.rs for when model is loading

**Checkpoint**: User Story 1 complete - model selection UI fully functional and independently testable

---

## Phase 4: User Story 2 - View GPU Acceleration Status (Priority: P2)

**Goal**: Display compute device (GPU/CPU) status in the status bar

**Independent Test**: Launch app, verify status bar shows "GPU: Metal" (macOS), "GPU: RTX XXXX" (NVIDIA), or "CPU" (fallback)

### Implementation for User Story 2

- [X] T024 [US2] Implement detect_compute_device() function in src/models/compute_device.rs using cfg feature flags for metal/cuda
- [X] T025 [US2] Add compute_device: ComputeDevice field to AppState in src/app.rs
- [X] T026 [US2] Call detect_compute_device() during app initialization in src/app.rs
- [X] T027 [US2] Modify src/ui/status.rs to display compute device status (GPU: Metal | GPU: CUDA | CPU) in status bar right section
- [X] T028 [US2] Add model loading status display to src/ui/status.rs ("Loading: Llama 3.2..." during model load)
- [X] T029 [US2] Handle GPU fallback to CPU in src/app.rs - show brief warning when GPU unavailable

**Checkpoint**: User Story 2 complete - GPU status visible in status bar

---

## Phase 5: User Story 3 - Pre-configured Model Library (Priority: P3)

**Goal**: Provide curated list of 7 models optimized for summarization

**Independent Test**: Open model selector, verify 7 models shown with display names, parameter counts, and descriptions per plan.md

### Implementation for User Story 3

- [X] T030 [US3] Populate ModelRegistry with all 7 curated models per plan.md in src/services/model_registry.rs:
  - meta-llama/Llama-3.2-3B-Instruct (default)
  - microsoft/Phi-3.5-mini-instruct
  - HuggingFaceTB/SmolLM3-3B
  - Qwen/Qwen3-8B
  - openai/gpt-oss-20b
  - deepseek-ai/DeepSeek-R1-Distill-Llama-8B
  - deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B
- [X] T031 [US3] Add memory requirement display (min_ram_gb, min_vram_gb) to model list in src/ui/model_selector.rs
- [X] T032 [US3] Highlight default model in src/ui/model_selector.rs (show "(default)" indicator)
- [X] T033 [US3] Add requires_auth indicator to models requiring HuggingFace token in src/ui/model_selector.rs

**Checkpoint**: User Story 3 complete - curated model library visible and informative

---

## Phase 6: User Story 4 - Persist Model Selection (Priority: P4)

**Goal**: Save selected model to config file, restore on app restart

**Independent Test**: Select a model, quit app, relaunch app, verify same model is selected

### Implementation for User Story 4

- [X] T034 [US4] Add selected_model: String field to AppConfig in src/config.rs with default "meta-llama/Llama-3.2-3B-Instruct"
- [X] T035 [US4] Implement model preference loading in src/config.rs - read from config.toml on startup
- [X] T036 [US4] Implement model preference saving in src/config.rs - write to config.toml when model changes
- [X] T037 [US4] Load saved model preference during app initialization in src/app.rs
- [X] T038 [US4] Call save_config() when model selection changes in src/app.rs
- [X] T039 [US4] Handle missing/invalid saved model gracefully in src/app.rs - fall back to default model with warning

**Checkpoint**: User Story 4 complete - model preference persists across sessions

---

## Phase 7: User Story 5 - CLI Model Specification (Priority: P5)

**Goal**: Allow `--model` CLI argument to override model selection

**Independent Test**: Run `mdenhance --model "SmolLM3 3B" /path`, verify that model is selected instead of saved preference

### Implementation for User Story 5

- [X] T040 [US5] Add --model argument to Args struct in src/main.rs using clap (accepts HuggingFace ID or display name)
- [X] T041 [US5] Implement model resolution logic in src/main.rs - try ID first, then display name lookup
- [X] T042 [US5] Pass CLI model override to AppState initialization in src/main.rs
- [X] T043 [US5] Implement model resolution order in src/app.rs: CLI arg > config file > default
- [X] T044 [US5] Add --list-models flag to display available models and exit in src/main.rs
- [X] T045 [US5] Display error with valid model list when invalid model specified in src/main.rs

**Checkpoint**: User Story 5 complete - CLI model specification works

---

## Phase 8: Real LLM Integration (Core Infrastructure)

**Purpose**: Replace mock LLM with real mistral.rs integration

**Note**: This phase enables actual AI suggestions - required for production use

### Implementation

- [X] T046 Add model_id: String and compute_device: ComputeDevice fields to LlmConfig in src/services/llm.rs
- [X] T047 Implement real model loading in LlmService::initialize() using mistralrs::TextModelBuilder in src/services/llm.rs
- [X] T048 Implement GPU/CPU device selection based on compute_device in src/services/llm.rs
- [X] T049 Implement HF_TOKEN environment variable handling for gated models in src/services/llm.rs
- [X] T050 Implement real inference in LlmService::analyze() using loaded model in src/services/llm.rs
- [X] T051 Implement model switching in LlmService::switch_model() - drop old model, load new in src/services/llm.rs
- [X] T052 Add loading progress tracking in src/services/llm.rs - update ModelLoadingState during load
- [X] T053 Wire up model loading state to UI loading indicator in src/app.rs
- [X] T054 Handle model loading errors gracefully in src/app.rs - show error message, keep using previous model

**Checkpoint**: Real LLM integration complete - actual AI suggestions working

---

## Phase 9: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

### Testing

- [X] T055 [P] Create tests/unit/model_registry_test.rs with tests for default_model, find, find_by_name (tests inline in model_registry.rs)
- [X] T056 [P] Create tests/unit/compute_device_test.rs with tests for status_display, is_gpu (tests inline in compute_device.rs)
- [X] T057 [P] Add tests for ModelSelectorState navigation in src/ui/model_selector.rs (tests inline)

### Error Handling & Edge Cases

- [X] T058 Handle model download failure mid-stream in src/services/llm.rs - show error, remain on previous model
- [X] T059 Handle insufficient memory detection in src/services/llm.rs - warn user before loading
- [X] T060 Handle model switching during active analysis in src/app.rs - queue switch, complete current analysis first

### Validation

- [X] T061 Run quickstart.md verification steps manually
- [X] T062 Verify model selection overlay opens in <200ms
- [X] T063 Final cargo clippy --pedantic pass and fix any warnings
- [X] T064 Final cargo fmt pass

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Story 1 (Phase 3)**: Depends on Foundational - Can start after Phase 2
- **User Story 2 (Phase 4)**: Depends on Foundational - Can start after Phase 2 (parallel with US1)
- **User Story 3 (Phase 5)**: Depends on Foundational - Can start after Phase 2 (parallel with US1/US2)
- **User Story 4 (Phase 6)**: Depends on US1 model selection being implemented
- **User Story 5 (Phase 7)**: Depends on Foundational - Can start after Phase 2 (parallel with US1)
- **Real LLM (Phase 8)**: Depends on US1-US5 structure being in place
- **Polish (Phase 9)**: Depends on all user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2) - No dependencies on other stories
- **User Story 2 (P2)**: Can start after Foundational (Phase 2) - No dependencies on other stories
- **User Story 3 (P3)**: Can start after Foundational (Phase 2) - Registry already created in Foundational
- **User Story 4 (P4)**: Depends on US1 for model selection UI to save from
- **User Story 5 (P5)**: Can start after Foundational (Phase 2) - No dependencies on other stories

### Parallel Opportunities

- All Setup tasks marked [P] can run in parallel
- All Foundational tasks T004-T006 can run in parallel (different files)
- User Stories 1, 2, 3, 5 can start in parallel after Foundational completes
- User Story 4 must wait for US1 model selection UI
- All test tasks in Phase 9 can run in parallel

---

## Parallel Example: Foundational Phase

```bash
# Launch all model type files together:
Task: "Create src/models/model_info.rs"
Task: "Create src/models/compute_device.rs"
Task: "Create src/models/model_loading_state.rs"
```

## Parallel Example: User Stories 1, 2, 3, 5

```bash
# After Foundational completes, these can start in parallel:
Task: "Create src/ui/model_selector.rs" (US1)
Task: "Implement detect_compute_device()" (US2)
Task: "Populate ModelRegistry with 7 models" (US3)
Task: "Add --model argument to Args struct" (US5)
```

---

## Implementation Strategy

### MVP First (User Story 1 + 2)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL - blocks all stories)
3. Complete Phase 3: User Story 1 (Model Selection UI)
4. Complete Phase 4: User Story 2 (GPU Status Display)
5. **STOP and VALIDATE**: Users can now select models and see GPU status
6. Deploy/demo if ready - this is the core MVP!

### Incremental Delivery

1. Setup + Foundational → Foundation ready
2. Add US1 (Model Selection UI) → Test independently → Core interaction working
3. Add US2 (GPU Status) → Test independently → Visibility into compute
4. Add US3 (Model Library) → Test independently → Rich model information
5. Add US4 (Persistence) → Test independently → Quality of life
6. Add US5 (CLI Model) → Test independently → Automation support
7. Add Real LLM (Phase 8) → Test independently → Real AI suggestions
8. Polish phase → Production ready

### Parallel Team Strategy

With multiple developers after Foundational:

1. Team completes Setup + Foundational together
2. Once Foundational is done:
   - Developer A: User Story 1 (Model Selection UI)
   - Developer B: User Story 2 (GPU Status) + User Story 3 (Model Library)
   - Developer C: User Story 5 (CLI) + Phase 8 (Real LLM prep)
3. After US1 completes: Add User Story 4 (Persistence)
4. Integrate and polish

---

## Notes

- [P] tasks = different files, no dependencies
- [Story] label maps task to specific user story for traceability
- Each user story should be independently completable and testable
- Commit after each task or logical group
- Stop at any checkpoint to validate story independently
- Phase 8 (Real LLM) can be deferred - app works with mock mode until then
- Avoid: vague tasks, same file conflicts, cross-story dependencies that break independence
