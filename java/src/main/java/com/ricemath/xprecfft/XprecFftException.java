package com.ricemath.xprecfft;

/** An error that the C library reports, or that a check in Java finds. */
public final class XprecFftException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The kind of an error. */
    public enum Kind {
        /** A value breaks a rule, a pointer is misaligned, or buffers overlap. */
        INVALID_INPUT,
        /** A buffer has the wrong length. */
        LENGTH,
        /** A size or numeric result does not fit. */
        OVERFLOW,
        /** A required pointer is null. */
        NULL_POINTER,
        /** An internal error. */
        INTERNAL
    }

    /** The error kind. */
    private final Kind kind;
    /** The argument name. */
    private final String argument;
    /** The reason text. */
    private final String reason;

    /**
     * Makes an error.
     *
     * @param kind the error kind
     * @param argument the name of the argument that broke a rule
     * @param reason the rule
     */
    public XprecFftException(final Kind kind, final String argument, final String reason) {
        super(kind + ": " + argument + ": " + reason);
        this.kind = kind;
        this.argument = argument;
        this.reason = reason;
    }

    /**
     * Returns the error kind.
     *
     * @return the kind
     */
    public Kind kind() {
        return kind;
    }

    /**
     * Returns the name of the argument that broke a rule.
     *
     * @return the argument name
     */
    public String argument() {
        return argument;
    }

    /**
     * Returns the rule that the argument broke.
     *
     * @return the reason
     */
    public String reason() {
        return reason;
    }

    static Kind kindOf(final int status) {
        switch (status) {
            case 1:
                return Kind.INVALID_INPUT;
            case 2:
                return Kind.LENGTH;
            case 3:
                return Kind.OVERFLOW;
            case 4:
                return Kind.NULL_POINTER;
            default:
                return Kind.INTERNAL;
        }
    }
}
