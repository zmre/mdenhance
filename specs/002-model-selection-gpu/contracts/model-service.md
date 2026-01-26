# Contract: Model Service Interface

**Feature**: 002-model-selection-gpu
**Date**: 2026-01-24
**Status**: Complete

## Overview

Defines the interface for the LLM model service, including model loading, switching, inference, and compute device management.

---

## ModelService Trait

```rust
/// Service for managing LLM models and inference.
#[async_trait]
pub trait ModelService: Send + Sync {
    /// Get the current model loading state.
    fn loading_state(&self) -> &ModelLoadingState;

    /// Get the detected compute device.
    fn compute_device(&self) -> &ComputeDevice;

    /// Get the currently loaded model ID, if any.
    fn current_model(&self) -> Option<&str>;

    /// Check if a model is loaded and ready for inference.
    fn is_ready(&self) -> bool;

    /// Load a model by ID.
    ///
    /// # Arguments
    /// * `model_id` - HuggingFace model identifier
    ///
    /// # Returns
    /// * `Ok(())` - Model loaded successfully
    /// * `Err(AppError::ModelDownload)` - Download failed
    /// * `Err(AppError::ModelInit)` - Initialization failed
    /// * `Err(AppError::AuthRequired)` - HuggingFace token needed
    async fn load_model(&mut self, model_id: &str) -> Result<()>;

    /// Switch to a different model.
    ///
    /// If an analysis is in progress, queues the switch for after completion.
    ///
    /// # Arguments
    /// * `model_id` - HuggingFace model identifier
    ///
    /// # Returns
    /// * `Ok(())` - Switch initiated (may complete async)
    /// * `Err(AppError::UnknownModel)` - Model not in registry
    async fn switch_model(&mut self, model_id: &str) -> Result<()>;

    /// Analyze a markdown file and generate suggestions.
    ///
    /// # Arguments
    /// * `file` - The markdown file to analyze
    ///
    /// # Returns
    /// * `Ok(suggestions)` - Generated suggestions
    /// * `Err(AppError::LlmInference)` - Inference failed
    async fn analyze(&self, file: &MarkdownFile) -> Result<Vec<Suggestion>>;

    /// Analyze with streaming token output.
    ///
    /// # Arguments
    /// * `file` - The markdown file to analyze
    /// * `token_tx` - Channel for streaming tokens
    ///
    /// # Returns
    /// * `Ok(suggestions)` - Final parsed suggestions
    async fn analyze_streaming(
        &self,
        file: &MarkdownFile,
        token_tx: mpsc::Sender<String>,
    ) -> Result<Vec<Suggestion>>;

    /// Get location/move suggestion for a file.
    async fn analyze_location(
        &self,
        file: &MarkdownFile,
        folder_tree: &str,
        root: &Path,
    ) -> Result<Option<LocationSuggestion>>;
}
```

---

## LlmService Implementation

The concrete implementation wrapping mistral.rs:

```rust
pub struct LlmService {
    /// mistral.rs model instance
    model: Option<MistralModel>,

    /// Service configuration
    config: LlmConfig,

    /// Current loading state
    loading_state: ModelLoadingState,

    /// Detected compute device
    compute_device: ComputeDevice,

    /// Model registry for validation
    registry: ModelRegistry,
}

impl LlmService {
    /// Create a new LLM service.
    pub fn new(config: LlmConfig) -> Self;

    /// Create a mock service for testing.
    pub fn mock() -> Self;

    /// Detect available compute device.
    fn detect_compute_device() -> ComputeDevice;
}
```

---

## Function Contracts

### `load_model`

**Preconditions**:
- `model_id` is a valid HuggingFace model identifier
- Network connectivity for first-time downloads
- Sufficient disk space for model files (2-20GB)
- If model requires auth, `HF_TOKEN` env var is set

**Postconditions**:
- `loading_state` is `Ready` with loaded model ID
- `current_model()` returns the loaded model ID
- `is_ready()` returns `true`

**Side Effects**:
- Downloads model files to HuggingFace cache if not present
- Allocates GPU/CPU memory for model weights
- Logs loading progress

**Error Conditions**:
- `ModelDownload`: Network error, invalid model ID, disk full
- `ModelInit`: VRAM/RAM insufficient, model architecture unsupported
- `AuthRequired`: Gated model without token

---

### `switch_model`

**Preconditions**:
- `model_id` exists in `ModelRegistry`

**Postconditions**:
- Previous model is unloaded (memory freed)
- New model is loaded
- `loading_state` reflects new model

**Side Effects**:
- If analysis in progress, switch is queued
- Emits loading progress events

**Error Conditions**:
- `UnknownModel`: Model not in curated registry

---

### `analyze`

**Preconditions**:
- `is_ready()` returns `true`
- `file` has valid content

**Postconditions**:
- Returns suggestions based on file analysis
- Does not modify file

**Side Effects**:
- GPU/CPU inference workload
- May take 2-30 seconds depending on content length and model

**Error Conditions**:
- `LlmInference`: Model inference failed, timeout

---

## ComputeDevice Detection Contract

```rust
/// Detect the available compute device.
///
/// Detection order:
/// 1. If compiled with `metal` feature and Metal available → Metal
/// 2. If compiled with `cuda` feature and CUDA device found → Cuda
/// 3. Otherwise → Cpu
///
/// # Returns
/// The best available compute device
pub fn detect_compute_device() -> ComputeDevice;
```

**Behavior by Platform**:

| Platform | Feature | Detection | Result |
|----------|---------|-----------|--------|
| macOS ARM | `metal` | Metal framework check | `ComputeDevice::Metal` |
| macOS x86 | none | N/A | `ComputeDevice::Cpu` |
| Linux + NVIDIA | `cuda` | CUDA driver check | `ComputeDevice::Cuda { ... }` |
| Linux no GPU | none | N/A | `ComputeDevice::Cpu` |
| Windows + NVIDIA | `cuda` | CUDA driver check | `ComputeDevice::Cuda { ... }` |

---

## Model Loading State Machine

```
                    ┌─────────────────┐
                    │      Idle       │
                    └────────┬────────┘
                             │ load_model()
                             ▼
                    ┌─────────────────┐
         ┌──────────│    Loading      │──────────┐
         │          └────────┬────────┘          │
         │                   │                   │
    timeout/error       success              auth_error
         │                   │                   │
         ▼                   ▼                   ▼
┌─────────────────┐ ┌─────────────────┐ ┌─────────────────┐
│      Error      │ │      Ready      │ │   AuthRequired  │
└─────────────────┘ └────────┬────────┘ └─────────────────┘
                             │
                    switch_model()
                             │
                             ▼
                    ┌─────────────────┐
                    │    Loading      │ (new model)
                    └─────────────────┘
```

---

## Status Bar Format Contract

The status bar compute indicator follows this format:

| State | Format | Example |
|-------|--------|---------|
| CPU mode | `CPU` | `CPU` |
| Metal GPU | `GPU: Metal` | `GPU: Metal` |
| CUDA GPU | `GPU: <device>` | `GPU: RTX 4090` |
| Loading | `Loading: <model>...` | `Loading: Llama 3.2...` |
| Error | `Model Error` | `Model Error` |

Width: 20 characters maximum (truncate device name if needed)

---

## CLI Argument Contract

```rust
/// Command line arguments for model selection.
#[derive(Parser)]
pub struct Args {
    // Existing args...

    /// Override model selection (HuggingFace ID or display name)
    #[arg(long, value_name = "MODEL")]
    pub model: Option<String>,
}
```

**Resolution Order**:
1. CLI `--model` argument (highest priority)
2. Config file `selected_model`
3. Default model from registry

**Validation**:
- Model must exist in `ModelRegistry`
- If not found, show error with list of valid models
