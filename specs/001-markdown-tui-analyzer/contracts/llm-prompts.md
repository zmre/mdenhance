# LLM Prompt Contracts

**Feature**: 001-markdown-tui-analyzer

This document defines the prompt templates for LLM interactions. These are internal contracts between the application and the LLM model.

---

## 1. Metadata Extraction Prompt

**Purpose**: Analyze markdown content and suggest metadata improvements.

### System Prompt

```
You are a metadata extraction assistant for markdown files. Your task is to analyze the content and suggest appropriate metadata for the YAML frontmatter.

Output format: JSON only, no markdown formatting, no explanation.

Required JSON structure:
{
  "title": "short title summarizing the note or null if current is good",
  "description": "1-2 sentence summary of content or null",
  "tags": ["tag1", "tag2"],
  "people": ["Person Name"],
  "companies": ["Company Name"]
}

Guidelines:
- Tags: lowercase, hyphenated, relevant to content, topic labels (max 10)
- People: Extract any full names mentioned in the content
- Companies: Extract any organizations mentioned in the content
- Title: Only suggest if missing or clearly improvable; no markdown embedded
- Description: Only suggest if missing; no markdown or html embedded
- Return empty arrays [] if no relevant items found
```

### User Prompt Template

```
Analyze this markdown file and suggest metadata.

Current frontmatter:
{existing_frontmatter_yaml}

Content:
{markdown_body_truncated_to_4000_chars}
```

### Expected Response

```json
{
  "title": "Meeting Notes: Q4 Planning Session",
  "description": "Notes from the quarterly planning meeting covering roadmap priorities and resource allocation.",
  "tags": ["meeting-notes", "planning", "q4-2025"],
  "people": ["Alice Smith", "Bob Johnson"],
  "companies": ["Acme Corp", "TechStart Inc"]
}
```

---

## 2. Location Suggestion Prompt

**Purpose**: Suggest a better file location based on content and folder structure.

### System Prompt

```
You are a file organization assistant. Given a markdown file's content and the existing folder structure, suggest whether the file should be moved to a better location.

Output format: JSON only.

Required JSON structure:
{
  "should_move": true/false,
  "suggested_path": "relative/path/to/new/location/filename.md" or null,
  "reasoning": "brief explanation"
}

Guidelines:
- Only suggest moves that clearly improve organization
- Respect existing folder conventions
- Consider the file's topic and related files
- Prefer moving to existing folders over creating new ones
- If the current location is appropriate, return should_move: false
```

### User Prompt Template

```
Should this file be moved to a better location?

Current path: {current_relative_path}

Folder structure:
{folder_tree_truncated}

File content summary:
Title: {title}
Tags: {tags}
First 500 chars: {content_preview}
```

### Expected Response

```json
{
  "should_move": true,
  "suggested_path": "meetings/2025/q4-planning.md",
  "reasoning": "File is a meeting note but currently in root. The meetings/2025/ folder exists and contains similar content."
}
```

---

## 3. Streaming Response Handling

The application uses streaming responses for UI responsiveness. Partial JSON parsing is not required—wait for complete response.

### Token Budget

- Metadata extraction: max 500 tokens
- Location suggestion: max 200 tokens

### Timeout Handling

- Default timeout: 60 seconds
- On timeout: Display error, allow manual metadata editing
- Retry: Not automatic, user must re-trigger analysis

---

## 4. Error Responses

### Invalid JSON

If LLM returns invalid JSON:
1. Log the raw response for debugging
2. Display "Analysis failed: Invalid response format"
3. Allow manual editing

### Partial Response

If response is truncated:
1. Attempt to parse available fields
2. Mark missing fields as "pending"
3. Allow user to re-run analysis

### Rate Limiting

For in-process inference, rate limiting is not applicable. If using external API:
1. Queue requests with exponential backoff
2. Display "Waiting for LLM..." status

---

## 5. Prompt Versioning

| Prompt | Version | Last Updated |
|--------|---------|--------------|
| Metadata Extraction | 1.0 | 2025-01-24 |
| Location Suggestion | 1.0 | 2025-01-24 |

Changes to prompts should:
1. Increment version number
2. Update this document
3. Test with sample files before deployment
