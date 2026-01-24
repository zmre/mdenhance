# Data Model: Markdown TUI Analyzer

**Date**: 2025-01-24
**Feature**: 001-markdown-tui-analyzer

## Entity Overview

```
┌─────────────────┐     ┌──────────────────┐
│  MarkdownFile   │────▶│   Frontmatter    │
└────────┬────────┘     └──────────────────┘
         │
         │ has many
         ▼
┌─────────────────┐     ┌──────────────────┐
│  FileReference  │────▶│  Referenced      │
│  (links/images) │     │  Asset           │
└─────────────────┘     └──────────────────┘

┌─────────────────┐     ┌──────────────────┐
│   Suggestion    │────▶│  MarkdownFile    │
└─────────────────┘     └──────────────────┘

┌─────────────────┐     ┌──────────────────┐
│ LocationSuggest │────▶│  MarkdownFile    │
└─────────────────┘     └──────────────────┘

┌─────────────────┐
│ AnalysisQueue   │──── list of MarkdownFile
└─────────────────┘
```

---

## Core Entities

### MarkdownFile

Represents a markdown document with its metadata and analysis state.

```rust
pub struct MarkdownFile {
    /// Absolute path to the file
    pub path: PathBuf,

    /// Parsed YAML frontmatter (may be empty/default)
    pub frontmatter: Frontmatter,

    /// Markdown body content (preserved exactly)
    pub body: String,

    /// Whether file originally had frontmatter
    pub had_frontmatter: bool,

    /// Current analysis state
    pub analysis_state: AnalysisState,

    /// References to other files/images
    pub references: Vec<FileReference>,

    /// Files that reference this file
    pub incoming_references: Vec<PathBuf>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AnalysisState {
    /// Not yet analyzed
    Pending,
    /// LLM analysis in progress
    Analyzing,
    /// Analysis complete with suggestions
    Analyzed {
        suggestions: Vec<Suggestion>,
        location_suggestion: Option<LocationSuggestion>,
    },
    /// Analysis failed
    Error(String),
}
```

### Frontmatter

YAML metadata at the top of a markdown file.

```rust
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Frontmatter {
    /// Document title
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    /// Brief description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// Categorization tags
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,

    /// People mentioned in the document
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub people: Vec<String>,

    /// Companies/organizations mentioned
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub companies: Vec<String>,

    /// Preserve unknown fields for round-trip fidelity
    #[serde(flatten)]
    pub extra: HashMap<String, serde_yml::Value>,
}
```

### Suggestion

A proposed change to frontmatter metadata.

```rust
#[derive(Debug, Clone)]
pub struct Suggestion {
    /// Unique identifier for this suggestion
    pub id: SuggestionId,

    /// Which frontmatter field this affects
    pub field: SuggestionField,

    /// Current value (None if field doesn't exist)
    pub current_value: Option<SuggestionValue>,

    /// Proposed new value
    pub suggested_value: SuggestionValue,

    /// User's decision
    pub status: SuggestionStatus,

    /// LLM's reasoning for this suggestion
    pub reasoning: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SuggestionId(pub usize);

#[derive(Debug, Clone, PartialEq)]
pub enum SuggestionField {
    Title,
    Description,
    Tags,
    People,
    Companies,
}

#[derive(Debug, Clone)]
pub enum SuggestionValue {
    /// Single string value (title, description)
    Single(String),
    /// List of strings (tags, people, companies)
    List(Vec<String>),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SuggestionStatus {
    /// Not yet reviewed
    Pending,
    /// User accepted the suggestion
    Accepted,
    /// User rejected the suggestion
    Rejected,
    /// User edited and accepted
    Edited,
}
```

### LocationSuggestion

A proposed new location for a file in the hierarchy.

```rust
#[derive(Debug, Clone)]
pub struct LocationSuggestion {
    /// Current file path
    pub current_path: PathBuf,

    /// Suggested new path
    pub suggested_path: PathBuf,

    /// LLM's reasoning for this suggestion
    pub reasoning: String,

    /// Files that reference this file and would need updates
    pub affected_references: Vec<AffectedReference>,

    /// Images that would move with the file (file-specific only)
    pub assets_to_move: Vec<PathBuf>,

    /// User's decision
    pub status: SuggestionStatus,
}

#[derive(Debug, Clone)]
pub struct AffectedReference {
    /// File containing the reference
    pub source_file: PathBuf,
    /// Current link text in that file
    pub current_link: String,
    /// What the link would become after move
    pub updated_link: String,
}
```

### FileReference

A link or image reference within a markdown file.

```rust
#[derive(Debug, Clone)]
pub struct FileReference {
    /// Type of reference
    pub kind: ReferenceKind,

    /// Original URL/path as written in markdown
    pub raw_url: String,

    /// Resolved absolute path (if local file)
    pub resolved_path: Option<PathBuf>,

    /// Classification of the link
    pub link_kind: LinkKind,

    /// Position in source document (for updates)
    pub source_range: std::ops::Range<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ReferenceKind {
    /// Markdown link: [text](url)
    Link,
    /// Image: ![alt](url)
    Image,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LinkKind {
    /// http://, https://, mailto:, etc.
    External,
    /// /absolute/path
    AbsoluteFile,
    /// ./relative or ../relative
    RelativeFile,
    /// #fragment only
    Fragment,
    /// data:image/...
    DataUri,
}
```

### AnalysisQueue

Ordered collection of files for batch processing.

```rust
#[derive(Debug, Default)]
pub struct AnalysisQueue {
    /// Files pending analysis
    pub items: VecDeque<PathBuf>,

    /// Currently active file (if any)
    pub current: Option<PathBuf>,

    /// Completed files in this session
    pub completed: Vec<QueueResult>,
}

#[derive(Debug, Clone)]
pub struct QueueResult {
    pub path: PathBuf,
    pub outcome: QueueOutcome,
}

#[derive(Debug, Clone)]
pub enum QueueOutcome {
    /// User saved changes
    Saved { changes_made: usize },
    /// User skipped without saving
    Skipped,
    /// Error during processing
    Error(String),
}
```

---

## Application State

### AppState

Top-level application state combining all entities.

```rust
pub struct AppState {
    /// Root directory being browsed
    pub root_dir: PathBuf,

    /// File tree for navigation
    pub file_tree: FileTree,

    /// Currently selected/open file
    pub current_file: Option<MarkdownFile>,

    /// Batch processing queue
    pub queue: AnalysisQueue,

    /// Global asset usage map (for detecting shared images)
    pub asset_usage: AssetUsageMap,

    /// Application mode
    pub mode: AppMode,

    /// Search/filter state
    pub search: SearchState,

    /// Preview pane state
    pub preview: PreviewState,

    /// Pending unsaved changes
    pub dirty: bool,
}

/// State for markdown preview pane
pub struct PreviewState {
    /// Whether preview pane is visible
    pub visible: bool,

    /// Vertical scroll offset
    pub scroll_offset: u16,

    /// Rendered content height (for scroll bounds)
    pub content_height: u16,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppMode {
    /// Browsing file tree
    Browse,
    /// Viewing/editing suggestions
    Review,
    /// Editing a specific suggestion
    Edit { suggestion_id: SuggestionId },
    /// Search input active
    Search,
    /// Confirmation dialog active
    Confirm(ConfirmAction),
    /// Help overlay
    Help,
}

#[derive(Debug, Clone)]
pub enum ConfirmAction {
    MoveFile(LocationSuggestion),
    DiscardChanges,
    Quit,
}
```

### FileTree

Tree structure for navigation (wraps tui-tree-widget).

```rust
pub struct FileTree {
    /// TreeItem data for tui-tree-widget
    pub items: Vec<TreeItem<'static, String>>,

    /// Tree navigation state
    pub state: TreeState<String>,

    /// Full items (unfiltered)
    pub all_items: Vec<TreeItem<'static, String>>,

    /// Map from path to tree position for quick lookups
    pub path_index: HashMap<PathBuf, Vec<String>>,
}
```

### SearchState

State for file search/filter.

```rust
pub struct SearchState {
    /// Current search query
    pub query: String,

    /// Whether search input is active
    pub active: bool,

    /// Cursor position in query
    pub cursor: usize,
}
```

### AssetUsageMap

Tracks which images are shared vs file-specific.

```rust
pub struct AssetUsageMap {
    /// Maps absolute asset path -> files that reference it
    pub references: HashMap<PathBuf, Vec<PathBuf>>,
}

impl AssetUsageMap {
    /// Returns true if asset is referenced by multiple files
    pub fn is_shared(&self, path: &Path) -> bool {
        self.references.get(path).map_or(false, |refs| refs.len() > 1)
    }

    /// Get files referencing an asset
    pub fn referencing_files(&self, path: &Path) -> &[PathBuf] {
        self.references.get(path).map_or(&[], |v| v.as_slice())
    }
}
```

---

## State Transitions

### File Analysis Flow

```
Pending ──[select file]──▶ Analyzing ──[LLM complete]──▶ Analyzed
                               │                            │
                               ▼                            │
                             Error ◀────[LLM error]─────────┘
```

### Suggestion Flow

```
Pending ──[press y]──▶ Accepted
   │
   ├──[press n]──▶ Rejected
   │
   └──[press e]──▶ [edit mode] ──[Enter]──▶ Edited
                        │
                        └──[Esc]──▶ Pending (unchanged)
```

### File Move Flow

```
                      ┌──[confirm]──▶ Move file
                      │               Update refs
LocationSuggestion ───┤               Move assets
                      │
                      └──[cancel]──▶ No change
```

---

## Validation Rules

### Frontmatter
- Title: Optional, max 200 characters
- Description: Optional, max 500 characters
- Tags: Lowercase, alphanumeric with hyphens, max 50 per file
- People: Free text, max 100 per file
- Companies: Free text, max 100 per file

### File Operations
- Cannot move to a path that already exists
- Cannot create circular references
- Must have write permission on source and destination

### Suggestions
- At least one suggestion must be accepted before saving
- Edited values cannot be empty (use reject instead)
