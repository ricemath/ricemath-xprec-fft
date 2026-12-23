package com.ricemath.xprecfft;

/**
 * A number with about 32 digits: the sum of two doubles.
 *
 * @param hi the high part
 * @param lo the low part
 */
public record DoubleDouble(double hi, double lo) { }
