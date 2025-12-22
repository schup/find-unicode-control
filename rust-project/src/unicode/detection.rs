use std::collections::HashSet;

/// Types of Unicode control characters to detect
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectionMode {
    /// All Unicode FORMAT category characters (default)
    Format,
    /// All non-printable Unicode characters (excluding ASCII control chars)
    All,
    /// Only bidirectional control characters
    Bidi,
}

/// Bidirectional control character codepoints
pub const BIDI_CONTROL_CHARS: [u32; 9] = [
    0x202A, // LEFT-TO-RIGHT EMBEDDING
    0x202B, // RIGHT-TO-LEFT EMBEDDING
    0x202C, // POP DIRECTIONAL FORMATTING
    0x202D, // LEFT-TO-RIGHT OVERRIDE
    0x202E, // RIGHT-TO-LEFT OVERRIDE
    0x2066, // LEFT-TO-RIGHT ISOLATE
    0x2067, // RIGHT-TO-LEFT ISOLATE
    0x2068, // FIRST STRONG ISOLATE
    0x2069, // POP DIRECTIONAL ISOLATE
];

/// Creates a set of disallowed characters based on detection mode
pub fn create_disallowed_set(mode: DetectionMode) -> HashSet<u32> {
    match mode {
        DetectionMode::Format => {
            // All Unicode FORMAT category characters
            (0..=0x10FFFF)
                .filter(|&cp| char::from_u32(cp).map(is_format_character).unwrap_or(false))
                .collect()
        }
        DetectionMode::All => {
            // All non-printable Unicode characters (excluding ASCII control chars)
            (0..=0x10FFFF)
                .filter(|&cp| is_non_print_unicode(cp))
                .collect()
        }
        DetectionMode::Bidi => {
            // Only bidirectional control characters
            BIDI_CONTROL_CHARS.iter().copied().collect()
        }
    }
}

/// Checks if a character is a Unicode format character
pub fn is_format_character(c: char) -> bool {
    use unicode_properties::{GeneralCategory, UnicodeGeneralCategory};
    matches!(c.general_category(), GeneralCategory::Format)
}

/// Checks if a codepoint represents a non-printable Unicode character
/// Excludes ASCII control characters (0-127)
pub fn is_non_print_unicode(codepoint: u32) -> bool {
    if let Some(c) = char::from_u32(codepoint) {
        // Exclude ASCII range
        if codepoint < 128 {
            return false;
        }

        use unicode_properties::{GeneralCategory, UnicodeGeneralCategory};
        matches!(
            c.general_category(),
            GeneralCategory::Control
                | GeneralCategory::Format
                | GeneralCategory::PrivateUse
                | GeneralCategory::Surrogate
                | GeneralCategory::Unassigned
        ) && !matches!(
            c.general_category(),
            GeneralCategory::LineSeparator
                | GeneralCategory::ParagraphSeparator
                | GeneralCategory::SpaceSeparator
        )
    } else {
        false
    }
}

/// Analyzes text and returns found control characters
pub fn analyze_text(text: &str, disallowed: &HashSet<u32>, detailed: bool) -> Vec<FoundCharacter> {
    if detailed {
        analyze_text_detailed(text, disallowed)
    } else {
        analyze_text_simple(text, disallowed)
    }
}

/// Simple analysis: returns unique characters found
fn analyze_text_simple(text: &str, disallowed: &HashSet<u32>) -> Vec<FoundCharacter> {
    let mut found_chars = HashSet::new();

    for c in text.chars() {
        let codepoint = c as u32;
        if disallowed.contains(&codepoint) {
            found_chars.insert(codepoint);
        }
    }

    found_chars
        .into_iter()
        .map(|cp| FoundCharacter {
            codepoint: cp,
            line_number: None,
            column: None,
        })
        .collect()
}

/// Detailed analysis: returns characters with line numbers
fn analyze_text_detailed(text: &str, disallowed: &HashSet<u32>) -> Vec<FoundCharacter> {
    let mut found_chars = Vec::new();

    for (line_num, line) in text.lines().enumerate() {
        for (col, c) in line.chars().enumerate() {
            let codepoint = c as u32;
            if disallowed.contains(&codepoint) {
                found_chars.push(FoundCharacter {
                    codepoint,
                    line_number: Some(line_num + 1),
                    column: Some(col + 1),
                });
            }
        }
    }

    found_chars
}

/// Represents a found control character with optional position information
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FoundCharacter {
    pub codepoint: u32,
    pub line_number: Option<usize>,
    pub column: Option<usize>,
}

impl FoundCharacter {
    /// Formats the codepoint as U+XXXX
    pub fn format_codepoint(&self) -> String {
        format!("U+{:04X}", self.codepoint)
    }

    /// Gets the character if it's valid
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn character(&self) -> Option<char> {
        char::from_u32(self.codepoint)
    }
}

/// Gets the description for a detection mode
pub fn get_mode_description(mode: DetectionMode) -> &'static str {
    match mode {
        DetectionMode::Format => "unicode control characters",
        DetectionMode::All => "disallowed characters",
        DetectionMode::Bidi => "bidirectional control characters",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bidi_control_chars_are_format() {
        for &codepoint in &BIDI_CONTROL_CHARS {
            let c = char::from_u32(codepoint).unwrap();
            assert!(
                is_format_character(c),
                "U+{:04X} should be a format character",
                codepoint
            );
        }
    }

    #[test]
    fn test_create_bidi_disallowed_set() {
        let bidi_set = create_disallowed_set(DetectionMode::Bidi);
        assert_eq!(bidi_set.len(), 9);
        for &codepoint in &BIDI_CONTROL_CHARS {
            assert!(bidi_set.contains(&codepoint));
        }
    }

    #[test]
    fn test_format_detection_includes_bidi() {
        let format_set = create_disallowed_set(DetectionMode::Format);
        for &codepoint in &BIDI_CONTROL_CHARS {
            assert!(
                format_set.contains(&codepoint),
                "Format set should include bidi char U+{:04X}",
                codepoint
            );
        }
    }

    #[test]
    fn test_is_non_print_unicode() {
        // Regular ASCII character should not be flagged
        assert!(!is_non_print_unicode(b'a' as u32));

        // ASCII control character should not be flagged (excluded by design)
        assert!(!is_non_print_unicode(b'\t' as u32));

        // Zero Width Space should be flagged
        assert!(is_non_print_unicode(0x200B));
    }

    #[test]
    fn test_analyze_text_simple() {
        let disallowed = BIDI_CONTROL_CHARS.iter().copied().collect();
        let text = format!("Hello {}World", char::from_u32(0x202A).unwrap());

        let found = analyze_text(&text, &disallowed, false);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].codepoint, 0x202A);
        assert_eq!(found[0].line_number, None);
    }

    #[test]
    fn test_analyze_text_detailed() {
        let disallowed = BIDI_CONTROL_CHARS.iter().copied().collect();
        let text = format!(
            "Hello {}World\nSecond line",
            char::from_u32(0x202A).unwrap()
        );

        let found = analyze_text(&text, &disallowed, true);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].codepoint, 0x202A);
        assert_eq!(found[0].line_number, Some(1));
        assert!(found[0].column.is_some());
    }

    #[test]
    fn test_found_character_format() {
        let found = FoundCharacter {
            codepoint: 0x202A,
            line_number: Some(5),
            column: Some(10),
        };

        assert_eq!(found.format_codepoint(), "U+202A");
        assert_eq!(found.character(), char::from_u32(0x202A));
    }

    #[test]
    fn test_mode_descriptions() {
        assert_eq!(
            get_mode_description(DetectionMode::Format),
            "unicode control characters"
        );
        assert_eq!(
            get_mode_description(DetectionMode::All),
            "disallowed characters"
        );
        assert_eq!(
            get_mode_description(DetectionMode::Bidi),
            "bidirectional control characters"
        );
    }

    #[test]
    fn test_create_all_disallowed_set() {
        let all_set = create_disallowed_set(DetectionMode::All);
        // Should contain many non-printable characters
        assert!(!all_set.is_empty());
        // Should not include ASCII control chars
        assert!(!all_set.contains(&(b'\t' as u32)));
        assert!(!all_set.contains(&(b'\n' as u32)));
    }

    #[test]
    fn test_analyze_text_with_multiple_lines() {
        let disallowed = BIDI_CONTROL_CHARS.iter().copied().collect();
        let text = format!(
            "Line 1 {}\nLine 2\nLine 3 {}",
            char::from_u32(0x202A).unwrap(),
            char::from_u32(0x202B).unwrap()
        );

        let found = analyze_text(&text, &disallowed, true);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].line_number, Some(1));
        assert_eq!(found[1].line_number, Some(3));
    }

    #[test]
    fn test_analyze_text_simple_unique_chars() {
        let disallowed = BIDI_CONTROL_CHARS.iter().copied().collect();
        let bidi_char = char::from_u32(0x202A).unwrap();
        let text = format!("{}{}Hello{}", bidi_char, bidi_char, bidi_char);

        let found = analyze_text(&text, &disallowed, false);
        // Simple mode should return unique characters only
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].codepoint, 0x202A);
    }

    #[test]
    fn test_is_format_character_common_chars() {
        // Regular characters should not be format characters
        assert!(!is_format_character('a'));
        assert!(!is_format_character(' '));
        assert!(!is_format_character('\n'));
        
        // Bidi controls are format characters
        assert!(is_format_character(char::from_u32(0x202A).unwrap()));
    }

    #[test]
    fn test_is_non_print_unicode_edge_cases() {
        // Invalid codepoint
        assert!(!is_non_print_unicode(0x110000));
        
        // Regular space (should not be non-printable)
        assert!(!is_non_print_unicode(b' ' as u32));
        
        // Zero width space (should be non-printable)
        assert!(is_non_print_unicode(0x200B));
    }

    #[test]
    fn test_found_character_with_invalid_codepoint() {
        let found = FoundCharacter {
            codepoint: 0x110000, // Invalid codepoint
            line_number: Some(1),
            column: Some(1),
        };
        
        assert_eq!(found.character(), None);
        assert_eq!(found.format_codepoint(), "U+110000");
    }

    #[test]
    fn test_analyze_empty_text() {
        let disallowed = BIDI_CONTROL_CHARS.iter().copied().collect();
        let found = analyze_text("", &disallowed, false);
        assert_eq!(found.len(), 0);
        
        let found_detailed = analyze_text("", &disallowed, true);
        assert_eq!(found_detailed.len(), 0);
    }
}
