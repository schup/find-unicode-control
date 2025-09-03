# Java Unit Tests for find-unicode-control

This directory contains comprehensive JUnit Jupiter unit tests for the Java implementation of the find-unicode-control utility. The tests are based on the Python test suite in the parent directory and provide equivalent coverage using modern Java testing frameworks.

## Test Framework

- **JUnit Jupiter 5.10.1**: Modern JUnit 5 testing framework
- **AssertJ 3.24.2**: Fluent assertion library for better readability

## Test Structure

### Test Classes

1. **`AppTest`** - Core functionality tests
   - Character detection logic (bidirectional controls, format characters)
   - File content analysis
   - Unicode character handling
   - Pattern matching and exclusions
   - Test sample file validation

2. **`AppIntegrationTest`** - CLI integration tests
   - Complete command-line interface testing
   - Help output validation
   - Argument combination testing
   - File processing workflows
   - Verbose and detailed mode testing
   - Performance comparisons between modes

3. **`AppConfigurationTest`** - Configuration and performance tests
   - Default exclusion patterns
   - MIME type detection
   - Binary file handling
   - Directory scanning performance
   - Test directory exclusions
   - Configuration file handling

### Test Resources

- **`src/test/resources/sample_files/`** - Test files copied from Python test suite:
  - `clean.c` - Clean file with no control characters
  - `bidi_controls.c` - File containing bidirectional control characters
  - `other_controls.py` - File with other Unicode control characters
  - `binary.bin` - Binary file for exclusion testing
  - `ChangeLog` - File matching exclusion patterns
  - `test_subdir/test_file.c` - Nested directory structure testing

## Running Tests

### Using Gradle

```bash
# Run all tests
./gradlew test

# Run tests with verbose output
./gradlew test --console=verbose

# Run specific test class
./gradlew test --tests "AppTest"

# Run specific test method
./gradlew test --tests "AppTest.shouldDetectBidirectionalControlCharacters"

# Run tests and generate reports
./gradlew test jacocoTestReport
```

### Using the Test Runner Script

```bash
# Run all tests with summary output
./run-tests.sh
```

This script provides a clean summary of test results and includes the path to the HTML report.

### Test Reports

After running tests, detailed reports are available at:
- HTML Report: `build/reports/tests/test/index.html`
- XML Results: `build/test-results/test/`
- Console output and detailed logs

## Test Coverage

The Java tests provide equivalent coverage to the Python tests:

### Unit Tests (38 total tests)
- **Character Detection**: Tests for bidirectional controls, format characters, and non-printable Unicode
- **File Analysis**: Tests for clean files, files with control characters, binary files
- **Pattern Matching**: Tests for exclusion patterns, MIME type detection, directory exclusions
- **Error Handling**: Tests for invalid files, empty directories, missing files
- **Unicode Handling**: Tests for proper Unicode codepoint formatting and detection

### Integration Tests
- **CLI Interface**: Complete command-line argument testing
- **Help System**: Validation of help output and usage information
- **Modes**: Testing of all detection modes (default, all, bidi)
- **Options**: Testing of verbose, detailed, and notests flags
- **File Processing**: Single files, multiple files, directory scanning
- **Performance**: Consistency between simple and detailed modes

### Configuration Tests
- **Default Settings**: Validation of built-in exclusion patterns
- **File Detection**: MIME type detection and binary file handling
- **Directory Handling**: Recursive scanning, test directory exclusions
- **Performance**: Timing validation and consistency checks

## Test Design Principles

1. **Isolation**: Each test is independent and can run in any order
2. **Repeatability**: Tests use temporary directories and clean up after themselves
3. **Clarity**: Descriptive test names and comprehensive assertions
4. **Coverage**: Tests cover both happy path and error conditions
5. **Performance**: Tests include timing validations for reasonable performance
6. **Compatibility**: Tests validate behavior consistent with Python implementation

## Continuous Integration

The test suite is designed to run in CI environments:
- No external dependencies beyond JVM and Gradle
- Deterministic test execution
- Clear pass/fail reporting
- Reasonable execution time (< 10 seconds for full suite)

## Adding New Tests

When adding new functionality to the App class:

1. Add unit tests to `AppTest` for core logic
2. Add integration tests to `AppIntegrationTest` for CLI behavior
3. Add configuration tests to `AppConfigurationTest` for settings and performance
4. Update test sample files in `src/test/resources/sample_files/` if needed
5. Run `./run-tests.sh` to validate all tests pass

## Test Data

Test sample files are copied from the Python test suite to ensure consistency:
- Files contain specific Unicode characters for testing detection logic
- Binary files test exclusion behavior
- Directory structures test recursive scanning
- Naming patterns test built-in exclusion rules

The test data is designed to be minimal but comprehensive, covering all major use cases while keeping test execution fast.
