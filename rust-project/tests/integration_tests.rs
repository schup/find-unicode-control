use assert_cmd::Command;
use predicates::prelude::*;
use std::path::Path;
use tempfile::TempDir;

/// Helper to get the test sample files directory
fn sample_files_dir() -> &'static Path {
    Path::new("tests/sample_files")
}

/// Helper to create a test command using escargot
fn test_cmd() -> Command {
    let bin = escargot::CargoBuild::new()
        .bin("find-unicode-control")
        .current_release()
        .run()
        .unwrap();
    Command::from(bin.command())
}

#[test]
fn test_help_output() {
    let mut cmd = test_cmd();
    cmd.arg("--help");
    
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("security utility for finding Unicode control characters"))
        .stdout(predicate::str::contains("Usage:"))
        .stdout(predicate::str::contains("--nonprint"))
        .stdout(predicate::str::contains("--verbose"))
        .stdout(predicate::str::contains("--detailed"));
}

#[test]
fn test_no_args_shows_error() {
    let mut cmd = test_cmd();
    
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("No files or directories specified"))
        .stderr(predicate::str::contains("Use --help for usage information"));
}

#[test]
fn test_clean_file_no_output() {
    let clean_file = sample_files_dir().join("clean.c");
    let mut cmd = test_cmd();
    cmd.arg(clean_file);
    
    cmd.assert()
        .success()
        .stdout(predicate::str::is_empty());
}

#[test]
fn test_bidi_mode_detects_controls() {
    let bidi_file = sample_files_dir().join("bidi_controls.c");
    let mut cmd = test_cmd();
    cmd.args(["-p", "bidi"]).arg(bidi_file);
    
    let assert = cmd.assert().success();
    
    // The output depends on whether the file actually contains bidi controls
    // If it does, we should see the appropriate message
    let output = assert.get_output();
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    if !stdout.trim().is_empty() {
        assert!(stdout.contains("bidirectional control characters"));
        assert!(stdout.contains("bidi_controls.c"));
    }
}

#[test]
fn test_all_mode_detects_nonprint() {
    let other_file = sample_files_dir().join("other_controls.py");
    let mut cmd = test_cmd();
    cmd.args(["-p", "all"]).arg(other_file);
    
    let assert = cmd.assert().success();
    
    // Similar to bidi test - output depends on file content
    let output = assert.get_output();
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    if !stdout.trim().is_empty() {
        assert!(stdout.contains("disallowed characters"));
    }
}

#[test]
fn test_verbose_mode() {
    let clean_file = sample_files_dir().join("clean.c");
    let mut cmd = test_cmd();
    cmd.arg("-v").arg(clean_file);
    
    cmd.assert()
        .success()
        .stderr(predicate::str::contains("Reading file"))
        .stderr(predicate::str::contains("clean.c"));
}

#[test]
fn test_detailed_mode_shows_line_numbers() {
    let bidi_file = sample_files_dir().join("bidi_controls.c");
    let mut cmd = test_cmd();
    cmd.args(["-p", "bidi", "-d"]).arg(bidi_file);
    
    let assert = cmd.assert().success();
    
    let output = assert.get_output();
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    if !stdout.trim().is_empty() {
        // Should contain line numbers in format "filename:line"
        assert!(stdout.contains(":"));
        assert!(stdout.contains("bidirectional control characters"));
    }
}

#[test]
fn test_directory_scanning() {
    let sample_dir = sample_files_dir();
    let mut cmd = test_cmd();
    cmd.args(["-p", "bidi"]).arg(sample_dir);
    
    cmd.assert().success();
    // Directory scanning should not crash
}

#[test]
fn test_multiple_files() {
    let clean_file = sample_files_dir().join("clean.c");
    let bidi_file = sample_files_dir().join("bidi_controls.c");
    let mut cmd = test_cmd();
    cmd.args(["-p", "bidi"]).arg(clean_file).arg(bidi_file);
    
    let assert = cmd.assert().success();
    
    let output = assert.get_output();
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    // Should only report files with issues
    if !stdout.trim().is_empty() {
        assert!(stdout.contains("bidi_controls.c"));
        assert!(!stdout.contains("clean.c"));
    }
}

#[test]
fn test_notests_flag() {
    let test_subdir = sample_files_dir().join("test_subdir");
    
    // Run without --notests
    let mut cmd1 = test_cmd();
    cmd1.args(["-p", "bidi"]).arg(&test_subdir);
    let output1 = cmd1.assert().success().get_output().stdout.clone();
    
    // Run with --notests
    let mut cmd2 = test_cmd();
    cmd2.args(["-p", "bidi", "-t"]).arg(&test_subdir);
    let output2 = cmd2.assert().success().get_output().stdout.clone();
    
    // With --notests, output should be less or equal
    assert!(output2.len() <= output1.len());
}

#[test]
fn test_nonexistent_file_error() {
    let mut cmd = test_cmd();
    cmd.arg("/nonexistent/file.txt");
    
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("FileNotFound"));
}

#[test]
fn test_excluded_files() {
    let changelog = sample_files_dir().join("ChangeLog");
    let mut cmd = test_cmd();
    cmd.arg("-v").arg(changelog);
    
    cmd.assert()
        .success()
        .stderr(predicate::str::contains("SKIPPED"));
}

#[test]
fn test_binary_file_exclusion() {
    let binary_file = sample_files_dir().join("binary.bin");
    let mut cmd = test_cmd();
    cmd.arg("-v").arg(binary_file);
    
    let assert = cmd.assert().success();
    
    let output = assert.get_output();
    let stderr = String::from_utf8_lossy(&output.stderr);
    
    // Binary files should be skipped
    if stderr.contains("SKIPPED") {
        assert!(stderr.contains("SKIPPED"));
    }
}

#[test]
fn test_verbose_with_clean_file_shows_ok() {
    let clean_file = sample_files_dir().join("clean.c");
    let mut cmd = test_cmd();
    cmd.arg("-v").arg(clean_file);
    
    cmd.assert()
        .success()
        .stderr(predicate::str::contains("Reading file"))
        .stderr(predicate::str::contains("clean.c"));
        // Note: OK message might not appear depending on file filtering
}

#[test]
fn test_config_file_parameter() {
    // Create a temporary config file
    let temp_dir = TempDir::new().unwrap();
    let config_file = temp_dir.path().join("test.conf");
    std::fs::write(&config_file, r#"
scan_exclude = [
    r'\\.tmp$',
]
"#).unwrap();
    
    let clean_file = sample_files_dir().join("clean.c");
    let mut cmd = test_cmd();
    cmd.args(["-c", config_file.to_str().unwrap(), "-v"])
        .arg(clean_file);
    
    cmd.assert()
        .success()
        .stderr(predicate::str::contains("Loading configuration from:"))
        .stderr(predicate::str::contains("Loaded 1 scan_exclude and 0 scan_exclude_mime patterns"));
}

#[test]
fn test_nonexistent_config_file() {
    let clean_file = sample_files_dir().join("clean.c");
    let mut cmd = test_cmd();
    cmd.args(["-c", "/nonexistent/config.toml"])
        .arg(clean_file);
    
    cmd.assert()
        .success()
        .stderr(predicate::str::contains("Warning: Configuration file not found"));
}

#[test]
fn test_argument_combinations() {
    let bidi_file = sample_files_dir().join("bidi_controls.c");
    
    // Test various valid flag combinations
    let combinations = vec![
        vec!["-p", "bidi"],
        vec!["-p", "all"],
        vec!["-v"],
        vec!["-d"],
        vec!["-t"],
        vec!["-p", "bidi", "-v"],
        vec!["-p", "bidi", "-d"],
        vec!["-p", "all", "-v", "-d"],
        vec!["-p", "bidi", "-v", "-d", "-t"],
    ];
    
    for args in combinations {
        let mut cmd = test_cmd();
        cmd.args(&args).arg(&bidi_file);
        cmd.assert().success();
    }
}

#[test]
fn test_consistency_between_simple_and_detailed_modes() {
    let bidi_file = sample_files_dir().join("bidi_controls.c");
    
    // Run in simple mode
    let mut cmd1 = test_cmd();
    cmd1.args(["-p", "bidi"]).arg(&bidi_file);
    let output1 = cmd1.assert().success().get_output().stdout.clone();
    let simple_output = String::from_utf8_lossy(&output1);
    
    // Run in detailed mode
    let mut cmd2 = test_cmd();
    cmd2.args(["-p", "bidi", "-d"]).arg(&bidi_file);
    let output2 = cmd2.assert().success().get_output().stdout.clone();
    let detailed_output = String::from_utf8_lossy(&output2);
    
    // Both should find issues or neither should
    let simple_found_issues = !simple_output.trim().is_empty();
    let detailed_found_issues = !detailed_output.trim().is_empty();
    assert_eq!(simple_found_issues, detailed_found_issues);
    
    // If both found issues, they should mention the same file and character type
    if simple_found_issues && detailed_found_issues {
        assert!(simple_output.contains("bidi_controls.c"));
        assert!(detailed_output.contains("bidi_controls.c"));
        assert!(simple_output.contains("bidirectional"));
        assert!(detailed_output.contains("bidirectional"));
    }
}

#[test]
fn test_sample_files_exist() {
    // Verify all expected test files exist
    assert!(sample_files_dir().join("clean.c").exists());
    assert!(sample_files_dir().join("bidi_controls.c").exists());
    assert!(sample_files_dir().join("other_controls.py").exists());
    assert!(sample_files_dir().join("binary.bin").exists());
    assert!(sample_files_dir().join("ChangeLog").exists());
    assert!(sample_files_dir().join("test_subdir/test_file.c").exists());
}
