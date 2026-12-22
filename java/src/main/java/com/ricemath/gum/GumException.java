package com.ricemath.gum;

/** The error of a call. It holds the error kind and the fields of the error detail of the C library. */
public final class GumException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    private final ErrorKind kind;
    private final int position;
    private final String field;
    private final String reason;
    private final Long expected;
    private final Long found;
    private final Long index;
    private final Double expectedValue;
    private final Double foundValue;

    GumException(final ErrorKind kind, final int position, final String field, final String reason,
            final Long expected, final Long found, final Long index, final Double expectedValue,
            final Double foundValue) {
        super(kind + (field.isEmpty() ? "" : " in " + field) + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.position = position;
        this.field = field;
        this.reason = reason;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
    }

    /**
     * Returns the kind.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Returns the zero-based position of the argument that caused the error.
     *
     * @return the zero-based position of the argument that caused the error; -1 when the library names none
     */
    public int position() {
        return position;
    }

    /**
     * Returns the name of the input to correct.
     *
     * @return the name of the input to correct; an empty text when there is none
     */
    public String field() {
        return field;
    }

    /**
     * Returns the reason text of the library.
     *
     * @return the reason text of the library; an empty text when there is none
     */
    public String reason() {
        return reason;
    }

    /**
     * Returns the expected count.
     *
     * @return the expected count; null when the library gives none
     */
    public Long expected() {
        return expected;
    }

    /**
     * Returns the actual count.
     *
     * @return the actual count; null when the library gives none
     */
    public Long found() {
        return found;
    }

    /**
     * Returns the element index.
     *
     * @return the element index; null when the library gives none
     */
    public Long index() {
        return index;
    }

    /**
     * Returns the expected value.
     *
     * @return the expected value; null when the library gives none
     */
    public Double expectedValue() {
        return expectedValue;
    }

    /**
     * Returns the actual value.
     *
     * @return the actual value; null when the library gives none
     */
    public Double foundValue() {
        return foundValue;
    }
}
