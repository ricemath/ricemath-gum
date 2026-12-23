package com.ricemath.gum;

/** Checks the named errors of the Java binding on inputs that the C library rejects. Run from the repository root. */
public final class ErrorsTest {
    private ErrorsTest() {
    }

    /**
     * Runs the test.
     *
     * @param args none
     */
    public static void main(final String[] args) {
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
        System.out.println("ErrorsTest ok");
    }

    private static void check(final boolean ok, final String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }
}
