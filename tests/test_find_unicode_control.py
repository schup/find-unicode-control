#!/usr/bin/env python3
"""Test suite for find_unicode_control2.py"""

import unittest
import sys
import os
import tempfile
import subprocess
import shutil
from io import StringIO
from contextlib import contextmanager

# Add the parent directory to the path so we can import the module
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

# Import the module under test
import find_unicode_control2 as fuc

class TestFindUnicodeControl(unittest.TestCase):
    """Test cases for find_unicode_control2.py"""

    def setUp(self):
        """Set up test fixtures"""
        self.test_dir = os.path.join(os.path.dirname(__file__), 'sample_files')
        self.original_verbose = fuc.verbose_mode
        # Ensure detailed_mode exists as a global in the module
        if not hasattr(fuc, 'detailed_mode'):
            fuc.detailed_mode = False
        self.original_detailed = fuc.detailed_mode
        
    def tearDown(self):
        """Clean up after tests"""
        fuc.verbose_mode = self.original_verbose
        fuc.detailed_mode = self.original_detailed

    @contextmanager
    def captured_output(self):
        """Context manager to capture stdout and stderr"""
        new_out, new_err = StringIO(), StringIO()
        old_out, old_err = sys.stdout, sys.stderr
        try:
            sys.stdout, sys.stderr = new_out, new_err
            yield sys.stdout, sys.stderr
        finally:
            sys.stdout, sys.stderr = old_out, old_err

    def test_unicode_function_python2_vs_3(self):
        """Test that _unicode function works correctly for both Python versions"""
        test_string = "Hello, World!"
        if sys.version_info[0] == 2:
            # Python 2 specific tests
            result = fuc._unicode(test_string.encode('utf-8'), 'utf-8')
            self.assertIsInstance(result, unicode)
        else:
            # Python 3 specific tests
            result = fuc._unicode(test_string, 'utf-8')
            self.assertEqual(result, test_string)
            
            # Test with bytes
            result = fuc._unicode(test_string.encode('utf-8'), 'utf-8')
            self.assertEqual(result, test_string)

    def test_should_read_clean_file(self):
        """Test should_read function with clean text file"""
        clean_file = os.path.join(self.test_dir, 'clean.c')
        self.assertTrue(fuc.should_read(clean_file))

    def test_should_read_excluded_file(self):
        """Test should_read function with excluded file patterns"""
        changelog_file = os.path.join(self.test_dir, 'ChangeLog')
        self.assertFalse(fuc.should_read(changelog_file))

    def test_should_read_binary_file(self):
        """Test should_read function with binary file"""
        binary_file = os.path.join(self.test_dir, 'binary.bin')
        # This might return True or False depending on file command output
        # The important thing is that it doesn't crash
        result = fuc.should_read(binary_file)
        self.assertIsInstance(result, bool)

    def test_getfiletext_clean_file(self):
        """Test getfiletext function with clean file"""
        clean_file = os.path.join(self.test_dir, 'clean.c')
        # Test simple mode
        fuc.detailed_mode = False
        text = fuc.getfiletext(clean_file)
        self.assertIsInstance(text, set)
        self.assertGreater(len(text), 0)

    def test_getfiletext_detailed_mode(self):
        """Test getfiletext function in detailed mode"""
        clean_file = os.path.join(self.test_dir, 'clean.c')
        fuc.detailed_mode = True
        text = fuc.getfiletext(clean_file)
        self.assertIsInstance(text, list)
        self.assertGreater(len(text), 0)

    def test_analyze_text_no_controls(self):
        """Test analyze_text function with text containing no control characters"""
        clean_file = os.path.join(self.test_dir, 'clean.c')
        fuc.detailed_mode = False
        text = fuc.getfiletext(clean_file)
        
        # Test with bidi controls (should find none)
        bidi_controls = set([fuc._chr(0x202a), fuc._chr(0x202b), fuc._chr(0x202c), 
                            fuc._chr(0x202d), fuc._chr(0x202e), fuc._chr(0x2066), 
                            fuc._chr(0x2067), fuc._chr(0x2068), fuc._chr(0x2069)])
        
        with self.captured_output() as (out, err):
            fuc.analyze_text(clean_file, text, bidi_controls, 'bidirectional control characters')
            
        output = out.getvalue()
        self.assertEqual(output.strip(), '')  # Should be no output for clean file

    def test_analyze_text_with_controls(self):
        """Test analyze_text function with text containing control characters"""
        bidi_file = os.path.join(self.test_dir, 'bidi_controls.c')
        fuc.detailed_mode = False
        text = fuc.getfiletext(bidi_file)
        
        # Test with bidi controls
        bidi_controls = set([fuc._chr(0x202a), fuc._chr(0x202b), fuc._chr(0x202c), 
                            fuc._chr(0x202d), fuc._chr(0x202e), fuc._chr(0x2066), 
                            fuc._chr(0x2067), fuc._chr(0x2068), fuc._chr(0x2069)])
        
        with self.captured_output() as (out, err):
            fuc.analyze_text(bidi_file, text, bidi_controls, 'bidirectional control characters')
            
        output = out.getvalue()
        self.assertIn('bidirectional control characters', output)

    def test_nonprint_unicode_function(self):
        """Test nonprint_unicode function with various characters"""
        # Test regular ASCII character
        self.assertFalse(fuc.nonprint_unicode('a'))
        
        # Test ASCII control character (should be False)
        self.assertFalse(fuc.nonprint_unicode('\t'))
        
        # Test Unicode control character (should be True)
        self.assertTrue(fuc.nonprint_unicode(fuc._chr(0x200B)))  # Zero Width Space

    def test_analyze_file_clean(self):
        """Test analyze_file function with clean file"""
        clean_file = os.path.join(self.test_dir, 'clean.c')
        
        # Test with bidi controls
        bidi_controls = set([fuc._chr(0x202a), fuc._chr(0x202b), fuc._chr(0x202c), 
                            fuc._chr(0x202d), fuc._chr(0x202e), fuc._chr(0x2066), 
                            fuc._chr(0x2067), fuc._chr(0x2068), fuc._chr(0x2069)])
        
        with self.captured_output() as (out, err):
            fuc.analyze_file(clean_file, bidi_controls, 'bidirectional control characters')
            
        output = out.getvalue()
        self.assertEqual(output.strip(), '')  # Should be no output for clean file

    def test_analyze_file_with_controls(self):
        """Test analyze_file function with file containing control characters"""
        bidi_file = os.path.join(self.test_dir, 'bidi_controls.c')
        
        # Test with bidi controls
        bidi_controls = set([fuc._chr(0x202a), fuc._chr(0x202b), fuc._chr(0x202c), 
                            fuc._chr(0x202d), fuc._chr(0x202e), fuc._chr(0x2066), 
                            fuc._chr(0x2067), fuc._chr(0x2068), fuc._chr(0x2069)])
        
        with self.captured_output() as (out, err):
            fuc.analyze_file(bidi_file, bidi_controls, 'bidirectional control characters')
            
        output = out.getvalue()
        self.assertIn('bidirectional control characters', output)

class TestFindUnicodeControlIntegration(unittest.TestCase):
    """Integration tests for find_unicode_control2.py command line interface"""

    def setUp(self):
        """Set up test fixtures"""
        self.test_dir = os.path.join(os.path.dirname(__file__), 'sample_files')
        self.script_path = os.path.join(os.path.dirname(os.path.dirname(__file__)), 
                                       'find_unicode_control2.py')

    def run_script(self, args):
        """Helper method to run the script with given arguments"""
        cmd = [sys.executable, self.script_path] + args
        try:
            result = subprocess.run(cmd, capture_output=True, text=True, timeout=30)
            return result
        except subprocess.TimeoutExpired:
            self.fail("Script execution timed out")

    def test_script_help(self):
        """Test script help output"""
        result = self.run_script(['-h'])
        self.assertEqual(result.returncode, 0)
        self.assertIn('Look for Unicode control characters', result.stdout)

    def test_script_clean_file(self):
        """Test script with clean file (should produce no output)"""
        clean_file = os.path.join(self.test_dir, 'clean.c')
        result = self.run_script([clean_file])
        self.assertEqual(result.returncode, 0)
        self.assertEqual(result.stdout.strip(), '')

    def test_script_bidi_mode(self):
        """Test script in bidirectional mode"""
        bidi_file = os.path.join(self.test_dir, 'bidi_controls.c')
        result = self.run_script(['-p', 'bidi', bidi_file])
        self.assertEqual(result.returncode, 0)
        self.assertIn('bidirectional control characters', result.stdout)

    def test_script_all_mode(self):
        """Test script in all non-printable mode"""
        other_file = os.path.join(self.test_dir, 'other_controls.py')
        result = self.run_script(['-p', 'all', other_file])
        self.assertEqual(result.returncode, 0)
        # Should find control characters
        self.assertIn('disallowed characters', result.stdout)

    def test_script_verbose_mode(self):
        """Test script in verbose mode"""
        clean_file = os.path.join(self.test_dir, 'clean.c')
        result = self.run_script(['-v', clean_file])
        self.assertEqual(result.returncode, 0)
        self.assertIn('Reading file', result.stderr)

    def test_script_detailed_mode(self):
        """Test script in detailed mode"""
        bidi_file = os.path.join(self.test_dir, 'bidi_controls.c')
        result = self.run_script(['-p', 'bidi', '-d', bidi_file])
        self.assertEqual(result.returncode, 0)
        # Should show line numbers
        if result.stdout.strip():
            self.assertRegex(result.stdout, r':\d+\s')

    def test_script_notests_flag(self):
        """Test script with --notests flag"""
        test_dir = os.path.join(self.test_dir, 'test_subdir')
        
        # First run without --notests (should find the file)
        result1 = self.run_script(['-p', 'bidi', test_dir])
        
        # Then run with --notests (should skip test files)
        result2 = self.run_script(['-p', 'bidi', '-t', test_dir])
        
        # The --notests version should produce less or no output
        self.assertLessEqual(len(result2.stdout), len(result1.stdout))

    def test_script_directory_scanning(self):
        """Test script scanning entire directory"""
        result = self.run_script(['-p', 'bidi', self.test_dir])
        self.assertEqual(result.returncode, 0)
        # Should find bidi controls in the test files
        self.assertIn('bidirectional control characters', result.stdout)

    def test_script_multiple_paths(self):
        """Test script with multiple file paths"""
        clean_file = os.path.join(self.test_dir, 'clean.c')
        bidi_file = os.path.join(self.test_dir, 'bidi_controls.c')
        result = self.run_script(['-p', 'bidi', clean_file, bidi_file])
        self.assertEqual(result.returncode, 0)
        # Should only report the file with bidi controls
        self.assertIn('bidi_controls.c', result.stdout)
        self.assertNotIn('clean.c', result.stdout)

class TestConfigurationFile(unittest.TestCase):
    """Test configuration file functionality"""

    def setUp(self):
        """Set up test fixtures"""
        self.test_dir = os.path.join(os.path.dirname(__file__), 'sample_files')
        self.config_dir = os.path.join(os.path.dirname(__file__), 'config')
        self.script_path = os.path.join(os.path.dirname(os.path.dirname(__file__)), 
                                       'find_unicode_control2.py')

    def run_script(self, args):
        """Helper method to run the script with given arguments"""
        cmd = [sys.executable, self.script_path] + args
        try:
            result = subprocess.run(cmd, capture_output=True, text=True, timeout=30)
            return result
        except subprocess.TimeoutExpired:
            self.fail("Script execution timed out")

    def test_config_file_exclusions(self):
        """Test configuration file with custom exclusions"""
        # Create a config file that excludes .c files
        config_file = os.path.join(self.config_dir, 'test_config.py')
        with open(config_file, 'w') as f:
            f.write("scan_exclude = [r'\\.c$']\n")
        
        try:
            # Run with config file
            result = self.run_script(['-p', 'bidi', '-c', config_file, self.test_dir])
            self.assertEqual(result.returncode, 0)
            
            # Should not find any .c files
            self.assertNotIn('bidi_controls.c', result.stdout)
            self.assertNotIn('clean.c', result.stdout)
            
        finally:
            # Clean up
            if os.path.exists(config_file):
                os.remove(config_file)

    def test_config_file_mime_exclusions(self):
        """Test configuration file with MIME type exclusions"""
        # Create a config file that excludes certain MIME types
        config_file = os.path.join(self.config_dir, 'mime_config.py')
        with open(config_file, 'w') as f:
            f.write("scan_exclude_mime = [r'text/x-python$']\n")
        
        try:
            # Run with config file
            result = self.run_script(['-p', 'all', '-c', config_file, self.test_dir])
            self.assertEqual(result.returncode, 0)
            
            # Behavior depends on how file command identifies Python files
            # Just ensure the script runs without error
            
        finally:
            # Clean up
            if os.path.exists(config_file):
                os.remove(config_file)

class TestPerformanceComparison(unittest.TestCase):
    """Test that simple and detailed modes produce consistent results"""

    def setUp(self):
        """Set up test fixtures"""
        self.test_dir = os.path.join(os.path.dirname(__file__), 'sample_files')
        self.script_path = os.path.join(os.path.dirname(os.path.dirname(__file__)), 
                                       'find_unicode_control2.py')

    def run_script(self, args):
        """Helper method to run the script with given arguments"""
        cmd = [sys.executable, self.script_path] + args
        try:
            result = subprocess.run(cmd, capture_output=True, text=True, timeout=30)
            return result
        except subprocess.TimeoutExpired:
            self.fail("Script execution timed out")

    def test_simple_vs_detailed_consistency(self):
        """Test that simple and detailed modes find the same files with issues"""
        bidi_file = os.path.join(self.test_dir, 'bidi_controls.c')
        
        # Run in simple mode
        result_simple = self.run_script(['-p', 'bidi', bidi_file])
        
        # Run in detailed mode
        result_detailed = self.run_script(['-p', 'bidi', '-d', bidi_file])
        
        # Both should succeed
        self.assertEqual(result_simple.returncode, 0)
        self.assertEqual(result_detailed.returncode, 0)
        
        # Both should detect the same file has issues
        if result_simple.stdout.strip():
            self.assertIn('bidi_controls.c', result_simple.stdout)
            self.assertIn('bidi_controls.c', result_detailed.stdout)
        
        # Both should mention bidirectional control characters
        if result_simple.stdout.strip():
            self.assertIn('bidirectional', result_simple.stdout)
            self.assertIn('bidirectional', result_detailed.stdout)

if __name__ == '__main__':
    # Create test suite
    loader = unittest.TestLoader()
    suite = unittest.TestSuite()
    
    # Add all test classes
    suite.addTests(loader.loadTestsFromTestCase(TestFindUnicodeControl))
    suite.addTests(loader.loadTestsFromTestCase(TestFindUnicodeControlIntegration))
    suite.addTests(loader.loadTestsFromTestCase(TestConfigurationFile))
    suite.addTests(loader.loadTestsFromTestCase(TestPerformanceComparison))
    
    # Run tests
    runner = unittest.TextTestRunner(verbosity=2)
    result = runner.run(suite)
    
    # Exit with non-zero code if tests failed
    sys.exit(0 if result.wasSuccessful() else 1)
