//! Inline path editor with tab completion for folder navigation.
//!
//! This module provides a path editor for specifying custom file destinations
//! with filesystem-aware tab completion for directory names.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use std::fs;
use std::path::PathBuf;

/// Action returned by PathEditor's key handler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathEditorAction {
    /// Continue editing (key was handled).
    Continue,
    /// User pressed Enter, submit the path.
    Submit(PathBuf),
    /// User pressed Esc, cancel editing.
    Cancel,
}

/// Inline path editor with tab completion.
#[derive(Debug, Clone)]
pub struct PathEditor {
    /// Current input text.
    pub input: String,

    /// Cursor position (byte offset).
    pub cursor: usize,

    /// Available completions for current input.
    pub completions: Vec<PathBuf>,

    /// Currently selected completion index (None if no completion active).
    pub completion_index: Option<usize>,

    /// Base directory for relative path resolution.
    pub base_dir: PathBuf,

    /// Original path (for comparison/cancel).
    original: String,
}

impl PathEditor {
    /// Create a new path editor with initial path and base directory.
    pub fn new(initial_path: &str, base_dir: PathBuf) -> Self {
        let cursor = initial_path.len();
        Self {
            input: initial_path.to_string(),
            cursor,
            completions: Vec::new(),
            completion_index: None,
            base_dir,
            original: initial_path.to_string(),
        }
    }

    /// Get the current path value.
    pub fn get_value(&self) -> PathBuf {
        let path = PathBuf::from(&self.input);
        if path.is_absolute() {
            path
        } else {
            self.base_dir.join(path)
        }
    }

    /// Get the current input text.
    pub fn input(&self) -> &str {
        &self.input
    }

    /// Get cursor position.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Check if input has been modified from original.
    pub fn is_modified(&self) -> bool {
        self.input != self.original
    }

    /// Handle a key event and return the resulting action.
    pub fn handle_key(&mut self, key: KeyEvent) -> PathEditorAction {
        match key.code {
            KeyCode::Esc => PathEditorAction::Cancel,

            KeyCode::Enter => {
                let path = self.get_value();
                PathEditorAction::Submit(path)
            }

            KeyCode::Tab => {
                self.cycle_completion();
                PathEditorAction::Continue
            }

            KeyCode::Backspace => {
                self.backspace();
                self.clear_completions();
                PathEditorAction::Continue
            }

            KeyCode::Delete => {
                self.delete();
                self.clear_completions();
                PathEditorAction::Continue
            }

            KeyCode::Left => {
                if key.modifiers.contains(KeyModifiers::CONTROL) {
                    self.cursor_word_left();
                } else {
                    self.cursor_left();
                }
                PathEditorAction::Continue
            }

            KeyCode::Right => {
                if key.modifiers.contains(KeyModifiers::CONTROL) {
                    self.cursor_word_right();
                } else {
                    self.cursor_right();
                }
                PathEditorAction::Continue
            }

            KeyCode::Home => {
                self.cursor_home();
                PathEditorAction::Continue
            }

            KeyCode::End => {
                self.cursor_end();
                PathEditorAction::Continue
            }

            KeyCode::Char(c) => {
                self.insert_char(c);
                self.clear_completions();
                PathEditorAction::Continue
            }

            _ => PathEditorAction::Continue,
        }
    }

    /// Insert a character at the cursor position.
    pub fn insert_char(&mut self, c: char) {
        self.input.insert(self.cursor, c);
        self.cursor += c.len_utf8();
    }

    /// Delete the character before the cursor (Backspace).
    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            // Find the previous character boundary
            let prev_boundary = self.input[..self.cursor]
                .char_indices()
                .last()
                .map(|(i, _)| i)
                .unwrap_or(0);
            self.input.remove(prev_boundary);
            self.cursor = prev_boundary;
        }
    }

    /// Delete the character at the cursor position (Delete).
    pub fn delete(&mut self) {
        if self.cursor < self.input.len() {
            self.input.remove(self.cursor);
        }
    }

    /// Move cursor left by one character.
    pub fn cursor_left(&mut self) {
        if self.cursor > 0 {
            self.cursor = self.input[..self.cursor]
                .char_indices()
                .last()
                .map(|(i, _)| i)
                .unwrap_or(0);
        }
    }

    /// Move cursor right by one character.
    pub fn cursor_right(&mut self) {
        if self.cursor < self.input.len() {
            self.cursor = self.input[self.cursor..]
                .char_indices()
                .nth(1)
                .map(|(i, _)| self.cursor + i)
                .unwrap_or(self.input.len());
        }
    }

    /// Move cursor to the start of the input.
    pub fn cursor_home(&mut self) {
        self.cursor = 0;
    }

    /// Move cursor to the end of the input.
    pub fn cursor_end(&mut self) {
        self.cursor = self.input.len();
    }

    /// Move cursor left by one word.
    pub fn cursor_word_left(&mut self) {
        if self.cursor == 0 {
            return;
        }

        // Skip whitespace/separators going left
        while self.cursor > 0 {
            let prev = self.input[..self.cursor].char_indices().last();
            if let Some((i, c)) = prev {
                if c == '/' || c.is_whitespace() {
                    self.cursor = i;
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        // Skip word characters going left
        while self.cursor > 0 {
            let prev = self.input[..self.cursor].char_indices().last();
            if let Some((i, c)) = prev {
                if c != '/' && !c.is_whitespace() {
                    self.cursor = i;
                } else {
                    break;
                }
            } else {
                break;
            }
        }
    }

    /// Move cursor right by one word.
    pub fn cursor_word_right(&mut self) {
        let len = self.input.len();
        if self.cursor >= len {
            return;
        }

        // Skip word characters going right
        while self.cursor < len {
            let c = self.input[self.cursor..].chars().next();
            if let Some(c) = c {
                if c != '/' && !c.is_whitespace() {
                    self.cursor += c.len_utf8();
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        // Skip whitespace/separators going right
        while self.cursor < len {
            let c = self.input[self.cursor..].chars().next();
            if let Some(c) = c {
                if c == '/' || c.is_whitespace() {
                    self.cursor += c.len_utf8();
                } else {
                    break;
                }
            } else {
                break;
            }
        }
    }

    // =========================================================================
    // Tab Completion
    // =========================================================================

    /// Update completions based on current input.
    pub fn update_completions(&mut self) {
        self.completions.clear();
        self.completion_index = None;

        // Parse the current path to find what to complete
        let current_path = PathBuf::from(&self.input);
        let (dir_to_scan, prefix) = if self.input.ends_with('/') {
            // User typed a trailing slash - scan that directory
            let full_path = if current_path.is_absolute() {
                current_path.clone()
            } else {
                self.base_dir.join(&current_path)
            };
            (full_path, String::new())
        } else {
            // Complete the last component
            let full_path = if current_path.is_absolute() {
                current_path.clone()
            } else {
                self.base_dir.join(&current_path)
            };

            let parent = full_path.parent().map(|p| p.to_path_buf());
            let file_name = full_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();

            match parent {
                Some(p) if p.exists() => (p, file_name),
                _ => return, // Can't complete
            }
        };

        // Scan directory for matching folders
        if let Ok(entries) = fs::read_dir(&dir_to_scan) {
            let mut matches: Vec<PathBuf> = entries
                .filter_map(|e| e.ok())
                .filter(|e| {
                    // Only directories
                    e.file_type().map(|t| t.is_dir()).unwrap_or(false)
                })
                .filter(|e| {
                    // Filter hidden directories
                    let name = e.file_name();
                    let name_str = name.to_string_lossy();
                    !name_str.starts_with('.')
                })
                .filter(|e| {
                    // Match prefix
                    let name = e.file_name();
                    let name_str = name.to_string_lossy();
                    prefix.is_empty() || name_str.starts_with(&prefix)
                })
                .map(|e| e.path())
                .collect();

            // Sort alphabetically
            matches.sort();
            self.completions = matches;
        }
    }

    /// Cycle through completion options on Tab press.
    pub fn cycle_completion(&mut self) {
        // If no completions computed yet, compute them
        if self.completions.is_empty() {
            self.update_completions();
        }

        if self.completions.is_empty() {
            return;
        }

        // Cycle to next completion
        let next_index = match self.completion_index {
            None => 0,
            Some(i) => (i + 1) % self.completions.len(),
        };

        self.completion_index = Some(next_index);

        // Apply the completion
        self.apply_completion(next_index);
    }

    /// Apply a completion at the given index.
    fn apply_completion(&mut self, index: usize) {
        if let Some(completion) = self.completions.get(index) {
            // Make the path relative to base_dir if possible
            let relative = completion
                .strip_prefix(&self.base_dir)
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|_| completion.clone());

            // Replace input with completed path (with trailing slash for directories)
            self.input = format!("{}/", relative.display());
            self.cursor = self.input.len();
        }
    }

    /// Clear completion state (called when input changes).
    fn clear_completions(&mut self) {
        self.completions.clear();
        self.completion_index = None;
    }

    /// Get the currently selected completion (if any) for preview.
    pub fn current_completion(&self) -> Option<&PathBuf> {
        self.completion_index
            .and_then(|i| self.completions.get(i))
    }

    /// Get all available completions.
    pub fn available_completions(&self) -> &[PathBuf] {
        &self.completions
    }

    // =========================================================================
    // Rendering
    // =========================================================================

    /// Render the path editor as a line with cursor.
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let line = self.build_text_line(area.width as usize);
        let paragraph = Paragraph::new(line);
        frame.render_widget(paragraph, area);
    }

    /// Build the text line with visible cursor.
    fn build_text_line(&self, max_width: usize) -> Line<'static> {
        // Calculate visible window of text if too long
        let (visible_text, cursor_in_visible) = self.calculate_visible_window(max_width);

        let mut spans = Vec::new();

        // Text before cursor
        if cursor_in_visible > 0 {
            spans.push(Span::styled(
                visible_text[..cursor_in_visible].to_string(),
                Style::default().fg(Color::White),
            ));
        }

        // Cursor (inverted style)
        let cursor_char = visible_text[cursor_in_visible..]
            .chars()
            .next()
            .map(|c| c.to_string())
            .unwrap_or_else(|| " ".to_string());

        spans.push(Span::styled(
            cursor_char.clone(),
            Style::default().bg(Color::White).fg(Color::Black),
        ));

        // Text after cursor
        let after_cursor_start = cursor_in_visible
            + visible_text[cursor_in_visible..]
                .chars()
                .next()
                .map(|c| c.len_utf8())
                .unwrap_or(0);

        if after_cursor_start < visible_text.len() {
            spans.push(Span::styled(
                visible_text[after_cursor_start..].to_string(),
                Style::default().fg(Color::White),
            ));
        }

        // Show completion hint if available
        if let Some(completion) = self.current_completion() {
            let hint = format!(
                "  ({})",
                completion
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("...")
            );
            spans.push(Span::styled(
                hint,
                Style::default()
                    .fg(Color::DarkGray)
                    .add_modifier(Modifier::ITALIC),
            ));
        }

        Line::from(spans)
    }

    /// Calculate the visible window of text and cursor position within it.
    fn calculate_visible_window(&self, max_width: usize) -> (&str, usize) {
        // Reserve space for completion hint
        let effective_width = max_width.saturating_sub(20);

        if self.input.len() <= effective_width {
            // Text fits entirely
            return (&self.input, self.cursor);
        }

        // Need to scroll - keep cursor visible with some context
        let context = effective_width / 4;

        let start = if self.cursor <= context {
            0
        } else if self.cursor >= self.input.len().saturating_sub(context) {
            self.input.len().saturating_sub(effective_width)
        } else {
            self.cursor.saturating_sub(context)
        };

        let end = (start + effective_width).min(self.input.len());
        let visible = &self.input[start..end];
        let cursor_in_visible = self.cursor.saturating_sub(start);

        (visible, cursor_in_visible)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let editor = PathEditor::new("docs/notes", PathBuf::from("/project"));
        assert_eq!(editor.input(), "docs/notes");
        assert_eq!(editor.cursor(), 10);
        assert_eq!(editor.base_dir, PathBuf::from("/project"));
    }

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
    fn test_insert_char() {
        let mut editor = PathEditor::new("docs", PathBuf::from("/project"));
        editor.insert_char('/');
        assert_eq!(editor.input(), "docs/");
        assert_eq!(editor.cursor(), 5);
    }

    #[test]
    fn test_backspace() {
        let mut editor = PathEditor::new("docs/", PathBuf::from("/project"));
        editor.backspace();
        assert_eq!(editor.input(), "docs");
        assert_eq!(editor.cursor(), 4);
    }

    #[test]
    fn test_backspace_at_start() {
        let mut editor = PathEditor::new("", PathBuf::from("/project"));
        editor.cursor = 0;
        editor.backspace();
        assert_eq!(editor.input(), "");
        assert_eq!(editor.cursor(), 0);
    }

    #[test]
    fn test_delete() {
        let mut editor = PathEditor::new("docs/", PathBuf::from("/project"));
        editor.cursor = 4;
        editor.delete();
        assert_eq!(editor.input(), "docs");
    }

    #[test]
    fn test_cursor_movement() {
        let mut editor = PathEditor::new("docs/notes", PathBuf::from("/project"));

        editor.cursor_home();
        assert_eq!(editor.cursor(), 0);

        editor.cursor_right();
        assert_eq!(editor.cursor(), 1);

        editor.cursor_end();
        assert_eq!(editor.cursor(), 10);

        editor.cursor_left();
        assert_eq!(editor.cursor(), 9);
    }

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
        assert_eq!(
            action,
            PathEditorAction::Submit(PathBuf::from("/project/docs/new"))
        );
    }

    #[test]
    fn test_handle_key_char() {
        let mut editor = PathEditor::new("doc", PathBuf::from("/project"));
        let action = editor.handle_key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE));
        assert_eq!(action, PathEditorAction::Continue);
        assert_eq!(editor.input(), "docs");
    }

    #[test]
    fn test_is_modified() {
        let mut editor = PathEditor::new("docs", PathBuf::from("/project"));
        assert!(!editor.is_modified());

        editor.insert_char('/');
        assert!(editor.is_modified());
    }
}
