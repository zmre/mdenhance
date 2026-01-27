# Feature Specification: TUI UX Improvements

**Feature Branch**: `003-tui-ux-improvements`
**Created**: 2026-01-26
**Status**: Draft
**Input**: User description: "Improve TUI usability with async model loading, instant preview on focus, complete help documentation, selective recommendation acceptance, custom item entry, pretty markdown rendering, mock mode indicator, and improved LLM prompting"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Non-Blocking Model Operations (Priority: P1)

As a user, I want the TUI to remain responsive while models are loading or processing files so that I can continue navigating and previewing files without waiting.

**Why this priority**: Model loading can take significant time (downloading, initializing). Blocking the UI during this time makes the application feel unresponsive and frustrating. This is the most fundamental UX improvement.

**Independent Test**: Can be fully tested by starting the app with a slow-loading model and verifying navigation still works. Delivers immediate value by eliminating perceived hang time.

**Acceptance Scenarios**:

1. **Given** a model is loading/downloading, **When** I press j/k to navigate files, **Then** navigation occurs instantly without delay
2. **Given** a model is processing a file to generate suggestions, **When** I select a different file, **Then** the file tree responds immediately and I can browse freely
3. **Given** model operations are in progress, **When** I look at the status bar, **Then** I see a clear progress indicator showing the background operation status
4. **Given** model loading fails, **When** the error occurs, **Then** I see a clear error message without the UI becoming unresponsive

---

### User Story 2 - Instant Preview on Focus (Priority: P1)

As a user, I want to see the markdown file preview immediately when I focus a file (using j/k navigation) without having to press Enter first, so I can quickly scan through files.

**Why this priority**: The current behavior requires two steps (navigate + Enter) just to see content. This creates friction when browsing many files. Instant preview dramatically improves the browsing experience.

**Independent Test**: Can be fully tested by navigating the file tree with j/k and verifying preview updates automatically. Delivers value by reducing interaction steps by 50%.

**Acceptance Scenarios**:

1. **Given** I am in the file tree, **When** I press j or k to move focus to a file, **Then** the preview pane immediately shows that file's content
2. **Given** I am focused on a file, **When** I continue navigating with j/k, **Then** the preview updates in real-time as I move through files
3. **Given** I am focused on a directory, **When** it is selected, **Then** the preview shows a placeholder or directory summary (no crash)
4. **Given** the preview pane is hidden (toggled off), **When** I navigate files, **Then** no preview loading occurs (performance optimization)

---

### User Story 3 - Selective Recommendation Acceptance (Priority: P1)

As a user, I want to accept or reject individual items within tags/people/organizations lists, and also have a quick way to accept all recommendations at once, so I have fine-grained control over what gets applied.

**Why this priority**: Currently users must accept or reject entire lists. When the LLM suggests 5 tags and only 3 are good, users must either accept all (including bad ones) or reject all and manually add the good ones. This defeats the purpose of AI assistance.

**Independent Test**: Can be fully tested by generating suggestions for a file and selectively accepting/rejecting individual tags. Delivers value by giving users precise control.

**Acceptance Scenarios**:

1. **Given** suggestions with a list field (tags/people/organizations), **When** I focus on that suggestion, **Then** I see each individual item displayed separately
2. **Given** a list suggestion is focused, **When** I navigate within the list and press accept on one item, **Then** only that item is marked accepted while others remain pending
3. **Given** I am reviewing suggestions, **When** I press the "accept all" key, **Then** all pending suggestions (including all list items) are accepted at once
4. **Given** some list items are accepted and some rejected, **When** I apply changes, **Then** only accepted items are added to the frontmatter
5. **Given** the file already has existing tags/people/organizations, **When** I apply new suggestions, **Then** existing items are preserved and new accepted items are merged

---

### User Story 4 - Custom Item Entry (Priority: P2)

As a user, I want to add my own custom items to tags, people, and organizations lists (not just accept/reject LLM suggestions), so I can supplement AI suggestions with my own knowledge.

**Why this priority**: The LLM won't always catch every relevant tag or person. Users need the ability to add items the AI missed. This makes the tool more useful as a collaborative enhancement rather than pure automation.

**Independent Test**: Can be fully tested by opening the custom entry UI and adding a new tag to a file. Delivers value by enabling user input alongside AI suggestions.

**Acceptance Scenarios**:

1. **Given** I am viewing suggestions for a file, **When** I press the add-custom-item key, **Then** an input field appears for entering a custom value
2. **Given** the custom input is open, **When** I type a value and confirm, **Then** the item is added to the appropriate list with "Accepted" status
3. **Given** I want to add a custom item, **When** I enter the value, **Then** I can specify which category (tag, person, organization) it belongs to
4. **Given** I add a custom item, **When** I apply changes, **Then** the custom item is included in the saved frontmatter

---

### User Story 5 - Complete Help Documentation (Priority: P2)

As a user, I want the help overlay to show ALL available keyboard shortcuts including save ("s"), so I can discover all features without guessing.

**Why this priority**: Undiscoverable features are essentially non-existent to users. The save shortcut is critical functionality that users can't discover. Complete documentation improves learnability.

**Independent Test**: Can be fully tested by pressing "?" and verifying all shortcuts are visible. Delivers value by making all features discoverable.

**Acceptance Scenarios**:

1. **Given** I press "?" to open help, **When** the help overlay appears, **Then** I see the save shortcut ("s" - Save changes) listed
2. **Given** I am viewing help, **When** I scroll through the list, **Then** I see every available keyboard shortcut organized by category
3. **Given** new shortcuts are added in future updates, **When** I view help, **Then** they are automatically included (single source of truth)

---

### User Story 6 - Pretty Markdown Rendering (Priority: P2)

As a user, I want the markdown preview to be visually appealing with proper syntax highlighting, so I can easily read and understand the file content.

**Why this priority**: The preview is a core feature used constantly. Beautiful rendering makes the tool more pleasant to use and easier to read. This is a polish item that improves overall experience.

**Independent Test**: Can be fully tested by viewing a markdown file with various elements (headings, code blocks, lists) and verifying attractive rendering. Delivers value through improved readability.

**Acceptance Scenarios**:

1. **Given** a markdown file with headings, **When** I view the preview, **Then** headings are prominently styled with appropriate colors and formatting
2. **Given** a markdown file with code blocks, **When** I view the preview, **Then** code is displayed with syntax highlighting or clear monospace formatting
3. **Given** a markdown file with lists, links, and emphasis, **When** I view the preview, **Then** each element has distinct, readable styling
4. **Given** a markdown file with frontmatter, **When** I view the preview, **Then** frontmatter is displayed attractively (perhaps in a distinct section or with key-value styling)

---

### User Story 7 - Mock Mode Indicator (Priority: P2)

As a user running in mock mode, I want a clear visual indicator that mock mode is active, so I understand that suggestions are simulated rather than from a real LLM.

**Why this priority**: Without an indicator, users may think real AI analysis is happening when it's not, leading to confusion about suggestion quality. Clear mode indication sets correct expectations.

**Independent Test**: Can be fully tested by running with mock mode enabled and verifying the indicator is visible. Delivers value by preventing user confusion.

**Acceptance Scenarios**:

1. **Given** mock mode is enabled, **When** I look at the status bar or header, **Then** I see a clear "MOCK" or "Mock Mode" indicator
2. **Given** mock mode is not enabled (real LLM), **When** I look at the UI, **Then** no mock indicator appears
3. **Given** mock mode is active, **When** suggestions are generated, **Then** the indicator remains visible as a constant reminder

---

### User Story 8 - Improved LLM Tag Suggestions (Priority: P3)

As a user, I want the LLM to suggest 3-5 tags (not more, not fewer) and unlimited people/organizations, so suggestions are appropriately scoped.

**Why this priority**: Too many tag suggestions overwhelm users. Tags should be concise and focused. People and organizations are more specific and should not be artificially limited.

**Independent Test**: Can be fully tested by generating suggestions and counting the number of tags returned. Delivers value through better-scoped suggestions.

**Acceptance Scenarios**:

1. **Given** I request analysis for a markdown file, **When** the LLM generates suggestions, **Then** it suggests between 3-5 tags
2. **Given** I request analysis, **When** people are identified, **Then** all identified people are suggested (no artificial limit)
3. **Given** I request analysis, **When** organizations are identified, **Then** all identified organizations are suggested (no artificial limit)

---

### User Story 9 - Preserve Existing Metadata (Priority: P3)

As a user, I want existing tags, people, and organizations in my frontmatter to be preserved when I apply new suggestions, so I don't lose work I've already done.

**Why this priority**: Losing existing metadata would be destructive and frustrating. Users should feel safe applying suggestions knowing their existing work won't be overwritten.

**Independent Test**: Can be fully tested by applying suggestions to a file with existing frontmatter and verifying original items remain. Delivers value by protecting user data.

**Acceptance Scenarios**:

1. **Given** a file has existing tags ["tag1", "tag2"], **When** I accept suggested tag "tag3", **Then** the final result is ["tag1", "tag2", "tag3"]
2. **Given** a file has existing people, **When** I apply accepted suggestions, **Then** existing people are preserved and new ones are added
3. **Given** a duplicate item is suggested (already exists), **When** I apply changes, **Then** no duplicates appear in the final result
4. **Given** I reject all suggestions, **When** I save, **Then** existing frontmatter remains completely unchanged

---

### Edge Cases

- What happens when preview loading is slow (large files) while user navigates quickly? (Debounce preview updates or cancel stale requests to avoid UI jank)
- How does the system handle files with malformed frontmatter? (Show raw content with a warning, allow viewing but prevent suggestion application)
- What happens when model loading is cancelled mid-way? (Clean cancellation with status update, no orphaned processes)
- How does selective acceptance work when a file has no existing frontmatter? (Create frontmatter section automatically when first item is accepted)
- What happens when user adds a custom item that duplicates an existing one? (Detect duplicate and warn user or silently deduplicate)
- What if the user rapidly toggles between files while model is processing? (Cancel in-flight analysis and start new one for current file)

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST process model loading and file analysis in background threads without blocking UI input handling
- **FR-002**: System MUST update the preview pane immediately when a file receives focus in the file tree (via j/k or arrow navigation)
- **FR-003**: System MUST display individual items within list suggestions (tags, people, organizations) as separately selectable elements
- **FR-004**: System MUST allow accepting or rejecting individual items within a list suggestion independently
- **FR-005**: System MUST provide an "accept all" action that accepts all pending suggestions and items at once
- **FR-006**: System MUST provide an interface for users to add custom items to tags, people, or organizations lists
- **FR-007**: System MUST display ALL keyboard shortcuts in the help overlay, including the save shortcut ("s")
- **FR-008**: System MUST render markdown preview with visually distinct styling for headings, code blocks, lists, links, and emphasis
- **FR-009**: System MUST display a visible "MOCK" indicator in the status area when running in mock mode
- **FR-010**: System MUST instruct the LLM to suggest between 3-5 tags per file analysis
- **FR-011**: System MUST preserve existing frontmatter values when merging in new accepted suggestions
- **FR-012**: System MUST prevent duplicate entries when merging new items with existing frontmatter lists
- **FR-013**: System MUST show progress indication for background model operations in the status bar
- **FR-014**: System MUST respond to user input within 100ms regardless of background task state

### Key Entities

- **Suggestion Item**: An individual element within a suggestion (e.g., one tag from a list of suggested tags), with its own accept/reject status independent of sibling items
- **Background Task**: A model loading or analysis operation running asynchronously, with progress tracking and cancellation capability
- **Custom Entry**: A user-provided value to be added to a metadata list, distinct from LLM suggestions, treated as pre-accepted
- **Preview State**: The current file being previewed, including content cache, scroll position, and loading state

## Assumptions

- The existing tokio async runtime can be leveraged for background task management
- The tui-markdown crate provides sufficient styling capabilities for pretty rendering; if not, a component search will be needed
- Custom items will use the same inline editor component already implemented
- The help overlay pulls from a single source of keybinding definitions (keybindings.rs) to ensure completeness

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: User input (navigation, selection) responds within 100ms regardless of background model operations
- **SC-002**: Preview updates within 200ms of file focus change during navigation
- **SC-003**: Users can accept/reject individual list items, enabling granular control over suggestions
- **SC-004**: 100% of keyboard shortcuts are documented in the help overlay
- **SC-005**: Mock mode indicator is visible at all times when mock mode is active
- **SC-006**: Existing frontmatter metadata is never lost when applying new suggestions (100% preservation rate)
- **SC-007**: Users can add custom items in under 5 seconds from any suggestion view
- **SC-008**: Tag suggestions are constrained to 3-5 items per file
