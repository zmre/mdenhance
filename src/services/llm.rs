//! LLM service for metadata extraction and suggestions.
//!
//! This module provides integration with local LLM models via llama.cpp
//! for analyzing markdown content and suggesting metadata improvements.

use crate::error::{AppError, Result};
use crate::models::{
    ComputeDevice, Frontmatter, MarkdownFile, ModelLoadingState, Suggestion, SuggestionField,
    SuggestionId, SuggestionValue,
};
use crate::services::ModelRegistry;
#[cfg(feature = "real-llm")]
use crate::services::inference_backend::{GenerationParams, InferenceBackend, ModelConfig};
use serde::{Deserialize, Serialize};
use std::time::Instant;
use tokio::sync::mpsc;

/// Configuration for the LLM service.
#[derive(Debug, Clone)]
pub struct LlmConfig {
    /// Path to the model file.
    pub model_path: Option<String>,

    /// Quantization level (q2k, q3k, q4k, q6k, q8_0).
    pub quantization: Quantization,

    /// Whether to use mock mode (no actual LLM).
    pub mock_mode: bool,

    /// Timeout for inference in seconds.
    pub timeout_secs: u64,

    /// Maximum tokens for response.
    pub max_tokens: usize,

    /// Selected model ID (HuggingFace identifier).
    pub model_id: String,

    /// Detected/selected compute device.
    pub compute_device: ComputeDevice,

    /// Enable verbose debug logging.
    pub verbose: bool,
}

/// Default model ID for the LLM service (Qwen 2.5 3B - best quality/size ratio).
pub const DEFAULT_MODEL_ID: &str = "qwen2.5-3b";

impl Default for LlmConfig {
    fn default() -> Self {
        // Default mock_mode based on feature flag
        #[cfg(feature = "mock-llm")]
        let mock_mode = true;
        #[cfg(not(feature = "mock-llm"))]
        let mock_mode = false;

        Self {
            model_path: None,
            quantization: Quantization::Q4K,
            mock_mode,
            timeout_secs: 60,
            max_tokens: 500,
            model_id: DEFAULT_MODEL_ID.to_string(),
            compute_device: ComputeDevice::default(),
            verbose: false,
        }
    }
}

/// Quantization levels for model loading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quantization {
    /// 2-bit quantization (smallest, least accurate).
    Q2K,
    /// 3-bit quantization.
    Q3K,
    /// 4-bit quantization (good balance).
    Q4K,
    /// 6-bit quantization.
    Q6K,
    /// 8-bit quantization (most accurate).
    Q8_0,
}

impl std::fmt::Display for Quantization {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Q2K => write!(f, "q2k"),
            Self::Q3K => write!(f, "q3k"),
            Self::Q4K => write!(f, "q4k"),
            Self::Q6K => write!(f, "q6k"),
            Self::Q8_0 => write!(f, "q8_0"),
        }
    }
}

impl Quantization {
    /// Parse a quantization level from a string (e.g., "q4k", "q8_0").
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "q2k" => Self::Q2K,
            "q3k" => Self::Q3K,
            "q4k" => Self::Q4K,
            "q6k" => Self::Q6K,
            "q8" | "q8_0" => Self::Q8_0,
            _ => Self::Q4K, // Default to Q4K for unknown values
        }
    }
}

/// Response from LLM for metadata extraction.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MetadataResponse {
    /// Suggested title (null if current is good).
    #[serde(default)]
    pub title: Option<String>,

    /// Suggested description (1-2 sentence summary).
    #[serde(default)]
    pub description: Option<String>,

    /// Suggested tags (lowercase, hyphenated).
    #[serde(default)]
    pub tags: Vec<String>,

    /// People mentioned in the content.
    #[serde(default)]
    pub people: Vec<String>,

    /// Companies/organizations mentioned.
    #[serde(default)]
    pub companies: Vec<String>,
}

/// Response from LLM for location/move suggestions.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LocationResponse {
    /// Whether the file should be moved.
    pub should_move: bool,

    /// Suggested new path (relative to root).
    #[serde(default)]
    pub suggested_path: Option<String>,

    /// LLM's reasoning for the suggestion.
    #[serde(default)]
    pub reasoning: Option<String>,
}

/// LLM service for analyzing markdown files.
pub struct LlmService {
    /// Service configuration.
    config: LlmConfig,

    /// Whether the model is loaded and ready.
    ready: bool,

    /// Inference backend (llama.cpp when real-llm, mock otherwise).
    #[cfg(feature = "real-llm")]
    backend: Option<Box<dyn InferenceBackend>>,

    /// Current loading state for UI feedback.
    loading_state: ModelLoadingState,

    /// Model registry for validation.
    registry: ModelRegistry,

    /// Flag indicating if an analysis is currently in progress.
    analysis_in_progress: bool,

    /// Queued model switch (if analysis is in progress).
    pending_model_switch: Option<String>,
}

impl LlmService {
    /// Create a new LLM service with the given configuration.
    pub fn new(config: LlmConfig) -> Self {
        Self {
            config,
            ready: false,
            #[cfg(feature = "real-llm")]
            backend: None,
            loading_state: ModelLoadingState::Idle,
            registry: ModelRegistry::default(),
            analysis_in_progress: false,
            pending_model_switch: None,
        }
    }

    /// Create a mock LLM service that returns sample suggestions.
    pub fn mock() -> Self {
        Self::new(LlmConfig {
            mock_mode: true,
            ..Default::default()
        })
    }

    /// Check if the service is in mock mode.
    pub fn is_mock(&self) -> bool {
        self.config.mock_mode
    }

    /// Check if the service is ready for inference.
    pub fn is_ready(&self) -> bool {
        self.config.mock_mode || self.ready
    }

    /// Get the current loading state.
    pub fn loading_state(&self) -> &ModelLoadingState {
        &self.loading_state
    }

    /// Get the compute device.
    pub fn compute_device(&self) -> &ComputeDevice {
        &self.config.compute_device
    }

    /// Get the currently loaded model ID.
    pub fn current_model(&self) -> Option<&str> {
        if self.ready || self.config.mock_mode {
            Some(&self.config.model_id)
        } else {
            None
        }
    }

    /// Get the model registry.
    pub fn registry(&self) -> &ModelRegistry {
        &self.registry
    }

    /// Check if the HF_TOKEN environment variable is set.
    fn get_hf_token() -> Option<String> {
        std::env::var("HF_TOKEN").ok()
    }

    /// Check if a model requires authentication and token is available.
    fn check_auth_requirements(&self, model_id: &str) -> Result<()> {
        if let Some(model_info) = self.registry.find(model_id)
            && model_info.requires_auth
            && Self::get_hf_token().is_none()
        {
            return Err(AppError::AuthRequired(model_id.to_string()));
        }
        Ok(())
    }

    /// Initialize the LLM model.
    ///
    /// In mock mode, this is a no-op and returns immediately.
    /// In real mode, loads the model using mistral.rs TextModelBuilder.
    pub async fn initialize(&mut self) -> Result<()> {
        if self.config.verbose {
            eprintln!("[VERBOSE] Initializing LLM service...");
            eprintln!("[VERBOSE]   Model: {}", self.config.model_id);
            eprintln!("[VERBOSE]   Mock mode: {}", self.config.mock_mode);
            eprintln!("[VERBOSE]   Quantization: {}", self.config.quantization);
            eprintln!(
                "[VERBOSE]   Compute device: {:?}",
                self.config.compute_device
            );
        }

        if self.config.mock_mode {
            if self.config.verbose {
                eprintln!("[VERBOSE] Mock mode enabled - skipping model load");
            }
            self.ready = true;
            self.loading_state = ModelLoadingState::ready(&self.config.model_id, 0.0);
            return Ok(());
        }

        // Check auth requirements before loading
        self.check_auth_requirements(&self.config.model_id)?;

        if self.config.verbose {
            eprintln!(
                "[VERBOSE] Loading model from HuggingFace: {}",
                self.config.model_id
            );
        }

        self.load_model_internal(&self.config.model_id.clone())
            .await
    }

    /// Check if there is likely sufficient memory for the model.
    /// Returns Ok if memory appears sufficient, or Err with warning if not.
    fn check_memory_requirements(&self, model_id: &str) -> Result<()> {
        if let Some(model_info) = self.registry.find(model_id) {
            // Check GPU memory if using GPU
            if self.config.compute_device.is_gpu() {
                // For GPU, we check VRAM requirement
                if let ComputeDevice::Cuda { vram_gb, .. } = &self.config.compute_device
                    && *vram_gb > 0
                    && *vram_gb < model_info.min_vram_gb
                {
                    return Err(AppError::InsufficientMemory {
                        model: model_id.to_string(),
                        required_gb: model_info.min_vram_gb,
                        available_gb: *vram_gb,
                    });
                }
                // Metal doesn't expose VRAM easily, so we skip the check
            }
            // Note: RAM checking requires platform-specific APIs
            // For now, we rely on the runtime OOM detection
        }
        Ok(())
    }

    /// Internal model loading implementation using llama.cpp backend.
    async fn load_model_internal(&mut self, model_id: &str) -> Result<()> {
        let start_time = Instant::now();

        // Update loading state
        self.loading_state = ModelLoadingState::loading(model_id);

        // Check auth requirements
        self.check_auth_requirements(model_id)?;

        // Check memory requirements before loading
        self.check_memory_requirements(model_id)?;

        #[cfg(feature = "real-llm")]
        {
            use crate::services::llama_backend::LlamaInferenceBackend;
            use crate::services::model_downloader::download_model_async;

            // Get model info from registry
            let model_info = self
                .registry
                .find(model_id)
                .ok_or_else(|| AppError::UnknownModel(model_id.to_string()))?;

            // Update loading state with progress
            self.loading_state = ModelLoadingState::loading_with_progress(
                model_id,
                0.1,
                "Downloading model (if needed)...",
            );

            // Download the GGUF model if not cached
            let model_path = download_model_async(model_info, None)
                .await
                .inspect_err(|e| {
                    self.loading_state = ModelLoadingState::error(model_id, e.to_string());
                })?;

            self.loading_state = ModelLoadingState::loading_with_progress(
                model_id,
                0.3,
                "Initializing llama.cpp backend...",
            );

            // Create the backend
            let mut backend = LlamaInferenceBackend::with_verbose(self.config.verbose);

            // Configure model loading
            let n_gpu_layers = if self.config.compute_device.is_gpu() {
                -1
            } else {
                0
            };
            let model_config = ModelConfig::new(&model_path)
                .with_gpu_layers(n_gpu_layers)
                .with_context_size(model_info.context_size)
                .with_compute_device(self.config.compute_device.clone())
                .with_verbose(self.config.verbose);

            self.loading_state =
                ModelLoadingState::loading_with_progress(model_id, 0.5, "Loading model weights...");

            // Load the model
            backend
                .load_model(&model_path, &model_config)
                .await
                .inspect_err(|e| {
                    self.loading_state = ModelLoadingState::error(model_id, e.to_string());
                })?;

            self.backend = Some(Box::new(backend));
        }

        let load_time = start_time.elapsed().as_secs_f32();
        self.config.model_id = model_id.to_string();
        self.ready = true;
        self.loading_state = ModelLoadingState::ready(model_id, load_time);

        Ok(())
    }

    /// Switch to a different model.
    ///
    /// If an analysis is in progress, queues the switch for after completion.
    pub async fn switch_model(&mut self, model_id: &str) -> Result<()> {
        // Validate the model exists in registry
        if self.registry.find(model_id).is_none() {
            return Err(AppError::UnknownModel(model_id.to_string()));
        }

        // If analysis is in progress, queue the switch
        if self.analysis_in_progress {
            self.pending_model_switch = Some(model_id.to_string());
            return Ok(());
        }

        // If already using this model, no-op
        if self.config.model_id == model_id && self.ready {
            return Ok(());
        }

        // In mock mode, just update the config
        if self.config.mock_mode {
            self.config.model_id = model_id.to_string();
            self.loading_state = ModelLoadingState::ready(model_id, 0.0);
            return Ok(());
        }

        // Drop old backend to free memory
        #[cfg(feature = "real-llm")]
        {
            if let Some(ref mut backend) = self.backend {
                backend.unload();
            }
            self.backend = None;
        }
        self.ready = false;

        // Load the new model
        self.load_model_internal(model_id).await
    }

    /// Process any pending model switch after analysis completes.
    async fn process_pending_switch(&mut self) -> Result<()> {
        if let Some(model_id) = self.pending_model_switch.take() {
            self.switch_model(&model_id).await?;
        }
        Ok(())
    }

    /// Analyze a markdown file and generate metadata suggestions.
    pub async fn analyze(&mut self, file: &MarkdownFile) -> Result<Vec<Suggestion>> {
        if self.config.mock_mode {
            if self.config.verbose {
                eprintln!("[VERBOSE] Using MOCK mode - no real LLM inference");
                eprintln!("[VERBOSE] File: {:?}", file.path);
            }
            return Ok(self.generate_mock_suggestions(file));
        }

        #[cfg(feature = "real-llm")]
        {
            if self.config.verbose {
                eprintln!("[VERBOSE] Using REAL LLM inference");
                eprintln!("[VERBOSE] Model loaded: {}", self.ready);
            }
            self.analysis_in_progress = true;
            let result = self.analyze_with_model(file).await;
            self.analysis_in_progress = false;

            // Process any pending model switch
            self.process_pending_switch().await?;

            result
        }

        #[cfg(feature = "mock-llm")]
        {
            if self.config.verbose {
                eprintln!("[VERBOSE] Compiled with mock-llm feature - using mock suggestions");
            }
            Ok(self.generate_mock_suggestions(file))
        }
    }

    /// Perform real inference using the loaded model.
    #[cfg(feature = "real-llm")]
    async fn analyze_with_model(&self, file: &MarkdownFile) -> Result<Vec<Suggestion>> {
        let backend = self.backend.as_ref().ok_or_else(|| {
            AppError::LlmInference("Model not loaded. Call initialize() first.".to_string())
        })?;

        // Build the prompt - serialize frontmatter to YAML
        let frontmatter_yaml = serde_yml::to_string(&file.frontmatter).unwrap_or_default();
        let system_prompt = Self::system_prompt();
        let user_prompt = Self::user_prompt(&frontmatter_yaml, &file.body);

        // Verbose logging: show prompts being sent
        if self.config.verbose {
            eprintln!("\n{}", "=".repeat(80));
            eprintln!("[VERBOSE] Analyzing file: {:?}", file.path);
            eprintln!("[VERBOSE] Model: {}", self.config.model_id);
            eprintln!("[VERBOSE] Quantization: {}", self.config.quantization);
            eprintln!("{}", "-".repeat(80));
            eprintln!("[VERBOSE] SYSTEM PROMPT:");
            eprintln!("{}", system_prompt);
            eprintln!("{}", "-".repeat(80));
            eprintln!("[VERBOSE] USER PROMPT:");
            eprintln!("{}", user_prompt);
            eprintln!("{}", "-".repeat(80));
        }

        // Configure generation parameters
        let gen_params = GenerationParams {
            max_tokens: self.config.max_tokens,
            temperature: 0.3, // Lower temperature for more consistent JSON output
            top_p: 0.9,
            stop_sequences: vec!["```".to_string(), "\n\n\n".to_string()],
        };

        // Send the request with timing
        let start_time = Instant::now();
        let content = backend
            .generate(system_prompt, &user_prompt, &gen_params)
            .await?;
        let elapsed = start_time.elapsed();

        // Verbose logging: show LLM response
        if self.config.verbose {
            eprintln!(
                "[VERBOSE] LLM RESPONSE (took {:.2}s):",
                elapsed.as_secs_f64()
            );
            eprintln!("{}", content);
            eprintln!("{}", "=".repeat(80));
        }

        // Parse the response
        let metadata_response = Self::parse_response(&content)?;

        // Verbose logging: show parsed response
        if self.config.verbose {
            eprintln!("[VERBOSE] PARSED RESPONSE:");
            eprintln!("  title: {:?}", metadata_response.title);
            eprintln!("  description: {:?}", metadata_response.description);
            eprintln!("  tags: {:?}", metadata_response.tags);
            eprintln!("  people: {:?}", metadata_response.people);
            eprintln!("  companies: {:?}", metadata_response.companies);
            eprintln!("{}", "=".repeat(80));
        }

        // Convert to suggestions
        Ok(Self::response_to_suggestions(
            &metadata_response,
            &file.frontmatter,
        ))
    }

    /// Analyze with streaming response (tokens sent via channel).
    pub async fn analyze_streaming(
        &mut self,
        file: &MarkdownFile,
        token_tx: mpsc::Sender<String>,
    ) -> Result<Vec<Suggestion>> {
        if self.config.mock_mode {
            // Simulate streaming by sending mock response
            let _ = token_tx
                .send("{ \"title\": \"Analyzing...\" }".to_string())
                .await;
            return Ok(self.generate_mock_suggestions(file));
        }

        #[cfg(feature = "real-llm")]
        {
            self.analysis_in_progress = true;
            let result = self.analyze_streaming_with_model(file, token_tx).await;
            self.analysis_in_progress = false;

            // Process any pending model switch
            self.process_pending_switch().await?;

            result
        }

        #[cfg(feature = "mock-llm")]
        {
            let _ = token_tx;
            Ok(self.generate_mock_suggestions(file))
        }
    }

    /// Streaming inference with the loaded model.
    /// Note: For now, streaming reuses the non-streaming implementation
    /// and sends progress updates via token_tx.
    #[cfg(feature = "real-llm")]
    async fn analyze_streaming_with_model(
        &self,
        file: &MarkdownFile,
        token_tx: mpsc::Sender<String>,
    ) -> Result<Vec<Suggestion>> {
        // Send initial progress
        let _ = token_tx.send("Analyzing...".to_string()).await;

        // Use the non-streaming implementation
        let result = self.analyze_with_model(file).await;

        // Send completion
        let _ = token_tx.send("Complete".to_string()).await;

        result
    }

    /// Generate mock suggestions based on file content.
    fn generate_mock_suggestions(&self, file: &MarkdownFile) -> Vec<Suggestion> {
        let mut suggestions = Vec::new();
        let mut id = 0;

        // Check for empty body - limited suggestions possible
        if file.body.trim().is_empty() {
            // With no body content, we can only suggest based on filename
            if !file.frontmatter.has_title()
                && let Some(title) = self.extract_title_from_filename(file)
            {
                suggestions.push(Suggestion::new(
                    SuggestionId::new(id),
                    SuggestionField::Title,
                    None,
                    SuggestionValue::single(title),
                ));
            }
            return suggestions;
        }

        // Suggest title if missing
        if !file.frontmatter.has_title() {
            let suggested_title = self.extract_title_from_body(&file.body);
            if let Some(title) = suggested_title {
                suggestions.push(Suggestion::new(
                    SuggestionId::new(id),
                    SuggestionField::Title,
                    None,
                    SuggestionValue::single(title),
                ));
                id += 1;
            }
        }

        // Suggest description if missing
        if !file.frontmatter.has_description() {
            let suggested_desc = self.extract_description_from_body(&file.body);
            if let Some(desc) = suggested_desc {
                suggestions.push(Suggestion::new(
                    SuggestionId::new(id),
                    SuggestionField::Description,
                    None,
                    SuggestionValue::single(desc),
                ));
                id += 1;
            }
        }

        // Suggest tags if missing or empty
        if file.frontmatter.tags.is_empty() {
            let suggested_tags = self.extract_tags_from_body(&file.body);
            if !suggested_tags.is_empty() {
                suggestions.push(Suggestion::new(
                    SuggestionId::new(id),
                    SuggestionField::Tags,
                    None,
                    SuggestionValue::list(suggested_tags),
                ));
                id += 1;
            }
        }

        // Suggest people if any names are detected
        let people = self.extract_people_from_body(&file.body);
        if !people.is_empty() && file.frontmatter.people.is_empty() {
            suggestions.push(Suggestion::new(
                SuggestionId::new(id),
                SuggestionField::People,
                None,
                SuggestionValue::list(people),
            ));
            id += 1;
        }

        // Suggest companies if any are detected
        let companies = self.extract_companies_from_body(&file.body);
        if !companies.is_empty() && file.frontmatter.companies.is_empty() {
            suggestions.push(Suggestion::new(
                SuggestionId::new(id),
                SuggestionField::Companies,
                None,
                SuggestionValue::list(companies),
            ));
        }

        suggestions
    }

    /// Extract a title from the file's filename.
    ///
    /// Converts filename like "my-document.md" to "My Document".
    fn extract_title_from_filename(&self, file: &MarkdownFile) -> Option<String> {
        let filename = file.file_name()?;

        // Remove extension
        let stem = filename
            .strip_suffix(".md")
            .or_else(|| filename.strip_suffix(".markdown"))
            .unwrap_or(filename);

        // Convert hyphens/underscores to spaces and title case
        let title: String = stem
            .replace(['-', '_'], " ")
            .split_whitespace()
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    Some(first) => {
                        let first_upper = first.to_uppercase().to_string();
                        first_upper + chars.as_str()
                    }
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ");

        if title.is_empty() { None } else { Some(title) }
    }

    /// Extract a title from the markdown body.
    fn extract_title_from_body(&self, body: &str) -> Option<String> {
        // Look for first H1 heading
        for line in body.lines() {
            let trimmed = line.trim();
            if let Some(stripped) = trimmed.strip_prefix("# ") {
                return Some(stripped.trim().to_string());
            }
        }
        None
    }

    /// Extract a description from the markdown body.
    fn extract_description_from_body(&self, body: &str) -> Option<String> {
        // Find first paragraph after any headings
        let mut past_first_heading = false;
        let mut paragraph_lines: Vec<&str> = Vec::new();

        for line in body.lines() {
            let trimmed = line.trim();

            // Skip empty lines at start
            if trimmed.is_empty() && paragraph_lines.is_empty() {
                past_first_heading = true;
                continue;
            }

            // Skip headings
            if trimmed.starts_with('#') {
                past_first_heading = true;
                continue;
            }

            // If we're past a heading and find non-empty content
            if past_first_heading && !trimmed.is_empty() {
                paragraph_lines.push(trimmed);
                // Stop after first paragraph (empty line or new heading)
            } else if !paragraph_lines.is_empty() && trimmed.is_empty() {
                break;
            }

            // Limit description length
            if paragraph_lines.join(" ").len() > 200 {
                break;
            }
        }

        if paragraph_lines.is_empty() {
            return None;
        }

        let desc = paragraph_lines.join(" ");
        // Truncate and clean up
        let desc = if desc.len() > 200 {
            format!("{}...", &desc[..197])
        } else {
            desc
        };

        Some(desc)
    }

    /// Extract tags from the markdown body (mock implementation).
    fn extract_tags_from_body(&self, body: &str) -> Vec<String> {
        let mut tags = Vec::new();
        let body_lower = body.to_lowercase();

        // Simple keyword detection for mock mode
        let keywords = [
            ("rust", "rust"),
            ("python", "python"),
            ("javascript", "javascript"),
            ("typescript", "typescript"),
            ("meeting", "meeting-notes"),
            ("notes", "notes"),
            ("todo", "todo"),
            ("project", "project"),
            ("readme", "documentation"),
            ("api", "api"),
            ("documentation", "documentation"),
            ("design", "design"),
            ("review", "review"),
            ("spec", "specification"),
            ("security", "security"),
            ("performance", "performance"),
        ];

        for (keyword, tag) in keywords {
            if body_lower.contains(keyword) && !tags.contains(&tag.to_string()) {
                tags.push(tag.to_string());
            }
        }

        // Limit to 5 tags
        tags.truncate(5);
        tags
    }

    /// Extract people names from the body (mock implementation).
    fn extract_people_from_body(&self, body: &str) -> Vec<String> {
        let mut people = Vec::new();

        // Simple pattern: look for "Name Name" after @ or specific patterns
        // This is a very basic mock implementation
        for line in body.lines() {
            // Look for @mentions
            for word in line.split_whitespace() {
                if word.starts_with('@') {
                    let name = word
                        .trim_start_matches('@')
                        .trim_matches(|c: char| !c.is_alphanumeric());
                    if !name.is_empty() && name.len() > 2 {
                        people.push(name.to_string());
                    }
                }
            }
        }

        people.dedup();
        people.truncate(5);
        people
    }

    /// Extract company names from the body (mock implementation).
    fn extract_companies_from_body(&self, body: &str) -> Vec<String> {
        let mut companies = Vec::new();
        let _body_lower = body.to_lowercase();

        // Simple keyword detection for mock mode
        let company_keywords = [
            "inc",
            "corp",
            "llc",
            "ltd",
            "company",
            "technologies",
            "labs",
        ];

        for line in body.lines() {
            for word in line.split_whitespace() {
                let word_lower = word.to_lowercase();
                for keyword in company_keywords {
                    if word_lower.contains(keyword) {
                        // Try to extract company name (word + previous word)
                        let cleaned = word.trim_matches(|c: char| !c.is_alphanumeric());
                        if !cleaned.is_empty() && cleaned.len() > 3 {
                            companies.push(cleaned.to_string());
                        }
                    }
                }
            }
        }

        companies.dedup();
        companies.truncate(5);
        companies
    }

    /// Parse a JSON response into a MetadataResponse.
    pub fn parse_response(json: &str) -> Result<MetadataResponse> {
        // Try to extract JSON from possible markdown code blocks
        let json_str = Self::extract_json(json);

        serde_json::from_str(&json_str)
            .map_err(|e| AppError::LlmInference(format!("Failed to parse LLM response: {}", e)))
    }

    /// Extract JSON from a response that might contain markdown formatting.
    fn extract_json(response: &str) -> String {
        let trimmed = response.trim();

        // Check for markdown code block
        if trimmed.starts_with("```json")
            && let Some(end) = trimmed.rfind("```")
        {
            let start = "```json".len();
            if end > start {
                return trimmed[start..end].trim().to_string();
            }
        }

        // Check for generic code block
        if trimmed.starts_with("```")
            && let Some(end) = trimmed[3..].find("```")
        {
            return trimmed[3..3 + end].trim().to_string();
        }

        // Try to find JSON object boundaries
        if let Some(start) = trimmed.find('{')
            && let Some(end) = trimmed.rfind('}')
            && end > start
        {
            return trimmed[start..=end].to_string();
        }

        trimmed.to_string()
    }

    /// Convert a MetadataResponse into suggestions, comparing with existing frontmatter.
    pub fn response_to_suggestions(
        response: &MetadataResponse,
        frontmatter: &Frontmatter,
    ) -> Vec<Suggestion> {
        let mut suggestions = Vec::new();
        let mut id = 0;

        // Title suggestion
        if let Some(ref title) = response.title
            && !title.is_empty()
        {
            let current = frontmatter
                .title
                .as_ref()
                .map(|t| SuggestionValue::single(t.clone()));
            suggestions.push(Suggestion::new(
                SuggestionId::new(id),
                SuggestionField::Title,
                current,
                SuggestionValue::single(title.clone()),
            ));
            id += 1;
        }

        // Description suggestion
        if let Some(ref desc) = response.description
            && !desc.is_empty()
        {
            let current = frontmatter
                .description
                .as_ref()
                .map(|d| SuggestionValue::single(d.clone()));
            suggestions.push(Suggestion::new(
                SuggestionId::new(id),
                SuggestionField::Description,
                current,
                SuggestionValue::single(desc.clone()),
            ));
            id += 1;
        }

        // Tags suggestion
        if !response.tags.is_empty() {
            let current = if frontmatter.tags.is_empty() {
                None
            } else {
                Some(SuggestionValue::list(frontmatter.tags.clone()))
            };
            suggestions.push(Suggestion::new(
                SuggestionId::new(id),
                SuggestionField::Tags,
                current,
                SuggestionValue::list(response.tags.clone()),
            ));
            id += 1;
        }

        // People suggestion
        if !response.people.is_empty() {
            let current = if frontmatter.people.is_empty() {
                None
            } else {
                Some(SuggestionValue::list(frontmatter.people.clone()))
            };
            suggestions.push(Suggestion::new(
                SuggestionId::new(id),
                SuggestionField::People,
                current,
                SuggestionValue::list(response.people.clone()),
            ));
            id += 1;
        }

        // Companies suggestion
        if !response.companies.is_empty() {
            let current = if frontmatter.companies.is_empty() {
                None
            } else {
                Some(SuggestionValue::list(frontmatter.companies.clone()))
            };
            suggestions.push(Suggestion::new(
                SuggestionId::new(id),
                SuggestionField::Companies,
                current,
                SuggestionValue::list(response.companies.clone()),
            ));
        }

        suggestions
    }

    /// Get the system prompt for metadata extraction.
    pub fn system_prompt() -> &'static str {
        r#"You are a metadata extraction assistant for markdown files. Your task is to analyze the content and suggest appropriate metadata for the YAML frontmatter.

Output format: JSON only, no markdown formatting, no explanation.

Required JSON structure:
{
  "title": "suggested title or null if current is good",
  "description": "1-2 sentence summary or null",
  "tags": ["tag1", "tag2"],
  "people": ["Person Name"],
  "companies": ["Company Name"]
}

Guidelines:
- Tags: lowercase, hyphenated, relevant to content (suggest 3-5)
- People: Full names mentioned in the content (include all relevant)
- Companies: Organization, project, or product names (include all relevant)
- Title: Only suggest if missing or clearly improvable
- Description: Only suggest if missing
- Return empty arrays [] if no relevant items found"#
    }

    /// Generate the user prompt for metadata extraction.
    pub fn user_prompt(frontmatter_yaml: &str, body: &str) -> String {
        // Truncate body to 4000 chars as per spec
        let truncated_body = if body.len() > 4000 {
            format!("{}...", &body[..4000])
        } else {
            body.to_string()
        };

        format!(
            r"Analyze this markdown file and suggest metadata.

Current frontmatter:
{}

Content:
{}",
            frontmatter_yaml, truncated_body
        )
    }

    /// Get the system prompt for location/move suggestions.
    pub fn location_system_prompt() -> &'static str {
        r#"You are a file organization assistant. Given a markdown file's content and the existing folder structure, suggest whether the file should be moved to a better location.

Output format: JSON only, no markdown formatting, no explanation.

Required JSON structure:
{
  "should_move": true/false,
  "suggested_path": "relative/path/to/new/location/filename.md" or null,
  "reasoning": "brief explanation"
}

Guidelines:
- Only suggest moving if there's a clearly better location
- Use existing folder structure when possible
- Keep file names meaningful and consistent
- Consider the file's topic, type (meeting notes, docs, etc.), and date
- If no move needed, set should_move to false and suggested_path to null"#
    }

    /// Generate the user prompt for location suggestions.
    pub fn location_user_prompt(
        current_path: &str,
        folder_tree: &str,
        title: Option<&str>,
        tags: &[String],
        content_preview: &str,
    ) -> String {
        let title_str = title.unwrap_or("(no title)");
        let tags_str = if tags.is_empty() {
            "(no tags)".to_string()
        } else {
            tags.join(", ")
        };

        // Truncate content preview to 500 chars
        let preview = if content_preview.len() > 500 {
            format!("{}...", &content_preview[..500])
        } else {
            content_preview.to_string()
        };

        format!(
            r"Should this file be moved to a better location?

Current path: {}

Folder structure:
{}

File content summary:
Title: {}
Tags: {}
First 500 chars: {}",
            current_path, folder_tree, title_str, tags_str, preview
        )
    }

    /// Parse a JSON response into a LocationResponse.
    pub fn parse_location_response(json: &str) -> Result<LocationResponse> {
        let json_str = Self::extract_json(json);

        serde_json::from_str(&json_str).map_err(|e| {
            AppError::LlmInference(format!("Failed to parse location response: {}", e))
        })
    }

    /// Analyze a file for location suggestions.
    pub async fn analyze_location(
        &self,
        file: &MarkdownFile,
        folder_tree: &str,
        root: &std::path::Path,
    ) -> Result<Option<crate::models::LocationSuggestion>> {
        use crate::models::LocationSuggestion;

        if self.config.mock_mode {
            // Mock: suggest moving files with "meeting" in the name to a meetings folder
            if let Some(name) = file.file_name() {
                let name_lower = name.to_lowercase();
                if name_lower.contains("meeting")
                    && !file.path.to_string_lossy().contains("meetings")
                {
                    // Check if meetings folder exists in the tree
                    if folder_tree.contains("meetings/") {
                        let suggested = root.join("meetings").join(name);
                        return Ok(Some(LocationSuggestion::new(
                            file.path.clone(),
                            suggested,
                            "File appears to be meeting notes. Moving to meetings folder for better organization.",
                        )));
                    }
                }
            }
            return Ok(None);
        }

        #[cfg(feature = "real-llm")]
        {
            let backend = self.backend.as_ref().ok_or_else(|| {
                AppError::LlmInference("Model not loaded. Call initialize() first.".to_string())
            })?;

            // Build the prompt
            let current_path = file.path.display().to_string();
            let user_prompt = Self::location_user_prompt(
                &current_path,
                folder_tree,
                file.frontmatter.title.as_deref(),
                &file.frontmatter.tags,
                &file.body[..file.body.len().min(500)],
            );

            let gen_params = GenerationParams {
                max_tokens: 256,
                temperature: 0.2,
                top_p: 0.9,
                stop_sequences: vec!["```".to_string()],
            };

            let content = backend
                .generate(Self::location_system_prompt(), &user_prompt, &gen_params)
                .await?;

            let location_response = Self::parse_location_response(&content)?;

            if location_response.should_move
                && let Some(suggested_path) = location_response.suggested_path
            {
                let suggested = root.join(&suggested_path);
                let reasoning = location_response
                    .reasoning
                    .unwrap_or_else(|| "Suggested by LLM".to_string());
                return Ok(Some(LocationSuggestion::new(
                    file.path.clone(),
                    suggested,
                    &reasoning,
                )));
            }

            Ok(None)
        }

        #[cfg(feature = "mock-llm")]
        Ok(None)
    }

    /// Update the loading state (for external progress tracking).
    pub fn set_loading_state(&mut self, state: ModelLoadingState) {
        self.loading_state = state;
    }

    /// Get a mutable reference to the loading state.
    pub fn loading_state_mut(&mut self) -> &mut ModelLoadingState {
        &mut self.loading_state
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn create_test_file(body: &str, frontmatter: Frontmatter) -> MarkdownFile {
        MarkdownFile::new(
            PathBuf::from("/test/file.md"),
            frontmatter,
            body.to_string(),
            false,
        )
    }

    #[test]
    fn test_llm_config_default() {
        let config = LlmConfig::default();
        // mock_mode depends on feature flag
        #[cfg(feature = "mock-llm")]
        assert!(config.mock_mode);
        #[cfg(feature = "real-llm")]
        assert!(!config.mock_mode);
        assert_eq!(config.timeout_secs, 60);
        assert_eq!(config.max_tokens, 500);
    }

    #[test]
    fn test_llm_service_mock() {
        let service = LlmService::mock();
        assert!(service.is_mock());
        assert!(service.is_ready());
    }

    #[test]
    fn test_extract_title() {
        let service = LlmService::mock();
        let body = "# My Great Document\n\nSome content here.";
        let title = service.extract_title_from_body(body);
        assert_eq!(title, Some("My Great Document".to_string()));
    }

    #[test]
    fn test_extract_title_no_heading() {
        let service = LlmService::mock();
        let body = "Just some content without a heading.";
        let title = service.extract_title_from_body(body);
        assert_eq!(title, None);
    }

    #[test]
    fn test_extract_description() {
        let service = LlmService::mock();
        let body = "# Title\n\nThis is the first paragraph of content.";
        let desc = service.extract_description_from_body(body);
        assert_eq!(
            desc,
            Some("This is the first paragraph of content.".to_string())
        );
    }

    #[test]
    fn test_extract_tags() {
        let service = LlmService::mock();
        let body = "This is about Rust programming and API design.";
        let tags = service.extract_tags_from_body(body);
        assert!(tags.contains(&"rust".to_string()));
        assert!(tags.contains(&"api".to_string()));
    }

    #[tokio::test]
    async fn test_mock_analyze() {
        let mut service = LlmService::mock();
        let file = create_test_file(
            "# Meeting Notes\n\nDiscussed the project with @alice and @bob.",
            Frontmatter::default(),
        );

        let suggestions = service.analyze(&file).await.unwrap();
        assert!(!suggestions.is_empty());

        // Should have title suggestion
        assert!(
            suggestions
                .iter()
                .any(|s| s.field == SuggestionField::Title)
        );
    }

    #[test]
    fn test_parse_response_clean_json() {
        let json = r#"{"title": "Test", "tags": ["rust", "api"]}"#;
        let response = LlmService::parse_response(json).unwrap();
        assert_eq!(response.title, Some("Test".to_string()));
        assert_eq!(response.tags, vec!["rust", "api"]);
    }

    #[test]
    fn test_parse_response_markdown_block() {
        let json = r#"```json
{"title": "Test", "tags": ["rust"]}
```"#;
        let response = LlmService::parse_response(json).unwrap();
        assert_eq!(response.title, Some("Test".to_string()));
    }

    #[test]
    fn test_extract_json() {
        assert_eq!(
            LlmService::extract_json(r#"{"key": "value"}"#),
            r#"{"key": "value"}"#
        );

        assert_eq!(
            LlmService::extract_json("Some text {\"key\": \"value\"} more text"),
            r#"{"key": "value"}"#
        );
    }

    #[test]
    fn test_response_to_suggestions() {
        let response = MetadataResponse {
            title: Some("New Title".to_string()),
            description: Some("A description".to_string()),
            tags: vec!["tag1".to_string(), "tag2".to_string()],
            people: vec![],
            companies: vec![],
        };

        let frontmatter = Frontmatter::default();
        let suggestions = LlmService::response_to_suggestions(&response, &frontmatter);

        assert_eq!(suggestions.len(), 3);
        assert!(
            suggestions
                .iter()
                .any(|s| s.field == SuggestionField::Title)
        );
        assert!(
            suggestions
                .iter()
                .any(|s| s.field == SuggestionField::Description)
        );
        assert!(suggestions.iter().any(|s| s.field == SuggestionField::Tags));
    }

    #[test]
    fn test_system_prompt() {
        let prompt = LlmService::system_prompt();
        assert!(prompt.contains("metadata extraction assistant"));
        assert!(prompt.contains("JSON only"));
    }

    #[test]
    fn test_user_prompt() {
        let prompt = LlmService::user_prompt("title: Test", "# Content");
        assert!(prompt.contains("title: Test"));
        assert!(prompt.contains("# Content"));
    }

    #[test]
    fn test_quantization_display() {
        assert_eq!(format!("{}", Quantization::Q4K), "q4k");
        assert_eq!(format!("{}", Quantization::Q8_0), "q8_0");
    }

    #[test]
    fn test_location_system_prompt() {
        let prompt = LlmService::location_system_prompt();
        assert!(prompt.contains("file organization assistant"));
        assert!(prompt.contains("should_move"));
        assert!(prompt.contains("suggested_path"));
    }

    #[test]
    fn test_location_user_prompt() {
        let prompt = LlmService::location_user_prompt(
            "docs/meeting.md",
            "docs/\nmeetings/\narchive/",
            Some("Q4 Planning"),
            &["meeting".to_string(), "planning".to_string()],
            "# Q4 Planning\n\nDiscussed goals...",
        );

        assert!(prompt.contains("docs/meeting.md"));
        assert!(prompt.contains("meetings/"));
        assert!(prompt.contains("Q4 Planning"));
        assert!(prompt.contains("meeting, planning"));
    }

    #[test]
    fn test_parse_location_response() {
        let json = r#"{"should_move": true, "suggested_path": "meetings/q4-planning.md", "reasoning": "Better organization"}"#;
        let response = LlmService::parse_location_response(json).unwrap();

        assert!(response.should_move);
        assert_eq!(
            response.suggested_path,
            Some("meetings/q4-planning.md".to_string())
        );
        assert_eq!(response.reasoning, Some("Better organization".to_string()));
    }

    #[test]
    fn test_parse_location_response_no_move() {
        let json = r#"{"should_move": false, "suggested_path": null, "reasoning": "File is already well organized"}"#;
        let response = LlmService::parse_location_response(json).unwrap();

        assert!(!response.should_move);
        assert!(response.suggested_path.is_none());
    }

    #[tokio::test]
    async fn test_mock_analyze_location_meeting_file() {
        let service = LlmService::mock();
        let file = create_test_file(
            "# Team Meeting\n\nDiscussed project progress.",
            Frontmatter::default(),
        );
        let mut file = file;
        file.path = PathBuf::from("/docs/team-meeting.md");

        let folder_tree = "docs/\nmeetings/\narchive/";
        let root = PathBuf::from("/");

        let suggestion = service
            .analyze_location(&file, folder_tree, &root)
            .await
            .unwrap();

        // Should suggest moving to meetings folder
        assert!(suggestion.is_some());
        let s = suggestion.unwrap();
        assert!(s.suggested_path.to_string_lossy().contains("meetings"));
    }

    #[tokio::test]
    async fn test_mock_analyze_location_no_suggestion() {
        let service = LlmService::mock();
        let file = create_test_file(
            "# Regular Doc\n\nJust some documentation.",
            Frontmatter::default(),
        );
        let mut file = file;
        file.path = PathBuf::from("/docs/readme.md");

        let folder_tree = "docs/\nmeetings/\narchive/";
        let root = PathBuf::from("/");

        let suggestion = service
            .analyze_location(&file, folder_tree, &root)
            .await
            .unwrap();

        // Should not suggest moving regular files
        assert!(suggestion.is_none());
    }
}
