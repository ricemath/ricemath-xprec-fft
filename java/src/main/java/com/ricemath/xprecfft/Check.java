package com.ricemath.xprecfft;

/** Checks that Java makes before a call. They use the fields of a C error detail. */
final class Check {
    private Check() { }

    static XprecFftException length(final String name, final String reason) {
        return new XprecFftException(XprecFftException.Kind.LENGTH, name, reason);
    }

    static void multiple(final double[] values, final int width, final String name) {
        if (values == null) {
            throw new XprecFftException(XprecFftException.Kind.NULL_POINTER, name, "null array");
        }
        if (values.length % width != 0) {
            throw length(name, "wrong length");
        }
    }

    static void unsigned(final long value, final String name) {
        if (value < 0) {
            throw new XprecFftException(XprecFftException.Kind.OVERFLOW, name,
                "value does not fit");
        }
    }
}
