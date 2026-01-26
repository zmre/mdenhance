# Quickstart: Model Selection with GPU Acceleration

**Feature**: 002-model-selection-gpu
**Date**: 2026-01-24

## Prerequisites

- Rust 1.75+ installed
- For GPU acceleration:
  - macOS: Apple Silicon Mac (M1/M2/M3/M4)
  - Linux/Windows: NVIDIA GPU with CUDA 12.0+
- 8GB+ RAM (16GB recommended for larger models)
- 10GB+ free disk space for model cache

## Build Commands

### CPU-only Build (All Platforms)

```bash
cargo build --release
```

### macOS with Metal GPU

```bash
cargo build --release --features metal
```

### Linux/Windows with CUDA GPU

```bash
CUDA_NVCC_FLAGS=-fPIE cargo build --release --features "cuda flash-attn cudnn"
```

## Verification Steps

### 1. Verify Build Success

```bash
cargo build --release 2>&1 | grep -E "(Compiling|Finished|error)"
# Expected: "Finished release" with no errors
```

### 2. Check Binary Runs

```bash
./target/release/mdenhance --help
# Expected: Shows help with --model option listed
```

### 3. Verify Model Selection UI

```bash
./target/release/mdenhance /path/to/markdown/folder
# Press 'M' key
# Expected: Model selection overlay appears with 7 models listed
```

### 4. Verify GPU Detection (Status Bar)

```bash
./target/release/mdenhance /path/to/markdown/folder
# Look at status bar (bottom of screen)
# Expected one of:
#   "GPU: Metal" (macOS with Apple Silicon)
#   "GPU: RTX XXXX" (NVIDIA GPU)
#   "CPU" (no GPU or CPU-only build)
```

### 5. Verify Model Loading

```bash
./target/release/mdenhance /path/to/markdown/folder
# Press 'M' to open model selector
# Navigate to a model and press Enter
# Expected: Loading indicator appears, then model loads
# Note: First load downloads model (can take several minutes)
```

### 6. Verify CLI Model Selection

```bash
# Using HuggingFace ID
./target/release/mdenhance --model "microsoft/Phi-3.5-mini-instruct" /path/to/folder

# Using display name
./target/release/mdenhance --model "SmolLM3 3B" /path/to/folder

# Invalid model (should show error)
./target/release/mdenhance --model "invalid-model" /path/to/folder
# Expected: Error message with list of valid models
```

### 7. Verify Model Persistence

```bash
# Select a model
./target/release/mdenhance /path/to/folder
# Press 'M', select "Phi-3.5 Mini", press Enter
# Press 'q' to quit

# Restart app
./target/release/mdenhance /path/to/folder
# Expected: Phi-3.5 Mini is still selected (shown in status bar)
```

### 8. Verify Analysis Works with Real Model

```bash
./target/release/mdenhance /path/to/folder
# Navigate to a markdown file and press Enter
# Expected: Suggestions appear using the selected model (not mock data)
```

## Test Commands

```bash
# Run all tests
cargo test

# Run model registry tests
cargo test model_registry

# Run integration tests (requires network for model download)
cargo test --features integration_tests model_loading
```

## Expected Test Output

```
running X tests
test models::model_info::tests::test_model_info_creation ... ok
test models::compute_device::tests::test_compute_device_display ... ok
test services::model_registry::tests::test_registry_default_model ... ok
test services::model_registry::tests::test_registry_find_by_id ... ok
test services::model_registry::tests::test_registry_find_by_name ... ok
...
test result: ok. X passed; 0 failed
```

## Troubleshooting

### Model Download Fails

```bash
# Check network connectivity
curl -I https://huggingface.co

# For gated models (Llama), set HuggingFace token
export HF_TOKEN=hf_your_token_here

# Verify token is set
echo $HF_TOKEN
```

### GPU Not Detected

```bash
# macOS: Verify Metal build
otool -L ./target/release/mdenhance | grep Metal

# Linux: Verify CUDA is available
nvidia-smi

# Rebuild with correct features
cargo clean
cargo build --release --features metal  # or cuda
```

### Out of Memory

```bash
# Try a smaller model
./target/release/mdenhance --model "DeepSeek R1 Qwen 1.5B" /path/to/folder

# Or use lower quantization (if supported)
# Check ~/.cache/huggingface/ for cache size
du -sh ~/.cache/huggingface/
```

### Model Loading Slow

First-time model loading downloads large files:
- 1.5B models: ~3GB download
- 3B models: ~6GB download
- 8B models: ~16GB download
- 20B+ models: ~40GB+ download

Subsequent loads use cache and should complete in 1-10 seconds.

## Configuration File

Model preference is saved to:

```
~/.config/mdenhance/config.toml
```

Example:
```toml
[model]
selected = "HuggingFaceTB/SmolLM3-3B"
```

## Model Cache Location

Models are cached in the standard HuggingFace cache:

```
~/.cache/huggingface/hub/
```

To clear cache and force re-download:
```bash
rm -rf ~/.cache/huggingface/hub/models--*
```
