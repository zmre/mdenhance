# Research: Smart Folder Recommendations

**Feature**: 004-folder-recommendations
**Date**: 2026-01-27

## Research Summary

This document captures decisions made during the planning phase for the folder recommendations feature.

---

## Decision 1: Two-Phase vs Single LLM Call

**Decision**: Use two separate LLM calls - one for metadata extraction, one for location analysis

**Rationale**:
- Small local LLMs have constrained context windows (2K-4K tokens typical)
- Metadata analysis requires file content (can be 4000+ chars)
- Location analysis requires folder tree (grows with directory depth)
- Combined prompts would exceed safe context limits for small models
- Sequential calls allow metadata (title/tags) to inform location prompt

**Alternatives Considered**:
1. **Single combined call**: Rejected - prompt too large for target model sizes
2. **Parallel calls**: Rejected - location benefits from knowing title/tags
3. **Location-first**: Rejected - metadata provides valuable context for better location suggestions

---

## Decision 2: Folder Tree Depth Limit

**Decision**: Default to 3 levels of folder hierarchy in LLM prompt

**Rationale**:
- 3 levels captures typical organizational patterns (e.g., `docs/projects/2024/`)
- Deeper trees add minimal value but consume context tokens
- Users can adjust via configuration if needed
- Average markdown project has 2-3 meaningful nesting levels

**Alternatives Considered**:
1. **Unlimited depth**: Rejected - could overwhelm context window
2. **2 levels**: Rejected - misses common organizational patterns
3. **Dynamic based on model**: Rejected - adds complexity; 3 is safe default

---

## Decision 3: Async Architecture Pattern

**Decision**: Use tokio::spawn with mpsc channels for background LLM calls

**Rationale**:
- Existing codebase already uses this pattern for metadata analysis
- Proven to work with the LlmService mutex pattern
- UI remains responsive during multi-second LLM inference
- Consistent with ratatui's immediate-mode rendering

**Alternatives Considered**:
1. **Blocking calls**: Rejected - freezes UI, poor UX
2. **Web workers/threads**: Rejected - unnecessary complexity; async sufficient
3. **Streaming responses**: Rejected - llama-cpp-2 backend doesn't require it for short responses

---

## Decision 4: Location Suggestion Lifecycle

**Decision**: Location suggestion appears as additional item in suggestions panel after metadata

**Rationale**:
- Consistent UX - same panel, same keybindings (y/n/e)
- Users already understand the suggestion workflow
- Location can be treated like other "fields" for navigation
- No new modal or panel required for initial display

**Alternatives Considered**:
1. **Separate location panel**: Rejected - fragments attention, different keybindings
2. **Inline with file tree**: Rejected - clutters navigation view
3. **Pop-up after metadata accepted**: Rejected - interrupts flow; should be reviewable alongside other suggestions

---

## Decision 5: Move Execution Feedback

**Decision**: Show move preview modal with impact summary before execution

**Rationale**:
- Users need confidence before filesystem changes
- Impact preview shows affected files and assets
- Matches user expectation from spec (FR-007 through FR-010)
- Provides opportunity to cancel without any changes

**Alternatives Considered**:
1. **Immediate execution on accept**: Rejected - too risky; users want to see impact
2. **Toast notification only**: Rejected - insufficient for complex moves
3. **Separate confirmation screen**: Similar to chosen; modal keeps context visible

---

## Decision 6: Path Editor for Custom Destinations

**Decision**: Inline path editor with tab-completion for editing/setting destinations

**Rationale**:
- Users need to override AI suggestions
- Tab completion matches terminal conventions
- Inline editing keeps context visible
- Works for both editing suggestions and setting new destinations

**Alternatives Considered**:
1. **Full file browser modal**: Rejected - heavy UI for simple path entry
2. **Pre-defined destination list**: Rejected - too restrictive
3. **No custom destination**: Rejected - spec requires user override capability (FR-018, FR-019)

---

## Technical Best Practices Applied

### Rust/Tokio
- Use `Arc<Mutex<LlmService>>` for shared state across spawned tasks
- Prefer `tokio::spawn` over blocking for LLM calls
- Use channels (`mpsc`) for task → main loop communication
- Handle task cancellation by checking path matches in handlers

### Ratatui
- Add location to existing SuggestionsPanel rather than new component
- Use consistent styling (diff colors: red removal, green addition)
- Modal overlay for move preview using `Clear` widget
- Keep rendering in immediate mode (full redraw)

### File Operations
- Use existing `FileMover::prepare_move()` for dry-run before preview
- Rely on existing rollback capability in `FileMover::execute()`
- Use `PathBuf` throughout; no string path manipulation

---

## Open Questions Resolved

| Question | Resolution |
|----------|------------|
| What if LLM suggests folder that doesn't exist? | FileMover creates directories automatically |
| How to handle very deep folder structures? | Limit to 3 levels; configurable |
| Order of metadata vs location in suggestions? | Metadata fields first, location last |
| Should location auto-accept when metadata saves? | No - explicit acceptance required |
