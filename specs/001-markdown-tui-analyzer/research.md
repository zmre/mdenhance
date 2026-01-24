# Research: Markdown TUI Analyzer

**Date**: 2025-01-24
**Feature**: 001-markdown-tui-analyzer

## Executive Summary

This document consolidates research findings for implementing the Markdown TUI Analyzer. All key technical decisions have been resolved with clear rationale and alternatives considered.

---

## 1. LLM Integration (mistral.rs)

### Decision
Use **mistral.rs** library for in-process LLM inference with streaming API.

### Rationale
- Native Rust async API built on Tokio—perfect for TUI integration
- Supports GLM-4 models out of the box (glm4, glm4moelite, glm4moe architectures)
- Automatic GPU/CPU device mapping with fallback
- ISQ quantization (Q4K recommended) reduces memory without significant quality loss

### Key Integration Pattern

```rust
use mistralrs::{TextModelBuilder, TextMessages, TextMessageRole, IsqType};
use tokio::sync::mpsc;

// Model initialization
let model = TextModelBuilder::new("THUDM/glm-4-9b-chat")
    .with_isq(IsqType::Q4K)
    .with_paged_attn(|| PagedAttentionMetaBuilder::default().build())?
    .build()
    .await?;

// Streaming for TUI responsiveness
let mut stream = model.stream_chat_request(messages).await?;
while let Some(chunk) = stream.next().await {
    // Send tokens to UI via channel
}
```

### Alternatives Considered
- **Ollama API**: Requires external service; rejected for self-contained binary requirement
- **llama.cpp bindings**: Lower-level; mistral.rs provides better Rust ergonomics
- **candle**: More manual; mistral.rs has better model support

---

## 2. Tree Widget (tui-tree-widget)

### Decision
Use **tui-tree-widget** crate with custom file tree data layer.

### Rationale
- Native Ratatui integration with TreeState for stateful navigation
- Built-in methods map directly to vim keybindings (key_up, key_down, key_left, key_right)
- Supports expand/collapse with toggle_selected()
- Path-based identifiers enable efficient lookups

### Key Patterns

| Vim Key | TreeState Method |
|---------|-----------------|
| j / Down | `key_down()` |
| k / Up | `key_up()` |
| h / Left | `key_left()` (close or parent) |
| l / Right | `key_right()` (open) |
| gg | `select_first()` |
| G | `select_last()` |
| Enter/Space | `toggle_selected()` |

### Search Implementation
tui-tree-widget has no built-in search. Implement filtering at data layer:
1. Maintain `all_items` (full tree) and `filtered_items` (search results)
2. Rebuild filtered tree on query change
3. Consider `fuzzy-matcher` crate for fuzzy search

### Alternatives Considered
- **ratatui-explorer**: Pre-built but less customizable
- **Custom implementation**: More work; tui-tree-widget is well-maintained

---

## 3. YAML Frontmatter Parsing

### Decision
Use **serde_yml** (maintained fork) with manual extraction for round-trip fidelity.

### Rationale
- `serde_yaml` is deprecated; `serde_yml` is the active replacement
- Manual `---` delimiter parsing gives control over preservation
- `#[serde(flatten)]` preserves unknown fields

### Key Pattern

```rust
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Frontmatter {
    pub title: Option<String>,
    pub description: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub people: Vec<String>,
    #[serde(default)]
    pub companies: Vec<String>,

    // Preserve unknown fields
    #[serde(flatten)]
    pub extra: HashMap<String, serde_yml::Value>,
}

pub struct Document {
    pub frontmatter: Frontmatter,
    pub body: String,  // Preserved exactly
}
```

### Alternatives Considered
- **gray_matter**: Multi-format support not needed; adds dependency
- **markdown-frontmatter**: Less control over round-trip editing
- **serde_yaml**: Deprecated, should not be used in new projects

---

## 4. Markdown Link Parsing

### Decision
Use **pulldown-cmark** for markdown parsing with manual link tracking.

### Rationale
- Fastest pure-Rust markdown parser
- Pull-based iterator API integrates well with functional patterns
- Sufficient for link extraction and reference tracking
- Link modification uses direct string manipulation with tracked positions

### Link Classification

```rust
pub enum LinkKind {
    ExternalUrl,        // http://, https://, mailto:
    AbsoluteFilePath,   // /path/to/file
    RelativeFilePath,   // ./file, ../dir/file
    FragmentOnly,       // #section
    DataUri,            // data:image/...
}
```

### Link Extraction Pattern

```rust
use pulldown_cmark::{Parser, Event, Tag, TagEnd};

fn extract_links(content: &str) -> Vec<FileReference> {
    let parser = Parser::new(content);
    let mut links = Vec::new();

    for (event, range) in parser.into_offset_iter() {
        match event {
            Event::Start(Tag::Link { dest_url, .. }) => {
                links.push(FileReference {
                    kind: ReferenceKind::Link,
                    raw_url: dest_url.to_string(),
                    source_range: range,
                    // ... classify and resolve
                });
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                links.push(FileReference {
                    kind: ReferenceKind::Image,
                    raw_url: dest_url.to_string(),
                    source_range: range,
                    // ... classify and resolve
                });
            }
            _ => {}
        }
    }
    links
}
```

### Path Recomputation
Use **pathdiff** crate for relative path calculation when files move:

```rust
use pathdiff::diff_paths;

let new_relative = diff_paths(&absolute_target, &new_directory)?;
```

### Link Update Strategy
Since pulldown-cmark doesn't provide write-back, update links via direct string replacement:
1. Track byte ranges during parsing
2. Sort replacements in reverse order (end to start)
3. Apply replacements to preserve valid offsets

### Alternatives Considered
- **comrak**: Full AST with write-back, but heavier and slower
- **manual regex**: Error-prone with edge cases

---

## 5. File Scanning (walkdir)

### Decision
Use **walkdir** with async channel pattern for non-blocking UI.

### Rationale
- Mature, well-tested recursive directory traversal
- Filter markdown files during iteration
- Progress updates via channel without blocking UI

### Pattern

```rust
use walkdir::WalkDir;
use tokio::sync::mpsc;

tokio::spawn(async move {
    for entry in WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| !is_hidden(e))
        .filter_map(|e| e.ok())
        .filter(|e| is_markdown(e))
    {
        // Send to UI via channel
    }
});
```

### Alternatives Considered
- **async-walkdir**: Marginal benefit; sync walkdir in spawned task works well
- **ignore**: Overkill for this use case; walkdir is sufficient

---

## 6. External Editor Integration

### Decision
Launch `$EDITOR` or `$VISUAL` for file viewing instead of inline display.

### Rationale
- Users have preferred editors with muscle memory
- Avoids reimplementing editor functionality
- Consistent with Unix philosophy

### Pattern

```rust
use std::process::Command;

fn open_in_editor(path: &Path) -> std::io::Result<()> {
    let editor = std::env::var("VISUAL")
        .or_else(|_| std::env::var("EDITOR"))
        .unwrap_or_else(|_| "vi".to_string());

    // Suspend TUI, run editor, restore TUI
    Command::new(&editor)
        .arg(path)
        .status()?;
    Ok(())
}
```

---

## 7. Markdown Preview Rendering

### Decision
Use **tui-markdown** for inline markdown preview with custom table handling.

### Rationale
- Native ratatui integration—returns ratatui Text elements directly
- Supports headers, lists, code blocks, emphasis, links
- Tables require custom rendering (tui-markdown doesn't support tables)
- Fast rendering suitable for TUI preview pane

### Key Pattern

```rust
use tui_markdown::from_str;
use ratatui::widgets::Paragraph;

fn render_preview(content: &str) -> Paragraph<'static> {
    let text = from_str(content);
    Paragraph::new(text)
        .wrap(Wrap { trim: false })
}
```

### Table Handling Strategy
For files with tables, implement custom table detection and rendering:
1. Detect GFM table syntax during preview
2. Use ratatui's Table widget for table sections
3. Interleave Text and Table widgets in preview

### Alternatives Considered
- **termimad**: Full table support but uses its own terminal abstraction, not ratatui-native
- **Custom pulldown-cmark renderer**: More control but significant implementation effort
- **Skip tables**: Acceptable for MVP; tables render as raw text

---

## 8. CLI Argument Handling

### Decision
Use **clap** with derive macros for command-line argument parsing.

### Rationale
- Industry standard for Rust CLI applications
- Derive macros provide type-safe argument parsing with minimal boilerplate
- Auto-generates help text and shell completions
- Integrates with config file patterns

### Key Pattern

```rust
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "mdenhance")]
#[command(about = "TUI markdown analyzer and organizer")]
#[command(version)]
pub struct Args {
    /// Root directory to scan for markdown files
    #[arg(default_value = ".")]
    pub path: PathBuf,

    /// Model to use for LLM inference (HuggingFace ID or local path)
    #[arg(short, long, default_value = "THUDM/glm-4-9b-chat")]
    pub model: String,

    /// Quantization level for model loading
    #[arg(short, long, default_value = "q4k")]
    pub quantization: String,

    /// Compute device (auto, cpu, cuda, metal)
    #[arg(short, long, default_value = "auto")]
    pub device: String,

    /// Show hidden files and directories
    #[arg(long, default_value = "false")]
    pub show_hidden: bool,

    /// Request timeout in seconds
    #[arg(long, default_value = "120")]
    pub timeout: u64,

    /// Disable Unicode characters (use ASCII only)
    #[arg(long)]
    pub no_unicode: bool,
}
```

### Usage

```rust
fn main() -> Result<()> {
    let args = Args::parse();
    // args.path, args.model, etc. are now typed and validated
}
```

---

## 9. Error Handling

### Decision
Use **thiserror** for error type definitions with **color-eyre** for error reporting.

### Rationale
- thiserror provides derive macros for clean error type definitions
- color-eyre provides rich error context and backtrace support
- Follows IronCore Rust coding standards
- Enables functional error handling patterns

### Error Type Pattern

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Failed to read file: {path}")]
    FileRead {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Invalid frontmatter in {path}: {reason}")]
    FrontmatterParse { path: PathBuf, reason: String },

    #[error("LLM inference failed: {0}")]
    LlmInference(String),

    #[error("File move failed: {0}")]
    FileMove(String),

    #[error("Configuration error: {0}")]
    Config(String),
}

pub type Result<T> = std::result::Result<T, AppError>;
```

### Error Handling Guidelines
- Use `?` operator for error propagation
- Add context with `.map_err()` or color-eyre's `.wrap_err()`
- No `unwrap()` or `expect()` in production code paths
- Return `Result` from all fallible functions

---

## 10. Tree Widget Selection

### Decision
Use **tui-tree-widget** for file tree navigation. Rejected ratatui-explorer.

### Rationale
After researching ratatui-explorer (https://crates.io/crates/ratatui-explorer):
- **Cannot filter files** - open feature request (#13) but not implemented
- Last release was Feb 2024 (inactive maintenance)
- tui-tree-widget provides all needed functionality with active maintenance

tui-tree-widget advantages:
- TreeState provides vim-style navigation methods
- Supports custom filtering at data layer
- Path-based identifiers for efficient lookups
- Active development (compatible with ratatui 0.30)

### Search Implementation
Since neither widget has built-in search, implement at data layer:

```rust
pub struct FileTree {
    /// Full tree data
    all_items: Vec<TreeItem<'static, String>>,
    /// Filtered view (when search active)
    filtered_items: Vec<TreeItem<'static, String>>,
    /// Current tree state
    state: TreeState<String>,
}

impl FileTree {
    pub fn filter(&mut self, query: &str) {
        if query.is_empty() {
            self.filtered_items = self.all_items.clone();
        } else {
            self.filtered_items = self.all_items
                .iter()
                .filter(|item| matches_query(item, query))
                .cloned()
                .collect();
        }
    }
}
```

Consider **fuzzy-matcher** crate for fuzzy search support.

---

## 11. Asset (Image) Movement Strategy

### Decision
Track image references across all markdown files; only move file-specific images.

### Rationale
- Shared images should not move (would break other files)
- Build reference map at startup for O(1) shared detection
- Update all incoming references when a file moves

### Implementation

```rust
pub struct AssetUsageMap {
    /// asset_path -> list of markdown files referencing it
    references: HashMap<PathBuf, Vec<PathBuf>>,
}

impl AssetUsageMap {
    pub fn is_shared(&self, asset: &Path) -> bool {
        self.references.get(asset).map_or(false, |refs| refs.len() > 1)
    }
}
```

---

## Dependency Summary

```toml
[dependencies]
# TUI
ratatui = "0.30"
crossterm = { version = "0.29", features = ["event-stream"] }
tui-tree-widget = "0.24"
tui-markdown = "0.3"

# CLI
clap = { version = "4", features = ["derive"] }

# Async
tokio = { version = "1.40", features = ["full"] }
futures = "0.3"

# LLM
mistralrs = { git = "https://github.com/EricLBuehler/mistral.rs" }

# File handling
walkdir = "2"
pathdiff = "0.2"

# Markdown/YAML
pulldown-cmark = "0.12"
serde_yml = "0.0.12"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# Error handling
color-eyre = "0.6"
thiserror = "2.0"

# Search
fuzzy-matcher = "0.3"
```

---

## Open Questions Resolved

| Question | Resolution |
|----------|------------|
| Which LLM interface? | mistral.rs in-process |
| How to handle search? | Data-layer filtering with fuzzy-matcher |
| View file inline? | Yes—tui-markdown for preview + $EDITOR for editing |
| Move shared images? | No—only move file-specific assets |
| YAML crate? | serde_yml (not deprecated serde_yaml) |
| Markdown crate? | pulldown-cmark for parsing |
| Tree widget? | tui-tree-widget (ratatui-explorer lacks filtering) |
| CLI parsing? | clap with derive macros |
| Error handling? | thiserror + color-eyre (IronCore pattern) |
| Preview rendering? | tui-markdown (tables may need custom handling) |
