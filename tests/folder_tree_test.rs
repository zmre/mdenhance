//! Unit tests for generate_folder_tree() in file_scanner.rs.
//!
//! Tests verify:
//! - Depth limiting behavior
//! - Hidden folder filtering
//! - Empty directory handling
//! - Alphabetical sorting

use mdenhance::services::generate_folder_tree;
use std::fs;
use tempfile::TempDir;

/// Helper to create a temporary test directory.
fn create_temp_dir() -> TempDir {
    TempDir::with_prefix("test_folder_tree_").expect("Failed to create temp dir")
}

// =============================================================================
// Depth Limiting Tests
// =============================================================================

#[test]
fn test_depth_limiting_max_depth_0() {
    let dir = create_temp_dir();

    // Create nested structure
    fs::create_dir_all(dir.path().join("level1/level2/level3")).unwrap();

    // With max_depth 0, should only show top-level (level1)
    let tree = generate_folder_tree(dir.path(), 0);

    assert!(tree.contains("level1/"), "Should contain level1");
    assert!(!tree.contains("level2"), "Should NOT contain level2 at depth 0");
    assert!(!tree.contains("level3"), "Should NOT contain level3 at depth 0");
}

#[test]
fn test_depth_limiting_max_depth_1() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("level1/level2/level3/level4")).unwrap();

    // With max_depth 1, should show level1 and level2
    let tree = generate_folder_tree(dir.path(), 1);

    assert!(tree.contains("level1/"), "Should contain level1");
    assert!(tree.contains("level2/"), "Should contain level2 at depth 1");
    assert!(!tree.contains("level3"), "Should NOT contain level3 at depth 1");
    assert!(!tree.contains("level4"), "Should NOT contain level4 at depth 1");
}

#[test]
fn test_depth_limiting_max_depth_2() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("a/b/c/d/e")).unwrap();

    // With max_depth 2, should show a, b, and c
    let tree = generate_folder_tree(dir.path(), 2);

    assert!(tree.contains("a/"), "Should contain a");
    assert!(tree.contains("b/"), "Should contain b");
    assert!(tree.contains("c/"), "Should contain c");
    assert!(!tree.contains("d/"), "Should NOT contain d at depth 2");
    assert!(!tree.contains("e/"), "Should NOT contain e at depth 2");
}

#[test]
fn test_depth_limiting_very_deep_structure() {
    let dir = create_temp_dir();

    // Create a 10-level deep structure
    let mut path = dir.path().to_path_buf();
    for i in 0..10 {
        path = path.join(format!("level{}", i));
    }
    fs::create_dir_all(&path).unwrap();

    // With max_depth 3, should stop at level 3
    let tree = generate_folder_tree(dir.path(), 3);

    assert!(tree.contains("level0/"));
    assert!(tree.contains("level1/"));
    assert!(tree.contains("level2/"));
    assert!(tree.contains("level3/"));
    assert!(!tree.contains("level4"));
    assert!(!tree.contains("level5"));
}

#[test]
fn test_depth_limiting_wide_structure() {
    let dir = create_temp_dir();

    // Create a wide structure at depth 1
    fs::create_dir_all(dir.path().join("a/a1")).unwrap();
    fs::create_dir_all(dir.path().join("b/b1")).unwrap();
    fs::create_dir_all(dir.path().join("c/c1")).unwrap();

    // With max_depth 1, should show a, b, c and a1, b1, c1
    let tree = generate_folder_tree(dir.path(), 1);

    assert!(tree.contains("a/"));
    assert!(tree.contains("b/"));
    assert!(tree.contains("c/"));
    assert!(tree.contains("a1/"));
    assert!(tree.contains("b1/"));
    assert!(tree.contains("c1/"));
}

// =============================================================================
// Hidden Folder Filtering Tests
// =============================================================================

#[test]
fn test_hidden_folder_filtering_basic() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("visible")).unwrap();
    fs::create_dir_all(dir.path().join(".hidden")).unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    assert!(tree.contains("visible/"), "Should contain visible folder");
    assert!(!tree.contains(".hidden"), "Should NOT contain .hidden folder");
}

#[test]
fn test_hidden_folder_filtering_multiple_hidden() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("docs")).unwrap();
    fs::create_dir_all(dir.path().join(".git")).unwrap();
    fs::create_dir_all(dir.path().join(".config")).unwrap();
    fs::create_dir_all(dir.path().join(".cache")).unwrap();
    fs::create_dir_all(dir.path().join("images")).unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    assert!(tree.contains("docs/"));
    assert!(tree.contains("images/"));
    assert!(!tree.contains(".git"));
    assert!(!tree.contains(".config"));
    assert!(!tree.contains(".cache"));
}

#[test]
fn test_hidden_folder_filtering_nested() {
    let dir = create_temp_dir();

    // Hidden folder inside a visible folder
    fs::create_dir_all(dir.path().join("docs/.hidden_inside")).unwrap();
    fs::create_dir_all(dir.path().join("docs/visible_subdir")).unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    assert!(tree.contains("docs/"));
    assert!(tree.contains("visible_subdir/"));
    assert!(
        !tree.contains(".hidden_inside"),
        "Should filter hidden folders at any depth"
    );
}

#[test]
fn test_hidden_folder_filtering_children_of_hidden_not_shown() {
    let dir = create_temp_dir();

    // Create children inside a hidden folder - they should not appear
    fs::create_dir_all(dir.path().join(".hidden/child1/child2")).unwrap();
    fs::create_dir_all(dir.path().join("visible")).unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    assert!(tree.contains("visible/"));
    assert!(!tree.contains(".hidden"));
    assert!(!tree.contains("child1"), "Children of hidden folders should not appear");
    assert!(!tree.contains("child2"), "Grandchildren of hidden folders should not appear");
}

#[test]
fn test_hidden_folder_only_dot_prefix() {
    let dir = create_temp_dir();

    // Folders that contain dots but don't start with dot
    fs::create_dir_all(dir.path().join("file.backup")).unwrap();
    fs::create_dir_all(dir.path().join("version.2.0")).unwrap();
    fs::create_dir_all(dir.path().join(".actual_hidden")).unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    assert!(tree.contains("file.backup/"), "Folders with dots in name should be visible");
    assert!(tree.contains("version.2.0/"), "Folders with dots in name should be visible");
    assert!(!tree.contains(".actual_hidden"), "Only folders starting with . should be hidden");
}

// =============================================================================
// Empty Directory Handling Tests
// =============================================================================

#[test]
fn test_empty_directory_returns_empty_string() {
    let dir = create_temp_dir();
    // Directory exists but has no subdirectories

    let tree = generate_folder_tree(dir.path(), 10);

    assert!(tree.is_empty(), "Empty directory should return empty string");
}

#[test]
fn test_directory_with_only_files() {
    let dir = create_temp_dir();

    // Create files but no directories
    fs::write(dir.path().join("file1.md"), "content").unwrap();
    fs::write(dir.path().join("file2.txt"), "content").unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    // Should be empty since there are no subdirectories
    assert!(
        tree.is_empty(),
        "Directory with only files should return empty string"
    );
}

#[test]
fn test_directory_with_only_hidden_folders() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join(".git")).unwrap();
    fs::create_dir_all(dir.path().join(".config")).unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    // All folders are hidden, so output should be empty
    assert!(
        tree.is_empty(),
        "Directory with only hidden folders should return empty string"
    );
}

#[test]
fn test_nonexistent_directory() {
    let nonexistent = std::path::PathBuf::from("/nonexistent/path/that/does/not/exist");

    let tree = generate_folder_tree(&nonexistent, 10);

    assert!(tree.is_empty(), "Nonexistent directory should return empty string");
}

#[test]
fn test_empty_subdirectory() {
    let dir = create_temp_dir();

    // Create parent with an empty child
    fs::create_dir_all(dir.path().join("parent/empty_child")).unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    // Both directories should appear even though empty_child has no children
    assert!(tree.contains("parent/"));
    assert!(tree.contains("empty_child/"));
}

// =============================================================================
// Alphabetical Sorting Tests
// =============================================================================

#[test]
fn test_alphabetical_sorting_basic() {
    let dir = create_temp_dir();

    // Create in non-alphabetical order
    fs::create_dir_all(dir.path().join("zebra")).unwrap();
    fs::create_dir_all(dir.path().join("apple")).unwrap();
    fs::create_dir_all(dir.path().join("mango")).unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    let apple_pos = tree.find("apple/").expect("apple should exist");
    let mango_pos = tree.find("mango/").expect("mango should exist");
    let zebra_pos = tree.find("zebra/").expect("zebra should exist");

    assert!(apple_pos < mango_pos, "apple should come before mango");
    assert!(mango_pos < zebra_pos, "mango should come before zebra");
}

#[test]
fn test_alphabetical_sorting_numbers() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("10_folder")).unwrap();
    fs::create_dir_all(dir.path().join("2_folder")).unwrap();
    fs::create_dir_all(dir.path().join("1_folder")).unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    // All folders should be present in sorted order (exact order may vary by platform)
    assert!(tree.contains("1_folder/"), "Should contain 1_folder");
    assert!(tree.contains("2_folder/"), "Should contain 2_folder");
    assert!(tree.contains("10_folder/"), "Should contain 10_folder");

    // 1 should always come before 2 in any reasonable sort
    let pos_1 = tree.find("1_folder/").unwrap();
    let pos_2 = tree.find("2_folder/").unwrap();
    assert!(pos_1 < pos_2, "1_folder should come before 2_folder");
}

#[test]
fn test_alphabetical_sorting_case_sensitivity() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("Alpha")).unwrap();
    fs::create_dir_all(dir.path().join("beta")).unwrap();
    fs::create_dir_all(dir.path().join("GAMMA")).unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    // All folders should be present
    assert!(tree.contains("Alpha/"));
    assert!(tree.contains("beta/"));
    assert!(tree.contains("GAMMA/"));
}

#[test]
fn test_alphabetical_sorting_nested() {
    let dir = create_temp_dir();

    // Create nested structure
    fs::create_dir_all(dir.path().join("a/z")).unwrap();
    fs::create_dir_all(dir.path().join("a/m")).unwrap();
    fs::create_dir_all(dir.path().join("a/a")).unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    // Within the 'a' folder, subfolders should be alphabetically sorted
    let lines: Vec<&str> = tree.lines().collect();

    // Find indices of nested items
    let a_a_idx = lines.iter().position(|l| l.contains("a/")).unwrap();
    let m_idx = lines.iter().position(|l| l.contains("m/")).unwrap();
    let z_idx = lines.iter().position(|l| l.contains("z/")).unwrap();

    // a/ should be first (at depth 0), then its children a, m, z at depth 1
    assert!(a_a_idx < m_idx, "a should come before m in nested folders");
    assert!(m_idx < z_idx, "m should come before z in nested folders");
}

// =============================================================================
// Indentation Tests
// =============================================================================

#[test]
fn test_indentation_depth_0() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("folder")).unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    // Depth 0 folders should have no leading spaces
    assert!(tree.starts_with("folder/"), "Depth 0 should have no indentation");
}

#[test]
fn test_indentation_depth_1() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("parent/child")).unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    // parent should have no indentation
    assert!(tree.contains("\nparent/") || tree.starts_with("parent/"));
    // child should have 2 spaces indentation
    assert!(tree.contains("  child/"), "Depth 1 should have 2 spaces indentation");
}

#[test]
fn test_indentation_depth_2() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("a/b/c")).unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    // Verify increasing indentation
    assert!(tree.contains("a/\n"), "a/ at depth 0");
    assert!(tree.contains("  b/\n"), "b/ at depth 1 with 2 spaces");
    assert!(tree.contains("    c/\n"), "c/ at depth 2 with 4 spaces");
}

// =============================================================================
// Edge Cases
// =============================================================================

#[test]
fn test_special_characters_in_folder_names() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("folder with spaces")).unwrap();
    fs::create_dir_all(dir.path().join("folder-with-dashes")).unwrap();
    fs::create_dir_all(dir.path().join("folder_with_underscores")).unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    assert!(tree.contains("folder with spaces/"));
    assert!(tree.contains("folder-with-dashes/"));
    assert!(tree.contains("folder_with_underscores/"));
}

#[test]
fn test_unicode_folder_names() {
    let dir = create_temp_dir();

    // Note: This test may fail on some systems that don't support unicode filenames
    if fs::create_dir_all(dir.path().join("folder_emoji")).is_ok() {
        let tree = generate_folder_tree(dir.path(), 10);
        assert!(tree.contains("folder_emoji/"));
    }
}

#[test]
fn test_trailing_slash_format() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("folder")).unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    // All folders should end with /
    assert!(tree.contains("folder/"), "Folders should have trailing slash");
    assert!(!tree.contains("folder\n"), "Folder without slash should not appear");
}

#[test]
fn test_newline_format() {
    let dir = create_temp_dir();

    fs::create_dir_all(dir.path().join("a")).unwrap();
    fs::create_dir_all(dir.path().join("b")).unwrap();

    let tree = generate_folder_tree(dir.path(), 10);

    // Each folder should be on its own line
    let lines: Vec<&str> = tree.lines().collect();
    assert_eq!(lines.len(), 2, "Should have exactly 2 lines for 2 folders");
    assert!(lines[0].ends_with('/'));
    assert!(lines[1].ends_with('/'));
}
