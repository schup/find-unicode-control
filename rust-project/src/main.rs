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
                eprintln!("Warning: Configuration file not found: {}", config_path.display());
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

    fn report_findings(&self, file_path: &Path, found_chars: &[crate::unicode::FoundCharacter]) {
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
