//! Layout definitions for the TUI application.
//!
//! Provides responsive three-pane layouts for the main application view.

use ratatui::layout::{Constraint, Direction, Layout, Rect};

/// Main application layout areas.
#[derive(Debug, Clone)]
pub struct AppLayout {
    /// File tree pane (left).
    pub tree: Rect,
    /// Preview pane (center).
    pub preview: Rect,
    /// Suggestions pane (right).
    pub suggestions: Rect,
    /// Status bar (bottom).
    pub status: Rect,
}

/// Create the main three-pane layout.
///
/// Layout structure:
/// ```text
/// ┌─────────────────┬──────────────────┬──────────────────┐
/// │   File Tree     │    Preview       │  Suggestions     │
/// │   (25%)         │    (45%)         │    (30%)         │
/// │                 │                  │                  │
/// ├─────────────────┴──────────────────┴──────────────────┤
/// │ Status Bar                                            │
/// └───────────────────────────────────────────────────────┘
/// ```
pub fn create_main_layout(area: Rect) -> AppLayout {
    // Vertical split: main content + status bar
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(5),    // Main content
            Constraint::Length(1), // Status bar
        ])
        .split(area);

    let main_area = vertical[0];
    let status = vertical[1];

    // Horizontal split for three panes
    let (tree, preview, suggestions) = create_three_pane_layout(main_area, area.width);

    AppLayout {
        tree,
        preview,
        suggestions,
        status,
    }
}

/// Create responsive three-pane layout based on terminal width.
fn create_three_pane_layout(area: Rect, total_width: u16) -> (Rect, Rect, Rect) {
    // Responsive layout based on terminal width
    let constraints = if total_width < 80 {
        // Narrow: file tree only or two panes
        vec![
            Constraint::Percentage(40),
            Constraint::Percentage(60),
            Constraint::Length(0),
        ]
    } else if total_width < 120 {
        // Medium: balanced three panes
        vec![
            Constraint::Percentage(25),
            Constraint::Percentage(45),
            Constraint::Percentage(30),
        ]
    } else {
        // Wide: give more space to preview
        vec![
            Constraint::Percentage(20),
            Constraint::Percentage(50),
            Constraint::Percentage(30),
        ]
    };

    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(constraints)
        .split(area);

    (horizontal[0], horizontal[1], horizontal[2])
}

/// Two-pane layout (tree + preview, no suggestions).
#[derive(Debug, Clone)]
pub struct TwoPaneLayout {
    /// File tree pane (left).
    pub tree: Rect,
    /// Preview pane (right).
    pub preview: Rect,
    /// Status bar (bottom).
    pub status: Rect,
}

/// Create a two-pane layout (tree + preview).
pub fn create_two_pane_layout(area: Rect) -> TwoPaneLayout {
    // Vertical split: main content + status bar
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(5),    // Main content
            Constraint::Length(1), // Status bar
        ])
        .split(area);

    let main_area = vertical[0];
    let status = vertical[1];

    // Horizontal split for two panes
    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(35),
            Constraint::Percentage(65),
        ])
        .split(main_area);

    TwoPaneLayout {
        tree: horizontal[0],
        preview: horizontal[1],
        status,
    }
}

/// Single pane layout (full width tree, no preview).
#[derive(Debug, Clone)]
pub struct SinglePaneLayout {
    /// Main content pane.
    pub content: Rect,
    /// Status bar (bottom).
    pub status: Rect,
}

/// Create a single-pane layout.
pub fn create_single_pane_layout(area: Rect) -> SinglePaneLayout {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(5),    // Main content
            Constraint::Length(1), // Status bar
        ])
        .split(area);

    SinglePaneLayout {
        content: vertical[0],
        status: vertical[1],
    }
}

/// Create a centered popup area for dialogs.
pub fn create_popup_area(area: Rect, percent_x: u16, percent_y: u16) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

/// Create a help overlay area (centered, 60x50%).
pub fn create_help_area(area: Rect) -> Rect {
    create_popup_area(area, 60, 50)
}

/// Create a confirmation dialog area (centered, 40x20%).
pub fn create_confirm_area(area: Rect) -> Rect {
    create_popup_area(area, 40, 20)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_main_layout() {
        let area = Rect::new(0, 0, 120, 40);
        let layout = create_main_layout(area);

        // Check that all areas are within bounds
        assert!(layout.tree.width > 0);
        assert!(layout.preview.width > 0);
        assert!(layout.suggestions.width > 0);
        assert_eq!(layout.status.height, 1);

        // Check that panes don't overlap
        assert!(layout.tree.right() <= layout.preview.left() || layout.preview.width == 0);
    }

    #[test]
    fn test_create_main_layout_narrow() {
        let area = Rect::new(0, 0, 60, 30);
        let layout = create_main_layout(area);

        // In narrow mode, suggestions pane should be hidden
        assert!(layout.tree.width > 0);
        assert!(layout.preview.width > 0);
    }

    #[test]
    fn test_create_two_pane_layout() {
        let area = Rect::new(0, 0, 100, 30);
        let layout = create_two_pane_layout(area);

        assert!(layout.tree.width > 0);
        assert!(layout.preview.width > 0);
        assert_eq!(layout.status.height, 1);
    }

    #[test]
    fn test_create_popup_area() {
        let area = Rect::new(0, 0, 100, 50);
        let popup = create_popup_area(area, 50, 50);

        // Popup should be centered
        assert!(popup.x > 0);
        assert!(popup.y > 0);
        assert!(popup.right() < area.right());
        assert!(popup.bottom() < area.bottom());
    }

    #[test]
    fn test_create_help_area() {
        let area = Rect::new(0, 0, 100, 50);
        let help = create_help_area(area);

        // Help area should be within bounds
        assert!(help.x >= area.x);
        assert!(help.y >= area.y);
        assert!(help.right() <= area.right());
        assert!(help.bottom() <= area.bottom());
    }
}
