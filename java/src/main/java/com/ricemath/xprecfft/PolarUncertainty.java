package com.ricemath.xprecfft;

/**
 * The standard uncertainties of the amplitude and the phase of a complex value.
 *
 * @param amplitude the standard uncertainty of the amplitude, in the unit of the value
 * @param phase the standard uncertainty of the phase, in radians
 */
public record PolarUncertainty(double amplitude, double phase) { }
