# Feature Specification: Model Selection with GPU Acceleration

**Feature Branch**: `002-model-selection-gpu`
**Created**: 2026-01-24
**Status**: Draft
**Input**: User description: "I want a new feature where I can specify the model that I use for coming up with tag and description and title suggestions. The current suggestions are not very good. I also want to try changing the default model to Llama-3.2-3B-Instruct as a test. We should have a way in the UI to change models on the fly from the available ones and we should have a list of smaller models that are good at summarization and that mistral.rs can work with loaded up. While we're enhancing our model capabilities, I'd like to indicate to the user in the status bar whether or not GPU acceleration is being used, and if we don't currently support that, then we need to support GPU acceleration when possible."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Select LLM Model from UI (Priority: P1)

As a user analyzing markdown files, I want to select which LLM model to use for generating tag, title, and description suggestions so that I can choose the model that produces the best quality suggestions for my content.

**Why this priority**: This is the core feature request - improving suggestion quality by allowing model selection. Without this, users are stuck with potentially suboptimal suggestions.

**Independent Test**: Launch the app, press a key to open model selection, choose a different model from the list, analyze a file, and verify suggestions come from the selected model. Delivers immediate value by giving users control over suggestion quality.

**Acceptance Scenarios**:

1. **Given** the app is running in Browse or Review mode, **When** the user presses the model selection key (M), **Then** a model selection overlay appears showing all available models with their descriptions.
2. **Given** the model selection overlay is visible, **When** the user navigates to a model and confirms selection, **Then** the selected model becomes active and the overlay closes.
3. **Given** a model is selected, **When** the user analyzes a new file, **Then** the analysis uses the newly selected model.
4. **Given** a model is currently loading, **When** the user selects a different model, **Then** the system queues the switch and shows a loading indicator.

---

### User Story 2 - View GPU Acceleration Status (Priority: P2)

As a user, I want to see in the status bar whether GPU acceleration is being used for LLM inference so that I understand why analysis might be fast or slow and can troubleshoot performance issues.

**Why this priority**: Transparency about system capabilities helps users understand performance and make informed decisions about model selection. This is critical feedback for the user experience.

**Independent Test**: Launch the app on a system with GPU support, check the status bar shows "GPU: Metal" (or CUDA/ROCm). Launch on a CPU-only system, verify status shows "CPU". Delivers immediate visibility into system capabilities.

**Acceptance Scenarios**:

1. **Given** the app starts on a system with compatible GPU, **When** GPU acceleration is successfully initialized, **Then** the status bar displays "GPU: [type]" (e.g., "GPU: Metal", "GPU: CUDA").
2. **Given** the app starts on a system without GPU or with incompatible GPU, **When** initialization completes, **Then** the status bar displays "CPU" mode indicator.
3. **Given** GPU initialization fails, **When** the app falls back to CPU, **Then** a warning message is briefly shown and status bar reflects CPU mode.
4. **Given** the user is viewing the status bar, **When** they look at the compute indicator, **Then** it is clearly visible and easily understood.

---

### User Story 3 - Pre-configured Model Library (Priority: P3)

As a user, I want access to a curated list of smaller models optimized for summarization that work with mistral.rs so that I don't have to research which models are compatible and performant.

**Why this priority**: Reduces friction by providing good defaults. Users shouldn't need to know HuggingFace model IDs - they should have a curated list of known-good options.

**Independent Test**: Open model selection overlay, see a list of at least 4-5 pre-configured models with names and descriptions. Each model should have information about size and capabilities. Delivers immediate value by eliminating research burden.

**Acceptance Scenarios**:

1. **Given** the model selection overlay is open, **When** viewing the model list, **Then** at least 4 curated models are shown with user-friendly names.
2. **Given** a model is listed, **When** viewing its entry, **Then** it shows: display name, size/parameter count, and brief capability description.
3. **Given** the curated model list exists, **When** the app starts, **Then** the default model is Llama-3.2-3B-Instruct (or first available compatible model).
4. **Given** a user selects a curated model, **When** the model loads, **Then** it loads successfully without additional configuration.

---

### User Story 4 - Persist Model Selection (Priority: P4)

As a user, I want my model selection to be saved so that I don't have to re-select my preferred model every time I start the application.

**Why this priority**: Quality of life improvement. Once users find a model they like, they shouldn't have to reconfigure each session.

**Independent Test**: Select a model, close the app, reopen the app, verify the previously selected model is active. Delivers convenience for regular users.

**Acceptance Scenarios**:

1. **Given** a user has selected a model, **When** the application closes and reopens, **Then** the previously selected model is automatically loaded.
2. **Given** the user has never selected a model, **When** the app starts, **Then** the default model (Llama-3.2-3B-Instruct) is used.
3. **Given** the saved model is no longer available, **When** the app starts, **Then** it falls back to the default model and shows a warning.

---

### User Story 5 - CLI Model Specification (Priority: P5)

As a power user, I want to specify a model via command-line arguments so that I can script or automate my workflow with specific models.

**Why this priority**: Power user feature that enables automation. Important for advanced workflows but not needed for basic usage.

**Independent Test**: Run `mdenhance --model "meta-llama/Llama-3.2-3B-Instruct" /path/to/notes`, verify that specific model is loaded. Delivers automation capability for power users.

**Acceptance Scenarios**:

1. **Given** a user runs the app with `--model <model-id>`, **When** the app starts, **Then** the specified model is loaded instead of the default/saved model.
2. **Given** a user specifies an invalid model, **When** the app starts, **Then** an error message is shown with guidance on valid models.
3. **Given** a user specifies a model via CLI and also has a saved preference, **When** the app starts, **Then** the CLI argument takes precedence.

---

### Edge Cases

- What happens when a model download fails mid-stream?
  - System shows error message, remains on previous model or uses CPU mock mode
- How does the system handle network disconnection during model download?
  - Pauses download, shows status, resumes when connection restored or allows cancel
- What happens if the selected model exceeds available RAM/VRAM?
  - System detects and warns user before loading, suggests smaller models or lower quantization
- How does the system handle corrupted model files?
  - Validates model integrity, prompts re-download if corrupted
- What happens when switching models during active analysis?
  - Current analysis completes with old model, next analysis uses new model

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST display a list of available LLM models in a selection overlay accessible via keyboard shortcut (M key)
- **FR-002**: System MUST include at least 4 pre-configured models optimized for summarization and metadata extraction
- **FR-003**: System MUST set Llama-3.2-3B-Instruct as the new default model
- **FR-004**: System MUST support GPU acceleration when compatible hardware is detected (Metal on macOS, CUDA on NVIDIA, ROCm on AMD)
- **FR-005**: System MUST display current compute mode (GPU type or CPU) in the status bar
- **FR-006**: System MUST fall back to CPU mode gracefully when GPU is unavailable
- **FR-007**: System MUST persist the user's model selection between sessions
- **FR-008**: System MUST allow model specification via CLI `--model` argument
- **FR-009**: System MUST show model loading progress indicator during model downloads and initialization
- **FR-010**: System MUST display model-related errors with actionable guidance
- **FR-011**: System MUST allow the user to navigate and select models using keyboard navigation (j/k/Enter)
- **FR-012**: System MUST show each model's display name, size/parameters, and description in the selection UI
- **FR-013**: System MUST complete model switching without requiring application restart

### Key Entities

- **Model**: Represents an LLM model configuration with: ID (HuggingFace identifier), display name, parameter count, description, required quantization options, and compatibility flags
- **ComputeDevice**: Represents the inference hardware: type (CPU, Metal, CUDA, ROCm), device name, memory capacity, and initialization status
- **ModelLibrary**: Collection of pre-configured models with their metadata, organized for easy user selection

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Users can switch between at least 4 different models within the UI in under 3 interactions (open menu, navigate, select)
- **SC-002**: Model loading status is visible to users within 1 second of initiating a model change
- **SC-003**: GPU vs CPU mode is clearly visible in status bar at all times during operation
- **SC-004**: Selected model persists correctly across 100% of normal application restarts
- **SC-005**: GPU acceleration is automatically detected and used when available, with no user configuration required
- **SC-006**: Users report improved suggestion quality when using Llama-3.2-3B-Instruct vs. previous default (qualitative)
- **SC-007**: Model selection overlay opens within 200ms of pressing the shortcut key
- **SC-008**: 95% of users can successfully change models without consulting documentation

## Assumptions

- Users have internet connectivity for initial model downloads (models are cached locally after first download)
- Sufficient disk space exists for model storage (3-10GB per model depending on quantization)
- HuggingFace model hub remains accessible for model downloads
- mistral.rs library continues to support the selected model architectures
- Users understand the trade-off between model size and quality (larger models = better quality but slower/more resources)
- System has at least 8GB RAM for CPU inference or 4GB VRAM for GPU inference
