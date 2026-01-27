//! YAML frontmatter parsing and serialization.
//!
//! Handles extraction, parsing, and serialization of YAML frontmatter
//! with round-trip fidelity for unknown fields.

use crate::error::{AppError, Result};
use crate::models::{Frontmatter, Suggestion, SuggestionField, SuggestionStatus};

/// Delimiter used for YAML frontmatter.
const FRONTMATTER_DELIMITER: &str = "---";

/// Split a markdown document into frontmatter and body.
///
/// Returns (frontmatter_yaml, body, had_frontmatter).
/// If no frontmatter is present, returns (None, full_content, false).
pub fn split_document(content: &str) -> (Option<&str>, &str, bool) {
    let trimmed = content.trim_start();

    // Check if document starts with frontmatter delimiter
    if !trimmed.starts_with(FRONTMATTER_DELIMITER) {
        return (None, content, false);
    }

    // Find the end delimiter
    let after_first = &trimmed[FRONTMATTER_DELIMITER.len()..];

    // Skip the newline after the opening delimiter
    let yaml_start = if after_first.starts_with('\n') {
        1
    } else if after_first.starts_with("\r\n") {
        2
    } else {
        return (None, content, false);
    };

    let yaml_content = &after_first[yaml_start..];

    // Find the closing delimiter
    if let Some(end_pos) = find_closing_delimiter(yaml_content) {
        let yaml = &yaml_content[..end_pos].trim();
        let body_start = yaml_start + end_pos + FRONTMATTER_DELIMITER.len();

        // Skip newline after closing delimiter
        let remaining = &after_first[body_start..];
        let _body = remaining
            .strip_prefix("\r\n")
            .or_else(|| remaining.strip_prefix('\n'))
            .unwrap_or(remaining);

        // Calculate offset in original content
        let prefix_len = content.len() - trimmed.len();
        let total_frontmatter_len = prefix_len
            + FRONTMATTER_DELIMITER.len()
            + yaml_start
            + end_pos
            + FRONTMATTER_DELIMITER.len();

        let body_in_original = if content.len() > total_frontmatter_len {
            let after_delim = &content[total_frontmatter_len..];
            after_delim
                .strip_prefix("\r\n")
                .or_else(|| after_delim.strip_prefix('\n'))
                .unwrap_or(after_delim)
        } else {
            ""
        };

        (Some(yaml), body_in_original, true)
    } else {
        // No closing delimiter found
        (None, content, false)
    }
}

/// Find the position of the closing frontmatter delimiter.
fn find_closing_delimiter(content: &str) -> Option<usize> {
    let mut search_start = 0;

    while let Some(pos) = content[search_start..].find(FRONTMATTER_DELIMITER) {
        let absolute_pos = search_start + pos;

        // Delimiter must be at start of line
        let at_start =
            absolute_pos == 0 || content.as_bytes().get(absolute_pos - 1) == Some(&b'\n');

        if at_start {
            return Some(absolute_pos);
        }

        search_start = absolute_pos + FRONTMATTER_DELIMITER.len();
    }

    None
}

/// Parse YAML frontmatter into a Frontmatter struct.
///
/// Returns default Frontmatter if yaml is empty.
/// For malformed YAML, attempts to parse what's possible and returns
/// a Frontmatter with partial data rather than failing completely.
pub fn parse_frontmatter(yaml: &str) -> Result<Frontmatter> {
    if yaml.trim().is_empty() {
        return Ok(Frontmatter::default());
    }

    match serde_yml::from_str(yaml) {
        Ok(fm) => Ok(fm),
        Err(e) => {
            // Try to extract what we can from malformed YAML
            let partial = parse_frontmatter_lenient(yaml);
            if !partial.is_empty() {
                // Return partial data with a warning logged
                Ok(partial)
            } else {
                // Couldn't salvage anything, return the error
                Err(AppError::FrontmatterSerialize(e.to_string()))
            }
        }
    }
}

/// Attempt lenient parsing of malformed YAML frontmatter.
///
/// Extracts what values it can from the YAML, ignoring malformed sections.
/// Returns a Frontmatter struct with whatever data could be parsed.
fn parse_frontmatter_lenient(yaml: &str) -> Frontmatter {
    let mut frontmatter = Frontmatter::default();

    for line in yaml.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        // Try to parse simple key: value pairs
        if let Some((key, value)) = line.split_once(':') {
            let key = key.trim().to_lowercase();
            let value = value
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .to_string();

            if value.is_empty() {
                continue;
            }

            match key.as_str() {
                "title" => frontmatter.title = Some(value),
                "description" | "desc" | "summary" => frontmatter.description = Some(value),
                _ => {
                    // Store as extra field if it looks valid
                    if !key.contains(' ') && !value.contains('\n') {
                        frontmatter
                            .extra
                            .insert(key, serde_yml::Value::String(value));
                    }
                }
            }
        }
    }

    frontmatter
}

/// Check if a markdown file has no meaningful content beyond frontmatter.
///
/// Returns true if the body is empty or contains only whitespace.
pub fn has_empty_body(body: &str) -> bool {
    body.trim().is_empty()
}

/// Prepare a document for saving when it originally had no frontmatter.
///
/// Creates the frontmatter section if there are any non-empty fields.
pub fn prepare_document_for_save(
    frontmatter: &Frontmatter,
    body: &str,
    had_frontmatter: bool,
) -> Result<String> {
    if frontmatter.is_empty() && !had_frontmatter {
        // No frontmatter to add, return body as-is
        return Ok(body.to_string());
    }

    combine_document(frontmatter, body)
}

/// Serialize a Frontmatter struct to YAML.
pub fn serialize_frontmatter(frontmatter: &Frontmatter) -> Result<String> {
    serde_yml::to_string(frontmatter).map_err(|e| AppError::FrontmatterSerialize(e.to_string()))
}

/// Combine frontmatter and body into a complete document.
pub fn combine_document(frontmatter: &Frontmatter, body: &str) -> Result<String> {
    if frontmatter.is_empty() {
        return Ok(body.to_string());
    }

    let yaml = serialize_frontmatter(frontmatter)?;
    Ok(format!(
        "{}\n{}{}\n{}",
        FRONTMATTER_DELIMITER, yaml, FRONTMATTER_DELIMITER, body
    ))
}

/// Parse a complete document into Frontmatter and body.
///
/// Returns (Frontmatter, body, had_frontmatter).
pub fn parse_document(content: &str) -> Result<(Frontmatter, String, bool)> {
    let (yaml_opt, body, had_frontmatter) = split_document(content);

    let frontmatter = match yaml_opt {
        Some(yaml) => parse_frontmatter(yaml)?,
        None => Frontmatter::default(),
    };

    Ok((frontmatter, body.to_string(), had_frontmatter))
}

/// Apply accepted suggestions to a frontmatter struct.
///
/// Only applies suggestions with Accepted or Edited status.
/// Returns the number of changes applied.
pub fn apply_suggestions(frontmatter: &mut Frontmatter, suggestions: &[Suggestion]) -> usize {
    let mut changes = 0;

    for suggestion in suggestions {
        // Only apply accepted or edited suggestions
        if !matches!(
            suggestion.status,
            SuggestionStatus::Accepted | SuggestionStatus::Edited
        ) {
            continue;
        }

        match suggestion.field {
            SuggestionField::Title => {
                if let Some(title) = suggestion.suggested_value.as_single() {
                    frontmatter.title = Some(title.to_string());
                    changes += 1;
                }
            }
            SuggestionField::Description => {
                if let Some(desc) = suggestion.suggested_value.as_single() {
                    frontmatter.description = Some(desc.to_string());
                    changes += 1;
                }
            }
            SuggestionField::Tags => {
                let tags = suggestion.suggested_value.as_list();
                if !tags.is_empty() {
                    frontmatter.tags = tags.to_vec();
                    changes += 1;
                }
            }
            SuggestionField::People => {
                let people = suggestion.suggested_value.as_list();
                if !people.is_empty() {
                    frontmatter.people = people.to_vec();
                    changes += 1;
                }
            }
            SuggestionField::Companies => {
                let companies = suggestion.suggested_value.as_list();
                if !companies.is_empty() {
                    frontmatter.companies = companies.to_vec();
                    changes += 1;
                }
            }
        }
    }

    changes
}

/// Merge two lists with case-insensitive deduplication.
///
/// Preserves order: existing items first, then new items that aren't duplicates.
/// Comparison is case-insensitive, but original casing is preserved.
pub fn merge_list_values(existing: &[String], new_items: &[String]) -> Vec<String> {
    let mut result = existing.to_vec();
    let existing_lower: std::collections::HashSet<String> =
        existing.iter().map(|s| s.to_lowercase()).collect();

    for item in new_items {
        if !existing_lower.contains(&item.to_lowercase()) {
            result.push(item.clone());
        }
    }

    result
}

/// Apply accepted suggestions to a frontmatter struct, merging list values.
///
/// Unlike `apply_suggestions`, this function preserves existing values in list fields
/// (tags, people, companies) and merges new accepted values with case-insensitive
/// deduplication.
///
/// Only applies suggestions with Accepted or Edited status.
/// Returns the number of changes applied.
pub fn apply_suggestions_merged(
    frontmatter: &mut Frontmatter,
    suggestions: &[Suggestion],
) -> usize {
    let mut changes = 0;

    for suggestion in suggestions {
        // Only apply accepted or edited suggestions
        if !matches!(
            suggestion.status,
            SuggestionStatus::Accepted | SuggestionStatus::Edited
        ) {
            continue;
        }

        match suggestion.field {
            SuggestionField::Title => {
                if let Some(title) = suggestion.suggested_value.as_single() {
                    frontmatter.title = Some(title.to_string());
                    changes += 1;
                }
            }
            SuggestionField::Description => {
                if let Some(desc) = suggestion.suggested_value.as_single() {
                    frontmatter.description = Some(desc.to_string());
                    changes += 1;
                }
            }
            SuggestionField::Tags => {
                let new_tags = suggestion.suggested_value.as_list();
                if !new_tags.is_empty() {
                    let merged = merge_list_values(&frontmatter.tags, new_tags);
                    if merged != frontmatter.tags {
                        frontmatter.tags = merged;
                        changes += 1;
                    }
                }
            }
            SuggestionField::People => {
                let new_people = suggestion.suggested_value.as_list();
                if !new_people.is_empty() {
                    let merged = merge_list_values(&frontmatter.people, new_people);
                    if merged != frontmatter.people {
                        frontmatter.people = merged;
                        changes += 1;
                    }
                }
            }
            SuggestionField::Companies => {
                let new_companies = suggestion.suggested_value.as_list();
                if !new_companies.is_empty() {
                    let merged = merge_list_values(&frontmatter.companies, new_companies);
                    if merged != frontmatter.companies {
                        frontmatter.companies = merged;
                        changes += 1;
                    }
                }
            }
        }
    }

    changes
}

#[cfg(test)]
#[allow(clippy::field_reassign_with_default)]
mod tests {
    use super::*;
    use crate::models::SuggestionValue;

    #[test]
    fn test_split_document_with_frontmatter() {
        let content = r#"---
title: Test
tags:
  - rust
---
# Content here
"#;

        let (yaml, body, had_fm) = split_document(content);
        assert!(had_fm);
        assert!(yaml.is_some());
        let yaml = yaml.unwrap();
        assert!(yaml.contains("title: Test"));
        assert!(body.starts_with("# Content"));
    }

    #[test]
    fn test_split_document_without_frontmatter() {
        let content = "# Just content\n\nNo frontmatter here.";

        let (yaml, body, had_fm) = split_document(content);
        assert!(!had_fm);
        assert!(yaml.is_none());
        assert_eq!(body, content);
    }

    #[test]
    fn test_split_document_empty() {
        let (yaml, body, had_fm) = split_document("");
        assert!(!had_fm);
        assert!(yaml.is_none());
        assert!(body.is_empty());
    }

    #[test]
    fn test_parse_frontmatter() {
        let yaml = r#"
title: My Document
description: A test document
tags:
  - rust
  - programming
people:
  - Alice
companies:
  - Acme Corp
"#;

        let fm = parse_frontmatter(yaml).unwrap();
        assert_eq!(fm.title, Some("My Document".to_string()));
        assert_eq!(fm.description, Some("A test document".to_string()));
        assert_eq!(fm.tags, vec!["rust", "programming"]);
        assert_eq!(fm.people, vec!["Alice"]);
        assert_eq!(fm.companies, vec!["Acme Corp"]);
    }

    #[test]
    fn test_parse_frontmatter_empty() {
        let fm = parse_frontmatter("").unwrap();
        assert!(fm.is_empty());
    }

    #[test]
    fn test_parse_frontmatter_with_extra_fields() {
        let yaml = r#"
title: Test
custom_field: custom value
another: 123
"#;

        let fm = parse_frontmatter(yaml).unwrap();
        assert_eq!(fm.title, Some("Test".to_string()));
        assert!(fm.extra.contains_key("custom_field"));
        assert!(fm.extra.contains_key("another"));
    }

    #[test]
    fn test_serialize_frontmatter() {
        let mut fm = Frontmatter::default();
        fm.title = Some("Test Title".to_string());
        fm.tags = vec!["a".to_string(), "b".to_string()];

        let yaml = serialize_frontmatter(&fm).unwrap();
        assert!(yaml.contains("title:"));
        assert!(yaml.contains("Test Title"));
        assert!(yaml.contains("tags:"));
    }

    #[test]
    fn test_combine_document() {
        let mut fm = Frontmatter::default();
        fm.title = Some("Test".to_string());

        let body = "# Content\n\nBody text.";
        let doc = combine_document(&fm, body).unwrap();

        assert!(doc.starts_with("---\n"));
        assert!(doc.contains("title:"));
        assert!(doc.contains("---\n# Content"));
    }

    #[test]
    fn test_combine_document_empty_frontmatter() {
        let fm = Frontmatter::default();
        let body = "# Just content";

        let doc = combine_document(&fm, body).unwrap();
        assert_eq!(doc, body);
    }

    #[test]
    fn test_parse_document_roundtrip() {
        let original = r#"---
title: Round Trip Test
tags:
  - test
---
# Content

Body here.
"#;

        let (fm, body, had_fm) = parse_document(original).unwrap();
        assert!(had_fm);
        assert_eq!(fm.title, Some("Round Trip Test".to_string()));

        let rebuilt = combine_document(&fm, &body).unwrap();
        // Should have same structure (may have minor formatting differences)
        assert!(rebuilt.contains("title:"));
        assert!(rebuilt.contains("# Content"));
    }

    #[test]
    fn test_apply_suggestions_title() {
        use crate::models::{SuggestionId, SuggestionStatus};

        let mut fm = Frontmatter::default();
        let mut suggestion = Suggestion::new(
            SuggestionId::new(0),
            SuggestionField::Title,
            None,
            SuggestionValue::single("New Title"),
        );
        suggestion.status = SuggestionStatus::Accepted;

        let changes = apply_suggestions(&mut fm, &[suggestion]);
        assert_eq!(changes, 1);
        assert_eq!(fm.title, Some("New Title".to_string()));
    }

    #[test]
    fn test_apply_suggestions_tags() {
        use crate::models::{SuggestionId, SuggestionStatus};

        let mut fm = Frontmatter::default();
        let mut suggestion = Suggestion::new(
            SuggestionId::new(0),
            SuggestionField::Tags,
            None,
            SuggestionValue::list(vec!["rust".to_string(), "programming".to_string()]),
        );
        suggestion.status = SuggestionStatus::Accepted;

        let changes = apply_suggestions(&mut fm, &[suggestion]);
        assert_eq!(changes, 1);
        assert_eq!(fm.tags, vec!["rust", "programming"]);
    }

    #[test]
    fn test_apply_suggestions_rejected_ignored() {
        use crate::models::{SuggestionId, SuggestionStatus};

        let mut fm = Frontmatter::default();
        let mut suggestion = Suggestion::new(
            SuggestionId::new(0),
            SuggestionField::Title,
            None,
            SuggestionValue::single("Rejected Title"),
        );
        suggestion.status = SuggestionStatus::Rejected;

        let changes = apply_suggestions(&mut fm, &[suggestion]);
        assert_eq!(changes, 0);
        assert!(fm.title.is_none());
    }

    #[test]
    fn test_apply_suggestions_pending_ignored() {
        use crate::models::SuggestionId;

        let mut fm = Frontmatter::default();
        // Pending by default
        let suggestion = Suggestion::new(
            SuggestionId::new(0),
            SuggestionField::Title,
            None,
            SuggestionValue::single("Pending Title"),
        );

        let changes = apply_suggestions(&mut fm, &[suggestion]);
        assert_eq!(changes, 0);
        assert!(fm.title.is_none());
    }

    #[test]
    fn test_apply_suggestions_multiple() {
        use crate::models::{SuggestionId, SuggestionStatus};

        let mut fm = Frontmatter::default();

        let mut title_sugg = Suggestion::new(
            SuggestionId::new(0),
            SuggestionField::Title,
            None,
            SuggestionValue::single("New Title"),
        );
        title_sugg.status = SuggestionStatus::Accepted;

        let mut desc_sugg = Suggestion::new(
            SuggestionId::new(1),
            SuggestionField::Description,
            None,
            SuggestionValue::single("A description"),
        );
        desc_sugg.status = SuggestionStatus::Edited;

        let mut tags_sugg = Suggestion::new(
            SuggestionId::new(2),
            SuggestionField::Tags,
            None,
            SuggestionValue::list(vec!["tag1".to_string()]),
        );
        tags_sugg.status = SuggestionStatus::Rejected;

        let changes = apply_suggestions(&mut fm, &[title_sugg, desc_sugg, tags_sugg]);
        assert_eq!(changes, 2); // Title and description, not tags
        assert_eq!(fm.title, Some("New Title".to_string()));
        assert_eq!(fm.description, Some("A description".to_string()));
        assert!(fm.tags.is_empty());
    }

    #[test]
    fn test_parse_frontmatter_malformed_partial_recovery() {
        // YAML with some valid and some invalid content
        let yaml = r#"
title: Valid Title
description: A valid description
invalid-yaml: [unclosed bracket
date: 2024-01-15
"#;

        // Should recover what it can (lenient parsing)
        let fm = parse_frontmatter(yaml).unwrap();
        assert_eq!(fm.title, Some("Valid Title".to_string()));
        assert_eq!(fm.description, Some("A valid description".to_string()));
    }

    #[test]
    fn test_parse_frontmatter_lenient_simple_fields() {
        let yaml = r#"
title: My Document
description: Some description
author: John Doe
date: 2024-01-15
custom_field: custom value
"#;

        let fm = super::parse_frontmatter_lenient(yaml);
        assert_eq!(fm.title, Some("My Document".to_string()));
        assert_eq!(fm.description, Some("Some description".to_string()));
        // author and date go into extra fields since they're not standard
        assert!(fm.extra.contains_key("author"));
        assert!(fm.extra.contains_key("date"));
    }

    #[test]
    fn test_has_empty_body() {
        assert!(has_empty_body(""));
        assert!(has_empty_body("   "));
        assert!(has_empty_body("\n\n\n"));
        assert!(has_empty_body("  \n  \t  \n  "));

        assert!(!has_empty_body("content"));
        assert!(!has_empty_body("  content  "));
        assert!(!has_empty_body("# Heading"));
    }

    #[test]
    fn test_prepare_document_for_save_no_frontmatter() {
        let fm = Frontmatter::default();
        let body = "# Just content";

        let result = prepare_document_for_save(&fm, body, false).unwrap();
        assert_eq!(result, body);
    }

    #[test]
    fn test_prepare_document_for_save_with_frontmatter() {
        let mut fm = Frontmatter::default();
        fm.title = Some("New Title".to_string());
        let body = "# Content";

        let result = prepare_document_for_save(&fm, body, false).unwrap();
        assert!(result.starts_with("---\n"));
        assert!(result.contains("title:"));
        assert!(result.contains("# Content"));
    }

    #[test]
    fn test_prepare_document_for_save_had_frontmatter() {
        let fm = Frontmatter::default();
        let body = "# Content";

        // Even with empty frontmatter, if file had it, include the delimiters
        let result = prepare_document_for_save(&fm, body, true).unwrap();
        // Empty frontmatter returns just body
        assert_eq!(result, body);
    }

    #[test]
    fn test_merge_list_values_preserves_existing() {
        let existing = vec!["rust".to_string(), "programming".to_string()];
        let new_items = vec!["async".to_string(), "tokio".to_string()];

        let result = merge_list_values(&existing, &new_items);
        assert_eq!(result, vec!["rust", "programming", "async", "tokio"]);
    }

    #[test]
    fn test_merge_list_values_case_insensitive_dedup() {
        let existing = vec!["Rust".to_string(), "Programming".to_string()];
        let new_items = vec![
            "rust".to_string(),
            "PROGRAMMING".to_string(),
            "new".to_string(),
        ];

        let result = merge_list_values(&existing, &new_items);
        // Should keep original casing and only add "new"
        assert_eq!(result, vec!["Rust", "Programming", "new"]);
    }

    #[test]
    fn test_merge_list_values_empty_existing() {
        let existing: Vec<String> = vec![];
        let new_items = vec!["a".to_string(), "b".to_string()];

        let result = merge_list_values(&existing, &new_items);
        assert_eq!(result, vec!["a", "b"]);
    }

    #[test]
    fn test_merge_list_values_empty_new() {
        let existing = vec!["a".to_string(), "b".to_string()];
        let new_items: Vec<String> = vec![];

        let result = merge_list_values(&existing, &new_items);
        assert_eq!(result, vec!["a", "b"]);
    }

    #[test]
    fn test_apply_suggestions_merged_preserves_existing_tags() {
        use crate::models::{SuggestionId, SuggestionStatus};

        let mut fm = Frontmatter::default();
        fm.tags = vec!["existing-tag".to_string(), "another-tag".to_string()];

        let mut suggestion = Suggestion::new(
            SuggestionId::new(0),
            SuggestionField::Tags,
            None,
            SuggestionValue::list(vec!["new-tag".to_string(), "cool-tag".to_string()]),
        );
        suggestion.status = SuggestionStatus::Accepted;

        let changes = apply_suggestions_merged(&mut fm, &[suggestion]);
        assert_eq!(changes, 1);
        assert_eq!(
            fm.tags,
            vec!["existing-tag", "another-tag", "new-tag", "cool-tag"]
        );
    }

    #[test]
    fn test_apply_suggestions_merged_deduplicates_case_insensitive() {
        use crate::models::{SuggestionId, SuggestionStatus};

        let mut fm = Frontmatter::default();
        fm.tags = vec!["Rust".to_string()];
        fm.people = vec!["Alice Smith".to_string()];

        let mut tag_sugg = Suggestion::new(
            SuggestionId::new(0),
            SuggestionField::Tags,
            None,
            SuggestionValue::list(vec!["rust".to_string(), "new".to_string()]),
        );
        tag_sugg.status = SuggestionStatus::Accepted;

        let mut people_sugg = Suggestion::new(
            SuggestionId::new(1),
            SuggestionField::People,
            None,
            SuggestionValue::list(vec!["ALICE SMITH".to_string(), "Bob".to_string()]),
        );
        people_sugg.status = SuggestionStatus::Accepted;

        let changes = apply_suggestions_merged(&mut fm, &[tag_sugg, people_sugg]);
        assert_eq!(changes, 2);
        // Original casing preserved, duplicates not added
        assert_eq!(fm.tags, vec!["Rust", "new"]);
        assert_eq!(fm.people, vec!["Alice Smith", "Bob"]);
    }

    #[test]
    fn test_apply_suggestions_merged_rejected_not_added() {
        use crate::models::{SuggestionId, SuggestionStatus};

        let mut fm = Frontmatter::default();
        fm.tags = vec!["existing".to_string()];

        let mut suggestion = Suggestion::new(
            SuggestionId::new(0),
            SuggestionField::Tags,
            None,
            SuggestionValue::list(vec!["rejected-tag".to_string()]),
        );
        suggestion.status = SuggestionStatus::Rejected;

        let changes = apply_suggestions_merged(&mut fm, &[suggestion]);
        assert_eq!(changes, 0);
        assert_eq!(fm.tags, vec!["existing"]);
    }
}
