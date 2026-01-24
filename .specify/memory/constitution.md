<!--
Sync Impact Report
==================
Version change: 0.0.0 → 1.0.0 (Initial adoption)
Modified principles: N/A (first version)
Added sections:
  - I. Code Quality Standards
  - II. Testing Requirements
  - III. User Experience Consistency
  - IV. Performance Requirements
  - Additional Constraints (Rust & Ratatui Specific)
  - Development Workflow
  - Governance
Removed sections: N/A
Templates requiring updates:
  - .specify/templates/plan-template.md ✅ (compatible - Constitution Check section exists)
  - .specify/templates/spec-template.md ✅ (compatible - requirements and success criteria align)
  - .specify/templates/tasks-template.md ✅ (compatible - test-first workflow supported)
Follow-up TODOs: None
-->

# mdenhance Constitution

## Core Principles

### I. Code Quality Standards

All code MUST adhere to Rust idioms and best practices. This is non-negotiable for maintainability and reliability.

**Requirements:**
- All code MUST compile with zero warnings (`cargo build` with no suppressed warnings)
- All code MUST pass `cargo clippy` with no warnings at the `pedantic` lint level
- All code MUST be formatted with `cargo fmt` before commit
- Functions MUST have a single responsibility and be no longer than 50 lines (excluding documentation)
- Public APIs MUST have documentation comments (`///`) explaining purpose, parameters, and return values
- Error handling MUST use `color_eyre` Result types; unwrap/expect are forbidden except in tests or with explicit justification
- Magic numbers and strings MUST be extracted to named constants
- Unsafe code is forbidden unless explicitly approved with documented safety invariants

**Rationale:** Consistent code quality reduces bugs, accelerates onboarding, and makes the codebase maintainable over time. Rust's strict compiler is an asset—lean into it.

### II. Testing Requirements

Every feature MUST have accompanying tests. Test coverage is a quality gate, not an afterthought.

**Requirements:**
- New functionality MUST have unit tests covering happy path and error cases
- Integration tests MUST exist for cross-module interactions
- Tests MUST be deterministic—no flaky tests allowed
- Test names MUST describe the scenario being tested (e.g., `test_parse_markdown_with_empty_input_returns_error`)
- Mocking MUST be used sparingly; prefer real implementations where practical
- All tests MUST pass before merge (`cargo test` with zero failures)
- Code coverage SHOULD remain above 70% for core modules (src/lib, src/models, src/services)

**Rationale:** Tests are documentation and safety nets. They enable confident refactoring and catch regressions before users do.

### III. User Experience Consistency

The TUI MUST provide a consistent, responsive, and accessible experience across all interactions.

**Requirements:**
- All keyboard shortcuts MUST be documented and discoverable within the app
- UI response time MUST be under 16ms for user input (60fps target)
- All user actions MUST provide visual feedback (loading states, confirmations, error messages)
- Error messages MUST be actionable—tell the user what went wrong AND how to fix it
- Terminal colors MUST work in both light and dark terminal themes
- The app MUST degrade gracefully in terminals with limited capabilities (no panics)
- Navigation patterns MUST be consistent across all screens (same keys for same actions)
- State changes MUST be reversible where possible (undo support for destructive operations)

**Rationale:** A TUI is only useful if users can operate it efficiently. Consistency reduces cognitive load; responsiveness builds trust.

### IV. Performance Requirements

The application MUST remain responsive regardless of input size. Performance is a feature.

**Requirements:**
- Startup time MUST be under 100ms on standard hardware
- File operations MUST be async; the UI MUST NOT block on I/O
- Memory usage MUST scale linearly with input size (no O(n²) allocations)
- Large file handling (>10MB markdown files) MUST use streaming or chunked processing
- The render loop MUST maintain 60fps during normal operation
- CPU usage at idle MUST be near zero (event-driven, not polling)
- All async operations MUST have timeouts to prevent hanging

**Rationale:** Users trust tools that feel fast. Poor performance erodes confidence and discourages adoption.

## Additional Constraints

### Rust & Ratatui Specific

**Requirements:**
- Dependencies MUST be audited for security vulnerabilities (`cargo audit` clean)
- New dependencies MUST be justified—prefer standard library where sufficient
- Ratatui widgets MUST follow the library's composition patterns
- Terminal state MUST be restored on exit (clean shutdown handling)
- Crossterm events MUST be handled in a dedicated async task
- All file paths MUST be handled as `Path`/`PathBuf`, never raw strings

**Rationale:** The Rust ecosystem provides excellent tooling; use it. Clean terminal handling is mandatory for TUI applications.

## Development Workflow

### Quality Gates

Every pull request MUST pass the following gates before merge:

1. **Compilation Gate**: `cargo build --release` succeeds with zero warnings
2. **Lint Gate**: `cargo clippy -- -D warnings` passes
3. **Format Gate**: `cargo fmt --check` shows no differences
4. **Test Gate**: `cargo test` passes with zero failures
5. **Audit Gate**: `cargo audit` shows no vulnerabilities (or documented exceptions)

### Commit Standards

- Commits MUST be atomic (one logical change per commit)
- Commit messages MUST follow conventional commits format (`feat:`, `fix:`, `refactor:`, `test:`, `docs:`)
- Commits MUST NOT include generated files, build artifacts, or IDE configurations

### Code Review Requirements

- All changes MUST be reviewed before merge
- Reviewers MUST verify constitution compliance
- Performance-sensitive changes MUST include benchmark results

## Governance

This constitution defines the non-negotiable standards for the mdenhance project. It supersedes informal practices and personal preferences.

**Amendment Process:**
1. Propose changes via pull request to this document
2. Changes require explicit approval from the project maintainer
3. All amendments MUST include a migration plan for existing code (if applicable)
4. Version MUST be incremented according to semantic versioning

**Compliance:**
- All PRs MUST be verified against these principles
- Violations MUST be fixed before merge, or explicitly justified in the Complexity Tracking section of the implementation plan
- When in doubt, simplicity wins—YAGNI applies

**Version**: 1.0.0 | **Ratified**: 2025-01-24 | **Last Amended**: 2025-01-24
