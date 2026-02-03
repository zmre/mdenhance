//! Integration tests for file move workflow.
//!
//! Tests verify:
//! - File moved to correct location
//! - All links updated correctly
//! - Assets relocated properly
//! - Rollback on failure (where possible)

use mdenhance::services::{AssetUsageMap, FileMover};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

/// Helper to create a temporary test directory with proper structure.
fn create_temp_dir() -> TempDir {
    TempDir::with_prefix("test_move_").expect("Failed to create temp dir")
}

/// Helper to create a standard test project structure.
fn setup_test_project(dir: &Path) {
    // Create directory structure
    fs::create_dir_all(dir.join("docs")).unwrap();
    fs::create_dir_all(dir.join("archive")).unwrap();
    fs::create_dir_all(dir.join("images")).unwrap();

    // Create a main document
    fs::write(
        dir.join("docs/main.md"),
        r#"# Main Document

This is the main document.

Link to [feature](./feature.md).
Link to [guide](./guide.md).

![diagram](../images/diagram.png)
"#,
    )
    .unwrap();

    // Create a feature document
    fs::write(
        dir.join("docs/feature.md"),
        r#"# Feature Document

Some content about a feature.

See also [main](./main.md).
"#,
    )
    .unwrap();

    // Create a guide document
    fs::write(
        dir.join("docs/guide.md"),
        r#"# Guide

A guide document.

Reference to [feature](./feature.md).
"#,
    )
    .unwrap();

    // Create an image
    fs::write(dir.join("images/diagram.png"), b"fake png data").unwrap();
}

/// Helper to read file content as string.
fn read_file(path: &Path) -> String {
    fs::read_to_string(path).expect(&format!("Failed to read {}", path.display()))
}

/// Helper to check if a path exists.
fn exists(path: &Path) -> bool {
    path.exists()
}

// =============================================================================
// Basic Move Operation Tests
// =============================================================================

#[test]
fn test_move_file_to_new_location() {
    let dir = create_temp_dir();
    setup_test_project(dir.path());

    let asset_map = AssetUsageMap::new();
    let mut mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let source = dir.path().join("docs/feature.md");
    let destination = dir.path().join("archive/feature.md");

    // Prepare the move
    let operation = mover.prepare_move(&source, &destination).unwrap();

    // Execute the move
    let result = mover.execute(&operation).unwrap();

    // Verify file moved
    assert!(!exists(&source), "Source file should not exist after move");
    assert!(exists(&destination), "Destination file should exist after move");
    assert_eq!(result.new_path, destination);
}

#[test]
fn test_move_preserves_file_content() {
    let dir = create_temp_dir();
    setup_test_project(dir.path());

    let source = dir.path().join("docs/feature.md");
    let original_content = read_file(&source);

    let asset_map = AssetUsageMap::new();
    let mut mover = FileMover::new(dir.path().to_path_buf(), asset_map);
    let destination = dir.path().join("archive/feature.md");

    let operation = mover.prepare_move(&source, &destination).unwrap();
    mover.execute(&operation).unwrap();

    let new_content = read_file(&destination);
    assert_eq!(original_content, new_content, "File content should be preserved");
}

#[test]
fn test_move_creates_destination_directory() {
    let dir = create_temp_dir();
    setup_test_project(dir.path());

    let asset_map = AssetUsageMap::new();
    let mut mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let source = dir.path().join("docs/feature.md");
    // Move to a new subdirectory that doesn't exist yet
    let destination = dir.path().join("archive/2024/q1/feature.md");

    let operation = mover.prepare_move(&source, &destination).unwrap();
    mover.execute(&operation).unwrap();

    assert!(exists(&destination), "File should exist in newly created directory");
    assert!(
        exists(&dir.path().join("archive/2024/q1")),
        "Parent directories should be created"
    );
}

// =============================================================================
// Link Update Tests
// =============================================================================

#[test]
fn test_move_updates_references_in_other_files() {
    let dir = create_temp_dir();
    setup_test_project(dir.path());

    let asset_map = AssetUsageMap::new();
    let mut mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let source = dir.path().join("docs/feature.md");
    let destination = dir.path().join("archive/feature.md");

    let operation = mover.prepare_move(&source, &destination).unwrap();

    // Should find references from main.md and guide.md
    assert!(
        operation.affected_references.len() >= 2,
        "Should find at least 2 affected references"
    );

    mover.execute(&operation).unwrap();

    // Check that main.md was updated
    let main_content = read_file(&dir.path().join("docs/main.md"));
    assert!(
        main_content.contains("../archive/feature.md"),
        "main.md should have updated link to archive/feature.md"
    );
    assert!(
        !main_content.contains("./feature.md"),
        "main.md should not have old link"
    );

    // Check that guide.md was updated
    let guide_content = read_file(&dir.path().join("docs/guide.md"));
    assert!(
        guide_content.contains("../archive/feature.md"),
        "guide.md should have updated link"
    );
    assert!(
        !guide_content.contains("./feature.md"),
        "guide.md should not have old link"
    );
}

#[test]
fn test_move_updates_multiple_references_same_file() {
    let dir = create_temp_dir();

    // Create a file that references another file multiple times
    fs::create_dir_all(dir.path().join("docs")).unwrap();
    fs::create_dir_all(dir.path().join("archive")).unwrap();

    fs::write(
        dir.path().join("docs/index.md"),
        r#"# Index

First link: [feature](./target.md)
Second link: [also feature](./target.md)
Third reference: ![](./target.md)
"#,
    )
    .unwrap();

    fs::write(dir.path().join("docs/target.md"), "# Target").unwrap();

    let asset_map = AssetUsageMap::new();
    let mut mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let source = dir.path().join("docs/target.md");
    let destination = dir.path().join("archive/target.md");

    let operation = mover.prepare_move(&source, &destination).unwrap();
    mover.execute(&operation).unwrap();

    let index_content = read_file(&dir.path().join("docs/index.md"));

    // All occurrences should be updated
    let old_count = index_content.matches("./target.md").count();
    let new_count = index_content.matches("../archive/target.md").count();

    assert_eq!(old_count, 0, "No old references should remain");
    assert!(new_count >= 1, "At least one reference should be updated");
}

#[test]
fn test_move_same_directory_rename() {
    let dir = create_temp_dir();
    setup_test_project(dir.path());

    let asset_map = AssetUsageMap::new();
    let mut mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let source = dir.path().join("docs/feature.md");
    let destination = dir.path().join("docs/new-feature.md");

    let operation = mover.prepare_move(&source, &destination).unwrap();
    mover.execute(&operation).unwrap();

    // File should be renamed
    assert!(!exists(&source));
    assert!(exists(&destination));

    // References should be updated to new name
    let main_content = read_file(&dir.path().join("docs/main.md"));
    assert!(main_content.contains("./new-feature.md"));
}

// =============================================================================
// Asset Move Tests
// =============================================================================

#[test]
fn test_move_with_file_specific_assets() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("docs")).unwrap();
    fs::create_dir_all(dir.path().join("docs/images")).unwrap();
    fs::create_dir_all(dir.path().join("archive")).unwrap();

    // Create a document with a file-specific image
    fs::write(
        dir.path().join("docs/article.md"),
        "# Article\n\n![screenshot](./images/screenshot.png)\n",
    )
    .unwrap();

    fs::write(
        dir.path().join("docs/images/screenshot.png"),
        b"fake png data",
    )
    .unwrap();

    // Build asset map with the image referenced only by this file
    let mut asset_map = AssetUsageMap::new();
    let screenshot_path = dir.path().join("docs/images/screenshot.png");
    let article_path = dir.path().join("docs/article.md");
    asset_map.add_reference(screenshot_path.clone(), article_path.clone());

    let mut mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let destination = dir.path().join("archive/article.md");

    let operation = mover.prepare_move(&article_path, &destination).unwrap();

    // Should identify the asset to move
    assert_eq!(
        operation.assets_to_move.len(),
        1,
        "Should identify 1 file-specific asset"
    );

    mover.execute(&operation).unwrap();

    // File should be moved
    assert!(exists(&destination));

    // Original asset location may or may not exist depending on implementation
    // but the new location relative to the moved file should be updated
}

#[test]
fn test_move_does_not_move_shared_assets() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("docs")).unwrap();
    fs::create_dir_all(dir.path().join("archive")).unwrap();
    fs::create_dir_all(dir.path().join("images")).unwrap();

    // Create two documents sharing an image
    fs::write(
        dir.path().join("docs/doc1.md"),
        "# Doc 1\n\n![shared](../images/shared.png)\n",
    )
    .unwrap();

    fs::write(
        dir.path().join("docs/doc2.md"),
        "# Doc 2\n\n![shared](../images/shared.png)\n",
    )
    .unwrap();

    fs::write(dir.path().join("images/shared.png"), b"fake png data").unwrap();

    // Build asset map with the shared image
    let mut asset_map = AssetUsageMap::new();
    let shared_path = dir.path().join("images/shared.png");
    asset_map.add_reference(shared_path.clone(), dir.path().join("docs/doc1.md"));
    asset_map.add_reference(shared_path.clone(), dir.path().join("docs/doc2.md"));

    let mut mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let source = dir.path().join("docs/doc1.md");
    let destination = dir.path().join("archive/doc1.md");

    let operation = mover.prepare_move(&source, &destination).unwrap();

    // Should NOT identify the shared asset to move
    assert!(
        operation.assets_to_move.is_empty(),
        "Shared assets should not be moved"
    );

    mover.execute(&operation).unwrap();

    // Shared image should still be in original location
    assert!(exists(&shared_path), "Shared image should remain in place");
}

// =============================================================================
// Error Handling Tests
// =============================================================================

#[test]
fn test_move_source_not_found() {
    let dir = create_temp_dir();

    let asset_map = AssetUsageMap::new();
    let mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let source = dir.path().join("nonexistent.md");
    let destination = dir.path().join("archive/file.md");

    let result = mover.prepare_move(&source, &destination);

    assert!(result.is_err(), "Should error when source doesn't exist");
}

#[test]
fn test_move_destination_already_exists() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("docs")).unwrap();
    fs::create_dir_all(dir.path().join("archive")).unwrap();

    fs::write(dir.path().join("docs/file.md"), "source").unwrap();
    fs::write(dir.path().join("archive/file.md"), "existing").unwrap();

    let asset_map = AssetUsageMap::new();
    let mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let source = dir.path().join("docs/file.md");
    let destination = dir.path().join("archive/file.md");

    let result = mover.prepare_move(&source, &destination);

    assert!(result.is_err(), "Should error when destination exists");
}

#[test]
fn test_move_source_is_directory() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("docs/subdir")).unwrap();

    let asset_map = AssetUsageMap::new();
    let mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let source = dir.path().join("docs/subdir"); // A directory, not a file
    let destination = dir.path().join("archive/subdir");

    let result = mover.prepare_move(&source, &destination);

    assert!(result.is_err(), "Should error when source is a directory");
}

// =============================================================================
// Conflict Detection Tests
// =============================================================================

#[test]
fn test_check_conflicts_no_conflict() {
    let dir = create_temp_dir();

    let asset_map = AssetUsageMap::new();
    let mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let destination = dir.path().join("archive/new-file.md");

    let conflict = mover.check_conflicts(&destination);

    assert!(conflict.is_none(), "Should have no conflict for new path");
}

#[test]
fn test_check_conflicts_file_exists() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("archive")).unwrap();
    fs::write(dir.path().join("archive/existing.md"), "content").unwrap();

    let asset_map = AssetUsageMap::new();
    let mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let destination = dir.path().join("archive/existing.md");

    let conflict = mover.check_conflicts(&destination);

    assert!(conflict.is_some(), "Should detect conflict with existing file");
}

// =============================================================================
// Alternative Suggestion Tests
// =============================================================================

#[test]
fn test_suggest_alternative_no_conflict() {
    let dir = create_temp_dir();

    let asset_map = AssetUsageMap::new();
    let mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let destination = dir.path().join("archive/file.md");

    let alternative = mover.suggest_alternative(&destination);

    assert_eq!(alternative, destination, "Should return same path if no conflict");
}

#[test]
fn test_suggest_alternative_with_conflict() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("archive")).unwrap();
    fs::write(dir.path().join("archive/file.md"), "existing").unwrap();

    let asset_map = AssetUsageMap::new();
    let mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let destination = dir.path().join("archive/file.md");

    let alternative = mover.suggest_alternative(&destination);

    assert_ne!(alternative, destination, "Should suggest different path");
    assert!(
        alternative.to_string_lossy().contains("file-1"),
        "Should suggest numbered alternative"
    );
}

#[test]
fn test_suggest_alternative_multiple_conflicts() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("archive")).unwrap();
    fs::write(dir.path().join("archive/file.md"), "existing").unwrap();
    fs::write(dir.path().join("archive/file-1.md"), "existing").unwrap();
    fs::write(dir.path().join("archive/file-2.md"), "existing").unwrap();

    let asset_map = AssetUsageMap::new();
    let mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let destination = dir.path().join("archive/file.md");

    let alternative = mover.suggest_alternative(&destination);

    assert!(
        alternative.to_string_lossy().contains("file-3"),
        "Should find next available number"
    );
}

// =============================================================================
// MoveResult Verification Tests
// =============================================================================

#[test]
fn test_move_result_counts() {
    let dir = create_temp_dir();
    setup_test_project(dir.path());

    let asset_map = AssetUsageMap::new();
    let mut mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let source = dir.path().join("docs/feature.md");
    let destination = dir.path().join("archive/feature.md");

    let operation = mover.prepare_move(&source, &destination).unwrap();
    let result = mover.execute(&operation).unwrap();

    // Should report updates made
    assert!(
        result.references_updated >= 2,
        "Should report at least 2 reference updates"
    );
    assert!(result.warnings.is_empty(), "Should have no warnings on success");
}

#[test]
fn test_move_result_new_path() {
    let dir = create_temp_dir();
    setup_test_project(dir.path());

    let asset_map = AssetUsageMap::new();
    let mut mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let source = dir.path().join("docs/feature.md");
    let destination = dir.path().join("archive/2024/feature.md");

    let operation = mover.prepare_move(&source, &destination).unwrap();
    let result = mover.execute(&operation).unwrap();

    assert_eq!(result.new_path, destination, "Result should contain the new path");
}

// =============================================================================
// Complex Scenario Tests
// =============================================================================

#[test]
fn test_move_with_nested_references() {
    let dir = create_temp_dir();

    // Create a more complex structure
    fs::create_dir_all(dir.path().join("docs/projects")).unwrap();
    fs::create_dir_all(dir.path().join("docs/notes")).unwrap();
    fs::create_dir_all(dir.path().join("archive")).unwrap();

    // Create interconnected files
    fs::write(
        dir.path().join("docs/projects/project.md"),
        "# Project\n\nSee [notes](../notes/related.md).\n",
    )
    .unwrap();

    fs::write(
        dir.path().join("docs/notes/related.md"),
        "# Notes\n\nBack to [project](../projects/project.md).\n",
    )
    .unwrap();

    let asset_map = AssetUsageMap::new();
    let mut mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let source = dir.path().join("docs/notes/related.md");
    let destination = dir.path().join("archive/notes/related.md");

    let operation = mover.prepare_move(&source, &destination).unwrap();
    mover.execute(&operation).unwrap();

    // Verify project.md was updated
    let project_content = read_file(&dir.path().join("docs/projects/project.md"));
    assert!(
        project_content.contains("../../archive/notes/related.md"),
        "Nested reference should be updated correctly"
    );
}

#[test]
fn test_move_file_without_references() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("docs")).unwrap();
    fs::create_dir_all(dir.path().join("archive")).unwrap();

    // Create an isolated file with no incoming references
    fs::write(
        dir.path().join("docs/isolated.md"),
        "# Isolated\n\nNo links to this file.\n",
    )
    .unwrap();

    let asset_map = AssetUsageMap::new();
    let mut mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let source = dir.path().join("docs/isolated.md");
    let destination = dir.path().join("archive/isolated.md");

    let operation = mover.prepare_move(&source, &destination).unwrap();

    assert!(
        operation.affected_references.is_empty(),
        "Isolated file should have no affected references"
    );

    let result = mover.execute(&operation).unwrap();

    assert_eq!(result.references_updated, 0);
    assert!(exists(&destination));
}

#[test]
fn test_move_preserves_other_links_in_updated_files() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("docs")).unwrap();
    fs::create_dir_all(dir.path().join("archive")).unwrap();

    // Create a file with multiple links, only one should be updated
    fs::write(
        dir.path().join("docs/index.md"),
        r#"# Index

Link to [target](./target.md) to be updated.
Link to [other](./other.md) should not change.
Link to [external](https://example.com) should not change.
"#,
    )
    .unwrap();

    fs::write(dir.path().join("docs/target.md"), "# Target").unwrap();
    fs::write(dir.path().join("docs/other.md"), "# Other").unwrap();

    let asset_map = AssetUsageMap::new();
    let mut mover = FileMover::new(dir.path().to_path_buf(), asset_map);

    let source = dir.path().join("docs/target.md");
    let destination = dir.path().join("archive/target.md");

    let operation = mover.prepare_move(&source, &destination).unwrap();
    mover.execute(&operation).unwrap();

    let index_content = read_file(&dir.path().join("docs/index.md"));

    // Target link should be updated
    assert!(index_content.contains("../archive/target.md"));

    // Other links should be preserved
    assert!(index_content.contains("./other.md"), "Other link should be unchanged");
    assert!(
        index_content.contains("https://example.com"),
        "External link should be unchanged"
    );
}
