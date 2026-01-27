//! Help overlay widget for displaying keyboard shortcuts.
//!
//! Shows a centered popup with all available keybindings.

use ratatui::Frame;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};

use super::layout::create_help_area;

/// Keybinding entry for help display.
#[derive(Debug, Clone)]
pub struct KeyBinding {
    /// Key combination (e.g., "j/k" or "Ctrl+s").
    pub keys: &'static str,
    /// Description of the action.
    pub description: &'static str,
    /// Category for grouping.
    pub category: KeyCategory,
}

/// Category for grouping keybindings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyCategory {
    /// Navigation keys.
    Navigation,
    /// File operations.
    Files,
    /// Suggestions and review.
    Review,
    /// List mode (item-level navigation).
    ListMode,
    /// Mode changes.
    Modes,
    /// Application control.
    Application,
}

impl KeyCategory {
    /// Get the display name for the category.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Navigation => "Navigation",
            Self::Files => "Files",
            Self::Review => "Review",
            Self::ListMode => "List Mode (Tags/People/Companies)",
            Self::Modes => "Modes",
            Self::Application => "Application",
        }
    }
}

/// Help overlay state.
#[derive(Debug, Clone, Default)]
pub struct HelpOverlay {
    /// Whether the help overlay is visible.
    pub visible: bool,
    /// Scroll offset for long content.
    pub scroll_offset: u16,
}

impl HelpOverlay {
    /// Create a new help overlay.
    pub fn new() -> Self {
        Self::default()
    }

    /// Show the help overlay.
    pub fn show(&mut self) {
        self.visible = true;
        self.scroll_offset = 0;
    }

    /// Hide the help overlay.
    pub fn hide(&mut self) {
        self.visible = false;
    }

    /// Toggle visibility.
    pub fn toggle(&mut self) {
        if self.visible {
            self.hide();
        } else {
            self.show();
        }
    }

    /// Scroll down.
    pub fn scroll_down(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_add(1);
    }

    /// Scroll up.
    pub fn scroll_up(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_sub(1);
    }
}

/// Get all keybindings for display.
pub fn get_keybindings() -> Vec<KeyBinding> {
    vec![
        // Navigation
        KeyBinding {
            keys: "j / Down",
            description: "Move down",
            category: KeyCategory::Navigation,
        },
        KeyBinding {
            keys: "k / Up",
            description: "Move up",
            category: KeyCategory::Navigation,
        },
        KeyBinding {
            keys: "h / Left",
            description: "Collapse / Go to parent",
            category: KeyCategory::Navigation,
        },
        KeyBinding {
            keys: "l / Right",
            description: "Expand / Go to child",
            category: KeyCategory::Navigation,
        },
        KeyBinding {
            keys: "gg",
            description: "Go to first item",
            category: KeyCategory::Navigation,
        },
        KeyBinding {
            keys: "G",
            description: "Go to last item",
            category: KeyCategory::Navigation,
        },
        KeyBinding {
            keys: "Ctrl+u",
            description: "Page up",
            category: KeyCategory::Navigation,
        },
        KeyBinding {
            keys: "Ctrl+d",
            description: "Page down",
            category: KeyCategory::Navigation,
        },
        KeyBinding {
            keys: "Ctrl+p",
            description: "Scroll preview up",
            category: KeyCategory::Navigation,
        },
        KeyBinding {
            keys: "Ctrl+n",
            description: "Scroll preview down",
            category: KeyCategory::Navigation,
        },
        // Files
        KeyBinding {
            keys: "Enter",
            description: "Open file / Confirm",
            category: KeyCategory::Files,
        },
        KeyBinding {
            keys: "Space",
            description: "Toggle selection",
            category: KeyCategory::Files,
        },
        KeyBinding {
            keys: "p",
            description: "Toggle preview pane",
            category: KeyCategory::Files,
        },
        KeyBinding {
            keys: "R",
            description: "Refresh file list",
            category: KeyCategory::Files,
        },
        KeyBinding {
            keys: "m",
            description: "Move file to suggested location",
            category: KeyCategory::Files,
        },
        KeyBinding {
            keys: "v",
            description: "Open file in external editor",
            category: KeyCategory::Files,
        },
        // Review
        KeyBinding {
            keys: "a / y",
            description: "Accept suggestion",
            category: KeyCategory::Review,
        },
        KeyBinding {
            keys: "r / n",
            description: "Reject suggestion",
            category: KeyCategory::Review,
        },
        KeyBinding {
            keys: "e",
            description: "Edit suggestion",
            category: KeyCategory::Review,
        },
        KeyBinding {
            keys: "Tab",
            description: "Next suggestion",
            category: KeyCategory::Review,
        },
        KeyBinding {
            keys: "Shift+Tab",
            description: "Previous suggestion",
            category: KeyCategory::Review,
        },
        KeyBinding {
            keys: "A",
            description: "Accept all suggestions",
            category: KeyCategory::Review,
        },
        KeyBinding {
            keys: "+",
            description: "Add custom item",
            category: KeyCategory::Review,
        },
        KeyBinding {
            keys: "S",
            description: "Skip current file",
            category: KeyCategory::Review,
        },
        KeyBinding {
            keys: "B",
            description: "Start batch analysis",
            category: KeyCategory::Review,
        },
        // List Mode (T064)
        KeyBinding {
            keys: "Enter / l",
            description: "Enter list mode",
            category: KeyCategory::ListMode,
        },
        KeyBinding {
            keys: "j / k",
            description: "Navigate items in list",
            category: KeyCategory::ListMode,
        },
        KeyBinding {
            keys: "a / y",
            description: "Accept current item",
            category: KeyCategory::ListMode,
        },
        KeyBinding {
            keys: "r / n / x",
            description: "Reject current item",
            category: KeyCategory::ListMode,
        },
        KeyBinding {
            keys: "A",
            description: "Accept all items in list",
            category: KeyCategory::ListMode,
        },
        KeyBinding {
            keys: "+",
            description: "Add custom item to list",
            category: KeyCategory::ListMode,
        },
        KeyBinding {
            keys: "Tab / Esc",
            description: "Exit list mode",
            category: KeyCategory::ListMode,
        },
        // Modes
        KeyBinding {
            keys: "/",
            description: "Search files",
            category: KeyCategory::Modes,
        },
        KeyBinding {
            keys: "?",
            description: "Toggle this help",
            category: KeyCategory::Modes,
        },
        KeyBinding {
            keys: "Esc",
            description: "Cancel / Close overlay",
            category: KeyCategory::Modes,
        },
        // Application
        KeyBinding {
            keys: "s / Ctrl+s",
            description: "Save changes",
            category: KeyCategory::Application,
        },
        KeyBinding {
            keys: "M",
            description: "Select AI model",
            category: KeyCategory::Application,
        },
        KeyBinding {
            keys: "q",
            description: "Quit",
            category: KeyCategory::Application,
        },
        KeyBinding {
            keys: "Ctrl+c",
            description: "Force quit",
            category: KeyCategory::Application,
        },
    ]
}

/// Render the help overlay.
pub fn render_help_overlay(frame: &mut Frame, state: &HelpOverlay) {
    if !state.visible {
        return;
    }

    let area = frame.area();
    let help_area = create_help_area(area);

    // Clear background
    frame.render_widget(Clear, help_area);

    // Build content
    let bindings = get_keybindings();
    let mut lines: Vec<Line<'static>> = Vec::new();

    // Title
    lines.push(Line::from(Span::styled(
        "Keyboard Shortcuts",
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));

    // Group by category
    let categories = [
        KeyCategory::Navigation,
        KeyCategory::Files,
        KeyCategory::Review,
        KeyCategory::ListMode,
        KeyCategory::Modes,
        KeyCategory::Application,
    ];

    for category in categories {
        // Category header
        lines.push(Line::from(Span::styled(
            category.name(),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
        )));

        // Bindings in category
        for binding in bindings.iter().filter(|b| b.category == category) {
            lines.push(Line::from(vec![
                Span::styled(
                    format!("{:14}", binding.keys),
                    Style::default().fg(Color::Green),
                ),
                Span::raw(binding.description),
            ]));
        }

        lines.push(Line::from("")); // Blank line between categories
    }

    // Footer
    lines.push(Line::from(Span::styled(
        "Press any key to close",
        Style::default().fg(Color::DarkGray),
    )));

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Help ")
        .border_style(Style::default().fg(Color::Cyan));

    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false })
        .scroll((state.scroll_offset, 0));

    frame.render_widget(paragraph, help_area);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_help_overlay_default() {
        let overlay = HelpOverlay::default();
        assert!(!overlay.visible);
        assert_eq!(overlay.scroll_offset, 0);
    }

    #[test]
    fn test_help_overlay_show_hide() {
        let mut overlay = HelpOverlay::new();

        overlay.show();
        assert!(overlay.visible);
        assert_eq!(overlay.scroll_offset, 0);

        overlay.hide();
        assert!(!overlay.visible);
    }

    #[test]
    fn test_help_overlay_toggle() {
        let mut overlay = HelpOverlay::new();

        overlay.toggle();
        assert!(overlay.visible);

        overlay.toggle();
        assert!(!overlay.visible);
    }

    #[test]
    fn test_help_overlay_scroll() {
        let mut overlay = HelpOverlay::new();
        overlay.show();

        overlay.scroll_down();
        assert_eq!(overlay.scroll_offset, 1);

        overlay.scroll_down();
        assert_eq!(overlay.scroll_offset, 2);

        overlay.scroll_up();
        assert_eq!(overlay.scroll_offset, 1);

        overlay.scroll_up();
        overlay.scroll_up(); // Should not go below 0
        assert_eq!(overlay.scroll_offset, 0);
    }

    #[test]
    fn test_get_keybindings() {
        let bindings = get_keybindings();
        assert!(!bindings.is_empty());

        // Check that we have bindings for each category
        let categories = [
            KeyCategory::Navigation,
            KeyCategory::Files,
            KeyCategory::Review,
            KeyCategory::ListMode,
            KeyCategory::Modes,
            KeyCategory::Application,
        ];

        for category in categories {
            assert!(
                bindings.iter().any(|b| b.category == category),
                "Missing bindings for {:?}",
                category
            );
        }
    }

    #[test]
    fn test_key_category_name() {
        assert_eq!(KeyCategory::Navigation.name(), "Navigation");
        assert_eq!(KeyCategory::Files.name(), "Files");
        assert_eq!(KeyCategory::Review.name(), "Review");
        assert_eq!(
            KeyCategory::ListMode.name(),
            "List Mode (Tags/People/Companies)"
        );
        assert_eq!(KeyCategory::Modes.name(), "Modes");
        assert_eq!(KeyCategory::Application.name(), "Application");
    }

    #[test]
    fn test_new_shortcuts_documented() {
        let bindings = get_keybindings();

        // T062: Verify save shortcut
        assert!(
            bindings.iter().any(|b| b.keys.contains("Ctrl+s")),
            "Save shortcut should be documented"
        );

        // T063: Verify custom entry shortcut
        assert!(
            bindings.iter().any(|b| b.keys == "+"),
            "Custom entry shortcut (+) should be documented"
        );

        // T064: Verify list mode shortcuts
        assert!(
            bindings.iter().any(|b| b.category == KeyCategory::ListMode),
            "List mode shortcuts should be documented"
        );

        // Model selection
        assert!(
            bindings
                .iter()
                .any(|b| b.keys == "M" && b.description.contains("model")),
            "Model selection shortcut should be documented"
        );
    }
}
