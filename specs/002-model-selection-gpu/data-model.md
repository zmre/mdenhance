# Data Model: Model Selection with GPU Acceleration

**Feature**: 002-model-selection-gpu
**Date**: 2026-01-24
**Status**: Complete

## Core Types

### ModelInfo

Represents metadata about an available LLM model.

```rust
/// Metadata about an LLM model available for selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelInfo {
    /// HuggingFace model identifier (e.g., "meta-llama/Llama-3.2-3B-Instruct")
    pub id: String,

    /// User-friendly display name (e.g., "Llama 3.2 3B")
    pub display_name: String,

    /// Parameter count description (e.g., "3B", "8B", "21B (3.6B active)")
    pub parameters: String,

    /// Brief description of the model's strengths
    pub description: String,

    /// Whether this is the default model
    pub is_default: bool,

    /// Minimum RAM required in GB (approximate)
    pub min_ram_gb: u32,

    /// Minimum VRAM required in GB for GPU inference (approximate)
    pub min_vram_gb: u32,

    /// Whether the model requires HuggingFace authentication
    pub requires_auth: bool,
}
```

**Invariants**:
- `id` must be a valid HuggingFace model identifier
- `display_name` must be ≤30 characters for UI display
- Exactly one model in the registry should have `is_default = true`

---

### ComputeDevice

Represents the hardware device used for LLM inference.

```rust
/// Hardware device used for LLM inference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComputeDevice {
    /// CPU-only inference (fallback)
    Cpu,

    /// Apple Silicon GPU via Metal
    Metal,

    /// NVIDIA GPU via CUDA
    Cuda {
        /// GPU device name (e.g., "RTX 4090")
        device_name: String,
        /// Available VRAM in GB
        vram_gb: u32,
    },

    /// AMD GPU via ROCm (future)
    Rocm {
        /// GPU device name
        device_name: String,
    },
}

impl ComputeDevice {
    /// Returns true if this is a GPU device.
    pub fn is_gpu(&self) -> bool {
        !matches!(self, Self::Cpu)
    }

    /// Returns a short display string for the status bar.
    pub fn status_display(&self) -> String {
        match self {
            Self::Cpu => "CPU".to_string(),
            Self::Metal => "GPU: Metal".to_string(),
            Self::Cuda { device_name, .. } => format!("GPU: {}", device_name),
            Self::Rocm { device_name } => format!("GPU: {}", device_name),
        }
    }
}
```

---

### ModelLoadingState

Tracks the current state of model loading/switching.

```rust
/// State of model loading operation.
#[derive(Debug, Clone, PartialEq)]
pub enum ModelLoadingState {
    /// No model loaded, service idle
    Idle,

    /// Model is being downloaded or initialized
    Loading {
        /// Model being loaded
        model_id: String,
        /// Progress percentage (0.0 - 1.0), None if indeterminate
        progress: Option<f32>,
        /// Current status message
        status: String,
    },

    /// Model is loaded and ready for inference
    Ready {
        /// Currently loaded model
        model_id: String,
        /// Time taken to load in seconds
        load_time_secs: f32,
    },

    /// Model loading failed
    Error {
        /// Model that failed to load
        model_id: String,
        /// Error message
        message: String,
    },
}
```

---

### ModelRegistry

Static registry of curated models.

```rust
/// Registry of available models.
pub struct ModelRegistry {
    models: Vec<ModelInfo>,
}

impl ModelRegistry {
    /// Create the default registry with curated models.
    pub fn default() -> Self { ... }

    /// Get all available models.
    pub fn all(&self) -> &[ModelInfo] { ... }

    /// Get the default model.
    pub fn default_model(&self) -> &ModelInfo { ... }

    /// Find a model by ID.
    pub fn find(&self, id: &str) -> Option<&ModelInfo> { ... }

    /// Find a model by display name (case-insensitive).
    pub fn find_by_name(&self, name: &str) -> Option<&ModelInfo> { ... }
}
```

---

## Modified Types

### LlmConfig (Existing - Modified)

Add fields to support model selection:

```rust
pub struct LlmConfig {
    // Existing fields...
    pub model_path: Option<String>,
    pub quantization: Quantization,
    pub mock_mode: bool,
    pub timeout_secs: u64,
    pub max_tokens: usize,

    // New fields
    /// Selected model ID (HuggingFace identifier)
    pub model_id: String,

    /// Detected/selected compute device
    pub compute_device: ComputeDevice,
}
```

---

### AppConfig (Existing - Modified)

Add model persistence:

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    // Existing fields...

    /// Persisted model selection
    #[serde(default = "default_model_id")]
    pub selected_model: String,
}

fn default_model_id() -> String {
    "meta-llama/Llama-3.2-3B-Instruct".to_string()
}
```

---

### AppState (Existing - Modified)

Add model selection state:

```rust
pub struct AppState {
    // Existing fields...

    /// Model selection overlay state
    pub model_selector: Option<ModelSelectorState>,

    /// Current model loading state
    pub model_loading: ModelLoadingState,

    /// Current compute device
    pub compute_device: ComputeDevice,
}
```

---

### ModelSelectorState (New)

State for the model selection overlay.

```rust
/// State for the model selection overlay.
#[derive(Debug, Clone)]
pub struct ModelSelectorState {
    /// Available models
    pub models: Vec<ModelInfo>,

    /// Currently selected index
    pub selected_index: usize,

    /// Currently active model ID (for highlighting)
    pub active_model_id: String,

    /// Whether the overlay is visible
    pub visible: bool,
}

impl ModelSelectorState {
    /// Create a new selector state.
    pub fn new(registry: &ModelRegistry, active_model_id: &str) -> Self { ... }

    /// Move selection up.
    pub fn select_previous(&mut self) { ... }

    /// Move selection down.
    pub fn select_next(&mut self) { ... }

    /// Get the currently highlighted model.
    pub fn selected_model(&self) -> &ModelInfo { ... }
}
```

---

## Error Types

Add new error variants to `AppError`:

```rust
#[derive(Debug, Error)]
pub enum AppError {
    // Existing variants...

    /// Model download failed
    #[error("Failed to download model: {0}")]
    ModelDownload(String),

    /// Model initialization failed
    #[error("Failed to initialize model: {0}")]
    ModelInit(String),

    /// Invalid model ID
    #[error("Unknown model: {0}")]
    UnknownModel(String),

    /// Insufficient memory for model
    #[error("Insufficient memory for model {model}: requires {required_gb}GB, available {available_gb}GB")]
    InsufficientMemory {
        model: String,
        required_gb: u32,
        available_gb: u32,
    },

    /// HuggingFace authentication required
    #[error("Model {0} requires HuggingFace authentication. Set HF_TOKEN environment variable.")]
    AuthRequired(String),
}
```

---

## Curated Model Data

```rust
impl ModelRegistry {
    pub fn default() -> Self {
        Self {
            models: vec![
                ModelInfo {
                    id: "meta-llama/Llama-3.2-3B-Instruct".to_string(),
                    display_name: "Llama 3.2 3B".to_string(),
                    parameters: "3B".to_string(),
                    description: "General summarization, 8 languages".to_string(),
                    is_default: true,
                    min_ram_gb: 8,
                    min_vram_gb: 4,
                    requires_auth: true,
                },
                ModelInfo {
                    id: "microsoft/Phi-3.5-mini-instruct".to_string(),
                    display_name: "Phi-3.5 Mini".to_string(),
                    parameters: "3.8B".to_string(),
                    description: "128K context, long documents".to_string(),
                    is_default: false,
                    min_ram_gb: 8,
                    min_vram_gb: 4,
                    requires_auth: false,
                },
                ModelInfo {
                    id: "HuggingFaceTB/SmolLM3-3B".to_string(),
                    display_name: "SmolLM3 3B".to_string(),
                    parameters: "3B".to_string(),
                    description: "Efficient reasoning, 128K context".to_string(),
                    is_default: false,
                    min_ram_gb: 8,
                    min_vram_gb: 4,
                    requires_auth: false,
                },
                ModelInfo {
                    id: "Qwen/Qwen3-8B".to_string(),
                    display_name: "Qwen3 8B".to_string(),
                    parameters: "8B".to_string(),
                    description: "Strong reasoning, 119 languages".to_string(),
                    is_default: false,
                    min_ram_gb: 16,
                    min_vram_gb: 8,
                    requires_auth: false,
                },
                ModelInfo {
                    id: "openai/gpt-oss-20b".to_string(),
                    display_name: "GPT-OSS 20B".to_string(),
                    parameters: "21B (3.6B active)".to_string(),
                    description: "Advanced reasoning, MoE, Apache 2.0".to_string(),
                    is_default: false,
                    min_ram_gb: 16,
                    min_vram_gb: 8,
                    requires_auth: false,
                },
                ModelInfo {
                    id: "deepseek-ai/DeepSeek-R1-Distill-Llama-8B".to_string(),
                    display_name: "DeepSeek R1 Llama 8B".to_string(),
                    parameters: "8B".to_string(),
                    description: "Reasoning distilled from R1".to_string(),
                    is_default: false,
                    min_ram_gb: 16,
                    min_vram_gb: 8,
                    requires_auth: false,
                },
                ModelInfo {
                    id: "deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B".to_string(),
                    display_name: "DeepSeek R1 Qwen 1.5B".to_string(),
                    parameters: "1.5B".to_string(),
                    description: "Smallest, fastest reasoning model".to_string(),
                    is_default: false,
                    min_ram_gb: 4,
                    min_vram_gb: 2,
                    requires_auth: false,
                },
            ],
        }
    }
}
```

---

## Type Relationships

```
┌─────────────────┐
│  ModelRegistry  │──────────────────┐
└────────┬────────┘                  │
         │ contains                  │
         ▼                           │
┌─────────────────┐                  │
│   ModelInfo     │◄─────────────────┤
└─────────────────┘                  │
                                     │
┌─────────────────┐     references   │
│ ModelSelector   │──────────────────┘
│     State       │
└────────┬────────┘
         │ part of
         ▼
┌─────────────────┐
│    AppState     │
└────────┬────────┘
         │ contains
         ▼
┌─────────────────┐     ┌─────────────────┐
│ModelLoadingState│     │  ComputeDevice  │
└─────────────────┘     └─────────────────┘

┌─────────────────┐
│   LlmService    │
└────────┬────────┘
         │ uses
         ▼
┌─────────────────┐
│    LlmConfig    │
└─────────────────┘
```

---

## Serialization

Config persistence uses TOML:

```toml
# ~/.config/mdenhance/config.toml

[model]
selected = "meta-llama/Llama-3.2-3B-Instruct"
```

No other types require serialization.
