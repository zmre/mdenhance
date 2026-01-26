//! Model loading state tracking.
//!
//! This module defines the `ModelLoadingState` enum that tracks the
//! current state of model loading/switching operations.

/// State of model loading operation.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum ModelLoadingState {
    /// No model loaded, service idle
    #[default]
    Idle,

    /// Model is being downloaded or initialized
    Loading {
        /// Model being loaded
        model_id: String,
        /// Progress percentage (0.0 - 1.0), None if indeterminate
        progress: Option<f32>,
        /// Current status message
        status: String,
    },

    /// Model is loaded and ready for inference
    Ready {
        /// Currently loaded model
        model_id: String,
        /// Time taken to load in seconds
        load_time_secs: f32,
    },

    /// Model loading failed
    Error {
        /// Model that failed to load
        model_id: String,
        /// Error message
        message: String,
    },
}

impl ModelLoadingState {
    /// Create a new Loading state with the given model ID.
    pub fn loading(model_id: impl Into<String>) -> Self {
        Self::Loading {
            model_id: model_id.into(),
            progress: None,
            status: "Initializing...".to_string(),
        }
    }

    /// Create a new Loading state with progress.
    pub fn loading_with_progress(
        model_id: impl Into<String>,
        progress: f32,
        status: impl Into<String>,
    ) -> Self {
        Self::Loading {
            model_id: model_id.into(),
            progress: Some(progress.clamp(0.0, 1.0)),
            status: status.into(),
        }
    }

    /// Create a new Ready state.
    pub fn ready(model_id: impl Into<String>, load_time_secs: f32) -> Self {
        Self::Ready {
            model_id: model_id.into(),
            load_time_secs,
        }
    }

    /// Create a new Error state.
    pub fn error(model_id: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Error {
            model_id: model_id.into(),
            message: message.into(),
        }
    }

    /// Check if the model is ready for inference.
    pub fn is_ready(&self) -> bool {
        matches!(self, Self::Ready { .. })
    }

    /// Check if the model is currently loading.
    pub fn is_loading(&self) -> bool {
        matches!(self, Self::Loading { .. })
    }

    /// Check if there was an error loading the model.
    pub fn is_error(&self) -> bool {
        matches!(self, Self::Error { .. })
    }

    /// Get the current model ID if any.
    pub fn model_id(&self) -> Option<&str> {
        match self {
            Self::Idle => None,
            Self::Loading { model_id, .. } => Some(model_id),
            Self::Ready { model_id, .. } => Some(model_id),
            Self::Error { model_id, .. } => Some(model_id),
        }
    }

    /// Get a status display string for the UI.
    pub fn status_display(&self) -> String {
        match self {
            Self::Idle => "No model loaded".to_string(),
            Self::Loading {
                status, progress, ..
            } => {
                if let Some(pct) = progress {
                    format!("{} ({:.0}%)", status, pct * 100.0)
                } else {
                    status.clone()
                }
            }
            Self::Ready { model_id, .. } => format!("Ready: {}", model_id),
            Self::Error { message, .. } => format!("Error: {}", message),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_is_idle() {
        let state = ModelLoadingState::default();
        assert!(matches!(state, ModelLoadingState::Idle));
    }

    #[test]
    fn test_loading_state() {
        let state = ModelLoadingState::loading("test/model");
        assert!(state.is_loading());
        assert!(!state.is_ready());
        assert!(!state.is_error());
        assert_eq!(state.model_id(), Some("test/model"));
    }

    #[test]
    fn test_loading_with_progress() {
        let state = ModelLoadingState::loading_with_progress("test/model", 0.5, "Downloading...");

        if let ModelLoadingState::Loading {
            progress, status, ..
        } = state
        {
            assert_eq!(progress, Some(0.5));
            assert_eq!(status, "Downloading...");
        } else {
            panic!("Expected Loading state");
        }
    }

    #[test]
    fn test_progress_clamping() {
        let state = ModelLoadingState::loading_with_progress("test", 1.5, "Test");
        if let ModelLoadingState::Loading { progress, .. } = state {
            assert_eq!(progress, Some(1.0));
        }

        let state = ModelLoadingState::loading_with_progress("test", -0.5, "Test");
        if let ModelLoadingState::Loading { progress, .. } = state {
            assert_eq!(progress, Some(0.0));
        }
    }

    #[test]
    fn test_ready_state() {
        let state = ModelLoadingState::ready("test/model", 2.5);
        assert!(state.is_ready());
        assert!(!state.is_loading());
        assert!(!state.is_error());
        assert_eq!(state.model_id(), Some("test/model"));

        if let ModelLoadingState::Ready { load_time_secs, .. } = state {
            assert!((load_time_secs - 2.5).abs() < f32::EPSILON);
        }
    }

    #[test]
    fn test_error_state() {
        let state = ModelLoadingState::error("test/model", "Download failed");
        assert!(state.is_error());
        assert!(!state.is_ready());
        assert!(!state.is_loading());
        assert_eq!(state.model_id(), Some("test/model"));
    }

    #[test]
    fn test_idle_has_no_model_id() {
        let state = ModelLoadingState::Idle;
        assert!(state.model_id().is_none());
    }

    #[test]
    fn test_status_display_idle() {
        let state = ModelLoadingState::Idle;
        assert_eq!(state.status_display(), "No model loaded");
    }

    #[test]
    fn test_status_display_loading() {
        let state = ModelLoadingState::loading("test");
        assert!(state.status_display().contains("Initializing"));
    }

    #[test]
    fn test_status_display_loading_with_progress() {
        let state = ModelLoadingState::loading_with_progress("test", 0.5, "Downloading");
        assert!(state.status_display().contains("50%"));
    }

    #[test]
    fn test_status_display_ready() {
        let state = ModelLoadingState::ready("test/model", 1.0);
        assert!(state.status_display().contains("Ready"));
    }

    #[test]
    fn test_status_display_error() {
        let state = ModelLoadingState::error("test", "Network error");
        assert!(state.status_display().contains("Error"));
        assert!(state.status_display().contains("Network error"));
    }
}
