# WARP.md

This file provides guidance to WARP (warp.dev) when working with code in this repository.

## Overview

This repository contains a security utility for finding Unicode control characters in source files, with both Python and Java implementations. The tool is designed to detect potentially malicious Unicode bidirectional control characters and other non-printable Unicode characters that could be used in security attacks (see RHSB-2021-007).

## Architecture

The codebase consists of two main implementations:

### Python Implementation (`find_unicode_control2.py`)
- **Main entry point**: Direct script execution compatible with Python 2 and 3
- **Core functionality**: Recursive file scanning with configurable exclusion patterns
- **Character detection**: Three modes - all control characters, all non-printable, or bidi-only
- **Output modes**: Simple (shows unique characters per file) and detailed (shows line numbers)
- **Configuration**: External config files can define `scan_exclude` and `scan_exclude_mime` patterns

### Java Implementation (`java-project/`)
- **Main class**: `com.example.findunicodecontrol.App`
- **CLI framework**: Uses PicoCLI for command-line argument parsing
- **Build system**: Gradle with GraalVM native image compilation support
- **Target platform**: Java 21 with GraalVM toolchain
- **Native binary**: Compiled to `find-unicode-control` executable

## Common Development Commands

### Python Implementation
```bash
# Basic usage - scan for control characters
python3 find_unicode_control2.py /path/to/scan

# Scan for bidirectional control characters only
python3 find_unicode_control2.py -p bidi /path/to/scan

# Verbose mode with detailed line numbers
python3 find_unicode_control2.py -v -d /path/to/scan

# Exclude test files
python3 find_unicode_control2.py -t /path/to/scan

# Use custom configuration file
python3 find_unicode_control2.py -c config.py /path/to/scan
```

### Java Implementation
```bash
# Build the project
cd java-project && ./gradlew build

# Run the application
cd java-project && ./gradlew run --args="/path/to/scan"

# Build native executable with GraalVM
cd java-project && ./gradlew nativeCompile

# Run the native executable (after compilation)
cd java-project && ./build/native/nativeCompile/find-unicode-control /path/to/scan
```

### Testing
```bash
# Python: Run comprehensive test suite
python3 tests/run_tests.py

# Or run tests directly with unittest
python3 -m unittest tests.test_find_unicode_control -v

# Validate test file setup
python3 tests/validate_test_files.py

# Manual testing with sample files
python3 find_unicode_control2.py -p bidi -v tests/sample_files/

# Java: Run unit tests (if any exist)
cd java-project && ./gradlew test
```

## Key Components

### Character Detection Logic
Both implementations support three detection modes:
1. **Default**: All Unicode formatting control characters (Category Cf)
2. **All non-printable** (`-p all`): All control characters except ASCII control chars
3. **Bidirectional only** (`-p bidi`): The 9 specific Unicode bidi control characters (U+202A through U+2069)

### File Filtering
- **Default exclusions**: Git/Hg directories, desktop files, changelog files, certain text formats
- **MIME type filtering**: Uses `file --mime-type` command to identify text files
- **Custom patterns**: Configurable via external Python config files (regex patterns)
- **Test exclusion**: Optional exclusion of test directories with `-t` flag

### Performance Considerations
- **Simple mode**: Fast scanning by collecting unique characters per file
- **Detailed mode**: Slower but provides exact line numbers for found characters
- **Recommended workflow**: Quick scan first, then detailed scan on problematic files only

## Configuration Files

For Python implementation, create a config file with:
```python
scan_exclude = [
    r'/path/pattern/to/exclude/',
    r'specific_filename\.ext$'
]

scan_exclude_mime = [
    r'text/x-specific-format$'
]
```

## Test Suite

The repository includes a comprehensive test suite for the Python implementation:

### Test Structure
- **Unit Tests**: Test individual functions like `should_read()`, `analyze_text()`, `getfiletext()`
- **Integration Tests**: Test complete command-line interface with all argument combinations
- **Configuration Tests**: Test custom configuration file loading and exclusion patterns
- **Performance Tests**: Ensure simple and detailed modes produce consistent results

### Test Files
- `tests/sample_files/` contains files with various Unicode characters for testing
- `tests/config/` contains sample configuration files
- Test coverage includes all CLI arguments, detection modes, and error conditions

## Build Requirements

### Python
- Python 2.7+ or Python 3.x
- No external dependencies required

### Java
- Java 21 with GraalVM distribution
- Gradle 8.14.2+ (via wrapper)
- GraalVM Native Image for native compilation
- Dependencies: PicoCLI 4.7.6, Guava (managed by Gradle)
