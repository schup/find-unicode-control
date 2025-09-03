pub mod detection;

pub use detection::{
    DetectionMode, FoundCharacter, analyze_text, create_disallowed_set,
    get_mode_description, is_format_character, is_non_print_unicode,
    BIDI_CONTROL_CHARS,
};
