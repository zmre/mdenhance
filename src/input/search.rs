//! Search input state and query handling.
//!
//! Provides SearchState for managing search queries with cursor position
//! and input methods for character manipulation.

// Allow dead code - defines the API for future use
#![allow(dead_code)]

/// State for file search/filter input.
#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub struct SearchState {
    /// Current search query.
    pub query: String,

    /// Whether search input is active.
    pub active: bool,

    /// Cursor position in query (byte offset).
    pub cursor: usize,

    /// History of previous searches (for up/down navigation).
    pub history: Vec<String>,

    /// Current history index (when navigating with up/down).
    pub history_index: Option<usize>,
}

#[allow(dead_code)]
impl SearchState {
    /// Create a new empty search state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Activate search mode.
    pub fn activate(&mut self) {
        self.active = true;
        self.cursor = self.query.len();
        self.history_index = None;
    }

    /// Deactivate search mode.
    pub fn deactivate(&mut self) {
        self.active = false;
        // Save non-empty query to history
        if !self.query.is_empty()
            && (self.history.is_empty() || self.history.last() != Some(&self.query))
        {
            self.history.push(self.query.clone());
        }
        self.history_index = None;
    }

    /// Clear the current query.
    pub fn clear(&mut self) {
        self.query.clear();
        self.cursor = 0;
        self.history_index = None;
    }

    /// Insert a character at the cursor position.
    pub fn insert_char(&mut self, c: char) {
        self.query.insert(self.cursor, c);
        self.cursor += c.len_utf8();
        self.history_index = None;
    }

    /// Delete the character before the cursor (backspace).
    pub fn delete_char(&mut self) {
        if self.cursor > 0 {
            // Find the previous character boundary
            let prev_boundary = self.query[..self.cursor]
                .char_indices()
                .last()
                .map(|(i, _)| i)
                .unwrap_or(0);
            self.query.remove(prev_boundary);
            self.cursor = prev_boundary;
            self.history_index = None;
        }
    }

    /// Delete the character at the cursor position.
    pub fn delete_char_forward(&mut self) {
        if self.cursor < self.query.len() {
            self.query.remove(self.cursor);
            self.history_index = None;
        }
    }

    /// Get the current query.
    pub fn get_query(&self) -> &str {
        &self.query
    }

    /// Check if the query is empty.
    pub fn is_empty(&self) -> bool {
        self.query.is_empty()
    }

    /// Move cursor left by one character.
    pub fn cursor_left(&mut self) {
        if self.cursor > 0 {
            self.cursor = self.query[..self.cursor]
                .char_indices()
                .last()
                .map(|(i, _)| i)
                .unwrap_or(0);
        }
    }

    /// Move cursor right by one character.
    pub fn cursor_right(&mut self) {
        if self.cursor < self.query.len() {
            self.cursor = self.query[self.cursor..]
                .char_indices()
                .nth(1)
                .map(|(i, _)| self.cursor + i)
                .unwrap_or(self.query.len());
        }
    }

    /// Move cursor to the beginning.
    pub fn cursor_home(&mut self) {
        self.cursor = 0;
    }

    /// Move cursor to the end.
    pub fn cursor_end(&mut self) {
        self.cursor = self.query.len();
    }

    /// Navigate to the previous history item.
    pub fn history_prev(&mut self) {
        if self.history.is_empty() {
            return;
        }

        let new_index = match self.history_index {
            None => self.history.len() - 1,
            Some(0) => return, // Already at oldest
            Some(i) => i - 1,
        };

        self.history_index = Some(new_index);
        self.query = self.history[new_index].clone();
        self.cursor = self.query.len();
    }

    /// Navigate to the next history item.
    pub fn history_next(&mut self) {
        match self.history_index {
            None => {} // Not in history
            Some(i) if i + 1 >= self.history.len() => {
                // Back to current (clear)
                self.history_index = None;
                self.query.clear();
                self.cursor = 0;
            }
            Some(i) => {
                self.history_index = Some(i + 1);
                self.query = self.history[i + 1].clone();
                self.cursor = self.query.len();
            }
        }
    }

    /// Delete from cursor to end of line.
    pub fn kill_line(&mut self) {
        self.query.truncate(self.cursor);
    }

    /// Delete from beginning to cursor.
    pub fn kill_line_backward(&mut self) {
        self.query = self.query[self.cursor..].to_string();
        self.cursor = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_search_state() {
        let state = SearchState::new();
        assert!(!state.active);
        assert!(state.query.is_empty());
        assert_eq!(state.cursor, 0);
    }

    #[test]
    fn test_activate_deactivate() {
        let mut state = SearchState::new();

        state.activate();
        assert!(state.active);

        state.deactivate();
        assert!(!state.active);
    }

    #[test]
    fn test_insert_char() {
        let mut state = SearchState::new();
        state.activate();

        state.insert_char('h');
        state.insert_char('e');
        state.insert_char('l');
        state.insert_char('l');
        state.insert_char('o');

        assert_eq!(state.get_query(), "hello");
        assert_eq!(state.cursor, 5);
    }

    #[test]
    fn test_delete_char() {
        let mut state = SearchState::new();
        state.activate();

        state.insert_char('h');
        state.insert_char('e');
        state.insert_char('l');
        state.insert_char('l');
        state.insert_char('o');

        state.delete_char();
        assert_eq!(state.get_query(), "hell");
        assert_eq!(state.cursor, 4);

        state.delete_char();
        state.delete_char();
        assert_eq!(state.get_query(), "he");
    }

    #[test]
    fn test_delete_at_start() {
        let mut state = SearchState::new();
        state.activate();
        state.cursor = 0;

        // Should not panic
        state.delete_char();
        assert_eq!(state.cursor, 0);
    }

    #[test]
    fn test_cursor_movement() {
        let mut state = SearchState::new();
        state.query = "hello".to_string();
        state.cursor = 5;

        state.cursor_left();
        assert_eq!(state.cursor, 4);

        state.cursor_left();
        state.cursor_left();
        assert_eq!(state.cursor, 2);

        state.cursor_right();
        assert_eq!(state.cursor, 3);

        state.cursor_home();
        assert_eq!(state.cursor, 0);

        state.cursor_end();
        assert_eq!(state.cursor, 5);
    }

    #[test]
    fn test_cursor_left_at_start() {
        let mut state = SearchState::new();
        state.query = "hello".to_string();
        state.cursor = 0;

        state.cursor_left();
        assert_eq!(state.cursor, 0);
    }

    #[test]
    fn test_cursor_right_at_end() {
        let mut state = SearchState::new();
        state.query = "hello".to_string();
        state.cursor = 5;

        state.cursor_right();
        assert_eq!(state.cursor, 5);
    }

    #[test]
    fn test_unicode_handling() {
        let mut state = SearchState::new();
        state.activate();

        // Insert multi-byte unicode
        state.insert_char('h');
        state.insert_char('e');
        state.insert_char('l');
        state.insert_char('l');
        state.insert_char('o');
        state.insert_char(' ');
        state.insert_char('\u{1F600}'); // grinning face emoji

        assert_eq!(state.get_query(), "hello \u{1F600}");

        // Cursor should be at the end (byte offset after emoji)
        let expected_cursor = "hello \u{1F600}".len();
        assert_eq!(state.cursor, expected_cursor);

        // Delete should remove the whole emoji
        state.delete_char();
        assert_eq!(state.get_query(), "hello ");
    }

    #[test]
    fn test_clear() {
        let mut state = SearchState::new();
        state.query = "hello".to_string();
        state.cursor = 3;

        state.clear();
        assert!(state.query.is_empty());
        assert_eq!(state.cursor, 0);
    }

    #[test]
    fn test_is_empty() {
        let mut state = SearchState::new();
        assert!(state.is_empty());

        state.insert_char('x');
        assert!(!state.is_empty());

        state.clear();
        assert!(state.is_empty());
    }

    #[test]
    fn test_delete_char_forward() {
        let mut state = SearchState::new();
        state.query = "hello".to_string();
        state.cursor = 2;

        state.delete_char_forward();
        assert_eq!(state.get_query(), "helo");
        assert_eq!(state.cursor, 2);
    }

    #[test]
    fn test_history() {
        let mut state = SearchState::new();

        // First search
        state.activate();
        state.insert_char('f');
        state.insert_char('o');
        state.insert_char('o');
        state.deactivate();

        // Second search
        state.clear();
        state.activate();
        state.insert_char('b');
        state.insert_char('a');
        state.insert_char('r');
        state.deactivate();

        assert_eq!(state.history, vec!["foo", "bar"]);

        // Navigate history
        state.activate();
        state.clear();
        state.history_prev();
        assert_eq!(state.get_query(), "bar");

        state.history_prev();
        assert_eq!(state.get_query(), "foo");

        state.history_next();
        assert_eq!(state.get_query(), "bar");
    }

    #[test]
    fn test_kill_line() {
        let mut state = SearchState::new();
        state.query = "hello world".to_string();
        state.cursor = 5;

        state.kill_line();
        assert_eq!(state.get_query(), "hello");
    }

    #[test]
    fn test_kill_line_backward() {
        let mut state = SearchState::new();
        state.query = "hello world".to_string();
        state.cursor = 6;

        state.kill_line_backward();
        assert_eq!(state.get_query(), "world");
        assert_eq!(state.cursor, 0);
    }
}
