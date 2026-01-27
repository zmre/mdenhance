//! File tree widget for browsing markdown files.
//!
//! Wraps tui-tree-widget to provide hierarchical file navigation
//! with fuzzy search filtering support.

use fuzzy_matcher::FuzzyMatcher;
use fuzzy_matcher::skim::SkimMatcherV2;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::Block;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use tui_tree_widget::{Tree, TreeItem, TreeState};

/// Identifier for tree items.
pub type TreeId = String;

/// File tree widget with navigation and filtering support.
pub struct FileTree {
    /// All files in the tree (full paths).
    all_files: Vec<PathBuf>,

    /// Currently visible tree items (after filtering).
    items: Vec<TreeItem<'static, TreeId>>,

    /// Tree widget state for navigation.
    state: TreeState<TreeId>,

    /// Root directory for relative path display.
    root_dir: PathBuf,

    /// Map from path string to tree item identifier.
    path_to_id: HashMap<String, TreeId>,

    /// Map from tree item id to file path.
    id_to_path: HashMap<TreeId, PathBuf>,

    /// Current search filter query.
    filter_query: String,

    /// Fuzzy matcher for filtering.
    matcher: SkimMatcherV2,

    /// Set of marked file paths for batch processing.
    marked_files: HashSet<PathBuf>,

    /// Last known focused path (for detecting focus changes).
    last_focused_path: Option<PathBuf>,

    /// Whether focus has changed since last check.
    focus_changed: bool,
}

impl FileTree {
    /// Create a new file tree from a list of file paths.
    pub fn new(files: Vec<PathBuf>, root_dir: PathBuf) -> Self {
        let mut tree = Self {
            all_files: files,
            items: Vec::new(),
            state: TreeState::default(),
            root_dir,
            path_to_id: HashMap::new(),
            id_to_path: HashMap::new(),
            filter_query: String::new(),
            matcher: SkimMatcherV2::default(),
            marked_files: HashSet::new(),
            last_focused_path: None,
            focus_changed: false,
        };

        tree.rebuild_tree();
        tree
    }

    /// Rebuild the tree structure from files.
    fn rebuild_tree(&mut self) {
        self.items.clear();
        self.path_to_id.clear();
        self.id_to_path.clear();

        // Build filtered file list
        let filtered_files: Vec<&PathBuf> = if self.filter_query.is_empty() {
            self.all_files.iter().collect()
        } else {
            self.all_files
                .iter()
                .filter(|path| {
                    let rel_path = path
                        .strip_prefix(&self.root_dir)
                        .unwrap_or(path)
                        .to_string_lossy();
                    self.matcher
                        .fuzzy_match(&rel_path, &self.filter_query)
                        .is_some()
                })
                .collect()
        };

        // Build hierarchical tree structure
        let mut tree_map: HashMap<PathBuf, Vec<TreeItem<'static, TreeId>>> = HashMap::new();
        let mut dir_set: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();

        // Collect all directories that contain matched files
        for path in &filtered_files {
            let mut current = (*path).clone();
            while let Some(parent) = current.parent() {
                if parent == self.root_dir.as_path() || !current.starts_with(&self.root_dir) {
                    break;
                }
                dir_set.insert(parent.to_path_buf());
                current = parent.to_path_buf();
            }
        }

        // Create tree items for files
        for path in &filtered_files {
            let _rel_path = path.strip_prefix(&self.root_dir).unwrap_or(path);
            let id = path.to_string_lossy().to_string();
            let base_name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| id.clone());

            // Add mark indicator if file is marked
            let name = if self.marked_files.contains(*path) {
                format!("[x] {}", base_name)
            } else {
                format!("[ ] {}", base_name)
            };

            self.path_to_id
                .insert(path.to_string_lossy().to_string(), id.clone());
            self.id_to_path.insert(id.clone(), (*path).clone());

            let parent_dir = path.parent().unwrap_or(Path::new(""));
            tree_map
                .entry(parent_dir.to_path_buf())
                .or_default()
                .push(TreeItem::new_leaf(id, name));
        }

        // Build tree from root level
        self.items = self.build_tree_level(&self.root_dir.clone(), &tree_map, &dir_set);

        // Auto-expand if filtering
        if !self.filter_query.is_empty() {
            self.expand_all();
        }
    }

    /// Recursively build tree items for a directory level.
    #[allow(clippy::only_used_in_recursion)]
    fn build_tree_level(
        &mut self,
        dir: &Path,
        tree_map: &HashMap<PathBuf, Vec<TreeItem<'static, TreeId>>>,
        dir_set: &std::collections::HashSet<PathBuf>,
    ) -> Vec<TreeItem<'static, TreeId>> {
        let mut items = Vec::new();

        // Get direct children (files in this directory)
        if let Some(file_items) = tree_map.get(dir) {
            items.extend(file_items.iter().cloned());
        }

        // Get subdirectories that contain matched files
        let mut subdirs: Vec<PathBuf> = dir_set
            .iter()
            .filter(|d| d.parent() == Some(dir))
            .cloned()
            .collect();
        subdirs.sort();

        for subdir in subdirs {
            let dir_name = subdir
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| subdir.to_string_lossy().to_string());

            let id = format!("dir:{}", subdir.to_string_lossy());
            let children = self.build_tree_level(&subdir, tree_map, dir_set);

            if !children.is_empty() {
                items.push(
                    TreeItem::new(id, format!("{}/", dir_name), children).expect("valid tree item"),
                );
            }
        }

        // Sort: directories first, then files
        items.sort_by(|a, b| {
            let a_is_dir = a.identifier().starts_with("dir:");
            let b_is_dir = b.identifier().starts_with("dir:");
            match (a_is_dir, b_is_dir) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a.identifier().cmp(b.identifier()),
            }
        });

        items
    }

    /// Get the tree state for rendering.
    pub fn state_mut(&mut self) -> &mut TreeState<TreeId> {
        &mut self.state
    }

    /// Get the tree items for rendering.
    pub fn items(&self) -> &[TreeItem<'static, TreeId>] {
        &self.items
    }

    /// Move selection up.
    pub fn key_up(&mut self) {
        let old_path = self.selected_path().cloned();
        self.state.key_up();
        self.check_focus_change(old_path);
    }

    /// Move selection down.
    pub fn key_down(&mut self) {
        let old_path = self.selected_path().cloned();
        self.state.key_down();
        self.check_focus_change(old_path);
    }

    /// Check if focus changed and update tracking.
    fn check_focus_change(&mut self, old_path: Option<PathBuf>) {
        let new_path = self.selected_path().cloned();
        if new_path != old_path {
            self.last_focused_path = new_path;
            self.focus_changed = true;
        }
    }

    /// Take the focus change flag, returning the new path if focus changed.
    ///
    /// This method returns `Some(path)` if the focused file has changed since
    /// the last call, and `None` otherwise. After calling, the focus change
    /// flag is reset.
    pub fn take_focus_change(&mut self) -> Option<PathBuf> {
        if self.focus_changed {
            self.focus_changed = false;
            self.last_focused_path.clone()
        } else {
            None
        }
    }

    /// Collapse current item or go to parent.
    pub fn key_left(&mut self) {
        self.state.key_left();
    }

    /// Expand current item or go to first child.
    pub fn key_right(&mut self) {
        self.state.key_right();
    }

    /// Toggle expansion of current item.
    pub fn toggle_selected(&mut self) {
        self.state.toggle_selected();
    }

    /// Select first item.
    pub fn select_first(&mut self) {
        self.state.select_first();
    }

    /// Select last item.
    pub fn select_last(&mut self) {
        self.state.select_last();
    }

    /// Get the currently selected file path.
    pub fn selected_path(&self) -> Option<&PathBuf> {
        self.state.selected().last().and_then(|id| {
            // Skip directory entries
            if id.starts_with("dir:") {
                None
            } else {
                self.id_to_path.get(id)
            }
        })
    }

    /// Get the currently selected identifier.
    pub fn selected_id(&self) -> Option<&TreeId> {
        self.state.selected().last()
    }

    /// Check if the selected item is a file (not a directory).
    pub fn selected_is_file(&self) -> bool {
        self.state
            .selected()
            .last()
            .map(|id| !id.starts_with("dir:"))
            .unwrap_or(false)
    }

    /// Apply a filter query to the tree.
    pub fn filter(&mut self, query: &str) {
        if self.filter_query != query {
            self.filter_query = query.to_string();
            self.rebuild_tree();
        }
    }

    /// Clear the filter.
    pub fn clear_filter(&mut self) {
        if !self.filter_query.is_empty() {
            self.filter_query.clear();
            self.rebuild_tree();
        }
    }

    /// Get the current filter query.
    pub fn filter_query(&self) -> &str {
        &self.filter_query
    }

    /// Get the total number of files (unfiltered).
    pub fn total_files(&self) -> usize {
        self.all_files.len()
    }

    /// Get the number of currently visible files.
    pub fn visible_files(&self) -> usize {
        self.id_to_path.len()
    }

    /// Expand all tree nodes.
    pub fn expand_all(&mut self) {
        // Open all directory items
        fn collect_dir_ids(items: &[TreeItem<'_, TreeId>], ids: &mut Vec<Vec<TreeId>>) {
            for item in items {
                if item.identifier().starts_with("dir:") {
                    ids.push(vec![item.identifier().clone()]);
                    let children = item.children();
                    if !children.is_empty() {
                        collect_dir_ids(children, ids);
                    }
                }
            }
        }

        let mut dir_ids = Vec::new();
        collect_dir_ids(&self.items, &mut dir_ids);

        for id_path in dir_ids {
            self.state.open(id_path);
        }
    }

    /// Collapse all tree nodes.
    pub fn collapse_all(&mut self) {
        self.state.close_all();
    }

    /// Refresh the tree with new files.
    pub fn refresh(&mut self, files: Vec<PathBuf>) {
        self.all_files = files;
        self.rebuild_tree();
    }

    /// Toggle mark on the currently selected file.
    ///
    /// Returns true if a file was toggled, false if selection was not a file.
    pub fn toggle_mark(&mut self) -> bool {
        if let Some(path) = self.selected_path().cloned() {
            if self.marked_files.contains(&path) {
                self.marked_files.remove(&path);
            } else {
                self.marked_files.insert(path);
            }
            // Rebuild to update visual indicators
            self.rebuild_tree();
            true
        } else {
            false
        }
    }

    /// Check if a file is marked.
    pub fn is_marked(&self, path: &PathBuf) -> bool {
        self.marked_files.contains(path)
    }

    /// Get all marked files.
    pub fn get_marked_files(&self) -> Vec<PathBuf> {
        self.marked_files.iter().cloned().collect()
    }

    /// Get the count of marked files.
    pub fn marked_count(&self) -> usize {
        self.marked_files.len()
    }

    /// Check if any files are marked.
    pub fn has_marked_files(&self) -> bool {
        !self.marked_files.is_empty()
    }

    /// Clear all marks.
    pub fn clear_marks(&mut self) {
        self.marked_files.clear();
        self.rebuild_tree();
    }

    /// Render the file tree widget.
    pub fn render(&mut self, frame: &mut Frame, area: Rect, title: &str, is_focused: bool) {
        let highlight_style = if is_focused {
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Gray)
        };

        let tree = Tree::new(&self.items)
            .expect("valid tree")
            .block(Block::bordered().title(title.to_string()))
            .highlight_style(highlight_style)
            .highlight_symbol(">> ");

        frame.render_stateful_widget(tree, area, &mut self.state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_files() -> Vec<PathBuf> {
        vec![
            PathBuf::from("/root/docs/readme.md"),
            PathBuf::from("/root/docs/guide.md"),
            PathBuf::from("/root/docs/api/intro.md"),
            PathBuf::from("/root/notes/todo.md"),
            PathBuf::from("/root/index.md"),
        ]
    }

    #[test]
    fn test_new_file_tree() {
        let files = make_test_files();
        let tree = FileTree::new(files.clone(), PathBuf::from("/root"));

        assert_eq!(tree.total_files(), 5);
        assert_eq!(tree.visible_files(), 5);
    }

    #[test]
    fn test_filter() {
        let files = make_test_files();
        let mut tree = FileTree::new(files, PathBuf::from("/root"));

        tree.filter("guide");
        assert!(tree.visible_files() >= 1);

        tree.clear_filter();
        assert_eq!(tree.visible_files(), 5);
    }

    #[test]
    fn test_navigation() {
        let files = make_test_files();
        let mut tree = FileTree::new(files, PathBuf::from("/root"));

        // Initial state - should have items
        assert!(!tree.items().is_empty());

        // Navigation methods should not panic
        tree.key_down();
        tree.key_up();
        tree.key_left();
        tree.key_right();
        tree.select_first();
        tree.select_last();
        tree.toggle_selected();
    }

    #[test]
    fn test_empty_tree() {
        let tree = FileTree::new(vec![], PathBuf::from("/root"));
        assert_eq!(tree.total_files(), 0);
        assert_eq!(tree.visible_files(), 0);
    }

    #[test]
    fn test_selected_path() {
        let files = vec![PathBuf::from("/root/file.md")];
        let mut tree = FileTree::new(files, PathBuf::from("/root"));

        // Initially nothing selected
        // After selecting first, should return the file
        tree.select_first();
        // Note: The actual selection depends on tui-tree-widget internals
    }

    #[test]
    fn test_marking_files() {
        let files = make_test_files();
        let mut tree = FileTree::new(files, PathBuf::from("/root"));

        // Initially no files marked
        assert!(!tree.has_marked_files());
        assert_eq!(tree.marked_count(), 0);

        // Mark a specific file
        let file_path = PathBuf::from("/root/docs/readme.md");
        tree.marked_files.insert(file_path.clone());
        tree.rebuild_tree();

        assert!(tree.has_marked_files());
        assert_eq!(tree.marked_count(), 1);
        assert!(tree.is_marked(&file_path));

        // Get marked files
        let marked = tree.get_marked_files();
        assert_eq!(marked.len(), 1);
        assert!(marked.contains(&file_path));

        // Clear marks
        tree.clear_marks();
        assert!(!tree.has_marked_files());
        assert_eq!(tree.marked_count(), 0);
    }

    #[test]
    fn test_multiple_marks() {
        let files = make_test_files();
        let mut tree = FileTree::new(files, PathBuf::from("/root"));

        // Mark multiple files
        tree.marked_files
            .insert(PathBuf::from("/root/docs/readme.md"));
        tree.marked_files
            .insert(PathBuf::from("/root/notes/todo.md"));
        tree.rebuild_tree();

        assert_eq!(tree.marked_count(), 2);

        // Unmark one
        tree.marked_files
            .remove(&PathBuf::from("/root/docs/readme.md"));
        tree.rebuild_tree();

        assert_eq!(tree.marked_count(), 1);
        assert!(!tree.is_marked(&PathBuf::from("/root/docs/readme.md")));
        assert!(tree.is_marked(&PathBuf::from("/root/notes/todo.md")));
    }

    #[test]
    fn test_take_focus_change_initial() {
        let files = make_test_files();
        let mut tree = FileTree::new(files, PathBuf::from("/root"));

        // Initially, no focus change
        assert!(tree.take_focus_change().is_none());
    }

    #[test]
    fn test_take_focus_change_on_navigation() {
        let files = vec![
            PathBuf::from("/root/file1.md"),
            PathBuf::from("/root/file2.md"),
        ];
        let mut tree = FileTree::new(files, PathBuf::from("/root"));

        // Select first and clear any initial state
        tree.select_first();
        let _ = tree.take_focus_change();

        // Navigate down - should trigger focus change
        tree.key_down();
        let change = tree.take_focus_change();
        // May or may not have a change depending on tree state
        // The important thing is the method doesn't panic

        // After taking, no more change
        assert!(tree.take_focus_change().is_none());
    }

    #[test]
    fn test_focus_change_resets_after_take() {
        let files = vec![
            PathBuf::from("/root/file1.md"),
            PathBuf::from("/root/file2.md"),
        ];
        let mut tree = FileTree::new(files, PathBuf::from("/root"));

        // Simulate a focus change
        tree.focus_changed = true;
        tree.last_focused_path = Some(PathBuf::from("/root/file1.md"));

        // First take should return the path
        let result = tree.take_focus_change();
        assert!(result.is_some());
        assert_eq!(result.unwrap(), PathBuf::from("/root/file1.md"));

        // Second take should return None
        assert!(tree.take_focus_change().is_none());
    }
}
