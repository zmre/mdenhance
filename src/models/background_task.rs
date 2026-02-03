//! Background task tracking for async operations.
//!
//! Tracks model loading and file analysis operations running asynchronously.

use std::fmt;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use super::{LocationSuggestion, Suggestion};
use crate::services::MoveResult;

/// Message types for background task communication via channels.
#[derive(Debug, Clone)]
pub enum BackgroundMessage {
    /// Model loading progress update
    ModelProgress { progress: f32, message: String },
    /// Model loading completed
    ModelReady {
        model_id: String,
        load_time_secs: f32,
    },
    /// Model loading failed
    ModelError { model_id: String, error: String },
    /// File analysis completed
    AnalysisComplete {
        path: PathBuf,
        suggestions: Vec<Suggestion>,
    },
    /// File analysis failed
    AnalysisError { path: PathBuf, error: String },

    // Location analysis messages
    /// Location analysis started for a file.
    LocationAnalysisStarted { path: PathBuf },
    /// Location analysis completed with optional suggestion.
    LocationAnalysisComplete {
        path: PathBuf,
        suggestion: Option<LocationSuggestion>,
    },
    /// Location analysis failed with error.
    LocationAnalysisError { path: PathBuf, error: String },

    // File move messages
    /// File move operation started.
    MoveStarted {
        source: PathBuf,
        destination: PathBuf,
    },
    /// File move operation progress update.
    MoveProgress {
        step: MoveStep,
        total_steps: usize,
    },
    /// File move operation completed successfully.
    MoveComplete { result: MoveResult },
    /// File move operation failed.
    MoveError { error: String, rolled_back: bool },
}

/// Steps in a file move operation for progress tracking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoveStep {
    /// Updating references in files that link to the source file.
    UpdatingReferences,
    /// Moving the main markdown file.
    MovingFile,
    /// Moving file-specific assets (images, etc.).
    MovingAssets,
    /// Updating asset references in the moved file.
    UpdatingAssetReferences,
}

impl MoveStep {
    /// Get the step number (1-indexed) for progress display.
    pub fn step_number(&self) -> usize {
        match self {
            Self::UpdatingReferences => 1,
            Self::MovingFile => 2,
            Self::MovingAssets => 3,
            Self::UpdatingAssetReferences => 4,
        }
    }
}

impl fmt::Display for MoveStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UpdatingReferences => write!(f, "Updating references"),
            Self::MovingFile => write!(f, "Moving file"),
            Self::MovingAssets => write!(f, "Moving assets"),
            Self::UpdatingAssetReferences => write!(f, "Updating asset references"),
        }
    }
}

/// Type of background operation
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskType {
    /// Loading a model from disk/network
    ModelLoading { model_id: String },
    /// Analyzing a file for suggestions
    FileAnalysis { path: PathBuf },
    /// Switching to a different model
    ModelSwitch { from: String, to: String },
}

impl TaskType {
    /// Get a display name for this task type
    pub fn display_name(&self) -> &str {
        match self {
            Self::ModelLoading { .. } => "Loading model",
            Self::FileAnalysis { .. } => "Analyzing file",
            Self::ModelSwitch { .. } => "Switching model",
        }
    }
}

/// State of a background task
#[derive(Debug, Clone, Default)]
pub enum TaskState {
    /// Task is running
    Running {
        task_type: TaskType,
        started_at: Instant,
        progress: Option<f32>,
        message: Option<String>,
    },
    /// Task completed successfully
    Completed {
        task_type: TaskType,
        duration: Duration,
    },
    /// Task failed with error
    Failed { task_type: TaskType, error: String },
    /// No task running
    #[default]
    Idle,
}

impl TaskState {
    /// Create a new running state for model loading
    pub fn loading_model(model_id: impl Into<String>) -> Self {
        Self::Running {
            task_type: TaskType::ModelLoading {
                model_id: model_id.into(),
            },
            started_at: Instant::now(),
            progress: None,
            message: None,
        }
    }

    /// Create a new running state for file analysis
    pub fn analyzing_file(path: impl Into<PathBuf>) -> Self {
        Self::Running {
            task_type: TaskType::FileAnalysis { path: path.into() },
            started_at: Instant::now(),
            progress: None,
            message: None,
        }
    }

    /// Check if a task is currently running
    pub fn is_running(&self) -> bool {
        matches!(self, Self::Running { .. })
    }

    /// Check if idle (no task running)
    pub fn is_idle(&self) -> bool {
        matches!(self, Self::Idle)
    }

    /// Check if the last task failed
    pub fn is_failed(&self) -> bool {
        matches!(self, Self::Failed { .. })
    }

    /// Update progress for a running task
    pub fn update_progress(&mut self, new_progress: f32, new_message: Option<String>) {
        if let Self::Running {
            progress, message, ..
        } = self
        {
            *progress = Some(new_progress);
            if let Some(msg) = new_message {
                *message = Some(msg);
            }
        }
    }

    /// Mark the task as completed
    pub fn complete(&mut self) {
        if let Self::Running {
            task_type,
            started_at,
            ..
        } = self
        {
            *self = Self::Completed {
                task_type: task_type.clone(),
                duration: started_at.elapsed(),
            };
        }
    }

    /// Mark the task as failed
    pub fn fail(&mut self, error: impl Into<String>) {
        if let Self::Running { task_type, .. } = self {
            *self = Self::Failed {
                task_type: task_type.clone(),
                error: error.into(),
            };
        }
    }

    /// Get a display string for the current progress
    pub fn progress_display(&self) -> Option<String> {
        match self {
            Self::Running {
                task_type,
                progress,
                message,
                ..
            } => {
                let task_name = task_type.display_name();
                let pct = progress.map(|p| format!("{:.0}%", p * 100.0));
                match (pct, message) {
                    (Some(p), Some(m)) => Some(format!("{}: {} - {}", task_name, p, m)),
                    (Some(p), None) => Some(format!("{}: {}", task_name, p)),
                    (None, Some(m)) => Some(format!("{}: {}", task_name, m)),
                    (None, None) => Some(format!("{}...", task_name)),
                }
            }
            Self::Failed { error, .. } => Some(format!("Error: {}", error)),
            Self::Completed { duration, .. } => {
                Some(format!("Completed in {:.1}s", duration.as_secs_f32()))
            }
            Self::Idle => None,
        }
    }

    /// Get the task type if running or completed/failed
    pub fn task_type(&self) -> Option<&TaskType> {
        match self {
            Self::Running { task_type, .. }
            | Self::Completed { task_type, .. }
            | Self::Failed { task_type, .. } => Some(task_type),
            Self::Idle => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_state_default() {
        let state = TaskState::default();
        assert!(state.is_idle());
        assert!(!state.is_running());
    }

    #[test]
    fn test_loading_model() {
        let state = TaskState::loading_model("test-model");
        assert!(state.is_running());
        assert!(!state.is_idle());

        if let TaskState::Running { task_type, .. } = &state {
            assert_eq!(
                *task_type,
                TaskType::ModelLoading {
                    model_id: "test-model".to_string()
                }
            );
        } else {
            panic!("Expected Running state");
        }
    }

    #[test]
    fn test_analyzing_file() {
        let state = TaskState::analyzing_file("/test/file.md");
        assert!(state.is_running());

        if let TaskState::Running { task_type, .. } = &state {
            assert_eq!(
                *task_type,
                TaskType::FileAnalysis {
                    path: PathBuf::from("/test/file.md")
                }
            );
        } else {
            panic!("Expected Running state");
        }
    }

    #[test]
    fn test_update_progress() {
        let mut state = TaskState::loading_model("test-model");
        state.update_progress(0.5, Some("Loading weights".to_string()));

        if let TaskState::Running {
            progress, message, ..
        } = &state
        {
            assert_eq!(*progress, Some(0.5));
            assert_eq!(message.as_deref(), Some("Loading weights"));
        } else {
            panic!("Expected Running state");
        }
    }

    #[test]
    fn test_complete() {
        let mut state = TaskState::loading_model("test-model");
        state.complete();

        assert!(!state.is_running());
        assert!(matches!(state, TaskState::Completed { .. }));
    }

    #[test]
    fn test_fail() {
        let mut state = TaskState::loading_model("test-model");
        state.fail("Out of memory");

        assert!(state.is_failed());
        if let TaskState::Failed { error, .. } = &state {
            assert_eq!(error, "Out of memory");
        } else {
            panic!("Expected Failed state");
        }
    }

    #[test]
    fn test_progress_display() {
        let state = TaskState::loading_model("test-model");
        let display = state.progress_display();
        assert!(display.is_some());
        assert!(display.unwrap().contains("Loading model"));

        let idle = TaskState::Idle;
        assert!(idle.progress_display().is_none());
    }
}
