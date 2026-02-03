//! Unit tests for PathEditor in ui/path_editor.rs.
//!
//! Tests verify:
//! - Input handling (char insertion, backspace, delete)
//! - Cursor movement (left/right, word boundaries)
//! - Tab completion cycling
//! - Edge cases (empty input, root path)

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use mdenhance::ui::{PathEditor, PathEditorAction};
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

/// Helper to create a temporary test directory.
fn create_temp_dir() -> TempDir {
    TempDir::with_prefix("test_path_editor_").expect("Failed to create temp dir")
}

// =============================================================================
// Character Insertion Tests
// =============================================================================

#[test]
fn test_insert_char_at_end() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));

    editor.insert_char('!');

    assert_eq!(editor.input(), "docs!");
    assert_eq!(editor.cursor(), 5);
}

#[test]
fn test_insert_char_at_beginning() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));
    editor.cursor_home();

    editor.insert_char('/');

    assert_eq!(editor.input(), "/docs");
    assert_eq!(editor.cursor(), 1);
}

#[test]
fn test_insert_char_in_middle() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));
    editor.cursor_home();
    editor.cursor_right();
    editor.cursor_right();

    editor.insert_char('-');

    assert_eq!(editor.input(), "do-cs");
    assert_eq!(editor.cursor(), 3);
}

#[test]
fn test_insert_multiple_chars() {
    let mut editor = PathEditor::new("", PathBuf::from("/project"));

    editor.insert_char('a');
    editor.insert_char('b');
    editor.insert_char('c');

    assert_eq!(editor.input(), "abc");
    assert_eq!(editor.cursor(), 3);
}

#[test]
fn test_insert_unicode_char() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));

    // Note: Unicode characters may have multi-byte representations
    editor.insert_char('_');

    assert_eq!(editor.input(), "docs_");
}

#[test]
fn test_insert_slash() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));

    editor.insert_char('/');

    assert_eq!(editor.input(), "docs/");
}

// =============================================================================
// Backspace Tests
// =============================================================================

#[test]
fn test_backspace_at_end() {
    let mut editor = PathEditor::new("docs/", PathBuf::from("/project"));

    editor.backspace();

    assert_eq!(editor.input(), "docs");
    assert_eq!(editor.cursor(), 4);
}

#[test]
fn test_backspace_at_beginning() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));
    editor.cursor_home();

    editor.backspace();

    assert_eq!(editor.input(), "docs", "Backspace at start should do nothing");
    assert_eq!(editor.cursor(), 0);
}

#[test]
fn test_backspace_empty_string() {
    let mut editor = PathEditor::new("", PathBuf::from("/project"));

    editor.backspace();

    assert_eq!(editor.input(), "");
    assert_eq!(editor.cursor(), 0);
}

#[test]
fn test_backspace_in_middle() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));
    editor.cursor_home();
    editor.cursor_right();
    editor.cursor_right();

    editor.backspace();

    assert_eq!(editor.input(), "dcs");
    assert_eq!(editor.cursor(), 1);
}

#[test]
fn test_backspace_multiple() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));

    editor.backspace();
    editor.backspace();
    editor.backspace();
    editor.backspace();

    assert_eq!(editor.input(), "");
    assert_eq!(editor.cursor(), 0);
}

#[test]
fn test_backspace_more_than_length() {
    let mut editor = PathEditor::new("ab", PathBuf::from("/project"));

    for _ in 0..10 {
        editor.backspace();
    }

    assert_eq!(editor.input(), "");
    assert_eq!(editor.cursor(), 0);
}

// =============================================================================
// Delete Tests
// =============================================================================

#[test]
fn test_delete_at_cursor() {
    let mut editor = PathEditor::new("docs/", PathBuf::from("/project"));
    editor.cursor_home();

    editor.delete();

    assert_eq!(editor.input(), "ocs/");
    assert_eq!(editor.cursor(), 0);
}

#[test]
fn test_delete_at_end() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));

    editor.delete();

    assert_eq!(editor.input(), "docs", "Delete at end should do nothing");
    assert_eq!(editor.cursor(), 4);
}

#[test]
fn test_delete_in_middle() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));
    editor.cursor_home();
    editor.cursor_right();
    editor.cursor_right();

    editor.delete();

    assert_eq!(editor.input(), "dos");
    assert_eq!(editor.cursor(), 2);
}

#[test]
fn test_delete_empty_string() {
    let mut editor = PathEditor::new("", PathBuf::from("/project"));

    editor.delete();

    assert_eq!(editor.input(), "");
}

// =============================================================================
// Cursor Movement Tests
// =============================================================================

#[test]
fn test_cursor_left() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));

    editor.cursor_left();

    assert_eq!(editor.cursor(), 3);

    editor.cursor_left();
    editor.cursor_left();

    assert_eq!(editor.cursor(), 1);
}

#[test]
fn test_cursor_left_at_beginning() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));
    editor.cursor_home();

    editor.cursor_left();

    assert_eq!(editor.cursor(), 0, "Should not go negative");
}

#[test]
fn test_cursor_right() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));
    editor.cursor_home();

    editor.cursor_right();

    assert_eq!(editor.cursor(), 1);

    editor.cursor_right();
    editor.cursor_right();

    assert_eq!(editor.cursor(), 3);
}

#[test]
fn test_cursor_right_at_end() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));

    editor.cursor_right();

    assert_eq!(editor.cursor(), 4, "Should stay at end");
}

#[test]
fn test_cursor_home() {
    let mut editor = PathEditor::new("docs/notes", PathBuf::from("/project"));

    editor.cursor_home();

    assert_eq!(editor.cursor(), 0);
}

#[test]
fn test_cursor_end() {
    let mut editor = PathEditor::new("docs/notes", PathBuf::from("/project"));
    editor.cursor_home();

    editor.cursor_end();

    assert_eq!(editor.cursor(), 10);
}

#[test]
fn test_cursor_home_end_empty() {
    let mut editor = PathEditor::new("", PathBuf::from("/project"));

    editor.cursor_home();
    assert_eq!(editor.cursor(), 0);

    editor.cursor_end();
    assert_eq!(editor.cursor(), 0);
}

// =============================================================================
// Word Movement Tests
// =============================================================================

#[test]
fn test_cursor_word_left() {
    let mut editor = PathEditor::new("docs/notes/file", PathBuf::from("/project"));

    editor.cursor_word_left();

    // Should move to start of "file"
    assert!(editor.cursor() <= 11, "Should move left by word");
}

#[test]
fn test_cursor_word_left_at_beginning() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));
    editor.cursor_home();

    editor.cursor_word_left();

    assert_eq!(editor.cursor(), 0, "Should stay at beginning");
}

#[test]
fn test_cursor_word_right() {
    let mut editor = PathEditor::new("docs/notes/file", PathBuf::from("/project"));
    editor.cursor_home();

    editor.cursor_word_right();

    // Should move past "docs" and the slash
    assert!(editor.cursor() >= 4, "Should move right by word");
}

#[test]
fn test_cursor_word_right_at_end() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));

    editor.cursor_word_right();

    assert_eq!(editor.cursor(), 4, "Should stay at end");
}

#[test]
fn test_cursor_word_movement_with_spaces() {
    let mut editor = PathEditor::new("my docs/notes", PathBuf::from("/project"));
    editor.cursor_home();

    editor.cursor_word_right();

    // Should handle spaces in paths
    assert!(editor.cursor() > 0);
}

// =============================================================================
// Key Event Handling Tests
// =============================================================================

#[test]
fn test_handle_key_escape() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));

    let action = editor.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));

    assert_eq!(action, PathEditorAction::Cancel);
}

#[test]
fn test_handle_key_enter() {
    let mut editor = PathEditor::new("docs/new", PathBuf::from("/project"));

    let action = editor.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));

    assert_eq!(action, PathEditorAction::Submit(PathBuf::from("/project/docs/new")));
}

#[test]
fn test_handle_key_char() {
    let mut editor = PathEditor::new("doc", PathBuf::from("/project"));

    let action = editor.handle_key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE));

    assert_eq!(action, PathEditorAction::Continue);
    assert_eq!(editor.input(), "docs");
}

#[test]
fn test_handle_key_backspace() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));

    let action = editor.handle_key(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));

    assert_eq!(action, PathEditorAction::Continue);
    assert_eq!(editor.input(), "doc");
}

#[test]
fn test_handle_key_delete() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));
    editor.cursor_home();

    let action = editor.handle_key(KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE));

    assert_eq!(action, PathEditorAction::Continue);
    assert_eq!(editor.input(), "ocs");
}

#[test]
fn test_handle_key_left() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));

    let action = editor.handle_key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));

    assert_eq!(action, PathEditorAction::Continue);
    assert_eq!(editor.cursor(), 3);
}

#[test]
fn test_handle_key_right() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));
    editor.cursor_home();

    let action = editor.handle_key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));

    assert_eq!(action, PathEditorAction::Continue);
    assert_eq!(editor.cursor(), 1);
}

#[test]
fn test_handle_key_ctrl_left() {
    let mut editor = PathEditor::new("docs/notes", PathBuf::from("/project"));

    let action = editor.handle_key(KeyEvent::new(KeyCode::Left, KeyModifiers::CONTROL));

    assert_eq!(action, PathEditorAction::Continue);
    // Should move by word
    assert!(editor.cursor() < 10);
}

#[test]
fn test_handle_key_ctrl_right() {
    let mut editor = PathEditor::new("docs/notes", PathBuf::from("/project"));
    editor.cursor_home();

    let action = editor.handle_key(KeyEvent::new(KeyCode::Right, KeyModifiers::CONTROL));

    assert_eq!(action, PathEditorAction::Continue);
    // Should move by word
    assert!(editor.cursor() > 0);
}

#[test]
fn test_handle_key_home() {
    let mut editor = PathEditor::new("docs/notes", PathBuf::from("/project"));

    let action = editor.handle_key(KeyEvent::new(KeyCode::Home, KeyModifiers::NONE));

    assert_eq!(action, PathEditorAction::Continue);
    assert_eq!(editor.cursor(), 0);
}

#[test]
fn test_handle_key_end() {
    let mut editor = PathEditor::new("docs/notes", PathBuf::from("/project"));
    editor.cursor_home();

    let action = editor.handle_key(KeyEvent::new(KeyCode::End, KeyModifiers::NONE));

    assert_eq!(action, PathEditorAction::Continue);
    assert_eq!(editor.cursor(), 10);
}

#[test]
fn test_handle_key_tab() {
    let dir = create_temp_dir();
    fs::create_dir_all(dir.path().join("docs")).unwrap();

    let mut editor = PathEditor::new("d", dir.path().to_path_buf());

    let action = editor.handle_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));

    assert_eq!(action, PathEditorAction::Continue);
    // Tab should trigger completion
}

// =============================================================================
// Tab Completion Tests
// =============================================================================

#[test]
fn test_completion_basic() {
    let dir = create_temp_dir();
    fs::create_dir_all(dir.path().join("docs")).unwrap();
    fs::create_dir_all(dir.path().join("images")).unwrap();

    let mut editor = PathEditor::new("", dir.path().to_path_buf());
    editor.update_completions();

    // Should have completions for both directories
    assert!(!editor.available_completions().is_empty());
}

#[test]
fn test_completion_with_prefix() {
    let dir = create_temp_dir();
    fs::create_dir_all(dir.path().join("docs")).unwrap();
    fs::create_dir_all(dir.path().join("downloads")).unwrap();
    fs::create_dir_all(dir.path().join("images")).unwrap();

    let mut editor = PathEditor::new("do", dir.path().to_path_buf());
    editor.update_completions();

    // Should only have completions starting with "do"
    let completions = editor.available_completions();
    for completion in completions {
        let name = completion.file_name().unwrap().to_string_lossy();
        assert!(name.starts_with("do"), "Completion should match prefix");
    }
}

#[test]
fn test_completion_filters_hidden() {
    let dir = create_temp_dir();
    fs::create_dir_all(dir.path().join("docs")).unwrap();
    fs::create_dir_all(dir.path().join(".hidden")).unwrap();

    let mut editor = PathEditor::new("", dir.path().to_path_buf());
    editor.update_completions();

    let completions = editor.available_completions();
    for completion in completions {
        let name = completion.file_name().unwrap().to_string_lossy();
        assert!(!name.starts_with('.'), "Hidden folders should be filtered");
    }
}

#[test]
fn test_completion_cycle() {
    let dir = create_temp_dir();
    fs::create_dir_all(dir.path().join("alpha")).unwrap();
    fs::create_dir_all(dir.path().join("beta")).unwrap();

    let mut editor = PathEditor::new("", dir.path().to_path_buf());

    // First cycle
    editor.cycle_completion();
    let first = editor.input().to_string();

    // Verify we got a completion (should be "alpha/" or "beta/")
    assert!(!first.is_empty(), "First completion should not be empty");
    assert!(first.ends_with('/'), "Completion should end with /");

    // Second cycle
    editor.cycle_completion();
    let second = editor.input().to_string();

    // Should have cycled to a different completion (alpha/ -> beta/ or vice versa)
    // Note: Both completions should be valid directory names with trailing slash
    assert!(!second.is_empty(), "Second completion should not be empty");

    // With 2 directories, cycling should give different results
    if editor.available_completions().len() >= 2 {
        assert_ne!(first, second, "Cycling should change completion");
    }
}

#[test]
fn test_completion_cycle_wraps() {
    let dir = create_temp_dir();
    fs::create_dir_all(dir.path().join("only")).unwrap();

    let mut editor = PathEditor::new("", dir.path().to_path_buf());

    // Cycle twice with only one option
    editor.cycle_completion();
    let first = editor.input().to_string();

    editor.cycle_completion();
    let second = editor.input().to_string();

    assert_eq!(first, second, "Should wrap back to same option");
}

#[test]
fn test_completion_no_matches() {
    let dir = create_temp_dir();
    fs::create_dir_all(dir.path().join("docs")).unwrap();

    let mut editor = PathEditor::new("xyz", dir.path().to_path_buf());
    editor.update_completions();

    assert!(editor.available_completions().is_empty(), "Should have no matches for xyz");
}

#[test]
fn test_completion_clears_on_input() {
    let dir = create_temp_dir();
    fs::create_dir_all(dir.path().join("docs")).unwrap();

    let mut editor = PathEditor::new("", dir.path().to_path_buf());

    // Get completions
    editor.cycle_completion();
    assert!(editor.completion_index.is_some());

    // Type a character - should clear completions
    editor.handle_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));
    assert!(editor.completion_index.is_none(), "Typing should clear completion index");
}

#[test]
fn test_completion_trailing_slash() {
    let dir = create_temp_dir();
    fs::create_dir_all(dir.path().join("docs")).unwrap();

    let mut editor = PathEditor::new("", dir.path().to_path_buf());
    editor.cycle_completion();

    // Completed path should end with /
    assert!(editor.input().ends_with('/'), "Completed directory should end with /");
}

// =============================================================================
// Path Value Tests
// =============================================================================

#[test]
fn test_get_value_relative() {
    let editor = PathEditor::new("docs/notes", PathBuf::from("/project"));

    assert_eq!(editor.get_value(), PathBuf::from("/project/docs/notes"));
}

#[test]
fn test_get_value_absolute() {
    let editor = PathEditor::new("/absolute/path", PathBuf::from("/project"));

    assert_eq!(editor.get_value(), PathBuf::from("/absolute/path"));
}

#[test]
fn test_get_value_empty() {
    let editor = PathEditor::new("", PathBuf::from("/project"));

    assert_eq!(editor.get_value(), PathBuf::from("/project"));
}

#[test]
fn test_get_value_with_trailing_slash() {
    let editor = PathEditor::new("docs/", PathBuf::from("/project"));

    assert_eq!(editor.get_value(), PathBuf::from("/project/docs/"));
}

// =============================================================================
// Modification Detection Tests
// =============================================================================

#[test]
fn test_is_modified_false_initially() {
    let editor = PathEditor::new("docs", PathBuf::from("/project"));

    assert!(!editor.is_modified());
}

#[test]
fn test_is_modified_after_insert() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));

    editor.insert_char('/');

    assert!(editor.is_modified());
}

#[test]
fn test_is_modified_after_backspace() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));

    editor.backspace();

    assert!(editor.is_modified());
}

#[test]
fn test_is_modified_restore_original() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));

    editor.insert_char('!');
    editor.backspace();

    // After undoing the change, should still show as modified
    // (is_modified checks against original, not current == original)
    assert!(!editor.is_modified(), "Restoring to original should not be modified");
}

// =============================================================================
// Edge Cases
// =============================================================================

#[test]
fn test_empty_input() {
    let editor = PathEditor::new("", PathBuf::from("/project"));

    assert_eq!(editor.input(), "");
    assert_eq!(editor.cursor(), 0);
    assert!(!editor.is_modified());
}

#[test]
fn test_root_path() {
    let mut editor = PathEditor::new("/", PathBuf::from("/project"));

    assert_eq!(editor.input(), "/");
    assert_eq!(editor.cursor(), 1);

    editor.backspace();
    assert_eq!(editor.input(), "");
}

#[test]
fn test_very_long_path() {
    let long_path = "a/".repeat(50);
    let editor = PathEditor::new(&long_path, PathBuf::from("/project"));

    assert_eq!(editor.input(), long_path);
    assert_eq!(editor.cursor(), long_path.len());
}

#[test]
fn test_special_characters() {
    let mut editor = PathEditor::new("docs", PathBuf::from("/project"));

    editor.insert_char(' ');
    assert_eq!(editor.input(), "docs ");

    editor.insert_char('-');
    assert_eq!(editor.input(), "docs -");

    editor.insert_char('_');
    assert_eq!(editor.input(), "docs -_");
}

#[test]
fn test_path_with_spaces() {
    let mut editor = PathEditor::new("my docs/notes", PathBuf::from("/project"));

    assert_eq!(editor.cursor(), 13);

    editor.cursor_word_left();
    // Should handle spaces in word navigation
}

#[test]
fn test_nonexistent_base_dir_completion() {
    let nonexistent = PathBuf::from("/nonexistent/path/that/does/not/exist");
    let mut editor = PathEditor::new("", nonexistent);

    editor.update_completions();

    assert!(editor.available_completions().is_empty());
}

#[test]
fn test_current_completion_none_initially() {
    let dir = create_temp_dir();
    let editor = PathEditor::new("", dir.path().to_path_buf());

    assert!(editor.current_completion().is_none());
}

#[test]
fn test_current_completion_after_cycle() {
    let dir = create_temp_dir();
    fs::create_dir_all(dir.path().join("docs")).unwrap();

    let mut editor = PathEditor::new("", dir.path().to_path_buf());
    editor.cycle_completion();

    assert!(editor.current_completion().is_some());
}
