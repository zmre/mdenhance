//! Markdown preview pane widget.
//!
//! Renders markdown content with syntax highlighting using tui-markdown.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

use super::theme::Theme;

/// Markdown styler that applies theme-aware styling to markdown content.
#[derive(Debug, Clone)]
pub struct MarkdownStyler {
    /// Style for H1 headings.
    pub h1_style: Style,
    /// Style for H2 headings.
    pub h2_style: Style,
    /// Style for H3+ headings.
    pub h3_style: Style,
    /// Style for code blocks (background).
    pub code_block_style: Style,
    /// Style for inline code.
    pub inline_code_style: Style,
    /// Style for bold text.
    pub bold_style: Style,
    /// Style for italic text.
    pub italic_style: Style,
    /// Style for list bullets.
    pub bullet_style: Style,
    /// Style for blockquotes.
    pub quote_style: Style,
    /// Style for links.
    pub link_style: Style,
    /// Style for frontmatter keys.
    pub frontmatter_key_style: Style,
    /// Style for frontmatter values.
    pub frontmatter_value_style: Style,
    /// Normal text style.
    pub text_style: Style,
}

impl Default for MarkdownStyler {
    fn default() -> Self {
        Self::from_theme(&Theme::dark())
    }
}

impl MarkdownStyler {
    /// Create a styler from a theme.
    pub fn from_theme(theme: &Theme) -> Self {
        Self {
            h1_style: Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
            h2_style: Style::default()
                .fg(theme.secondary)
                .add_modifier(Modifier::BOLD),
            h3_style: Style::default()
                .fg(theme.success)
                .add_modifier(Modifier::BOLD),
            code_block_style: Style::default()
                .fg(theme.warning)
                .bg(Color::Rgb(40, 40, 40)), // Subtle dark background
            inline_code_style: Style::default()
                .fg(theme.warning)
                .add_modifier(Modifier::DIM),
            bold_style: Style::default().add_modifier(Modifier::BOLD),
            italic_style: Style::default().add_modifier(Modifier::ITALIC),
            bullet_style: Style::default().fg(theme.warning),
            quote_style: Style::default()
                .fg(theme.text_dim)
                .add_modifier(Modifier::ITALIC),
            link_style: Style::default()
                .fg(theme.secondary)
                .add_modifier(Modifier::UNDERLINED),
            frontmatter_key_style: Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
            frontmatter_value_style: Style::default().fg(theme.text),
            text_style: Style::default().fg(theme.text),
        }
    }

    /// Render markdown content to styled text.
    pub fn render(&self, content: &str) -> Text<'static> {
        let mut lines: Vec<Line<'static>> = Vec::new();
        let mut in_code_block = false;
        let mut in_frontmatter = false;
        let mut frontmatter_started = false;

        for line in content.lines() {
            // Handle frontmatter (YAML between --- delimiters)
            if line == "---" {
                if !frontmatter_started {
                    frontmatter_started = true;
                    in_frontmatter = true;
                    lines.push(Line::from(Span::styled(
                        "─── Frontmatter ───".to_string(),
                        self.frontmatter_key_style,
                    )));
                    continue;
                } else if in_frontmatter {
                    in_frontmatter = false;
                    lines.push(Line::from(Span::styled(
                        "───────────────────".to_string(),
                        Style::default().fg(Color::DarkGray),
                    )));
                    lines.push(Line::from("")); // Blank line after frontmatter
                    continue;
                }
            }

            // Render frontmatter as key-value pairs
            if in_frontmatter {
                lines.push(self.render_frontmatter_line(line));
                continue;
            }

            // Handle code blocks
            if line.starts_with("```") {
                in_code_block = !in_code_block;
                if in_code_block {
                    // Start of code block - show language hint if present
                    let lang = line.trim_start_matches('`');
                    if !lang.is_empty() {
                        lines.push(Line::from(Span::styled(
                            format!("┌─ {} ", lang),
                            Style::default().fg(Color::DarkGray),
                        )));
                    } else {
                        lines.push(Line::from(Span::styled(
                            "┌───".to_string(),
                            Style::default().fg(Color::DarkGray),
                        )));
                    }
                } else {
                    lines.push(Line::from(Span::styled(
                        "└───".to_string(),
                        Style::default().fg(Color::DarkGray),
                    )));
                }
                continue;
            }

            if in_code_block {
                lines.push(Line::from(vec![
                    Span::styled("│ ", Style::default().fg(Color::DarkGray)),
                    Span::styled(line.to_string(), self.code_block_style),
                ]));
                continue;
            }

            // Handle headings
            if let Some(styled_line) = self.try_render_heading(line) {
                lines.push(styled_line);
                continue;
            }

            // Handle lists
            if let Some(styled_line) = self.try_render_list_item(line) {
                lines.push(styled_line);
                continue;
            }

            // Handle blockquotes
            if let Some(stripped) = line.strip_prefix("> ") {
                lines.push(Line::from(vec![
                    Span::styled("│ ", self.quote_style),
                    Span::styled(stripped.to_string(), self.quote_style),
                ]));
                continue;
            }

            // Handle horizontal rules
            if line == "---" || line == "***" || line == "___" {
                lines.push(Line::from(Span::styled(
                    "────────────────────────────────".to_string(),
                    Style::default().fg(Color::DarkGray),
                )));
                continue;
            }

            // Regular text with inline styling
            lines.push(self.render_inline_styles(line));
        }

        Text::from(lines)
    }

    /// Try to render a heading, returns None if not a heading.
    #[allow(clippy::manual_map)]
    fn try_render_heading(&self, line: &str) -> Option<Line<'static>> {
        if let Some(stripped) = line.strip_prefix("# ") {
            Some(Line::from(Span::styled(
                format!("█ {}", stripped),
                self.h1_style,
            )))
        } else if let Some(stripped) = line.strip_prefix("## ") {
            Some(Line::from(Span::styled(
                format!("▓ {}", stripped),
                self.h2_style,
            )))
        } else if let Some(stripped) = line.strip_prefix("### ") {
            Some(Line::from(Span::styled(
                format!("▒ {}", stripped),
                self.h3_style,
            )))
        } else if let Some(stripped) = line.strip_prefix("#### ") {
            Some(Line::from(Span::styled(
                format!("░ {}", stripped),
                self.h3_style,
            )))
        } else if let Some(stripped) = line.strip_prefix("##### ") {
            Some(Line::from(Span::styled(
                format!("  {}", stripped),
                self.h3_style,
            )))
        } else if let Some(stripped) = line.strip_prefix("###### ") {
            Some(Line::from(Span::styled(
                format!("  {}", stripped),
                self.h3_style,
            )))
        } else {
            None
        }
    }

    /// Try to render a list item, returns None if not a list.
    fn try_render_list_item(&self, line: &str) -> Option<Line<'static>> {
        // Unordered lists
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();
        let indent_str = " ".repeat(indent);

        if let Some(stripped) = trimmed.strip_prefix("- ") {
            return Some(Line::from(vec![
                Span::raw(indent_str),
                Span::styled("• ", self.bullet_style),
                Span::raw(stripped.to_string()),
            ]));
        }
        if let Some(stripped) = trimmed.strip_prefix("* ") {
            return Some(Line::from(vec![
                Span::raw(indent_str),
                Span::styled("• ", self.bullet_style),
                Span::raw(stripped.to_string()),
            ]));
        }

        // Ordered lists (1. 2. etc.)
        if let Some(dot_pos) = trimmed.find(". ") {
            let prefix = &trimmed[..dot_pos];
            if prefix.chars().all(|c| c.is_ascii_digit()) {
                let text = &trimmed[dot_pos + 2..];
                return Some(Line::from(vec![
                    Span::raw(indent_str),
                    Span::styled(format!("{}. ", prefix), self.bullet_style),
                    Span::raw(text.to_string()),
                ]));
            }
        }

        // Task lists
        if let Some(rest) = trimmed.strip_prefix("- [ ] ") {
            return Some(Line::from(vec![
                Span::raw(indent_str),
                Span::styled("☐ ", self.bullet_style),
                Span::raw(rest.to_string()),
            ]));
        }
        if let Some(rest) = trimmed
            .strip_prefix("- [x] ")
            .or_else(|| trimmed.strip_prefix("- [X] "))
        {
            return Some(Line::from(vec![
                Span::raw(indent_str),
                Span::styled("☑ ", Style::default().fg(Color::Green)),
                Span::raw(rest.to_string()),
            ]));
        }

        None
    }

    /// Render inline styles (bold, italic, code, links).
    fn render_inline_styles(&self, line: &str) -> Line<'static> {
        let mut spans: Vec<Span<'static>> = Vec::new();
        let mut current = String::new();
        let chars: Vec<char> = line.chars().collect();
        let len = chars.len();
        let mut i = 0;

        while i < len {
            // Check for inline code
            if chars[i] == '`' {
                if !current.is_empty() {
                    spans.push(Span::raw(std::mem::take(&mut current)));
                }
                i += 1;
                while i < len && chars[i] != '`' {
                    current.push(chars[i]);
                    i += 1;
                }
                if i < len {
                    spans.push(Span::styled(
                        std::mem::take(&mut current),
                        self.inline_code_style,
                    ));
                    i += 1;
                }
                continue;
            }

            // Check for bold (**text**)
            if i + 1 < len && chars[i] == '*' && chars[i + 1] == '*' {
                if !current.is_empty() {
                    spans.push(Span::raw(std::mem::take(&mut current)));
                }
                i += 2;
                while i + 1 < len && !(chars[i] == '*' && chars[i + 1] == '*') {
                    current.push(chars[i]);
                    i += 1;
                }
                if i + 1 < len {
                    spans.push(Span::styled(std::mem::take(&mut current), self.bold_style));
                    i += 2;
                }
                continue;
            }

            // Check for italic (*text*)
            if chars[i] == '*' && (i + 1 >= len || chars[i + 1] != '*') {
                if !current.is_empty() {
                    spans.push(Span::raw(std::mem::take(&mut current)));
                }
                i += 1;
                while i < len && chars[i] != '*' {
                    current.push(chars[i]);
                    i += 1;
                }
                if i < len {
                    spans.push(Span::styled(
                        std::mem::take(&mut current),
                        self.italic_style,
                    ));
                    i += 1;
                }
                continue;
            }

            // Check for links [text](url)
            if chars[i] == '[' {
                if !current.is_empty() {
                    spans.push(Span::raw(std::mem::take(&mut current)));
                }
                let mut link_text = String::new();
                i += 1;
                while i < len && chars[i] != ']' {
                    link_text.push(chars[i]);
                    i += 1;
                }
                if i + 1 < len && chars[i] == ']' && chars[i + 1] == '(' {
                    i += 2;
                    // Skip the URL
                    while i < len && chars[i] != ')' {
                        i += 1;
                    }
                    if i < len {
                        spans.push(Span::styled(link_text, self.link_style));
                        i += 1;
                    }
                } else {
                    // Not a link, just text
                    current.push('[');
                    current.push_str(&link_text);
                }
                continue;
            }

            current.push(chars[i]);
            i += 1;
        }

        if !current.is_empty() {
            spans.push(Span::raw(current));
        }

        if spans.is_empty() {
            Line::from("")
        } else {
            Line::from(spans)
        }
    }

    /// Render a frontmatter line as key: value.
    fn render_frontmatter_line(&self, line: &str) -> Line<'static> {
        if let Some(colon_pos) = line.find(':') {
            let key = &line[..colon_pos];
            let value = line[colon_pos + 1..].trim();
            Line::from(vec![
                Span::styled(format!("  {}: ", key), self.frontmatter_key_style),
                Span::styled(value.to_string(), self.frontmatter_value_style),
            ])
        } else {
            Line::from(Span::styled(
                format!("  {}", line),
                self.frontmatter_value_style,
            ))
        }
    }
}

/// A request to load a preview, with debouncing support.
///
/// When the user navigates quickly through files, we don't want to load
/// the preview for every file they pass through. Instead, we wait for
/// a short debounce period before loading.
#[derive(Debug, Clone)]
pub struct PreviewRequest {
    /// Path to the file to preview.
    pub path: PathBuf,
    /// When the request was created.
    pub requested_at: Instant,
    /// Debounce duration (how long to wait before loading).
    pub debounce: Duration,
}

impl PreviewRequest {
    /// Default debounce duration (50ms per spec).
    pub const DEFAULT_DEBOUNCE: Duration = Duration::from_millis(50);

    /// Create a new preview request with default debounce.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            requested_at: Instant::now(),
            debounce: Self::DEFAULT_DEBOUNCE,
        }
    }

    /// Create a new preview request with custom debounce.
    pub fn with_debounce(path: impl Into<PathBuf>, debounce: Duration) -> Self {
        Self {
            path: path.into(),
            requested_at: Instant::now(),
            debounce,
        }
    }

    /// Check if the debounce period has elapsed and preview should be loaded.
    pub fn is_ready(&self) -> bool {
        self.requested_at.elapsed() >= self.debounce
    }

    /// Get time remaining until ready (for timer scheduling).
    pub fn time_until_ready(&self) -> Duration {
        self.debounce.saturating_sub(self.requested_at.elapsed())
    }

    /// Check if this request is for the same path as another.
    pub fn same_path(&self, other: &PreviewRequest) -> bool {
        self.path == other.path
    }
}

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
    render_preview_with_theme(frame, area, state, content, title, is_focused, None)
}

/// Render markdown preview with optional theme.
pub fn render_preview_with_theme(
    frame: &mut Frame,
    area: Rect,
    state: &mut PreviewState,
    content: Option<&str>,
    title: &str,
    is_focused: bool,
    theme: Option<&Theme>,
) {
    let theme = theme.cloned().unwrap_or_default();

    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(if is_focused {
            theme.border_focused_style()
        } else {
            theme.border_unfocused_style()
        });

    let _inner_area = block.inner(area);

    // Render empty state if no content
    let Some(markdown) = content else {
        let empty_text = Text::from(vec![
            Line::from(""),
            Line::from(Span::styled(
                "Select a file to preview",
                theme.text_dim_style(),
            )),
        ]);
        let paragraph = Paragraph::new(empty_text)
            .block(block)
            .wrap(Wrap { trim: false });
        frame.render_widget(paragraph, area);
        return;
    };

    // Render markdown content with theme-aware styling
    let styler = MarkdownStyler::from_theme(&theme);
    let rendered = styler.render(markdown);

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
    render_frontmatter_preview_with_theme(frame, area, frontmatter, title, None)
}

/// Render frontmatter preview with optional theme.
pub fn render_frontmatter_preview_with_theme(
    frame: &mut Frame,
    area: Rect,
    frontmatter: &[(String, String)],
    title: &str,
    theme: Option<&Theme>,
) {
    let theme = theme.cloned().unwrap_or_default();
    let styler = MarkdownStyler::from_theme(&theme);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(theme.border_unfocused_style());

    let lines: Vec<Line<'static>> = frontmatter
        .iter()
        .map(|(key, value)| {
            Line::from(vec![
                Span::styled(format!("{}: ", key), styler.frontmatter_key_style),
                Span::styled(value.clone(), styler.frontmatter_value_style),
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

    // PreviewRequest tests

    #[test]
    fn test_preview_request_new() {
        let request = PreviewRequest::new("/test/file.md");
        assert_eq!(request.path, PathBuf::from("/test/file.md"));
        assert_eq!(request.debounce, PreviewRequest::DEFAULT_DEBOUNCE);
    }

    #[test]
    fn test_preview_request_with_debounce() {
        let debounce = Duration::from_millis(100);
        let request = PreviewRequest::with_debounce("/test/file.md", debounce);
        assert_eq!(request.debounce, debounce);
    }

    #[test]
    fn test_preview_request_is_ready_immediate() {
        // With zero debounce, should be immediately ready
        let request = PreviewRequest::with_debounce("/test/file.md", Duration::ZERO);
        assert!(request.is_ready());
    }

    #[test]
    fn test_preview_request_same_path() {
        let request1 = PreviewRequest::new("/test/file.md");
        let request2 = PreviewRequest::new("/test/file.md");
        let request3 = PreviewRequest::new("/test/other.md");

        assert!(request1.same_path(&request2));
        assert!(!request1.same_path(&request3));
    }

    // MarkdownStyler tests

    #[test]
    fn test_markdown_styler_from_theme() {
        let theme = Theme::dark();
        let styler = MarkdownStyler::from_theme(&theme);

        // Check that styles are set based on theme
        assert_eq!(styler.h1_style.fg, Some(theme.primary));
        assert_eq!(styler.h2_style.fg, Some(theme.secondary));
        assert_eq!(styler.h3_style.fg, Some(theme.success));
    }

    #[test]
    fn test_markdown_styler_headings() {
        let styler = MarkdownStyler::default();

        let content = "# H1 Heading\n## H2 Heading\n### H3 Heading";
        let rendered = styler.render(content);

        assert_eq!(rendered.lines.len(), 3);
        // Check that headings have styled prefixes
        let h1_line = &rendered.lines[0];
        assert!(!h1_line.spans.is_empty());
    }

    #[test]
    fn test_markdown_styler_code_blocks() {
        let styler = MarkdownStyler::default();

        let content = "```rust\nfn main() {}\n```";
        let rendered = styler.render(content);

        // Should have: start marker, code line, end marker
        assert_eq!(rendered.lines.len(), 3);
    }

    #[test]
    fn test_markdown_styler_lists() {
        let styler = MarkdownStyler::default();

        let content = "- Item 1\n- Item 2\n* Item 3";
        let rendered = styler.render(content);

        assert_eq!(rendered.lines.len(), 3);
        // Check that bullet points are styled
        for line in &rendered.lines {
            assert!(line.spans.len() >= 2); // Bullet + text
        }
    }

    #[test]
    fn test_markdown_styler_ordered_lists() {
        let styler = MarkdownStyler::default();

        let content = "1. First\n2. Second\n3. Third";
        let rendered = styler.render(content);

        assert_eq!(rendered.lines.len(), 3);
    }

    #[test]
    fn test_markdown_styler_task_lists() {
        let styler = MarkdownStyler::default();

        let content = "- [ ] Unchecked\n- [x] Checked";
        let rendered = styler.render(content);

        assert_eq!(rendered.lines.len(), 2);
    }

    #[test]
    fn test_markdown_styler_frontmatter() {
        let styler = MarkdownStyler::default();

        let content = "---\ntitle: Test\ntags: [one, two]\n---\n\n# Heading";
        let rendered = styler.render(content);

        // Should have: frontmatter header, title line, tags line, divider, blank, heading
        assert!(rendered.lines.len() >= 5);
    }

    #[test]
    fn test_markdown_styler_inline_code() {
        let styler = MarkdownStyler::default();

        let content = "Use `inline code` here";
        let rendered = styler.render(content);

        assert_eq!(rendered.lines.len(), 1);
        // Should have multiple spans: "Use ", styled code, " here"
        assert!(rendered.lines[0].spans.len() >= 2);
    }

    #[test]
    fn test_markdown_styler_bold() {
        let styler = MarkdownStyler::default();

        let content = "This is **bold** text";
        let rendered = styler.render(content);

        assert_eq!(rendered.lines.len(), 1);
        assert!(rendered.lines[0].spans.len() >= 2);
    }

    #[test]
    fn test_markdown_styler_italic() {
        let styler = MarkdownStyler::default();

        let content = "This is *italic* text";
        let rendered = styler.render(content);

        assert_eq!(rendered.lines.len(), 1);
        assert!(rendered.lines[0].spans.len() >= 2);
    }

    #[test]
    fn test_markdown_styler_links() {
        let styler = MarkdownStyler::default();

        let content = "Check [this link](https://example.com)";
        let rendered = styler.render(content);

        assert_eq!(rendered.lines.len(), 1);
        assert!(rendered.lines[0].spans.len() >= 2);
    }

    #[test]
    fn test_markdown_styler_blockquotes() {
        let styler = MarkdownStyler::default();

        let content = "> This is a quote";
        let rendered = styler.render(content);

        assert_eq!(rendered.lines.len(), 1);
        assert!(rendered.lines[0].spans.len() >= 2);
    }

    #[test]
    fn test_markdown_styler_complex_document() {
        let styler = MarkdownStyler::default();

        let content = r#"---
title: Test Document
author: Test Author
---

# Main Heading

This is a paragraph with **bold** and *italic* text.

## Code Example

```rust
fn main() {
    println!("Hello");
}
```

## Lists

- Item one
- Item two
  - Nested item

1. First
2. Second

> A blockquote

Check [this link](https://example.com) for more."#;

        let rendered = styler.render(content);

        // Should render without panicking and have multiple lines
        assert!(rendered.lines.len() > 10);
    }

    #[test]
    fn test_markdown_styler_light_theme() {
        let theme = Theme::light();
        let styler = MarkdownStyler::from_theme(&theme);

        let content = "# Heading\n\nSome text";
        let rendered = styler.render(content);

        // Light theme should work just as well
        assert!(!rendered.lines.is_empty());
    }
}
