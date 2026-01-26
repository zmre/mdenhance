# Research: Model Selection with GPU Acceleration

**Feature**: 002-model-selection-gpu
**Date**: 2026-01-24
**Status**: Complete

## Research Questions

### RQ1: How to integrate mistral.rs for real model loading?

**Decision**: Use `TextModelBuilder` from mistral.rs crate

**Evidence**:
- mistral.rs provides a `TextModelBuilder` API for straightforward model loading
- Basic usage pattern:
  ```rust
  use mistralrs::TextModelBuilder;

  let model = TextModelBuilder::new("meta-llama/Llama-3.2-3B-Instruct")
      .build()
      .await?;
  ```
- The library handles HuggingFace downloads, caching, and tokenizer loading automatically
- Supports ISQ (In-Situ Quantization) for memory efficiency

**Trade-offs**:
- Pro: Simple API, handles caching automatically
- Pro: Async model loading won't block UI
- Con: Git dependency (not crates.io), may have breaking changes
- Con: Large dependency with many transitive deps

**Source**: [mistral.rs GitHub](https://github.com/EricLBuehler/mistral.rs)

---

### RQ2: How to detect GPU availability and type?

**Decision**: Rely on mistral.rs automatic device mapping with compile-time feature flags

**Evidence**:
- mistral.rs uses feature flags for GPU backends:
  - `metal` - Apple Silicon GPU
  - `cuda` - NVIDIA CUDA
  - `flash-attn` - Flash Attention optimization
  - `cudnn` - cuDNN acceleration
- Device detection is automatic at runtime based on compiled features
- The library logs which device is being used during model initialization

**Implementation Approach**:
```rust
/// Determine compute device based on compiled features and runtime detection
pub fn detect_compute_device() -> ComputeDevice {
    #[cfg(feature = "metal")]
    if metal_available() {
        return ComputeDevice::Metal;
    }

    #[cfg(feature = "cuda")]
    if cuda_available() {
        return ComputeDevice::Cuda;
    }

    ComputeDevice::Cpu
}
```

**Trade-offs**:
- Pro: Zero-config for users - just works
- Pro: Feature flags allow binary distribution for specific platforms
- Con: Requires separate builds for Metal vs CUDA
- Con: Runtime GPU detection requires platform-specific code

**Source**: [mistral.rs README](https://github.com/EricLBuehler/mistral.rs/blob/master/README.md)

---

### RQ3: Which models are confirmed compatible with mistral.rs?

**Decision**: All 7 proposed models are supported architectures

**Evidence**:
- mistral.rs explicitly supports:
  - **Llama** (including Llama 3.2) - confirmed ✅
  - **Qwen 3** - confirmed ✅
  - **Phi 3.5** - confirmed ✅
  - **SmolLM 3** - confirmed as supported architecture ✅
  - **DeepSeek** - supported via Llama/Qwen base architectures ✅
  - **GPT-OSS** - uses transformer architecture, likely compatible ⚠️

**Model-Specific Notes**:

| Model | Architecture | mistral.rs Support |
|-------|-------------|-------------------|
| meta-llama/Llama-3.2-3B-Instruct | Llama | Native ✅ |
| microsoft/Phi-3.5-mini-instruct | Phi | Native ✅ |
| HuggingFaceTB/SmolLM3-3B | SmolLM | Native ✅ |
| Qwen/Qwen3-8B | Qwen | Native ✅ |
| openai/gpt-oss-20b | MoE Transformer | Needs verification ⚠️ |
| deepseek-ai/DeepSeek-R1-Distill-Llama-8B | Llama | Native ✅ |
| deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B | Qwen | Native ✅ |

**Trade-offs**:
- Pro: Wide model support
- Con: gpt-oss-20b needs runtime testing (MoE architecture may have quirks)

---

### RQ4: How does model caching work?

**Decision**: HuggingFace Hub caching is automatic, stored in `~/.cache/huggingface/`

**Evidence**:
- mistral.rs uses the `hf-hub` crate for model downloads
- Models are cached in standard HuggingFace cache directory
- Cache key is based on model ID and revision
- Subsequent loads use cached files without re-download
- Can set `HF_HOME` environment variable to customize cache location

**Cache Behavior**:
- First load: Downloads model files (can be 2-20GB depending on model)
- Subsequent loads: Reads from cache (~1-5 seconds to initialize)
- Cache is shared with other HuggingFace tools (transformers, etc.)

**Trade-offs**:
- Pro: No custom caching needed
- Pro: Shared cache reduces disk usage for users with multiple HF tools
- Con: Cache can grow large (need to document for users)
- Con: No built-in cache size limits

---

### RQ5: How to handle model switching without restart?

**Decision**: Replace model instance in `LlmService`, queue switch during active analysis

**Evidence**:
- Models are regular Rust structs that can be dropped and recreated
- No persistent state in model that would prevent switching
- Memory is reclaimed when model is dropped

**Implementation Pattern**:
```rust
pub struct LlmService {
    model: Option<Arc<dyn Model>>,
    config: LlmConfig,
    loading_state: LoadingState,
}

pub enum LoadingState {
    Idle,
    Loading { model_id: String, progress: f32 },
    Ready,
    Error(String),
}

impl LlmService {
    pub async fn switch_model(&mut self, model_id: &str) -> Result<()> {
        self.loading_state = LoadingState::Loading {
            model_id: model_id.to_string(),
            progress: 0.0
        };

        // Drop old model to free memory
        self.model = None;

        // Load new model
        let new_model = TextModelBuilder::new(model_id)
            .build()
            .await?;

        self.model = Some(Arc::new(new_model));
        self.loading_state = LoadingState::Ready;
        Ok(())
    }
}
```

**Trade-offs**:
- Pro: Clean memory management
- Pro: Simple state machine for loading progress
- Con: Memory spike during transition (old + new briefly)
- Con: Active analysis must complete before switch

---

### RQ6: How to display GPU status in status bar?

**Decision**: Show device type and name in status bar right section

**Format Options**:
- GPU available: `GPU: Metal` or `GPU: CUDA (RTX 4090)`
- CPU only: `CPU`
- Loading: `Loading model...`

**Implementation**:
```rust
pub fn format_compute_status(device: &ComputeDevice) -> String {
    match device {
        ComputeDevice::Metal => "GPU: Metal".to_string(),
        ComputeDevice::Cuda { device_name } => format!("GPU: CUDA ({})", device_name),
        ComputeDevice::Cpu => "CPU".to_string(),
    }
}
```

**UI Placement**: Right side of status bar, after file count

---

### RQ7: How to handle HuggingFace authentication for gated models?

**Decision**: Support HF_TOKEN environment variable for gated models

**Evidence**:
- Some models (like Llama) require HuggingFace authentication
- mistral.rs supports `--token-source env:HF_TOKEN` in CLI
- Programmatically, can pass token to model builder

**Implementation**:
```rust
let builder = TextModelBuilder::new(model_id);

if let Ok(token) = std::env::var("HF_TOKEN") {
    builder.with_token(token);
}

let model = builder.build().await?;
```

**Trade-offs**:
- Pro: Standard HuggingFace authentication pattern
- Con: Users must set up token for gated models
- Con: Need clear error message when auth fails

---

## Decisions Summary

| Topic | Decision | Confidence |
|-------|----------|------------|
| Model loading API | TextModelBuilder | High |
| GPU detection | Compile-time features + runtime check | High |
| Model compatibility | 6 of 7 confirmed, 1 needs testing | Medium |
| Caching | Use HuggingFace default cache | High |
| Model switching | Drop and recreate model instance | High |
| Status bar format | "GPU: Metal" / "GPU: CUDA (name)" / "CPU" | High |
| Authentication | HF_TOKEN environment variable | High |

## Open Questions

1. **gpt-oss-20b MoE support**: Need to verify mistral.rs handles this architecture correctly
2. **Memory requirements**: Need to document minimum RAM/VRAM per model
3. **Download progress**: Can we get download progress from hf-hub for UI?

## Next Steps

1. Create data-model.md with ModelInfo and ComputeDevice types
2. Create contracts/model-service.md with interface definitions
3. Create quickstart.md with verification steps
4. Proceed to task generation

## Sources

- [mistral.rs GitHub Repository](https://github.com/EricLBuehler/mistral.rs)
- [meta-llama/Llama-3.2-3B-Instruct](https://huggingface.co/meta-llama/Llama-3.2-3B-Instruct)
- [microsoft/Phi-3.5-mini-instruct](https://huggingface.co/microsoft/Phi-3.5-mini-instruct)
- [HuggingFaceTB/SmolLM3-3B](https://huggingface.co/HuggingFaceTB/SmolLM3-3B)
- [Qwen/Qwen3-8B](https://huggingface.co/Qwen/Qwen3-8B)
- [openai/gpt-oss-20b](https://huggingface.co/openai/gpt-oss-20b)
- [deepseek-ai/DeepSeek-R1-Distill-Llama-8B](https://huggingface.co/deepseek-ai/DeepSeek-R1-Distill-Llama-8B)
- [deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B](https://huggingface.co/deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B)
