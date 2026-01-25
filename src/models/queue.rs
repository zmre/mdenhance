//! Analysis queue for batch processing.

use std::collections::VecDeque;
use std::path::PathBuf;

/// Ordered collection of files for batch processing.
#[derive(Debug, Default)]
pub struct AnalysisQueue {
    /// Files pending analysis.
    pub items: VecDeque<PathBuf>,

    /// Currently active file (if any).
    pub current: Option<PathBuf>,

    /// Completed files in this session.
    pub completed: Vec<QueueResult>,
}

impl AnalysisQueue {
    /// Create a new empty queue.
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a queue from a list of files.
    pub fn from_files(files: impl IntoIterator<Item = PathBuf>) -> Self {
        Self {
            items: files.into_iter().collect(),
            current: None,
            completed: Vec::new(),
        }
    }

    /// Add a file to the queue.
    pub fn push(&mut self, path: PathBuf) {
        self.items.push_back(path);
    }

    /// Add a file to the front of the queue (priority).
    pub fn push_front(&mut self, path: PathBuf) {
        self.items.push_front(path);
    }

    /// Get the next file and set it as current.
    pub fn next(&mut self) -> Option<PathBuf> {
        let next = self.items.pop_front();
        self.current = next.clone();
        next
    }

    /// Peek at the next file without removing it.
    pub fn peek(&self) -> Option<&PathBuf> {
        self.items.front()
    }

    /// Complete the current file with a result.
    pub fn complete_current(&mut self, outcome: QueueOutcome) {
        if let Some(path) = self.current.take() {
            self.completed.push(QueueResult { path, outcome });
        }
    }

    /// Skip the current file.
    pub fn skip_current(&mut self) {
        self.complete_current(QueueOutcome::Skipped);
    }

    /// Check if the queue is empty.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && self.current.is_none()
    }

    /// Get the number of pending files.
    pub fn pending_count(&self) -> usize {
        self.items.len()
    }

    /// Get the number of completed files.
    pub fn completed_count(&self) -> usize {
        self.completed.len()
    }

    /// Get total files (pending + current + completed).
    pub fn total_count(&self) -> usize {
        self.items.len() + self.current.is_some() as usize + self.completed.len()
    }

    /// Get the number of saved files.
    pub fn saved_count(&self) -> usize {
        self.completed
            .iter()
            .filter(|r| matches!(r.outcome, QueueOutcome::Saved { .. }))
            .count()
    }

    /// Get the number of skipped files.
    pub fn skipped_count(&self) -> usize {
        self.completed
            .iter()
            .filter(|r| matches!(r.outcome, QueueOutcome::Skipped))
            .count()
    }

    /// Get the number of files with errors.
    pub fn error_count(&self) -> usize {
        self.completed
            .iter()
            .filter(|r| matches!(r.outcome, QueueOutcome::Error(_)))
            .count()
    }

    /// Clear the queue.
    pub fn clear(&mut self) {
        self.items.clear();
        self.current = None;
        // Note: completed is preserved
    }

    /// Remove a specific file from the pending queue.
    pub fn remove(&mut self, path: &PathBuf) -> bool {
        if let Some(pos) = self.items.iter().position(|p| p == path) {
            self.items.remove(pos);
            true
        } else {
            false
        }
    }
}

/// Result of processing a file in the queue.
#[derive(Debug, Clone)]
pub struct QueueResult {
    /// Path to the processed file.
    pub path: PathBuf,
    /// Outcome of processing.
    pub outcome: QueueOutcome,
}

impl QueueResult {
    /// Create a new queue result.
    pub fn new(path: PathBuf, outcome: QueueOutcome) -> Self {
        Self { path, outcome }
    }

    /// Check if the file was saved.
    pub fn was_saved(&self) -> bool {
        matches!(self.outcome, QueueOutcome::Saved { .. })
    }

    /// Check if the file was skipped.
    pub fn was_skipped(&self) -> bool {
        matches!(self.outcome, QueueOutcome::Skipped)
    }

    /// Check if the file had an error.
    pub fn had_error(&self) -> bool {
        matches!(self.outcome, QueueOutcome::Error(_))
    }

    /// Get the file name.
    pub fn file_name(&self) -> Option<&str> {
        self.path.file_name().and_then(|s| s.to_str())
    }
}

/// Outcome of processing a file.
#[derive(Debug, Clone)]
pub enum QueueOutcome {
    /// User saved changes.
    Saved {
        /// Number of changes made.
        changes_made: usize,
    },
    /// User skipped without saving.
    Skipped,
    /// Error during processing.
    Error(String),
}

impl QueueOutcome {
    /// Create a saved outcome.
    pub fn saved(changes_made: usize) -> Self {
        Self::Saved { changes_made }
    }

    /// Create an error outcome.
    pub fn error(message: impl Into<String>) -> Self {
        Self::Error(message.into())
    }

    /// Get a display string for the outcome.
    pub fn display(&self) -> String {
        match self {
            Self::Saved { changes_made } => format!("Saved ({} changes)", changes_made),
            Self::Skipped => "Skipped".to_string(),
            Self::Error(msg) => format!("Error: {}", msg),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_queue_new() {
        let queue = AnalysisQueue::new();
        assert!(queue.is_empty());
        assert_eq!(queue.pending_count(), 0);
        assert_eq!(queue.completed_count(), 0);
    }

    #[test]
    fn test_queue_from_files() {
        let files = vec![
            PathBuf::from("/a.md"),
            PathBuf::from("/b.md"),
            PathBuf::from("/c.md"),
        ];
        let queue = AnalysisQueue::from_files(files);
        assert_eq!(queue.pending_count(), 3);
        assert!(!queue.is_empty());
    }

    #[test]
    fn test_queue_next_and_complete() {
        let mut queue = AnalysisQueue::from_files(vec![
            PathBuf::from("/a.md"),
            PathBuf::from("/b.md"),
        ]);

        let first = queue.next();
        assert_eq!(first, Some(PathBuf::from("/a.md")));
        assert_eq!(queue.current, Some(PathBuf::from("/a.md")));

        queue.complete_current(QueueOutcome::saved(3));
        assert!(queue.current.is_none());
        assert_eq!(queue.completed_count(), 1);
        assert_eq!(queue.saved_count(), 1);

        let second = queue.next();
        assert_eq!(second, Some(PathBuf::from("/b.md")));

        queue.skip_current();
        assert_eq!(queue.skipped_count(), 1);
        assert!(queue.is_empty());
    }

    #[test]
    fn test_queue_push_front() {
        let mut queue = AnalysisQueue::from_files(vec![PathBuf::from("/a.md")]);
        queue.push_front(PathBuf::from("/priority.md"));

        assert_eq!(queue.peek(), Some(&PathBuf::from("/priority.md")));
    }

    #[test]
    fn test_queue_remove() {
        let mut queue = AnalysisQueue::from_files(vec![
            PathBuf::from("/a.md"),
            PathBuf::from("/b.md"),
            PathBuf::from("/c.md"),
        ]);

        assert!(queue.remove(&PathBuf::from("/b.md")));
        assert_eq!(queue.pending_count(), 2);
        assert!(!queue.remove(&PathBuf::from("/b.md"))); // Already removed
    }

    #[test]
    fn test_queue_outcome() {
        let saved = QueueOutcome::saved(5);
        assert!(matches!(saved, QueueOutcome::Saved { changes_made: 5 }));

        let error = QueueOutcome::error("Failed");
        assert!(matches!(error, QueueOutcome::Error(_)));
    }

    #[test]
    fn test_queue_result() {
        let result = QueueResult::new(PathBuf::from("/test.md"), QueueOutcome::saved(2));
        assert!(result.was_saved());
        assert!(!result.was_skipped());
        assert_eq!(result.file_name(), Some("test.md"));
    }
}
