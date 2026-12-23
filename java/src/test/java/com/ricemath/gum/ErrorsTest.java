package com.ricemath.gum;

/** Checks the named errors of the Java binding on inputs that the C library rejects. Run from the repository root. */
public final class ErrorsTest {
    private ErrorsTest() {
    }

    /**
     * Runs the test.
     *
     * @param args optional missing-platform or jar-loader check
     * @throws java.io.IOException if extraction files cannot be inspected
     */
    public static void main(final String[] args) throws java.io.IOException {
        if (args.length > 0 && args[0].equals("missing-platform")) {
            // Initialize the platform linker before simulating an unsupported jar platform.
            java.lang.foreign.Linker.nativeLinker();
            System.setProperty("os.arch", "missing-test");
            try {
                Gum.errorKind(0);
                throw new AssertionError("missing jar platform was accepted");
            } catch (UnsatisfiedLinkError e) {
                check(e.getMessage().contains("missing-test"), "error omits platform: " + e);
                check(e.getMessage().contains("ricemath.gum.lib"), "error omits property: " + e);
            }
            System.out.println("ErrorsTest missing-platform ok");
            return;
        }
        try {
            Gum.combinedStandardUncertainty(new double[] {3.0, 4.0}, new double[] {1.0});
            throw new AssertionError("a length mismatch was accepted");
        } catch (GumException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "kind of the length mismatch: " + e.kind());
            check(!e.field().isEmpty(), "the exception names no input");
            check(e.getMessage().startsWith("INVALID_INPUT"), "message: " + e.getMessage());
        }
        try {
            Gum.combinedStandardUncertainty(new float[] {3.0f, 4.0f}, new float[] {1.0f});
            throw new AssertionError("a single precision length mismatch was accepted");
        } catch (GumException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "kind of the f32 length mismatch: " + e.kind());
        }
        try {
            Gum.combinedStandardUncertainty(new double[] {Double.NaN}, new double[] {1.0});
            throw new AssertionError("a NaN coefficient was accepted");
        } catch (GumException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "kind of the NaN input: " + e.kind());
        }
        final String[] names = {"ok", "invalid_input", "no_value", "no_convergence",
                "null_pointer", "panic", "unknown_error"};
        for (int kind = 0; kind < names.length; kind++) {
            for (int position : new int[] {0, 1, 255}) {
                final int code = (position << 8) | kind;
                check(Gum.errorKind(code) == kind, "C kind of " + code);
                check(Gum.errorKindName(code).equals(names[kind]), "C name of " + code);
            }
        }
        check(Gum.errorKind(-1) == 255, "negative C code");
        check(Gum.errorKindName(-1).equals("unknown"), "unrecognized C kind");
        check(ErrorKind.of(1) == ErrorKind.INVALID_INPUT, "code 1");
        check(ErrorKind.of(2) == ErrorKind.NO_VALUE, "code 2");
        check(ErrorKind.of(3) == ErrorKind.NO_CONVERGENCE, "code 3");
        check(ErrorKind.of(4) == ErrorKind.NULL_POINTER, "code 4");
        check(ErrorKind.of(5) == ErrorKind.PANIC, "code 5");
        check(ErrorKind.of(99) == ErrorKind.UNKNOWN_ERROR, "unknown code");
        if (args.length > 0 && args[0].equals("jar-loader")) {
            final java.nio.file.Path temporary = java.nio.file.Path.of(System.getProperty("java.io.tmpdir"));
            try (var entries = java.nio.file.Files.list(temporary)) {
                final var directories = entries.toList();
                check(directories.size() == 1, "expected one process extraction directory: " + directories);
                final var directory = directories.get(0);
                check(directory.getFileName().toString().startsWith("ricemath-gum-"), "extraction directory name");
                try (var libraries = java.nio.file.Files.list(directory)) {
                    final var files = libraries.toList();
                    check(files.size() == 1 && java.nio.file.Files.isRegularFile(files.get(0)), "extracted library");
                }
                if (java.nio.file.Files.getFileStore(directory).supportsFileAttributeView("posix")) {
                    check(java.nio.file.Files.getPosixFilePermissions(directory).equals(
                            java.nio.file.attribute.PosixFilePermissions.fromString("rwx------")),
                            "temporary extraction directory must be private");
                }
            }
        }
        System.out.println("ErrorsTest ok");
    }

    private static void check(final boolean ok, final String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }
}
