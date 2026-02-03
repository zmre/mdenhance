//! Folder tree panel widget for contextual directory navigation.
//!
//! Displays the directory structure with highlighting for:
//! - Current file location (red)
//! - Suggested destination (green)
//!
//! Supports keyboard navigation for folder selection as custom destination.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// A node in the folder tree structure.
#[derive(Debug, Clone)]
pub struct FolderNode {
    /// The folder name (not full path).
    pub name: String,
    /// The full path to this folder.
    pub path: PathBuf,
    /// The depth level (0 = root children).
    pub depth: usize,
    /// Whether this node is expanded.
    pub expanded: bool,
    /// Whether this node has children.
    pub has_children: bool,
}

/// State for the folder tree panel widget.
#[derive(Debug, Clone)]
pub struct FolderTreePanel {
    /// All folder nodes in display order.
    nodes: Vec<FolderNode>,

    /// Currently selected index.
    selected_index: usize,

    /// Scroll offset for display.
    scroll_offset: usize,

    /// Root directory of the tree.
    root_dir: PathBuf,

    /// Current file's parent directory (highlighted in red).
    current_location: Option<PathBuf>,

    /// Suggested destination directory (highlighted in green).
    suggested_location: Option<PathBuf>,

    /// Maximum depth to display.
    max_depth: usize,

    /// Set of expanded folder paths.
    expanded_paths: HashSet<PathBuf>,

    /// Height available for display (set during render).
    visible_height: usize,
}

impl FolderTreePanel {
    /// Create a new folder tree panel.
    ///
    /// # Arguments
    /// * `root_dir` - The root directory to display
    /// * `current_location` - The current file's parent directory (will be highlighted red)
    /// * `suggested_location` - The suggested destination (will be highlighted green)
    pub fn new(
        root_dir: PathBuf,
        current_location: Option<PathBuf>,
        suggested_location: Option<PathBuf>,
    ) -> Self {
        let mut panel = Self {
            nodes: Vec::new(),
            selected_index: 0,
            scroll_offset: 0,
            root_dir,
            current_location,
            suggested_location,
            max_depth: 10,
            expanded_paths: HashSet::new(),
            visible_height: 20,
        };

        // Expand the path to current location by default
        if let Some(current) = panel.current_location.clone() {
            panel.expand_path_to(&current);
        }

        // Also expand path to suggested location
        if let Some(suggested) = panel.suggested_location.clone() {
            panel.expand_path_to(&suggested);
        }

        panel.rebuild_tree();
        panel
    }

    /// Set the maximum depth for tree display.
    pub fn set_max_depth(&mut self, depth: usize) {
        self.max_depth = depth;
        self.rebuild_tree();
    }

    /// Get the currently selected folder path.
    pub fn selected_path(&self) -> Option<&PathBuf> {
        self.nodes.get(self.selected_index).map(|n| &n.path)
    }

    /// Get the selected folder's path, consuming for use.
    pub fn take_selected_path(&self) -> Option<PathBuf> {
        self.selected_path().cloned()
    }

    /// Expand the tree to show a specific path.
    fn expand_path_to(&mut self, target: &Path) {
        // Add all ancestor directories to expanded set
        let mut current = target.to_path_buf();
        while current.starts_with(&self.root_dir) && current != self.root_dir {
            self.expanded_paths.insert(current.clone());
            if let Some(parent) = current.parent() {
                current = parent.to_path_buf();
            } else {
                break;
            }
        }
    }

    /// Rebuild the flattened tree from the file system.
    fn rebuild_tree(&mut self) {
        self.nodes.clear();
        self.build_tree_recursive(&self.root_dir.clone(), 0);

        // Ensure selected index is valid
        if self.selected_index >= self.nodes.len() && !self.nodes.is_empty() {
            self.selected_index = self.nodes.len() - 1;
        }
    }

    /// Recursively build tree nodes from the file system.
    fn build_tree_recursive(&mut self, dir: &Path, depth: usize) {
        // Stop at max depth
        if depth > self.max_depth {
            return;
        }

        // Read directory entries
        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(_) => return,
        };

        // Collect and filter directory entries
        let mut dirs: Vec<_> = entries
            .filter_map(|e| e.ok())
            .filter(|e| {
                // Only include directories
                e.file_type().map(|t| t.is_dir()).unwrap_or(false)
            })
            .filter(|e| {
                // Filter hidden directories
                e.file_name()
                    .to_str()
                    .map(|name| !name.starts_with('.'))
                    .unwrap_or(false)
            })
            .collect();

        // Sort alphabetically by name
        dirs.sort_by_key(|a| a.file_name());

        // Create nodes for each directory
        for entry in dirs {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();

            // Check if this directory has subdirectories
            let has_children = Self::has_subdirectories(&path);

            // Check if this node is expanded
            let is_expanded = self.expanded_paths.contains(&path);

            self.nodes.push(FolderNode {
                name,
                path: path.clone(),
                depth,
                expanded: is_expanded,
                has_children,
            });

            // Recurse into expanded directories
            if is_expanded && has_children {
                self.build_tree_recursive(&path, depth + 1);
            }
        }
    }

    /// Check if a directory has any non-hidden subdirectories.
    fn has_subdirectories(dir: &Path) -> bool {
        if let Ok(entries) = std::fs::read_dir(dir) {
            entries
                .filter_map(|e| e.ok())
                .any(|e| {
                    e.file_type().map(|t| t.is_dir()).unwrap_or(false)
                        && e.file_name()
                            .to_str()
                            .map(|name| !name.starts_with('.'))
                            .unwrap_or(false)
                })
        } else {
            false
        }
    }

    /// Move selection up.
    pub fn select_prev(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
            self.ensure_visible();
        }
    }

    /// Move selection down.
    pub fn select_next(&mut self) {
        if self.selected_index + 1 < self.nodes.len() {
            self.selected_index += 1;
            self.ensure_visible();
        }
    }

    /// Move to first item.
    pub fn select_first(&mut self) {
        self.selected_index = 0;
        self.scroll_offset = 0;
    }

    /// Move to last item.
    pub fn select_last(&mut self) {
        if !self.nodes.is_empty() {
            self.selected_index = self.nodes.len() - 1;
            self.ensure_visible();
        }
    }

    /// Toggle expansion of the selected folder.
    pub fn toggle_expand(&mut self) {
        if let Some(node) = self.nodes.get(self.selected_index)
            && node.has_children
        {
            let path = node.path.clone();
            if self.expanded_paths.contains(&path) {
                self.expanded_paths.remove(&path);
            } else {
                self.expanded_paths.insert(path);
            }
            self.rebuild_tree();
        }
    }

    /// Expand the selected folder (no-op if already expanded or no children).
    pub fn expand(&mut self) {
        if let Some(node) = self.nodes.get(self.selected_index)
            && node.has_children
            && !node.expanded
        {
            self.expanded_paths.insert(node.path.clone());
            self.rebuild_tree();
        }
    }

    /// Collapse the selected folder (no-op if already collapsed).
    pub fn collapse(&mut self) {
        if let Some(node) = self.nodes.get(self.selected_index) {
            if node.expanded {
                self.expanded_paths.remove(&node.path);
                self.rebuild_tree();
            } else if node.depth > 0 {
                // If already collapsed, go to parent
                let parent = node.path.parent().map(|p| p.to_path_buf());
                if let Some(parent_path) = parent {
                    // Find the parent in the node list
                    if let Some(idx) = self.nodes.iter().position(|n| n.path == parent_path) {
                        self.selected_index = idx;
                        self.ensure_visible();
                    }
                }
            }
        }
    }

    /// Ensure the selected item is visible in the viewport.
    fn ensure_visible(&mut self) {
        if self.selected_index < self.scroll_offset {
            self.scroll_offset = self.selected_index;
        } else if self.selected_index >= self.scroll_offset + self.visible_height {
            self.scroll_offset = self.selected_index.saturating_sub(self.visible_height - 1);
        }
    }

    /// Scroll up by a number of lines.
    pub fn scroll_up(&mut self, lines: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(lines);
    }

    /// Scroll down by a number of lines.
    pub fn scroll_down(&mut self, lines: usize) {
        let max_offset = self.nodes.len().saturating_sub(self.visible_height);
        self.scroll_offset = (self.scroll_offset + lines).min(max_offset);
    }

    /// Check if the tree is empty.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Get the total number of visible nodes.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Render the folder tree panel as a modal overlay.
    pub fn render(&mut self, frame: &mut Frame, area: Rect) {
        // Calculate modal area (centered, taking 60% width and 70% height)
        let modal_width = (area.width * 60 / 100).max(40).min(area.width - 4);
        let modal_height = (area.height * 70 / 100).max(10).min(area.height - 4);

        let modal_x = (area.width - modal_width) / 2;
        let modal_y = (area.height - modal_height) / 2;

        let modal_area = Rect {
            x: area.x + modal_x,
            y: area.y + modal_y,
            width: modal_width,
            height: modal_height,
        };

        // Clear the background
        frame.render_widget(Clear, modal_area);

        // Update visible height for scrolling calculations
        self.visible_height = (modal_height.saturating_sub(2)) as usize; // -2 for borders

        // Build content lines
        let mut lines: Vec<Line> = Vec::new();

        for (idx, node) in self.nodes.iter().enumerate().skip(self.scroll_offset) {
            if lines.len() >= self.visible_height {
                break;
            }

            let is_selected = idx == self.selected_index;
            let is_current = self.current_location.as_ref() == Some(&node.path);
            let is_suggested = self.suggested_location.as_ref() == Some(&node.path);

            // Build the line
            let line = self.build_node_line(node, is_selected, is_current, is_suggested);
            lines.push(line);
        }

        // Add empty message if no folders
        if lines.is_empty() {
            lines.push(Line::from(Span::styled(
                "No folders found",
                Style::default().fg(Color::DarkGray),
            )));
        }

        // Create the block with title and keybindings hint
        let title = format!(
            " Folder Selection ({}/{}) ",
            self.selected_index + 1,
            self.nodes.len()
        );

        let block = Block::default()
            .borders(Borders::ALL)
            .title(title)
            .title_bottom(Line::from(" j/k: navigate | l/Enter: expand | h: collapse | Enter: select | Esc: cancel "))
            .border_style(Style::default().fg(Color::Cyan));

        let paragraph = Paragraph::new(lines).block(block);

        frame.render_widget(paragraph, modal_area);

        // Render scrollbar if needed
        if self.nodes.len() > self.visible_height {
            let scrollbar_area = Rect {
                x: modal_area.x + modal_area.width - 1,
                y: modal_area.y + 1,
                width: 1,
                height: modal_area.height - 2,
            };

            let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
                .begin_symbol(Some("^"))
                .end_symbol(Some("v"));

            let mut scrollbar_state = ScrollbarState::new(self.nodes.len())
                .position(self.scroll_offset);

            frame.render_stateful_widget(scrollbar, scrollbar_area, &mut scrollbar_state);
        }
    }

    /// Build a display line for a folder node.
    fn build_node_line(
        &self,
        node: &FolderNode,
        is_selected: bool,
        is_current: bool,
        is_suggested: bool,
    ) -> Line<'static> {
        let mut spans = Vec::new();

        // Selection indicator
        let selector = if is_selected { "> " } else { "  " };
        spans.push(Span::styled(
            selector,
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        ));

        // Indentation
        let indent = "  ".repeat(node.depth);
        spans.push(Span::raw(indent));

        // Expand/collapse indicator
        let expand_symbol = if node.has_children {
            if node.expanded { "v " } else { "> " }
        } else {
            "  "
        };
        spans.push(Span::styled(
            expand_symbol,
            Style::default().fg(Color::DarkGray),
        ));

        // Folder name with appropriate color
        let base_style = if is_current {
            // Current location in red
            Style::default().fg(Color::Red)
        } else if is_suggested {
            // Suggested location in green
            Style::default().fg(Color::Green)
        } else {
            Style::default()
        };

        let name_style = if is_selected {
            base_style.add_modifier(Modifier::BOLD)
        } else {
            base_style
        };

        spans.push(Span::styled(
            format!("{}/", node.name),
            name_style,
        ));

        // Add marker for current/suggested
        if is_current {
            spans.push(Span::styled(
                " (current)",
                Style::default().fg(Color::Red).add_modifier(Modifier::ITALIC),
            ));
        } else if is_suggested {
            spans.push(Span::styled(
                " (suggested)",
                Style::default().fg(Color::Green).add_modifier(Modifier::ITALIC),
            ));
        }

        Line::from(spans)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn create_test_dir() -> TempDir {
        let dir = TempDir::with_prefix("test_folder_panel_").unwrap();

        // Create nested structure
        fs::create_dir_all(dir.path().join("docs/projects")).unwrap();
        fs::create_dir_all(dir.path().join("docs/notes")).unwrap();
        fs::create_dir_all(dir.path().join("images")).unwrap();
        fs::create_dir_all(dir.path().join(".git")).unwrap(); // hidden, should be filtered

        dir
    }

    #[test]
    fn test_new_panel() {
        let dir = create_test_dir();
        let panel = FolderTreePanel::new(dir.path().to_path_buf(), None, None);

        // Should have top-level folders (docs, images)
        // .git is hidden so should be excluded
        assert!(panel.len() >= 2);
    }

    #[test]
    fn test_hidden_folders_filtered() {
        let dir = create_test_dir();
        let panel = FolderTreePanel::new(dir.path().to_path_buf(), None, None);

        // .git should not appear
        let has_git = panel.nodes.iter().any(|n| n.name == ".git");
        assert!(!has_git);
    }

    #[test]
    fn test_navigation() {
        let dir = create_test_dir();
        let mut panel = FolderTreePanel::new(dir.path().to_path_buf(), None, None);

        if panel.len() >= 2 {
            // Start at first
            assert_eq!(panel.selected_index, 0);

            // Move down
            panel.select_next();
            assert_eq!(panel.selected_index, 1);

            // Move up
            panel.select_prev();
            assert_eq!(panel.selected_index, 0);

            // Can't go above 0
            panel.select_prev();
            assert_eq!(panel.selected_index, 0);
        }
    }

    #[test]
    fn test_expand_collapse() {
        let dir = create_test_dir();
        let mut panel = FolderTreePanel::new(dir.path().to_path_buf(), None, None);

        // Find docs folder
        if let Some(idx) = panel.nodes.iter().position(|n| n.name == "docs") {
            panel.selected_index = idx;
            let initial_len = panel.len();

            // Expand docs
            panel.expand();
            // Should now show projects and notes
            assert!(panel.len() > initial_len);

            // Collapse docs
            panel.collapse();
            assert_eq!(panel.len(), initial_len);
        }
    }

    #[test]
    fn test_selected_path() {
        let dir = create_test_dir();
        let panel = FolderTreePanel::new(dir.path().to_path_buf(), None, None);

        if !panel.is_empty() {
            let path = panel.selected_path();
            assert!(path.is_some());
            assert!(path.unwrap().starts_with(dir.path()));
        }
    }

    #[test]
    fn test_current_location_highlighting() {
        let dir = create_test_dir();
        let current = dir.path().join("docs");
        let panel = FolderTreePanel::new(
            dir.path().to_path_buf(),
            Some(current.clone()),
            None,
        );

        // Find docs folder
        if let Some(node) = panel.nodes.iter().find(|n| n.name == "docs") {
            assert_eq!(node.path, current);
        }
    }

    #[test]
    fn test_auto_expand_to_location() {
        let dir = create_test_dir();
        let nested = dir.path().join("docs/projects");
        let panel = FolderTreePanel::new(
            dir.path().to_path_buf(),
            Some(nested.clone()),
            None,
        );

        // docs should be expanded to show projects
        let docs_expanded = panel.expanded_paths.contains(&dir.path().join("docs"));
        assert!(docs_expanded);

        // projects should be in the tree
        let has_projects = panel.nodes.iter().any(|n| n.name == "projects");
        assert!(has_projects);
    }

    #[test]
    fn test_jump_to_first_last() {
        let dir = create_test_dir();
        let mut panel = FolderTreePanel::new(dir.path().to_path_buf(), None, None);

        if panel.len() >= 2 {
            // Jump to last
            panel.select_last();
            assert_eq!(panel.selected_index, panel.len() - 1);

            // Jump to first
            panel.select_first();
            assert_eq!(panel.selected_index, 0);
        }
    }

    #[test]
    fn test_empty_directory() {
        let dir = TempDir::with_prefix("test_empty_").unwrap();
        // Empty directory - no subdirectories

        let panel = FolderTreePanel::new(dir.path().to_path_buf(), None, None);
        assert!(panel.is_empty());
    }
}
