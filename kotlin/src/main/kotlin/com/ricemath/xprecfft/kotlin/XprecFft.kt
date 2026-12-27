package com.ricemath.xprecfft.kotlin

import com.ricemath.xprecfft.XprecFft as J

/**
 * Fourier transforms, convolution, chirp transforms and circular deconvolution with about 32
 * digits. Each function calls the Java package; an error is a
 * [com.ricemath.xprecfft.XprecFftException].
 */
object XprecFft {
    /** Makes a double-double number from two parts [hi] and [lo]. */
    fun create(hi: Double, lo: Double = 0.0): DoubleDouble = J.create(hi, lo).toKotlin()

    /** Makes a double-double number from one double [value]. */
    fun fromDouble(value: Double): DoubleDouble = J.fromDouble(value).toKotlin()

    /** Returns the high part of [value]. */
    fun hi(value: DoubleDouble): Double = J.hi(value.toJava())

    /** Returns the low part of [value]. */
    fun lo(value: DoubleDouble): Double = J.lo(value.toJava())

    /** Returns true when [value] is finite. */
    fun isFinite(value: DoubleDouble): Boolean = J.isFinite(value.toJava())

    /** Returns [a] + [b]. */
    fun add(a: DoubleDouble, b: DoubleDouble): DoubleDouble = J.add(a.toJava(), b.toJava()).toKotlin()

    /** Returns [a] - [b]. */
    fun sub(a: DoubleDouble, b: DoubleDouble): DoubleDouble = J.sub(a.toJava(), b.toJava()).toKotlin()

    /** Returns [a] * [b]. */
    fun mul(a: DoubleDouble, b: DoubleDouble): DoubleDouble = J.mul(a.toJava(), b.toJava()).toKotlin()

    /** Returns [a] / [b]. */
    fun div(a: DoubleDouble, b: DoubleDouble): DoubleDouble = J.div(a.toJava(), b.toJava()).toKotlin()

    /** Returns minus [value]. */
    fun neg(value: DoubleDouble): DoubleDouble = J.neg(value.toJava()).toKotlin()

    /** Returns the square root of [value]. */
    fun sqrt(value: DoubleDouble): DoubleDouble = J.sqrt(value.toJava()).toKotlin()

    /** Returns the root of unity cos and sin of 2 pi [k] / [n]. */
    fun unit(k: Long, n: Long): ComplexDouble = J.unit(k, n).toKotlin()

    /** Returns the scratch length of the C library for a transform of [n] samples. */
    fun fftScratchLen(n: Long): Long = J.fftScratchLen(n)

    /** Returns the scratch length for a convolution of [n] and [m] samples. */
    fun convolveScratchLen(n: Long, m: Long): Long = J.convolveScratchLen(n, m)

    /** Returns the scratch length for a chirp transform of [n] samples and [count] outputs. */
    fun cztScratchLen(n: Long, count: Long): Long = J.cztScratchLen(n, count)

    /** Returns the scratch length for a deconvolution of [n] samples. */
    fun deconvolveScratchLen(n: Long): Long = J.deconvolveScratchLen(n)

    /** Transforms complex samples [x]; [direction] -1 is forward, +1 is inverse with factor 1 / n. */
    fun fft(x: DoubleArray, direction: Int = -1): DoubleArray = J.fft(x, direction)

    /** Like [fft], with the standard deviations [stdDev] of the samples; returns values and variances. */
    fun fftU(x: DoubleArray, stdDev: DoubleArray, direction: Int = -1): Uncertain =
        J.fftU(x, direction, stdDev).toKotlin()

    /** Transforms real samples [x]. */
    fun rfft(x: DoubleArray): DoubleArray = J.rfft(x)

    /** Like [rfft], with the standard deviations [stdDev] of the samples. */
    fun rfftU(x: DoubleArray, stdDev: DoubleArray): Uncertain = J.rfftU(x, stdDev).toKotlin()

    /** Inverse of [rfft]: gives [n] real samples from the spectrum [x]. */
    fun irfft(x: DoubleArray, n: Int): DoubleArray = J.irfft(x, n)

    /** Convolves the lists [a] and [b]. */
    fun convolve(a: DoubleArray, b: DoubleArray): DoubleArray = J.convolve(a, b)

    /** Like [convolve], with the standard deviations [stdDevA] and [stdDevB]. */
    fun convolveU(a: DoubleArray, b: DoubleArray, stdDevA: DoubleArray, stdDevB: DoubleArray): Uncertain =
        J.convolveU(a, b, stdDevA, stdDevB).toKotlin()

    /** Returns the spectrum of [x] at [count] frequencies from [start] with [step]. */
    fun czt(x: DoubleArray, start: Double, step: Double, count: Int): DoubleArray =
        J.czt(x, start, step, count)

    /** Like [czt], with the standard deviations [stdDev] of the samples. */
    fun cztU(x: DoubleArray, start: Double, step: Double, count: Int, stdDev: DoubleArray): Uncertain =
        J.cztU(x, start, step, count, stdDev).toKotlin()

    /** Deconvolves [y] by the exact kernel [h] (circular). */
    fun deconvolve(y: DoubleArray, h: DoubleArray): Deconvolution = J.deconvolve(y, h).toKotlin()

    /** Like [deconvolve], with the standard deviations [stdDev] of [y]. */
    fun deconvolveU(y: DoubleArray, h: DoubleArray, stdDev: DoubleArray): Deconvolution =
        J.deconvolveU(y, h, stdDev).toKotlin()

    /** Returns the standard deviations of the amplitude and the phase of [value] with [variance]. */
    fun amplitudePhaseUncertainty(value: ComplexDouble, variance: Variance): PolarUncertainty =
        J.amplitudePhaseUncertainty(value.toJava(), variance.toJava()).toKotlin()
}
