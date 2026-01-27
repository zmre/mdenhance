//! Status bar widget for the TUI application.
//!
//! Displays current mode, file count, loading state, and messages.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

/// Status bar state and rendering.
#[derive(Debug, Clone)]
pub struct StatusBar {
    /// Current application mode name.
    pub mode: String,

    /// Total file count.
    pub file_count: usize,

    /// Number of visible files (after filtering).
    pub visible_count: usize,

    /// Whether something is loading.
    pub loading: bool,

    /// Loading message (if loading).
    pub loading_message: Option<String>,

    /// Transient message to display.
    pub message: Option<String>,

    /// Message type (for styling).
    pub message_type: MessageType,

    /// Search query (when in search mode).
    pub search_query: Option<String>,

    /// Current file name.
    pub current_file: Option<String>,

    /// Whether there are unsaved changes.
    pub dirty: bool,

    /// Queue progress: current position (1-indexed for display).
    pub queue_position: Option<usize>,

    /// Queue progress: total count.
    pub queue_total: Option<usize>,

    /// Number of marked files in file tree.
    pub marked_count: usize,

    /// Current compute device display string.
    pub compute_device: Option<String>,

    /// Current model display name.
    pub current_model: Option<String>,

    /// Whether mock LLM mode is active.
    pub is_mock_mode: bool,
}

/// Type of status message for styling.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MessageType {
    /// Normal informational message.
    #[default]
    Info,
    /// Success message.
    Success,
    /// Warning message.
    Warning,
    /// Error message.
    Error,
}

impl Default for StatusBar {
    fn default() -> Self {
        Self {
            mode: "BROWSE".to_string(),
            file_count: 0,
            visible_count: 0,
            loading: false,
            loading_message: None,
            message: None,
            message_type: MessageType::Info,
            search_query: None,
            current_file: None,
            dirty: false,
            queue_position: None,
            queue_total: None,
            marked_count: 0,
            compute_device: None,
            current_model: None,
            is_mock_mode: false,
        }
    }
}

impl StatusBar {
    /// Create a new status bar with default values.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the current mode.
    pub fn set_mode(&mut self, mode: &str) {
        self.mode = mode.to_string();
    }

    /// Set the file counts.
    pub fn set_counts(&mut self, total: usize, visible: usize) {
        self.file_count = total;
        self.visible_count = visible;
    }

    /// Set loading state.
    pub fn set_loading(&mut self, loading: bool, message: Option<&str>) {
        self.loading = loading;
        self.loading_message = message.map(|s| s.to_string());
    }

    /// Set a transient message.
    pub fn set_message(&mut self, message: &str, msg_type: MessageType) {
        self.message = Some(message.to_string());
        self.message_type = msg_type;
    }

    /// Clear the transient message.
    pub fn clear_message(&mut self) {
        self.message = None;
    }

    /// Set search query (for search mode display).
    pub fn set_search(&mut self, query: Option<&str>) {
        self.search_query = query.map(|s| s.to_string());
    }

    /// Set current file name.
    pub fn set_current_file(&mut self, name: Option<&str>) {
        self.current_file = name.map(|s| s.to_string());
    }

    /// Set dirty flag.
    pub fn set_dirty(&mut self, dirty: bool) {
        self.dirty = dirty;
    }

    /// Set queue progress display.
    pub fn set_queue_progress(&mut self, position: Option<usize>, total: Option<usize>) {
        self.queue_position = position;
        self.queue_total = total;
    }

    /// Clear queue progress display.
    pub fn clear_queue_progress(&mut self) {
        self.queue_position = None;
        self.queue_total = None;
    }

    /// Set marked files count.
    pub fn set_marked_count(&mut self, count: usize) {
        self.marked_count = count;
    }

    /// Set compute device display string.
    pub fn set_compute_device(&mut self, device: Option<&str>) {
        self.compute_device = device.map(|s| s.to_string());
    }

    /// Set current model display name.
    pub fn set_current_model(&mut self, model: Option<&str>) {
        self.current_model = model.map(|s| s.to_string());
    }

    /// Set mock mode indicator.
    pub fn set_mock_mode(&mut self, is_mock: bool) {
        self.is_mock_mode = is_mock;
    }

    /// Render the status bar.
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let spans = self.build_spans();
        let line = Line::from(spans);

        let paragraph =
            Paragraph::new(line).style(Style::default().bg(Color::DarkGray).fg(Color::White));

        frame.render_widget(paragraph, area);
    }

    /// Build the spans for the status bar content.
    fn build_spans(&self) -> Vec<Span<'static>> {
        let mut spans = Vec::new();

        // Mode indicator with background color
        let mode_style = self.mode_style();
        spans.push(Span::styled(format!(" {} ", self.mode), mode_style));

        // Mock mode indicator (highly visible warning)
        if self.is_mock_mode {
            spans.push(Span::raw(" "));
            spans.push(Span::styled(
                " MOCK ",
                Style::default()
                    .bg(Color::Red)
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ));
        }

        // Separator
        spans.push(Span::raw(" "));

        // Queue progress (if in queue mode)
        if let (Some(pos), Some(total)) = (self.queue_position, self.queue_total) {
            let remaining = total.saturating_sub(pos);
            spans.push(Span::styled(
                format!("[Queue] {}/{}", pos, total),
                Style::default()
                    .fg(Color::Magenta)
                    .add_modifier(Modifier::BOLD),
            ));
            spans.push(Span::styled(
                format!(" | {} remaining", remaining),
                Style::default().fg(Color::Magenta),
            ));
            spans.push(Span::raw(" "));
        }

        // Marked files count (if any)
        if self.marked_count > 0 {
            spans.push(Span::styled(
                format!("[{} marked]", self.marked_count),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ));
            spans.push(Span::raw(" "));
        }

        // Search query (if in search mode)
        if let Some(ref query) = self.search_query {
            spans.push(Span::styled(
                format!("/{} ", query),
                Style::default().fg(Color::Yellow),
            ));
        }

        // File counts
        let count_text = if self.visible_count == self.file_count {
            format!("{} files", self.file_count)
        } else {
            format!("{}/{} files", self.visible_count, self.file_count)
        };
        spans.push(Span::raw(count_text));

        // Current file
        if let Some(ref name) = self.current_file {
            spans.push(Span::raw(" | "));
            spans.push(Span::styled(
                name.clone(),
                Style::default().add_modifier(Modifier::BOLD),
            ));
        }

        // Dirty indicator
        if self.dirty {
            spans.push(Span::styled(
                " [modified]",
                Style::default().fg(Color::Yellow),
            ));
        }

        // Loading indicator
        if self.loading {
            spans.push(Span::raw(" | "));
            let loading_text = self.loading_message.as_deref().unwrap_or("Loading...");
            spans.push(Span::styled(
                loading_text.to_string(),
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ));
        }

        // Message
        if let Some(ref message) = self.message {
            spans.push(Span::raw(" | "));
            spans.push(Span::styled(message.clone(), self.message_style()));
        }

        // Compute device indicator
        if let Some(ref device) = self.compute_device {
            spans.push(Span::raw(" | "));
            let (icon, color) = if device.starts_with("GPU") {
                ("", Color::Green)
            } else {
                ("", Color::Yellow)
            };
            spans.push(Span::styled(
                format!("{} {}", icon, device),
                Style::default().fg(color),
            ));
        }

        // Current model indicator
        if let Some(ref model) = self.current_model {
            spans.push(Span::raw(" | "));
            spans.push(Span::styled(
                format!("Model: {}", model),
                Style::default().fg(Color::Cyan),
            ));
        }

        // Help hint (right-aligned would need more complex handling)
        spans.push(Span::raw(" | Press ? for help"));

        spans
    }

    /// Get the style for the mode indicator.
    fn mode_style(&self) -> Style {
        let bg_color = match self.mode.as_str() {
            "BROWSE" => Color::Blue,
            "REVIEW" => Color::Green,
            "EDIT" => Color::Magenta,
            "SEARCH" => Color::Yellow,
            "CONFIRM" => Color::Red,
            "HELP" => Color::Cyan,
            "QUEUE" => Color::LightMagenta,
            "SUMMARY" => Color::LightGreen,
            _ => Color::Gray,
        };

        Style::default()
            .bg(bg_color)
            .fg(Color::White)
            .add_modifier(Modifier::BOLD)
    }

    /// Get the style for the message based on type.
    fn message_style(&self) -> Style {
        match self.message_type {
            MessageType::Info => Style::default().fg(Color::White),
            MessageType::Success => Style::default().fg(Color::Green),
            MessageType::Warning => Style::default().fg(Color::Yellow),
            MessageType::Error => Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_status_bar_default() {
        let status = StatusBar::default();
        assert_eq!(status.mode, "BROWSE");
        assert_eq!(status.file_count, 0);
        assert!(!status.loading);
        assert!(status.message.is_none());
    }

    #[test]
    fn test_set_mode() {
        let mut status = StatusBar::new();
        status.set_mode("REVIEW");
        assert_eq!(status.mode, "REVIEW");
    }

    #[test]
    fn test_set_counts() {
        let mut status = StatusBar::new();
        status.set_counts(100, 50);
        assert_eq!(status.file_count, 100);
        assert_eq!(status.visible_count, 50);
    }

    #[test]
    fn test_set_loading() {
        let mut status = StatusBar::new();
        status.set_loading(true, Some("Analyzing..."));
        assert!(status.loading);
        assert_eq!(status.loading_message, Some("Analyzing...".to_string()));

        status.set_loading(false, None);
        assert!(!status.loading);
        assert!(status.loading_message.is_none());
    }

    #[test]
    fn test_set_message() {
        let mut status = StatusBar::new();
        status.set_message("File saved", MessageType::Success);
        assert_eq!(status.message, Some("File saved".to_string()));
        assert_eq!(status.message_type, MessageType::Success);

        status.clear_message();
        assert!(status.message.is_none());
    }

    #[test]
    fn test_build_spans() {
        let mut status = StatusBar::new();
        status.set_counts(42, 42);
        status.set_current_file(Some("test.md"));

        let spans = status.build_spans();
        assert!(!spans.is_empty());
    }

    #[test]
    fn test_dirty_indicator() {
        let mut status = StatusBar::new();
        status.set_dirty(true);
        assert!(status.dirty);

        let spans = status.build_spans();
        let text: String = spans.iter().map(|s| s.content.to_string()).collect();
        assert!(text.contains("[modified]"));
    }

    #[test]
    fn test_queue_progress() {
        let mut status = StatusBar::new();
        status.set_queue_progress(Some(3), Some(10));

        assert_eq!(status.queue_position, Some(3));
        assert_eq!(status.queue_total, Some(10));

        let spans = status.build_spans();
        let text: String = spans.iter().map(|s| s.content.to_string()).collect();
        assert!(text.contains("[Queue] 3/10"));
        assert!(text.contains("7 remaining"));

        status.clear_queue_progress();
        assert!(status.queue_position.is_none());
        assert!(status.queue_total.is_none());
    }

    #[test]
    fn test_marked_count() {
        let mut status = StatusBar::new();
        status.set_marked_count(5);
        assert_eq!(status.marked_count, 5);

        let spans = status.build_spans();
        let text: String = spans.iter().map(|s| s.content.to_string()).collect();
        assert!(text.contains("[5 marked]"));
    }

    #[test]
    fn test_mock_mode_indicator() {
        let mut status = StatusBar::new();
        assert!(!status.is_mock_mode);

        // Mock mode off - should not show indicator
        let spans = status.build_spans();
        let text: String = spans.iter().map(|s| s.content.to_string()).collect();
        assert!(!text.contains("MOCK"));

        // Mock mode on - should show indicator
        status.set_mock_mode(true);
        assert!(status.is_mock_mode);

        let spans = status.build_spans();
        let text: String = spans.iter().map(|s| s.content.to_string()).collect();
        assert!(text.contains("MOCK"));
    }
}
