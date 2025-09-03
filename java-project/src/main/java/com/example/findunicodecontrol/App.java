package com.example.findunicodecontrol;

import picocli.CommandLine;
import picocli.CommandLine.Command;
import picocli.CommandLine.Option;
import picocli.CommandLine.Parameters;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.concurrent.Callable;
import java.util.regex.Pattern;
import java.util.stream.Collectors;

@Command(name = "find-unicode-control", mixinStandardHelpOptions = true, version = "find-unicode-control 1.0",
        description = "Finds unicode control characters in source files.")
public class App implements Callable<Integer> {

    @Parameters(index = "0..*", description = "Files or directories to scan.")
    private List<File> files = new ArrayList<>();

    @Option(names = {"-p", "--nonprint"}, description = "Look for either all non-printable unicode characters or bidirectional control characters. Valid values: ${COMPLETION-CANDIDATES}")
    private NonPrint nonPrint;

    @Option(names = {"-v", "--verbose"}, description = "Verbose mode.")
    private boolean verbose;

    @Option(names = {"-d", "--detailed"}, description = "Print line numbers where characters occur.")
    private boolean detailed;

    @Option(names = {"-t", "--notests"}, description = "Exclude tests (basically test.* as a component of path).")
    private boolean noTests;

    @Option(names = {"-c", "--config"}, description = "Configuration file to read settings from.")
    private File configFile;

    private List<Pattern> scanExclude = new ArrayList<>();
    private List<Pattern> scanExcludeMime = new ArrayList<>();

    private Set<Integer> disallowed;
    private String message;

    enum NonPrint {
        all, bidi
    }

    public static void main(String[] args) {
        int exitCode = new CommandLine(new App()).execute(args);
        System.exit(exitCode);
    }

    @Override
    public Integer call() throws Exception {
        // Default exclude patterns
        scanExclude.add(Pattern.compile("\\.git/"));
        scanExclude.add(Pattern.compile("\\.hg/"));
        scanExclude.add(Pattern.compile("\\.desktop$"));
        scanExclude.add(Pattern.compile("ChangeLog$"));
        scanExclude.add(Pattern.compile("NEWS$"));
        scanExclude.add(Pattern.compile("\\.ppd$"));
        scanExclude.add(Pattern.compile("\\.txt$"));
        scanExclude.add(Pattern.compile("\\.directory$"));

        scanExcludeMime.add(Pattern.compile("text/x-po$"));
        scanExcludeMime.add(Pattern.compile("text/x-tex$"));
        scanExcludeMime.add(Pattern.compile("text/x-troff$"));
        scanExcludeMime.add(Pattern.compile("text/html$"));

        if (noTests) {
            scanExclude.add(Pattern.compile("/test[^/]+/"));
        }

        if (configFile != null) {
            // Not implemented: loading config from file
        }

        if (nonPrint == null) {
            disallowed = new HashSet<>();
            for (int i = 0; i < Character.MAX_CODE_POINT; i++) {
                if (Character.getType(i) == Character.FORMAT) {
                    disallowed.add(i);
                }
            }
            message = "unicode control characters";
        } else if (nonPrint == NonPrint.all) {
            disallowed = new HashSet<>();
            for (int i = 0; i < Character.MAX_CODE_POINT; i++) {
                if (isNonPrintUnicode(i)) {
                    disallowed.add(i);
                }
            }
            message = "disallowed characters";
        } else { // bidi
            disallowed = new HashSet<>();
            disallowed.add(0x202a);
            disallowed.add(0x202b);
            disallowed.add(0x202c);
            disallowed.add(0x202d);
            disallowed.add(0x202e);
            disallowed.add(0x2066);
            disallowed.add(0x2067);
            disallowed.add(0x2068);
            disallowed.add(0x2069);
            message = "bidirectional control characters";
        }

        for (File file : files) {
            analyzeAny(file.toPath());
        }

        return 0;
    }

    private boolean isNonPrintUnicode(int codePoint) {
        int type = Character.getType(codePoint);
        return (type == Character.CONTROL || type == Character.FORMAT || type == Character.PRIVATE_USE || type == Character.SURROGATE || type == Character.UNASSIGNED) && type != Character.LINE_SEPARATOR && type != Character.PARAGRAPH_SEPARATOR && type != Character.SPACE_SEPARATOR;
    }

    private void analyzeAny(Path path) throws IOException {
        if (Files.isDirectory(path)) {
            analyzeDir(path);
        } else if (Files.isRegularFile(path)) {
            analyzeFile(path);
        } else {
            if (verbose) {
                System.err.println(path + ": UNREADABLE");
            }
        }
    }

    private void analyzeDir(Path dir) throws IOException {
        Files.list(dir).forEach(path -> {
            try {
                analyzeAny(path);
            } catch (IOException e) {
                if (verbose) {
                    System.err.println("Error processing " + path + ": " + e.getMessage());
                }
            }
        });
    }

    private void analyzeFile(Path file) throws IOException {
        if (verbose) {
            System.err.println(file + ": Reading file");
        }
        if (shouldRead(file)) {
            if (detailed) {
                analyzeFileDetailed(file);
            } else {
                analyzeFileSimple(file);
            }
        } else {
            if (verbose) {
                System.err.println(file + ": SKIPPED");
            }
        }
    }

    private boolean shouldRead(Path file) throws IOException {
        for (Pattern pattern : scanExclude) {
            if (pattern.matcher(file.toString()).find()) {
                return false;
            }
        }

        String mimeType = getMimeType(file);
        if (mimeType == null || !mimeType.startsWith("text/")) {
            return false;
        }

        for (Pattern pattern : scanExcludeMime) {
            if (pattern.matcher(mimeType).find()) {
                return false;
            }
        }

        return true;
    }

    private String getMimeType(Path file) throws IOException {
        try {
            Process process = new ProcessBuilder("file", "--mime-type", "-b", file.toString()).start();
            try (BufferedReader reader = new BufferedReader(new InputStreamReader(process.getInputStream()))) {
                return reader.readLine();
            }
        } catch (IOException e) {
            if (verbose) {
                System.err.println("Could not get mime type for " + file + ": " + e.getMessage());
            }
            return null;
        }
    }

    private void analyzeFileSimple(Path file) throws IOException {
        Set<Integer> foundChars = new HashSet<>();
        try (BufferedReader reader = new BufferedReader(new InputStreamReader(new FileInputStream(file.toFile()), StandardCharsets.UTF_8))) {
            int r;
            while ((r = reader.read()) != -1) {
                if (disallowed.contains(r)) {
                    foundChars.add(r);
                }
            }
        } catch (IOException e) {
            if (verbose) {
                System.err.println("Error reading file " + file + ": " + e.getMessage());
            }
            return;
        }

        if (!foundChars.isEmpty()) {
            System.out.println(file + ": " + message + ": " + foundChars.stream().map(c -> String.format("U+%04X", c)).collect(Collectors.joining(" ")));
        } else {
            if (verbose) {
                System.err.println(file + ": OK");
            }
        }
    }

    private void analyzeFileDetailed(Path file) throws IOException {
        boolean warned = false;
        try (BufferedReader reader = new BufferedReader(new InputStreamReader(new FileInputStream(file.toFile()), StandardCharsets.UTF_8))) {
            String line;
            int lineNumber = 1;
            while ((line = reader.readLine()) != null) {
                Set<Integer> foundChars = new HashSet<>();
                for (int i = 0; i < line.length(); i++) {
                    int c = line.codePointAt(i);
                    if (disallowed.contains(c)) {
                        foundChars.add(c);
                    }
                }
                if (!foundChars.isEmpty()) {
                    System.out.println(file + ":" + lineNumber + " " + message + ": " + foundChars.stream().map(c -> String.format("U+%04X", c)).collect(Collectors.joining(" ")));
                    warned = true;
                }
                lineNumber++;
            }
        } catch (IOException e) {
            if (verbose) {
                System.err.println("Error reading file " + file + ": " + e.getMessage());
            }
            return;
        }
        if (!warned && verbose) {
            System.err.println(file + ": OK");
        }
    }
}
