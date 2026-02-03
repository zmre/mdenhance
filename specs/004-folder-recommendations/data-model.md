# Data Model: Smart Folder Recommendations

**Feature**: 004-folder-recommendations
**Date**: 2026-01-27

## Entity Overview

This feature primarily extends existing entities rather than creating new ones. The main additions are new message types for background communication and state tracking.

---

## Core Entities

### LocationSuggestion (EXISTS - src/models/location.rs)

Represents an AI recommendation for moving a file to a better location.

| Field | Type | Description |
|-------|------|-------------|
| current_path | PathBuf | Current file location |
| suggested_path | PathBuf | Recommended new location |
| reasoning | String | LLM's explanation for the suggestion |
| affected_references | Vec\<AffectedReference\> | Files that link to this file |
| assets_to_move | Vec\<PathBuf\> | File-specific assets to relocate |
| status | SuggestionStatus | Pending / Accepted / Rejected |

**State Transitions**:
```
Pending → Accepted (user presses 'y')
Pending → Rejected (user presses 'n')
Accepted → Pending (user edits path)
```

---

### AffectedReference (EXISTS - src/models/location.rs)

Tracks a file that contains a link to the file being moved.

| Field | Type | Description |
|-------|------|-------------|
| source_file | PathBuf | File containing the reference |
| current_link | String | Current link text in that file |
| updated_link | String | What the link becomes after move |

**Derived**:
- `link_changes()` - Whether the link text will change
- `source_file_name()` - Just the filename for display

---

### MoveOperation (EXISTS - src/services/file_mover.rs)

A prepared move operation ready for execution.

| Field | Type | Description |
|-------|------|-------------|
| source | PathBuf | Current file path |
| destination | PathBuf | Target file path |
| affected_references | Vec\<AffectedReference\> | Files needing link updates |
| assets_to_move | Vec\<AssetMove\> | Assets relocating with file |

---

### MoveResult (EXISTS - src/services/file_mover.rs)

Outcome of executing a move operation.

| Field | Type | Description |
|-------|------|-------------|
| new_path | PathBuf | Final location of moved file |
| references_updated | usize | Count of links fixed |
| assets_moved | usize | Count of assets relocated |
| warnings | Vec\<String\> | Non-fatal issues encountered |

---

## New Entities

### BackgroundMessage Extensions (ADD to src/models/background_task.rs)

New message variants for location analysis and move execution.

```rust
pub enum BackgroundMessage {
    // Existing messages...

    // Location analysis
    LocationAnalysisStarted { path: PathBuf },
    LocationAnalysisComplete {
        path: PathBuf,
        suggestion: Option<LocationSuggestion>
    },
    LocationAnalysisError { path: PathBuf, error: String },

    // Move execution
    MoveStarted { source: PathBuf, destination: PathBuf },
    MoveProgress { step: MoveStep, total_steps: usize },
    MoveComplete { result: MoveResult },
    MoveError { error: String, rolled_back: bool },
}
```

---

### MoveStep (ADD to src/models/background_task.rs)

Progress indicators for move execution stages.

```rust
pub enum MoveStep {
    UpdatingReferences,    // Fixing links in other files
    MovingFile,            // Actual file relocation
    MovingAssets,          // Asset relocation
    UpdatingAssetReferences, // Fixing asset links in moved file
}
```

**Display Mapping**:
| Variant | Status Text |
|---------|-------------|
| UpdatingReferences | "Updating references..." |
| MovingFile | "Moving file..." |
| MovingAssets | "Moving assets..." |
| UpdatingAssetReferences | "Updating asset paths..." |

---

### AppState Extensions (MODIFY in src/app.rs)

Additional state fields for location workflow.

```rust
pub struct AppState {
    // Existing fields...

    /// Location suggestion from Phase 2 analysis
    pub location_suggestion: Option<LocationSuggestion>,

    /// Move preview modal state
    pub move_preview: Option<MovePreviewState>,

    /// Path editor for custom destination
    pub path_editor: Option<PathEditor>,

    /// Current phase of analysis
    pub analysis_phase: AnalysisPhase,
}

pub enum AnalysisPhase {
    Idle,
    AnalyzingMetadata,
    AnalyzingLocation,
}
```

---

### MovePreviewState (ADD to src/ui/move_preview.rs)

State for the move preview modal.

```rust
pub struct MovePreviewState {
    pub operation: MoveOperation,
    pub scroll_offset: usize,
    pub is_executing: bool,
}
```

---

### PathEditor (ADD to src/ui/path_editor.rs)

State for inline path editing.

```rust
pub struct PathEditor {
    pub input: String,
    pub cursor: usize,
    pub completions: Vec<PathBuf>,
    pub completion_index: Option<usize>,
    pub base_dir: PathBuf,
}
```

---

## LLM Response Types

### LocationResponse (EXISTS - src/services/llm.rs)

Parsed response from location analysis LLM call.

```rust
pub struct LocationResponse {
    pub should_move: bool,
    pub suggested_path: Option<String>,
    pub reasoning: Option<String>,
}
```

**JSON Schema** (what LLM returns):
```json
{
  "should_move": true,
  "suggested_path": "meetings/2024/q4-planning.md",
  "reasoning": "File appears to be Q4 planning meeting notes..."
}
```

---

## Entity Relationships

```
┌─────────────────────────┐
│    MarkdownFile         │
│  (being analyzed)       │
└───────────┬─────────────┘
            │ analyzed by
            ▼
┌─────────────────────────┐
│   LocationSuggestion    │
│  - current_path         │
│  - suggested_path       │
│  - reasoning            │
│  - status               │
└───────────┬─────────────┘
            │ contains
            ▼
┌─────────────────────────┐         ┌─────────────────────────┐
│  AffectedReference[]    │         │   assets_to_move[]      │
│  - source_file          │         │   (PathBuf list)        │
│  - current_link         │         │                         │
│  - updated_link         │         │                         │
└─────────────────────────┘         └─────────────────────────┘
            │ both populate
            ▼
┌─────────────────────────┐
│    MoveOperation        │
│  (prepared by FileMover)│
└───────────┬─────────────┘
            │ executes to
            ▼
┌─────────────────────────┐
│     MoveResult          │
│  - new_path             │
│  - references_updated   │
│  - assets_moved         │
│  - warnings             │
└─────────────────────────┘
```

---

## Validation Rules

### Path Validation
- Destination must not exist (or user must acknowledge overwrite warning)
- Destination must be within the root directory
- Path must not contain invalid filesystem characters
- Path must be writable (permission check)

### Reference Validation
- Links must resolve correctly after path calculation
- Circular references (A→B→A moves) handled gracefully

### Asset Validation
- Only file-specific assets move (not shared)
- Asset paths must be relative to moved file
- Missing assets logged as warnings, not errors
