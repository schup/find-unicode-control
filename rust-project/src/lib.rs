pub mod config;
pub mod errors;
pub mod file_processing;
pub mod unicode;

pub use config::Config;
pub use errors::{Result, UnicodeControlError};
pub use file_processing::{FileScanner, FilterConfig};
pub use unicode::{
    analyze_text, create_disallowed_set, get_mode_description, DetectionMode, FoundCharacter,
};
