//! File movement service with automatic reference updates.
//!
//! Handles moving markdown files to new locations while:
//! - Updating all references pointing to the moved file
//! - Moving file-specific assets (non-shared images)
//! - Updating references in the moved file
//! - Creating destination directories as needed

use crate::error::{AppError, Result};
use crate::models::AffectedReference;
use crate::services::asset_tracker::AssetUsageMap;
use crate::services::markdown::{extract_references, update_references};
use pathdiff::diff_paths;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// A pending file move operation with all required information.
#[derive(Debug, Clone)]
pub struct MoveOperation {
    /// Current file path.
    pub source: PathBuf,

    /// Target file path.
    pub destination: PathBuf,

    /// Files that reference the source file (will need updating).
    pub affected_references: Vec<AffectedReference>,

    /// Assets that will move with the file (file-specific only).
    pub assets_to_move: Vec<AssetMove>,
}

/// An asset that will be moved along with the markdown file.
#[derive(Debug, Clone)]
pub struct AssetMove {
    /// Current asset path.
    pub source: PathBuf,

    /// New asset path.
    pub destination: PathBuf,
}

/// Result of a move operation.
#[derive(Debug, Clone)]
pub struct MoveResult {
    /// The new file path.
    pub new_path: PathBuf,

    /// Number of references updated in other files.
    pub references_updated: usize,

    /// Number of assets moved.
    pub assets_moved: usize,

    /// Any warnings during the move.
    pub warnings: Vec<String>,
}

/// Service for moving markdown files with reference management.
#[derive(Debug)]
pub struct FileMover {
    /// Root directory for the project.
    root: PathBuf,

    /// Asset usage map for determining shared vs file-specific assets.
    asset_map: AssetUsageMap,
}

impl FileMover {
    /// Create a new file mover.
    pub fn new(root: PathBuf, asset_map: AssetUsageMap) -> Self {
        Self { root, asset_map }
    }

    /// Prepare a move operation, gathering all affected files.
    ///
    /// This does not execute the move - call `execute` with the returned
    /// operation to actually perform it.
    pub fn prepare_move(&self, source: &Path, destination: &Path) -> Result<MoveOperation> {
        // Validate source exists
        if !source.exists() {
            return Err(AppError::FileNotFound(source.to_path_buf()));
        }

        // Validate source is a file
        if !source.is_file() {
            return Err(AppError::InvalidArgument(format!(
                "Source is not a file: {}",
                source.display()
            )));
        }

        // Check for destination conflict
        if destination.exists() {
            return Err(AppError::FileMove(format!(
                "Destination already exists: {}",
                destination.display()
            )));
        }

        // Find all files that reference the source
        let affected_references = self.find_affected_references(source, destination)?;

        // Find file-specific assets to move
        let assets_to_move = self.find_assets_to_move(source, destination)?;

        Ok(MoveOperation {
            source: source.to_path_buf(),
            destination: destination.to_path_buf(),
            affected_references,
            assets_to_move,
        })
    }

    /// Execute a prepared move operation.
    ///
    /// This performs the following steps in order:
    /// 1. Update references in other files (before moving to avoid broken links)
    /// 2. Create destination directory if needed
    /// 3. Move the file
    /// 4. Move file-specific assets
    /// 5. Update references in the moved file
    pub fn execute(&mut self, operation: &MoveOperation) -> Result<MoveResult> {
        let mut warnings = Vec::new();
        let mut references_updated = 0;

        // Step 1: Update references in other files FIRST
        for affected in &operation.affected_references {
            match self.update_file_reference(
                &affected.source_file,
                &affected.current_link,
                &affected.updated_link,
            ) {
                Ok(()) => references_updated += 1,
                Err(e) => warnings.push(format!(
                    "Failed to update reference in {}: {}",
                    affected.source_file.display(),
                    e
                )),
            }
        }

        // Step 2: Create destination directory if needed
        if let Some(parent) = operation.destination.parent()
            && !parent.exists()
        {
            fs::create_dir_all(parent)
                .map_err(|e| AppError::FileMove(format!("Failed to create directory: {}", e)))?;
        }

        // Step 3: Move the main file
        fs::rename(&operation.source, &operation.destination)
            .map_err(|e| AppError::FileMove(format!("Failed to move file: {}", e)))?;

        // Step 4: Move file-specific assets
        let mut assets_moved = 0;
        for asset_move in &operation.assets_to_move {
            match self.move_asset(asset_move) {
                Ok(()) => {
                    assets_moved += 1;
                    // Update asset map
                    self.asset_map
                        .update_asset_path(&asset_move.source, &asset_move.destination);
                }
                Err(e) => warnings.push(format!(
                    "Failed to move asset {}: {}",
                    asset_move.source.display(),
                    e
                )),
            }
        }

        // Step 5: Update references in the moved file
        if assets_moved > 0
            && let Err(e) =
                self.update_moved_file_references(&operation.destination, &operation.assets_to_move)
        {
            warnings.push(format!(
                "Failed to update asset references in moved file: {}",
                e
            ));
        }

        // Update file path in asset map
        self.asset_map
            .update_file_path(&operation.source, &operation.destination);

        Ok(MoveResult {
            new_path: operation.destination.clone(),
            references_updated,
            assets_moved,
            warnings,
        })
    }

    /// Find all markdown files that reference the source file.
    fn find_affected_references(
        &self,
        source: &Path,
        destination: &Path,
    ) -> Result<Vec<AffectedReference>> {
        let mut affected = Vec::new();

        // Walk all markdown files in the project
        for entry in WalkDir::new(&self.root)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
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

            let file_path = entry.path();

            // Skip the file being moved
            if file_path == source {
                continue;
            }

            // Read and check for references to source
            let content = match fs::read_to_string(file_path) {
                Ok(c) => c,
                Err(_) => continue,
            };

            let references = extract_references(&content);

            for reference in references {
                if !reference.is_local_file() {
                    continue;
                }

                // Resolve the reference to an absolute path
                let parent = file_path.parent().unwrap_or(Path::new("."));
                let resolved = if reference.raw_url.starts_with('/') {
                    PathBuf::from(&reference.raw_url)
                } else {
                    parent.join(&reference.raw_url)
                };

                // Normalize and compare
                let resolved = resolved.canonicalize().unwrap_or(resolved);
                let source_canonical = source
                    .canonicalize()
                    .unwrap_or_else(|_| source.to_path_buf());

                if resolved == source_canonical {
                    // Calculate new relative path from this file to the destination
                    let new_link = calculate_relative_path(file_path, destination);

                    affected.push(AffectedReference::new(
                        file_path.to_path_buf(),
                        reference.raw_url.clone(),
                        new_link,
                    ));
                }
            }
        }

        Ok(affected)
    }

    /// Find file-specific assets that should move with the file.
    fn find_assets_to_move(&self, source: &Path, destination: &Path) -> Result<Vec<AssetMove>> {
        let mut assets_to_move = Vec::new();

        // Get file-specific assets (not shared with other files)
        let file_specific = self.asset_map.file_specific_assets(source);

        let source_parent = source.parent().unwrap_or(Path::new("."));
        let dest_parent = destination.parent().unwrap_or(Path::new("."));

        for asset in file_specific {
            // Calculate new asset location
            // If the asset was relative to the source, keep the same relative path
            if let Some(rel_from_source) = diff_paths(&asset, source_parent) {
                let new_asset_path = dest_parent.join(rel_from_source);

                // Only move if the asset would be in a different location
                if new_asset_path != asset {
                    assets_to_move.push(AssetMove {
                        source: asset,
                        destination: new_asset_path,
                    });
                }
            }
        }

        Ok(assets_to_move)
    }

    /// Move a single asset file.
    fn move_asset(&self, asset_move: &AssetMove) -> Result<()> {
        // Create destination directory if needed
        if let Some(parent) = asset_move.destination.parent()
            && !parent.exists()
        {
            fs::create_dir_all(parent).map_err(|e| {
                AppError::FileMove(format!("Failed to create asset directory: {}", e))
            })?;
        }

        fs::rename(&asset_move.source, &asset_move.destination)
            .map_err(|e| AppError::FileMove(format!("Failed to move asset: {}", e)))?;

        Ok(())
    }

    /// Update a reference in a source file.
    fn update_file_reference(&self, file: &Path, old_link: &str, new_link: &str) -> Result<()> {
        let content = fs::read_to_string(file).map_err(|e| AppError::file_read(file, e))?;

        let updates = vec![(old_link.to_string(), new_link.to_string())];
        let updated_content = update_references(&content, &updates);

        fs::write(file, updated_content).map_err(|e| AppError::file_write(file, e))?;

        Ok(())
    }

    /// Update asset references in the moved file.
    fn update_moved_file_references(&self, file: &Path, moved_assets: &[AssetMove]) -> Result<()> {
        let content = fs::read_to_string(file).map_err(|e| AppError::file_read(file, e))?;

        let file_parent = file.parent().unwrap_or(Path::new("."));

        // Build update list
        let updates: Vec<(String, String)> = moved_assets
            .iter()
            .filter_map(|asset| {
                // Calculate old relative path (from new file location to old asset location)
                let old_rel = diff_paths(&asset.source, file_parent)?;
                // Calculate new relative path (from new file location to new asset location)
                let new_rel = diff_paths(&asset.destination, file_parent)?;

                Some((
                    old_rel.to_string_lossy().to_string(),
                    new_rel.to_string_lossy().to_string(),
                ))
            })
            .collect();

        if !updates.is_empty() {
            let updated_content = update_references(&content, &updates);

            fs::write(file, updated_content).map_err(|e| AppError::file_write(file, e))?;
        }

        Ok(())
    }

    /// Check if a move operation would conflict with existing files.
    pub fn check_conflicts(&self, destination: &Path) -> Option<String> {
        if destination.exists() {
            return Some(format!(
                "File already exists at destination: {}",
                destination.display()
            ));
        }

        // Check if any parent component is a file (can't create directory)
        let mut current = destination.to_path_buf();
        while let Some(parent) = current.parent() {
            if parent == Path::new("") {
                break;
            }
            if parent.is_file() {
                return Some(format!(
                    "Cannot create directory - path component is a file: {}",
                    parent.display()
                ));
            }
            current = parent.to_path_buf();
        }

        None
    }

    /// Suggest an alternative filename if destination conflicts.
    pub fn suggest_alternative(&self, destination: &Path) -> PathBuf {
        if !destination.exists() {
            return destination.to_path_buf();
        }

        let stem = destination
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("file");
        let ext = destination
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("md");
        let parent = destination.parent().unwrap_or(Path::new("."));

        for i in 1..100 {
            let alternative = parent.join(format!("{}-{}.{}", stem, i, ext));
            if !alternative.exists() {
                return alternative;
            }
        }

        // Fallback with timestamp
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        parent.join(format!("{}-{}.{}", stem, timestamp, ext))
    }

    /// Get a reference to the asset map.
    pub fn asset_map(&self) -> &AssetUsageMap {
        &self.asset_map
    }

    /// Get a mutable reference to the asset map.
    pub fn asset_map_mut(&mut self) -> &mut AssetUsageMap {
        &mut self.asset_map
    }
}

/// Calculate the relative path from a source file to a destination file.
fn calculate_relative_path(from: &Path, to: &Path) -> String {
    let from_parent = from.parent().unwrap_or(Path::new("."));

    if let Some(rel) = diff_paths(to, from_parent) {
        // Ensure the path starts with ./ for relative paths
        let rel_str = rel.to_string_lossy();
        if rel_str.starts_with("..") || rel_str.starts_with('/') {
            rel_str.to_string()
        } else {
            format!("./{}", rel_str)
        }
    } else {
        // Fallback to absolute path
        to.to_string_lossy().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn create_test_dir() -> TempDir {
        let dir = TempDir::with_prefix("test_mover_").unwrap();

        // Create directory structure
        fs::create_dir_all(dir.path().join("docs")).unwrap();
        fs::create_dir_all(dir.path().join("archive")).unwrap();
        fs::create_dir_all(dir.path().join("images")).unwrap();

        // Create test files
        fs::write(dir.path().join("docs/file.md"), "# Test\n\nSome content.\n").unwrap();

        fs::write(
            dir.path().join("docs/other.md"),
            "# Other\n\nLink to [file](./file.md).\n",
        )
        .unwrap();

        fs::write(dir.path().join("images/test.png"), "fake image data").unwrap();

        dir
    }

    #[test]
    fn test_prepare_move_basic() {
        let dir = create_test_dir();
        let asset_map = AssetUsageMap::new();
        let mover = FileMover::new(dir.path().to_path_buf(), asset_map);

        let source = dir.path().join("docs/file.md");
        let dest = dir.path().join("archive/file.md");

        let operation = mover.prepare_move(&source, &dest).unwrap();

        assert_eq!(operation.source, source);
        assert_eq!(operation.destination, dest);
    }

    #[test]
    fn test_prepare_move_finds_references() {
        let dir = create_test_dir();
        let asset_map = AssetUsageMap::new();
        let mover = FileMover::new(dir.path().to_path_buf(), asset_map);

        let source = dir.path().join("docs/file.md");
        let dest = dir.path().join("archive/file.md");

        let operation = mover.prepare_move(&source, &dest).unwrap();

        // Should find the reference from other.md
        assert_eq!(operation.affected_references.len(), 1);
        assert_eq!(
            operation.affected_references[0].source_file,
            dir.path().join("docs/other.md")
        );
    }

    #[test]
    fn test_prepare_move_source_not_found() {
        let dir = create_test_dir();
        let asset_map = AssetUsageMap::new();
        let mover = FileMover::new(dir.path().to_path_buf(), asset_map);

        let source = dir.path().join("nonexistent.md");
        let dest = dir.path().join("archive/file.md");

        let result = mover.prepare_move(&source, &dest);
        assert!(result.is_err());
    }

    #[test]
    fn test_prepare_move_destination_exists() {
        let dir = create_test_dir();

        // Create destination file
        fs::write(dir.path().join("archive/file.md"), "existing").unwrap();

        let asset_map = AssetUsageMap::new();
        let mover = FileMover::new(dir.path().to_path_buf(), asset_map);

        let source = dir.path().join("docs/file.md");
        let dest = dir.path().join("archive/file.md");

        let result = mover.prepare_move(&source, &dest);
        assert!(result.is_err());
    }

    #[test]
    fn test_execute_move() {
        let dir = create_test_dir();
        let asset_map = AssetUsageMap::new();
        let mut mover = FileMover::new(dir.path().to_path_buf(), asset_map);

        let source = dir.path().join("docs/file.md");
        let dest = dir.path().join("archive/file.md");

        let operation = mover.prepare_move(&source, &dest).unwrap();
        let result = mover.execute(&operation).unwrap();

        // File should be moved
        assert!(!source.exists());
        assert!(dest.exists());
        assert_eq!(result.new_path, dest);

        // Reference in other.md should be updated
        let other_content = fs::read_to_string(dir.path().join("docs/other.md")).unwrap();
        assert!(other_content.contains("../archive/file.md"));
        assert!(!other_content.contains("./file.md"));
    }

    #[test]
    fn test_check_conflicts() {
        let dir = create_test_dir();
        let asset_map = AssetUsageMap::new();
        let mover = FileMover::new(dir.path().to_path_buf(), asset_map);

        // No conflict
        let dest = dir.path().join("archive/new.md");
        assert!(mover.check_conflicts(&dest).is_none());

        // Conflict with existing file
        let dest = dir.path().join("docs/file.md");
        assert!(mover.check_conflicts(&dest).is_some());
    }

    #[test]
    fn test_suggest_alternative() {
        let dir = create_test_dir();
        let asset_map = AssetUsageMap::new();
        let mover = FileMover::new(dir.path().to_path_buf(), asset_map);

        // Existing file
        let dest = dir.path().join("docs/file.md");
        let alt = mover.suggest_alternative(&dest);

        assert_ne!(alt, dest);
        assert!(alt.to_string_lossy().contains("file-1"));
    }

    #[test]
    fn test_calculate_relative_path() {
        // Same directory
        let from = Path::new("/docs/a.md");
        let to = Path::new("/docs/b.md");
        assert_eq!(calculate_relative_path(from, to), "./b.md");

        // Parent directory
        let from = Path::new("/docs/sub/a.md");
        let to = Path::new("/docs/b.md");
        assert_eq!(calculate_relative_path(from, to), "../b.md");

        // Deeper directory
        let from = Path::new("/docs/a.md");
        let to = Path::new("/docs/sub/b.md");
        assert_eq!(calculate_relative_path(from, to), "./sub/b.md");
    }
}
