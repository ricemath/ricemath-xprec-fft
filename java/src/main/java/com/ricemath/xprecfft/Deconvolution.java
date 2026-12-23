package com.ricemath.xprecfft;

/**
 * The result of a deconvolution.
 *
 * @param values the real values, two doubles each (hi, lo)
 * @param factor the largest spectral magnitude of the kernel over the smallest
 * @param variances the variance of each value, or an empty array when no uncertainty was given
 */
public record Deconvolution(double[] values, double factor, double[] variances) { }
