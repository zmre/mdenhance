# Quickstart: Markdown TUI Analyzer

**Feature**: 001-markdown-tui-analyzer

## Prerequisites

- Rust 1.75+ with cargo
- GPU recommended (CUDA, Metal, or ROCm) for fast LLM inference; CPU fallback available
- Terminal with Unicode and color support

## Installation

```bash
# Clone and build
git clone <repository>
cd mdenhance
cargo build --release

# With GPU acceleration (choose one):
cargo build --release --features cuda      # NVIDIA
cargo build --release --features metal     # Apple Silicon
cargo build --release --features rocm      # AMD
```

## First Run

```bash
# Analyze markdown files in current directory
./target/release/mdenhance .

# Or specify a directory
./target/release/mdenhance ~/Documents/notes

# With specific model
./target/release/mdenhance --model "THUDM/glm-4-9b-chat" ~/notes

# With specific quantization
./target/release/mdenhance --quantization q3k ~/notes

# CPU-only mode (no GPU)
./target/release/mdenhance --device cpu ~/notes

# Show all options
./target/release/mdenhance --help
```

First run will download the default model (~5-10GB). Subsequent runs use the cached model.

## CLI Options

| Option | Short | Default | Description |
|--------|-------|---------|-------------|
| `--model` | `-m` | `THUDM/glm-4-9b-chat` | Model to use (HuggingFace ID or local path) |
| `--quantization` | `-q` | `q4k` | Quantization level (q2k, q3k, q4k, q6k, q8_0) |
| `--device` | `-d` | `auto` | Compute device (auto, cpu, cuda, metal) |
| `--show-hidden` | | `false` | Show hidden files and directories |
| `--timeout` | | `120` | Request timeout in seconds |
| `--no-unicode` | | | Disable Unicode characters (ASCII only) |
| `--theme` | | `dark` | Color theme (dark or light) |
| `--config` | | | Path to custom config file |

## Basic Usage

### Navigation (vim-style)

| Key | Action |
|-----|--------|
| `j` / `↓` | Move down |
| `k` / `↑` | Move up |
| `h` / `←` | Collapse folder / go to parent |
| `l` / `→` | Expand folder |
| `Enter` | Open file for analysis |
| `p` | Toggle preview pane |
| `v` | Open file in $EDITOR |
| `gg` | Jump to top |
| `G` | Jump to bottom |
| `/` | Start search |
| `Esc` | Clear search / cancel |
| `q` | Quit |
| `?` | Show help |

### Reviewing Suggestions

| Key | Action |
|-----|--------|
| `Tab` | Next suggestion |
| `Shift+Tab` | Previous suggestion |
| `y` | Accept suggestion |
| `n` | Reject suggestion |
| `e` | Edit suggestion |
| `Y` | Accept all suggestions |
| `w` | Save changes to file |
| `m` | Accept move suggestion |

### Editing Mode

| Key | Action |
|-----|--------|
| Type | Modify value |
| `Enter` | Save edit and accept |
| `Esc` | Cancel edit |

### Batch Processing

| Key | Action |
|-----|--------|
| `Space` | Mark/unmark file for queue |
| `Enter` | Start processing queue |
| `:next` | Skip to next file in queue |

## Workflow Example

1. **Launch**: `mdenhance ~/notes`
2. **Navigate**: Use `j/k` to browse, `l` to expand folders
3. **Select**: Press `Enter` on a markdown file
4. **Review**: LLM analyzes and shows suggestions
5. **Accept/Reject**: Press `y` to accept, `n` to reject each suggestion
6. **Edit**: Press `e` to modify a suggestion before accepting
7. **Save**: Press `w` to write changes to the file
8. **Move**: If location suggestion appears, press `m` to move file
9. **Continue**: Navigate to next file or use queue for batch processing

## Configuration

Create `~/.config/mdenhance/config.toml`:

```toml
# Default model (HuggingFace ID or local path)
model = "THUDM/glm-4-9b-chat"

# Quantization level (q2k, q3k, q4k, q6k, q8_0)
quantization = "q4k"

# Request timeout in seconds
timeout = 120

# Show hidden files
show_hidden = false

# Color theme (dark or light)
theme = "dark"

# Editor for viewing files (defaults to $VISUAL or $EDITOR)
editor = "nvim"
```

## Troubleshooting

### Model download fails
```bash
# Set HuggingFace token for gated models
export HF_TOKEN="your_token_here"
```

### Out of memory
```bash
# Use more aggressive quantization
./mdenhance --quantization q3k ~/notes

# Or use CPU-only mode
./mdenhance --device cpu ~/notes
```

### Terminal rendering issues
```bash
# Force basic colors
./mdenhance --no-unicode ~/notes
```

## Keyboard Reference Card

```
┌─────────────────────────────────────────────────┐
│              NAVIGATION                         │
│  j/k    = up/down       gg/G   = top/bottom    │
│  h/l    = collapse/expand                       │
│  Enter  = select        /      = search        │
│  p      = preview       v      = open editor   │
│  Esc    = cancel        q      = quit          │
├─────────────────────────────────────────────────┤
│              SUGGESTIONS                        │
│  Tab    = next          y      = accept        │
│  S-Tab  = prev          n      = reject        │
│  e      = edit          Y      = accept all    │
│  w      = save          m      = move file     │
├─────────────────────────────────────────────────┤
│              BATCH                              │
│  Space  = mark file     Enter  = start queue   │
│  :next  = skip file                            │
├─────────────────────────────────────────────────┤
│  ?      = help overlay                          │
└─────────────────────────────────────────────────┘
```
