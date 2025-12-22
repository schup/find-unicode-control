#!/bin/bash

# Simple test runner for Java unit tests
# This script runs the Java unit tests and provides a summary

echo "Running Java unit tests for find-unicode-control..."
echo "=" "$(printf "%0.s=" {1..60})"

# Run the tests
if ./gradlew clean test; then
    echo
    echo "=" "$(printf "%0.s=" {1..60})"
    echo "Java Test Results Summary:"
    echo "=" "$(printf "%0.s=" {1..60})"
    
    # Parse test results
    total_tests=0
    total_failures=0
    total_errors=0
    
    for xml_file in build/test-results/test/TEST-*.xml; do
        if [[ -f "$xml_file" ]]; then
            class_name=$(basename "$xml_file" .xml | sed 's/TEST-com.example.findunicodecontrol.//')
            tests=$(grep -o 'tests="[0-9]*"' "$xml_file" | cut -d'"' -f2)
            failures=$(grep -o 'failures="[0-9]*"' "$xml_file" | cut -d'"' -f2)
            errors=$(grep -o 'errors="[0-9]*"' "$xml_file" | cut -d'"' -f2)
            
            echo "  $class_name: $tests tests, $failures failures, $errors errors"
            
            total_tests=$((total_tests + tests))
            total_failures=$((total_failures + failures))
            total_errors=$((total_errors + errors))
        fi
    done
    
    echo
    echo "TOTAL: $total_tests tests, $total_failures failures, $total_errors errors"
    echo
    
    if [[ $total_failures -eq 0 && $total_errors -eq 0 ]]; then
        echo "✓ All tests passed!"
        echo
        echo "View detailed HTML report at: file://$(pwd)/build/reports/tests/test/index.html"
        exit 0
    else
        echo "✗ Some tests failed!"
        echo "View detailed HTML report at: file://$(pwd)/build/reports/tests/test/index.html"
        exit 1
    fi
else
    echo "✗ Test execution failed!"
    exit 1
fi
