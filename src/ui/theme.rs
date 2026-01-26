//! Theme support for the TUI application.
//!
//! Provides light and dark themes with configurable color schemes.

use ratatui::style::{Color, Modifier, Style};

/// Theme variant (light or dark).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeVariant {
    /// Dark theme (default).
    #[default]
    Dark,
    /// Light theme for high-contrast terminals.
    Light,
}

impl ThemeVariant {
    /// Parse from a string.
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "light" | "l" => Self::Light,
            "dark" | "d" => Self::Dark,
            _ => Self::Dark,
        }
    }
}

/// Color theme for the application.
#[derive(Debug, Clone)]
pub struct Theme {
    /// Theme variant.
    pub variant: ThemeVariant,

    /// Primary accent color (focused elements).
    pub primary: Color,

    /// Secondary accent color.
    pub secondary: Color,

    /// Success color (accepted, saved).
    pub success: Color,

    /// Warning color (pending, modified).
    pub warning: Color,

    /// Error color (rejected, errors).
    pub error: Color,

    /// Text color for normal content.
    pub text: Color,

    /// Dimmed text color (unfocused, disabled).
    pub text_dim: Color,

    /// Background color for highlighted items.
    pub highlight_bg: Color,

    /// Border color for focused panels.
    pub border_focused: Color,

    /// Border color for unfocused panels.
    pub border_unfocused: Color,

    /// Status bar background color.
    pub status_bar_bg: Color,

    /// Mode indicator colors.
    pub mode_browse: Color,
    pub mode_review: Color,
    pub mode_edit: Color,
    pub mode_search: Color,
    pub mode_confirm: Color,
    pub mode_help: Color,
    pub mode_queue: Color,

    /// Diff colors.
    pub diff_add: Color,
    pub diff_remove: Color,

    /// Whether to use bold text for emphasis.
    pub use_bold: bool,
}

impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}

impl Theme {
    /// Create a dark theme.
    pub fn dark() -> Self {
        Self {
            variant: ThemeVariant::Dark,
            primary: Color::Cyan,
            secondary: Color::Blue,
            success: Color::Green,
            warning: Color::Yellow,
            error: Color::Red,
            text: Color::White,
            text_dim: Color::DarkGray,
            highlight_bg: Color::DarkGray,
            border_focused: Color::Cyan,
            border_unfocused: Color::Gray,
            status_bar_bg: Color::DarkGray,
            mode_browse: Color::Blue,
            mode_review: Color::Green,
            mode_edit: Color::Magenta,
            mode_search: Color::Yellow,
            mode_confirm: Color::Red,
            mode_help: Color::Cyan,
            mode_queue: Color::LightMagenta,
            diff_add: Color::Green,
            diff_remove: Color::Red,
            use_bold: true,
        }
    }

    /// Create a light theme.
    pub fn light() -> Self {
        Self {
            variant: ThemeVariant::Light,
            primary: Color::Blue,
            secondary: Color::Cyan,
            success: Color::Rgb(0, 128, 0),    // Dark green
            warning: Color::Rgb(184, 134, 11), // Dark goldenrod
            error: Color::Rgb(178, 34, 34),    // Firebrick
            text: Color::Black,
            text_dim: Color::Gray,
            highlight_bg: Color::Rgb(220, 220, 220), // Light gray
            border_focused: Color::Blue,
            border_unfocused: Color::Gray,
            status_bar_bg: Color::Rgb(200, 200, 200),
            mode_browse: Color::Blue,
            mode_review: Color::Rgb(0, 100, 0),    // Dark green
            mode_edit: Color::Rgb(139, 0, 139),    // Dark magenta
            mode_search: Color::Rgb(184, 134, 11), // Dark goldenrod
            mode_confirm: Color::Rgb(178, 34, 34), // Firebrick
            mode_help: Color::Rgb(0, 139, 139),    // Dark cyan
            mode_queue: Color::Rgb(186, 85, 211),  // Medium orchid
            diff_add: Color::Rgb(0, 100, 0),
            diff_remove: Color::Rgb(139, 0, 0),
            use_bold: true,
        }
    }

    /// Create a theme from variant.
    pub fn from_variant(variant: ThemeVariant) -> Self {
        match variant {
            ThemeVariant::Dark => Self::dark(),
            ThemeVariant::Light => Self::light(),
        }
    }

    /// Get style for normal text.
    pub fn text_style(&self) -> Style {
        Style::default().fg(self.text)
    }

    /// Get style for dimmed text.
    pub fn text_dim_style(&self) -> Style {
        Style::default().fg(self.text_dim)
    }

    /// Get style for focused panel border.
    pub fn border_focused_style(&self) -> Style {
        Style::default().fg(self.border_focused)
    }

    /// Get style for unfocused panel border.
    pub fn border_unfocused_style(&self) -> Style {
        Style::default().fg(self.border_unfocused)
    }

    /// Get style for highlighted items.
    pub fn highlight_style(&self) -> Style {
        let mut style = Style::default().fg(self.primary);
        if self.use_bold {
            style = style.add_modifier(Modifier::BOLD);
        }
        style
    }

    /// Get style for success messages.
    pub fn success_style(&self) -> Style {
        Style::default().fg(self.success)
    }

    /// Get style for warning messages.
    pub fn warning_style(&self) -> Style {
        Style::default().fg(self.warning)
    }

    /// Get style for error messages.
    pub fn error_style(&self) -> Style {
        let mut style = Style::default().fg(self.error);
        if self.use_bold {
            style = style.add_modifier(Modifier::BOLD);
        }
        style
    }

    /// Get style for diff additions.
    pub fn diff_add_style(&self) -> Style {
        Style::default().fg(self.diff_add)
    }

    /// Get style for diff removals.
    pub fn diff_remove_style(&self) -> Style {
        Style::default().fg(self.diff_remove)
    }

    /// Get style for mode indicator based on mode name.
    pub fn mode_style(&self, mode: &str) -> Style {
        let bg_color = match mode {
            "BROWSE" => self.mode_browse,
            "REVIEW" => self.mode_review,
            "EDIT" => self.mode_edit,
            "SEARCH" => self.mode_search,
            "CONFIRM" => self.mode_confirm,
            "HELP" => self.mode_help,
            "QUEUE" | "SUMMARY" => self.mode_queue,
            _ => self.border_unfocused,
        };

        let mut style = Style::default().bg(bg_color).fg(Color::White);
        if self.use_bold {
            style = style.add_modifier(Modifier::BOLD);
        }
        style
    }

    /// Get style for status bar.
    pub fn status_bar_style(&self) -> Style {
        Style::default().bg(self.status_bar_bg).fg(self.text)
    }

    /// Get style for heading text.
    pub fn heading_style(&self) -> Style {
        let mut style = Style::default().fg(self.primary);
        if self.use_bold {
            style = style.add_modifier(Modifier::BOLD);
        }
        style
    }

    /// Get style for subheading text.
    pub fn subheading_style(&self) -> Style {
        let mut style = Style::default().fg(self.secondary);
        if self.use_bold {
            style = style.add_modifier(Modifier::BOLD | Modifier::UNDERLINED);
        }
        style
    }
}

/// Symbols used in the UI (Unicode vs ASCII fallback).
#[derive(Debug, Clone)]
pub struct Symbols {
    /// Use ASCII-only characters.
    pub ascii_only: bool,

    // Status indicators
    pub status_pending: &'static str,
    pub status_accepted: &'static str,
    pub status_rejected: &'static str,
    pub status_edited: &'static str,

    // Tree characters
    pub tree_expanded: &'static str,
    pub tree_collapsed: &'static str,
    pub tree_leaf: &'static str,
    pub tree_corner: &'static str,
    pub tree_pipe: &'static str,
    pub tree_tee: &'static str,

    // Box drawing
    pub horizontal: &'static str,
    pub vertical: &'static str,
    pub top_left: &'static str,
    pub top_right: &'static str,
    pub bottom_left: &'static str,
    pub bottom_right: &'static str,

    // Misc
    pub bullet: &'static str,
    pub arrow_right: &'static str,
    pub check: &'static str,
    pub cross: &'static str,
    pub spinner_frames: &'static [&'static str],
}

impl Default for Symbols {
    fn default() -> Self {
        Self::unicode()
    }
}

impl Symbols {
    /// Unicode symbols (default).
    pub fn unicode() -> Self {
        Self {
            ascii_only: false,
            status_pending: "?",
            status_accepted: "\u{2713}", // Check mark
            status_rejected: "\u{2717}", // Ballot X
            status_edited: "\u{270E}",   // Lower right pencil

            tree_expanded: "\u{25BC}",  // Black down-pointing triangle
            tree_collapsed: "\u{25B6}", // Black right-pointing triangle
            tree_leaf: "\u{2022}",      // Bullet
            tree_corner: "\u{2514}",    // Box drawings light up and right
            tree_pipe: "\u{2502}",      // Box drawings light vertical
            tree_tee: "\u{251C}",       // Box drawings light vertical and right

            horizontal: "\u{2500}",   // Box drawings light horizontal
            vertical: "\u{2502}",     // Box drawings light vertical
            top_left: "\u{250C}",     // Box drawings light down and right
            top_right: "\u{2510}",    // Box drawings light down and left
            bottom_left: "\u{2514}",  // Box drawings light up and right
            bottom_right: "\u{2518}", // Box drawings light up and left

            bullet: "\u{2022}",      // Bullet
            arrow_right: "\u{2192}", // Rightwards arrow
            check: "\u{2713}",       // Check mark
            cross: "\u{2717}",       // Ballot X
            spinner_frames: &["\u{25DC}", "\u{25DD}", "\u{25DE}", "\u{25DF}"],
        }
    }

    /// ASCII-only symbols for terminals without Unicode support.
    pub fn ascii() -> Self {
        Self {
            ascii_only: true,
            status_pending: "?",
            status_accepted: "+",
            status_rejected: "x",
            status_edited: "*",

            tree_expanded: "v",
            tree_collapsed: ">",
            tree_leaf: "-",
            tree_corner: "\\",
            tree_pipe: "|",
            tree_tee: "+",

            horizontal: "-",
            vertical: "|",
            top_left: "+",
            top_right: "+",
            bottom_left: "+",
            bottom_right: "+",

            bullet: "*",
            arrow_right: "->",
            check: "+",
            cross: "x",
            spinner_frames: &["-", "\\", "|", "/"],
        }
    }

    /// Create symbols based on unicode flag.
    pub fn new(ascii_only: bool) -> Self {
        if ascii_only {
            Self::ascii()
        } else {
            Self::unicode()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_dark() {
        let theme = Theme::dark();
        assert_eq!(theme.variant, ThemeVariant::Dark);
        assert_eq!(theme.primary, Color::Cyan);
    }

    #[test]
    fn test_theme_light() {
        let theme = Theme::light();
        assert_eq!(theme.variant, ThemeVariant::Light);
        assert_eq!(theme.primary, Color::Blue);
    }

    #[test]
    fn test_theme_from_variant() {
        let dark = Theme::from_variant(ThemeVariant::Dark);
        assert_eq!(dark.variant, ThemeVariant::Dark);

        let light = Theme::from_variant(ThemeVariant::Light);
        assert_eq!(light.variant, ThemeVariant::Light);
    }

    #[test]
    fn test_theme_variant_from_str() {
        assert_eq!(ThemeVariant::from_str("light"), ThemeVariant::Light);
        assert_eq!(ThemeVariant::from_str("Light"), ThemeVariant::Light);
        assert_eq!(ThemeVariant::from_str("L"), ThemeVariant::Light);
        assert_eq!(ThemeVariant::from_str("dark"), ThemeVariant::Dark);
        assert_eq!(ThemeVariant::from_str("unknown"), ThemeVariant::Dark);
    }

    #[test]
    fn test_symbols_unicode() {
        let symbols = Symbols::unicode();
        assert!(!symbols.ascii_only);
        assert_eq!(symbols.status_accepted, "\u{2713}");
    }

    #[test]
    fn test_symbols_ascii() {
        let symbols = Symbols::ascii();
        assert!(symbols.ascii_only);
        assert_eq!(symbols.status_accepted, "+");
    }

    #[test]
    fn test_symbols_new() {
        let unicode = Symbols::new(false);
        assert!(!unicode.ascii_only);

        let ascii = Symbols::new(true);
        assert!(ascii.ascii_only);
    }

    #[test]
    fn test_theme_styles() {
        let theme = Theme::dark();

        let text = theme.text_style();
        assert_eq!(text.fg.unwrap(), Color::White);

        let highlight = theme.highlight_style();
        assert_eq!(highlight.fg.unwrap(), Color::Cyan);

        let success = theme.success_style();
        assert_eq!(success.fg.unwrap(), Color::Green);

        let error = theme.error_style();
        assert_eq!(error.fg.unwrap(), Color::Red);
    }

    #[test]
    fn test_mode_style() {
        let theme = Theme::dark();

        let browse = theme.mode_style("BROWSE");
        assert_eq!(browse.bg.unwrap(), Color::Blue);

        let review = theme.mode_style("REVIEW");
        assert_eq!(review.bg.unwrap(), Color::Green);

        let unknown = theme.mode_style("UNKNOWN");
        assert_eq!(unknown.bg.unwrap(), theme.border_unfocused);
    }
}
