# Implementation Plan: Model Selection with GPU Acceleration

**Branch**: `002-model-selection-gpu` | **Date**: 2026-01-24 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `/specs/002-model-selection-gpu/spec.md`

## Summary

Enable users to select from a curated list of LLM models for generating metadata suggestions, with the default set to Llama-3.2-3B-Instruct. Add GPU acceleration support (Metal on macOS, CUDA on NVIDIA) with status bar visibility, and allow model specification via CLI. This replaces the current mock-only LLM implementation with real mistral.rs integration.

## Technical Context

**Language/Version**: Rust 2024 edition (1.75+)
**Primary Dependencies**: mistralrs (git), ratatui 0.30, crossterm 0.29, tokio 1.40, clap 4
**Storage**: ~/.config/mdenhance/config.toml (model preference persistence)
**Testing**: cargo test, integration tests for model loading
**Target Platform**: macOS (Metal), Linux (CUDA/CPU), Windows (CPU/CUDA)
**Project Type**: Single TUI application
**Performance Goals**: Model selection overlay opens in <200ms, model switching without restart
**Constraints**: First model load may take 30-60s for download; subsequent loads from cache
**Scale/Scope**: 7 curated models, single-user local application

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Gate | Status | Notes |
|------|--------|-------|
| Zero warnings from cargo build | ✅ | Existing codebase is clean |
| Clippy pedantic level | ✅ | Must maintain on new code |
| cargo fmt before commit | ✅ | Standard workflow |
| Functions ≤50 lines | ✅ | Will enforce in design |
| Public APIs documented | ✅ | All new public items need `///` |
| thiserror for errors | ✅ | Already using in error.rs |
| No unsafe code | ✅ | mistral.rs handles unsafe internally |
| Tests for new functionality | ✅ | Unit + integration tests required |
| UI response <16ms | ✅ | Model loading is async, UI stays responsive |
| Startup <100ms | ⚠️ | Model loading must be deferred/async |
| Async file operations | ✅ | Already implemented |

**Constitution Compliance**: All gates pass. Startup time gate requires model loading to be deferred until first analysis request or explicit user action.

## Project Structure

### Documentation (this feature)

```text
specs/002-model-selection-gpu/
├── plan.md              # This file
├── spec.md              # Feature specification
├── research.md          # Phase 0 output - mistral.rs integration research
├── data-model.md        # Phase 1 output - model/compute device types
├── contracts/           # Phase 1 output - LLM service interface
│   └── model-service.md # Model loading and inference contracts
├── quickstart.md        # Phase 1 output - verification steps
├── checklists/
│   └── requirements.md  # Spec quality checklist
└── tasks.md             # Phase 2 output (from /speckit.tasks)
```

### Source Code (repository root)

```text
src/
├── models/
│   ├── mod.rs           # Add ModelInfo, ComputeDevice exports
│   ├── model_info.rs    # NEW: Model metadata struct
│   └── compute_device.rs # NEW: GPU/CPU device detection
├── services/
│   ├── mod.rs           # Add model_registry export
│   ├── llm.rs           # MODIFY: Real mistral.rs integration
│   └── model_registry.rs # NEW: Curated model library
├── ui/
│   ├── mod.rs           # Add model_selector export
│   ├── model_selector.rs # NEW: Model selection overlay
│   └── status.rs        # MODIFY: Add compute device indicator
├── config.rs            # MODIFY: Add selected_model field
├── app.rs               # MODIFY: Model selection handling
└── main.rs              # MODIFY: CLI --model argument handling

tests/
├── unit/
│   └── model_registry_test.rs # NEW: Model library tests
└── integration/
    └── model_loading_test.rs  # NEW: Model initialization tests
```

**Structure Decision**: Extends existing single-project structure. New modules for model management, overlay UI for selection. Minimal changes to existing architecture.

## Complexity Tracking

No constitution violations requiring justification.

## Curated Model Library

Based on user requirements, the following models will be offered:

| Display Name | HuggingFace ID | Parameters | Use Case |
|-------------|----------------|------------|----------|
| Llama 3.2 3B (Default) | `meta-llama/Llama-3.2-3B-Instruct` | 3B | General summarization, multilingual |
| Phi-3.5 Mini | `microsoft/Phi-3.5-mini-instruct` | 3.8B | 128K context, long documents |
| SmolLM3 3B | `HuggingFaceTB/SmolLM3-3B` | 3B | Efficient reasoning, 128K context |
| Qwen3 8B | `Qwen/Qwen3-8B` | 8B | Strong reasoning, multilingual |
| GPT-OSS 20B | `openai/gpt-oss-20b` | 21B (3.6B active) | Advanced reasoning, Apache 2.0 |
| DeepSeek R1 Llama 8B | `deepseek-ai/DeepSeek-R1-Distill-Llama-8B` | 8B | Reasoning distilled from R1 |
| DeepSeek R1 Qwen 1.5B | `deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B` | 1.5B | Smallest, fastest option |

## GPU Acceleration Support

| Platform | Backend | Feature Flag | Detection |
|----------|---------|--------------|-----------|
| macOS | Metal | `--features metal` | Automatic via mistral.rs |
| Linux/Windows NVIDIA | CUDA | `--features cuda` | Automatic via mistral.rs |
| Linux AMD | ROCm | TBD | Future enhancement |
| Fallback | CPU | Default | Always available |

## Implementation Phases

### Phase 0: Research (research.md)
- Validate mistral.rs API for model loading
- Confirm GPU detection approach
- Test model download/caching behavior

### Phase 1: Design (data-model.md, contracts/, quickstart.md)
- Define ModelInfo, ComputeDevice types
- Define model loading/switching interface
- Define status bar compute indicator format

### Phase 2: Tasks (tasks.md via /speckit.tasks)
- Generate implementation task breakdown

### Phase 3: Implementation (via /speckit.implement)
- Execute tasks with test-first approach
