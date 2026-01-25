//! Markdown link extraction and manipulation.
//!
//! Uses pulldown-cmark for parsing and provides utilities for
//! extracting and updating file references.

use crate::models::{FileReference, LinkKind, ReferenceKind};
use pulldown_cmark::{Event, Parser, Tag};
use std::path::{Path, PathBuf};

/// Extract all references (links and images) from markdown content.
pub fn extract_references(content: &str) -> Vec<FileReference> {
    let parser = Parser::new(content);
    let mut references = Vec::new();

    for (event, range) in parser.into_offset_iter() {
        match event {
            Event::Start(Tag::Link { dest_url, .. }) => {
                let url = dest_url.to_string();
                let link_kind = LinkKind::classify(&url);
                references.push(FileReference::new(
                    ReferenceKind::Link,
                    url,
                    link_kind,
                    range,
                ));
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                let url = dest_url.to_string();
                let link_kind = LinkKind::classify(&url);
                references.push(FileReference::new(
                    ReferenceKind::Image,
                    url,
                    link_kind,
                    range,
                ));
            }
            _ => {}
        }
    }

    references
}

/// Resolve references to absolute paths given the containing file's path.
pub fn resolve_references(references: &mut [FileReference], file_path: &Path) {
    let parent_dir = file_path.parent().unwrap_or(Path::new("."));

    for reference in references.iter_mut() {
        if reference.is_local_file() {
            let resolved = resolve_path(&reference.raw_url, parent_dir);
            reference.resolved_path = Some(resolved);
        }
    }
}

/// Resolve a relative or absolute path to an absolute path.
fn resolve_path(url: &str, base_dir: &Path) -> PathBuf {
    let path = Path::new(url);

    if path.is_absolute() {
        path.to_path_buf()
    } else {
        // Resolve relative to base directory and canonicalize
        let joined = base_dir.join(path);

        // Try to canonicalize, but fall back to the joined path if file doesn't exist
        joined.canonicalize().unwrap_or(joined)
    }
}

/// Update references in markdown content.
///
/// Takes a list of (old_url, new_url) pairs and updates all matching references.
/// Returns the updated content.
pub fn update_references(content: &str, updates: &[(String, String)]) -> String {
    if updates.is_empty() {
        return content.to_string();
    }

    // Extract references to find positions
    let references = extract_references(content);

    // Build a list of replacements (position, old, new)
    let mut replacements: Vec<(std::ops::Range<usize>, &str, &str)> = Vec::new();

    for reference in &references {
        for (old_url, new_url) in updates {
            if &reference.raw_url == old_url {
                replacements.push((reference.source_range.clone(), old_url, new_url));
                break;
            }
        }
    }

    // Sort by position (reverse order for safe in-place replacement)
    replacements.sort_by(|a, b| b.0.start.cmp(&a.0.start));

    // Apply replacements
    let mut result = content.to_string();
    for (range, old_url, new_url) in replacements {
        // Find the URL within the range and replace it
        let segment = &content[range.clone()];
        if let Some(url_pos) = segment.find(old_url) {
            let absolute_start = range.start + url_pos;
            let absolute_end = absolute_start + old_url.len();
            result.replace_range(absolute_start..absolute_end, new_url);
        }
    }

    result
}

/// Get all local file references (links and images) from markdown content.
pub fn get_local_references(content: &str, file_path: &Path) -> Vec<FileReference> {
    let mut references = extract_references(content);
    resolve_references(&mut references, file_path);

    references
        .into_iter()
        .filter(|r| r.is_local_file())
        .collect()
}

/// Get all image references from markdown content.
pub fn get_image_references(content: &str, file_path: &Path) -> Vec<FileReference> {
    let mut references = extract_references(content);
    resolve_references(&mut references, file_path);

    references.into_iter().filter(|r| r.is_image()).collect()
}

/// Get all markdown link references (not images) from content.
pub fn get_link_references(content: &str, file_path: &Path) -> Vec<FileReference> {
    let mut references = extract_references(content);
    resolve_references(&mut references, file_path);

    references.into_iter().filter(|r| r.is_link()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_references_links() {
        let content = r#"
# Test Document

Here is a [link](./other.md) and another [external](https://example.com).

Also [absolute](/docs/file.md) and [fragment](#section).
"#;

        let refs = extract_references(content);
        assert_eq!(refs.len(), 4);

        assert_eq!(refs[0].raw_url, "./other.md");
        assert_eq!(refs[0].link_kind, LinkKind::RelativeFile);
        assert!(refs[0].is_link());

        assert_eq!(refs[1].raw_url, "https://example.com");
        assert_eq!(refs[1].link_kind, LinkKind::External);

        assert_eq!(refs[2].raw_url, "/docs/file.md");
        assert_eq!(refs[2].link_kind, LinkKind::AbsoluteFile);

        assert_eq!(refs[3].raw_url, "#section");
        assert_eq!(refs[3].link_kind, LinkKind::Fragment);
    }

    #[test]
    fn test_extract_references_images() {
        let content = r#"
# Images

![local](./image.png)
![external](https://example.com/img.jpg)
![data](data:image/png;base64,abc123)
"#;

        let refs = extract_references(content);
        assert_eq!(refs.len(), 3);

        assert!(refs[0].is_image());
        assert_eq!(refs[0].link_kind, LinkKind::RelativeFile);

        assert!(refs[1].is_image());
        assert_eq!(refs[1].link_kind, LinkKind::External);

        assert!(refs[2].is_image());
        assert_eq!(refs[2].link_kind, LinkKind::DataUri);
    }

    #[test]
    fn test_extract_references_empty() {
        let content = "# No links here\n\nJust plain text.";
        let refs = extract_references(content);
        assert!(refs.is_empty());
    }

    #[test]
    fn test_resolve_references() {
        let content = "[link](./other.md)";
        let mut refs = extract_references(content);

        resolve_references(&mut refs, Path::new("/docs/current.md"));

        assert!(refs[0].resolved_path.is_some());
        let resolved = refs[0].resolved_path.as_ref().unwrap();
        // Should be relative to /docs/
        assert!(resolved.to_string_lossy().contains("other.md"));
    }

    #[test]
    fn test_update_references() {
        let content = r#"
Check [this file](./old.md) and [that file](./old.md) too.
Also ![image](./pic.png).
"#;

        let updates = vec![("./old.md".to_string(), "./new.md".to_string())];

        let updated = update_references(content, &updates);

        assert!(updated.contains("./new.md"));
        assert!(!updated.contains("./old.md"));
        assert!(updated.contains("./pic.png")); // Unchanged
    }

    #[test]
    fn test_update_references_empty() {
        let content = "# Test\n\n[link](./file.md)";
        let updates: Vec<(String, String)> = vec![];

        let updated = update_references(content, &updates);
        assert_eq!(updated, content);
    }

    #[test]
    fn test_get_local_references() {
        let content = r#"
[local](./local.md)
[external](https://example.com)
[absolute](/abs/path.md)
"#;

        let refs = get_local_references(content, Path::new("/docs/file.md"));
        assert_eq!(refs.len(), 2); // Only ./local.md and /abs/path.md
    }

    #[test]
    fn test_get_image_references() {
        let content = r#"
[link](./file.md)
![img1](./image.png)
![img2](https://example.com/img.jpg)
"#;

        let refs = get_image_references(content, Path::new("/docs/file.md"));
        assert_eq!(refs.len(), 2);
        assert!(refs.iter().all(|r| r.is_image()));
    }
}
