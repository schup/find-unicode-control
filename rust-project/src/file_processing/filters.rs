use regex::Regex;
use std::path::{Path, PathBuf};
use std::process::Command;
use walkdir::WalkDir;

/// Configuration for file filtering
#[derive(Debug, Clone)]
pub struct FilterConfig {
    pub scan_exclude: Vec<Regex>,
    pub scan_exclude_mime: Vec<Regex>,
    pub exclude_tests: bool,
}

impl Default for FilterConfig {
    fn default() -> Self {
        let scan_exclude = vec![
            Regex::new(r"\.git/").unwrap(),
            Regex::new(r"\.hg/").unwrap(),
            Regex::new(r"\.desktop$").unwrap(),
            Regex::new(r"ChangeLog$").unwrap(),
            Regex::new(r"NEWS$").unwrap(),
            Regex::new(r"\.ppd$").unwrap(),
            Regex::new(r"\.txt$").unwrap(),
            Regex::new(r"\.directory$").unwrap(),
        ];

        let scan_exclude_mime = vec![
            Regex::new(r"text/x-po$").unwrap(),
            Regex::new(r"text/x-tex$").unwrap(),
            Regex::new(r"text/x-troff$").unwrap(),
            Regex::new(r"text/html$").unwrap(),
        ];

        Self {
            scan_exclude,
            scan_exclude_mime,
            exclude_tests: false,
        }
    }
}

impl FilterConfig {
    /// Creates a new FilterConfig with test exclusion enabled
    pub fn with_test_exclusion(mut self) -> Self {
        self.exclude_tests = true;
        if self.exclude_tests {
            self.scan_exclude.push(Regex::new(r"/test[^/]+/").unwrap());
        }
        self
    }

    /// Adds a custom exclusion pattern
    pub fn add_exclusion(&mut self, pattern: &str) -> Result<(), regex::Error> {
        self.scan_exclude.push(Regex::new(pattern)?);
        Ok(())
    }

    /// Adds a custom MIME type exclusion pattern
    pub fn add_mime_exclusion(&mut self, pattern: &str) -> Result<(), regex::Error> {
        self.scan_exclude_mime.push(Regex::new(pattern)?);
        Ok(())
    }

    /// Applies patterns from a config file
    pub fn apply_config(mut self, config: &crate::config::Config) -> Result<Self, regex::Error> {
        // Add scan_exclude patterns
        for pattern in &config.scan_exclude {
            self.scan_exclude.push(Regex::new(pattern)?);
        }

        // Add scan_exclude_mime patterns
        for pattern in &config.scan_exclude_mime {
            self.scan_exclude_mime.push(Regex::new(pattern)?);
        }

        Ok(self)
    }
}

/// File scanner that applies filters and yields paths to analyze
pub struct FileScanner {
    config: FilterConfig,
}

impl FileScanner {
    pub fn new(config: FilterConfig) -> Self {
        Self { config }
    }

    /// Scans a path and returns an iterator of files to analyze
    pub fn scan_path(&self, path: &Path) -> impl Iterator<Item = PathBuf> + '_ {
        if path.is_file() {
            // Single file
            let path = path.to_owned();
            itertools::Either::Left(std::iter::once(path).filter(move |p| self.should_read(p)))
        } else {
            // Directory traversal
            itertools::Either::Right(
                WalkDir::new(path)
                    .into_iter()
                    .filter_map(|entry| entry.ok())
                    .filter(|entry| entry.file_type().is_file())
                    .map(|entry| entry.path().to_owned())
                    .filter(move |path| self.should_read(path)),
            )
        }
    }

    /// Determines if a file should be read based on filters
    pub fn should_read(&self, path: &Path) -> bool {
        let path_str = path.to_string_lossy();

        // Check path exclusions
        for pattern in &self.config.scan_exclude {
            if pattern.is_match(&path_str) {
                return false;
            }
        }

        // Check MIME type
        match get_mime_type(path) {
            Some(mime_type) => {
                // Must be a text file
                if !mime_type.starts_with("text/") {
                    return false;
                }

                // Check MIME exclusions
                for pattern in &self.config.scan_exclude_mime {
                    if pattern.is_match(&mime_type) {
                        return false;
                    }
                }
            }
            None => {
                // If we can't determine MIME type, default to not reading
                return false;
            }
        }

        true
    }
}

/// Gets the MIME type of a file using the `file` command
pub fn get_mime_type(path: &Path) -> Option<String> {
    // First try using mime_guess (fast, no external process)
    if let Some(guess) = mime_guess::from_path(path).first() {
        return Some(guess.to_string());
    }

    // Fallback to `file` command for more accurate detection
    Command::new("file")
        .args(["--mime-type", "-b"])
        .arg(path)
        .output()
        .ok()
        .and_then(|output| {
            if output.status.success() {
                String::from_utf8(output.stdout)
                    .ok()
                    .map(|s| s.trim().to_string())
            } else {
                None
            }
        })
}

/// File analysis result
#[derive(Debug, Clone)]
pub struct FileAnalysisResult {
    pub path: PathBuf,
    pub found_characters: Vec<crate::unicode::FoundCharacter>,
}

impl FileAnalysisResult {
    pub fn new(path: PathBuf, found_characters: Vec<crate::unicode::FoundCharacter>) -> Self {
        Self {
            path,
            found_characters,
        }
    }

    pub fn has_issues(&self) -> bool {
        !self.found_characters.is_empty()
    }
}

// Add itertools as a dependency in a simpler way
mod itertools {
    pub enum Either<L, R> {
        Left(L),
        Right(R),
    }

    impl<L, R> Iterator for Either<L, R>
    where
        L: Iterator,
        R: Iterator<Item = L::Item>,
    {
        type Item = L::Item;

        fn next(&mut self) -> Option<Self::Item> {
            match self {
                Either::Left(iter) => iter.next(),
                Either::Right(iter) => iter.next(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_default_filter_config() {
        let config = FilterConfig::default();
        assert!(!config.exclude_tests);
        assert!(!config.scan_exclude.is_empty());
        assert!(!config.scan_exclude_mime.is_empty());
    }

    #[test]
    fn test_filter_config_with_test_exclusion() {
        let config = FilterConfig::default().with_test_exclusion();
        assert!(config.exclude_tests);

        // Should have added test exclusion pattern
        let has_test_pattern = config
            .scan_exclude
            .iter()
            .any(|regex| regex.as_str().contains("test"));
        assert!(has_test_pattern);
    }

    #[test]
    fn test_should_read_exclusions() {
        let scanner = FileScanner::new(FilterConfig::default());

        // Should exclude .git directories
        assert!(!scanner.should_read(Path::new("/project/.git/config")));

        // Should exclude ChangeLog files
        assert!(!scanner.should_read(Path::new("/project/ChangeLog")));

        // Should exclude .txt files
        assert!(!scanner.should_read(Path::new("/project/README.txt")));
    }

    #[test]
    fn test_get_mime_type_fallback() {
        // Test with a temporary file
        let temp_dir = TempDir::new().unwrap();
        let temp_file = temp_dir.path().join("test.txt");
        fs::write(&temp_file, "Hello, world!").unwrap();

        let mime_type = get_mime_type(&temp_file);
        if let Some(mime) = mime_type {
            // Should be some kind of text type
            assert!(mime.contains("text") || mime.contains("plain"));
        }
        // If MIME detection fails, that's okay for this test
    }

    #[test]
    fn test_file_analysis_result() {
        let result = FileAnalysisResult::new(PathBuf::from("/test/file.txt"), vec![]);
        assert!(!result.has_issues());

        let result_with_issues = FileAnalysisResult::new(
            PathBuf::from("/test/file.txt"),
            vec![crate::unicode::FoundCharacter {
                codepoint: 0x202A,
                line_number: Some(1),
                column: Some(5),
            }],
        );
        assert!(result_with_issues.has_issues());
    }

    #[test]
    fn test_add_custom_exclusions() {
        let mut config = FilterConfig::default();
        assert!(config.add_exclusion(r"\.log$").is_ok());
        assert!(config.add_mime_exclusion(r"text/x-log$").is_ok());

        // Invalid regex should return error
        assert!(config.add_exclusion(r"[invalid").is_err());
    }
}
