pub mod detection;

pub use detection::{
    analyze_text, create_disallowed_set, get_mode_description
    , DetectionMode, FoundCharacter,
};
