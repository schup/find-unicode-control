mod config;
mod errors;
mod file_processing;
mod unicode;

use clap::{Parser, ValueEnum};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::config::Config;
use crate::errors::{Result, UnicodeControlError};
use crate::file_processing::{FileScanner, FilterConfig};
use crate::unicode::{analyze_text, create_disallowed_set, get_mode_description, DetectionMode};

/// Find Unicode control characters in source files
#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Files or directories to scanFileAnalysisResult
    paths: Vec<PathBuf>,

    /// Look for specific types of characters
    #[arg(short = 'p', long = "nonprint", value_enum)]
    detection_mode: Option<NonPrintMode>,

    /// Verbose mode - show additional information
    #[arg(short, long)]
    verbose: bool,

    /// Detailed mode - print line numbers where characters occur
    #[arg(short, long)]
    detailed: bool,

    /// Exclude test files (files with 'test' in path)
    #[arg(short = 't', long = "notests")]
    no_tests: bool,

    /// Configuration file to read settings from
    #[arg(short, long)]
    config: Option<PathBuf>,
}

#[derive(Clone, ValueEnum)]
enum NonPrintMode {
    /// All non-printable unicode characters
    All,
    /// Bidirectional control characters only
    Bidi,
}

struct App {
    args: Args,
    disallowed_chars: HashSet<u32>,
    message: String,
    scanner: FileScanner,
}

impl App {
    fn new(args: Args) -> Result<Self> {
        // Determine detection mode
        let detection_mode = match args.detection_mode.as_ref() {
            Some(NonPrintMode::All) => DetectionMode::All,
            Some(NonPrintMode::Bidi) => DetectionMode::Bidi,
            None => DetectionMode::Format, // default
        };

        let disallowed_chars = create_disallowed_set(detection_mode);
        let message = get_mode_description(detection_mode).to_string();

        // Create file filter configuration
        let mut filter_config = FilterConfig::default();
        if args.no_tests {
            filter_config = filter_config.with_test_exclusion();
        }

        // Load configuration file if specified
        if let Some(config_path) = &args.config {
            if !config_path.exists() {
                eprintln!(
                    "Warning: Configuration file not found: {}",
                    config_path.display()
                );
            } else {
                if args.verbose {
                    eprintln!("Loading configuration from: {}", config_path.display());
                }

                let config = Config::from_file(config_path)?;
                config.validate()?;

                if args.verbose {
                    eprintln!(
                        "Loaded {} scan_exclude and {} scan_exclude_mime patterns",
                        config.scan_exclude.len(),
                        config.scan_exclude_mime.len()
                    );
                }

                filter_config = filter_config.apply_config(&config).map_err(|e| {
                    UnicodeControlError::config(format!("Error applying config patterns: {}", e))
                })?;
            }
        }

        let scanner = FileScanner::new(filter_config);

        Ok(App {
            args,
            disallowed_chars,
            message,
            scanner,
        })
    }

    fn run(&self) -> Result<()> {
        for path in &self.args.paths {
            self.analyze_path(path)?
        }
        Ok(())
    }

    fn analyze_path(&self, path: &Path) -> Result<()> {
        if !path.exists() {
            return Err(UnicodeControlError::file_not_found(path));
        }

        if path.is_file() {
            self.analyze_file(path)
        } else if path.is_dir() {
            self.analyze_directory(path)
        } else {
            if self.args.verbose {
                eprintln!("{}: UNREADABLE", path.display());
            }
            Ok(())
        }
    }

    fn analyze_directory(&self, dir_path: &Path) -> Result<()> {
        for file_path in self.scanner.scan_path(dir_path) {
            if let Err(e) = self.analyze_file(&file_path) {
                if self.args.verbose {
                    eprintln!("Error processing {}: {}", file_path.display(), e);
                }
            }
        }
        Ok(())
    }

    fn analyze_file(&self, file_path: &Path) -> Result<()> {
        if self.args.verbose {
            eprintln!("{}: Reading file", file_path.display());
        }

        if !self.scanner.should_read(file_path) {
            if self.args.verbose {
                eprintln!("{}: SKIPPED", file_path.display());
            }
            return Ok(());
        }

        // Read file content
        let content = match fs::read_to_string(file_path) {
            Ok(content) => content,
            Err(e) => {
                if self.args.verbose {
                    eprintln!("Error reading file {}: {}", file_path.display(), e);
                }
                return Ok(()); // Continue with other files
            }
        };

        // Analyze content
        let found_chars = analyze_text(&content, &self.disallowed_chars, self.args.detailed);

        if found_chars.is_empty() {
            if self.args.verbose {
                eprintln!("{}: OK", file_path.display());
            }
        } else {
            self.report_findings(file_path, &found_chars);
        }

        Ok(())
    }

    fn report_findings(&self, file_path: &Path, found_chars: &[unicode::FoundCharacter]) {
        if self.args.detailed {
            // Group by line number and report each occurrence
            for found_char in found_chars {
                if let (Some(line), Some(_col)) = (found_char.line_number, found_char.column) {
                    println!(
                        "{}:{} {}: {}",
                        file_path.display(),
                        line,
                        self.message,
                        found_char.format_codepoint()
                    );
                } else {
                    // Fallback for characters without line info
                    println!(
                        "{}: {}: {}",
                        file_path.display(),
                        self.message,
                        found_char.format_codepoint()
                    );
                }
            }
        } else {
            // Simple mode: show unique characters found
            let unique_chars: HashSet<_> = found_chars.iter().map(|c| c.codepoint).collect();
            let char_list: Vec<String> = unique_chars
                .iter()
                .map(|cp| format!("U+{:04X}", cp))
                .collect();

            println!(
                "{}: {}: {}",
                file_path.display(),
                self.message,
                char_list.join(" ")
            );
        }
    }
}

fn main() -> Result<()> {
    let args = Args::parse();

    // If no paths provided, show help
    if args.paths.is_empty() {
        eprintln!("Error: No files or directories specified");
        eprintln!("Use --help for usage information");
        std::process::exit(1);
    }

    let app = App::new(args)?;
    app.run()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn create_test_args(paths: Vec<PathBuf>) -> Args {
        Args {
            paths,
            detection_mode: None,
            verbose: false,
            detailed: false,
            no_tests: false,
            config: None,
        }
    }

    #[test]
    fn test_app_new_default_mode() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        fs::write(&test_file, "test").unwrap();

        let args = create_test_args(vec![test_file]);
        let app = App::new(args).unwrap();

        assert_eq!(app.message, "unicode control characters");
        assert!(!app.disallowed_chars.is_empty());
    }

    #[test]
    fn test_app_new_bidi_mode() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        fs::write(&test_file, "test").unwrap();

        let mut args = create_test_args(vec![test_file]);
        args.detection_mode = Some(NonPrintMode::Bidi);

        let app = App::new(args).unwrap();
        assert_eq!(app.message, "bidirectional control characters");
        assert_eq!(app.disallowed_chars.len(), 9);
    }

    #[test]
    fn test_app_new_all_mode() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        fs::write(&test_file, "test").unwrap();

        let mut args = create_test_args(vec![test_file]);
        args.detection_mode = Some(NonPrintMode::All);

        let app = App::new(args).unwrap();
        assert_eq!(app.message, "disallowed characters");
    }

    #[test]
    fn test_app_with_test_exclusion() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        fs::write(&test_file, "test").unwrap();

        let mut args = create_test_args(vec![test_file]);
        args.no_tests = true;

        let app = App::new(args).unwrap();
        assert!(app.scanner.should_read(Path::new("/some/file.c")));
    }

    #[test]
    fn test_app_with_nonexistent_config() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        fs::write(&test_file, "test").unwrap();

        let mut args = create_test_args(vec![test_file]);
        args.config = Some(PathBuf::from("/nonexistent/config.conf"));

        // Should not error, just warn
        let app = App::new(args).unwrap();
        assert!(!app.disallowed_chars.is_empty());
    }

    #[test]
    fn test_app_with_valid_config() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        fs::write(&test_file, "test").unwrap();

        let config_file = temp_dir.path().join("config.conf");
        fs::write(
            &config_file,
            r#"
scan_exclude = [
    r'\\.tmp$',
]
"#,
        )
        .unwrap();

        let mut args = create_test_args(vec![test_file]);
        args.config = Some(config_file);
        args.verbose = true;

        let app = App::new(args).unwrap();
        assert!(!app.disallowed_chars.is_empty());
    }

    #[test]
    fn test_app_with_invalid_config_pattern() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        fs::write(&test_file, "test").unwrap();

        let config_file = temp_dir.path().join("config.conf");
        fs::write(
            &config_file,
            r#"
scan_exclude = [
    r'[invalid',
]
"#,
        )
        .unwrap();

        let mut args = create_test_args(vec![test_file]);
        args.config = Some(config_file);

        // Should error on invalid regex
        let result = App::new(args);
        assert!(result.is_err());
    }

    #[test]
    fn test_analyze_nonexistent_file() {
        let args = create_test_args(vec![PathBuf::from("/nonexistent/file.txt")]);
        let app = App::new(args).unwrap();

        let result = app.analyze_path(Path::new("/nonexistent/file.txt"));
        assert!(result.is_err());
    }

    #[test]
    fn test_analyze_clean_file() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("clean.txt");
        fs::write(&test_file, "Hello World\n").unwrap();

        let args = create_test_args(vec![test_file.clone()]);
        let app = App::new(args).unwrap();

        let result = app.analyze_file(&test_file);
        assert!(result.is_ok());
    }

    #[test]
    fn test_analyze_file_with_bidi_chars() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("bidi.txt");
        fs::write(&test_file, format!("Hello {}World", char::from_u32(0x202A).unwrap())).unwrap();

        let mut args = create_test_args(vec![test_file.clone()]);
        args.detection_mode = Some(NonPrintMode::Bidi);

        let app = App::new(args).unwrap();
        let result = app.analyze_file(&test_file);
        assert!(result.is_ok());
    }

    #[test]
    fn test_analyze_file_with_bidi_chars_detailed() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("bidi.txt");
        fs::write(&test_file, format!("Hello {}World", char::from_u32(0x202A).unwrap())).unwrap();

        let mut args = create_test_args(vec![test_file.clone()]);
        args.detection_mode = Some(NonPrintMode::Bidi);
        args.detailed = true;

        let app = App::new(args).unwrap();
        let result = app.analyze_file(&test_file);
        assert!(result.is_ok());
    }

    #[test]
    fn test_analyze_directory() {
        let temp_dir = TempDir::new().unwrap();
        let test_file1 = temp_dir.path().join("file1.txt");
        let test_file2 = temp_dir.path().join("file2.txt");
        fs::write(&test_file1, "Hello").unwrap();
        fs::write(&test_file2, "World").unwrap();

        let args = create_test_args(vec![temp_dir.path().to_path_buf()]);
        let app = App::new(args).unwrap();

        let result = app.analyze_directory(temp_dir.path());
        assert!(result.is_ok());
    }

    #[test]
    fn test_analyze_directory_with_errors() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        fs::write(&test_file, "test").unwrap();

        let mut args = create_test_args(vec![temp_dir.path().to_path_buf()]);
        args.verbose = true;

        let app = App::new(args).unwrap();
        let result = app.analyze_directory(temp_dir.path());
        assert!(result.is_ok());
    }

    #[test]
    fn test_run_with_multiple_paths() {
        let temp_dir = TempDir::new().unwrap();
        let test_file1 = temp_dir.path().join("file1.txt");
        let test_file2 = temp_dir.path().join("file2.txt");
        fs::write(&test_file1, "Hello").unwrap();
        fs::write(&test_file2, "World").unwrap();

        let args = create_test_args(vec![test_file1, test_file2]);
        let app = App::new(args).unwrap();

        let result = app.run();
        assert!(result.is_ok());
    }

    #[test]
    fn test_verbose_mode_with_clean_file() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("clean.txt");
        fs::write(&test_file, "Hello World").unwrap();

        let mut args = create_test_args(vec![test_file.clone()]);
        args.verbose = true;

        let app = App::new(args).unwrap();
        let result = app.analyze_file(&test_file);
        assert!(result.is_ok());
    }

    #[test]
    fn test_report_findings_simple_mode() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        fs::write(&test_file, "test").unwrap();

        let args = create_test_args(vec![test_file.clone()]);
        let app = App::new(args).unwrap();

        let found_chars = vec![
            unicode::FoundCharacter {
                codepoint: 0x202A,
                line_number: None,
                column: None,
            },
            unicode::FoundCharacter {
                codepoint: 0x202B,
                line_number: None,
                column: None,
            },
        ];

        app.report_findings(&test_file, &found_chars);
    }

    #[test]
    fn test_report_findings_detailed_mode_with_line_info() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        fs::write(&test_file, "test").unwrap();

        let mut args = create_test_args(vec![test_file.clone()]);
        args.detailed = true;

        let app = App::new(args).unwrap();

        let found_chars = vec![unicode::FoundCharacter {
            codepoint: 0x202A,
            line_number: Some(1),
            column: Some(5),
        }];

        app.report_findings(&test_file, &found_chars);
    }

    #[test]
    fn test_report_findings_detailed_mode_without_line_info() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        fs::write(&test_file, "test").unwrap();

        let mut args = create_test_args(vec![test_file.clone()]);
        args.detailed = true;

        let app = App::new(args).unwrap();

        let found_chars = vec![unicode::FoundCharacter {
            codepoint: 0x202A,
            line_number: None,
            column: None,
        }];

        app.report_findings(&test_file, &found_chars);
    }
}
