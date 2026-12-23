package com.ricemath.xprecfft;

/**
 * Values with their variances.
 * Complex values are four doubles each: re hi, re lo, im hi, im lo.
 * Real values are two doubles each: hi, lo.
 * A complex variance is three doubles: re, im, cov. A real variance is one double.
 *
 * @param values the values
 * @param variances the variances, in squared units
 */
public record Uncertain(double[] values, double[] variances) { }
