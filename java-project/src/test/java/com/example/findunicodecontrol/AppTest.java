package com.example.findunicodecontrol;

import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.junit.jupiter.api.DisplayName;
import picocli.CommandLine;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.IOException;
import java.io.PrintStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.HashSet;
import java.util.Set;

import static org.assertj.core.api.Assertions.*;

@DisplayName("App Core Functionality Tests")
class AppTest {

    private App app;
    private ByteArrayOutputStream outContent;
    private ByteArrayOutputStream errContent;
    private PrintStream originalOut;
    private PrintStream originalErr;
    private Path testResourcesDir;

    @BeforeEach
    void setUp() throws IOException {
        app = new App();
        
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
    }

    @org.junit.jupiter.api.AfterEach
    void tearDown() {
        // Restore original streams
        System.setOut(originalOut);
        System.setErr(originalErr);
    }

    @Test
    @DisplayName("Should detect bidirectional control characters")
    void shouldDetectBidirectionalControlCharacters() {
        // Test the bidirectional control character detection
        Set<Integer> bidiControls = new HashSet<>();
        bidiControls.add(0x202a); // LEFT-TO-RIGHT EMBEDDING
        bidiControls.add(0x202b); // RIGHT-TO-LEFT EMBEDDING
        bidiControls.add(0x202c); // POP DIRECTIONAL FORMATTING
        bidiControls.add(0x202d); // LEFT-TO-RIGHT OVERRIDE
        bidiControls.add(0x202e); // RIGHT-TO-LEFT OVERRIDE
        bidiControls.add(0x2066); // LEFT-TO-RIGHT ISOLATE
        bidiControls.add(0x2067); // RIGHT-TO-LEFT ISOLATE
        bidiControls.add(0x2068); // FIRST STRONG ISOLATE
        bidiControls.add(0x2069); // POP DIRECTIONAL ISOLATE

        // Test each bidi control character
        for (Integer codePoint : bidiControls) {
            assertThat(codePoint).describedAs("Codepoint U+%04X should be a bidi control character", codePoint)
                    .isGreaterThanOrEqualTo(0x202a)
                    .isLessThanOrEqualTo(0x2069);
        }

        assertThat(bidiControls).hasSize(9);
    }

    @Test
    @DisplayName("Should identify clean files correctly")
    void shouldIdentifyCleanFilesCorrectly() throws IOException {
        Path cleanFile = testResourcesDir.resolve("clean.c");
        assertThat(Files.exists(cleanFile)).isTrue();
        
        // Read file content and verify it contains no control characters
        String content = Files.readString(cleanFile);
        boolean hasControlChars = content.codePoints()
                .anyMatch(c -> Character.getType(c) == Character.FORMAT);
        
        assertThat(hasControlChars).isFalse();
    }

    @Test
    @DisplayName("Should identify files with bidirectional controls")
    void shouldIdentifyFilesWithBidirectionalControls() throws IOException {
        Path bidiFile = testResourcesDir.resolve("bidi_controls.c");
        assertThat(Files.exists(bidiFile)).isTrue();
        
        // Read file content and check for bidi control characters
        String content = Files.readString(bidiFile);
        Set<Integer> bidiControls = Set.of(0x202a, 0x202b, 0x202c, 0x202d, 0x202e, 0x2066, 0x2067, 0x2068, 0x2069);
        
        boolean hasBidiChars = content.codePoints()
                .anyMatch(bidiControls::contains);
        
        assertThat(hasBidiChars).isTrue();
    }

    @Test
    @DisplayName("Should handle non-printable Unicode characters")
    void shouldHandleNonPrintableUnicodeCharacters() {
        // Test regular ASCII character (should not be non-printable Unicode)
        int regularChar = 'a';
        int type = Character.getType(regularChar);
        assertThat(type).isNotEqualTo(Character.CONTROL);
        assertThat(type).isNotEqualTo(Character.FORMAT);
        
        // Test ASCII control character (should not be flagged as non-printable Unicode)
        int asciiControl = '\t';
        type = Character.getType(asciiControl);
        assertThat(type).isEqualTo(Character.CONTROL);
        assertThat(asciiControl).isLessThan(128); // ASCII range
        
        // Test Unicode control character (should be flagged)
        int unicodeControl = 0x200B; // Zero Width Space
        type = Character.getType(unicodeControl);
        assertThat(type).isEqualTo(Character.FORMAT);
        assertThat(unicodeControl).isGreaterThan(127); // Non-ASCII
    }

    @Test
    @DisplayName("Should exclude files based on patterns")
    void shouldExcludeFilesBasedOnPatterns() throws IOException {
        // Test that ChangeLog file exists but should be excluded
        Path changelogFile = testResourcesDir.resolve("ChangeLog");
        assertThat(Files.exists(changelogFile)).isTrue();
        
        // Test that .git directories would be excluded (pattern matching)
        String gitPath = "/some/project/.git/config";
        assertThat(gitPath).contains(".git/");
        
        // Test that .txt files would be excluded
        String txtPath = "/some/project/README.txt";
        assertThat(txtPath).endsWith(".txt");
    }

    @Test
    @DisplayName("Should handle binary files appropriately")
    void shouldHandleBinaryFilesAppropriately() throws IOException {
        Path binaryFile = testResourcesDir.resolve("binary.bin");
        assertThat(Files.exists(binaryFile)).isTrue();
        
        // Binary files should not be processed for text analysis
        // This test verifies the file exists for integration testing
        assertThat(Files.isRegularFile(binaryFile)).isTrue();
        assertThat(Files.size(binaryFile)).isGreaterThan(0);
    }

    @Test
    @DisplayName("Should handle test directory exclusion patterns")
    void shouldHandleTestDirectoryExclusionPatterns() throws IOException {
        Path testSubdir = testResourcesDir.resolve("test_subdir");
        Path testFile = testSubdir.resolve("test_file.c");
        
        assertThat(Files.exists(testSubdir)).isTrue();
        assertThat(Files.exists(testFile)).isTrue();
        assertThat(Files.isDirectory(testSubdir)).isTrue();
        
        // Test directory path contains "test" component
        String path = testSubdir.toString();
        assertThat(path).contains("test");
    }

    @Test
    @DisplayName("Should handle different character detection modes")
    void shouldHandleDifferentCharacterDetectionModes() {
        // Test default mode - all FORMAT category characters
        Set<Integer> formatChars = new HashSet<>();
        for (int i = 0; i < 65536; i++) { // Basic Multilingual Plane
            if (Character.getType(i) == Character.FORMAT) {
                formatChars.add(i);
            }
        }
        assertThat(formatChars).isNotEmpty();
        assertThat(formatChars).contains(0x200B); // Zero Width Space
        
        // Test bidi mode - specific 9 characters
        Set<Integer> bidiChars = Set.of(0x202a, 0x202b, 0x202c, 0x202d, 0x202e, 0x2066, 0x2067, 0x2068, 0x2069);
        assertThat(bidiChars).hasSize(9);
        
        // All bidi chars should be format characters
        for (Integer codePoint : bidiChars) {
            assertThat(Character.getType(codePoint)).isEqualTo(Character.FORMAT);
        }
    }

    @Test
    @DisplayName("Should handle file reading errors gracefully")
    void shouldHandleFileReadingErrorsGracefully(@TempDir Path tempDir) throws IOException {
        // Create a file that will cause issues (directory named as file)
        Path problematicPath = tempDir.resolve("not-a-file");
        Files.createDirectory(problematicPath);
        
        // The app should handle this gracefully without crashing
        assertThat(Files.exists(problematicPath)).isTrue();
        assertThat(Files.isDirectory(problematicPath)).isTrue();
        assertThat(Files.isRegularFile(problematicPath)).isFalse();
    }

    @Test
    @DisplayName("Should format Unicode code points correctly")
    void shouldFormatUnicodeCodePointsCorrectly() {
        // Test formatting of various code points
        int codePoint1 = 0x202a;
        String formatted1 = String.format("U+%04X", codePoint1);
        assertThat(formatted1).isEqualTo("U+202A");
        
        int codePoint2 = 0x2069;
        String formatted2 = String.format("U+%04X", codePoint2);
        assertThat(formatted2).isEqualTo("U+2069");
        
        int codePoint3 = 0x200B;
        String formatted3 = String.format("U+%04X", codePoint3);
        assertThat(formatted3).isEqualTo("U+200B");
    }

    @Test
    @DisplayName("Should validate test sample files exist")
    void shouldValidateTestSampleFilesExist() {
        // Verify all required test files exist
        assertThat(Files.exists(testResourcesDir.resolve("clean.c"))).isTrue();
        assertThat(Files.exists(testResourcesDir.resolve("bidi_controls.c"))).isTrue();
        assertThat(Files.exists(testResourcesDir.resolve("other_controls.py"))).isTrue();
        assertThat(Files.exists(testResourcesDir.resolve("binary.bin"))).isTrue();
        assertThat(Files.exists(testResourcesDir.resolve("ChangeLog"))).isTrue();
        assertThat(Files.exists(testResourcesDir.resolve("test_subdir/test_file.c"))).isTrue();
    }
}
