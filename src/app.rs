//! Application state and main event loop.
//!
//! This module contains the core application state and the async event loop
//! that handles user input and UI updates.

use crate::config::Config;
use crate::error::{AppError, Result};
use crate::input::{
    KeyAction, KeySequenceState, map_browse_key, map_confirm_key, map_edit_key, map_help_key,
    map_list_mode_key, map_search_key,
};
use crate::models::{
    AnalysisQueue, BackgroundMessage, ComputeDevice, ListSuggestion, LocationSuggestion,
    MarkdownFile, ModelLoadingState, Suggestion, SuggestionField, SuggestionId, SuggestionValue,
    TaskState, detect_compute_device,
};
use crate::services::ModelRegistry;
use crate::services::{
    AssetUsageMap, FileMover, FileScanner, LlmConfig, LlmService, Quantization,
    apply_suggestions_merged, combine_document, extract_references, parse_document, scan_assets,
};
use crate::ui::{
    CustomEntryState, CustomEntryTarget, EditorState, FileTree, HelpOverlay, MessageType,
    ModelSelectorState, PreviewRequest, PreviewState, StatusBar, SuggestionsPanel,
    create_main_layout, render_custom_entry, render_help_overlay, render_inline_editor,
    render_model_selector, render_preview,
};
use crossterm::event::{Event, EventStream, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use futures::{FutureExt, StreamExt};
use ratatui::{
    DefaultTerminal, Frame,
    layout::Rect,
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::{Mutex, mpsc};

/// Top-level application state.
pub struct AppState {
    /// Root directory being browsed.
    pub root_dir: PathBuf,

    /// File tree for navigation.
    pub file_tree: Option<FileTree>,

    /// List of all discovered files (flat).
    pub files: Vec<PathBuf>,

    /// Currently selected file index (for simple list mode).
    pub selected_index: usize,

    /// Currently selected/open file.
    pub current_file: Option<MarkdownFile>,

    /// Current file content (for preview).
    pub current_file_content: Option<String>,

    /// Batch processing queue.
    pub queue: AnalysisQueue,

    /// Global asset usage map (for detecting shared images).
    pub asset_usage: AssetUsageMap,

    /// Application mode.
    pub mode: AppMode,

    /// Search/filter state.
    pub search: SearchState,

    /// Preview pane state.
    pub preview: PreviewState,

    /// Status bar state.
    pub status: StatusBar,

    /// Help overlay state.
    pub help: HelpOverlay,

    /// Suggestions panel state.
    pub suggestions_panel: SuggestionsPanel,

    /// Pending unsaved changes.
    pub dirty: bool,

    /// Key sequence state (for gg, etc.).
    pub key_seq: KeySequenceState,

    /// Whether LLM analysis is in progress.
    pub analyzing: bool,

    /// Error message from LLM analysis (if any).
    pub analysis_error: Option<String>,

    /// Editor state for editing suggestions.
    pub editor: Option<EditorState>,

    /// Model selection overlay state.
    pub model_selector: Option<ModelSelectorState>,

    /// Current model loading state.
    pub model_loading: ModelLoadingState,

    /// Current compute device (CPU/GPU).
    pub compute_device: ComputeDevice,

    /// Model registry for available models.
    pub model_registry: ModelRegistry,

    /// Currently selected model ID.
    pub selected_model_id: String,

    /// Current background task state (model loading, file analysis).
    pub background_task: TaskState,

    /// Pending preview request (for debounced preview-on-focus).
    pub preview_request: Option<PreviewRequest>,

    /// List-type suggestions for selective item acceptance.
    /// Contains tags, people, and companies with individual item navigation.
    pub list_suggestions: Vec<ListSuggestion>,

    /// Custom entry dialog state for adding custom tags/people/companies.
    pub custom_entry: CustomEntryState,
}

impl AppState {
    /// Create a new application state with default model.
    ///
    /// This constructor is primarily used for testing. Production code
    /// should use `with_config_model` to load the user's saved model preference.
    #[allow(dead_code)]
    pub fn new(root_dir: PathBuf) -> Self {
        let model_registry = ModelRegistry::default();
        let default_model_id = model_registry.default_model_id().to_string();
        let compute_device = detect_compute_device();

        Self {
            root_dir,
            file_tree: None,
            files: Vec::new(),
            selected_index: 0,
            current_file: None,
            current_file_content: None,
            queue: AnalysisQueue::new(),
            asset_usage: AssetUsageMap::new(),
            mode: AppMode::Browse,
            search: SearchState::default(),
            preview: PreviewState::new(),
            status: StatusBar::new(),
            help: HelpOverlay::new(),
            suggestions_panel: SuggestionsPanel::new(),
            dirty: false,
            key_seq: KeySequenceState::new(),
            analyzing: false,
            analysis_error: None,
            editor: None,
            model_selector: None,
            model_loading: ModelLoadingState::Idle,
            compute_device,
            selected_model_id: default_model_id,
            model_registry,
            background_task: TaskState::default(),
            preview_request: None,
            list_suggestions: Vec::new(),
            custom_entry: CustomEntryState::new(),
        }
    }

    /// Create a new application state with a specific model from config.
    ///
    /// Validates the model ID against the registry, falling back to default
    /// if the saved model is invalid or unknown.
    pub fn with_config_model(root_dir: PathBuf, selected_model: &str) -> (Self, Option<String>) {
        let model_registry = ModelRegistry::default();
        let compute_device = detect_compute_device();

        // Validate the model ID from config
        let (selected_model_id, warning) = if model_registry.find(selected_model).is_some() {
            // Valid model ID found
            (selected_model.to_string(), None)
        } else if let Some(model) = model_registry.find_by_name(selected_model) {
            // Found by display name, use the ID
            (model.id.clone(), None)
        } else {
            // Invalid model, fallback to default with warning
            let default_id = model_registry.default_model_id().to_string();
            let warning = format!(
                "Unknown model '{}' in config, using default: {}",
                selected_model,
                model_registry.default_model().display_name
            );
            (default_id, Some(warning))
        };

        let state = Self {
            root_dir,
            file_tree: None,
            files: Vec::new(),
            selected_index: 0,
            current_file: None,
            current_file_content: None,
            queue: AnalysisQueue::new(),
            asset_usage: AssetUsageMap::new(),
            mode: AppMode::Browse,
            search: SearchState::default(),
            preview: PreviewState::new(),
            status: StatusBar::new(),
            help: HelpOverlay::new(),
            suggestions_panel: SuggestionsPanel::new(),
            dirty: false,
            key_seq: KeySequenceState::new(),
            analyzing: false,
            analysis_error: None,
            editor: None,
            model_selector: None,
            model_loading: ModelLoadingState::Idle,
            compute_device,
            selected_model_id,
            model_registry,
            background_task: TaskState::default(),
            preview_request: None,
            list_suggestions: Vec::new(),
            custom_entry: CustomEntryState::new(),
        };

        (state, warning)
    }

    /// Show the model selection overlay.
    pub fn show_model_selector(&mut self) {
        let selector = ModelSelectorState::new(&self.model_registry, &self.selected_model_id);
        self.model_selector = Some(selector);
        if let Some(ref mut selector) = self.model_selector {
            selector.show();
        }
    }

    /// Hide the model selection overlay.
    pub fn hide_model_selector(&mut self) {
        if let Some(ref mut selector) = self.model_selector {
            selector.hide();
        }
    }

    /// Check if model selector is visible.
    pub fn is_model_selector_visible(&self) -> bool {
        self.model_selector
            .as_ref()
            .map(|s| s.visible)
            .unwrap_or(false)
    }

    /// Confirm model selection and return the selected model ID.
    pub fn confirm_model_selection(&mut self) -> Option<String> {
        if let Some(ref mut selector) = self.model_selector {
            let model_id = selector.selected_model().id.clone();
            selector.set_active_model(&model_id);
            self.selected_model_id = model_id.clone();
            selector.hide();
            Some(model_id)
        } else {
            None
        }
    }

    /// Load files from the root directory.
    pub fn load_files(&mut self) -> Result<()> {
        let scanner = FileScanner::new(&self.root_dir);
        self.files = scanner.scan()?;
        self.files.sort();

        // Create file tree
        self.file_tree = Some(FileTree::new(self.files.clone(), self.root_dir.clone()));

        // Update status
        self.status.set_counts(self.files.len(), self.files.len());

        Ok(())
    }

    /// Refresh the file list.
    pub fn refresh_files(&mut self) -> Result<()> {
        self.load_files()?;
        self.status
            .set_message("Files refreshed", MessageType::Success);
        Ok(())
    }

    /// Get the currently selected file path.
    pub fn selected_file(&self) -> Option<&PathBuf> {
        self.file_tree
            .as_ref()
            .and_then(|tree| tree.selected_path())
            .or_else(|| self.files.get(self.selected_index))
    }

    /// Move selection up.
    pub fn select_prev(&mut self) {
        if let Some(ref mut tree) = self.file_tree {
            tree.key_up();
        } else if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    /// Move selection down.
    pub fn select_next(&mut self) {
        if let Some(ref mut tree) = self.file_tree {
            tree.key_down();
        } else if self.selected_index + 1 < self.files.len() {
            self.selected_index += 1;
        }
    }

    /// Collapse tree node or go to parent.
    pub fn collapse_or_parent(&mut self) {
        if let Some(ref mut tree) = self.file_tree {
            tree.key_left();
        }
    }

    /// Expand tree node or go to first child.
    pub fn expand_or_child(&mut self) {
        if let Some(ref mut tree) = self.file_tree {
            tree.key_right();
        }
    }

    /// Jump to first item.
    pub fn select_first(&mut self) {
        if let Some(ref mut tree) = self.file_tree {
            tree.select_first();
        } else {
            self.selected_index = 0;
        }
    }

    /// Jump to last item.
    pub fn select_last(&mut self) {
        if let Some(ref mut tree) = self.file_tree {
            tree.select_last();
        } else if !self.files.is_empty() {
            self.selected_index = self.files.len() - 1;
        }
    }

    /// Toggle tree node expansion.
    pub fn toggle_selected(&mut self) {
        if let Some(ref mut tree) = self.file_tree {
            tree.toggle_selected();
        }
    }

    /// Open the currently selected file.
    pub fn open_selected_file(&mut self) -> Result<()> {
        let path = match self.selected_file() {
            Some(p) => p.clone(),
            None => return Ok(()),
        };

        // Only open .md files
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            // It might be a directory - toggle expansion
            self.toggle_selected();
            return Ok(());
        }

        // Read file content
        let content = fs::read_to_string(&path).map_err(|e| AppError::file_read(&path, e))?;

        // Parse frontmatter and body
        let (frontmatter, body, had_frontmatter) = parse_document(&content)?;

        // Create MarkdownFile
        let mut md_file =
            MarkdownFile::new(path.clone(), frontmatter, body.clone(), had_frontmatter);

        // Extract references
        let references = extract_references(&content);
        md_file.references = references;

        // Store for display
        self.current_file = Some(md_file);
        self.current_file_content = Some(content);

        // Update status
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");
        self.status.set_current_file(Some(file_name));

        // Reset preview scroll
        self.preview.reset();
        self.preview.show();

        Ok(())
    }

    /// Apply search filter to the file tree.
    pub fn apply_search_filter(&mut self) {
        if let Some(ref mut tree) = self.file_tree {
            tree.filter(&self.search.query);
            self.status
                .set_counts(tree.total_files(), tree.visible_files());
        }
    }

    /// Clear search filter.
    #[allow(dead_code)]
    pub fn clear_search_filter(&mut self) {
        if let Some(ref mut tree) = self.file_tree {
            tree.clear_filter();
            self.status
                .set_counts(tree.total_files(), tree.visible_files());
        }
        self.search.clear();
    }

    /// Update status bar mode display.
    pub fn update_status_mode(&mut self) {
        let mode_str = match &self.mode {
            AppMode::Browse => "BROWSE",
            AppMode::Review => "REVIEW",
            AppMode::Edit { .. } => "EDIT",
            AppMode::Search => "SEARCH",
            AppMode::Confirm(_) => "CONFIRM",
            AppMode::Help => "HELP",
            AppMode::Queue => "QUEUE",
            AppMode::QueueSummary => "SUMMARY",
        };
        self.status.set_mode(mode_str);

        // Update search display
        if self.mode == AppMode::Search {
            self.status.set_search(Some(&self.search.query));
        } else {
            self.status.set_search(None);
        }
    }

    /// Toggle mark on the currently selected file.
    pub fn toggle_mark(&mut self) -> bool {
        if let Some(ref mut tree) = self.file_tree {
            tree.toggle_mark()
        } else {
            false
        }
    }

    /// Get all marked files from the file tree.
    pub fn get_marked_files(&self) -> Vec<PathBuf> {
        self.file_tree
            .as_ref()
            .map(|tree| tree.get_marked_files())
            .unwrap_or_default()
    }

    /// Clear all marks in the file tree.
    pub fn clear_marks(&mut self) {
        if let Some(ref mut tree) = self.file_tree {
            tree.clear_marks();
        }
    }

    /// Check if any files are marked.
    pub fn has_marked_files(&self) -> bool {
        self.file_tree
            .as_ref()
            .map(|tree| tree.has_marked_files())
            .unwrap_or(false)
    }

    /// Get the count of marked files.
    pub fn marked_count(&self) -> usize {
        self.file_tree
            .as_ref()
            .map(|tree| tree.marked_count())
            .unwrap_or(0)
    }

    /// Start queue processing with marked files.
    pub fn start_queue(&mut self) {
        let marked_files = self.get_marked_files();
        if !marked_files.is_empty() {
            self.queue = AnalysisQueue::from_files(marked_files);
            self.clear_marks();
        }
    }

    /// Check if queue processing is active.
    #[allow(dead_code)]
    pub fn is_queue_active(&self) -> bool {
        matches!(self.mode, AppMode::Queue) && !self.queue.is_empty()
    }

    /// Get queue progress info: (current_position, total_count)
    pub fn queue_progress(&self) -> (usize, usize) {
        let completed = self.queue.completed_count();
        let has_current = self.queue.current.is_some() as usize;
        let current_pos = completed + has_current;
        let total = self.queue.total_count();
        (current_pos, total)
    }

    /// Get queue remaining count.
    #[allow(dead_code)]
    pub fn queue_remaining(&self) -> usize {
        self.queue.pending_count()
    }
}

/// State for file search/filter.
#[derive(Debug, Default)]
pub struct SearchState {
    /// Current search query.
    pub query: String,

    /// Whether search input is active.
    pub active: bool,

    /// Cursor position in query.
    pub cursor: usize,
}

impl SearchState {
    /// Start search mode.
    pub fn start(&mut self) {
        self.active = true;
        self.cursor = self.query.len();
    }

    /// Cancel search mode.
    pub fn cancel(&mut self) {
        self.active = false;
    }

    /// Clear the query.
    #[allow(dead_code)]
    pub fn clear(&mut self) {
        self.query.clear();
        self.cursor = 0;
    }

    /// Add a character to the query.
    pub fn push(&mut self, c: char) {
        self.query.insert(self.cursor, c);
        self.cursor += c.len_utf8();
    }

    /// Remove a character before cursor.
    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            let prev_char_boundary = self.query[..self.cursor]
                .char_indices()
                .last()
                .map(|(i, _)| i)
                .unwrap_or(0);
            self.query.remove(prev_char_boundary);
            self.cursor = prev_char_boundary;
        }
    }

    /// Move cursor left.
    pub fn cursor_left(&mut self) {
        if self.cursor > 0 {
            self.cursor = self.query[..self.cursor]
                .char_indices()
                .last()
                .map(|(i, _)| i)
                .unwrap_or(0);
        }
    }

    /// Move cursor right.
    pub fn cursor_right(&mut self) {
        if self.cursor < self.query.len() {
            self.cursor = self.query[self.cursor..]
                .char_indices()
                .nth(1)
                .map(|(i, _)| self.cursor + i)
                .unwrap_or(self.query.len());
        }
    }
}

/// Application mode.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum AppMode {
    /// Browsing file tree.
    #[default]
    Browse,
    /// Viewing/editing suggestions.
    Review,
    /// Editing a specific suggestion.
    Edit { suggestion_id: SuggestionId },
    /// Search input active.
    Search,
    /// Confirmation dialog active.
    Confirm(ConfirmAction),
    /// Help overlay.
    Help,
    /// Queue processing mode.
    Queue,
    /// Queue summary display.
    QueueSummary,
}

/// Confirmation action type.
#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
pub enum ConfirmAction {
    /// Confirm file move.
    MoveFile(Box<LocationSuggestion>),
    /// Discard unsaved changes.
    DiscardChanges,
    /// Quit the application.
    Quit,
    /// Cancel queue processing.
    CancelQueue,
}

/// Main application struct.
/// Channel buffer size for background messages.
const BG_CHANNEL_SIZE: usize = 32;

pub struct App {
    /// Application state.
    state: AppState,
    /// Application configuration.
    config: Config,
    /// Is the application running?
    running: bool,
    /// Event stream for crossterm events.
    event_stream: EventStream,
    /// LLM service for analysis (wrapped in Arc<Mutex> for background task access).
    llm_service: Arc<Mutex<LlmService>>,
    /// File mover service for relocating files.
    file_mover: Option<FileMover>,
    /// Pending location suggestion (for confirmation).
    pending_location: Option<LocationSuggestion>,
    /// Pending editor request - file path to open.
    pending_editor: Option<PathBuf>,
    /// Receiver for background task messages.
    bg_rx: mpsc::Receiver<BackgroundMessage>,
    /// Sender for background task messages (cloned into spawned tasks).
    bg_tx: mpsc::Sender<BackgroundMessage>,
}

impl App {
    /// Create a new application instance.
    pub fn new(root_dir: PathBuf, config: Config) -> Self {
        // Create LLM service with proper configuration
        let llm_config = LlmConfig {
            model_id: config.selected_model.clone(),
            quantization: Quantization::from_str(&config.quantization),
            verbose: config.verbose,
            ..Default::default()
        };
        let llm_service = Arc::new(Mutex::new(LlmService::new(llm_config)));

        // Create app state with configured model, handling invalid model gracefully
        let (state, model_warning) = AppState::with_config_model(root_dir, &config.selected_model);

        // Create background task channel
        let (bg_tx, bg_rx) = mpsc::channel(BG_CHANNEL_SIZE);

        let mut app = Self {
            state,
            config,
            running: false,
            event_stream: EventStream::new(),
            llm_service,
            file_mover: None,
            pending_location: None,
            pending_editor: None,
            bg_rx,
            bg_tx,
        };

        // Set warning message if saved model was invalid
        if let Some(warning) = model_warning {
            app.state.status.set_message(&warning, MessageType::Warning);
        }

        app
    }

    /// Run the application's main loop.
    pub async fn run(mut self, mut terminal: DefaultTerminal) -> Result<()> {
        self.running = true;

        // Initial file scan
        self.state.load_files()?;

        // Scan assets for tracking shared images
        match scan_assets(&self.state.root_dir, false) {
            Ok(asset_map) => {
                self.state.asset_usage = asset_map.clone();
                self.file_mover = Some(FileMover::new(self.state.root_dir.clone(), asset_map));
            }
            Err(e) => {
                self.state.status.set_message(
                    &format!("Warning: Asset scan failed: {}", e),
                    MessageType::Warning,
                );
            }
        }

        // Set initial compute device and model display
        self.state
            .status
            .set_compute_device(Some(&self.state.compute_device.status_display()));
        if let Some(model) = self
            .state
            .model_registry
            .find(&self.state.selected_model_id)
        {
            self.state
                .status
                .set_current_model(Some(&model.display_name));
        }

        // Check if mock mode is active and set indicator
        {
            let service = self.llm_service.lock().await;
            self.state.status.set_mock_mode(service.is_mock());
        }

        // Start model loading in background (non-blocking)
        self.start_model_loading();

        while self.running {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events().await?;

            // Handle pending editor request (needs terminal access)
            if let Some(file_path) = self.pending_editor.take() {
                self.open_in_external_editor_impl(&mut terminal, &file_path)?;
            }
        }

        Ok(())
    }

    /// Render the user interface.
    fn draw(&mut self, frame: &mut Frame) {
        let area = frame.area();
        let layout = create_main_layout(area);

        // Draw file tree
        self.draw_file_tree(frame, layout.tree);

        // Draw preview pane
        self.draw_preview(frame, layout.preview);

        // Draw suggestions pane
        self.draw_suggestions(frame, layout.suggestions);

        // Update status with analysis info
        if self.state.analyzing {
            self.state.status.set_loading(true, Some("Analyzing..."));
        } else {
            self.state.status.set_loading(false, None);
        }
        self.state.status.set_dirty(self.state.dirty);

        // Draw status bar
        self.state.status.render(frame, layout.status);

        // Draw overlays
        if self.state.mode == AppMode::Help {
            render_help_overlay(frame, &self.state.help);
        }

        // Draw confirm dialog if active
        if let AppMode::Confirm(ref action) = self.state.mode {
            self.draw_confirm_dialog(frame, action);
        }

        // Draw search input if active
        if self.state.mode == AppMode::Search {
            self.draw_search_input(frame);
        }

        // Draw editor overlay if in edit mode
        if matches!(self.state.mode, AppMode::Edit { .. })
            && let Some(ref editor) = self.state.editor
        {
            render_inline_editor(frame, area, editor);
        }

        // Draw model selector overlay if visible
        if let Some(ref selector) = self.state.model_selector
            && selector.visible
        {
            render_model_selector(frame, selector, &self.state.model_loading, area);
        }

        // Draw custom entry dialog if visible (T055)
        if self.state.custom_entry.is_visible() {
            render_custom_entry(frame, area, &self.state.custom_entry);
        }
    }

    /// Draw the file tree pane.
    fn draw_file_tree(&mut self, frame: &mut Frame, area: Rect) {
        let title = format!(
            "Files ({})",
            self.state
                .file_tree
                .as_ref()
                .map_or(0, |t| t.visible_files())
        );

        let is_focused = matches!(self.state.mode, AppMode::Browse | AppMode::Search);

        if let Some(ref mut tree) = self.state.file_tree {
            tree.render(frame, area, &title, is_focused);
        } else {
            // Fallback: simple list view
            let items: Vec<Line> = self
                .state
                .files
                .iter()
                .enumerate()
                .map(|(i, path)| {
                    let name = path
                        .strip_prefix(&self.state.root_dir)
                        .unwrap_or(path)
                        .display()
                        .to_string();

                    if i == self.state.selected_index {
                        Line::from(format!("> {}", name)).bold().cyan()
                    } else {
                        Line::from(format!("  {}", name))
                    }
                })
                .collect();

            let paragraph = Paragraph::new(items)
                .block(Block::bordered().title(title))
                .scroll((self.state.selected_index.saturating_sub(10) as u16, 0));

            frame.render_widget(paragraph, area);
        }
    }

    /// Draw the preview pane.
    fn draw_preview(&mut self, frame: &mut Frame, area: Rect) {
        let title = self
            .state
            .current_file
            .as_ref()
            .and_then(|f| f.file_name())
            .map(|n| format!("Preview: {}", n))
            .unwrap_or_else(|| "Preview".to_string());

        let content = self.state.current_file_content.as_deref();

        render_preview(
            frame,
            area,
            &mut self.state.preview,
            content,
            &title,
            false, // preview not focused in browse mode
        );
    }

    /// Draw the suggestions pane.
    fn draw_suggestions(&mut self, frame: &mut Frame, area: Rect) {
        if area.width == 0 {
            return; // Hidden in narrow mode
        }

        // Check if we have a file loaded
        if self.state.current_file.is_none() {
            let block = Block::default()
                .borders(Borders::ALL)
                .title("Suggestions")
                .border_style(Style::default().fg(Color::Gray));

            let content = Line::from(Span::styled(
                "Select a file to analyze",
                Style::default().fg(Color::DarkGray),
            ));

            let paragraph = Paragraph::new(content)
                .block(block)
                .wrap(Wrap { trim: false });

            frame.render_widget(paragraph, area);
            return;
        }

        // Show loading indicator if analyzing
        if self.state.analyzing {
            let block = Block::default()
                .borders(Borders::ALL)
                .title("Suggestions")
                .border_style(Style::default().fg(Color::Cyan));

            let spinner_frames = ["|", "/", "-", "\\"];
            let frame_idx = (std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis()
                / 100) as usize
                % 4;

            let content = Line::from(vec![
                Span::styled(
                    format!("{} ", spinner_frames[frame_idx]),
                    Style::default().fg(Color::Cyan),
                ),
                Span::styled(
                    "Analyzing...",
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                ),
            ]);

            let paragraph = Paragraph::new(content)
                .block(block)
                .wrap(Wrap { trim: false });

            frame.render_widget(paragraph, area);
            return;
        }

        // Show error if analysis failed
        if let Some(ref error) = self.state.analysis_error {
            let block = Block::default()
                .borders(Borders::ALL)
                .title("Suggestions")
                .border_style(Style::default().fg(Color::Red));

            let content = vec![
                Line::from(Span::styled(
                    "Analysis failed:",
                    Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from(error.clone()),
                Line::from(""),
                Line::from(Span::styled(
                    "Press 'r' to retry",
                    Style::default().fg(Color::Yellow),
                )),
            ];

            let paragraph = Paragraph::new(content)
                .block(block)
                .wrap(Wrap { trim: true });

            frame.render_widget(paragraph, area);
            return;
        }

        // Set focus state based on current mode
        let is_focused = matches!(self.state.mode, AppMode::Review);
        self.state.suggestions_panel.set_focused(is_focused);

        // Render the suggestions panel
        self.state.suggestions_panel.render(frame, area);
    }

    /// Draw the confirmation dialog.
    fn draw_confirm_dialog(&self, frame: &mut Frame, action: &ConfirmAction) {
        let area = frame.area();

        match action {
            ConfirmAction::MoveFile(suggestion) => {
                // Larger dialog for move operations
                let dialog_height = 10u16
                    + suggestion.affected_references.len().min(3) as u16
                    + suggestion.assets_to_move.len().min(3) as u16;
                let dialog_area = Rect {
                    x: area.width / 6,
                    y: area.height.saturating_sub(dialog_height) / 2,
                    width: area.width * 2 / 3,
                    height: dialog_height.min(area.height),
                };

                frame.render_widget(Clear, dialog_area);

                let mut content = vec![
                    Line::from(""),
                    Line::from(Span::styled(
                        "Move file?",
                        Style::default().add_modifier(Modifier::BOLD),
                    )),
                    Line::from(""),
                    Line::from(format!("From: {}", suggestion.current_path.display())),
                    Line::from(format!("To:   {}", suggestion.suggested_path.display())),
                    Line::from(""),
                ];

                if !suggestion.reasoning.is_empty() {
                    content.push(Line::from(Span::styled(
                        format!("Reason: {}", suggestion.reasoning),
                        Style::default().fg(Color::Cyan),
                    )));
                    content.push(Line::from(""));
                }

                if !suggestion.affected_references.is_empty() {
                    content.push(Line::from(Span::styled(
                        format!(
                            "References to update: {}",
                            suggestion.affected_references.len()
                        ),
                        Style::default().fg(Color::Yellow),
                    )));
                    for (i, affected) in suggestion.affected_references.iter().take(3).enumerate() {
                        content.push(Line::from(format!(
                            "  {}. {} -> {}",
                            i + 1,
                            affected
                                .source_file
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy(),
                            affected.updated_link
                        )));
                    }
                    if suggestion.affected_references.len() > 3 {
                        content.push(Line::from(format!(
                            "  ...and {} more",
                            suggestion.affected_references.len() - 3
                        )));
                    }
                    content.push(Line::from(""));
                }

                if !suggestion.assets_to_move.is_empty() {
                    content.push(Line::from(Span::styled(
                        format!("Assets to move: {}", suggestion.assets_to_move.len()),
                        Style::default().fg(Color::Magenta),
                    )));
                    for asset in suggestion.assets_to_move.iter().take(3) {
                        content.push(Line::from(format!(
                            "  - {}",
                            asset.file_name().unwrap_or_default().to_string_lossy()
                        )));
                    }
                    if suggestion.assets_to_move.len() > 3 {
                        content.push(Line::from(format!(
                            "  ...and {} more",
                            suggestion.assets_to_move.len() - 3
                        )));
                    }
                    content.push(Line::from(""));
                }

                content.push(Line::from(vec![
                    Span::styled(
                        "[y]",
                        Style::default()
                            .fg(Color::Green)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(" Confirm   "),
                    Span::styled(
                        "[n]",
                        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(" Cancel"),
                ]));

                let block = Block::default()
                    .borders(Borders::ALL)
                    .title(" Move File ")
                    .border_style(Style::default().fg(Color::Yellow));

                let paragraph = Paragraph::new(content)
                    .block(block)
                    .wrap(Wrap { trim: true });

                frame.render_widget(paragraph, dialog_area);
            }
            ConfirmAction::CancelQueue => {
                // Queue cancel confirmation with summary
                let saved = self.state.queue.saved_count();
                let skipped = self.state.queue.skipped_count();
                let remaining = self.state.queue.pending_count() + 1; // +1 for current

                let dialog_area = Rect {
                    x: area.width / 4,
                    y: area.height / 2 - 4,
                    width: area.width / 2,
                    height: 9,
                };

                frame.render_widget(Clear, dialog_area);

                let content = vec![
                    Line::from(""),
                    Line::from(Span::styled(
                        "Cancel queue processing?",
                        Style::default().add_modifier(Modifier::BOLD),
                    )),
                    Line::from(""),
                    Line::from(format!("Saved: {}", saved)),
                    Line::from(format!("Skipped: {}", skipped)),
                    Line::from(format!("Remaining: {}", remaining)),
                    Line::from(""),
                    Line::from(vec![
                        Span::styled(
                            "[y]",
                            Style::default()
                                .fg(Color::Green)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::raw(" Cancel queue   "),
                        Span::styled(
                            "[n]",
                            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                        ),
                        Span::raw(" Continue"),
                    ]),
                ];

                let block = Block::default()
                    .borders(Borders::ALL)
                    .title(" Cancel Queue ")
                    .border_style(Style::default().fg(Color::Yellow));

                let paragraph = Paragraph::new(content).block(block).centered();

                frame.render_widget(paragraph, dialog_area);
            }
            _ => {
                // Standard dialog for other confirmations
                let dialog_area = Rect {
                    x: area.width / 4,
                    y: area.height / 2 - 3,
                    width: area.width / 2,
                    height: 6,
                };

                frame.render_widget(Clear, dialog_area);

                let message = match action {
                    ConfirmAction::DiscardChanges => "Discard unsaved changes?".to_string(),
                    ConfirmAction::Quit => "Quit without saving changes?".to_string(),
                    ConfirmAction::MoveFile(_) | ConfirmAction::CancelQueue => unreachable!(),
                };

                let content = vec![
                    Line::from(""),
                    Line::from(message),
                    Line::from(""),
                    Line::from(vec![
                        Span::styled(
                            "[y]",
                            Style::default()
                                .fg(Color::Green)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::raw(" Yes   "),
                        Span::styled(
                            "[n]",
                            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                        ),
                        Span::raw(" No"),
                    ]),
                ];

                let block = Block::default()
                    .borders(Borders::ALL)
                    .title(" Confirm ")
                    .border_style(Style::default().fg(Color::Yellow));

                let paragraph = Paragraph::new(content).block(block).centered();

                frame.render_widget(paragraph, dialog_area);
            }
        }
    }

    /// Draw the search input bar.
    fn draw_search_input(&self, frame: &mut Frame) {
        let area = frame.area();
        let input_area = Rect {
            x: 0,
            y: area.height - 2,
            width: area.width,
            height: 1,
        };

        // Build search input line
        let query = &self.state.search.query;
        let cursor = self.state.search.cursor;

        let mut spans = vec![Span::styled(
            "/",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )];

        // Text before cursor
        if cursor > 0 {
            spans.push(Span::raw(&query[..cursor]));
        }

        // Cursor
        let cursor_char = query
            .chars()
            .nth(cursor)
            .map(|c| c.to_string())
            .unwrap_or_else(|| " ".to_string());
        spans.push(Span::styled(
            cursor_char.clone(),
            Style::default().bg(Color::White).fg(Color::Black),
        ));

        // Text after cursor
        let after_cursor_start = cursor + cursor_char.len();
        if after_cursor_start < query.len() {
            spans.push(Span::raw(&query[after_cursor_start..]));
        }

        let line = Line::from(spans);
        let paragraph = Paragraph::new(line).style(Style::default().bg(Color::DarkGray));

        frame.render_widget(paragraph, input_area);
    }

    /// Handle crossterm events and background messages.
    ///
    /// Uses tokio::select! to poll both the terminal event stream and
    /// background task channel, ensuring the UI remains responsive during
    /// long-running operations like model loading or file analysis.
    async fn handle_events(&mut self) -> Result<()> {
        // Calculate preview debounce timeout if there's a pending request
        let preview_timeout = if let Some(ref req) = self.state.preview_request {
            let remaining = req.time_until_ready();
            if remaining.is_zero() {
                // Ready now - process immediately after select
                std::time::Duration::from_millis(1)
            } else {
                remaining
            }
        } else {
            // No request - use long timeout (essentially disabled)
            std::time::Duration::from_secs(3600)
        };

        tokio::select! {
            // Poll terminal events
            event = self.event_stream.next().fuse() => {
                match event {
                    Some(Ok(Event::Key(key))) if key.kind == KeyEventKind::Press => {
                        self.handle_key_event(key).await?;
                    }
                    Some(Ok(Event::Resize(_, _))) => {
                        // Terminal resized, will redraw on next iteration
                    }
                    _ => {}
                }
            }
            // Poll background task messages
            Some(msg) = self.bg_rx.recv() => {
                self.handle_background_message(msg);
            }
            // Preview debounce timer
            _ = tokio::time::sleep(preview_timeout) => {
                self.process_preview_request();
            }
        }

        Ok(())
    }

    /// Process a pending preview request if it's ready.
    fn process_preview_request(&mut self) {
        // Skip if preview pane is hidden (T037)
        if !self.state.preview.visible {
            self.state.preview_request = None;
            return;
        }

        // Check if the request is ready (debounce elapsed)
        let should_load = self
            .state
            .preview_request
            .as_ref()
            .map(|r| r.is_ready())
            .unwrap_or(false);

        if should_load && let Some(request) = self.state.preview_request.take() {
            // Load the preview content
            match std::fs::read_to_string(&request.path) {
                Ok(content) => {
                    self.state.current_file_content = Some(content);
                    self.state.preview.reset();
                }
                Err(e) => {
                    self.state.status.set_message(
                        &format!("Failed to load preview: {}", e),
                        MessageType::Error,
                    );
                }
            }
        }
    }

    /// Request a preview for a file path (with debouncing).
    ///
    /// This cancels any existing preview request (T038) and creates a new one.
    fn request_preview(&mut self, path: PathBuf) {
        // Cancel any existing request by replacing it (T038)
        self.state.preview_request = Some(PreviewRequest::new(path));
    }

    /// Check if focus changed in the file tree and request preview if so.
    ///
    /// This is called after navigation actions (j/k/h/l/gg/G) to trigger
    /// preview-on-focus behavior.
    fn check_focus_change_preview(&mut self) {
        if let Some(ref mut tree) = self.state.file_tree
            && let Some(path) = tree.take_focus_change()
        {
            self.request_preview(path);
        }
    }

    /// Handle a message from a background task.
    fn handle_background_message(&mut self, msg: BackgroundMessage) {
        match msg {
            BackgroundMessage::ModelProgress { progress, message } => {
                self.state
                    .background_task
                    .update_progress(progress, Some(message.clone()));
                self.state.status.set_message(&message, MessageType::Info);
            }
            BackgroundMessage::ModelReady {
                model_id,
                load_time_secs,
            } => {
                self.state.background_task.complete();
                self.state.model_loading = ModelLoadingState::ready(&model_id, load_time_secs);
                self.state.status.set_message(
                    &format!("Model {} loaded in {:.1}s", model_id, load_time_secs),
                    MessageType::Success,
                );
            }
            BackgroundMessage::ModelError { model_id, error } => {
                self.state.background_task.fail(&error);
                self.state.model_loading = ModelLoadingState::error(&model_id, &error);
                self.state.status.set_message(
                    &format!("Failed to load {}: {}", model_id, error),
                    MessageType::Error,
                );
            }
            BackgroundMessage::AnalysisComplete { path, suggestions } => {
                self.state.background_task.complete();
                self.state.analyzing = false;
                self.handle_analysis_complete(&path, suggestions);
            }
            BackgroundMessage::AnalysisError { path, error } => {
                self.state.background_task.fail(&error);
                self.state.analyzing = false;
                self.state.analysis_error = Some(error.clone());
                self.state.status.set_message(
                    &format!("Analysis failed for {}: {}", path.display(), error),
                    MessageType::Error,
                );
            }
        }
    }

    /// Handle analysis completion by updating the current file's suggestions.
    fn handle_analysis_complete(&mut self, path: &Path, suggestions: Vec<Suggestion>) {
        use crate::models::AnalysisState;

        // Only apply if we're still looking at the same file
        let Some(ref current) = self.state.current_file else {
            return;
        };
        if current.path != path {
            return;
        }

        let suggestion_count = suggestions.len();

        // Clone frontmatter for list conversion before mutable borrow
        let frontmatter = current.frontmatter.clone();

        // Convert list-type suggestions to ListSuggestion for selective acceptance (T041)
        self.state.list_suggestions = Self::convert_to_list_suggestions(&suggestions, &frontmatter);

        // Update the file's analysis state
        if let Some(ref mut current) = self.state.current_file {
            current.analysis_state = AnalysisState::Analyzed {
                suggestions: suggestions.clone(),
                location_suggestion: None, // TODO: Extract location suggestion
            };
        }

        // Update the suggestions panel
        self.state.suggestions_panel.set_suggestions(suggestions);

        // Switch to review mode if we have suggestions
        if self.state.suggestions_panel.has_suggestions() {
            self.state.mode = AppMode::Review;
            self.state.suggestions_panel.set_focused(true);
            self.state.status.set_message(
                &format!("{} suggestions found", suggestion_count),
                MessageType::Info,
            );
        } else {
            self.state.status.set_message(
                "No suggestions - metadata looks good!",
                MessageType::Success,
            );
        }
    }

    /// Convert analysis suggestions to ListSuggestion for selective item acceptance.
    ///
    /// Extracts Tags, People, and Companies suggestions and combines them with
    /// existing frontmatter values for item-by-item review.
    fn convert_to_list_suggestions(
        suggestions: &[Suggestion],
        frontmatter: &crate::models::Frontmatter,
    ) -> Vec<ListSuggestion> {
        let mut list_suggestions = Vec::new();

        for suggestion in suggestions {
            let (existing, suggested) = match suggestion.field {
                SuggestionField::Tags => {
                    let suggested = suggestion.suggested_value.as_list().to_vec();
                    (frontmatter.tags.clone(), suggested)
                }
                SuggestionField::People => {
                    let suggested = suggestion.suggested_value.as_list().to_vec();
                    (frontmatter.people.clone(), suggested)
                }
                SuggestionField::Companies => {
                    let suggested = suggestion.suggested_value.as_list().to_vec();
                    (frontmatter.companies.clone(), suggested)
                }
                // Skip single-value fields (Title, Description) - they're not list-based
                SuggestionField::Title | SuggestionField::Description => continue,
            };

            let list = ListSuggestion::from_existing_and_suggestions(
                suggestion.field,
                &existing,
                &suggested,
            );

            // Only add if there are items to show
            if !list.is_empty() {
                list_suggestions.push(list);
            }
        }

        list_suggestions
    }

    /// Start model loading in background (T017).
    ///
    /// Spawns an async task to initialize the LLM model without blocking the UI.
    /// Progress and completion are reported via the background message channel.
    fn start_model_loading(&mut self) {
        // Update UI state to show loading
        self.state.background_task = TaskState::loading_model(&self.state.selected_model_id);
        self.state.model_loading = ModelLoadingState::loading(&self.state.selected_model_id);
        self.state
            .status
            .set_message("Loading LLM model...", MessageType::Info);

        // Clone what we need for the spawned task
        let llm_service = Arc::clone(&self.llm_service);
        let bg_tx = self.bg_tx.clone();
        let model_id = self.state.selected_model_id.clone();

        // Spawn the model loading task
        tokio::spawn(async move {
            let start_time = Instant::now();

            // Send initial progress
            let _ = bg_tx
                .send(BackgroundMessage::ModelProgress {
                    progress: 0.1,
                    message: "Initializing model...".to_string(),
                })
                .await;

            // Acquire lock and initialize
            let result = {
                let mut service = llm_service.lock().await;
                service.initialize().await
            };

            // Send result
            match result {
                Ok(()) => {
                    let load_time = start_time.elapsed().as_secs_f32();
                    let _ = bg_tx
                        .send(BackgroundMessage::ModelReady {
                            model_id,
                            load_time_secs: load_time,
                        })
                        .await;
                }
                Err(e) => {
                    let _ = bg_tx
                        .send(BackgroundMessage::ModelError {
                            model_id,
                            error: e.to_string(),
                        })
                        .await;
                }
            }
        });
    }

    /// Start file analysis in background (T018).
    ///
    /// Spawns an async task to analyze the given file without blocking the UI.
    /// Results are reported via the background message channel.
    fn start_file_analysis(&mut self, file: MarkdownFile) {
        let path = file.path.clone();

        // Update UI state to show analyzing
        self.state.background_task = TaskState::analyzing_file(&path);
        self.state.analyzing = true;
        self.state.analysis_error = None;
        self.state
            .status
            .set_loading(true, Some("Analyzing file..."));

        // Clone what we need for the spawned task
        let llm_service = Arc::clone(&self.llm_service);
        let bg_tx = self.bg_tx.clone();

        // Spawn the analysis task
        tokio::spawn(async move {
            // Acquire lock and analyze
            let result = {
                let mut service = llm_service.lock().await;
                service.analyze(&file).await
            };

            // Send result
            match result {
                Ok(suggestions) => {
                    let _ = bg_tx
                        .send(BackgroundMessage::AnalysisComplete { path, suggestions })
                        .await;
                }
                Err(e) => {
                    let _ = bg_tx
                        .send(BackgroundMessage::AnalysisError {
                            path,
                            error: e.to_string(),
                        })
                        .await;
                }
            }
        });
    }

    /// Cancel any in-flight analysis (T019).
    ///
    /// This marks the current analysis as cancelled. The background task will
    /// still complete, but results will be ignored in handle_analysis_complete
    /// since the current file will have changed.
    #[allow(dead_code)]
    fn cancel_analysis(&mut self) {
        if self.state.analyzing {
            self.state.analyzing = false;
            self.state.background_task = TaskState::Idle;
            self.state.status.set_loading(false, None);
            // The background task will complete but its results will be ignored
            // since handle_analysis_complete checks if the path matches current file
        }
    }

    /// Handle key events.
    async fn handle_key_event(&mut self, key: KeyEvent) -> Result<()> {
        // Global Ctrl+C handling
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.handle_quit()?;
            return Ok(());
        }

        // Handle model selector if visible (takes priority)
        if self.state.is_model_selector_visible() {
            self.handle_model_selector_key(key).await;
            return Ok(());
        }

        // Handle custom entry dialog if visible (T059)
        if self.state.custom_entry.is_visible() {
            self.handle_custom_entry_key(key)?;
            return Ok(());
        }

        // Mode-specific handling
        match self.state.mode.clone() {
            AppMode::Help => {
                self.handle_help_key(key);
            }
            AppMode::Search => {
                self.handle_search_key(key)?;
            }
            AppMode::Confirm(action) => {
                self.handle_confirm_key(key, action)?;
            }
            AppMode::Browse => {
                self.handle_browse_key(key).await?;
            }
            AppMode::Review => {
                self.handle_browse_key(key).await?;
            }
            AppMode::Queue => {
                self.handle_queue_key(key).await?;
            }
            AppMode::QueueSummary => {
                self.handle_queue_summary_key(key)?;
            }
            AppMode::Edit { suggestion_id } => {
                self.handle_edit_key(key, suggestion_id)?;
            }
        }

        // Update status bar mode display
        self.state.update_status_mode();

        Ok(())
    }

    /// Handle key events when in list mode (navigating within a list suggestion).
    fn handle_list_mode_key(&mut self, key: &KeyEvent) -> Result<bool> {
        let action = map_list_mode_key(key);

        match action {
            KeyAction::ListNext => {
                self.state.suggestions_panel.list_next();
            }
            KeyAction::ListPrev => {
                self.state.suggestions_panel.list_prev();
            }
            KeyAction::ListAccept => {
                self.state.suggestions_panel.accept_current();
                self.state.dirty = true;
                self.state.suggestions_panel.list_next();
            }
            KeyAction::ListReject => {
                self.state.suggestions_panel.reject_current();
                self.state.suggestions_panel.list_next();
            }
            KeyAction::ExitListMode => {
                self.state.suggestions_panel.exit_list_mode();
            }
            KeyAction::AcceptAll => {
                self.state.suggestions_panel.accept_all_list_items();
                self.state.dirty = true;
                self.state
                    .status
                    .set_message("All list items accepted", MessageType::Success);
            }
            KeyAction::CustomEntry => {
                // + key - open custom entry dialog in list mode (T058)
                self.open_custom_entry();
            }
            KeyAction::Quit => {
                self.handle_quit()?;
            }
            KeyAction::Unknown => {
                // Not handled in list mode
                return Ok(false);
            }
            _ => {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Handle key events in browse mode.
    async fn handle_browse_key(&mut self, key: KeyEvent) -> Result<()> {
        // If in review mode and in list mode, use list mode keybindings
        if matches!(self.state.mode, AppMode::Review)
            && self.state.suggestions_panel.is_in_list_mode()
            && self.handle_list_mode_key(&key)?
        {
            return Ok(());
        }

        let action = map_browse_key(&key, &mut self.state.key_seq);

        match action {
            KeyAction::Quit | KeyAction::Escape => {
                // If in review mode, go back to browse
                if matches!(self.state.mode, AppMode::Review) {
                    self.state.mode = AppMode::Browse;
                    self.state.suggestions_panel.set_focused(false);
                } else {
                    self.handle_quit()?;
                }
            }
            KeyAction::Help => {
                self.state.help.show();
                self.state.mode = AppMode::Help;
            }
            KeyAction::Down => {
                if matches!(self.state.mode, AppMode::Review) {
                    self.state.suggestions_panel.next();
                } else {
                    self.state.select_next();
                    self.check_focus_change_preview();
                }
            }
            KeyAction::Up => {
                if matches!(self.state.mode, AppMode::Review) {
                    self.state.suggestions_panel.prev();
                } else {
                    self.state.select_prev();
                    self.check_focus_change_preview();
                }
            }
            KeyAction::Left => {
                self.state.collapse_or_parent();
                self.check_focus_change_preview();
            }
            KeyAction::Right => {
                // In Review mode, l/Right can also enter list mode
                if matches!(self.state.mode, AppMode::Review) {
                    // Try to enter list mode, but don't fail if we can't
                    let _ = self.state.suggestions_panel.enter_list_mode();
                } else {
                    self.state.expand_or_child();
                    self.check_focus_change_preview();
                }
            }
            KeyAction::First => {
                self.state.select_first();
                self.check_focus_change_preview();
            }
            KeyAction::Last => {
                self.state.select_last();
                self.check_focus_change_preview();
            }
            KeyAction::Enter => {
                // If files are marked and in Browse mode, start queue processing
                if matches!(self.state.mode, AppMode::Browse) && self.state.has_marked_files() {
                    self.start_queue_processing().await?;
                } else if matches!(self.state.mode, AppMode::Review) {
                    // In Review mode, Enter/l enters list mode for list-type suggestions
                    if !self.state.suggestions_panel.enter_list_mode() {
                        // If enter_list_mode returned false, this isn't a list suggestion
                        // Fall back to default behavior
                        self.handle_file_selection()?;
                    }
                } else {
                    self.handle_file_selection()?;
                }
            }
            KeyAction::Space => {
                // In Browse mode, toggle mark on current file
                if matches!(self.state.mode, AppMode::Browse) {
                    if self.state.toggle_mark() {
                        let count = self.state.marked_count();
                        self.state.status.set_marked_count(count);
                        if count > 0 {
                            self.state.status.set_message(
                                &format!("{} files marked - Enter to process", count),
                                MessageType::Info,
                            );
                        } else {
                            self.state.status.clear_message();
                        }
                    }
                } else {
                    // In Review mode, toggle expansion like before
                    self.handle_file_selection()?;
                }
            }
            KeyAction::Search => {
                self.state.mode = AppMode::Search;
                self.state.search.start();
            }
            KeyAction::TogglePreview => {
                self.state.preview.toggle();
            }
            KeyAction::PreviewUp => {
                self.state.preview.scroll_up(3);
            }
            KeyAction::PreviewDown => {
                self.state.preview.scroll_down(3);
            }
            KeyAction::PageUp => {
                self.state.preview.scroll_up(10);
            }
            KeyAction::PageDown => {
                self.state.preview.scroll_down(10);
            }
            KeyAction::Refresh => {
                self.state.refresh_files()?;
            }
            KeyAction::NextSuggestion => {
                if matches!(self.state.mode, AppMode::Review) {
                    self.state.suggestions_panel.next();
                }
            }
            KeyAction::PrevSuggestion => {
                if matches!(self.state.mode, AppMode::Review) {
                    self.state.suggestions_panel.prev();
                }
            }
            KeyAction::Accept => {
                // y key - accept focused suggestion
                if matches!(self.state.mode, AppMode::Review) {
                    self.state.suggestions_panel.accept_focused();
                    self.state.dirty = true;
                    self.state.suggestions_panel.next();
                }
            }
            KeyAction::Reject => {
                // n key - reject focused suggestion
                if matches!(self.state.mode, AppMode::Review) {
                    self.state.suggestions_panel.reject_focused();
                    self.state.suggestions_panel.next();
                }
            }
            KeyAction::Edit => {
                // e key - edit focused suggestion
                if matches!(self.state.mode, AppMode::Review) {
                    self.enter_edit_mode();
                }
            }
            KeyAction::AcceptAll => {
                // Y key - accept all pending suggestions
                if matches!(self.state.mode, AppMode::Review) {
                    self.state.suggestions_panel.accept_all();
                    self.state.dirty = true;
                    self.state
                        .status
                        .set_message("All suggestions accepted", MessageType::Success);
                }
            }
            KeyAction::Save => {
                // w/s key - save accepted changes
                self.save_changes()?;
            }
            KeyAction::Move => {
                // m key - initiate file move
                self.initiate_file_move().await?;
            }
            KeyAction::Skip => {
                // S key - skip current file in queue mode
                // Note: Queue mode has its own handler, this is for review mode
                if matches!(self.state.mode, AppMode::Review) {
                    // Just go back to browse without saving
                    self.state.suggestions_panel.clear();
                    self.state.dirty = false;
                    self.state.mode = AppMode::Browse;
                    self.state
                        .status
                        .set_message("File skipped", MessageType::Info);
                }
            }
            KeyAction::OpenEditor => {
                // v key - open current file in external editor
                self.request_external_editor();
            }
            KeyAction::ModelSelect => {
                // M key - open model selection overlay
                self.state.show_model_selector();
            }
            KeyAction::CustomEntry => {
                // + key - open custom entry dialog (T058)
                self.open_custom_entry();
            }
            KeyAction::Unknown => {
                // Ignore unknown keys
            }
            _ => {
                // Other actions not implemented yet
            }
        }

        Ok(())
    }

    /// Handle key events when model selector overlay is visible.
    async fn handle_model_selector_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                if let Some(ref mut selector) = self.state.model_selector {
                    selector.select_next();
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                if let Some(ref mut selector) = self.state.model_selector {
                    selector.select_previous();
                }
            }
            KeyCode::Enter => {
                if let Some(model_id) = self.state.confirm_model_selection() {
                    // Update status with selected model
                    if let Some(model) = self.state.model_registry.find(&model_id) {
                        self.state
                            .status
                            .set_current_model(Some(&model.display_name));
                        self.state.status.set_message(
                            &format!("Model selected: {}", model.display_name),
                            MessageType::Success,
                        );
                    }

                    // Switch the LLM service to the new model
                    let mut service = self.llm_service.lock().await;
                    match service.switch_model(&model_id).await {
                        Ok(()) => {
                            // Update loading state in UI
                            self.state.model_loading = service.loading_state().clone();
                        }
                        Err(e) => {
                            self.state.model_loading = service.loading_state().clone();
                            self.state.status.set_message(
                                &format!("Failed to switch model: {}", e),
                                MessageType::Error,
                            );
                        }
                    }
                    drop(service); // Release lock before saving config

                    // Save model preference to config file
                    if let Err(e) = self.config.set_selected_model(&model_id) {
                        self.state.status.set_message(
                            &format!("Warning: Could not save model preference: {}", e),
                            MessageType::Warning,
                        );
                    }
                }
            }
            KeyCode::Esc | KeyCode::Char('M') => {
                self.state.hide_model_selector();
            }
            _ => {
                // Ignore other keys when model selector is open
            }
        }
    }

    /// Handle key events when custom entry dialog is visible (T059).
    fn handle_custom_entry_key(&mut self, key: KeyEvent) -> Result<()> {
        let action = map_edit_key(&key);

        match action {
            KeyAction::Escape => {
                // Cancel and close the dialog
                self.state.custom_entry.close();
            }
            KeyAction::Enter => {
                // Confirm entry and add to appropriate list (T060)
                self.confirm_custom_entry()?;
            }
            KeyAction::Backspace => {
                self.state.custom_entry.backspace();
            }
            KeyAction::Delete => {
                self.state.custom_entry.delete();
            }
            KeyAction::Left => {
                self.state.custom_entry.move_cursor_left();
            }
            KeyAction::Right => {
                self.state.custom_entry.move_cursor_right();
            }
            KeyAction::First => {
                // Ctrl+A or Home - go to start
                self.state.custom_entry.move_cursor_start();
            }
            KeyAction::Last => {
                // Ctrl+E or End - go to end
                self.state.custom_entry.move_cursor_end();
            }
            KeyAction::Char(c) => {
                self.state.custom_entry.insert_char(c);
            }
            KeyAction::Quit => {
                self.handle_quit()?;
            }
            _ => {
                // Ignore unknown keys
            }
        }
        Ok(())
    }

    /// Confirm custom entry and add to the appropriate list (T060).
    fn confirm_custom_entry(&mut self) -> Result<()> {
        if let Some((target, value)) = self.state.custom_entry.take_value() {
            // Find the matching list suggestion and add the custom item
            let field = match target {
                CustomEntryTarget::Tags => SuggestionField::Tags,
                CustomEntryTarget::People => SuggestionField::People,
                CustomEntryTarget::Companies => SuggestionField::Companies,
            };

            // Find or create the list suggestion for this field
            if let Some(list) = self
                .state
                .list_suggestions
                .iter_mut()
                .find(|l| l.field == field)
            {
                list.add_custom(&value);
                self.state.dirty = true;
                self.state.status.set_message(
                    &format!(
                        "Added custom {}: {}",
                        target.display_name().to_lowercase(),
                        value
                    ),
                    MessageType::Success,
                );
            } else {
                // No existing list for this field - create a new one
                let mut new_list = ListSuggestion::new(field);
                new_list.add_custom(&value);
                self.state.list_suggestions.push(new_list);
                self.state.dirty = true;
                self.state.status.set_message(
                    &format!(
                        "Added custom {}: {}",
                        target.display_name().to_lowercase(),
                        value
                    ),
                    MessageType::Success,
                );
            }
        }
        Ok(())
    }

    /// Open the custom entry dialog for adding custom items (T058).
    fn open_custom_entry(&mut self) {
        // Only open if we're in review mode
        if !matches!(self.state.mode, AppMode::Review) {
            self.state.status.set_message(
                "Custom entry only available in review mode",
                MessageType::Warning,
            );
            return;
        }

        // Get the target based on the current focus
        if let Some(target) = self.state.suggestions_panel.custom_entry_target() {
            self.state.custom_entry.open(target);
        } else {
            self.state.status.set_message(
                "Select a list field (Tags, People, Companies) first",
                MessageType::Warning,
            );
        }
    }

    /// Handle file selection (Enter on a file).
    fn handle_file_selection(&mut self) -> Result<()> {
        // Open the selected file first
        self.state.open_selected_file()?;

        // If we successfully loaded a markdown file, analyze it (non-blocking)
        if self.state.current_file.is_some() {
            self.analyze_current_file();
        }

        Ok(())
    }

    /// Analyze the current file with the LLM service (non-blocking).
    ///
    /// Spawns analysis in background. Results are handled via the background
    /// message channel in handle_background_message().
    fn analyze_current_file(&mut self) {
        let file = match &self.state.current_file {
            Some(f) => f.clone(),
            None => return,
        };

        // Start background analysis (T029)
        self.start_file_analysis(file);
    }

    /// Save accepted suggestion changes to file.
    fn save_changes(&mut self) -> Result<()> {
        // Check if we have changes to save
        if !self.state.dirty {
            self.state
                .status
                .set_message("No changes to save", MessageType::Info);
            return Ok(());
        }

        let file = match &mut self.state.current_file {
            Some(f) => f,
            None => {
                self.state
                    .status
                    .set_message("No file loaded", MessageType::Warning);
                return Ok(());
            }
        };

        // Apply accepted suggestions to frontmatter, merging with existing values
        let suggestions = self.state.suggestions_panel.suggestions();
        let changes = apply_suggestions_merged(&mut file.frontmatter, suggestions);

        if changes == 0 {
            self.state
                .status
                .set_message("No accepted changes to apply", MessageType::Info);
            return Ok(());
        }

        // Combine frontmatter and body
        let new_content = combine_document(&file.frontmatter, &file.body)?;

        // Write to file
        fs::write(&file.path, &new_content).map_err(|e| AppError::file_write(&file.path, e))?;

        // Update state
        self.state.current_file_content = Some(new_content);
        self.state.dirty = false;
        file.had_frontmatter = true;

        // Clear suggestions (they've been applied)
        self.state.suggestions_panel.clear();

        // Go back to browse mode
        self.state.mode = AppMode::Browse;

        self.state.status.set_message(
            &format!("Saved {} changes to file", changes),
            MessageType::Success,
        );

        Ok(())
    }

    /// Request opening the current file in an external editor.
    ///
    /// This sets up a pending editor request that will be handled in the main loop
    /// where we have access to the terminal.
    fn request_external_editor(&mut self) {
        // Get the current file path
        let file_path = match self.state.selected_file() {
            Some(p) => p.clone(),
            None => {
                self.state
                    .status
                    .set_message("No file selected", MessageType::Warning);
                return;
            }
        };

        // Only open .md files
        if file_path.extension().and_then(|e| e.to_str()) != Some("md") {
            self.state
                .status
                .set_message("Can only edit markdown files", MessageType::Warning);
            return;
        }

        self.pending_editor = Some(file_path);
    }

    /// Open a file in an external editor (implementation).
    ///
    /// Uses $VISUAL or $EDITOR environment variable, falling back to "vi".
    /// Suspends the TUI, runs the editor, then restores the TUI and reloads
    /// the file if it was modified.
    fn open_in_external_editor_impl(
        &mut self,
        terminal: &mut DefaultTerminal,
        file_path: &Path,
    ) -> Result<()> {
        // Determine the editor to use
        let editor = std::env::var("VISUAL")
            .or_else(|_| std::env::var("EDITOR"))
            .unwrap_or_else(|_| "vi".to_string());

        // Suspend the TUI
        ratatui::restore();

        // Run the editor
        let status = std::process::Command::new(&editor).arg(file_path).status();

        // Reinitialize the terminal
        *terminal = ratatui::init();

        match status {
            Ok(exit_status) => {
                if exit_status.success() {
                    // Reload the file if it was already loaded
                    if self.state.current_file.as_ref().map(|f| &f.path)
                        == Some(&file_path.to_path_buf())
                    {
                        self.state.open_selected_file()?;
                        self.state
                            .status
                            .set_message("File reloaded after editing", MessageType::Success);
                    } else {
                        self.state
                            .status
                            .set_message("Editor closed", MessageType::Info);
                    }
                } else {
                    self.state.status.set_message(
                        &format!("Editor exited with status: {}", exit_status),
                        MessageType::Warning,
                    );
                }
            }
            Err(e) => {
                self.state.status.set_message(
                    &format!("Failed to run editor '{}': {}", editor, e),
                    MessageType::Error,
                );
            }
        }

        Ok(())
    }

    /// Initiate a file move operation.
    ///
    /// This prepares the move operation and shows a confirmation dialog.
    async fn initiate_file_move(&mut self) -> Result<()> {
        // Check if we have a current file
        let file = match &self.state.current_file {
            Some(f) => f,
            None => {
                self.state
                    .status
                    .set_message("No file selected", MessageType::Warning);
                return Ok(());
            }
        };

        // Check for unsaved changes
        if self.state.dirty {
            self.state
                .status
                .set_message("Save changes before moving file", MessageType::Warning);
            return Ok(());
        }

        // Check if we have a file mover
        let mover = match &self.file_mover {
            Some(m) => m,
            None => {
                self.state
                    .status
                    .set_message("File mover not initialized", MessageType::Error);
                return Ok(());
            }
        };

        // Get folder tree for LLM suggestion
        let folder_tree = self.build_folder_tree();

        // Get location suggestion from LLM
        let suggestion = {
            let service = self.llm_service.lock().await;
            service
                .analyze_location(file, &folder_tree, &self.state.root_dir)
                .await?
        };

        let mut location = match suggestion {
            Some(s) => s,
            None => {
                self.state
                    .status
                    .set_message("No move suggested for this file", MessageType::Info);
                return Ok(());
            }
        };

        // Check for conflicts
        if let Some(conflict) = mover.check_conflicts(&location.suggested_path) {
            self.state
                .status
                .set_message(&conflict, MessageType::Warning);
            return Ok(());
        }

        // Prepare the move operation to get affected references and assets
        match mover.prepare_move(&location.current_path, &location.suggested_path) {
            Ok(operation) => {
                // Populate location with affected info
                location = location
                    .with_affected_references(operation.affected_references)
                    .with_assets(
                        operation
                            .assets_to_move
                            .iter()
                            .map(|a| a.source.clone())
                            .collect(),
                    );
            }
            Err(e) => {
                self.state
                    .status
                    .set_message(&format!("Cannot move: {}", e), MessageType::Error);
                return Ok(());
            }
        }

        // Store pending location and show confirmation
        self.pending_location = Some(location.clone());
        self.state.mode = AppMode::Confirm(ConfirmAction::MoveFile(Box::new(location)));

        Ok(())
    }

    /// Execute a confirmed file move operation.
    fn execute_file_move(&mut self, suggestion: &LocationSuggestion) -> Result<()> {
        // Get the file mover
        let mover = match &mut self.file_mover {
            Some(m) => m,
            None => {
                self.state
                    .status
                    .set_message("File mover not initialized", MessageType::Error);
                return Ok(());
            }
        };

        // Prepare and execute the move
        let operation =
            match mover.prepare_move(&suggestion.current_path, &suggestion.suggested_path) {
                Ok(op) => op,
                Err(e) => {
                    self.state
                        .status
                        .set_message(&format!("Move failed: {}", e), MessageType::Error);
                    return Ok(());
                }
            };

        match mover.execute(&operation) {
            Ok(result) => {
                // Update current file path if it was the moved file
                if self
                    .state
                    .current_file
                    .as_ref()
                    .is_some_and(|f| f.path == suggestion.current_path)
                    && let Some(file) = &mut self.state.current_file
                {
                    file.path = result.new_path.clone();
                }

                // Refresh the file tree
                self.state.refresh_files()?;

                // Build success message
                let mut msg = format!("Moved to {}", result.new_path.display());
                if result.references_updated > 0 {
                    msg.push_str(&format!(
                        ", updated {} references",
                        result.references_updated
                    ));
                }
                if result.assets_moved > 0 {
                    msg.push_str(&format!(", moved {} assets", result.assets_moved));
                }

                // Show warnings if any
                for warning in &result.warnings {
                    self.state.status.set_message(warning, MessageType::Warning);
                }

                self.state.status.set_message(&msg, MessageType::Success);
            }
            Err(e) => {
                self.state
                    .status
                    .set_message(&format!("Move failed: {}", e), MessageType::Error);
            }
        }

        // Clear pending location
        self.pending_location = None;

        Ok(())
    }

    /// Build a simple folder tree string for LLM context.
    fn build_folder_tree(&self) -> String {
        use std::collections::BTreeSet;

        let mut folders: BTreeSet<String> = BTreeSet::new();

        for file in &self.state.files {
            if let Ok(relative) = file.strip_prefix(&self.state.root_dir)
                && let Some(parent) = relative.parent()
            {
                let parent_str = parent.to_string_lossy();
                if !parent_str.is_empty() {
                    folders.insert(format!("{}/", parent_str));
                }
            }
        }

        if folders.is_empty() {
            "./ (root only)".to_string()
        } else {
            folders.into_iter().collect::<Vec<_>>().join("\n")
        }
    }

    /// Handle key events in search mode.
    fn handle_search_key(&mut self, key: KeyEvent) -> Result<()> {
        let action = map_search_key(&key);

        match action {
            KeyAction::Escape => {
                self.state.search.cancel();
                self.state.mode = AppMode::Browse;
                // Don't clear filter - user might want to keep it
            }
            KeyAction::Enter => {
                self.state.search.cancel();
                self.state.mode = AppMode::Browse;
                // Filter is already applied
            }
            KeyAction::Backspace => {
                self.state.search.backspace();
                self.state.apply_search_filter();
            }
            KeyAction::Delete => {
                // Delete forward not implemented in simple search
            }
            KeyAction::Left => {
                self.state.search.cursor_left();
            }
            KeyAction::Right => {
                self.state.search.cursor_right();
            }
            KeyAction::Up => {
                // Navigate history (not implemented yet)
            }
            KeyAction::Down => {
                // Navigate history (not implemented yet)
            }
            KeyAction::Char(c) => {
                self.state.search.push(c);
                self.state.apply_search_filter();
            }
            _ => {}
        }

        Ok(())
    }

    /// Handle key events in help mode.
    fn handle_help_key(&mut self, key: KeyEvent) {
        let action = map_help_key(&key);

        match action {
            KeyAction::Quit => {
                self.running = false;
            }
            _ => {
                // Any other key closes help
                self.state.help.hide();
                self.state.mode = AppMode::Browse;
            }
        }
    }

    /// Handle key events in confirm mode.
    fn handle_confirm_key(&mut self, key: KeyEvent, action: ConfirmAction) -> Result<()> {
        let key_action = map_confirm_key(&key);

        match key_action {
            KeyAction::Accept => {
                // Perform the confirmed action
                let is_special = matches!(
                    action,
                    ConfirmAction::MoveFile(_) | ConfirmAction::CancelQueue
                );
                match action {
                    ConfirmAction::Quit | ConfirmAction::DiscardChanges => {
                        self.running = false;
                    }
                    ConfirmAction::MoveFile(suggestion) => {
                        self.execute_file_move(&suggestion)?;
                        self.state.mode = AppMode::Browse;
                    }
                    ConfirmAction::CancelQueue => {
                        // Cancel the queue and show summary
                        self.show_queue_summary();
                    }
                }
                if !is_special {
                    self.state.mode = AppMode::Browse;
                }
            }
            KeyAction::Reject => {
                // Cancel the action - return to previous mode
                match action {
                    ConfirmAction::CancelQueue => {
                        // Return to queue processing
                        self.state.mode = AppMode::Queue;
                    }
                    _ => {
                        self.state.mode = AppMode::Browse;
                        self.pending_location = None;
                    }
                }
            }
            KeyAction::Quit => {
                self.running = false;
            }
            _ => {}
        }

        Ok(())
    }

    /// Handle quit request (with dirty check).
    fn handle_quit(&mut self) -> Result<()> {
        if self.state.dirty {
            // Show confirmation dialog
            self.state.mode = AppMode::Confirm(ConfirmAction::Quit);
        } else {
            self.running = false;
        }
        Ok(())
    }

    /// Enter edit mode for the focused suggestion.
    fn enter_edit_mode(&mut self) {
        // Get the focused suggestion
        let suggestion = match self.state.suggestions_panel.focused_suggestion() {
            Some(s) => s.clone(),
            None => return,
        };

        // Convert suggestion value to editable string
        let text = match &suggestion.suggested_value {
            SuggestionValue::Single(s) => s.clone(),
            SuggestionValue::List(items) => items.join(", "),
        };

        // Create editor state
        self.state.editor = Some(EditorState::new(suggestion.field, text));

        // Switch to edit mode
        self.state.mode = AppMode::Edit {
            suggestion_id: suggestion.id,
        };

        self.state
            .status
            .set_message("Editing - Enter to save, Esc to cancel", MessageType::Info);
    }

    /// Handle key events in edit mode.
    fn handle_edit_key(&mut self, key: KeyEvent, suggestion_id: SuggestionId) -> Result<()> {
        let action = map_edit_key(&key);

        match action {
            KeyAction::Escape => {
                // Cancel edit and restore original value
                self.cancel_edit();
            }
            KeyAction::Enter => {
                // Save edited value
                self.save_edit(suggestion_id)?;
            }
            KeyAction::Backspace => {
                if let Some(ref mut editor) = self.state.editor {
                    editor.backspace();
                }
            }
            KeyAction::Delete => {
                if let Some(ref mut editor) = self.state.editor {
                    editor.delete();
                }
            }
            KeyAction::Left => {
                if let Some(ref mut editor) = self.state.editor {
                    editor.cursor_left();
                }
            }
            KeyAction::Right => {
                if let Some(ref mut editor) = self.state.editor {
                    editor.cursor_right();
                }
            }
            KeyAction::First => {
                // Home key
                if let Some(ref mut editor) = self.state.editor {
                    editor.cursor_home();
                }
            }
            KeyAction::Last => {
                // End key
                if let Some(ref mut editor) = self.state.editor {
                    editor.cursor_end();
                }
            }
            KeyAction::Char(c) => {
                if let Some(ref mut editor) = self.state.editor {
                    editor.insert_char(c);
                }
            }
            KeyAction::Quit => {
                self.running = false;
            }
            _ => {}
        }

        Ok(())
    }

    /// Cancel the current edit and return to review mode.
    fn cancel_edit(&mut self) {
        self.state.editor = None;
        self.state.mode = AppMode::Review;
        self.state
            .status
            .set_message("Edit cancelled", MessageType::Info);
    }

    /// Save the edited value and return to review mode.
    fn save_edit(&mut self, suggestion_id: SuggestionId) -> Result<()> {
        // Get the edited text
        let edited_text = match &self.state.editor {
            Some(editor) => editor.text().to_string(),
            None => {
                self.state.mode = AppMode::Review;
                return Ok(());
            }
        };

        // Get the field type to determine how to parse
        let field = match &self.state.editor {
            Some(editor) => editor.field(),
            None => {
                self.state.mode = AppMode::Review;
                return Ok(());
            }
        };

        // Convert edited text to SuggestionValue
        let new_value = if field.is_single_value() {
            SuggestionValue::Single(edited_text)
        } else {
            // Parse comma-separated list
            let items: Vec<String> = edited_text
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            SuggestionValue::List(items)
        };

        // Find and update the suggestion
        for suggestion in self.state.suggestions_panel.suggestions_mut() {
            if suggestion.id == suggestion_id {
                suggestion.mark_edited(new_value);
                self.state.dirty = true;
                break;
            }
        }

        // Clear editor and return to review mode
        self.state.editor = None;
        self.state.mode = AppMode::Review;
        self.state
            .status
            .set_message("Edit saved", MessageType::Success);

        Ok(())
    }

    /// Start queue processing with marked files.
    async fn start_queue_processing(&mut self) -> Result<()> {
        // Initialize the queue from marked files
        self.state.start_queue();

        if self.state.queue.is_empty() {
            self.state
                .status
                .set_message("No files to process", MessageType::Warning);
            return Ok(());
        }

        // Clear marked count in status bar
        self.state.status.set_marked_count(0);

        // Set queue mode
        self.state.mode = AppMode::Queue;

        // Load the first file from the queue
        self.load_next_queue_file().await?;

        Ok(())
    }

    /// Load the next file from the queue.
    async fn load_next_queue_file(&mut self) -> Result<()> {
        // Get next file from queue
        let path = match self.state.queue.next() {
            Some(p) => p,
            None => {
                // Queue is empty, show summary
                self.show_queue_summary();
                return Ok(());
            }
        };

        // Update queue progress in status bar
        let (pos, total) = self.state.queue_progress();
        self.state.status.set_queue_progress(Some(pos), Some(total));

        // Load and analyze the file (non-blocking)
        self.load_file_by_path(&path)?;
        if self.state.current_file.is_some() {
            self.analyze_current_file();
        }

        Ok(())
    }

    /// Load a specific file by path.
    fn load_file_by_path(&mut self, path: &PathBuf) -> Result<()> {
        // Read file content
        let content = fs::read_to_string(path).map_err(|e| AppError::file_read(path, e))?;

        // Parse frontmatter and body
        let (frontmatter, body, had_frontmatter) = parse_document(&content)?;

        // Create MarkdownFile
        let mut md_file =
            MarkdownFile::new(path.clone(), frontmatter, body.clone(), had_frontmatter);

        // Extract references
        let references = extract_references(&content);
        md_file.references = references;

        // Store for display
        self.state.current_file = Some(md_file);
        self.state.current_file_content = Some(content);

        // Update status
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");
        self.state.status.set_current_file(Some(file_name));

        // Reset preview scroll
        self.state.preview.reset();
        self.state.preview.show();

        Ok(())
    }

    /// Handle key events in queue mode.
    async fn handle_queue_key(&mut self, key: KeyEvent) -> Result<()> {
        use crate::models::QueueOutcome;

        let action = map_browse_key(&key, &mut self.state.key_seq);

        match action {
            KeyAction::Quit | KeyAction::Escape => {
                // Show confirmation before canceling queue
                self.state.mode = AppMode::Confirm(ConfirmAction::CancelQueue);
            }
            KeyAction::Help => {
                self.state.help.show();
                self.state.mode = AppMode::Help;
            }
            KeyAction::Down => {
                self.state.suggestions_panel.next();
            }
            KeyAction::Up => {
                self.state.suggestions_panel.prev();
            }
            KeyAction::Accept => {
                // y key - accept focused suggestion
                self.state.suggestions_panel.accept_focused();
                self.state.dirty = true;
                self.state.suggestions_panel.next();
            }
            KeyAction::Reject => {
                // n key - reject focused suggestion
                self.state.suggestions_panel.reject_focused();
                self.state.suggestions_panel.next();
            }
            KeyAction::Edit => {
                if let Some(suggestion) = self.state.suggestions_panel.focused_suggestion() {
                    let suggestion_id = suggestion.id;
                    self.enter_edit_mode();
                    // Temporarily switch mode for editing (will return to Queue after)
                    self.state.mode = AppMode::Edit { suggestion_id };
                }
            }
            KeyAction::AcceptAll => {
                self.state.suggestions_panel.accept_all();
                self.state.dirty = true;
                self.state
                    .status
                    .set_message("All suggestions accepted", MessageType::Success);
            }
            KeyAction::Save => {
                // Save and move to next file
                let changes = self.save_queue_file()?;
                self.state
                    .queue
                    .complete_current(QueueOutcome::saved(changes));
                self.load_next_queue_file().await?;
            }
            KeyAction::Skip => {
                // Skip without saving and move to next file
                self.skip_queue_file().await?;
            }
            KeyAction::PreviewUp => {
                self.state.preview.scroll_up(3);
            }
            KeyAction::PreviewDown => {
                self.state.preview.scroll_down(3);
            }
            KeyAction::PageUp => {
                self.state.preview.scroll_up(10);
            }
            KeyAction::PageDown => {
                self.state.preview.scroll_down(10);
            }
            _ => {}
        }

        Ok(())
    }

    /// Save the current file in queue mode and return the number of changes.
    fn save_queue_file(&mut self) -> Result<usize> {
        let file = match &mut self.state.current_file {
            Some(f) => f,
            None => return Ok(0),
        };

        // Apply accepted suggestions to frontmatter, merging with existing values
        let suggestions = self.state.suggestions_panel.suggestions();
        let changes = apply_suggestions_merged(&mut file.frontmatter, suggestions);

        if changes > 0 {
            // Combine frontmatter and body
            let new_content = combine_document(&file.frontmatter, &file.body)?;

            // Write to file
            fs::write(&file.path, &new_content).map_err(|e| AppError::file_write(&file.path, e))?;

            // Update state
            self.state.current_file_content = Some(new_content);
        }

        // Clear suggestions
        self.state.suggestions_panel.clear();
        self.state.dirty = false;

        Ok(changes)
    }

    /// Skip the current file in queue mode.
    async fn skip_queue_file(&mut self) -> Result<()> {
        use crate::models::QueueOutcome;

        // Mark current file as skipped
        self.state.queue.complete_current(QueueOutcome::Skipped);

        // Clear current file state
        self.state.suggestions_panel.clear();
        self.state.dirty = false;

        // Load next file
        self.load_next_queue_file().await?;

        Ok(())
    }

    /// Show queue completion summary.
    fn show_queue_summary(&mut self) {
        self.state.mode = AppMode::QueueSummary;
        self.state.status.clear_queue_progress();

        let saved = self.state.queue.saved_count();
        let skipped = self.state.queue.skipped_count();
        let errors = self.state.queue.error_count();
        let total = self.state.queue.completed_count();

        self.state.status.set_message(
            &format!(
                "Queue complete: {} files ({} saved, {} skipped, {} errors)",
                total, saved, skipped, errors
            ),
            MessageType::Success,
        );
    }

    /// Handle key events in queue summary mode.
    fn handle_queue_summary_key(&mut self, key: KeyEvent) -> Result<()> {
        let action = map_browse_key(&key, &mut self.state.key_seq);

        match action {
            KeyAction::Quit => {
                self.running = false;
            }
            _ => {
                // Any other key returns to browse mode
                self.state.queue = AnalysisQueue::new(); // Clear the queue
                self.state.mode = AppMode::Browse;
                self.state.current_file = None;
                self.state.current_file_content = None;
                self.state.status.clear_message();
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_state_new() {
        let state = AppState::new(PathBuf::from("/test"));
        assert_eq!(state.root_dir, PathBuf::from("/test"));
        assert!(state.files.is_empty());
        assert_eq!(state.selected_index, 0);
        assert!(state.current_file.is_none());
        assert!(!state.dirty);
    }

    #[test]
    fn test_search_state() {
        let mut search = SearchState::default();

        search.start();
        assert!(search.active);

        search.push('h');
        search.push('e');
        search.push('l');
        search.push('l');
        search.push('o');
        assert_eq!(search.query, "hello");
        assert_eq!(search.cursor, 5);

        search.backspace();
        assert_eq!(search.query, "hell");
        assert_eq!(search.cursor, 4);

        search.cursor_left();
        assert_eq!(search.cursor, 3);

        search.cursor_right();
        assert_eq!(search.cursor, 4);

        search.clear();
        assert!(search.query.is_empty());
        assert_eq!(search.cursor, 0);

        search.cancel();
        assert!(!search.active);
    }

    #[test]
    fn test_preview_state() {
        let mut preview = PreviewState::new();
        assert!(preview.visible);

        preview.toggle();
        assert!(!preview.visible);

        preview.content_height = 100;
        preview.scroll_down(10);
        assert_eq!(preview.scroll_offset, 10);

        preview.scroll_up(5);
        assert_eq!(preview.scroll_offset, 5);

        preview.reset();
        assert_eq!(preview.scroll_offset, 0);
    }

    #[test]
    fn test_asset_usage_map() {
        let mut map = AssetUsageMap::new();

        let asset = PathBuf::from("/images/photo.png");
        let file1 = PathBuf::from("/docs/a.md");
        let file2 = PathBuf::from("/docs/b.md");

        map.add_reference(asset.clone(), file1.clone());
        assert!(!map.is_shared(&asset));

        map.add_reference(asset.clone(), file2.clone());
        assert!(map.is_shared(&asset));

        assert_eq!(map.referencing_files(&asset).len(), 2);

        map.remove_file_references(&file1);
        assert!(!map.is_shared(&asset));
        assert_eq!(map.referencing_files(&asset).len(), 1);
    }

    #[test]
    fn test_app_mode_default() {
        let mode = AppMode::default();
        assert_eq!(mode, AppMode::Browse);
    }

    #[test]
    fn test_app_state_with_suggestions() {
        let state = AppState::new(PathBuf::from("/test"));
        assert!(!state.analyzing);
        assert!(state.analysis_error.is_none());
        assert!(state.suggestions_panel.is_empty());
    }

    #[test]
    fn test_app_state_analysis_flags() {
        let mut state = AppState::new(PathBuf::from("/test"));

        state.analyzing = true;
        assert!(state.analyzing);

        state.analysis_error = Some("Test error".to_string());
        assert_eq!(state.analysis_error, Some("Test error".to_string()));
    }

    #[test]
    fn test_app_mode_queue() {
        // Test that Queue and QueueSummary modes exist
        let queue_mode = AppMode::Queue;
        let summary_mode = AppMode::QueueSummary;

        assert!(matches!(queue_mode, AppMode::Queue));
        assert!(matches!(summary_mode, AppMode::QueueSummary));
    }

    #[test]
    fn test_confirm_action_cancel_queue() {
        // Test that CancelQueue variant exists
        let action = ConfirmAction::CancelQueue;
        assert!(matches!(action, ConfirmAction::CancelQueue));
    }

    #[test]
    fn test_app_state_queue_progress() {
        let mut state = AppState::new(PathBuf::from("/test"));

        // Initially empty queue
        let (pos, total) = state.queue_progress();
        assert_eq!(pos, 0);
        assert_eq!(total, 0);

        // Add files to queue
        state.queue = AnalysisQueue::from_files(vec![
            PathBuf::from("/test/a.md"),
            PathBuf::from("/test/b.md"),
            PathBuf::from("/test/c.md"),
        ]);

        let (pos, total) = state.queue_progress();
        assert_eq!(pos, 0);
        assert_eq!(total, 3);

        // Process first file
        let _ = state.queue.next();
        let (pos, total) = state.queue_progress();
        assert_eq!(pos, 1); // Current file counts
        assert_eq!(total, 3);
    }

    #[test]
    fn test_with_config_model_valid_id() {
        // Test with a valid model ID
        let (state, warning) = AppState::with_config_model(PathBuf::from("/test"), "llama-3.2-3b");
        assert_eq!(state.selected_model_id, "llama-3.2-3b");
        assert!(warning.is_none());
    }

    #[test]
    fn test_with_config_model_valid_name() {
        // Test with a valid display name
        let (state, warning) = AppState::with_config_model(PathBuf::from("/test"), "Qwen 2.5 3B");
        assert_eq!(state.selected_model_id, "qwen2.5-3b");
        assert!(warning.is_none());
    }

    #[test]
    fn test_with_config_model_invalid_fallback() {
        // Test with an invalid model - should fallback to default
        let (state, warning) =
            AppState::with_config_model(PathBuf::from("/test"), "invalid-model-id");
        // Should fallback to the default model (Qwen 2.5 3B)
        assert_eq!(state.selected_model_id, "qwen2.5-3b");
        assert!(warning.is_some());
        assert!(warning.unwrap().contains("Unknown model"));
    }

    #[test]
    fn test_with_config_model_empty_string() {
        // Test with empty string - should fallback to default
        let (state, warning) = AppState::with_config_model(PathBuf::from("/test"), "");
        assert_eq!(state.selected_model_id, "qwen2.5-3b");
        assert!(warning.is_some());
    }
}
