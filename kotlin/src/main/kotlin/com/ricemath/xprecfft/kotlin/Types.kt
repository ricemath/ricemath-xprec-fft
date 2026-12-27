package com.ricemath.xprecfft.kotlin

import com.ricemath.xprecfft.ComplexDouble as JComplex
import com.ricemath.xprecfft.Deconvolution as JDeconvolution
import com.ricemath.xprecfft.DoubleDouble as JDouble
import com.ricemath.xprecfft.PolarUncertainty as JPolar
import com.ricemath.xprecfft.Uncertain as JUncertain
import com.ricemath.xprecfft.Variance as JVariance

/**
 * A number with about 32 digits: the sum of two doubles.
 *
 * @property hi the high part
 * @property lo the low part
 */
data class DoubleDouble(val hi: Double, val lo: Double = 0.0) {
    internal fun toJava(): JDouble = JDouble(hi, lo)
}

/**
 * A complex number with double-double parts.
 *
 * @property re the real part
 * @property im the imaginary part
 */
data class ComplexDouble(val re: DoubleDouble, val im: DoubleDouble) {
    internal fun toJava(): JComplex = JComplex(re.toJava(), im.toJava())
}

/**
 * The variances of a complex value, in squared units.
 *
 * @property re the variance of the real part
 * @property im the variance of the imaginary part
 * @property cov the covariance of the two parts
 */
data class Variance(val re: Double, val im: Double, val cov: Double = 0.0) {
    internal fun toJava(): JVariance = JVariance(re, im, cov)
}

/**
 * The standard deviations of the amplitude and the phase of a complex value.
 *
 * @property amplitude the standard deviation of the amplitude, in the unit of the value
 * @property phase the standard deviation of the phase, in radians
 */
data class PolarUncertainty(val amplitude: Double, val phase: Double)

/**
 * Values with their variances (see the page for the layout of the arrays).
 *
 * @property values the values
 * @property variances the variances, in squared units
 */
class Uncertain(val values: DoubleArray, val variances: DoubleArray)

/**
 * The result of a deconvolution.
 *
 * @property values the real values, two doubles each (hi, lo)
 * @property factor the largest spectral magnitude of the kernel over the smallest
 * @property variances the variance of each value, or an empty array when no uncertainty was given
 */
class Deconvolution(val values: DoubleArray, val factor: Double, val variances: DoubleArray)

internal fun JDouble.toKotlin(): DoubleDouble = DoubleDouble(hi(), lo())
internal fun JComplex.toKotlin(): ComplexDouble = ComplexDouble(re().toKotlin(), im().toKotlin())
internal fun JUncertain.toKotlin(): Uncertain = Uncertain(values(), variances())
internal fun JDeconvolution.toKotlin(): Deconvolution = Deconvolution(values(), factor(), variances())
internal fun JPolar.toKotlin(): PolarUncertainty = PolarUncertainty(amplitude(), phase())
