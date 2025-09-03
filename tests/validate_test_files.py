#!/usr/bin/env python3
"""Validate that test files contain the expected Unicode characters"""

import sys
import os

def validate_file_contains_chars(filepath, expected_chars, description):
    """Validate that a file contains expected Unicode characters"""
    print(f"Validating {filepath} ({description})...")
    
    try:
        with open(filepath, 'rb') as f:
            content = f.read()
        
        found_chars = []
        for char_code, char_name in expected_chars:
            char_bytes = chr(char_code).encode('utf-8')
            if char_bytes in content:
                found_chars.append((char_code, char_name))
        
        if found_chars:
            print(f"  ✅ Found {len(found_chars)} expected characters:")
            for char_code, char_name in found_chars:
                print(f"     U+{char_code:04X} ({char_name})")
        else:
            print(f"  ❌ No expected characters found")
            
        return len(found_chars) > 0
        
    except Exception as e:
        print(f"  ❌ Error reading file: {e}")
        return False

def main():
    """Main validation function"""
    test_dir = os.path.dirname(__file__)
    sample_files_dir = os.path.join(test_dir, 'sample_files')
    
    print("Validating Unicode control characters in test files")
    print("=" * 60)
    
    all_passed = True
    
    # Test bidi_controls.c - should contain bidirectional control characters
    bidi_chars = [
        (0x202a, "LEFT-TO-RIGHT EMBEDDING"),
        (0x202b, "RIGHT-TO-LEFT EMBEDDING"),
        (0x202c, "POP DIRECTIONAL FORMATTING"),
        (0x202d, "LEFT-TO-RIGHT OVERRIDE"),
        (0x202e, "RIGHT-TO-LEFT OVERRIDE"),
        (0x2066, "LEFT-TO-RIGHT ISOLATE"),
        (0x2067, "RIGHT-TO-LEFT ISOLATE"),
        (0x2068, "FIRST STRONG ISOLATE"),
        (0x2069, "POP DIRECTIONAL ISOLATE"),
    ]
    
    result = validate_file_contains_chars(
        os.path.join(sample_files_dir, 'bidi_controls.c'),
        bidi_chars,
        "bidirectional control characters"
    )
    all_passed = all_passed and result
    
    # Test other_controls.py - should contain other Unicode control characters
    other_chars = [
        (0x200B, "ZERO WIDTH SPACE"),
        (0x00AD, "SOFT HYPHEN"),
    ]
    
    result = validate_file_contains_chars(
        os.path.join(sample_files_dir, 'other_controls.py'),
        other_chars,
        "other Unicode control characters"
    )
    all_passed = all_passed and result
    
    # Test clean.c - should contain NO control characters
    print(f"Validating {os.path.join(sample_files_dir, 'clean.c')} (should be clean)...")
    try:
        with open(os.path.join(sample_files_dir, 'clean.c'), 'rb') as f:
            content = f.read()
        
        # Check for any of the problematic characters
        found_problems = []
        all_test_chars = bidi_chars + other_chars
        for char_code, char_name in all_test_chars:
            char_bytes = chr(char_code).encode('utf-8')
            if char_bytes in content:
                found_problems.append((char_code, char_name))
        
        if found_problems:
            print(f"  ❌ Clean file contains unexpected characters:")
            for char_code, char_name in found_problems:
                print(f"     U+{char_code:04X} ({char_name})")
            all_passed = False
        else:
            print(f"  ✅ Clean file contains no control characters")
            
    except Exception as e:
        print(f"  ❌ Error reading clean file: {e}")
        all_passed = False
    
    print("\n" + "=" * 60)
    if all_passed:
        print("✅ All test files are properly configured!")
        return 0
    else:
        print("❌ Some test files have issues!")
        return 1

if __name__ == '__main__':
    sys.exit(main())
