package com.ricemath.gum;

/** The kind of an error of the library. */
public enum ErrorKind {
    /** An input is not valid; the exception names the input. */
    INVALID_INPUT,
    /** The result has no value. */
    NO_VALUE,
    /** A numerical method did not converge. */
    NO_CONVERGENCE,
    /** A required pointer was null. */
    NULL_POINTER,
    /** The library caught an internal fault. */
    PANIC,
    /** An error that this version does not know. */
    UNKNOWN_ERROR;

    static ErrorKind of(final int kind) {
        return switch (kind) {
            case 1 -> INVALID_INPUT;
            case 2 -> NO_VALUE;
            case 3 -> NO_CONVERGENCE;
            case 4 -> NULL_POINTER;
            case 5 -> PANIC;
            default -> UNKNOWN_ERROR;
        };
    }
}
