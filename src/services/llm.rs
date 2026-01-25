//! LLM service for metadata extraction and suggestions.
//!
//! This module provides integration with local LLM models via mistral.rs
//! for analyzing markdown content and suggesting metadata improvements.

use crate::error::{AppError, Result};
use crate::models::{
    Frontmatter, MarkdownFile, Suggestion, SuggestionField, SuggestionId, SuggestionValue,
};
use serde::{Deserialize, Serialize};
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
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            model_path: None,
            quantization: Quantization::Q4K,
            mock_mode: true, // Default to mock mode for development
            timeout_secs: 60,
            max_tokens: 500,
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

/// Response from LLM for metadata extraction.
#[derive(Debug, Clone, Serialize, Deserialize)]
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
#[derive(Debug, Clone, Serialize, Deserialize)]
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

impl Default for LocationResponse {
    fn default() -> Self {
        Self {
            should_move: false,
            suggested_path: None,
            reasoning: None,
        }
    }
}

impl Default for MetadataResponse {
    fn default() -> Self {
        Self {
            title: None,
            description: None,
            tags: Vec::new(),
            people: Vec::new(),
            companies: Vec::new(),
        }
    }
}

/// LLM service for analyzing markdown files.
pub struct LlmService {
    /// Service configuration.
    config: LlmConfig,

    /// Whether the model is loaded and ready.
    ready: bool,
}

impl LlmService {
    /// Create a new LLM service with the given configuration.
    pub fn new(config: LlmConfig) -> Self {
        Self {
            config,
            ready: false,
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

    /// Initialize the LLM model.
    ///
    /// In mock mode, this is a no-op and returns immediately.
    pub async fn initialize(&mut self) -> Result<()> {
        if self.config.mock_mode {
            self.ready = true;
            return Ok(());
        }

        // TODO: Real LLM initialization with mistral.rs
        // For now, we'll use mock mode only
        Err(AppError::LlmModelLoad(
            "Real LLM not yet implemented. Use mock mode.".to_string(),
        ))
    }

    /// Analyze a markdown file and generate metadata suggestions.
    pub async fn analyze(&self, file: &MarkdownFile) -> Result<Vec<Suggestion>> {
        if self.config.mock_mode {
            return Ok(self.generate_mock_suggestions(file));
        }

        // TODO: Real LLM inference
        Err(AppError::LlmInference(
            "Real LLM not yet implemented. Use mock mode.".to_string(),
        ))
    }

    /// Analyze with streaming response (tokens sent via channel).
    pub async fn analyze_streaming(
        &self,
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

        // TODO: Real streaming inference
        Err(AppError::LlmInference(
            "Real LLM not yet implemented. Use mock mode.".to_string(),
        ))
    }

    /// Generate mock suggestions based on file content.
    fn generate_mock_suggestions(&self, file: &MarkdownFile) -> Vec<Suggestion> {
        let mut suggestions = Vec::new();
        let mut id = 0;

        // Check for empty body - limited suggestions possible
        if file.body.trim().is_empty() {
            // With no body content, we can only suggest based on filename
            if !file.frontmatter.has_title() {
                if let Some(title) = self.extract_title_from_filename(file) {
                    suggestions.push(Suggestion::new(
                        SuggestionId::new(id),
                        SuggestionField::Title,
                        None,
                        SuggestionValue::single(title),
                    ));
                }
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
        let stem = filename.strip_suffix(".md").or_else(|| filename.strip_suffix(".markdown")).unwrap_or(filename);

        // Convert hyphens/underscores to spaces and title case
        let title: String = stem
            .replace('-', " ")
            .replace('_', " ")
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

        if title.is_empty() {
            None
        } else {
            Some(title)
        }
    }

    /// Extract a title from the markdown body.
    fn extract_title_from_body(&self, body: &str) -> Option<String> {
        // Look for first H1 heading
        for line in body.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("# ") {
                return Some(trimmed[2..].trim().to_string());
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
                    let name = word.trim_start_matches('@').trim_matches(|c: char| !c.is_alphanumeric());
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
        if trimmed.starts_with("```json") {
            if let Some(end) = trimmed.rfind("```") {
                let start = "```json".len();
                if end > start {
                    return trimmed[start..end].trim().to_string();
                }
            }
        }

        // Check for generic code block
        if trimmed.starts_with("```") {
            if let Some(end) = trimmed[3..].find("```") {
                return trimmed[3..3 + end].trim().to_string();
            }
        }

        // Try to find JSON object boundaries
        if let Some(start) = trimmed.find('{') {
            if let Some(end) = trimmed.rfind('}') {
                if end > start {
                    return trimmed[start..=end].to_string();
                }
            }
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
        if let Some(ref title) = response.title {
            if !title.is_empty() {
                let current = frontmatter.title.as_ref().map(|t| SuggestionValue::single(t.clone()));
                suggestions.push(Suggestion::new(
                    SuggestionId::new(id),
                    SuggestionField::Title,
                    current,
                    SuggestionValue::single(title.clone()),
                ));
                id += 1;
            }
        }

        // Description suggestion
        if let Some(ref desc) = response.description {
            if !desc.is_empty() {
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
- Tags: lowercase, hyphenated, relevant to content (max 10)
- People: Full names mentioned in the content
- Companies: Organization, project, or product names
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

        serde_json::from_str(&json_str)
            .map_err(|e| AppError::LlmInference(format!("Failed to parse location response: {}", e)))
    }

    /// Analyze a file for location suggestions (mock implementation).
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
                if name_lower.contains("meeting") && !file.path.to_string_lossy().contains("meetings") {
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

        // Real LLM implementation would go here
        Err(AppError::LlmInference(
            "Real LLM not yet implemented. Use mock mode.".to_string(),
        ))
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
        assert!(config.mock_mode);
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
        let service = LlmService::mock();
        let file = create_test_file(
            "# Meeting Notes\n\nDiscussed the project with @alice and @bob.",
            Frontmatter::default(),
        );

        let suggestions = service.analyze(&file).await.unwrap();
        assert!(!suggestions.is_empty());

        // Should have title suggestion
        assert!(suggestions
            .iter()
            .any(|s| s.field == SuggestionField::Title));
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
        assert!(suggestions
            .iter()
            .any(|s| s.field == SuggestionField::Title));
        assert!(suggestions
            .iter()
            .any(|s| s.field == SuggestionField::Description));
        assert!(suggestions
            .iter()
            .any(|s| s.field == SuggestionField::Tags));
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
        assert_eq!(response.suggested_path, Some("meetings/q4-planning.md".to_string()));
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

        let suggestion = service.analyze_location(&file, folder_tree, &root).await.unwrap();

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

        let suggestion = service.analyze_location(&file, folder_tree, &root).await.unwrap();

        // Should not suggest moving regular files
        assert!(suggestion.is_none());
    }
}
