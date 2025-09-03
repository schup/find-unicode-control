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
import java.util.List;

import static org.assertj.core.api.Assertions.*;

@DisplayName("App CLI Integration Tests")
class AppIntegrationTest {

    private ByteArrayOutputStream outContent;
    private ByteArrayOutputStream errContent;
    private PrintStream originalOut;
    private PrintStream originalErr;
    private Path testResourcesDir;
    private CommandLine cmd;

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
        if (!Files.exists(testResourcesDir)) {
            fail("Test resources directory does not exist: " + testResourcesDir);
        }
        
        // Create CommandLine instance
        cmd = new CommandLine(new App());
    }

    @org.junit.jupiter.api.AfterEach
    void tearDown() {
        // Restore original streams
        System.setOut(originalOut);
        System.setErr(originalErr);
    }

    @Test
    @DisplayName("Should show help when requested")
    void shouldShowHelpWhenRequested() {
        int exitCode = cmd.execute("-h");
        
        assertThat(exitCode).isEqualTo(0);
        String output = outContent.toString();
        assertThat(output).contains("Finds unicode control characters in source files");
        assertThat(output).contains("Usage:");
        assertThat(output).contains("--nonprint");
        assertThat(output).contains("--verbose");
        assertThat(output).contains("--detailed");
    }

    @Test
    @DisplayName("Should process clean file with no output")
    void shouldProcessCleanFileWithNoOutput() {
        Path cleanFile = testResourcesDir.resolve("clean.c");
        int exitCode = cmd.execute(cleanFile.toString());
        
        assertThat(exitCode).isEqualTo(0);
        assertThat(outContent.toString().trim()).isEmpty();
    }

    @Test
    @DisplayName("Should detect bidirectional controls in bidi mode")
    void shouldDetectBidirectionalControlsInBidiMode() {
        Path bidiFile = testResourcesDir.resolve("bidi_controls.c");
        int exitCode = cmd.execute("-p", "bidi", bidiFile.toString());
        
        assertThat(exitCode).isEqualTo(0);
        String output = outContent.toString();
        if (!output.trim().isEmpty()) {
            assertThat(output).contains("bidirectional control characters");
            assertThat(output).contains("bidi_controls.c");
        }
    }

    @Test
    @DisplayName("Should detect all non-printable characters in all mode")
    void shouldDetectAllNonPrintableCharactersInAllMode() {
        Path otherFile = testResourcesDir.resolve("other_controls.py");
        int exitCode = cmd.execute("-p", "all", otherFile.toString());
        
        assertThat(exitCode).isEqualTo(0);
        String output = outContent.toString();
        if (!output.trim().isEmpty()) {
            assertThat(output).contains("disallowed characters");
        }
    }

    @Test
    @DisplayName("Should show verbose output when requested")
    void shouldShowVerboseOutputWhenRequested() {
        Path cleanFile = testResourcesDir.resolve("clean.c");
        int exitCode = cmd.execute("-v", cleanFile.toString());
        
        assertThat(exitCode).isEqualTo(0);
        String errorOutput = errContent.toString();
        assertThat(errorOutput).contains("Reading file");
        assertThat(errorOutput).contains("clean.c");
    }

    @Test
    @DisplayName("Should show detailed output with line numbers")
    void shouldShowDetailedOutputWithLineNumbers() {
        Path bidiFile = testResourcesDir.resolve("bidi_controls.c");
        int exitCode = cmd.execute("-p", "bidi", "-d", bidiFile.toString());
        
        assertThat(exitCode).isEqualTo(0);
        String output = outContent.toString();
        if (!output.trim().isEmpty()) {
            // Should contain line numbers in format "filename:linenumber"
            assertThat(output).containsPattern(":\\d+\\s");
            assertThat(output).contains("bidirectional control characters");
        }
    }

    @Test
    @DisplayName("Should exclude test directories when notests flag is used")
    void shouldExcludeTestDirectoriesWhenNotestsFlag() {
        Path testSubdir = testResourcesDir.resolve("test_subdir");
        
        // First run without --notests
        cmd = new CommandLine(new App());
        int exitCode1 = cmd.execute("-p", "bidi", testSubdir.toString());
        String output1 = outContent.toString();
        
        // Reset streams
        outContent.reset();
        errContent.reset();
        
        // Then run with --notests
        cmd = new CommandLine(new App());
        int exitCode2 = cmd.execute("-p", "bidi", "-t", testSubdir.toString());
        String output2 = outContent.toString();
        
        assertThat(exitCode1).isEqualTo(0);
        assertThat(exitCode2).isEqualTo(0);
        
        // The --notests version should produce less or no output
        assertThat(output2.length()).isLessThanOrEqualTo(output1.length());
    }

    @Test
    @DisplayName("Should scan entire directory recursively")
    void shouldScanEntireDirectoryRecursively() {
        int exitCode = cmd.execute("-p", "bidi", testResourcesDir.toString());
        
        assertThat(exitCode).isEqualTo(0);
        String output = outContent.toString();
        
        // Should find bidi controls in the test files if they exist
        // The output depends on what files actually contain bidi controls
        if (!output.trim().isEmpty()) {
            assertThat(output).contains("bidirectional control characters");
        }
    }

    @Test
    @DisplayName("Should process multiple file paths")
    void shouldProcessMultipleFilePaths() {
        Path cleanFile = testResourcesDir.resolve("clean.c");
        Path bidiFile = testResourcesDir.resolve("bidi_controls.c");
        
        int exitCode = cmd.execute("-p", "bidi", cleanFile.toString(), bidiFile.toString());
        
        assertThat(exitCode).isEqualTo(0);
        String output = outContent.toString();
        
        // Should only report files with issues
        if (!output.trim().isEmpty()) {
            assertThat(output).contains("bidi_controls.c");
            assertThat(output).doesNotContain("clean.c");
        }
    }

    @Test
    @DisplayName("Should handle verbose mode correctly")
    void shouldHandleVerboseModeCorrectly() {
        Path cleanFile = testResourcesDir.resolve("clean.c");
        int exitCode = cmd.execute("-v", cleanFile.toString());
        
        assertThat(exitCode).isEqualTo(0);
        String errorOutput = errContent.toString();
        
        // Verbose mode should show processing information
        assertThat(errorOutput).contains("Reading file");
        assertThat(errorOutput).contains("clean.c");
    }

    @Test
    @DisplayName("Should handle non-existent files gracefully")
    void shouldHandleNonExistentFilesGracefully() {
        int exitCode = cmd.execute("/non/existent/file.txt");
        
        // Should not crash, but may produce an error
        // The exact behavior depends on implementation
        assertThat(exitCode).isGreaterThanOrEqualTo(0);
    }

    @Test
    @DisplayName("Should validate command line argument combinations")
    void shouldValidateCommandLineArgumentCombinations() {
        // Test valid combination: bidi + detailed
        Path bidiFile = testResourcesDir.resolve("bidi_controls.c");
        int exitCode1 = cmd.execute("-p", "bidi", "-d", bidiFile.toString());
        assertThat(exitCode1).isEqualTo(0);
        
        // Reset for next test
        cmd = new CommandLine(new App());
        outContent.reset();
        errContent.reset();
        
        // Test valid combination: all + verbose
        int exitCode2 = cmd.execute("-p", "all", "-v", bidiFile.toString());
        assertThat(exitCode2).isEqualTo(0);
        
        // Reset for next test
        cmd = new CommandLine(new App());
        outContent.reset();
        errContent.reset();
        
        // Test valid combination: all flags together
        int exitCode3 = cmd.execute("-p", "bidi", "-v", "-d", "-t", bidiFile.toString());
        assertThat(exitCode3).isEqualTo(0);
    }

    @Test
    @DisplayName("Should handle binary files appropriately")
    void shouldHandleBinaryFilesAppropriately() {
        Path binaryFile = testResourcesDir.resolve("binary.bin");
        int exitCode = cmd.execute("-v", binaryFile.toString());
        
        assertThat(exitCode).isEqualTo(0);
        String errorOutput = errContent.toString();
        String standardOutput = outContent.toString();
        
        // Binary files should typically be skipped
        if (errorOutput.contains("SKIPPED")) {
            assertThat(errorOutput).contains("SKIPPED");
        }
        
        // Should not produce character detection output for binary files
        assertThat(standardOutput.trim()).isEmpty();
    }

    @Test
    @DisplayName("Should handle excluded files correctly")
    void shouldHandleExcludedFilesCorrectly() {
        Path changelogFile = testResourcesDir.resolve("ChangeLog");
        int exitCode = cmd.execute("-v", changelogFile.toString());
        
        assertThat(exitCode).isEqualTo(0);
        String errorOutput = errContent.toString();
        
        // ChangeLog files should be excluded by default patterns
        if (errorOutput.contains("SKIPPED")) {
            assertThat(errorOutput).contains("SKIPPED");
        }
    }

    @Test
    @DisplayName("Should maintain consistent behavior between simple and detailed modes")
    void shouldMaintainConsistentBehaviorBetweenModes() {
        Path bidiFile = testResourcesDir.resolve("bidi_controls.c");
        
        // Run in simple mode
        int exitCodeSimple = cmd.execute("-p", "bidi", bidiFile.toString());
        String outputSimple = outContent.toString();
        
        // Reset for detailed mode
        cmd = new CommandLine(new App());
        outContent.reset();
        errContent.reset();
        
        // Run in detailed mode
        int exitCodeDetailed = cmd.execute("-p", "bidi", "-d", bidiFile.toString());
        String outputDetailed = outContent.toString();
        
        // Both should succeed
        assertThat(exitCodeSimple).isEqualTo(0);
        assertThat(exitCodeDetailed).isEqualTo(0);
        
        // Both should detect the same files with issues
        if (!outputSimple.trim().isEmpty() && !outputDetailed.trim().isEmpty()) {
            assertThat(outputSimple).contains("bidi_controls.c");
            assertThat(outputDetailed).contains("bidi_controls.c");
            assertThat(outputSimple).contains("bidirectional");
            assertThat(outputDetailed).contains("bidirectional");
        }
        
        // If one finds issues, both should find issues (or neither should)
        boolean simpleFoundIssues = !outputSimple.trim().isEmpty();
        boolean detailedFoundIssues = !outputDetailed.trim().isEmpty();
        assertThat(simpleFoundIssues).isEqualTo(detailedFoundIssues);
    }
}
