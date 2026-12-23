package com.ricemath.xprecfft;

/**
 * The variances of a complex value, in squared units.
 *
 * @param re the variance of the real part
 * @param im the variance of the imaginary part
 * @param cov the covariance of the two parts
 */
public record Variance(double re, double im, double cov) { }
