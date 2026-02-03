//! Move preview modal for displaying file move operation details.
//!
//! Shows a detailed preview of a pending file move operation including:
//! - Source and destination paths (diff-style display)
//! - List of files with references that need updating
//! - List of assets that will move with the file
//! - Confirmation/cancel instructions

use crate::services::MoveOperation;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};

/// State for the move preview modal.
#[derive(Debug, Clone)]
pub struct MovePreviewState {
    /// The prepared move operation with all details.
    pub operation: MoveOperation,

    /// Current scroll offset for long content.
    pub scroll_offset: usize,

    /// Whether the move is currently being executed.
    pub is_executing: bool,
}

impl MovePreviewState {
    /// Create a new move preview state.
    pub fn new(operation: MoveOperation) -> Self {
        Self {
            operation,
            scroll_offset: 0,
            is_executing: false,
        }
    }

    /// Scroll the preview down.
    pub fn scroll_down(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_add(1);
    }

    /// Scroll the preview up.
    pub fn scroll_up(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_sub(1);
    }

    /// Reset scroll position.
    pub fn reset_scroll(&mut self) {
        self.scroll_offset = 0;
    }

    /// Mark as executing.
    pub fn set_executing(&mut self, executing: bool) {
        self.is_executing = executing;
    }

    /// Get the source path display string.
    pub fn source_display(&self) -> String {
        self.operation.source.display().to_string()
    }

    /// Get the destination path display string.
    pub fn destination_display(&self) -> String {
        self.operation.destination.display().to_string()
    }

    /// Get count of affected references.
    pub fn affected_count(&self) -> usize {
        self.operation.affected_references.len()
    }

    /// Get count of assets to move.
    pub fn assets_count(&self) -> usize {
        self.operation.assets_to_move.len()
    }
}

/// Render the move preview modal.
pub fn render_move_preview(frame: &mut Frame, state: &MovePreviewState, area: Rect) {
    // Calculate modal size - 70% width, up to 80% height
    let popup_area = centered_rect(70, 80, area);

    // Clear the background
    frame.render_widget(Clear, popup_area);

    // Build content lines
    let mut lines: Vec<Line<'static>> = Vec::new();

    // Title section
    if state.is_executing {
        lines.push(Line::from(Span::styled(
            "Moving file...",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )));
    } else {
        lines.push(Line::from(Span::styled(
            "Move Preview",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )));
    }
    lines.push(Line::from(""));

    // Source and destination paths (diff-style)
    lines.push(Line::from(Span::styled(
        "File Path Change:",
        Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
    )));
    lines.push(Line::from(""));

    // Source path (red, with - prefix)
    lines.push(Line::from(vec![
        Span::styled("- ", Style::default().fg(Color::Red)),
        Span::styled(
            state.source_display(),
            Style::default()
                .fg(Color::Red)
                .add_modifier(Modifier::BOLD),
        ),
    ]));

    // Destination path (green, with + prefix)
    lines.push(Line::from(vec![
        Span::styled("+ ", Style::default().fg(Color::Green)),
        Span::styled(
            state.destination_display(),
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ),
    ]));
    lines.push(Line::from(""));

    // Affected references section
    let affected_refs = &state.operation.affected_references;
    if !affected_refs.is_empty() {
        lines.push(Line::from(Span::styled(
            format!("References to Update ({}):", affected_refs.len()),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
        )));
        lines.push(Line::from(""));

        for affected in affected_refs.iter() {
            // Source file name
            let file_name = affected
                .source_file
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown");

            lines.push(Line::from(vec![
                Span::styled("  ", Style::default()),
                Span::styled(
                    file_name.to_string(),
                    Style::default()
                        .fg(Color::White)
                        .add_modifier(Modifier::BOLD),
                ),
            ]));

            // Current link (red)
            lines.push(Line::from(vec![
                Span::styled("    - ", Style::default().fg(Color::Red)),
                Span::styled(
                    affected.current_link.clone(),
                    Style::default().fg(Color::Red),
                ),
            ]));

            // Updated link (green)
            lines.push(Line::from(vec![
                Span::styled("    + ", Style::default().fg(Color::Green)),
                Span::styled(
                    affected.updated_link.clone(),
                    Style::default().fg(Color::Green),
                ),
            ]));
        }
        lines.push(Line::from(""));
    }

    // Assets to move section
    let assets = &state.operation.assets_to_move;
    if !assets.is_empty() {
        lines.push(Line::from(Span::styled(
            format!("Assets Moving with File ({}):", assets.len()),
            Style::default()
                .fg(Color::Magenta)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
        )));
        lines.push(Line::from(""));

        for asset in assets.iter() {
            let source_name = asset
                .source
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown");

            let dest_name = asset
                .destination
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown");

            // Asset source (red)
            lines.push(Line::from(vec![
                Span::styled("  - ", Style::default().fg(Color::Red)),
                Span::styled(source_name.to_string(), Style::default().fg(Color::Red)),
            ]));

            // Asset destination (green)
            lines.push(Line::from(vec![
                Span::styled("  + ", Style::default().fg(Color::Green)),
                Span::styled(dest_name.to_string(), Style::default().fg(Color::Green)),
            ]));
        }
        lines.push(Line::from(""));
    }

    // Summary line
    if affected_refs.is_empty() && assets.is_empty() {
        lines.push(Line::from(Span::styled(
            "No references or assets affected.",
            Style::default().fg(Color::DarkGray),
        )));
        lines.push(Line::from(""));
    }

    // Footer with instructions
    lines.push(Line::from(""));
    if state.is_executing {
        lines.push(Line::from(Span::styled(
            "Please wait...",
            Style::default().fg(Color::Cyan),
        )));
    } else {
        lines.push(Line::from(vec![
            Span::styled(
                "Enter",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Confirm   "),
            Span::styled(
                "Esc",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::raw(" Cancel   "),
            Span::styled("j/k", Style::default().fg(Color::Cyan)),
            Span::raw(" Scroll"),
        ]));
    }

    // Create the block with border
    let title = if state.is_executing {
        " Moving... "
    } else {
        " Move Preview "
    };

    let border_color = if state.is_executing {
        Color::Cyan
    } else {
        Color::Yellow
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .title_alignment(Alignment::Center)
        .border_style(Style::default().fg(border_color));

    // Create paragraph with scroll
    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false })
        .scroll((state.scroll_offset as u16, 0));

    frame.render_widget(paragraph, popup_area);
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
    use crate::models::AffectedReference;
    use crate::services::AssetMove;
    use std::path::PathBuf;

    fn create_test_operation() -> MoveOperation {
        MoveOperation {
            source: PathBuf::from("/docs/old/file.md"),
            destination: PathBuf::from("/docs/new/file.md"),
            affected_references: vec![AffectedReference::new(
                PathBuf::from("/docs/index.md"),
                "./old/file.md",
                "../new/file.md",
            )],
            assets_to_move: vec![AssetMove {
                source: PathBuf::from("/docs/old/image.png"),
                destination: PathBuf::from("/docs/new/image.png"),
            }],
        }
    }

    #[test]
    fn test_new_state() {
        let operation = create_test_operation();
        let state = MovePreviewState::new(operation);

        assert_eq!(state.scroll_offset, 0);
        assert!(!state.is_executing);
    }

    #[test]
    fn test_scroll() {
        let operation = create_test_operation();
        let mut state = MovePreviewState::new(operation);

        state.scroll_down();
        assert_eq!(state.scroll_offset, 1);

        state.scroll_down();
        assert_eq!(state.scroll_offset, 2);

        state.scroll_up();
        assert_eq!(state.scroll_offset, 1);

        state.scroll_up();
        state.scroll_up(); // Should not go below 0
        assert_eq!(state.scroll_offset, 0);
    }

    #[test]
    fn test_reset_scroll() {
        let operation = create_test_operation();
        let mut state = MovePreviewState::new(operation);

        state.scroll_down();
        state.scroll_down();
        state.reset_scroll();

        assert_eq!(state.scroll_offset, 0);
    }

    #[test]
    fn test_set_executing() {
        let operation = create_test_operation();
        let mut state = MovePreviewState::new(operation);

        assert!(!state.is_executing);
        state.set_executing(true);
        assert!(state.is_executing);
        state.set_executing(false);
        assert!(!state.is_executing);
    }

    #[test]
    fn test_display_strings() {
        let operation = create_test_operation();
        let state = MovePreviewState::new(operation);

        assert_eq!(state.source_display(), "/docs/old/file.md");
        assert_eq!(state.destination_display(), "/docs/new/file.md");
    }

    #[test]
    fn test_counts() {
        let operation = create_test_operation();
        let state = MovePreviewState::new(operation);

        assert_eq!(state.affected_count(), 1);
        assert_eq!(state.assets_count(), 1);
    }

    #[test]
    fn test_empty_operation() {
        let operation = MoveOperation {
            source: PathBuf::from("/a.md"),
            destination: PathBuf::from("/b.md"),
            affected_references: vec![],
            assets_to_move: vec![],
        };
        let state = MovePreviewState::new(operation);

        assert_eq!(state.affected_count(), 0);
        assert_eq!(state.assets_count(), 0);
    }
}
