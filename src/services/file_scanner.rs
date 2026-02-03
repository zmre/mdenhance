//! File scanning service for discovering markdown files.
//!
//! Uses walkdir for recursive directory traversal with async
//! channel pattern for non-blocking UI updates.

use crate::error::Result;
use std::path::{Path, PathBuf};
use tokio::sync::mpsc;
use walkdir::{DirEntry, WalkDir};

/// Progress update during file scanning.
#[derive(Debug, Clone)]
pub enum ScanProgress {
    /// A file was discovered.
    FileFound(PathBuf),
    /// A directory is being entered.
    EnteringDirectory(PathBuf),
    /// Scanning is complete.
    Complete {
        /// Total files found.
        file_count: usize,
        /// Total directories scanned.
        dir_count: usize,
    },
    /// An error occurred during scanning.
    Error(String),
}

/// File scanner for discovering markdown files.
#[derive(Debug, Clone)]
pub struct FileScanner {
    /// Root directory to scan.
    root: PathBuf,
    /// Whether to include hidden files.
    show_hidden: bool,
    /// File extensions to include (lowercase).
    extensions: Vec<String>,
}

impl FileScanner {
    /// Create a new file scanner.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            show_hidden: false,
            extensions: vec!["md".to_string(), "markdown".to_string()],
        }
    }

    /// Set whether to show hidden files.
    pub fn show_hidden(mut self, show: bool) -> Self {
        self.show_hidden = show;
        self
    }

    /// Set custom file extensions to scan for.
    pub fn extensions(mut self, exts: Vec<String>) -> Self {
        self.extensions = exts.into_iter().map(|e| e.to_lowercase()).collect();
        self
    }

    /// Scan synchronously and return all markdown files.
    pub fn scan(&self) -> Result<Vec<PathBuf>> {
        let mut files = Vec::new();
        let show_hidden = self.show_hidden;

        let walker = WalkDir::new(&self.root).follow_links(false);

        for entry in walker
            .into_iter()
            .filter_entry(move |e| show_hidden || !is_hidden(e))
        {
            match entry {
                Ok(entry) => {
                    if self.is_markdown_file(&entry) {
                        files.push(entry.path().to_path_buf());
                    }
                }
                Err(e) => {
                    // Log error but continue scanning
                    eprintln!("Warning: {}", e);
                }
            }
        }

        Ok(files)
    }

    /// Scan asynchronously, sending progress updates via channel.
    pub fn scan_async(&self, tx: mpsc::Sender<ScanProgress>) {
        let root = self.root.clone();
        let show_hidden = self.show_hidden;
        let extensions = self.extensions.clone();

        tokio::spawn(async move {
            let mut file_count = 0;
            let mut dir_count = 0;

            let walker = if show_hidden {
                WalkDir::new(&root).follow_links(false).into_iter()
            } else {
                // Note: We can't use filter_entry in async context easily,
                // so we filter after the fact
                WalkDir::new(&root).follow_links(false).into_iter()
            };

            for entry in walker {
                match entry {
                    Ok(entry) => {
                        // Skip hidden entries if not showing hidden
                        if !show_hidden && is_hidden(&entry) {
                            continue;
                        }

                        if entry.file_type().is_dir() {
                            dir_count += 1;
                            let _ = tx
                                .send(ScanProgress::EnteringDirectory(entry.path().to_path_buf()))
                                .await;
                        } else if entry.file_type().is_file() {
                            let is_markdown = entry
                                .path()
                                .extension()
                                .and_then(|e| e.to_str())
                                .map(|e| extensions.contains(&e.to_lowercase()))
                                .unwrap_or(false);

                            if is_markdown {
                                file_count += 1;
                                let _ = tx
                                    .send(ScanProgress::FileFound(entry.path().to_path_buf()))
                                    .await;
                            }
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(ScanProgress::Error(e.to_string())).await;
                    }
                }
            }

            let _ = tx
                .send(ScanProgress::Complete {
                    file_count,
                    dir_count,
                })
                .await;
        });
    }

    /// Check if a directory entry is a markdown file.
    fn is_markdown_file(&self, entry: &DirEntry) -> bool {
        if !entry.file_type().is_file() {
            return false;
        }

        entry
            .path()
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| self.extensions.contains(&e.to_lowercase()))
            .unwrap_or(false)
    }

    /// Get the root directory.
    pub fn root(&self) -> &Path {
        &self.root
    }
}

/// Check if a directory entry is hidden (starts with .).
fn is_hidden(entry: &DirEntry) -> bool {
    entry
        .file_name()
        .to_str()
        .map(|s| s.starts_with('.'))
        .unwrap_or(false)
}

/// Build a tree structure from a list of file paths.
///
/// Returns a list of (relative_path, depth) tuples sorted for tree display.
pub fn build_file_tree(root: &Path, files: &[PathBuf]) -> Vec<(PathBuf, usize)> {
    let mut tree = Vec::new();

    for file in files {
        if let Ok(relative) = file.strip_prefix(root) {
            let depth = relative.components().count();
            tree.push((relative.to_path_buf(), depth));
        }
    }

    // Sort by path for consistent display
    tree.sort_by(|a, b| a.0.cmp(&b.0));

    tree
}

/// Get all directories containing markdown files.
pub fn get_directories(files: &[PathBuf]) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = files
        .iter()
        .filter_map(|f| f.parent())
        .map(|p| p.to_path_buf())
        .collect();

    dirs.sort();
    dirs.dedup();
    dirs
}

/// Generate a text representation of the folder structure for LLM context.
///
/// Creates an indented tree view of directories suitable for including in
/// prompts to help the LLM understand the project structure.
///
/// # Arguments
///
/// * `root` - The root directory to start from
/// * `max_depth` - Maximum depth to traverse (prevents context overflow)
///
/// # Returns
///
/// A string representation of the folder tree, e.g.:
/// ```text
/// docs/
///   projects/
///   notes/
/// images/
/// ```
///
/// Hidden directories (starting with `.`) are filtered out.
pub fn generate_folder_tree(root: &Path, max_depth: usize) -> String {
    let mut result = String::new();
    generate_folder_tree_recursive(root, 0, max_depth, &mut result);
    result
}

/// Recursive helper for generating folder tree.
fn generate_folder_tree_recursive(
    current: &Path,
    depth: usize,
    max_depth: usize,
    result: &mut String,
) {
    // Stop at max depth
    if depth > max_depth {
        return;
    }

    // Read directory entries
    let entries = match std::fs::read_dir(current) {
        Ok(entries) => entries,
        Err(_) => return,
    };

    // Collect and sort directory entries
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

    // Generate output for each directory
    for entry in dirs {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        let indent = "  ".repeat(depth);

        // Add this directory to output
        result.push_str(&indent);
        result.push_str(&name_str);
        result.push_str("/\n");

        // Recurse into subdirectories
        generate_folder_tree_recursive(&entry.path(), depth + 1, max_depth, result);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use tempfile::TempDir;

    fn create_test_dir() -> TempDir {
        // Use with_prefix to avoid hidden directory names (starting with .)
        let dir = TempDir::with_prefix("test_scanner_").unwrap();

        // Create test structure
        fs::create_dir_all(dir.path().join("docs")).unwrap();
        fs::create_dir_all(dir.path().join("notes")).unwrap();
        fs::create_dir_all(dir.path().join(".hidden")).unwrap();

        File::create(dir.path().join("README.md")).unwrap();
        File::create(dir.path().join("docs/guide.md")).unwrap();
        File::create(dir.path().join("docs/reference.markdown")).unwrap();
        File::create(dir.path().join("notes/note.md")).unwrap();
        File::create(dir.path().join(".hidden/secret.md")).unwrap();
        File::create(dir.path().join("other.txt")).unwrap();

        dir
    }

    #[test]
    fn test_scanner_basic() {
        let dir = create_test_dir();
        let scanner = FileScanner::new(dir.path());
        let files = scanner.scan().unwrap();

        assert_eq!(files.len(), 4); // README.md, guide.md, reference.markdown, note.md
    }

    #[test]
    fn test_scanner_show_hidden() {
        let dir = create_test_dir();
        let scanner = FileScanner::new(dir.path()).show_hidden(true);
        let files = scanner.scan().unwrap();

        assert_eq!(files.len(), 5); // Including secret.md
    }

    #[test]
    fn test_scanner_custom_extensions() {
        let dir = create_test_dir();
        let scanner = FileScanner::new(dir.path()).extensions(vec!["txt".to_string()]);
        let files = scanner.scan().unwrap();

        assert_eq!(files.len(), 1); // Only other.txt
    }

    #[test]
    fn test_is_hidden() {
        let dir = TempDir::new().unwrap();
        fs::create_dir(dir.path().join(".hidden")).unwrap();
        File::create(dir.path().join("visible.md")).unwrap();

        let walker = WalkDir::new(dir.path());
        let entries: Vec<_> = walker.into_iter().filter_map(|e| e.ok()).collect();

        let hidden: Vec<_> = entries.iter().filter(|e| is_hidden(e)).collect();
        let visible: Vec<_> = entries.iter().filter(|e| !is_hidden(e)).collect();

        assert!(!hidden.is_empty());
        assert!(!visible.is_empty());
    }

    #[test]
    fn test_build_file_tree() {
        let root = PathBuf::from("/docs");
        let files = vec![
            PathBuf::from("/docs/a.md"),
            PathBuf::from("/docs/sub/b.md"),
            PathBuf::from("/docs/sub/deep/c.md"),
        ];

        let tree = build_file_tree(&root, &files);

        assert_eq!(tree.len(), 3);
        assert_eq!(tree[0].1, 1); // a.md - depth 1
        assert_eq!(tree[1].1, 2); // sub/b.md - depth 2
        assert_eq!(tree[2].1, 3); // sub/deep/c.md - depth 3
    }

    #[test]
    fn test_get_directories() {
        let files = vec![
            PathBuf::from("/docs/a.md"),
            PathBuf::from("/docs/b.md"),
            PathBuf::from("/notes/c.md"),
        ];

        let dirs = get_directories(&files);

        assert_eq!(dirs.len(), 2);
        assert!(dirs.contains(&PathBuf::from("/docs")));
        assert!(dirs.contains(&PathBuf::from("/notes")));
    }

    // Tests for generate_folder_tree

    fn create_folder_tree_test_dir() -> TempDir {
        let dir = TempDir::with_prefix("test_folder_tree_").unwrap();

        // Create nested structure
        fs::create_dir_all(dir.path().join("docs/projects")).unwrap();
        fs::create_dir_all(dir.path().join("docs/notes")).unwrap();
        fs::create_dir_all(dir.path().join("images")).unwrap();
        fs::create_dir_all(dir.path().join(".git")).unwrap();
        fs::create_dir_all(dir.path().join("archive/2023/q1")).unwrap();

        dir
    }

    #[test]
    fn test_generate_folder_tree_basic() {
        let dir = create_folder_tree_test_dir();
        let tree = generate_folder_tree(dir.path(), 10);

        // Should contain visible directories
        assert!(tree.contains("docs/"));
        assert!(tree.contains("images/"));
        assert!(tree.contains("archive/"));

        // Should NOT contain hidden directories
        assert!(!tree.contains(".git"));
    }

    #[test]
    fn test_generate_folder_tree_hidden_filtering() {
        let dir = TempDir::with_prefix("test_hidden_").unwrap();
        fs::create_dir_all(dir.path().join("visible")).unwrap();
        fs::create_dir_all(dir.path().join(".hidden")).unwrap();
        fs::create_dir_all(dir.path().join(".config")).unwrap();
        fs::create_dir_all(dir.path().join("another_visible")).unwrap();

        let tree = generate_folder_tree(dir.path(), 10);

        assert!(tree.contains("visible/"));
        assert!(tree.contains("another_visible/"));
        assert!(!tree.contains(".hidden"));
        assert!(!tree.contains(".config"));
    }

    #[test]
    fn test_generate_folder_tree_alphabetical_sorting() {
        let dir = TempDir::with_prefix("test_sort_").unwrap();
        // Create in non-alphabetical order
        fs::create_dir_all(dir.path().join("zebra")).unwrap();
        fs::create_dir_all(dir.path().join("apple")).unwrap();
        fs::create_dir_all(dir.path().join("middle")).unwrap();

        let tree = generate_folder_tree(dir.path(), 10);

        // Find positions of each directory
        let apple_pos = tree.find("apple/").unwrap();
        let middle_pos = tree.find("middle/").unwrap();
        let zebra_pos = tree.find("zebra/").unwrap();

        // Verify alphabetical order
        assert!(apple_pos < middle_pos);
        assert!(middle_pos < zebra_pos);
    }

    #[test]
    fn test_generate_folder_tree_depth_limiting() {
        let dir = TempDir::with_prefix("test_depth_").unwrap();
        fs::create_dir_all(dir.path().join("level1/level2/level3/level4")).unwrap();

        // With depth 1, should only show level1
        let tree_depth1 = generate_folder_tree(dir.path(), 1);
        assert!(tree_depth1.contains("level1/"));
        assert!(tree_depth1.contains("level2/"));
        assert!(!tree_depth1.contains("level3/"));

        // With depth 2, should show up to level3
        let tree_depth2 = generate_folder_tree(dir.path(), 2);
        assert!(tree_depth2.contains("level1/"));
        assert!(tree_depth2.contains("level2/"));
        assert!(tree_depth2.contains("level3/"));
        assert!(!tree_depth2.contains("level4/"));

        // With depth 0, should only show top-level directories
        let tree_depth0 = generate_folder_tree(dir.path(), 0);
        assert!(tree_depth0.contains("level1/"));
        assert!(!tree_depth0.contains("level2/"));
    }

    #[test]
    fn test_generate_folder_tree_empty_directory() {
        let dir = TempDir::with_prefix("test_empty_").unwrap();
        // Empty directory (no subdirectories)

        let tree = generate_folder_tree(dir.path(), 10);

        // Should return empty string for directory with no subdirs
        assert!(tree.is_empty());
    }

    #[test]
    fn test_generate_folder_tree_indentation() {
        let dir = TempDir::with_prefix("test_indent_").unwrap();
        fs::create_dir_all(dir.path().join("parent/child")).unwrap();

        let tree = generate_folder_tree(dir.path(), 10);

        // parent should have no indentation (depth 0)
        assert!(tree.contains("parent/\n"));
        // child should have 2 spaces indentation (depth 1)
        assert!(tree.contains("  child/\n"));
    }

    #[test]
    fn test_generate_folder_tree_nonexistent_directory() {
        let nonexistent = PathBuf::from("/nonexistent/path/that/does/not/exist");
        let tree = generate_folder_tree(&nonexistent, 10);

        // Should return empty string for nonexistent directory
        assert!(tree.is_empty());
    }
}
