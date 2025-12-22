use crate::errors::{Result, UnicodeControlError};
use regex::Regex;
use std::fs;
use std::path::Path;

/// Configuration loaded from a file
#[derive(Debug, Clone, Default)]
pub struct Config {
    pub scan_exclude: Vec<String>,
    pub scan_exclude_mime: Vec<String>,
}

impl Config {
    /// Load configuration from a Python-style config file
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path = path.as_ref();
        let content = fs::read_to_string(path).map_err(|e| UnicodeControlError::Config {
            message: format!("Failed to read config file {}: {}", path.display(), e),
        })?;

        Self::parse(&content)
    }

    /// Parse configuration content
    fn parse(content: &str) -> Result<Self> {
        let mut config = Config::default();
        let mut current_array: Option<String> = None;

        for line in content.lines() {
            let line = line.trim();

            // Skip empty lines and comments
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            // Detect array declarations
            if line.starts_with("scan_exclude = [") || line == "scan_exclude = [" {
                current_array = Some("scan_exclude".to_string());
                // Check if array is on one line
                if let Some(patterns) = Self::parse_inline_array(line) {
                    config.scan_exclude.extend(patterns);
                    current_array = None;
                }
                continue;
            }

            if line.starts_with("scan_exclude_mime = [") || line == "scan_exclude_mime = [" {
                current_array = Some("scan_exclude_mime".to_string());
                // Check if array is on one line
                if let Some(patterns) = Self::parse_inline_array(line) {
                    config.scan_exclude_mime.extend(patterns);
                    current_array = None;
                }
                continue;
            }

            // End of array
            if line == "]" || line.ends_with(']') {
                current_array = None;
                continue;
            }

            // Parse array elements
            if let Some(ref array_name) = current_array {
                if let Some(pattern) = Self::parse_pattern_line(line) {
                    match array_name.as_str() {
                        "scan_exclude" => config.scan_exclude.push(pattern),
                        "scan_exclude_mime" => config.scan_exclude_mime.push(pattern),
                        _ => {}
                    }
                }
            }
        }

        Ok(config)
    }

    /// Parse a pattern line like: r'/test/', or r'\\.txt$',
    fn parse_pattern_line(line: &str) -> Option<String> {
        // Strip inline comments first
        let line = if let Some(comment_pos) = line.find('#') {
            &line[..comment_pos]
        } else {
            line
        };
        let line = line.trim().trim_end_matches(',');

        // Handle raw string patterns: r'...' or r"..."
        if let Some(stripped) = line.strip_prefix("r'") {
            if let Some(pattern) = stripped.strip_suffix('\'') {
                return Some(pattern.to_string());
            }
        }

        if let Some(stripped) = line.strip_prefix("r\"") {
            if let Some(pattern) = stripped.strip_suffix('"') {
                return Some(pattern.to_string());
            }
        }

        // Handle regular string patterns: '...' or "..."
        if let Some(stripped) = line.strip_prefix('\'') {
            if let Some(pattern) = stripped.strip_suffix('\'') {
                return Some(pattern.to_string());
            }
        }

        if let Some(stripped) = line.strip_prefix('"') {
            if let Some(pattern) = stripped.strip_suffix('"') {
                return Some(pattern.to_string());
            }
        }

        None
    }

    /// Parse inline array like: scan_exclude = [r'pattern1', r'pattern2']
    fn parse_inline_array(line: &str) -> Option<Vec<String>> {
        // Find content between [ and ]
        let start = line.find('[')?;
        let end = line.rfind(']')?;
        let content = &line[start + 1..end];

        if content.trim().is_empty() {
            return Some(Vec::new());
        }

        let mut patterns = Vec::new();
        // Split by comma and parse each pattern
        for part in content.split(',') {
            if let Some(pattern) = Self::parse_pattern_line(part) {
                patterns.push(pattern);
            }
        }

        Some(patterns)
    }

    /// Validate that all patterns are valid regexes
    pub fn validate(&self) -> Result<()> {
        for pattern in &self.scan_exclude {
            Regex::new(pattern).map_err(|e| UnicodeControlError::Config {
                message: format!("Invalid scan_exclude pattern '{}': {}", pattern, e),
            })?;
        }

        for pattern in &self.scan_exclude_mime {
            Regex::new(pattern).map_err(|e| UnicodeControlError::Config {
                message: format!("Invalid scan_exclude_mime pattern '{}': {}", pattern, e),
            })?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_pattern_line() {
        assert_eq!(
            Config::parse_pattern_line(r"r'\\.tmp$',"),
            Some(r"\\.tmp$".to_string())
        );
        assert_eq!(
            Config::parse_pattern_line(r#"r"/temp/","#),
            Some(r"/temp/".to_string())
        );
        assert_eq!(
            Config::parse_pattern_line(r"r'\\.backup$'"),
            Some(r"\\.backup$".to_string())
        );
    }

    #[test]
    fn test_parse_simple_config() {
        let config_content = r#"
# Sample configuration
scan_exclude = [
    r'\\.tmp$',
    r'/temp/',
]

scan_exclude_mime = [
    r'text/x-shellscript$',
]
"#;

        let config = Config::parse(config_content).unwrap();
        assert_eq!(config.scan_exclude.len(), 2);
        assert_eq!(config.scan_exclude[0], r"\\.tmp$");
        assert_eq!(config.scan_exclude[1], r"/temp/");
        assert_eq!(config.scan_exclude_mime.len(), 1);
        assert_eq!(config.scan_exclude_mime[0], r"text/x-shellscript$");
    }

    #[test]
    fn test_parse_inline_array() {
        let config_content = r#"scan_exclude = [r'\\.tmp$', r'/temp/']"#;
        let config = Config::parse(config_content).unwrap();
        assert_eq!(config.scan_exclude.len(), 2);
    }

    #[test]
    fn test_parse_with_comments() {
        let config_content = r#"
scan_exclude = [
    r'\\.tmp$',          # Exclude .tmp files
    r'/temp/',          # Exclude temp directories
]
"#;

        let config = Config::parse(config_content).unwrap();
        assert_eq!(config.scan_exclude.len(), 2);
    }

    #[test]
    fn test_validate_good_patterns() {
        let config = Config {
            scan_exclude: vec![r"\\.txt$".to_string(), r"/test/".to_string()],
            scan_exclude_mime: vec![r"text/plain$".to_string()],
        };
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validate_bad_patterns() {
        let config = Config {
            scan_exclude: vec![r"[invalid".to_string()],
            scan_exclude_mime: vec![],
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_parse_empty_config() {
        let config_content = r#"
# Just comments
# Nothing else
"#;

        let config = Config::parse(config_content).unwrap();
        assert_eq!(config.scan_exclude.len(), 0);
        assert_eq!(config.scan_exclude_mime.len(), 0);
    }

    #[test]
    fn test_parse_pattern_line_with_double_quotes() {
        assert_eq!(
            Config::parse_pattern_line(r#""pattern","#),
            Some(r"pattern".to_string())
        );
        assert_eq!(
            Config::parse_pattern_line(r#""pattern""#),
            Some(r"pattern".to_string())
        );
    }

    #[test]
    fn test_parse_pattern_line_with_single_quotes() {
        assert_eq!(
            Config::parse_pattern_line(r"'pattern',"),
            Some(r"pattern".to_string())
        );
    }

    #[test]
    fn test_parse_pattern_line_invalid() {
        assert_eq!(Config::parse_pattern_line("invalid"), None);
        assert_eq!(Config::parse_pattern_line("r'unclosed"), None);
        assert_eq!(Config::parse_pattern_line("unclosed'"), None);
    }

    #[test]
    fn test_parse_inline_array_empty() {
        let config_content = r#"scan_exclude = []"#;
        let config = Config::parse(config_content).unwrap();
        assert_eq!(config.scan_exclude.len(), 0);
    }

    #[test]
    fn test_parse_multiline_array_with_trailing_bracket() {
        let config_content = r#"
scan_exclude = [
    r'\\.tmp$',
]
"#;
        let config = Config::parse(config_content).unwrap();
        assert_eq!(config.scan_exclude.len(), 1);
    }

    #[test]
    fn test_parse_mixed_quote_styles() {
        let config_content = r#"
scan_exclude = [
    r'\\.tmp$',
    r"/temp/",
    'plain',
    "double",
]
"#;
        let config = Config::parse(config_content).unwrap();
        assert_eq!(config.scan_exclude.len(), 4);
    }

    #[test]
    fn test_validate_bad_mime_patterns() {
        let config = Config {
            scan_exclude: vec![],
            scan_exclude_mime: vec![r"[invalid".to_string()],
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_from_file_nonexistent() {
        let result = Config::from_file("/nonexistent/config.conf");
        assert!(result.is_err());
    }

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.scan_exclude.len(), 0);
        assert_eq!(config.scan_exclude_mime.len(), 0);
    }
}
