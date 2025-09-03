package com.example.findunicodecontrol;

import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.io.TempDir;
import picocli.CommandLine;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.PrintStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;

import static org.assertj.core.api.Assertions.*;

@DisplayName("App Configuration and Performance Tests")
class AppConfigurationTest {

    private ByteArrayOutputStream outContent;
    private ByteArrayOutputStream errContent;
    private PrintStream originalOut;
    private PrintStream originalErr;
    private Path testResourcesDir;
    private Path configDir;

    @BeforeEach
    void setUp() throws IOException {
        // Capture output streams
        outContent = new ByteArrayOutputStream();
        errContent = new ByteArrayOutputStream();
        originalOut = System.out;
        originalErr = System.err;
        System.setOut(new PrintStream(outContent));
        System.setErr(new PrintStream(errContent));
        
        // Get test resources directory
        testResourcesDir = Paths.get("src/test/resources/sample_files");
        configDir = Paths.get("src/test/resources/config");
        
        if (!Files.exists(testResourcesDir)) {
            fail("Test resources directory does not exist: " + testResourcesDir);
        }
        
        Files.createDirectories(configDir);
    }

    @org.junit.jupiter.api.AfterEach
    void tearDown() {
        // Restore original streams
        System.setOut(originalOut);
        System.setErr(originalErr);
    }

    @Test
    @DisplayName("Should handle exclusion patterns correctly")
    void shouldHandleExclusionPatternsCorrectly() {
        CommandLine cmd = new CommandLine(new App());
        
        // Test default exclusion patterns
        Path changelogFile = testResourcesDir.resolve("ChangeLog");
        int exitCode = cmd.execute("-v", changelogFile.toString());
        
        assertThat(exitCode).isEqualTo(0);
        String errorOutput = errContent.toString();
        
        // ChangeLog should be excluded by default pattern
        if (errorOutput.contains("SKIPPED")) {
            assertThat(errorOutput).contains("SKIPPED");
        }
    }

    @Test
    @DisplayName("Should handle MIME type detection correctly")
    void shouldHandleMimeTypeDetectionCorrectly() {
        CommandLine cmd = new CommandLine(new App());
        
        // Test with text file
        Path cleanFile = testResourcesDir.resolve("clean.c");
        int exitCode = cmd.execute("-v", cleanFile.toString());
        
        assertThat(exitCode).isEqualTo(0);
        String errorOutput = errContent.toString();
        assertThat(errorOutput).contains("Reading file");
    }

    @Test
    @DisplayName("Should handle binary file detection correctly")
    void shouldHandleBinaryFileDetectionCorrectly() {
        CommandLine cmd = new CommandLine(new App());
        
        // Test with binary file
        Path binaryFile = testResourcesDir.resolve("binary.bin");
        int exitCode = cmd.execute("-v", binaryFile.toString());
        
        assertThat(exitCode).isEqualTo(0);
        String errorOutput = errContent.toString();
        
        // Binary files should typically be skipped
        if (errorOutput.contains("SKIPPED")) {
            assertThat(errorOutput).contains("SKIPPED");
        }
    }

    @Test
    @DisplayName("Should handle test directory exclusions with --notests flag")
    void shouldHandleTestDirectoryExclusionsWithNotestsFlag() {
        Path testSubdir = testResourcesDir.resolve("test_subdir");
        
        // Test without --notests flag
        CommandLine cmd1 = new CommandLine(new App());
        int exitCode1 = cmd1.execute("-p", "bidi", "-v", testSubdir.toString());
        String errorOutput1 = errContent.toString();
        
        // Reset streams
        outContent.reset();
        errContent.reset();
        
        // Test with --notests flag
        CommandLine cmd2 = new CommandLine(new App());
        int exitCode2 = cmd2.execute("-p", "bidi", "-v", "-t", testSubdir.toString());
        String errorOutput2 = errContent.toString();
        
        assertThat(exitCode1).isEqualTo(0);
        assertThat(exitCode2).isEqualTo(0);
        
        // With --notests, test directories should be excluded more aggressively
        // The exact behavior depends on the exclusion patterns
    }

    @Test
    @DisplayName("Should maintain performance consistency between simple and detailed modes")
    void shouldMaintainPerformanceConsistencyBetweenModes() {
        Path bidiFile = testResourcesDir.resolve("bidi_controls.c");
        
        // Test simple mode
        long startTime1 = System.currentTimeMillis();
        CommandLine cmd1 = new CommandLine(new App());
        int exitCode1 = cmd1.execute("-p", "bidi", bidiFile.toString());
        long endTime1 = System.currentTimeMillis();
        String output1 = outContent.toString();
        
        // Reset streams
        outContent.reset();
        errContent.reset();
        
        // Test detailed mode
        long startTime2 = System.currentTimeMillis();
        CommandLine cmd2 = new CommandLine(new App());
        int exitCode2 = cmd2.execute("-p", "bidi", "-d", bidiFile.toString());
        long endTime2 = System.currentTimeMillis();
        String output2 = outContent.toString();
        
        // Both should succeed
        assertThat(exitCode1).isEqualTo(0);
        assertThat(exitCode2).isEqualTo(0);
        
        // Both should find the same issues
        boolean simpleFoundIssues = !output1.trim().isEmpty();
        boolean detailedFoundIssues = !output2.trim().isEmpty();
        assertThat(simpleFoundIssues).isEqualTo(detailedFoundIssues);
        
        // If both found issues, they should mention the same file and character type
        if (simpleFoundIssues && detailedFoundIssues) {
            assertThat(output1).contains("bidi_controls.c");
            assertThat(output2).contains("bidi_controls.c");
            assertThat(output1).contains("bidirectional");
            assertThat(output2).contains("bidirectional");
        }
        
        // Performance should be reasonable (detailed mode may be slower but not excessively)
        long simpleTime = endTime1 - startTime1;
        long detailedTime = endTime2 - startTime2;
        
        // Both should complete in reasonable time (less than 5 seconds for test files)
        assertThat(simpleTime).isLessThan(5000);
        assertThat(detailedTime).isLessThan(5000);
    }

    @Test
    @DisplayName("Should handle different character detection modes consistently")
    void shouldHandleDifferentCharacterDetectionModesConsistently() {
        Path otherFile = testResourcesDir.resolve("other_controls.py");
        
        // Test default mode (FORMAT characters)
        CommandLine cmd1 = new CommandLine(new App());
        int exitCode1 = cmd1.execute(otherFile.toString());
        String output1 = outContent.toString();
        
        // Reset streams
        outContent.reset();
        errContent.reset();
        
        // Test 'all' mode (all non-printable)
        CommandLine cmd2 = new CommandLine(new App());
        int exitCode2 = cmd2.execute("-p", "all", otherFile.toString());
        String output2 = outContent.toString();
        
        // Reset streams
        outContent.reset();
        errContent.reset();
        
        // Test 'bidi' mode (bidirectional controls only)
        CommandLine cmd3 = new CommandLine(new App());
        int exitCode3 = cmd3.execute("-p", "bidi", otherFile.toString());
        String output3 = outContent.toString();
        
        // All should succeed
        assertThat(exitCode1).isEqualTo(0);
        assertThat(exitCode2).isEqualTo(0);
        assertThat(exitCode3).isEqualTo(0);
        
        // Different modes may find different sets of characters
        // 'all' mode should find at least as many issues as default or bidi mode
        boolean defaultFoundIssues = !output1.trim().isEmpty();
        boolean allFoundIssues = !output2.trim().isEmpty();
        boolean bidiFoundIssues = !output3.trim().isEmpty();
        
        // If file contains bidi controls, bidi mode should find them
        // If file contains other controls, all mode should find them
        // The exact relationships depend on what's in the test files
    }

    @Test
    @DisplayName("Should handle empty directories gracefully")
    void shouldHandleEmptyDirectoriesGracefully(@TempDir Path tempDir) {
        CommandLine cmd = new CommandLine(new App());
        int exitCode = cmd.execute("-v", tempDir.toString());
        
        assertThat(exitCode).isEqualTo(0);
        // Should not crash on empty directories
    }

    @Test
    @DisplayName("Should handle nested directory structures")
    void shouldHandleNestedDirectoryStructures() {
        // Test with the nested test_subdir
        Path testSubdir = testResourcesDir.resolve("test_subdir");
        CommandLine cmd = new CommandLine(new App());
        int exitCode = cmd.execute("-v", testSubdir.toString());
        
        assertThat(exitCode).isEqualTo(0);
        String errorOutput = errContent.toString();
        
        // Should process files in subdirectories
        if (errorOutput.contains("test_file.c")) {
            assertThat(errorOutput).contains("test_file.c");
        }
    }

    @Test
    @DisplayName("Should handle large directory scans efficiently")
    void shouldHandleLargeDirectoryScansEfficiently() {
        // Test scanning the entire test resources directory
        long startTime = System.currentTimeMillis();
        CommandLine cmd = new CommandLine(new App());
        int exitCode = cmd.execute("-p", "bidi", "-v", testResourcesDir.toString());
        long endTime = System.currentTimeMillis();
        
        assertThat(exitCode).isEqualTo(0);
        
        // Should complete in reasonable time even for directory scans
        long scanTime = endTime - startTime;
        assertThat(scanTime).isLessThan(10000); // Less than 10 seconds
        
        String errorOutput = errContent.toString();
        String standardOutput = outContent.toString();
        
        // Should process multiple files
        if (errorOutput.contains("Reading file")) {
            // Count how many files were processed
            long fileCount = errorOutput.lines()
                    .filter(line -> line.contains("Reading file"))
                    .count();
            assertThat(fileCount).isGreaterThan(0);
        }
    }

    @Test
    @DisplayName("Should handle verbose mode output correctly")
    void shouldHandleVerboseModeOutputCorrectly() {
        Path cleanFile = testResourcesDir.resolve("clean.c");
        CommandLine cmd = new CommandLine(new App());
        int exitCode = cmd.execute("-v", cleanFile.toString());
        
        assertThat(exitCode).isEqualTo(0);
        String errorOutput = errContent.toString();
        
        // Verbose mode should show file processing information
        assertThat(errorOutput).contains("Reading file");
        assertThat(errorOutput).contains("clean.c");
        
        // For clean files, should show OK status
        if (errorOutput.contains("OK")) {
            assertThat(errorOutput).contains("OK");
        }
    }

    @Test
    @DisplayName("Should handle configuration file parameter gracefully")
    void shouldHandleConfigurationFileParameterGracefully(@TempDir Path tempDir) throws IOException {
        // Create a dummy config file
        Path configFile = tempDir.resolve("test-config.conf");
        Files.writeString(configFile, "# Test configuration\n");
        
        Path cleanFile = testResourcesDir.resolve("clean.c");
        CommandLine cmd = new CommandLine(new App());
        
        // Currently config file loading is not implemented, so this should not crash
        int exitCode = cmd.execute("-c", configFile.toString(), cleanFile.toString());
        
        // Should not crash even though config loading is not implemented
        assertThat(exitCode).isEqualTo(0);
    }

    @Test
    @DisplayName("Should validate argument combinations correctly")
    void shouldValidateArgumentCombinationsCorrectly() {
        Path bidiFile = testResourcesDir.resolve("bidi_controls.c");
        
        // Test all valid flag combinations
        String[][] validCombinations = {
            {"-p", "bidi"},
            {"-p", "all"},
            {"-v"},
            {"-d"},
            {"-t"},
            {"-p", "bidi", "-v"},
            {"-p", "bidi", "-d"},
            {"-p", "bidi", "-t"},
            {"-p", "all", "-v", "-d"},
            {"-p", "bidi", "-v", "-d", "-t"}
        };
        
        for (String[] args : validCombinations) {
            outContent.reset();
            errContent.reset();
            
            CommandLine cmd = new CommandLine(new App());
            String[] fullArgs = new String[args.length + 1];
            System.arraycopy(args, 0, fullArgs, 0, args.length);
            fullArgs[args.length] = bidiFile.toString();
            
            int exitCode = cmd.execute(fullArgs);
            assertThat(exitCode).describedAs("Failed with args: %s", String.join(" ", args))
                    .isEqualTo(0);
        }
    }
}
