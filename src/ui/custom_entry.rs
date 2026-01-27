//! Custom item entry dialog state and rendering.
//!
//! Allows users to add their own custom tags, people, or companies.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};

/// Target field for custom entry
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CustomEntryTarget {
    #[default]
    Tags,
    People,
    Companies,
}

impl CustomEntryTarget {
    /// Get display name for the target
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Tags => "Tag",
            Self::People => "Person",
            Self::Companies => "Company",
        }
    }

    /// Get plural display name
    pub fn plural_name(&self) -> &'static str {
        match self {
            Self::Tags => "Tags",
            Self::People => "People",
            Self::Companies => "Companies",
        }
    }
}

/// State for the custom item entry overlay
#[derive(Debug, Clone, Default)]
pub struct CustomEntryState {
    /// Whether the dialog is visible
    pub visible: bool,
    /// Target field for the entry
    pub target: CustomEntryTarget,
    /// Current input text
    pub input: String,
    /// Cursor position in input
    pub cursor: usize,
}

impl CustomEntryState {
    /// Create a new custom entry state
    pub fn new() -> Self {
        Self::default()
    }

    /// Open the dialog for a specific field
    pub fn open(&mut self, target: CustomEntryTarget) {
        self.visible = true;
        self.target = target;
        self.input.clear();
        self.cursor = 0;
    }

    /// Close and clear the dialog
    pub fn close(&mut self) {
        self.visible = false;
        self.input.clear();
        self.cursor = 0;
    }

    /// Check if visible
    pub fn is_visible(&self) -> bool {
        self.visible
    }

    /// Get the entered value (trimmed)
    pub fn value(&self) -> &str {
        self.input.trim()
    }

    /// Check if input is valid (non-empty)
    pub fn is_valid(&self) -> bool {
        !self.value().is_empty()
    }

    /// Get the target field
    pub fn target(&self) -> CustomEntryTarget {
        self.target
    }

    /// Take the entered value and close the dialog
    /// Returns Some((target, value)) if valid, None otherwise
    pub fn take_value(&mut self) -> Option<(CustomEntryTarget, String)> {
        if self.is_valid() {
            let target = self.target;
            let value = self.value().to_string();
            self.close();
            Some((target, value))
        } else {
            None
        }
    }

    // Input handling methods

    /// Insert a character at the cursor position
    pub fn insert_char(&mut self, c: char) {
        self.input.insert(self.cursor, c);
        self.cursor += c.len_utf8();
    }

    /// Delete the character before the cursor (backspace)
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

    /// Delete the character at the cursor position
    pub fn delete(&mut self) {
        if self.cursor < self.input.len() {
            self.input.remove(self.cursor);
        }
    }

    /// Move cursor left by one character
    pub fn move_cursor_left(&mut self) {
        if self.cursor > 0 {
            // Find the previous character boundary
            self.cursor = self.input[..self.cursor]
                .char_indices()
                .last()
                .map(|(i, _)| i)
                .unwrap_or(0);
        }
    }

    /// Move cursor right by one character
    pub fn move_cursor_right(&mut self) {
        if self.cursor < self.input.len() {
            // Find the next character boundary
            self.cursor = self.input[self.cursor..]
                .char_indices()
                .nth(1)
                .map(|(i, _)| self.cursor + i)
                .unwrap_or(self.input.len());
        }
    }

    /// Move cursor to the start
    pub fn move_cursor_start(&mut self) {
        self.cursor = 0;
    }

    /// Move cursor to the end
    pub fn move_cursor_end(&mut self) {
        self.cursor = self.input.len();
    }

    /// Clear the input
    pub fn clear_input(&mut self) {
        self.input.clear();
        self.cursor = 0;
    }
}

/// Render the custom entry popup dialog
pub fn render_custom_entry(frame: &mut Frame, area: Rect, state: &CustomEntryState) {
    if !state.visible {
        return;
    }

    // Center the dialog
    let dialog_width = 50.min(area.width.saturating_sub(4));
    let dialog_height = 5;
    let dialog_area = centered_rect(dialog_width, dialog_height, area);

    // Clear the area behind the dialog
    frame.render_widget(Clear, dialog_area);

    // Create the dialog block
    let title = format!(" Add Custom {} ", state.target.display_name());
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .title_alignment(Alignment::Center)
        .border_style(Style::default().fg(Color::Cyan));

    let inner_area = block.inner(dialog_area);

    // Split inner area for input and hint
    let chunks = Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).split(inner_area);

    // Render the block
    frame.render_widget(block, dialog_area);

    // Render the input line with cursor
    let input_line = if state.cursor < state.input.len() {
        let (before, after) = state.input.split_at(state.cursor);
        let (cursor_char, rest) =
            after.split_at(after.chars().next().map(|c| c.len_utf8()).unwrap_or(0));
        Line::from(vec![
            Span::raw(before),
            Span::styled(
                if cursor_char.is_empty() {
                    " "
                } else {
                    cursor_char
                },
                Style::default().add_modifier(Modifier::REVERSED),
            ),
            Span::raw(rest),
        ])
    } else {
        Line::from(vec![
            Span::raw(&state.input),
            Span::styled(" ", Style::default().add_modifier(Modifier::REVERSED)),
        ])
    };

    let input_paragraph = Paragraph::new(input_line);
    frame.render_widget(input_paragraph, chunks[0]);

    // Render hint
    let hint = Line::from(Span::styled(
        "Enter to confirm, Esc to cancel",
        Style::default().fg(Color::DarkGray),
    ));
    let hint_paragraph = Paragraph::new(hint);
    frame.render_widget(hint_paragraph, chunks[1]);
}

/// Create a centered rectangle within the given area
fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let x = area.x + (area.width.saturating_sub(width)) / 2;
    let y = area.y + (area.height.saturating_sub(height)) / 2;
    Rect::new(x, y, width.min(area.width), height.min(area.height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_custom_entry_state_new() {
        let state = CustomEntryState::new();
        assert!(!state.visible);
        assert_eq!(state.target, CustomEntryTarget::Tags);
        assert!(state.input.is_empty());
        assert_eq!(state.cursor, 0);
    }

    #[test]
    fn test_open_close() {
        let mut state = CustomEntryState::new();

        state.open(CustomEntryTarget::People);
        assert!(state.visible);
        assert_eq!(state.target, CustomEntryTarget::People);

        state.close();
        assert!(!state.visible);
        assert!(state.input.is_empty());
    }

    #[test]
    fn test_insert_char() {
        let mut state = CustomEntryState::new();
        state.open(CustomEntryTarget::Tags);

        state.insert_char('h');
        state.insert_char('e');
        state.insert_char('l');
        state.insert_char('l');
        state.insert_char('o');

        assert_eq!(state.input, "hello");
        assert_eq!(state.cursor, 5);
    }

    #[test]
    fn test_backspace() {
        let mut state = CustomEntryState::new();
        state.open(CustomEntryTarget::Tags);
        state.input = "hello".to_string();
        state.cursor = 5;

        state.backspace();
        assert_eq!(state.input, "hell");
        assert_eq!(state.cursor, 4);

        state.backspace();
        assert_eq!(state.input, "hel");
        assert_eq!(state.cursor, 3);
    }

    #[test]
    fn test_cursor_movement() {
        let mut state = CustomEntryState::new();
        state.open(CustomEntryTarget::Tags);
        state.input = "hello".to_string();
        state.cursor = 5;

        state.move_cursor_left();
        assert_eq!(state.cursor, 4);

        state.move_cursor_start();
        assert_eq!(state.cursor, 0);

        state.move_cursor_right();
        assert_eq!(state.cursor, 1);

        state.move_cursor_end();
        assert_eq!(state.cursor, 5);
    }

    #[test]
    fn test_value_validation() {
        let mut state = CustomEntryState::new();
        state.open(CustomEntryTarget::Tags);

        assert!(!state.is_valid());
        assert!(state.value().is_empty());

        state.input = "  test  ".to_string();
        assert!(state.is_valid());
        assert_eq!(state.value(), "test");
    }

    #[test]
    fn test_take_value() {
        let mut state = CustomEntryState::new();
        state.open(CustomEntryTarget::Companies);
        state.input = "Acme Corp".to_string();

        let result = state.take_value();
        assert!(result.is_some());
        let (target, value) = result.unwrap();
        assert_eq!(target, CustomEntryTarget::Companies);
        assert_eq!(value, "Acme Corp");
        assert!(!state.visible);
    }

    #[test]
    fn test_take_value_invalid() {
        let mut state = CustomEntryState::new();
        state.open(CustomEntryTarget::Tags);
        state.input = "   ".to_string(); // Only whitespace

        let result = state.take_value();
        assert!(result.is_none());
        assert!(state.visible); // Still visible since invalid
    }
}
