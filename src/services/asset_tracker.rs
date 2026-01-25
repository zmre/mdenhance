//! Asset tracking for detecting shared vs file-specific images.
//!
//! Tracks which markdown files reference which assets (images) to support
//! intelligent file movement decisions.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::error::Result;
use crate::services::markdown::get_image_references;
use walkdir::WalkDir;

/// Tracks which files reference which assets.
///
/// This is used during file moves to determine:
/// - Which assets should move with a file (file-specific images)
/// - Which assets should stay in place (shared by multiple files)
#[derive(Debug, Default, Clone)]
pub struct AssetUsageMap {
    /// Maps absolute asset path -> files that reference it.
    references: HashMap<PathBuf, Vec<PathBuf>>,
}

impl AssetUsageMap {
    /// Create a new empty asset usage map.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns true if the asset is referenced by multiple files.
    pub fn is_shared(&self, path: &Path) -> bool {
        self.references
            .get(path)
            .is_some_and(|refs| refs.len() > 1)
    }

    /// Get the list of files referencing an asset.
    pub fn referencing_files(&self, path: &Path) -> &[PathBuf] {
        self.references.get(path).map_or(&[], |v| v.as_slice())
    }

    /// Add a reference from a markdown file to an asset.
    pub fn add_reference(&mut self, asset: PathBuf, from_file: PathBuf) {
        self.references
            .entry(asset)
            .or_default()
            .push(from_file);
    }

    /// Remove all references from a specific file.
    pub fn remove_file_references(&mut self, file: &Path) {
        for refs in self.references.values_mut() {
            refs.retain(|f| f != file);
        }
        // Clean up empty entries
        self.references.retain(|_, refs| !refs.is_empty());
    }

    /// Update references when a file is moved.
    ///
    /// This updates the source file path in all asset references.
    pub fn update_file_path(&mut self, old_path: &Path, new_path: &Path) {
        for refs in self.references.values_mut() {
            for file_ref in refs.iter_mut() {
                if file_ref == old_path {
                    *file_ref = new_path.to_path_buf();
                }
            }
        }
    }

    /// Update an asset's path when it is moved.
    ///
    /// This moves all references from the old asset path to the new one.
    pub fn update_asset_path(&mut self, old_path: &Path, new_path: &Path) {
        if let Some(refs) = self.references.remove(old_path) {
            self.references.insert(new_path.to_path_buf(), refs);
        }
    }

    /// Get the number of tracked assets.
    pub fn asset_count(&self) -> usize {
        self.references.len()
    }

    /// Get the total number of references.
    pub fn total_references(&self) -> usize {
        self.references.values().map(|v| v.len()).sum()
    }

    /// Check if a specific file references a specific asset.
    pub fn file_references_asset(&self, file: &Path, asset: &Path) -> bool {
        self.references
            .get(asset)
            .is_some_and(|refs| refs.contains(&file.to_path_buf()))
    }

    /// Get all assets referenced by a specific file.
    pub fn assets_for_file(&self, file: &Path) -> Vec<PathBuf> {
        self.references
            .iter()
            .filter_map(|(asset, refs)| {
                if refs.contains(&file.to_path_buf()) {
                    Some(asset.clone())
                } else {
                    None
                }
            })
            .collect()
    }

    /// Get assets that are only referenced by a specific file (file-specific assets).
    pub fn file_specific_assets(&self, file: &Path) -> Vec<PathBuf> {
        self.references
            .iter()
            .filter_map(|(asset, refs)| {
                if refs.len() == 1 && refs.contains(&file.to_path_buf()) {
                    Some(asset.clone())
                } else {
                    None
                }
            })
            .collect()
    }
}

/// Scan a directory and build an AssetUsageMap from all markdown files.
///
/// This reads each markdown file, extracts image references, and populates
/// the map with absolute paths.
pub fn scan_assets(root: &Path, show_hidden: bool) -> Result<AssetUsageMap> {
    let mut map = AssetUsageMap::new();

    let walker = WalkDir::new(root).follow_links(false);

    for entry in walker.into_iter().filter_map(|e| e.ok()) {
        // Skip hidden files/directories if not showing hidden
        if !show_hidden {
            if let Some(name) = entry.file_name().to_str() {
                if name.starts_with('.') {
                    continue;
                }
            }
        }

        // Only process markdown files
        if !entry.file_type().is_file() {
            continue;
        }

        let is_markdown = entry
            .path()
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("md") || e.eq_ignore_ascii_case("markdown"))
            .unwrap_or(false);

        if !is_markdown {
            continue;
        }

        let file_path = entry.path().to_path_buf();

        // Read file and extract image references
        if let Ok(content) = std::fs::read_to_string(&file_path) {
            let image_refs = get_image_references(&content, &file_path);

            for img_ref in image_refs {
                if let Some(resolved) = img_ref.resolved_path {
                    map.add_reference(resolved, file_path.clone());
                }
            }
        }
    }

    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_asset_usage_map_new() {
        let map = AssetUsageMap::new();
        assert_eq!(map.asset_count(), 0);
        assert_eq!(map.total_references(), 0);
    }

    #[test]
    fn test_add_reference() {
        let mut map = AssetUsageMap::new();

        let asset = PathBuf::from("/images/photo.png");
        let file1 = PathBuf::from("/docs/a.md");

        map.add_reference(asset.clone(), file1.clone());

        assert_eq!(map.asset_count(), 1);
        assert_eq!(map.total_references(), 1);
        assert!(map.file_references_asset(&file1, &asset));
    }

    #[test]
    fn test_is_shared() {
        let mut map = AssetUsageMap::new();

        let asset = PathBuf::from("/images/photo.png");
        let file1 = PathBuf::from("/docs/a.md");
        let file2 = PathBuf::from("/docs/b.md");

        map.add_reference(asset.clone(), file1.clone());
        assert!(!map.is_shared(&asset));

        map.add_reference(asset.clone(), file2.clone());
        assert!(map.is_shared(&asset));
    }

    #[test]
    fn test_referencing_files() {
        let mut map = AssetUsageMap::new();

        let asset = PathBuf::from("/images/photo.png");
        let file1 = PathBuf::from("/docs/a.md");
        let file2 = PathBuf::from("/docs/b.md");

        map.add_reference(asset.clone(), file1.clone());
        map.add_reference(asset.clone(), file2.clone());

        let refs = map.referencing_files(&asset);
        assert_eq!(refs.len(), 2);
        assert!(refs.contains(&file1));
        assert!(refs.contains(&file2));
    }

    #[test]
    fn test_remove_file_references() {
        let mut map = AssetUsageMap::new();

        let asset = PathBuf::from("/images/photo.png");
        let file1 = PathBuf::from("/docs/a.md");
        let file2 = PathBuf::from("/docs/b.md");

        map.add_reference(asset.clone(), file1.clone());
        map.add_reference(asset.clone(), file2.clone());

        map.remove_file_references(&file1);

        assert!(!map.is_shared(&asset));
        assert_eq!(map.referencing_files(&asset).len(), 1);
    }

    #[test]
    fn test_update_file_path() {
        let mut map = AssetUsageMap::new();

        let asset = PathBuf::from("/images/photo.png");
        let old_path = PathBuf::from("/docs/a.md");
        let new_path = PathBuf::from("/docs/archive/a.md");

        map.add_reference(asset.clone(), old_path.clone());

        map.update_file_path(&old_path, &new_path);

        assert!(!map.file_references_asset(&old_path, &asset));
        assert!(map.file_references_asset(&new_path, &asset));
    }

    #[test]
    fn test_update_asset_path() {
        let mut map = AssetUsageMap::new();

        let old_asset = PathBuf::from("/images/photo.png");
        let new_asset = PathBuf::from("/archive/images/photo.png");
        let file = PathBuf::from("/docs/a.md");

        map.add_reference(old_asset.clone(), file.clone());

        map.update_asset_path(&old_asset, &new_asset);

        assert!(!map.file_references_asset(&file, &old_asset));
        assert!(map.file_references_asset(&file, &new_asset));
    }

    #[test]
    fn test_assets_for_file() {
        let mut map = AssetUsageMap::new();

        let file = PathBuf::from("/docs/a.md");
        let asset1 = PathBuf::from("/images/photo1.png");
        let asset2 = PathBuf::from("/images/photo2.png");

        map.add_reference(asset1.clone(), file.clone());
        map.add_reference(asset2.clone(), file.clone());

        let assets = map.assets_for_file(&file);
        assert_eq!(assets.len(), 2);
        assert!(assets.contains(&asset1));
        assert!(assets.contains(&asset2));
    }

    #[test]
    fn test_file_specific_assets() {
        let mut map = AssetUsageMap::new();

        let file1 = PathBuf::from("/docs/a.md");
        let file2 = PathBuf::from("/docs/b.md");
        let shared_asset = PathBuf::from("/images/shared.png");
        let specific_asset = PathBuf::from("/images/specific.png");

        map.add_reference(shared_asset.clone(), file1.clone());
        map.add_reference(shared_asset.clone(), file2.clone());
        map.add_reference(specific_asset.clone(), file1.clone());

        let specific = map.file_specific_assets(&file1);
        assert_eq!(specific.len(), 1);
        assert!(specific.contains(&specific_asset));
        assert!(!specific.contains(&shared_asset));
    }

    #[test]
    fn test_scan_assets() {
        let dir = TempDir::with_prefix("test_assets_").unwrap();

        // Create a test markdown file with an image reference
        let md_content = "# Test\n\n![image](./images/test.png)\n";
        fs::write(dir.path().join("test.md"), md_content).unwrap();

        // Create the images directory
        fs::create_dir(dir.path().join("images")).unwrap();
        fs::write(dir.path().join("images/test.png"), "fake image").unwrap();

        let map = scan_assets(dir.path(), false).unwrap();

        // Should have one asset reference
        assert_eq!(map.asset_count(), 1);
    }
}
