//! Suggestions panel UI component.
//!
//! Displays LLM suggestions for metadata improvements with diff-style
//! visualization and keyboard navigation for review.

use crate::models::{Suggestion, SuggestionStatus, SuggestionValue};
use crate::ui::theme::Symbols;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

/// State for the suggestions panel.
#[derive(Debug, Clone)]
pub struct SuggestionsPanel {
    /// List of suggestions to display.
    suggestions: Vec<Suggestion>,

    /// Currently focused suggestion index.
    focused_index: usize,

    /// Whether the panel is focused.
    is_focused: bool,

    /// Scroll offset for many suggestions.
    scroll_offset: usize,

    /// Symbols to use (Unicode or ASCII).
    symbols: Symbols,
}

impl Default for SuggestionsPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl SuggestionsPanel {
    /// Create a new empty suggestions panel.
    pub fn new() -> Self {
        Self {
            suggestions: Vec::new(),
            focused_index: 0,
            is_focused: false,
            scroll_offset: 0,
            symbols: Symbols::unicode(),
        }
    }

    /// Create a new panel with specified symbols.
    pub fn with_symbols(symbols: Symbols) -> Self {
        Self {
            suggestions: Vec::new(),
            focused_index: 0,
            is_focused: false,
            scroll_offset: 0,
            symbols,
        }
    }

    /// Set the symbols to use for rendering.
    pub fn set_symbols(&mut self, symbols: Symbols) {
        self.symbols = symbols;
    }

    /// Set the suggestions to display.
    pub fn set_suggestions(&mut self, suggestions: Vec<Suggestion>) {
        self.suggestions = suggestions;
        self.focused_index = 0;
        self.scroll_offset = 0;
    }

    /// Clear all suggestions.
    pub fn clear(&mut self) {
        self.suggestions.clear();
        self.focused_index = 0;
        self.scroll_offset = 0;
    }

    /// Get a reference to the suggestions.
    pub fn suggestions(&self) -> &[Suggestion] {
        &self.suggestions
    }

    /// Get a mutable reference to the suggestions.
    pub fn suggestions_mut(&mut self) -> &mut Vec<Suggestion> {
        &mut self.suggestions
    }

    /// Check if there are any suggestions.
    pub fn has_suggestions(&self) -> bool {
        !self.suggestions.is_empty()
    }

    /// Get the number of suggestions.
    pub fn len(&self) -> usize {
        self.suggestions.len()
    }

    /// Check if empty.
    pub fn is_empty(&self) -> bool {
        self.suggestions.is_empty()
    }

    /// Get the currently focused suggestion.
    pub fn focused_suggestion(&self) -> Option<&Suggestion> {
        self.suggestions.get(self.focused_index)
    }

    /// Get the currently focused suggestion mutably.
    pub fn focused_suggestion_mut(&mut self) -> Option<&mut Suggestion> {
        self.suggestions.get_mut(self.focused_index)
    }

    /// Get the focused index.
    pub fn focused_index(&self) -> usize {
        self.focused_index
    }

    /// Set panel focus state.
    pub fn set_focused(&mut self, focused: bool) {
        self.is_focused = focused;
    }

    /// Check if panel is focused.
    pub fn is_focused(&self) -> bool {
        self.is_focused
    }

    /// Move focus to next suggestion (Tab).
    pub fn next(&mut self) {
        if !self.suggestions.is_empty() {
            self.focused_index = (self.focused_index + 1) % self.suggestions.len();
            self.ensure_visible();
        }
    }

    /// Move focus to previous suggestion (Shift+Tab).
    pub fn prev(&mut self) {
        if !self.suggestions.is_empty() {
            self.focused_index = if self.focused_index == 0 {
                self.suggestions.len() - 1
            } else {
                self.focused_index - 1
            };
            self.ensure_visible();
        }
    }

    /// Accept the focused suggestion.
    pub fn accept_focused(&mut self) {
        if let Some(suggestion) = self.focused_suggestion_mut() {
            suggestion.accept();
        }
    }

    /// Reject the focused suggestion.
    pub fn reject_focused(&mut self) {
        if let Some(suggestion) = self.focused_suggestion_mut() {
            suggestion.reject();
        }
    }

    /// Accept all pending suggestions.
    pub fn accept_all(&mut self) {
        for suggestion in &mut self.suggestions {
            if matches!(suggestion.status, SuggestionStatus::Pending) {
                suggestion.accept();
            }
        }
    }

    /// Check if all suggestions have been reviewed.
    pub fn all_reviewed(&self) -> bool {
        self.suggestions.iter().all(|s| s.is_reviewed())
    }

    /// Count pending suggestions.
    pub fn pending_count(&self) -> usize {
        self.suggestions
            .iter()
            .filter(|s| matches!(s.status, SuggestionStatus::Pending))
            .count()
    }

    /// Count accepted suggestions.
    pub fn accepted_count(&self) -> usize {
        self.suggestions.iter().filter(|s| s.is_accepted()).count()
    }

    /// Ensure the focused item is visible.
    fn ensure_visible(&mut self) {
        // Simple scrolling: keep focused item in view
        if self.focused_index < self.scroll_offset {
            self.scroll_offset = self.focused_index;
        }
    }

    /// Render the suggestions panel.
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        if area.width == 0 || area.height == 0 {
            return;
        }

        let border_style = if self.is_focused {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default().fg(Color::Gray)
        };

        let title = if self.suggestions.is_empty() {
            "Suggestions".to_string()
        } else {
            format!(
                "Suggestions ({}/{} pending)",
                self.pending_count(),
                self.suggestions.len()
            )
        };

        let block = Block::default()
            .borders(Borders::ALL)
            .title(title)
            .border_style(border_style);

        let inner = block.inner(area);
        frame.render_widget(block, area);

        if self.suggestions.is_empty() {
            let empty_msg = Paragraph::new(Line::from(Span::styled(
                "No suggestions available",
                Style::default().fg(Color::DarkGray),
            )));
            frame.render_widget(empty_msg, inner);
            return;
        }

        // Build lines for all suggestions
        let lines = self.build_suggestion_lines();

        let paragraph = Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((self.scroll_offset as u16, 0));

        frame.render_widget(paragraph, inner);
    }

    /// Build display lines for all suggestions.
    fn build_suggestion_lines(&self) -> Vec<Line<'static>> {
        let mut lines = Vec::new();

        for (idx, suggestion) in self.suggestions.iter().enumerate() {
            let is_focused = idx == self.focused_index && self.is_focused;

            // Header line with field name and status
            lines.push(self.build_header_line(suggestion, is_focused));

            // Current value (if any)
            if let Some(ref current) = suggestion.current_value {
                lines.push(self.build_current_line(current));
            }

            // Suggested value
            lines.push(self.build_suggested_line(suggestion, is_focused));

            // Separator between suggestions
            lines.push(Line::from(""));
        }

        lines
    }

    /// Build the header line for a suggestion.
    fn build_header_line(&self, suggestion: &Suggestion, is_focused: bool) -> Line<'static> {
        let status_style = self.status_style(suggestion.status);
        let status_symbol = self.get_status_symbol(suggestion.status);

        let field_style = if is_focused {
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().add_modifier(Modifier::BOLD)
        };

        let focus_indicator = if is_focused { "> " } else { "  " };

        let mut spans = vec![
            Span::styled(focus_indicator, Style::default().fg(Color::Cyan)),
            Span::styled(format!("[{}]", status_symbol), status_style),
            Span::raw(" "),
            Span::styled(suggestion.field.display_name().to_string(), field_style),
        ];

        // Add status label for Edited suggestions
        if matches!(suggestion.status, SuggestionStatus::Edited) {
            spans.push(Span::styled(
                " (Edited)",
                Style::default()
                    .fg(Color::Magenta)
                    .add_modifier(Modifier::ITALIC),
            ));
        }

        Line::from(spans)
    }

    /// Get the status symbol based on ASCII/Unicode mode.
    fn get_status_symbol(&self, status: SuggestionStatus) -> &'static str {
        if self.symbols.ascii_only {
            status.symbol()
        } else {
            status.unicode_symbol()
        }
    }

    /// Build the current value line (diff-style removal).
    fn build_current_line(&self, value: &SuggestionValue) -> Line<'static> {
        let display = format!("    - {}", value);
        Line::from(Span::styled(
            display,
            Style::default().fg(Color::Red),
        ))
    }

    /// Build the suggested value line (diff-style addition).
    fn build_suggested_line(&self, suggestion: &Suggestion, is_focused: bool) -> Line<'static> {
        let display = format!("    + {}", suggestion.suggested_value);

        // Use Magenta for Edited suggestions, Green for others
        let base_color = if matches!(suggestion.status, SuggestionStatus::Edited) {
            Color::Magenta
        } else {
            Color::Green
        };

        let style = if is_focused {
            Style::default()
                .fg(base_color)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(base_color)
        };

        Line::from(Span::styled(display, style))
    }

    /// Get the style for a suggestion status.
    fn status_style(&self, status: SuggestionStatus) -> Style {
        match status {
            SuggestionStatus::Pending => Style::default().fg(Color::Yellow),
            SuggestionStatus::Accepted => Style::default().fg(Color::Green),
            SuggestionStatus::Rejected => Style::default().fg(Color::Red),
            SuggestionStatus::Edited => Style::default().fg(Color::Magenta),
        }
    }
}

/// Render a compact suggestions summary for the status area.
pub fn render_suggestions_summary(suggestions: &[Suggestion]) -> String {
    if suggestions.is_empty() {
        return String::new();
    }

    let pending = suggestions
        .iter()
        .filter(|s| matches!(s.status, SuggestionStatus::Pending))
        .count();
    let accepted = suggestions
        .iter()
        .filter(|s| matches!(s.status, SuggestionStatus::Accepted))
        .count();
    let edited = suggestions
        .iter()
        .filter(|s| matches!(s.status, SuggestionStatus::Edited))
        .count();
    let rejected = suggestions
        .iter()
        .filter(|s| matches!(s.status, SuggestionStatus::Rejected))
        .count();

    if edited > 0 {
        format!(
            "Suggestions: {} pending, {} accepted, {} edited, {} rejected",
            pending, accepted, edited, rejected
        )
    } else {
        format!(
            "Suggestions: {} pending, {} accepted, {} rejected",
            pending, accepted, rejected
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{SuggestionField, SuggestionId};

    fn create_test_suggestion(id: usize, field: SuggestionField) -> Suggestion {
        Suggestion::new(
            SuggestionId::new(id),
            field,
            None,
            SuggestionValue::single("Test value"),
        )
    }

    #[test]
    fn test_panel_new() {
        let panel = SuggestionsPanel::new();
        assert!(panel.is_empty());
        assert_eq!(panel.focused_index(), 0);
        assert!(!panel.is_focused());
    }

    #[test]
    fn test_set_suggestions() {
        let mut panel = SuggestionsPanel::new();
        let suggestions = vec![
            create_test_suggestion(0, SuggestionField::Title),
            create_test_suggestion(1, SuggestionField::Tags),
        ];

        panel.set_suggestions(suggestions);
        assert_eq!(panel.len(), 2);
        assert!(!panel.is_empty());
    }

    #[test]
    fn test_navigation() {
        let mut panel = SuggestionsPanel::new();
        panel.set_suggestions(vec![
            create_test_suggestion(0, SuggestionField::Title),
            create_test_suggestion(1, SuggestionField::Description),
            create_test_suggestion(2, SuggestionField::Tags),
        ]);

        assert_eq!(panel.focused_index(), 0);

        panel.next();
        assert_eq!(panel.focused_index(), 1);

        panel.next();
        assert_eq!(panel.focused_index(), 2);

        panel.next(); // Wraps around
        assert_eq!(panel.focused_index(), 0);

        panel.prev(); // Wraps back
        assert_eq!(panel.focused_index(), 2);
    }

    #[test]
    fn test_accept_reject() {
        let mut panel = SuggestionsPanel::new();
        panel.set_suggestions(vec![
            create_test_suggestion(0, SuggestionField::Title),
            create_test_suggestion(1, SuggestionField::Description),
        ]);

        panel.accept_focused();
        assert!(panel.focused_suggestion().unwrap().is_accepted());

        panel.next();
        panel.reject_focused();
        assert!(!panel.focused_suggestion().unwrap().is_accepted());
        assert!(panel.focused_suggestion().unwrap().is_reviewed());
    }

    #[test]
    fn test_accept_all() {
        let mut panel = SuggestionsPanel::new();
        panel.set_suggestions(vec![
            create_test_suggestion(0, SuggestionField::Title),
            create_test_suggestion(1, SuggestionField::Description),
        ]);

        assert_eq!(panel.pending_count(), 2);

        panel.accept_all();

        assert_eq!(panel.pending_count(), 0);
        assert_eq!(panel.accepted_count(), 2);
    }

    #[test]
    fn test_all_reviewed() {
        let mut panel = SuggestionsPanel::new();
        panel.set_suggestions(vec![
            create_test_suggestion(0, SuggestionField::Title),
            create_test_suggestion(1, SuggestionField::Description),
        ]);

        assert!(!panel.all_reviewed());

        panel.accept_focused();
        assert!(!panel.all_reviewed());

        panel.next();
        panel.reject_focused();
        assert!(panel.all_reviewed());
    }

    #[test]
    fn test_suggestions_summary_empty() {
        let summary = render_suggestions_summary(&[]);
        assert!(summary.is_empty());
    }

    #[test]
    fn test_suggestions_summary() {
        let mut suggestions = vec![
            create_test_suggestion(0, SuggestionField::Title),
            create_test_suggestion(1, SuggestionField::Description),
            create_test_suggestion(2, SuggestionField::Tags),
        ];

        suggestions[0].accept();
        suggestions[1].reject();
        // suggestions[2] stays pending

        let summary = render_suggestions_summary(&suggestions);
        assert!(summary.contains("1 pending"));
        assert!(summary.contains("1 accepted"));
        assert!(summary.contains("1 rejected"));
    }

    #[test]
    fn test_clear() {
        let mut panel = SuggestionsPanel::new();
        panel.set_suggestions(vec![
            create_test_suggestion(0, SuggestionField::Title),
        ]);
        panel.next();

        panel.clear();
        assert!(panel.is_empty());
        assert_eq!(panel.focused_index(), 0);
    }
}
