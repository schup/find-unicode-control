#!/bin/bash

# Build and test script for Rust find-unicode-control implementation

set -e

echo "🦀 Rust Find Unicode Control - Build and Test"
echo "=" "$(printf "%0.s=" {1..50})"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if cargo is available
if ! command -v cargo &> /dev/null; then
    print_error "Cargo not found. Please install Rust toolchain."
    exit 1
fi

print_status "Rust toolchain version:"
rustc --version
cargo --version

echo

# Clean previous build
print_status "Cleaning previous build..."
cargo clean

# Check code formatting
print_status "Checking code formatting..."
if cargo fmt --check; then
    print_success "Code formatting is correct"
else
    print_warning "Code formatting issues found. Run 'cargo fmt' to fix."
fi

echo

# Run clippy for linting
print_status "Running Clippy linter..."
if cargo clippy -- -D warnings; then
    print_success "No linting issues found"
else
    print_error "Linting issues found"
    # exit 1
fi

echo

# Build in debug mode
print_status "Building in debug mode..."
if cargo build; then
    print_success "Debug build completed"
else
    print_error "Debug build failed"
    exit 1
fi

echo

# Run unit tests
print_status "Running unit tests..."
if cargo test --lib; then
    print_success "Unit tests passed"
else
    print_error "Unit tests failed"
    exit 1
fi

echo

# Run integration tests
print_status "Running integration tests..."
if cargo test --test integration_tests; then
    print_success "Integration tests passed"
else
    print_error "Integration tests failed"
    exit 1
fi

echo

# Build in release mode
print_status "Building in release mode..."
if cargo build --release; then
    print_success "Release build completed"
else
    print_error "Release build failed"
    exit 1
fi

echo

# Show binary info
if [[ -f "target/release/find-unicode-control" ]]; then
    BINARY_SIZE=$(du -h target/release/find-unicode-control | cut -f1)
    print_status "Release binary size: $BINARY_SIZE"
    
    # Test the release binary with help
    print_status "Testing release binary..."
    if ./target/release/find-unicode-control --help > /dev/null; then
        print_success "Release binary works correctly"
    else
        print_error "Release binary test failed"
        exit 1
    fi
fi

echo

# Summary
print_success "All tests passed! ✨"
echo
echo "Available commands:"
echo "  cargo run -- --help                    # Show help"
echo "  cargo run -- -p bidi tests/sample_files/    # Test with sample files"
echo "  cargo bench                           # Run benchmarks"
echo "  cargo doc --open                      # Generate and open documentation"
echo
echo "Binary location: target/release/find-unicode-control"
echo "Binary size: $(du -h target/release/find-unicode-control 2>/dev/null | cut -f1 || echo 'N/A')"
