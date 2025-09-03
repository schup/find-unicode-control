pub mod unicode;
pub mod file_processing;
pub mod errors;

pub use unicode::{DetectionMode, FoundCharacter, analyze_text, create_disallowed_set, get_mode_description};
pub use file_processing::{FilterConfig, FileScanner, FileAnalysisResult};
pub use errors::{Result, UnicodeControlError};
