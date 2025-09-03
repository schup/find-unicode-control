#!/usr/bin/env python3
"""Simple test runner for find_unicode_control2.py tests"""

import sys
import os
import subprocess

def run_tests():
    """Run all tests for find_unicode_control2.py"""
    test_dir = os.path.dirname(os.path.abspath(__file__))
    test_file = os.path.join(test_dir, 'test_find_unicode_control.py')
    
    print("Running tests for find_unicode_control2.py...")
    print("=" * 60)
    
    # Run the test file
    result = subprocess.run([sys.executable, test_file], cwd=test_dir)
    
    if result.returncode == 0:
        print("\n" + "=" * 60)
        print("All tests passed!")
    else:
        print("\n" + "=" * 60)
        print("Some tests failed!")
        
    return result.returncode

if __name__ == '__main__':
    sys.exit(run_tests())
