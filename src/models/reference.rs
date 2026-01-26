//! File reference types for links and images.

use std::ops::Range;
use std::path::PathBuf;

/// A link or image reference within a markdown file.
#[derive(Debug, Clone)]
pub struct FileReference {
    /// Type of reference.
    pub kind: ReferenceKind,

    /// Original URL/path as written in markdown.
    pub raw_url: String,

    /// Resolved absolute path (if local file).
    pub resolved_path: Option<PathBuf>,

    /// Classification of the link.
    pub link_kind: LinkKind,

    /// Position in source document (for updates).
    pub source_range: Range<usize>,
}

impl FileReference {
    /// Create a new file reference.
    pub fn new(
        kind: ReferenceKind,
        raw_url: String,
        link_kind: LinkKind,
        source_range: Range<usize>,
    ) -> Self {
        Self {
            kind,
            raw_url,
            resolved_path: None,
            link_kind,
            source_range,
        }
    }

    /// Set the resolved path.
    pub fn with_resolved_path(mut self, path: PathBuf) -> Self {
        self.resolved_path = Some(path);
        self
    }

    /// Check if this is a local file reference.
    pub fn is_local_file(&self) -> bool {
        matches!(
            self.link_kind,
            LinkKind::AbsoluteFile | LinkKind::RelativeFile
        )
    }

    /// Check if this is an external URL.
    pub fn is_external(&self) -> bool {
        matches!(self.link_kind, LinkKind::External)
    }

    /// Check if this is an image reference.
    pub fn is_image(&self) -> bool {
        matches!(self.kind, ReferenceKind::Image)
    }

    /// Check if this is a link reference.
    pub fn is_link(&self) -> bool {
        matches!(self.kind, ReferenceKind::Link)
    }

    /// Get the file extension if this is a local file.
    pub fn extension(&self) -> Option<&str> {
        self.resolved_path
            .as_ref()
            .and_then(|p| p.extension())
            .and_then(|e| e.to_str())
    }
}

impl PartialEq for FileReference {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind
            && self.raw_url == other.raw_url
            && self.link_kind == other.link_kind
    }
}

/// Type of reference in markdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReferenceKind {
    /// Markdown link: `[text](url)`
    Link,
    /// Image: `![alt](url)`
    Image,
}

impl ReferenceKind {
    /// Get a display string for this kind.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Link => "link",
            Self::Image => "image",
        }
    }
}

impl std::fmt::Display for ReferenceKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Classification of a link target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinkKind {
    /// http://, https://, mailto:, etc.
    External,
    /// /absolute/path
    AbsoluteFile,
    /// ./relative or ../relative
    RelativeFile,
    /// #fragment only
    Fragment,
    /// data:image/...
    DataUri,
}

impl LinkKind {
    /// Classify a URL/path string.
    pub fn classify(url: &str) -> Self {
        let url = url.trim();

        if url.starts_with("http://")
            || url.starts_with("https://")
            || url.starts_with("mailto:")
            || url.starts_with("tel:")
            || url.starts_with("ftp://")
        {
            Self::External
        } else if url.starts_with("data:") {
            Self::DataUri
        } else if url.starts_with('#') {
            Self::Fragment
        } else if url.starts_with('/') {
            Self::AbsoluteFile
        } else {
            // Relative path (including ./ and ../)
            Self::RelativeFile
        }
    }

    /// Check if this kind represents a local file.
    pub fn is_local(&self) -> bool {
        matches!(self, Self::AbsoluteFile | Self::RelativeFile)
    }

    /// Get a display string for this kind.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::External => "external",
            Self::AbsoluteFile => "absolute",
            Self::RelativeFile => "relative",
            Self::Fragment => "fragment",
            Self::DataUri => "data-uri",
        }
    }
}

impl std::fmt::Display for LinkKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_link_kind_classify() {
        assert_eq!(
            LinkKind::classify("https://example.com"),
            LinkKind::External
        );
        assert_eq!(LinkKind::classify("http://example.com"), LinkKind::External);
        assert_eq!(
            LinkKind::classify("mailto:test@example.com"),
            LinkKind::External
        );
        assert_eq!(
            LinkKind::classify("/absolute/path.md"),
            LinkKind::AbsoluteFile
        );
        assert_eq!(LinkKind::classify("./relative.md"), LinkKind::RelativeFile);
        assert_eq!(
            LinkKind::classify("../parent/file.md"),
            LinkKind::RelativeFile
        );
        assert_eq!(LinkKind::classify("file.md"), LinkKind::RelativeFile);
        assert_eq!(LinkKind::classify("#section"), LinkKind::Fragment);
        assert_eq!(
            LinkKind::classify("data:image/png;base64,xxx"),
            LinkKind::DataUri
        );
    }

    #[test]
    fn test_link_kind_is_local() {
        assert!(LinkKind::AbsoluteFile.is_local());
        assert!(LinkKind::RelativeFile.is_local());
        assert!(!LinkKind::External.is_local());
        assert!(!LinkKind::Fragment.is_local());
        assert!(!LinkKind::DataUri.is_local());
    }

    #[test]
    fn test_file_reference_new() {
        let reference = FileReference::new(
            ReferenceKind::Link,
            "./other.md".to_string(),
            LinkKind::RelativeFile,
            10..20,
        );
        assert!(reference.is_link());
        assert!(!reference.is_image());
        assert!(reference.is_local_file());
        assert!(!reference.is_external());
    }

    #[test]
    fn test_file_reference_with_resolved_path() {
        let reference = FileReference::new(
            ReferenceKind::Image,
            "./image.png".to_string(),
            LinkKind::RelativeFile,
            0..15,
        )
        .with_resolved_path(PathBuf::from("/abs/path/image.png"));

        assert!(reference.is_image());
        assert_eq!(reference.extension(), Some("png"));
        assert!(reference.resolved_path.is_some());
    }

    #[test]
    fn test_reference_kind_display() {
        assert_eq!(ReferenceKind::Link.to_string(), "link");
        assert_eq!(ReferenceKind::Image.to_string(), "image");
    }
}
