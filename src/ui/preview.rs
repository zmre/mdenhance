//! Markdown preview pane widget.
//!
//! Renders markdown content with syntax highlighting using tui-markdown.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

/// State for the markdown preview pane.
#[derive(Debug, Clone, Default)]
pub struct PreviewState {
    /// Whether the preview pane is visible.
    pub visible: bool,

    /// Vertical scroll offset.
    pub scroll_offset: u16,

    /// Total content height (for scroll bounds).
    pub content_height: u16,

    /// Cached rendered content.
    cached_content: Option<CachedPreview>,
}

/// Cached preview content.
#[derive(Debug, Clone)]
struct CachedPreview {
    /// Original markdown content hash (for cache invalidation).
    content_hash: u64,
    /// Rendered lines.
    lines: Vec<Line<'static>>,
}

impl PreviewState {
    /// Create a new preview state.
    pub fn new() -> Self {
        Self {
            visible: true,
            ..Default::default()
        }
    }

    /// Toggle preview visibility.
    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    /// Show the preview.
    pub fn show(&mut self) {
        self.visible = true;
    }

    /// Hide the preview.
    pub fn hide(&mut self) {
        self.visible = false;
    }

    /// Scroll down by the given amount.
    pub fn scroll_down(&mut self, amount: u16) {
        let max_scroll = self.content_height.saturating_sub(1);
        self.scroll_offset = self.scroll_offset.saturating_add(amount).min(max_scroll);
    }

    /// Scroll up by the given amount.
    pub fn scroll_up(&mut self, amount: u16) {
        self.scroll_offset = self.scroll_offset.saturating_sub(amount);
    }

    /// Scroll to the top.
    pub fn scroll_to_top(&mut self) {
        self.scroll_offset = 0;
    }

    /// Scroll to the bottom.
    pub fn scroll_to_bottom(&mut self) {
        if self.content_height > 0 {
            self.scroll_offset = self.content_height.saturating_sub(1);
        }
    }

    /// Reset scroll and clear cache.
    pub fn reset(&mut self) {
        self.scroll_offset = 0;
        self.content_height = 0;
        self.cached_content = None;
    }

    /// Invalidate the cache.
    pub fn invalidate_cache(&mut self) {
        self.cached_content = None;
    }
}

/// Render markdown preview to the given frame area.
pub fn render_preview(
    frame: &mut Frame,
    area: Rect,
    state: &mut PreviewState,
    content: Option<&str>,
    title: &str,
    is_focused: bool,
) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(if is_focused {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default().fg(Color::Gray)
        });

    let _inner_area = block.inner(area);

    // Render empty state if no content
    let Some(markdown) = content else {
        let empty_text = Text::from(vec![
            Line::from(""),
            Line::from(Span::styled(
                "Select a file to preview",
                Style::default().fg(Color::DarkGray),
            )),
        ]);
        let paragraph = Paragraph::new(empty_text)
            .block(block)
            .wrap(Wrap { trim: false });
        frame.render_widget(paragraph, area);
        return;
    };

    // Render markdown content
    let rendered = render_markdown(markdown);

    // Update content height for scrolling
    state.content_height = rendered.lines.len() as u16;

    // Create paragraph with scroll
    let paragraph = Paragraph::new(rendered)
        .block(block)
        .wrap(Wrap { trim: false })
        .scroll((state.scroll_offset, 0));

    frame.render_widget(paragraph, area);
}

/// Render markdown content to styled text.
fn render_markdown(content: &str) -> Text<'static> {
    // Use tui-markdown for rendering
    // We need to convert to owned because tui_markdown returns borrowed content
    let text = tui_markdown::from_str(content);
    // Convert to owned lines
    let lines: Vec<Line<'static>> = text
        .lines
        .into_iter()
        .map(|line| {
            Line::from(
                line.spans
                    .into_iter()
                    .map(|span| Span::styled(span.content.to_string(), span.style))
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    Text::from(lines)
}

/// Simple fallback markdown renderer (if tui-markdown fails).
fn render_markdown_fallback(content: &str) -> Text<'static> {
    let lines: Vec<Line<'static>> = content
        .lines()
        .map(|line| {
            // Basic markdown styling
            if let Some(stripped) = line.strip_prefix("# ") {
                Line::from(Span::styled(
                    stripped.to_string(),
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                ))
            } else if let Some(stripped) = line.strip_prefix("## ") {
                Line::from(Span::styled(
                    stripped.to_string(),
                    Style::default()
                        .fg(Color::Blue)
                        .add_modifier(Modifier::BOLD),
                ))
            } else if let Some(stripped) = line.strip_prefix("### ") {
                Line::from(Span::styled(
                    stripped.to_string(),
                    Style::default()
                        .fg(Color::Green)
                        .add_modifier(Modifier::BOLD),
                ))
            } else if line.starts_with("- ") || line.starts_with("* ") {
                Line::from(vec![
                    Span::styled("  • ", Style::default().fg(Color::Yellow)),
                    Span::raw(line[2..].to_string()),
                ])
            } else if line.starts_with("```") {
                Line::from(Span::styled(
                    line.to_string(),
                    Style::default().fg(Color::DarkGray),
                ))
            } else if line.starts_with("> ") {
                Line::from(Span::styled(
                    line.to_string(),
                    Style::default()
                        .fg(Color::Gray)
                        .add_modifier(Modifier::ITALIC),
                ))
            } else {
                Line::from(line.to_string())
            }
        })
        .collect();

    Text::from(lines)
}

/// Render frontmatter preview (YAML key-value pairs).
pub fn render_frontmatter_preview(
    frame: &mut Frame,
    area: Rect,
    frontmatter: &[(String, String)],
    title: &str,
) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(Style::default().fg(Color::Gray));

    let lines: Vec<Line<'static>> = frontmatter
        .iter()
        .map(|(key, value)| {
            Line::from(vec![
                Span::styled(
                    format!("{}: ", key),
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(value.clone()),
            ])
        })
        .collect();

    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, area);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preview_state_default() {
        let state = PreviewState::default();
        assert!(!state.visible);
        assert_eq!(state.scroll_offset, 0);
        assert_eq!(state.content_height, 0);
    }

    #[test]
    fn test_preview_state_new() {
        let state = PreviewState::new();
        assert!(state.visible);
    }

    #[test]
    fn test_toggle() {
        let mut state = PreviewState::new();
        assert!(state.visible);

        state.toggle();
        assert!(!state.visible);

        state.toggle();
        assert!(state.visible);
    }

    #[test]
    fn test_scroll_down() {
        let mut state = PreviewState::new();
        state.content_height = 100;

        state.scroll_down(10);
        assert_eq!(state.scroll_offset, 10);

        state.scroll_down(10);
        assert_eq!(state.scroll_offset, 20);

        // Scroll beyond content should be capped
        state.scroll_down(100);
        assert_eq!(state.scroll_offset, 99); // content_height - 1
    }

    #[test]
    fn test_scroll_up() {
        let mut state = PreviewState::new();
        state.content_height = 100;
        state.scroll_offset = 50;

        state.scroll_up(10);
        assert_eq!(state.scroll_offset, 40);

        // Scroll up should not go below 0
        state.scroll_up(100);
        assert_eq!(state.scroll_offset, 0);
    }

    #[test]
    fn test_scroll_to_edges() {
        let mut state = PreviewState::new();
        state.content_height = 100;
        state.scroll_offset = 50;

        state.scroll_to_top();
        assert_eq!(state.scroll_offset, 0);

        state.scroll_to_bottom();
        assert_eq!(state.scroll_offset, 99);
    }

    #[test]
    fn test_reset() {
        let mut state = PreviewState::new();
        state.scroll_offset = 50;
        state.content_height = 100;

        state.reset();
        assert_eq!(state.scroll_offset, 0);
        assert_eq!(state.content_height, 0);
    }

    #[test]
    fn test_render_markdown_fallback() {
        let content = "# Heading\n\nSome text\n\n- List item";
        let rendered = render_markdown_fallback(content);

        assert!(!rendered.lines.is_empty());
    }
}
