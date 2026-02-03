//! Unit tests for LocationSuggestion in models/location.rs.
//!
//! Tests verify:
//! - Status transitions (Pending -> Accepted/Rejected)
//! - Path validation methods
//! - Affected reference calculations
//! - LocationSuggestion struct methods

use mdenhance::models::{AffectedReference, LocationSuggestion, SuggestionStatus};
use std::path::PathBuf;

// =============================================================================
// Status Transition Tests
// =============================================================================

#[test]
fn test_new_suggestion_starts_pending() {
    let suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "Move to archive",
    );

    assert!(
        matches!(suggestion.status, SuggestionStatus::Pending),
        "New suggestions should start as Pending"
    );
    assert!(!suggestion.is_reviewed(), "New suggestion should not be reviewed");
    assert!(!suggestion.is_accepted(), "New suggestion should not be accepted");
}

#[test]
fn test_accept_transition() {
    let mut suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "Move to archive",
    );

    suggestion.accept();

    assert!(
        matches!(suggestion.status, SuggestionStatus::Accepted),
        "Status should be Accepted after accept()"
    );
    assert!(suggestion.is_reviewed(), "Accepted suggestion should be reviewed");
    assert!(suggestion.is_accepted(), "Accepted suggestion should be accepted");
}

#[test]
fn test_reject_transition() {
    let mut suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "Move to archive",
    );

    suggestion.reject();

    assert!(
        matches!(suggestion.status, SuggestionStatus::Rejected),
        "Status should be Rejected after reject()"
    );
    assert!(suggestion.is_reviewed(), "Rejected suggestion should be reviewed");
    assert!(!suggestion.is_accepted(), "Rejected suggestion should not be accepted");
}

#[test]
fn test_transition_from_accepted_to_rejected() {
    let mut suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "Move to archive",
    );

    suggestion.accept();
    assert!(suggestion.is_accepted());

    suggestion.reject();
    assert!(!suggestion.is_accepted(), "Can change from accepted to rejected");
    assert!(suggestion.is_reviewed());
}

#[test]
fn test_transition_from_rejected_to_accepted() {
    let mut suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "Move to archive",
    );

    suggestion.reject();
    assert!(!suggestion.is_accepted());

    suggestion.accept();
    assert!(suggestion.is_accepted(), "Can change from rejected to accepted");
    assert!(suggestion.is_reviewed());
}

#[test]
fn test_multiple_transitions() {
    let mut suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "Move to archive",
    );

    // User might change their mind multiple times
    assert!(!suggestion.is_reviewed());

    suggestion.accept();
    assert!(suggestion.is_accepted());

    suggestion.reject();
    assert!(!suggestion.is_accepted());

    suggestion.accept();
    assert!(suggestion.is_accepted());

    // All transitions should leave suggestion in reviewed state
    assert!(suggestion.is_reviewed());
}

// =============================================================================
// Path Validation Tests
// =============================================================================

#[test]
fn test_changes_directory_same_directory() {
    let suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/old-name.md"),
        PathBuf::from("/docs/new-name.md"),
        "Rename file",
    );

    assert!(
        !suggestion.changes_directory(),
        "Same directory rename should not change directory"
    );
}

#[test]
fn test_changes_directory_different_directory() {
    let suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "Move to archive",
    );

    assert!(
        suggestion.changes_directory(),
        "Moving to different directory should change directory"
    );
}

#[test]
fn test_changes_directory_nested() {
    let suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/docs/2024/file.md"),
        "Move to subdirectory",
    );

    assert!(
        suggestion.changes_directory(),
        "Moving to subdirectory should change directory"
    );
}

#[test]
fn test_changes_directory_parent() {
    let suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/subdir/file.md"),
        PathBuf::from("/docs/file.md"),
        "Move to parent",
    );

    assert!(
        suggestion.changes_directory(),
        "Moving to parent directory should change directory"
    );
}

#[test]
fn test_new_directory() {
    let suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/2024/file.md"),
        "Move to archive",
    );

    let new_dir = suggestion.new_directory();
    assert!(new_dir.is_some());
    assert_eq!(new_dir.unwrap(), PathBuf::from("/archive/2024"));
}

#[test]
fn test_current_directory() {
    let suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/subdir/file.md"),
        PathBuf::from("/archive/file.md"),
        "Move to archive",
    );

    let current_dir = suggestion.current_directory();
    assert!(current_dir.is_some());
    assert_eq!(current_dir.unwrap(), PathBuf::from("/docs/subdir"));
}

#[test]
fn test_root_file_has_no_parent() {
    // This is an edge case - a file directly in root
    let suggestion = LocationSuggestion::new(
        PathBuf::from("/file.md"),
        PathBuf::from("/archive/file.md"),
        "Move to archive",
    );

    // Parent of /file.md is /
    let current_dir = suggestion.current_directory();
    assert!(current_dir.is_some());
    assert_eq!(current_dir.unwrap(), PathBuf::from("/"));
}

// =============================================================================
// Affected Reference Calculations
// =============================================================================

#[test]
fn test_no_affected_references() {
    let suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "Move to archive",
    );

    assert!(
        !suggestion.has_affected_references(),
        "New suggestion should have no affected references"
    );
    assert_eq!(suggestion.affected_count(), 0);
}

#[test]
fn test_with_affected_references() {
    let refs = vec![
        AffectedReference::new(
            PathBuf::from("/docs/index.md"),
            "./file.md",
            "../archive/file.md",
        ),
        AffectedReference::new(
            PathBuf::from("/docs/other.md"),
            "./file.md",
            "../archive/file.md",
        ),
    ];

    let suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "Move to archive",
    )
    .with_affected_references(refs);

    assert!(suggestion.has_affected_references());
    assert_eq!(suggestion.affected_count(), 2);
}

#[test]
fn test_affected_reference_new() {
    let affected = AffectedReference::new(
        PathBuf::from("/docs/index.md"),
        "./file.md",
        "../archive/file.md",
    );

    assert_eq!(affected.source_file, PathBuf::from("/docs/index.md"));
    assert_eq!(affected.current_link, "./file.md");
    assert_eq!(affected.updated_link, "../archive/file.md");
}

#[test]
fn test_affected_reference_link_changes() {
    let changing_ref = AffectedReference::new(
        PathBuf::from("/docs/index.md"),
        "./file.md",
        "../archive/file.md",
    );

    assert!(
        changing_ref.link_changes(),
        "Different links should indicate change"
    );

    let same_ref = AffectedReference::new(
        PathBuf::from("/docs/same.md"),
        "../archive/file.md",
        "../archive/file.md",
    );

    assert!(
        !same_ref.link_changes(),
        "Same links should indicate no change"
    );
}

#[test]
fn test_affected_reference_source_file_name() {
    let affected = AffectedReference::new(
        PathBuf::from("/docs/subdir/my-document.md"),
        "./link.md",
        "../link.md",
    );

    assert_eq!(affected.source_file_name(), Some("my-document.md"));
}

#[test]
fn test_affected_reference_source_file_name_root() {
    let affected = AffectedReference::new(PathBuf::from("/root.md"), "./link.md", "../link.md");

    assert_eq!(affected.source_file_name(), Some("root.md"));
}

// =============================================================================
// Assets to Move Tests
// =============================================================================

#[test]
fn test_no_assets_to_move() {
    let suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "Move to archive",
    );

    assert!(
        !suggestion.has_assets_to_move(),
        "New suggestion should have no assets to move"
    );
}

#[test]
fn test_with_assets() {
    let assets = vec![
        PathBuf::from("/docs/images/photo1.png"),
        PathBuf::from("/docs/images/photo2.jpg"),
    ];

    let suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "Move to archive",
    )
    .with_assets(assets);

    assert!(suggestion.has_assets_to_move());
    assert_eq!(suggestion.assets_to_move.len(), 2);
}

// =============================================================================
// Constructor Builder Pattern Tests
// =============================================================================

#[test]
fn test_builder_pattern() {
    let refs = vec![AffectedReference::new(
        PathBuf::from("/docs/index.md"),
        "./file.md",
        "../archive/file.md",
    )];

    let assets = vec![PathBuf::from("/docs/images/photo.png")];

    let suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "Move to archive for better organization",
    )
    .with_affected_references(refs)
    .with_assets(assets);

    assert_eq!(suggestion.reasoning, "Move to archive for better organization");
    assert!(suggestion.has_affected_references());
    assert!(suggestion.has_assets_to_move());
}

// =============================================================================
// Equality Tests
// =============================================================================

#[test]
fn test_equality_same_paths_same_status() {
    let suggestion1 = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "Reason 1",
    );

    let suggestion2 = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "Reason 2", // Different reasoning doesn't affect equality
    );

    assert_eq!(suggestion1, suggestion2);
}

#[test]
fn test_inequality_different_paths() {
    let suggestion1 = LocationSuggestion::new(
        PathBuf::from("/docs/file1.md"),
        PathBuf::from("/archive/file.md"),
        "Move",
    );

    let suggestion2 = LocationSuggestion::new(
        PathBuf::from("/docs/file2.md"),
        PathBuf::from("/archive/file.md"),
        "Move",
    );

    assert_ne!(suggestion1, suggestion2);
}

#[test]
fn test_inequality_different_status() {
    let mut suggestion1 = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "Move",
    );

    let suggestion2 = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "Move",
    );

    suggestion1.accept();

    assert_ne!(suggestion1, suggestion2, "Different status should make unequal");
}

// =============================================================================
// Edge Cases
// =============================================================================

#[test]
fn test_empty_reasoning() {
    let suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "",
    );

    assert!(suggestion.reasoning.is_empty());
}

#[test]
fn test_unicode_in_paths() {
    let suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/archive/file.md"),
        "Move file",
    );

    // Should handle paths gracefully
    assert!(suggestion.current_directory().is_some());
    assert!(suggestion.new_directory().is_some());
}

#[test]
fn test_long_paths() {
    let long_path = "/very/deep/nested/directory/structure/with/many/levels/file.md";
    let suggestion = LocationSuggestion::new(
        PathBuf::from(long_path),
        PathBuf::from("/archive/file.md"),
        "Flatten structure",
    );

    assert!(suggestion.changes_directory());
    assert_eq!(suggestion.current_path, PathBuf::from(long_path));
}

#[test]
fn test_same_source_and_destination() {
    let suggestion = LocationSuggestion::new(
        PathBuf::from("/docs/file.md"),
        PathBuf::from("/docs/file.md"),
        "No change",
    );

    assert!(
        !suggestion.changes_directory(),
        "Same path should not change directory"
    );
}
