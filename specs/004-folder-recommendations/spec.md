# Feature Specification: Smart Folder Recommendations

**Feature Branch**: `004-folder-recommendations`
**Created**: 2026-01-27
**Status**: Draft
**Input**: User description: "Let's make the feature where it recommends a folder to live in reality. The current folder structure should be shown to the LLM and it can suggest if another folder makes more sense to move the file to. But remember, dependencies for the file, if not used elsewhere, should move with it. Outbound links that are local and relative need to be updated. And we need to look for any links to the file moving so we can update them, too. Like with other features, we want to allow the user to change the destination or set one if one isn't recommended."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - View and Accept AI Folder Recommendation (Priority: P1)

As a user reviewing a markdown file, I want to see an AI-generated recommendation for a better folder location and accept it with a single keystroke so I can quickly organize my notes without manually analyzing where files should live.

**Why this priority**: This is the core value proposition—AI-powered file organization. Users need to see recommendations and accept them before any other workflow makes sense.

**Independent Test**: Can be fully tested by selecting a file, viewing the folder recommendation in the suggestions panel, and accepting with a keystroke. Delivers immediate organizational value.

**Acceptance Scenarios**:

1. **Given** a markdown file is selected for analysis, **When** the LLM determines a better folder exists, **Then** a folder recommendation appears in the suggestions panel showing the proposed path and reasoning
2. **Given** a folder recommendation is displayed, **When** the user presses the acceptance key, **Then** the recommendation status changes to "accepted" and the move is staged
3. **Given** a folder recommendation is displayed, **When** the user presses the rejection key, **Then** the recommendation is dismissed and no move is staged
4. **Given** multiple recommendations exist (metadata + location), **When** the user navigates with Tab, **Then** the folder recommendation is navigable alongside other suggestions
5. **Given** no better folder location exists, **When** analysis completes, **Then** no folder recommendation is shown (field is absent, not showing "no change needed")

---

### User Story 2 - Preview Move Impact Before Execution (Priority: P2)

As a user about to move a file, I want to see what files will be affected (inbound links, assets that will move) before confirming so I understand the full impact of the reorganization.

**Why this priority**: Users need confidence that accepting a move won't break their notes. Showing impact reduces fear of accepting AI suggestions.

**Independent Test**: Can be tested by accepting a folder recommendation and viewing the impact preview showing affected files and assets. Delivers trust and transparency.

**Acceptance Scenarios**:

1. **Given** a folder recommendation is accepted, **When** the confirmation view appears, **Then** it shows the source path, destination path, and LLM reasoning
2. **Given** other markdown files link to the file being moved, **When** viewing the impact preview, **Then** a list of "files that will be updated" shows each file and its current link text
3. **Given** the file has images or assets used only by this file, **When** viewing the impact preview, **Then** a list of "assets that will move with file" shows each asset path
4. **Given** the file has images shared with other files, **When** viewing the impact preview, **Then** shared assets are NOT listed (they stay in place)
5. **Given** the impact preview is shown, **When** the user presses the confirm key, **Then** the move executes
6. **Given** the impact preview is shown, **When** the user presses Escape, **Then** the move is cancelled and the recommendation remains pending

---

### User Story 3 - Execute Move with Automatic Link Updates (Priority: P3)

As a user confirming a file move, I want all references updated automatically so my notes remain interconnected without manual link fixing.

**Why this priority**: The actual move execution and automatic link updates are what deliver the organizational benefit. Without this, recommendations are just suggestions.

**Independent Test**: Can be tested by confirming a staged move and verifying the file moves, inbound links update, outbound links update, and assets co-relocate. Delivers the core organizational outcome.

**Acceptance Scenarios**:

1. **Given** a move is confirmed, **When** execution begins, **Then** a progress indicator shows the current step (updating references, moving file, moving assets)
2. **Given** other markdown files contain links to the moved file, **When** the move completes, **Then** those links are updated to the new relative path
3. **Given** the moved file contains local relative links to other files, **When** the move completes, **Then** those outbound links are updated to maintain validity
4. **Given** the moved file has file-specific assets (images not used elsewhere), **When** the move completes, **Then** those assets move to the new directory and their references update
5. **Given** the destination directory doesn't exist, **When** the move completes, **Then** the directory structure is created automatically
6. **Given** an error occurs during the move, **When** the operation fails, **Then** partial changes are rolled back and an error message displays

---

### User Story 4 - Edit or Specify Custom Destination (Priority: P4)

As a user who wants a different destination than suggested (or when no suggestion is made), I want to manually specify or edit the target folder so I maintain full control over my organization.

**Why this priority**: User override capability ensures the AI doesn't limit user agency. Some users will want to specify destinations when AI doesn't suggest one.

**Independent Test**: Can be tested by focusing the folder field, entering edit mode, typing a custom path, and confirming. Delivers user control.

**Acceptance Scenarios**:

1. **Given** a folder recommendation is focused, **When** the user presses the edit key, **Then** an inline text input appears with the suggested path pre-filled
2. **Given** no folder recommendation exists, **When** the user presses a "set location" key, **Then** an inline text input appears starting from the file's current directory
3. **Given** the path editor is active, **When** the user types, **Then** folder auto-completion suggests existing directories as they type
4. **Given** the path editor is active with changes, **When** the user presses Enter, **Then** the custom path becomes the accepted destination
5. **Given** the path editor is active, **When** the user presses Escape, **Then** the editor closes without changes
6. **Given** a custom path is entered that would overwrite an existing file, **When** the user presses Enter, **Then** a warning is shown and the path is not accepted

---

### User Story 5 - View Folder Structure Context (Priority: P5)

As a user considering where a file should live, I want to see the current folder hierarchy so I can understand the organizational context and make informed decisions.

**Why this priority**: Folder tree context helps users evaluate AI suggestions and specify custom paths. It's supporting functionality for the core workflows.

**Independent Test**: Can be tested by triggering folder context view while a recommendation is active and seeing the directory tree. Delivers contextual awareness.

**Acceptance Scenarios**:

1. **Given** a folder recommendation is being reviewed, **When** the user requests folder context (e.g., presses a "show tree" key), **Then** a panel shows the directory structure with the current and suggested paths highlighted
2. **Given** the folder context panel is shown, **When** the user presses Escape or the toggle key, **Then** the panel closes
3. **Given** the folder context panel is shown, **When** the user navigates and selects a folder, **Then** that folder becomes the new destination path

---

### Edge Cases

- What happens when a file move would overwrite an existing file at the destination? System prevents the move and shows a warning. User must choose a different path or rename.
- What happens when the user moves a file and then immediately moves it again? Previous move completes; new recommendation based on new location.
- What happens when referenced images are used by multiple files? System does not move shared assets; only updates the reference path in the moved file.
- What happens when a referenced asset cannot be found? System logs a warning but completes the file move; broken reference remains broken.
- What happens when the LLM suggests moving to a folder that doesn't exist? System creates the folder structure during move execution.
- What happens when a file has no outbound or inbound links? Move proceeds normally with just the file (and any file-specific assets).
- What happens when the target folder path contains invalid characters? System rejects the path and displays an error message.
- What happens when the user lacks write permissions to the destination? System displays a permission error and does not move the file.

## Requirements *(mandatory)*

### Functional Requirements

**Folder Analysis**
- **FR-001**: System MUST send the current folder structure (up to 3 levels deep by default) to the LLM when analyzing a file for location suggestions
- **FR-002**: System MUST include the file's current path, title, tags, and a content preview (first 500 characters) in the location analysis prompt
- **FR-003**: System MUST receive and parse a structured response indicating whether a move is recommended, the suggested path, and reasoning

**Recommendation Display**
- **FR-004**: System MUST display folder recommendations in the suggestions panel using the same visual pattern as metadata suggestions
- **FR-005**: System MUST show the suggested destination path and the LLM's reasoning for the suggestion
- **FR-006**: System MUST allow accepting, rejecting, or editing folder recommendations using the same keybindings as metadata suggestions (y/n/e)

**Impact Preview**
- **FR-007**: System MUST display an impact preview when a folder recommendation is accepted, before executing the move
- **FR-008**: System MUST list all files that contain links to the file being moved (inbound references)
- **FR-009**: System MUST list all file-specific assets that will move with the file
- **FR-010**: System MUST distinguish between file-specific assets and shared assets in the preview

**Move Execution**
- **FR-011**: System MUST update all inbound references in other markdown files to point to the new location
- **FR-012**: System MUST update all outbound relative links in the moved file to maintain valid paths
- **FR-013**: System MUST move file-specific assets (images/attachments referenced only by this file) to the new location
- **FR-014**: System MUST update asset references in the moved file to reflect their new locations
- **FR-015**: System MUST create destination directories if they do not exist
- **FR-016**: System MUST prevent moves that would overwrite existing files
- **FR-017**: System MUST provide rollback capability if any part of the move operation fails

**User Override**
- **FR-018**: System MUST allow users to edit the suggested destination path
- **FR-019**: System MUST allow users to specify a destination path when no AI suggestion is made
- **FR-020**: System MUST provide folder auto-completion when editing paths
- **FR-021**: System MUST validate custom paths and display errors for invalid destinations

**User Interface**
- **FR-022**: System MUST show progress during move execution (updating references, moving file, moving assets)
- **FR-023**: System MUST display success confirmation with summary of changes made
- **FR-024**: System MUST display error messages if move fails and indicate what was rolled back

### Key Entities

- **LocationSuggestion**: Represents an AI recommendation for a new file location, including current path, suggested path, reasoning, acceptance status, list of affected references, and list of assets to move
- **AffectedReference**: A file that contains a link to the file being moved, with the current link text and what it will become after the move
- **AssetUsageMap**: Tracks which markdown files reference which assets, enabling determination of file-specific vs shared assets
- **MoveOperation**: A prepared move including source, destination, all affected references, and all assets to relocate
- **MoveResult**: Outcome of a move execution including new path, count of references updated, count of assets moved, and any warnings

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Users can review a folder recommendation and accept/reject it with a single keystroke
- **SC-002**: 95% of file moves complete without requiring manual link fixes afterward
- **SC-003**: Users can preview the full impact of a move (affected files, assets) before confirming
- **SC-004**: Users can specify a custom destination when AI doesn't suggest one, or override the AI suggestion
- **SC-005**: System correctly identifies and co-relocates file-specific assets while leaving shared assets in place
- **SC-006**: All relative links (both inbound and outbound) remain valid after a file move
- **SC-007**: Users can complete a file review including folder recommendation in under 30 seconds
- **SC-008**: Failed move operations leave the filesystem in its original state (no partial moves)

## Assumptions

- The existing `FileMover` service handles the core move mechanics (reference discovery, asset tracking, link updates)
- The existing `AssetUsageMap` correctly identifies file-specific vs shared assets
- The LLM is capable of understanding folder structures and making sensible organization suggestions
- Users have write permissions to all directories within the markdown root
- The folder tree depth of 3 levels provides sufficient context for most organizational decisions
- Markdown files use standard link syntax (`[text](path)` or `![alt](path)`)
