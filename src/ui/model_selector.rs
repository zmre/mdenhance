//! Model selection overlay for choosing LLM models.
//!
//! This module provides the UI for selecting which LLM model to use
//! for metadata extraction and suggestions.

use crate::models::{ModelInfo, ModelLoadingState};
use crate::services::ModelRegistry;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, Paragraph};

/// State for the model selection overlay.
#[derive(Debug, Clone)]
pub struct ModelSelectorState {
    /// Available models
    pub models: Vec<ModelInfo>,

    /// Currently selected index in the list
    pub selected_index: usize,

    /// Currently active model ID (for highlighting)
    pub active_model_id: String,

    /// Whether the overlay is visible
    pub visible: bool,
}

impl ModelSelectorState {
    /// Create a new selector state from the registry.
    pub fn new(registry: &ModelRegistry, active_model_id: &str) -> Self {
        let models = registry.all().to_vec();
        let selected_index = models
            .iter()
            .position(|m| m.id == active_model_id)
            .unwrap_or(0);

        Self {
            models,
            selected_index,
            active_model_id: active_model_id.to_string(),
            visible: false,
        }
    }

    /// Show the overlay.
    pub fn show(&mut self) {
        self.visible = true;
    }

    /// Hide the overlay.
    pub fn hide(&mut self) {
        self.visible = false;
    }

    /// Toggle overlay visibility.
    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    /// Move selection up.
    pub fn select_previous(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    /// Move selection down.
    pub fn select_next(&mut self) {
        if self.selected_index < self.models.len().saturating_sub(1) {
            self.selected_index += 1;
        }
    }

    /// Get the currently highlighted model.
    pub fn selected_model(&self) -> &ModelInfo {
        &self.models[self.selected_index]
    }

    /// Update the active model ID (after selection is confirmed).
    pub fn set_active_model(&mut self, model_id: &str) {
        self.active_model_id = model_id.to_string();
    }

    /// Check if the selected model is the currently active model.
    pub fn is_selected_active(&self) -> bool {
        self.selected_model().id == self.active_model_id
    }
}

/// Render the model selection overlay.
pub fn render_model_selector(
    frame: &mut Frame,
    state: &ModelSelectorState,
    loading_state: &ModelLoadingState,
    area: Rect,
) {
    if !state.visible {
        return;
    }

    // Calculate centered popup area (60% width, 70% height)
    let popup_area = centered_rect(60, 70, area);

    // Clear the background
    frame.render_widget(Clear, popup_area);

    // Create the list items
    let items: Vec<ListItem> = state
        .models
        .iter()
        .enumerate()
        .map(|(idx, model)| {
            let is_selected = idx == state.selected_index;
            let is_active = model.id == state.active_model_id;

            create_model_list_item(model, is_selected, is_active)
        })
        .collect();

    // Create the list with border
    let title = create_title(loading_state);
    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan))
                .title(title)
                .title_alignment(Alignment::Center),
        )
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        );

    frame.render_widget(list, popup_area);

    // Render help text at the bottom
    render_help_footer(frame, popup_area);
}

/// Create a list item for a model.
fn create_model_list_item(
    model: &ModelInfo,
    is_selected: bool,
    is_active: bool,
) -> ListItem<'static> {
    let mut spans = Vec::new();

    // Selection indicator
    let indicator = if is_selected { "> " } else { "  " };
    spans.push(Span::raw(indicator.to_string()));

    // Active indicator
    if is_active {
        spans.push(Span::styled(
            "[*] ",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ));
    } else {
        spans.push(Span::raw("    "));
    }

    // Model display name
    let name_style = if is_selected {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    spans.push(Span::styled(model.display_name.clone(), name_style));

    // Parameter count
    spans.push(Span::styled(
        format!(" ({})", model.parameters),
        Style::default().fg(Color::DarkGray),
    ));

    // Default indicator
    if model.is_default {
        spans.push(Span::styled(" [default]", Style::default().fg(Color::Blue)));
    }

    // Auth required indicator
    if model.requires_auth {
        spans.push(Span::styled(" [auth]", Style::default().fg(Color::Yellow)));
    }

    // Memory requirements
    spans.push(Span::styled(
        format!(
            " - RAM: {}GB, VRAM: {}GB",
            model.min_ram_gb, model.min_vram_gb
        ),
        Style::default().fg(Color::DarkGray),
    ));

    // Second line: description
    let line1 = Line::from(spans);
    let line2 = Line::from(vec![
        Span::raw("      "),
        Span::styled(model.description.clone(), Style::default().fg(Color::Gray)),
    ]);

    ListItem::new(vec![line1, line2])
}

/// Create the title with loading state.
fn create_title(loading_state: &ModelLoadingState) -> String {
    match loading_state {
        ModelLoadingState::Loading {
            model_id,
            progress,
            status,
        } => {
            if let Some(pct) = progress {
                format!(
                    " Model Selection - Loading {} ({:.0}%): {} ",
                    model_id,
                    pct * 100.0,
                    status
                )
            } else {
                format!(" Model Selection - Loading {}: {} ", model_id, status)
            }
        }
        ModelLoadingState::Error { message, .. } => {
            format!(" Model Selection - Error: {} ", message)
        }
        _ => " Select Model ".to_string(),
    }
}

/// Render help footer at the bottom of the popup.
fn render_help_footer(frame: &mut Frame, popup_area: Rect) {
    let help_text = "j/k: Navigate | Enter: Select | Esc: Cancel";
    let help = Paragraph::new(help_text)
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center);

    // Position at bottom of popup
    let help_area = Rect {
        x: popup_area.x,
        y: popup_area.y + popup_area.height - 1,
        width: popup_area.width,
        height: 1,
    };

    frame.render_widget(help, help_area);
}

/// Create a centered rectangle within the given area.
fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let popup_layout = Layout::vertical([
        Constraint::Percentage((100 - percent_y) / 2),
        Constraint::Percentage(percent_y),
        Constraint::Percentage((100 - percent_y) / 2),
    ])
    .split(area);

    Layout::horizontal([
        Constraint::Percentage((100 - percent_x) / 2),
        Constraint::Percentage(percent_x),
        Constraint::Percentage((100 - percent_x) / 2),
    ])
    .split(popup_layout[1])[1]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_registry() -> ModelRegistry {
        ModelRegistry::default()
    }

    #[test]
    fn test_new_selector_state() {
        let registry = create_test_registry();
        let state = ModelSelectorState::new(&registry, "qwen2.5-3b");

        assert_eq!(state.models.len(), 6);
        assert_eq!(state.selected_index, 0);
        assert_eq!(state.active_model_id, "qwen2.5-3b");
        assert!(!state.visible);
    }

    #[test]
    fn test_new_selector_with_different_active() {
        let registry = create_test_registry();
        let state = ModelSelectorState::new(&registry, "phi-3.5-mini");

        // Should select the active model's index
        assert_eq!(state.selected_index, 1);
    }

    #[test]
    fn test_show_hide() {
        let registry = create_test_registry();
        let mut state = ModelSelectorState::new(&registry, "qwen2.5-3b");

        assert!(!state.visible);

        state.show();
        assert!(state.visible);

        state.hide();
        assert!(!state.visible);
    }

    #[test]
    fn test_toggle() {
        let registry = create_test_registry();
        let mut state = ModelSelectorState::new(&registry, "qwen2.5-3b");

        assert!(!state.visible);

        state.toggle();
        assert!(state.visible);

        state.toggle();
        assert!(!state.visible);
    }

    #[test]
    fn test_select_previous() {
        let registry = create_test_registry();
        let mut state = ModelSelectorState::new(&registry, "phi-3.5-mini");

        assert_eq!(state.selected_index, 1);

        state.select_previous();
        assert_eq!(state.selected_index, 0);

        // Should not go below 0
        state.select_previous();
        assert_eq!(state.selected_index, 0);
    }

    #[test]
    fn test_select_next() {
        let registry = create_test_registry();
        let mut state = ModelSelectorState::new(&registry, "qwen2.5-3b");

        assert_eq!(state.selected_index, 0);

        state.select_next();
        assert_eq!(state.selected_index, 1);

        // Go to last
        for _ in 0..10 {
            state.select_next();
        }
        assert_eq!(state.selected_index, 5); // Last item (6 models, 0-indexed)
    }

    #[test]
    fn test_selected_model() {
        let registry = create_test_registry();
        let mut state = ModelSelectorState::new(&registry, "qwen2.5-3b");

        assert_eq!(state.selected_model().id, "qwen2.5-3b");

        state.select_next();
        assert_eq!(state.selected_model().id, "phi-3.5-mini");
    }

    #[test]
    fn test_set_active_model() {
        let registry = create_test_registry();
        let mut state = ModelSelectorState::new(&registry, "qwen2.5-3b");

        state.set_active_model("phi-3.5-mini");
        assert_eq!(state.active_model_id, "phi-3.5-mini");
    }

    #[test]
    fn test_is_selected_active() {
        let registry = create_test_registry();
        let mut state = ModelSelectorState::new(&registry, "qwen2.5-3b");

        assert!(state.is_selected_active());

        state.select_next();
        assert!(!state.is_selected_active());
    }

    #[test]
    fn test_create_title_idle() {
        let state = ModelLoadingState::Idle;
        assert_eq!(create_title(&state), " Select Model ");
    }

    #[test]
    fn test_create_title_loading() {
        let state = ModelLoadingState::loading("test/model");
        let title = create_title(&state);
        assert!(title.contains("Loading"));
        assert!(title.contains("test/model"));
    }

    #[test]
    fn test_create_title_loading_with_progress() {
        let state = ModelLoadingState::loading_with_progress("test/model", 0.5, "Downloading");
        let title = create_title(&state);
        assert!(title.contains("50%"));
    }

    #[test]
    fn test_create_title_error() {
        let state = ModelLoadingState::error("test/model", "Network error");
        let title = create_title(&state);
        assert!(title.contains("Error"));
        assert!(title.contains("Network error"));
    }
}
