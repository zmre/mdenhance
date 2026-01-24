# Feature Specification: Markdown TUI Analyzer

**Feature Branch**: `001-markdown-tui-analyzer`
**Created**: 2025-01-24
**Status**: Draft
**Input**: User description: "Build a TUI application that explores a filesystem of markdown folders and allows a markdown file to be selected for analysis. It will look at the file to see the existing metadata like description, title, and tags, and it will read the content of the markdown, run it through a local llm, and then make suggestions for other tags, description or title. It will also look for names of people and references to companies and projects and it will propose metadata in the markdown frontmatter like `people: ["Persona A"]` or `companies: ["Company X"]` to be added for additional searchability and organization. Finally, it will propose if there's a better place in the existing filesystem hierarchy for the current repository for the note to live. The user will be able to accept or edit changes to the frontmatter and to the location. If a file is moved, care will be taken to update existing references to the file and any external links that might be relative to images and such. In some cases, if images referenced are specific to the current file, they should move with the file. In this way someone can enrich and organize their files. It should be quick and responsive and should make heavy use of vim-like key bindings so a person can quickly navigate to files, make changes, and move on to the next."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Browse and Select Files (Priority: P1)

As a user with a collection of markdown files, I want to navigate through my folder structure using vim-like keybindings to quickly find and select files for analysis.

**Why this priority**: This is the foundational interaction. Without efficient file browsing, no other features can be accessed. Vim-like navigation is critical for the target audience who values keyboard-driven workflows.

**Independent Test**: Can be fully tested by launching the app, navigating a test folder structure using j/k/h/l keys, and selecting a file with Enter. Delivers immediate value as a fast file browser.

**Acceptance Scenarios**:

1. **Given** a user launches the app with a directory path, **When** the app starts, **Then** the directory tree is displayed with the root folder expanded
2. **Given** the file browser is displayed, **When** the user presses j/k, **Then** the selection moves down/up one item
3. **Given** a folder is selected, **When** the user presses Enter or l, **Then** the folder expands to show contents (or collapses if already expanded)
4. **Given** a markdown file is selected, **When** the user presses Enter, **Then** the file is opened for analysis in the main panel
5. **Given** the user is navigating, **When** they press /, **Then** a search/filter input appears to find files by name
6. **Given** search results are displayed, **When** the user presses Esc, **Then** the search is cleared and full tree is restored

---

### User Story 2 - View and Accept LLM Suggestions (Priority: P2)

As a user analyzing a markdown file, I want to see AI-generated suggestions for improving my file's metadata (tags, title, description, people, companies) and accept them with minimal keystrokes.

**Why this priority**: This is the core value proposition—AI-powered metadata enrichment. Once file browsing works, this delivers the main benefit of the tool.

**Independent Test**: Can be tested by selecting a file, viewing the suggestions panel, and accepting/rejecting suggestions. Delivers the primary AI enhancement value.

**Acceptance Scenarios**:

1. **Given** a file is selected for analysis, **When** the content is loaded, **Then** existing frontmatter metadata is displayed in a dedicated panel
2. **Given** existing metadata is displayed, **When** the LLM analysis completes, **Then** suggestions appear in a diff-style view showing proposed additions/changes
3. **Given** suggestions are displayed, **When** the user presses Tab, **Then** focus moves between individual suggestions
4. **Given** a suggestion is focused, **When** the user presses y, **Then** the suggestion is accepted (marked for inclusion)
5. **Given** a suggestion is focused, **When** the user presses n, **Then** the suggestion is rejected (removed from pending changes)
6. **Given** some suggestions are accepted, **When** the user presses w (write), **Then** accepted changes are saved to the file's frontmatter
7. **Given** analysis is in progress, **When** the user views the file, **Then** a loading indicator shows LLM processing status

---

### User Story 3 - Edit Suggestions Before Accepting (Priority: P3)

As a user reviewing suggestions, I want to edit proposed metadata values before accepting them so I can refine AI suggestions to match my preferences.

**Why this priority**: Editing builds on acceptance (P2) and allows fine-tuning. Users will want to adjust AI suggestions rather than just accept/reject wholesale.

**Independent Test**: Can be tested by focusing a suggestion, entering edit mode, modifying the value, and saving. Delivers control over AI output quality.

**Acceptance Scenarios**:

1. **Given** a suggestion is focused, **When** the user presses e, **Then** the suggestion enters inline edit mode
2. **Given** edit mode is active, **When** the user types, **Then** the suggestion value is modified in real-time
3. **Given** edit mode is active with changes, **When** the user presses Enter, **Then** the edited value is saved and marked as accepted
4. **Given** edit mode is active, **When** the user presses Esc, **Then** edit mode exits without saving changes

---

### User Story 4 - Move Files to Suggested Locations (Priority: P4)

As a user organizing my notes, I want to see suggested better locations for my files and move them with automatic link/reference updates so my notes stay organized without breaking connections.

**Why this priority**: File organization is powerful but complex. It requires metadata features (P2-P3) to work first and involves file system changes that need careful handling.

**Independent Test**: Can be tested by viewing a location suggestion, accepting it, and verifying the file moves while links update correctly.

**Acceptance Scenarios**:

1. **Given** a file is analyzed, **When** a better location exists in the hierarchy, **Then** a "suggested location" is displayed with the proposed path
2. **Given** a location suggestion is shown, **When** the user presses m (move), **Then** a confirmation dialog appears showing the move details
3. **Given** move confirmation is shown, **When** the user confirms, **Then** the file is moved to the new location
4. **Given** a file is moved, **When** other markdown files reference it, **Then** those references are automatically updated to the new path
5. **Given** a file has relative image references, **When** the file is moved, **Then** the images move with the file and references remain valid
6. **Given** a file has external/absolute references, **When** the file is moved, **Then** those references are updated to maintain validity

---

### User Story 5 - Batch Process Multiple Files (Priority: P5)

As a user with many files to process, I want to queue multiple files for analysis and process them sequentially so I can efficiently work through my backlog.

**Why this priority**: Batch processing is an efficiency feature that builds on all single-file features. It's valuable but not essential for MVP.

**Independent Test**: Can be tested by selecting multiple files, adding to queue, and processing through them. Delivers productivity gains for power users.

**Acceptance Scenarios**:

1. **Given** the file browser is displayed, **When** the user presses Space on files, **Then** files are marked/unmarked for batch processing
2. **Given** multiple files are marked, **When** the user presses Enter, **Then** the first marked file opens for analysis with a queue indicator
3. **Given** a file from the queue is being processed, **When** the user finishes (saves or skips), **Then** the next file in queue automatically loads
4. **Given** a queue is active, **When** the user presses q, **Then** the queue status panel shows remaining files

---

### Edge Cases

- What happens when a markdown file has no frontmatter? System creates frontmatter section with suggested metadata.
- What happens when the LLM service is unavailable? System displays error message and allows manual metadata editing.
- What happens when a file move would overwrite an existing file? System prevents the move and shows a warning.
- What happens when referenced images are used by multiple files? System does not move shared images, only updates the reference path.
- What happens when a file has invalid/malformed frontmatter? System attempts to parse what it can and highlights parsing errors.
- What happens when the target directory doesn't exist for a move? System creates the directory structure as needed.
- What happens when a file has no content beyond frontmatter? System still analyzes based on title and existing metadata.

## Requirements *(mandatory)*

### Functional Requirements

**File Navigation**
- **FR-001**: System MUST display a navigable tree view of markdown files and folders starting from a user-specified root directory
- **FR-002**: System MUST support vim-style navigation keys (h/j/k/l for left/down/up/right, gg/G for top/bottom)
- **FR-003**: System MUST support file filtering via search (/ to open, Esc to clear)
- **FR-004**: System MUST only display markdown files (.md, .markdown extensions) and folders containing them

**Metadata Display**
- **FR-005**: System MUST parse and display existing YAML frontmatter from selected markdown files
- **FR-006**: System MUST display supported frontmatter fields: title, description, tags, people, companies
- **FR-007**: System MUST indicate when a file has no frontmatter

**LLM Analysis**
- **FR-008**: System MUST run LLM inference in-process using the mistral.rs library with configurable model selection (default: GLM-4 or similar efficient model)
- **FR-009**: System MUST extract and suggest: title improvements, description, tags, people names, company/project references
- **FR-010**: System MUST suggest a better file location based on content analysis and existing folder structure
- **FR-011**: System MUST display a loading indicator during LLM processing
- **FR-012**: System MUST handle LLM errors gracefully (model loading failures, inference errors) with user notification
- **FR-029**: System MUST allow users to configure which model to use via configuration file or command-line argument

**Suggestion Management**
- **FR-013**: System MUST display suggestions in a diff-style view (existing vs proposed)
- **FR-014**: System MUST allow accepting individual suggestions (y key)
- **FR-015**: System MUST allow rejecting individual suggestions (n key)
- **FR-016**: System MUST allow editing suggestions before accepting (e key)
- **FR-017**: System MUST allow accepting all suggestions at once (Y key)
- **FR-018**: System MUST save accepted changes to file frontmatter (w key)

**File Movement**
- **FR-019**: System MUST display suggested file location when LLM identifies a better placement
- **FR-020**: System MUST move files to accepted locations with confirmation
- **FR-021**: System MUST update all markdown references to moved files within the root directory
- **FR-022**: System MUST move images that are referenced only by the moved file
- **FR-023**: System MUST update relative paths in moved files to maintain valid references
- **FR-024**: System MUST prevent moves that would overwrite existing files

**User Interface**
- **FR-025**: System MUST provide a help overlay showing all keybindings (? key)
- **FR-026**: System MUST provide visual feedback for all user actions
- **FR-027**: System MUST support terminal themes (light and dark)
- **FR-028**: System MUST allow quitting at any time (q or Ctrl+C with unsaved changes warning)

### Key Entities

- **MarkdownFile**: Represents a markdown document with path, content, frontmatter, and analysis state
- **Frontmatter**: YAML metadata at the top of a markdown file containing title, description, tags, people, companies, and custom fields
- **Suggestion**: A proposed change to frontmatter (field name, current value, suggested value, accepted/rejected status)
- **LocationSuggestion**: A proposed new path for a file with reasoning and reference impact analysis
- **FileReference**: A link between markdown files or to images, with source file, target path, and reference type (relative/absolute)
- **AnalysisQueue**: Ordered collection of files pending analysis with progress tracking

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Users can navigate to any file in a 1000+ file hierarchy in under 10 seconds using keyboard navigation
- **SC-002**: File selection and initial content display occurs in under 200ms
- **SC-003**: Users can accept or reject a suggestion with a single keystroke
- **SC-004**: 90% of file moves complete without requiring manual link fixes
- **SC-005**: Users can process 20 files per hour with full metadata review and acceptance
- **SC-006**: Application startup time is under 500ms for directories with up to 10,000 files
- **SC-007**: Memory usage remains under 100MB for typical usage (directories with up to 5,000 markdown files)
- **SC-008**: UI remains responsive (60fps) during LLM analysis with proper async handling

## Assumptions

- Users have sufficient hardware resources to run in-process LLM inference (GPU recommended for performance, CPU fallback supported)
- Model files are downloaded/cached locally (first run may require model download)
- Markdown files use standard YAML frontmatter format (delimited by `---`)
- The file system has standard read/write permissions for the user
- Users are familiar with vim-style keybindings or willing to learn
- Images referenced in markdown are stored within the same root directory hierarchy
- The terminal supports basic ANSI colors and Unicode characters
