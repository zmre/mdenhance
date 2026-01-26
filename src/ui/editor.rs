//! Inline text editor for editing suggestion values.
//!
//! This module provides a simple line editor with cursor navigation
//! for modifying suggestion values before accepting them.

use crate::models::SuggestionField;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};

/// State for the inline text editor.
#[derive(Debug, Clone)]
pub struct EditorState {
    /// The current text being edited.
    text: String,

    /// Cursor position (byte offset).
    cursor: usize,

    /// Which suggestion field is being edited.
    field: SuggestionField,

    /// Original value (for cancel/restore).
    original: String,
}

impl EditorState {
    /// Create a new editor state.
    pub fn new(field: SuggestionField, initial_text: String) -> Self {
        let cursor = initial_text.len();
        Self {
            text: initial_text.clone(),
            cursor,
            field,
            original: initial_text,
        }
    }

    /// Get the current text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Get the original text (for cancel).
    pub fn original(&self) -> &str {
        &self.original
    }

    /// Get the field being edited.
    pub fn field(&self) -> SuggestionField {
        self.field
    }

    /// Get the cursor position.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Insert a character at the cursor position.
    pub fn insert_char(&mut self, c: char) {
        self.text.insert(self.cursor, c);
        self.cursor += c.len_utf8();
    }

    /// Delete the character before the cursor (Backspace).
    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            // Find the previous character boundary
            let prev_boundary = self.text[..self.cursor]
                .char_indices()
                .last()
                .map(|(i, _)| i)
                .unwrap_or(0);
            self.text.remove(prev_boundary);
            self.cursor = prev_boundary;
        }
    }

    /// Delete the character at the cursor position (Delete).
    pub fn delete(&mut self) {
        if self.cursor < self.text.len() {
            self.text.remove(self.cursor);
        }
    }

    /// Move cursor left by one character.
    pub fn cursor_left(&mut self) {
        if self.cursor > 0 {
            self.cursor = self.text[..self.cursor]
                .char_indices()
                .last()
                .map(|(i, _)| i)
                .unwrap_or(0);
        }
    }

    /// Move cursor right by one character.
    pub fn cursor_right(&mut self) {
        if self.cursor < self.text.len() {
            self.cursor = self.text[self.cursor..]
                .char_indices()
                .nth(1)
                .map(|(i, _)| self.cursor + i)
                .unwrap_or(self.text.len());
        }
    }

    /// Move cursor to the start of the text.
    pub fn cursor_home(&mut self) {
        self.cursor = 0;
    }

    /// Move cursor to the end of the text.
    pub fn cursor_end(&mut self) {
        self.cursor = self.text.len();
    }

    /// Check if the text has been modified from the original.
    pub fn is_modified(&self) -> bool {
        self.text != self.original
    }

    /// Render the editor widget.
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        // Calculate the popup area (centered, about 2/3 width)
        let popup_width = (area.width * 2 / 3)
            .max(40)
            .min(area.width.saturating_sub(4));
        let popup_height = 3;
        let popup_x = (area.width.saturating_sub(popup_width)) / 2;
        let popup_y = (area.height.saturating_sub(popup_height)) / 2;

        let popup_area = Rect::new(popup_x, popup_y, popup_width, popup_height);

        // Clear the background
        frame.render_widget(Clear, popup_area);

        // Build the title
        let title = format!(" Edit: {} ", self.field.display_name());

        let block = Block::default()
            .borders(Borders::ALL)
            .title(title)
            .border_style(
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )
            .style(Style::default().bg(Color::Black));

        let inner = block.inner(popup_area);
        frame.render_widget(block, popup_area);

        // Build the text line with cursor
        let line = self.build_text_line(inner.width as usize);
        let paragraph = Paragraph::new(line);
        frame.render_widget(paragraph, inner);
    }

    /// Build the text line with visible cursor.
    fn build_text_line(&self, max_width: usize) -> Line<'static> {
        // Calculate visible window of text if too long
        let (visible_text, cursor_in_visible) = self.calculate_visible_window(max_width);

        let mut spans = Vec::new();

        // Text before cursor
        if cursor_in_visible > 0 {
            spans.push(Span::raw(visible_text[..cursor_in_visible].to_string()));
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
            spans.push(Span::raw(visible_text[after_cursor_start..].to_string()));
        }

        Line::from(spans)
    }

    /// Calculate the visible window of text and cursor position within it.
    fn calculate_visible_window(&self, max_width: usize) -> (&str, usize) {
        if self.text.len() <= max_width {
            // Text fits entirely
            return (&self.text, self.cursor);
        }

        // Need to scroll - keep cursor visible with some context
        let context = max_width / 4; // Keep 1/4 of width as context

        let start = if self.cursor <= context {
            0
        } else if self.cursor >= self.text.len().saturating_sub(context) {
            self.text.len().saturating_sub(max_width)
        } else {
            self.cursor.saturating_sub(context)
        };

        let end = (start + max_width).min(self.text.len());
        let visible = &self.text[start..end];
        let cursor_in_visible = self.cursor.saturating_sub(start);

        (visible, cursor_in_visible)
    }
}

/// Render a compact inline editor (for embedding in suggestions panel).
pub fn render_inline_editor(frame: &mut Frame, area: Rect, editor: &EditorState) {
    editor.render(frame, area);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_editor_new() {
        let editor = EditorState::new(SuggestionField::Title, "Hello".to_string());
        assert_eq!(editor.text(), "Hello");
        assert_eq!(editor.cursor(), 5); // At end
        assert_eq!(editor.original(), "Hello");
        assert!(!editor.is_modified());
    }

    #[test]
    fn test_insert_char() {
        let mut editor = EditorState::new(SuggestionField::Title, "Hello".to_string());
        editor.cursor = 5;
        editor.insert_char('!');
        assert_eq!(editor.text(), "Hello!");
        assert_eq!(editor.cursor(), 6);
    }

    #[test]
    fn test_backspace() {
        let mut editor = EditorState::new(SuggestionField::Title, "Hello".to_string());
        editor.cursor = 5;
        editor.backspace();
        assert_eq!(editor.text(), "Hell");
        assert_eq!(editor.cursor(), 4);

        // Backspace at start does nothing
        editor.cursor = 0;
        editor.backspace();
        assert_eq!(editor.text(), "Hell");
        assert_eq!(editor.cursor(), 0);
    }

    #[test]
    fn test_delete() {
        let mut editor = EditorState::new(SuggestionField::Title, "Hello".to_string());
        editor.cursor = 0;
        editor.delete();
        assert_eq!(editor.text(), "ello");
        assert_eq!(editor.cursor(), 0);

        // Delete at end does nothing
        editor.cursor = 4;
        editor.delete();
        assert_eq!(editor.text(), "ello");
    }

    #[test]
    fn test_cursor_movement() {
        let mut editor = EditorState::new(SuggestionField::Title, "Hello".to_string());

        editor.cursor_home();
        assert_eq!(editor.cursor(), 0);

        editor.cursor_right();
        assert_eq!(editor.cursor(), 1);

        editor.cursor_end();
        assert_eq!(editor.cursor(), 5);

        editor.cursor_left();
        assert_eq!(editor.cursor(), 4);
    }

    #[test]
    fn test_is_modified() {
        let mut editor = EditorState::new(SuggestionField::Title, "Hello".to_string());
        assert!(!editor.is_modified());

        editor.insert_char('!');
        assert!(editor.is_modified());
    }

    #[test]
    fn test_unicode_handling() {
        let mut editor = EditorState::new(SuggestionField::Title, "Hello".to_string());
        editor.cursor = 5;
        editor.insert_char('\u{1F600}'); // Emoji
        assert_eq!(editor.text(), "Hello\u{1F600}");

        editor.backspace();
        assert_eq!(editor.text(), "Hello");
    }
}
