# Tests for find_unicode_control2.py

This directory contains a comprehensive test suite for the `find_unicode_control2.py` script.

## Running Tests

### Quick Start
```bash
# Run all tests
python3 tests/run_tests.py

# Or run tests directly
python3 tests/test_find_unicode_control.py
```

### From the root directory
```bash
# Run the test runner
python3 tests/run_tests.py

# Run with verbose output
python3 -m unittest tests.test_find_unicode_control -v
```

## Test Structure

The test suite includes:

### Unit Tests (`TestFindUnicodeControl`)
- Tests individual functions like `should_read()`, `analyze_text()`, `getfiletext()`
- Tests Python 2/3 compatibility functions
- Tests character detection logic
- Tests file filtering functionality

### Integration Tests (`TestFindUnicodeControlIntegration`)
- Tests the complete command-line interface
- Tests all command-line arguments and combinations
- Tests directory scanning
- Tests multiple file processing

### Configuration Tests (`TestConfigurationFile`)
- Tests custom configuration file loading
- Tests `scan_exclude` patterns
- Tests `scan_exclude_mime` patterns

### Performance Tests (`TestPerformanceComparison`)
- Ensures simple and detailed modes produce consistent results
- Validates that both modes detect the same problematic files

## Test Files

The `sample_files/` directory contains:
- `clean.c` - Clean file with no Unicode control characters
- `bidi_controls.c` - File containing bidirectional control characters
- `other_controls.py` - File containing other Unicode control characters
- `ChangeLog` - File that should be excluded by default patterns
- `binary.bin` - Non-text file for testing exclusion logic
- `test_subdir/test_file.c` - Test file for testing `--notests` flag

## Configuration Files

The `config/` directory contains:
- `sample_config.py` - Example configuration file showing exclusion patterns

## Test Coverage

The tests cover:
- ✅ All command-line arguments (`-p`, `-v`, `-d`, `-t`, `-c`)
- ✅ All detection modes (default, bidi, all)
- ✅ File filtering and exclusion logic
- ✅ Directory traversal
- ✅ Configuration file loading
- ✅ Python 2/3 compatibility
- ✅ Error handling
- ✅ Output formatting (simple vs detailed)

## Expected Test Results

When run on the sample files:
- `clean.c` should produce no output
- `bidi_controls.c` should be detected in bidi mode
- `other_controls.py` should be detected in "all" mode
- `ChangeLog` should be automatically excluded
- Test files should be excluded when using `--notests`

## Adding New Tests

To add new test cases:
1. Add sample files to `sample_files/` if needed
2. Add test methods to the appropriate test class
3. Follow the naming convention: `test_description_of_what_is_tested()`
4. Use appropriate assertions and test both success and failure cases
