//! Suggestions panel UI component.
//!
//! Displays LLM suggestions for metadata improvements with diff-style
//! visualization and keyboard navigation for review.
//!
//! Supports two navigation modes:
//! - **Category mode**: Navigate between suggestion categories (Title, Tags, etc.)
//! - **List mode**: Navigate within expanded list items (Tags, People, Companies)

use crate::models::{
    ListSuggestion, Suggestion, SuggestionField, SuggestionStatus, SuggestionValue,
};
use crate::ui::custom_entry::CustomEntryTarget;
use crate::ui::theme::Symbols;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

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

    /// List suggestions for selective item-level acceptance (T042).
    list_suggestions: Vec<ListSuggestion>,

    /// Index of the currently focused list suggestion when in list mode.
    focused_list_index: usize,

    /// Whether we're in list mode (navigating within a list).
    in_list_mode: bool,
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
            list_suggestions: Vec::new(),
            focused_list_index: 0,
            in_list_mode: false,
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
            list_suggestions: Vec::new(),
            focused_list_index: 0,
            in_list_mode: false,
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
        self.list_suggestions.clear();
        self.focused_index = 0;
        self.focused_list_index = 0;
        self.scroll_offset = 0;
        self.in_list_mode = false;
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

    // =========================================================================
    // List Mode Methods (T042-T047)
    // =========================================================================

    /// Set the list suggestions for selective item acceptance (T042).
    pub fn set_list_suggestions(&mut self, list_suggestions: Vec<ListSuggestion>) {
        self.list_suggestions = list_suggestions;
        self.focused_list_index = 0;
        self.in_list_mode = false;
    }

    /// Get a reference to the list suggestions.
    pub fn list_suggestions(&self) -> &[ListSuggestion] {
        &self.list_suggestions
    }

    /// Get a mutable reference to the list suggestions.
    pub fn list_suggestions_mut(&mut self) -> &mut Vec<ListSuggestion> {
        &mut self.list_suggestions
    }

    /// Get the currently focused list suggestion (T042).
    pub fn focused_list(&self) -> Option<&ListSuggestion> {
        self.list_suggestions.get(self.focused_list_index)
    }

    /// Get the currently focused list suggestion mutably (T042).
    pub fn focused_list_mut(&mut self) -> Option<&mut ListSuggestion> {
        self.list_suggestions.get_mut(self.focused_list_index)
    }

    /// Check if we're in list mode (navigating within a list) (T043).
    pub fn is_in_list_mode(&self) -> bool {
        self.in_list_mode
    }

    /// Enter list mode for the currently focused list suggestion (T043).
    ///
    /// Expands the focused list and enables item-level navigation.
    /// Returns false if there's no list to expand.
    pub fn enter_list_mode(&mut self) -> bool {
        if let Some(list) = self.focused_list_mut() {
            list.expanded = true;
            self.in_list_mode = true;
            true
        } else {
            false
        }
    }

    /// Exit list mode, returning to category navigation (T043).
    ///
    /// Collapses the current list and returns to navigating between suggestions.
    pub fn exit_list_mode(&mut self) {
        if let Some(list) = self.focused_list_mut() {
            list.expanded = false;
        }
        self.in_list_mode = false;
    }

    /// Move to next item within the current list (T046).
    ///
    /// Only works when in list mode.
    pub fn list_next(&mut self) {
        if self.in_list_mode
            && let Some(list) = self.focused_list_mut()
        {
            list.next_item();
        }
    }

    /// Move to previous item within the current list (T046).
    ///
    /// Only works when in list mode.
    pub fn list_prev(&mut self) {
        if self.in_list_mode
            && let Some(list) = self.focused_list_mut()
        {
            list.prev_item();
        }
    }

    /// Accept the currently focused item in list mode (T047).
    ///
    /// Only works when in list mode.
    pub fn accept_current(&mut self) {
        if self.in_list_mode
            && let Some(list) = self.focused_list_mut()
        {
            list.accept_focused();
        }
    }

    /// Reject the currently focused item in list mode (T047).
    ///
    /// Only works when in list mode.
    pub fn reject_current(&mut self) {
        if self.in_list_mode
            && let Some(list) = self.focused_list_mut()
        {
            list.reject_focused();
        }
    }

    /// Navigate to the next list suggestion (when not in list mode).
    pub fn next_list(&mut self) {
        if !self.in_list_mode && !self.list_suggestions.is_empty() {
            self.focused_list_index = (self.focused_list_index + 1) % self.list_suggestions.len();
        }
    }

    /// Navigate to the previous list suggestion (when not in list mode).
    pub fn prev_list(&mut self) {
        if !self.in_list_mode && !self.list_suggestions.is_empty() {
            self.focused_list_index = if self.focused_list_index == 0 {
                self.list_suggestions.len() - 1
            } else {
                self.focused_list_index - 1
            };
        }
    }

    /// Accept all pending items in all list suggestions (T051).
    pub fn accept_all_list_items(&mut self) {
        for list in &mut self.list_suggestions {
            list.accept_all();
        }
    }

    /// Count total pending items across all list suggestions.
    pub fn total_list_pending(&self) -> usize {
        self.list_suggestions
            .iter()
            .map(|l| l.pending_count())
            .sum()
    }

    /// Count total accepted items across all list suggestions.
    pub fn total_list_accepted(&self) -> usize {
        self.list_suggestions
            .iter()
            .map(|l| l.accepted_count())
            .sum()
    }

    /// Get the custom entry target based on current focus (T057).
    ///
    /// Returns the appropriate CustomEntryTarget for the currently focused
    /// list or suggestion. Returns None if the focused item doesn't support
    /// custom entries (e.g., Title, Description).
    pub fn custom_entry_target(&self) -> Option<CustomEntryTarget> {
        // If in list mode, use the focused list's field
        if self.in_list_mode
            && let Some(list) = self.focused_list()
        {
            return Self::field_to_target(list.field);
        }

        // If we have list suggestions and one is focused, use that
        if !self.list_suggestions.is_empty()
            && self.focused_list_index < self.list_suggestions.len()
        {
            let list = &self.list_suggestions[self.focused_list_index];
            return Self::field_to_target(list.field);
        }

        // Fall back to the focused regular suggestion
        if let Some(suggestion) = self.focused_suggestion() {
            return Self::field_to_target(suggestion.field);
        }

        None
    }

    /// Convert a SuggestionField to CustomEntryTarget.
    ///
    /// Returns None for fields that don't support custom entry (Title, Description).
    fn field_to_target(field: SuggestionField) -> Option<CustomEntryTarget> {
        match field {
            SuggestionField::Tags => Some(CustomEntryTarget::Tags),
            SuggestionField::People => Some(CustomEntryTarget::People),
            SuggestionField::Companies => Some(CustomEntryTarget::Companies),
            SuggestionField::Title | SuggestionField::Description => None,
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
        Line::from(Span::styled(display, Style::default().fg(Color::Red)))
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
            Style::default().fg(base_color).add_modifier(Modifier::BOLD)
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

    // =========================================================================
    // List Rendering Methods (T044-T045)
    // =========================================================================

    /// Build display lines for list suggestions with individual items (T044).
    pub fn build_list_suggestion_lines(&self) -> Vec<Line<'static>> {
        let mut lines = Vec::new();

        for (list_idx, list) in self.list_suggestions.iter().enumerate() {
            let is_list_focused =
                list_idx == self.focused_list_index && self.is_focused && !self.in_list_mode;

            // Header line with field name and expand/collapse indicator (T045)
            lines.push(self.build_list_header_line(list, is_list_focused));

            // Show items if expanded
            if list.expanded {
                for (item_idx, item) in list.items.iter().enumerate() {
                    let is_item_focused = self.in_list_mode
                        && list_idx == self.focused_list_index
                        && item_idx == list.focused_index;

                    lines.push(self.build_list_item_line(item, is_item_focused));
                }
            } else {
                // Show summary when collapsed
                let summary = format!(
                    "      {} items ({} accepted, {} pending)",
                    list.len(),
                    list.accepted_count(),
                    list.pending_count()
                );
                lines.push(Line::from(Span::styled(
                    summary,
                    Style::default().fg(Color::DarkGray),
                )));
            }

            // Separator between lists
            lines.push(Line::from(""));
        }

        lines
    }

    /// Build the header line for a list suggestion with expand/collapse indicator (T045).
    fn build_list_header_line(&self, list: &ListSuggestion, is_focused: bool) -> Line<'static> {
        let field_style = if is_focused {
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().add_modifier(Modifier::BOLD)
        };

        let focus_indicator = if is_focused { "> " } else { "  " };

        // Expand/collapse indicator (T045)
        let expand_indicator = if list.expanded {
            if self.symbols.ascii_only {
                "[-]"
            } else {
                "▼"
            }
        } else if self.symbols.ascii_only {
            "[+]"
        } else {
            "▶"
        };

        Line::from(vec![
            Span::styled(focus_indicator, Style::default().fg(Color::Cyan)),
            Span::styled(
                expand_indicator.to_string(),
                Style::default().fg(Color::Gray),
            ),
            Span::raw(" "),
            Span::styled(list.field.display_name().to_string(), field_style),
            Span::styled(
                format!(" ({}/{})", list.accepted_count(), list.len()),
                Style::default().fg(Color::DarkGray),
            ),
        ])
    }

    /// Build a line for an individual list item with status icon (T044).
    fn build_list_item_line(
        &self,
        item: &crate::models::SuggestionItem,
        is_focused: bool,
    ) -> Line<'static> {
        use crate::models::ItemSource;

        let focus_indicator = if is_focused { "  > " } else { "    " };

        // Status icon based on item state
        let (status_symbol, status_color) = if item.is_accepted() {
            (
                if self.symbols.ascii_only {
                    "[v]"
                } else {
                    "✓"
                },
                Color::Green,
            )
        } else if item.is_rejected() {
            (
                if self.symbols.ascii_only {
                    "[x]"
                } else {
                    "✗"
                },
                Color::Red,
            )
        } else {
            (
                if self.symbols.ascii_only {
                    "[ ]"
                } else {
                    "○"
                },
                Color::Yellow,
            )
        };

        // Source indicator
        let source_indicator = match item.source {
            ItemSource::Existing => "(existing)",
            ItemSource::LlmSuggested => "(AI)",
            ItemSource::UserAdded => "(custom)",
        };

        let value_style = if is_focused {
            Style::default().add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };

        Line::from(vec![
            Span::styled(focus_indicator, Style::default().fg(Color::Cyan)),
            Span::styled(status_symbol.to_string(), Style::default().fg(status_color)),
            Span::raw(" "),
            Span::styled(item.value.clone(), value_style),
            Span::styled(
                format!(" {}", source_indicator),
                Style::default()
                    .fg(Color::DarkGray)
                    .add_modifier(Modifier::ITALIC),
            ),
        ])
    }

    /// Render the list suggestions panel (alternative view with item-level navigation).
    pub fn render_list_view(&self, frame: &mut Frame, area: Rect) {
        if area.width == 0 || area.height == 0 {
            return;
        }

        let border_style = if self.is_focused {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default().fg(Color::Gray)
        };

        let title = if self.list_suggestions.is_empty() {
            "Items".to_string()
        } else {
            let mode_indicator = if self.in_list_mode { " [ITEMS]" } else { "" };
            format!(
                "Items ({}/{} pending){}",
                self.total_list_pending(),
                self.total_list_accepted() + self.total_list_pending(),
                mode_indicator
            )
        };

        let block = Block::default()
            .borders(Borders::ALL)
            .title(title)
            .border_style(border_style);

        let inner = block.inner(area);
        frame.render_widget(block, area);

        if self.list_suggestions.is_empty() {
            let empty_msg = Paragraph::new(Line::from(Span::styled(
                "No list items available",
                Style::default().fg(Color::DarkGray),
            )));
            frame.render_widget(empty_msg, inner);
            return;
        }

        let lines = self.build_list_suggestion_lines();

        let paragraph = Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((self.scroll_offset as u16, 0));

        frame.render_widget(paragraph, inner);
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
        panel.set_suggestions(vec![create_test_suggestion(0, SuggestionField::Title)]);
        panel.next();

        panel.clear();
        assert!(panel.is_empty());
        assert_eq!(panel.focused_index(), 0);
    }

    // =========================================================================
    // List Mode Tests (T052)
    // =========================================================================

    fn create_test_list_suggestions() -> Vec<ListSuggestion> {
        vec![
            ListSuggestion::from_existing_and_suggestions(
                SuggestionField::Tags,
                &["existing-tag".to_string()],
                &["suggested-tag-1".to_string(), "suggested-tag-2".to_string()],
            ),
            ListSuggestion::from_existing_and_suggestions(
                SuggestionField::People,
                &[],
                &["Person A".to_string(), "Person B".to_string()],
            ),
        ]
    }

    #[test]
    fn test_list_mode_enter_exit() {
        let mut panel = SuggestionsPanel::new();
        panel.set_list_suggestions(create_test_list_suggestions());

        // Should not be in list mode initially
        assert!(!panel.is_in_list_mode());

        // Enter list mode
        assert!(panel.enter_list_mode());
        assert!(panel.is_in_list_mode());
        assert!(panel.focused_list().unwrap().expanded);

        // Exit list mode
        panel.exit_list_mode();
        assert!(!panel.is_in_list_mode());
        assert!(!panel.focused_list().unwrap().expanded);
    }

    #[test]
    fn test_list_navigation() {
        let mut panel = SuggestionsPanel::new();
        panel.set_list_suggestions(create_test_list_suggestions());

        // Navigate between lists (not in list mode)
        assert_eq!(panel.focused_list().unwrap().field, SuggestionField::Tags);
        panel.next_list();
        assert_eq!(panel.focused_list().unwrap().field, SuggestionField::People);
        panel.next_list();
        assert_eq!(panel.focused_list().unwrap().field, SuggestionField::Tags); // wraps
    }

    #[test]
    fn test_list_item_navigation() {
        let mut panel = SuggestionsPanel::new();
        panel.set_list_suggestions(create_test_list_suggestions());
        panel.enter_list_mode();

        let list = panel.focused_list().unwrap();
        assert_eq!(list.focused_item().unwrap().value, "existing-tag");

        panel.list_next();
        let list = panel.focused_list().unwrap();
        assert_eq!(list.focused_item().unwrap().value, "suggested-tag-1");

        panel.list_next();
        let list = panel.focused_list().unwrap();
        assert_eq!(list.focused_item().unwrap().value, "suggested-tag-2");
    }

    #[test]
    fn test_list_item_accept_reject() {
        let mut panel = SuggestionsPanel::new();
        panel.set_list_suggestions(create_test_list_suggestions());
        panel.enter_list_mode();

        // Move to first suggested item (second item overall, since first is existing)
        panel.list_next();

        let list = panel.focused_list().unwrap();
        let item = list.focused_item().unwrap();
        assert!(item.is_pending());

        // Accept the item
        panel.accept_current();
        let list = panel.focused_list().unwrap();
        let item = list.focused_item().unwrap();
        assert!(item.is_accepted());

        // Move to next and reject
        panel.list_next();
        panel.reject_current();
        let list = panel.focused_list().unwrap();
        let item = list.focused_item().unwrap();
        assert!(item.is_rejected());
    }

    #[test]
    fn test_accept_all_list_items() {
        let mut panel = SuggestionsPanel::new();
        panel.set_list_suggestions(create_test_list_suggestions());

        // Initially we have pending items
        assert!(panel.total_list_pending() > 0);

        panel.accept_all_list_items();

        // All items should now be accepted
        assert_eq!(panel.total_list_pending(), 0);
    }

    #[test]
    fn test_list_mode_does_not_navigate_between_lists() {
        let mut panel = SuggestionsPanel::new();
        panel.set_list_suggestions(create_test_list_suggestions());
        panel.enter_list_mode();

        // When in list mode, next_list should not change the focused list
        let original_field = panel.focused_list().unwrap().field;
        panel.next_list();
        assert_eq!(panel.focused_list().unwrap().field, original_field);
    }

    #[test]
    fn test_custom_entry_target() {
        let mut panel = SuggestionsPanel::new();

        // Empty panel should return None
        assert!(panel.custom_entry_target().is_none());

        // Set up list suggestions
        panel.set_list_suggestions(create_test_list_suggestions());

        // Should return target based on focused list (Tags is first)
        let target = panel.custom_entry_target();
        assert!(target.is_some());
        assert_eq!(target.unwrap(), CustomEntryTarget::Tags);

        // Navigate to People list
        panel.next_list();
        let target = panel.custom_entry_target();
        assert_eq!(target.unwrap(), CustomEntryTarget::People);

        // Enter list mode - should still return correct target
        panel.enter_list_mode();
        let target = panel.custom_entry_target();
        assert_eq!(target.unwrap(), CustomEntryTarget::People);
    }

    #[test]
    fn test_custom_entry_target_with_regular_suggestions() {
        let mut panel = SuggestionsPanel::new();

        // Set up regular suggestions (no lists)
        panel.set_suggestions(vec![
            create_test_suggestion(0, SuggestionField::Title),
            create_test_suggestion(1, SuggestionField::Tags),
        ]);

        // Title doesn't support custom entry
        assert!(panel.custom_entry_target().is_none());

        // Navigate to Tags - should support custom entry
        panel.next();
        let target = panel.custom_entry_target();
        assert!(target.is_some());
        assert_eq!(target.unwrap(), CustomEntryTarget::Tags);
    }
}
