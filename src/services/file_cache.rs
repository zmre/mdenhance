//! File content caching for improved performance.
//!
//! Provides an LRU cache for parsed markdown file content to avoid
//! re-reading the same file multiple times during a session.

use crate::error::{AppError, Result};
use crate::models::MarkdownFile;
use crate::services::frontmatter::parse_document;
use crate::services::markdown::extract_references;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

/// Default maximum number of cached files.
const DEFAULT_CACHE_SIZE: usize = 100;

/// Cached file entry with modification time for staleness check.
#[derive(Debug, Clone)]
struct CacheEntry {
    /// The parsed markdown file.
    file: MarkdownFile,
    /// Raw content of the file.
    content: String,
    /// Modification time when cached.
    mtime: Option<SystemTime>,
}

/// LRU file content cache.
///
/// Caches parsed markdown files and their content to avoid re-reading
/// and re-parsing the same files. Uses modification time to detect
/// stale entries.
#[derive(Debug)]
pub struct FileCache {
    /// Cached entries keyed by path.
    entries: HashMap<PathBuf, CacheEntry>,
    /// Access order for LRU eviction (most recent at end).
    access_order: Vec<PathBuf>,
    /// Maximum number of cached entries.
    max_size: usize,
    /// Cache hit count for statistics.
    hits: usize,
    /// Cache miss count for statistics.
    misses: usize,
}

impl Default for FileCache {
    fn default() -> Self {
        Self::new(DEFAULT_CACHE_SIZE)
    }
}

impl FileCache {
    /// Create a new cache with the specified maximum size.
    pub fn new(max_size: usize) -> Self {
        Self {
            entries: HashMap::new(),
            access_order: Vec::new(),
            max_size,
            hits: 0,
            misses: 0,
        }
    }

    /// Get a cached file, loading it if not present or stale.
    ///
    /// Returns both the MarkdownFile and the raw content.
    pub fn get(&mut self, path: &PathBuf) -> Result<(MarkdownFile, String)> {
        // Check if we have a valid cached entry
        let cached = self.entries.get(path).and_then(|entry| {
            if self.is_valid(path, entry) {
                Some((entry.file.clone(), entry.content.clone()))
            } else {
                None
            }
        });

        if let Some((file, content)) = cached {
            // Move to end of access order (most recently used)
            self.touch(path);
            self.hits += 1;
            return Ok((file, content));
        }

        // Cache miss - load the file
        self.misses += 1;
        self.load_and_cache(path)
    }

    /// Get a cached file only if it exists and is valid.
    ///
    /// Does not load the file if not cached.
    pub fn get_cached(&mut self, path: &PathBuf) -> Option<(MarkdownFile, String)> {
        let cached = self.entries.get(path).and_then(|entry| {
            if self.is_valid(path, entry) {
                Some((entry.file.clone(), entry.content.clone()))
            } else {
                None
            }
        });

        if cached.is_some() {
            self.touch(path);
            self.hits += 1;
        }
        cached
    }

    /// Check if a file is cached and valid.
    pub fn contains(&self, path: &PathBuf) -> bool {
        if let Some(entry) = self.entries.get(path) {
            self.is_valid(path, entry)
        } else {
            false
        }
    }

    /// Invalidate a specific cache entry.
    pub fn invalidate(&mut self, path: &PathBuf) {
        self.entries.remove(path);
        self.access_order.retain(|p| p != path);
    }

    /// Clear the entire cache.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.access_order.clear();
    }

    /// Get cache statistics: (hits, misses, size).
    pub fn stats(&self) -> (usize, usize, usize) {
        (self.hits, self.misses, self.entries.len())
    }

    /// Get cache hit ratio (0.0 to 1.0).
    pub fn hit_ratio(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 {
            0.0
        } else {
            self.hits as f64 / total as f64
        }
    }

    /// Check if a cache entry is still valid (file hasn't been modified).
    fn is_valid(&self, path: &PathBuf, entry: &CacheEntry) -> bool {
        // Get current modification time
        let current_mtime = fs::metadata(path).ok().and_then(|m| m.modified().ok());

        match (entry.mtime, current_mtime) {
            (Some(cached), Some(current)) => cached >= current,
            (None, None) => true, // Can't check, assume valid
            _ => false,           // Mtime status changed, invalidate
        }
    }

    /// Move a path to the end of the access order (most recently used).
    fn touch(&mut self, path: &PathBuf) {
        self.access_order.retain(|p| p != path);
        self.access_order.push(path.clone());
    }

    /// Load a file, parse it, and cache the result.
    fn load_and_cache(&mut self, path: &PathBuf) -> Result<(MarkdownFile, String)> {
        // Read file content
        let content = fs::read_to_string(path).map_err(|e| AppError::file_read(path, e))?;

        // Parse frontmatter and body
        let (frontmatter, body, had_frontmatter) = parse_document(&content)?;

        // Create MarkdownFile
        let mut md_file = MarkdownFile::new(path.clone(), frontmatter, body, had_frontmatter);

        // Extract references
        md_file.references = extract_references(&content);

        // Get modification time
        let mtime = fs::metadata(path).ok().and_then(|m| m.modified().ok());

        // Evict if at capacity
        self.evict_if_needed();

        // Create cache entry
        let entry = CacheEntry {
            file: md_file.clone(),
            content: content.clone(),
            mtime,
        };

        // Store in cache
        self.entries.insert(path.clone(), entry);
        self.access_order.push(path.clone());

        Ok((md_file, content))
    }

    /// Evict the least recently used entry if at capacity.
    fn evict_if_needed(&mut self) {
        while self.entries.len() >= self.max_size && !self.access_order.is_empty() {
            if let Some(oldest) = self.access_order.first().cloned() {
                self.entries.remove(&oldest);
                self.access_order.remove(0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    fn create_temp_markdown(content: &str) -> NamedTempFile {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(content.as_bytes()).unwrap();
        file.flush().unwrap();
        file
    }

    #[test]
    fn test_cache_new() {
        let cache = FileCache::new(10);
        assert_eq!(cache.max_size, 10);
        assert!(cache.entries.is_empty());
    }

    #[test]
    fn test_cache_default() {
        let cache = FileCache::default();
        assert_eq!(cache.max_size, DEFAULT_CACHE_SIZE);
    }

    #[test]
    fn test_cache_get_loads_file() {
        let temp = create_temp_markdown("# Test\n\nContent here.");
        let path = temp.path().to_path_buf();

        let mut cache = FileCache::new(10);
        let (md_file, content) = cache.get(&path).unwrap();

        assert!(content.contains("# Test"));
        assert!(md_file.body.contains("# Test"));
        assert!(cache.contains(&path));
    }

    #[test]
    fn test_cache_hit() {
        let temp = create_temp_markdown("# Test\n\nContent.");
        let path = temp.path().to_path_buf();

        let mut cache = FileCache::new(10);

        // First access - miss
        let _ = cache.get(&path).unwrap();
        assert_eq!(cache.misses, 1);
        assert_eq!(cache.hits, 0);

        // Second access - hit
        let _ = cache.get(&path).unwrap();
        assert_eq!(cache.misses, 1);
        assert_eq!(cache.hits, 1);
    }

    #[test]
    fn test_cache_invalidate() {
        let temp = create_temp_markdown("# Test");
        let path = temp.path().to_path_buf();

        let mut cache = FileCache::new(10);
        let _ = cache.get(&path).unwrap();
        assert!(cache.contains(&path));

        cache.invalidate(&path);
        assert!(!cache.contains(&path));
    }

    #[test]
    fn test_cache_clear() {
        let temp1 = create_temp_markdown("# File 1");
        let temp2 = create_temp_markdown("# File 2");

        let mut cache = FileCache::new(10);
        let _ = cache.get(&temp1.path().to_path_buf()).unwrap();
        let _ = cache.get(&temp2.path().to_path_buf()).unwrap();

        assert_eq!(cache.entries.len(), 2);

        cache.clear();
        assert!(cache.entries.is_empty());
    }

    #[test]
    fn test_cache_eviction() {
        let mut cache = FileCache::new(2);

        let temp1 = create_temp_markdown("# File 1");
        let temp2 = create_temp_markdown("# File 2");
        let temp3 = create_temp_markdown("# File 3");

        let path1 = temp1.path().to_path_buf();
        let path2 = temp2.path().to_path_buf();
        let path3 = temp3.path().to_path_buf();

        // Fill cache
        let _ = cache.get(&path1).unwrap();
        let _ = cache.get(&path2).unwrap();
        assert_eq!(cache.entries.len(), 2);

        // Add third item, should evict first
        let _ = cache.get(&path3).unwrap();
        assert_eq!(cache.entries.len(), 2);
        assert!(!cache.contains(&path1)); // Evicted
        assert!(cache.contains(&path2));
        assert!(cache.contains(&path3));
    }

    #[test]
    fn test_cache_stats() {
        let temp = create_temp_markdown("# Test");
        let path = temp.path().to_path_buf();

        let mut cache = FileCache::new(10);
        let _ = cache.get(&path).unwrap();
        let _ = cache.get(&path).unwrap();

        let (hits, misses, size) = cache.stats();
        assert_eq!(hits, 1);
        assert_eq!(misses, 1);
        assert_eq!(size, 1);
    }

    #[test]
    fn test_cache_hit_ratio() {
        let temp = create_temp_markdown("# Test");
        let path = temp.path().to_path_buf();

        let mut cache = FileCache::new(10);

        // No accesses
        assert_eq!(cache.hit_ratio(), 0.0);

        // 1 miss
        let _ = cache.get(&path).unwrap();
        assert_eq!(cache.hit_ratio(), 0.0);

        // 1 hit, 1 miss = 50%
        let _ = cache.get(&path).unwrap();
        assert_eq!(cache.hit_ratio(), 0.5);

        // 2 hits, 1 miss = 66%
        let _ = cache.get(&path).unwrap();
        assert!((cache.hit_ratio() - 0.666).abs() < 0.01);
    }

    #[test]
    fn test_cache_with_frontmatter() {
        let temp = create_temp_markdown("---\ntitle: Test\ntags:\n  - rust\n---\n# Content");
        let path = temp.path().to_path_buf();

        let mut cache = FileCache::new(10);
        let (md_file, _) = cache.get(&path).unwrap();

        assert_eq!(md_file.frontmatter.title, Some("Test".to_string()));
        assert_eq!(md_file.frontmatter.tags, vec!["rust"]);
    }

    #[test]
    fn test_get_cached_returns_none_for_uncached() {
        let temp = create_temp_markdown("# Test");
        let path = temp.path().to_path_buf();

        let mut cache = FileCache::new(10);
        assert!(cache.get_cached(&path).is_none());
    }

    #[test]
    fn test_get_cached_returns_some_for_cached() {
        let temp = create_temp_markdown("# Test");
        let path = temp.path().to_path_buf();

        let mut cache = FileCache::new(10);
        let _ = cache.get(&path).unwrap();

        assert!(cache.get_cached(&path).is_some());
    }
}
