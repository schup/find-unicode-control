pub mod errors;
pub mod file_processing;
pub mod unicode;

pub use errors::{Result, UnicodeControlError};
pub use file_processing::{FileAnalysisResult, FileScanner, FilterConfig};
pub use unicode::{
    analyze_text, create_disallowed_set, get_mode_description, DetectionMode, FoundCharacter,
};
