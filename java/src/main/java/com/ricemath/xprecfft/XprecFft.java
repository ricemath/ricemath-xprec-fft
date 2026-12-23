package com.ricemath.xprecfft;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/**
 * Double-double arithmetic, Fourier transforms, convolution, chirp transforms and deconvolution.
 *
 * <p>A real sample list is a {@code double[]} with two doubles for each sample: hi, lo.
 * A complex sample list has four doubles for each sample: re hi, re lo, im hi, im lo.
 * A list of standard uncertainties has one entry for each sample, or one entry for all samples.
 * A complex entry is two doubles: re, im. A real entry is one double.
 * Each method is safe to call from more than one thread.
 * Each call uses a confined arena and keeps no native memory after it returns.
 */
public final class XprecFft {
    private static final int SIZE_OF_COMPLEX_IN_DOUBLES = 4;

    private XprecFft() { }

    // ---- Scalars -------------------------------------------------------------------

    private static DoubleDouble scalar(final String name, final DoubleDouble... values) {
        try (Arena arena = Arena.ofConfined()) {
            final MemorySegment out = Native.out(arena, 2);
            final Object[] args = new Object[values.length + 1];
            final StringBuilder signature = new StringBuilder();
            for (int i = 0; i < values.length; i++) {
                args[i] = Native.dd(arena, values[i]);
                signature.append('D');
            }
            args[values.length] = out;
            signature.append('P');
            Native.call(arena, name, signature.toString(), args);
            return new DoubleDouble(out.get(ValueLayout.JAVA_DOUBLE, 0),
                out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    private static double part(final String name, final DoubleDouble value) {
        try (Arena arena = Arena.ofConfined()) {
            final MemorySegment out = Native.out(arena, 1);
            Native.call(arena, name, "DP", Native.dd(arena, value), out);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Makes a normalized double-double number from two parts.
     *
     * @param hi the high part
     * @param lo the low part, in the same unit
     * @return the normalized sum
     */
    public static DoubleDouble create(final double hi, final double lo) {
        try (Arena arena = Arena.ofConfined()) {
            final MemorySegment out = Native.out(arena, 2);
            Native.call(arena, "new", "FFP", hi, lo, out);
            return new DoubleDouble(out.get(ValueLayout.JAVA_DOUBLE, 0),
                out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /**
     * Makes a double-double number with a zero low part.
     *
     * @param value the value
     * @return the number
     */
    public static DoubleDouble fromDouble(final double value) {
        try (Arena arena = Arena.ofConfined()) {
            final MemorySegment out = Native.out(arena, 2);
            Native.call(arena, "from", "FP", value, out);
            return new DoubleDouble(out.get(ValueLayout.JAVA_DOUBLE, 0),
                out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /**
     * Returns the high part.
     *
     * @param value the number
     * @return the high part
     */
    public static double hi(final DoubleDouble value) {
        return part("hi", value);
    }

    /**
     * Returns the low part.
     *
     * @param value the number
     * @return the low part
     */
    public static double lo(final DoubleDouble value) {
        return part("lo", value);
    }

    /**
     * Tells if both parts are finite.
     *
     * @param value the number
     * @return true when both parts are finite
     */
    public static boolean isFinite(final DoubleDouble value) {
        try (Arena arena = Arena.ofConfined()) {
            final MemorySegment out = arena.allocate(4, 4);
            Native.call(arena, "is_finite", "DP", Native.dd(arena, value), out);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * Adds two numbers.
     *
     * @param a the first number
     * @param b the second number, in the same unit
     * @return the sum
     */
    public static DoubleDouble add(final DoubleDouble a, final DoubleDouble b) {
        return scalar("add", a, b);
    }

    /**
     * Subtracts two numbers.
     *
     * @param a the first number
     * @param b the second number, in the same unit
     * @return the difference
     */
    public static DoubleDouble sub(final DoubleDouble a, final DoubleDouble b) {
        return scalar("sub", a, b);
    }

    /**
     * Multiplies two numbers.
     *
     * @param a the first number
     * @param b the second number
     * @return the product; the units multiply
     */
    public static DoubleDouble mul(final DoubleDouble a, final DoubleDouble b) {
        return scalar("mul", a, b);
    }

    /**
     * Divides two numbers.
     *
     * @param a the dividend
     * @param b the divisor
     * @return the quotient; the units divide
     */
    public static DoubleDouble div(final DoubleDouble a, final DoubleDouble b) {
        return scalar("div", a, b);
    }

    /**
     * Negates a number.
     *
     * @param value the number
     * @return the negative number, in the same unit
     */
    public static DoubleDouble neg(final DoubleDouble value) {
        return scalar("neg", value);
    }

    /**
     * Takes a square root.
     *
     * @param value a finite, nonnegative number
     * @return the square root, in the square root of the unit of the input
     * @throws XprecFftException when the value is negative or not finite
     */
    public static DoubleDouble sqrt(final DoubleDouble value) {
        return scalar("sqrt", value);
    }

    /**
     * Returns the root of unity cos and sin of 2 pi k / n.
     *
     * @param k the index, not negative
     * @param n the denominator, greater than zero
     * @return the cosine and sine, with no unit
     * @throws XprecFftException when n is zero
     */
    public static ComplexDouble unit(final long k, final long n) {
        Check.unsigned(k, "k");
        Check.unsigned(n, "n");
        try (Arena arena = Arena.ofConfined()) {
            final MemorySegment out = Native.out(arena, SIZE_OF_COMPLEX_IN_DOUBLES);
            Native.call(arena, "unit", "LLP", k, n, out);
            return complex(out, 0);
        }
    }

    private static ComplexDouble complex(final MemorySegment out, final long index) {
        final long at = index * 32;
        return new ComplexDouble(
            new DoubleDouble(out.get(ValueLayout.JAVA_DOUBLE, at),
                out.get(ValueLayout.JAVA_DOUBLE, at + 8)),
            new DoubleDouble(out.get(ValueLayout.JAVA_DOUBLE, at + 16),
                out.get(ValueLayout.JAVA_DOUBLE, at + 24)));
    }

    // ---- Scratch lengths -----------------------------------------------------------

    private static long count(final String name, final String signature, final long... sizes) {
        for (final long size : sizes) {
            Check.unsigned(size, "n");
        }
        try (Arena arena = Arena.ofConfined()) {
            final MemorySegment out = Native.out(arena, 1);
            final Object[] args = new Object[sizes.length + 1];
            for (int i = 0; i < sizes.length; i++) {
                args[i] = sizes[i];
            }
            args[sizes.length] = out;
            Native.call(arena, name, signature, args);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Returns the C workspace count for a transform of n samples.
     *
     * @param n the sample count, greater than zero
     * @return the count in complex elements
     */
    public static long fftScratchLen(final long n) {
        return count("fft_scratch_len", "LP", n);
    }

    /**
     * Returns the C workspace count for a linear convolution.
     *
     * @param n the length of the first list, greater than zero
     * @param m the length of the second list, greater than zero
     * @return the count in complex elements
     */
    public static long convolveScratchLen(final long n, final long m) {
        return count("convolve_scratch_len", "LLP", n, m);
    }

    /**
     * Returns the C workspace count for a chirp transform.
     *
     * @param n the sample count, greater than zero
     * @param count the output count, greater than zero
     * @return the count in complex elements
     */
    public static long cztScratchLen(final long n, final long count) {
        return count("czt_scratch_len", "LLP", n, count);
    }

    /**
     * Returns the C workspace count for a circular deconvolution.
     *
     * @param n the sample count, greater than zero
     * @return the count in complex elements
     */
    public static long deconvolveScratchLen(final long n) {
        return count("deconvolve_scratch_len", "LP", n);
    }

    private static MemorySegment scratch(final Arena arena, final long elements) {
        return Native.out(arena, Math.multiplyExact(elements, (long) SIZE_OF_COMPLEX_IN_DOUBLES));
    }

    // ---- Transforms ----------------------------------------------------------------

    /**
     * Transforms complex samples. Direction -1 is forward with no scale factor.
     * Direction +1 is inverse with the factor 1 / n.
     *
     * @param x complex samples, four doubles each
     * @param direction -1 or +1
     * @return the transform, same length as the input
     * @throws XprecFftException when an input breaks a rule
     */
    public static double[] fft(final double[] x, final int direction) {
        return fftCall(x, direction, null).values();
    }

    /**
     * Transforms complex samples and gives the variance of each output.
     *
     * @param x complex samples, four doubles each
     * @param direction -1 or +1
     * @param stdDev standard uncertainties, two doubles (re, im) for each sample or for all
     * @return the transform and its variances (three doubles each: re, im, cov)
     * @throws XprecFftException when an input breaks a rule
     */
    public static Uncertain fftU(final double[] x, final int direction, final double[] stdDev) {
        return fftCall(x, direction, stdDev);
    }

    private static Uncertain fftCall(final double[] x, final int direction, final double[] std) {
        Check.multiple(x, 4, "x");
        final long n = x.length / 4;
        try (Arena arena = Arena.ofConfined()) {
            final MemorySegment scratch = scratch(arena, fftScratchLen(n));
            final MemorySegment out = Native.out(arena, x.length);
            final long scratchLen = scratch.byteSize() / 32;
            if (std == null) {
                Native.call(arena, "fft", "PLIPLPL", Native.doubles(arena, x), n, direction,
                    out, n, scratch, scratchLen);
                return new Uncertain(Native.read(out), new double[0]);
            }
            Check.multiple(std, 2, "std_dev");
            final MemorySegment variance = Native.out(arena, 3 * n);
            Native.call(arena, "fft_u", "PLIPLPLPLPL", Native.doubles(arena, x), n, direction,
                Native.doubles(arena, std), (long) std.length / 2, out, n, variance, n,
                scratch, scratchLen);
            return new Uncertain(Native.read(out), Native.read(variance));
        }
    }

    /**
     * Transforms real samples. The result has the first n / 2 + 1 bins.
     *
     * @param x real samples, two doubles each
     * @return complex bins, four doubles each
     * @throws XprecFftException when an input breaks a rule
     */
    public static double[] rfft(final double[] x) {
        return rfftCall(x, null).values();
    }

    /**
     * Transforms real samples and gives the variance of each output.
     *
     * @param x real samples, two doubles each
     * @param stdDev one standard uncertainty for each sample, or one for all
     * @return the bins and their variances (three doubles each: re, im, cov)
     * @throws XprecFftException when an input breaks a rule
     */
    public static Uncertain rfftU(final double[] x, final double[] stdDev) {
        return rfftCall(x, stdDev);
    }

    private static Uncertain rfftCall(final double[] x, final double[] std) {
        Check.multiple(x, 2, "x");
        final long n = x.length / 2;
        final long bins = n / 2 + 1;
        try (Arena arena = Arena.ofConfined()) {
            final MemorySegment scratch = scratch(arena, fftScratchLen(n));
            final long scratchLen = scratch.byteSize() / 32;
            final MemorySegment out = Native.out(arena, bins * 4);
            if (std == null) {
                Native.call(arena, "rfft", "PLPLPL", Native.doubles(arena, x), n, out, bins,
                    scratch, scratchLen);
                return new Uncertain(Native.read(out), new double[0]);
            }
            final double[] pairs = new double[std.length * 2];
            for (int i = 0; i < std.length; i++) {
                pairs[2 * i] = std[i];
            }
            final MemorySegment variance = Native.out(arena, 3 * bins);
            Native.call(arena, "rfft_u", "PLPLPLPLPL", Native.doubles(arena, x), n,
                Native.doubles(arena, pairs), (long) std.length, out, bins, variance, bins,
                scratch, scratchLen);
            return new Uncertain(Native.read(out), Native.read(variance));
        }
    }

    /**
     * Inverts a real transform.
     *
     * @param x the first n / 2 + 1 complex bins, four doubles each
     * @param n the count of real samples to return
     * @return n real samples, two doubles each
     * @throws XprecFftException when an input breaks a rule
     */
    public static double[] irfft(final double[] x, final int n) {
        Check.multiple(x, 4, "x");
        Check.unsigned(n, "n");
        try (Arena arena = Arena.ofConfined()) {
            final MemorySegment scratch = scratch(arena, fftScratchLen(n));
            final MemorySegment out = Native.out(arena, 2L * n);
            Native.call(arena, "irfft", "PLPLPL", Native.doubles(arena, x), (long) x.length / 4,
                out, (long) n, scratch, scratch.byteSize() / 32);
            return Native.read(out);
        }
    }

    /**
     * Convolves two real lists. The result has length a + b - 1.
     *
     * @param a real samples, two doubles each
     * @param b real samples, two doubles each
     * @return the linear convolution, two doubles each
     * @throws XprecFftException when an input breaks a rule
     */
    public static double[] convolve(final double[] a, final double[] b) {
        return convolveCall(a, b, null, null).values();
    }

    /**
     * Convolves two real lists and gives the variance of each output.
     *
     * @param a real samples, two doubles each
     * @param b real samples, two doubles each
     * @param stdDevA one standard uncertainty for each sample of a, or one for all
     * @param stdDevB one standard uncertainty for each sample of b, or one for all
     * @return the convolution and one variance for each output
     * @throws XprecFftException when an input breaks a rule
     */
    public static Uncertain convolveU(final double[] a, final double[] b,
                                      final double[] stdDevA, final double[] stdDevB) {
        return convolveCall(a, b, stdDevA, stdDevB);
    }

    private static Uncertain convolveCall(final double[] a, final double[] b,
                                          final double[] sa, final double[] sb) {
        Check.multiple(a, 2, "a");
        Check.multiple(b, 2, "b");
        final long na = a.length / 2;
        final long nb = b.length / 2;
        final long total = na + nb - 1;
        try (Arena arena = Arena.ofConfined()) {
            final MemorySegment scratch = scratch(arena, convolveScratchLen(na, nb));
            final long scratchLen = scratch.byteSize() / 32;
            final MemorySegment out = Native.out(arena, total * 2);
            if (sa == null || sb == null) {
                Native.call(arena, "convolve", "PLPLPLPL", Native.doubles(arena, a), na,
                    Native.doubles(arena, b), nb, out, total, scratch, scratchLen);
                return new Uncertain(Native.read(out), new double[0]);
            }
            final MemorySegment variance = Native.out(arena, total);
            Native.call(arena, "convolve_u", "PLPLPLPLPLPLPL", Native.doubles(arena, a), na,
                Native.doubles(arena, b), nb, Native.doubles(arena, sa), (long) sa.length,
                Native.doubles(arena, sb), (long) sb.length, out, total, variance, total,
                scratch, scratchLen);
            return new Uncertain(Native.read(out), Native.read(variance));
        }
    }

    /**
     * Computes the spectrum at the frequencies start + k step.
     *
     * @param x complex samples, four doubles each
     * @param start the first frequency, in turns per sample
     * @param step the frequency step, in turns per sample
     * @param count the count of outputs
     * @return complex bins, four doubles each
     * @throws XprecFftException when an input breaks a rule
     */
    public static double[] czt(final double[] x, final double start, final double step,
                               final int count) {
        return cztCall(x, start, step, count, null).values();
    }

    /**
     * Computes the spectrum at the frequencies start + k step, with variances.
     *
     * @param x complex samples, four doubles each
     * @param start the first frequency, in turns per sample
     * @param step the frequency step, in turns per sample
     * @param count the count of outputs
     * @param stdDev standard uncertainties, two doubles (re, im) for each sample or for all
     * @return the bins and their variances (three doubles each: re, im, cov)
     * @throws XprecFftException when an input breaks a rule
     */
    public static Uncertain cztU(final double[] x, final double start, final double step,
                                 final int count, final double[] stdDev) {
        return cztCall(x, start, step, count, stdDev);
    }

    private static Uncertain cztCall(final double[] x, final double start, final double step,
                                     final int count, final double[] std) {
        Check.multiple(x, 4, "x");
        Check.unsigned(count, "count");
        final long n = x.length / 4;
        try (Arena arena = Arena.ofConfined()) {
            final MemorySegment scratch = scratch(arena, cztScratchLen(n, count));
            final long scratchLen = scratch.byteSize() / 32;
            final MemorySegment out = Native.out(arena, 4L * count);
            if (std == null) {
                Native.call(arena, "czt", "PLFFPLPL", Native.doubles(arena, x), n, start, step,
                    out, (long) count, scratch, scratchLen);
                return new Uncertain(Native.read(out), new double[0]);
            }
            Check.multiple(std, 2, "std_dev");
            final MemorySegment variance = Native.out(arena, 3L * count);
            Native.call(arena, "czt_u", "PLFFPLPLPLPL", Native.doubles(arena, x), n, start, step,
                Native.doubles(arena, std), (long) std.length / 2, out, (long) count, variance,
                (long) count, scratch, scratchLen);
            return new Uncertain(Native.read(out), Native.read(variance));
        }
    }

    /**
     * Undoes a circular convolution with a known kernel.
     *
     * @param y the real convolved list, two doubles each
     * @param h the real kernel, same length as y
     * @return the values and the spectral ratio of the kernel
     * @throws XprecFftException when an input breaks a rule
     */
    public static Deconvolution deconvolve(final double[] y, final double[] h) {
        return deconvolveCall(y, h, null);
    }

    /**
     * Undoes a circular convolution with a known kernel, with variances. The kernel is exact.
     *
     * @param y the real convolved list, two doubles each
     * @param h the real kernel, same length as y
     * @param stdDev one standard uncertainty for each sample of y, or one for all
     * @return the values, the spectral ratio and the variance of each value
     * @throws XprecFftException when an input breaks a rule
     */
    public static Deconvolution deconvolveU(final double[] y, final double[] h,
                                            final double[] stdDev) {
        return deconvolveCall(y, h, stdDev == null ? new double[0] : stdDev);
    }

    private static Deconvolution deconvolveCall(final double[] y, final double[] h,
                                                final double[] std) {
        Check.multiple(y, 2, "y");
        Check.multiple(h, 2, "h");
        final long n = y.length / 2;
        try (Arena arena = Arena.ofConfined()) {
            final MemorySegment scratch = scratch(arena, deconvolveScratchLen(n));
            final long scratchLen = scratch.byteSize() / 32;
            final MemorySegment out = Native.out(arena, 2 * n);
            final MemorySegment factor = Native.out(arena, 1);
            if (std == null) {
                Native.call(arena, "deconvolve", "PLPLPLPLP", Native.doubles(arena, y), n,
                    Native.doubles(arena, h), (long) h.length / 2, out, n, scratch, scratchLen,
                    factor);
                return new Deconvolution(Native.read(out),
                    factor.get(ValueLayout.JAVA_DOUBLE, 0), new double[0]);
            }
            final MemorySegment variance = Native.out(arena, n);
            Native.call(arena, "deconvolve_u", "PLPLPLPLPLPLP", Native.doubles(arena, y), n,
                Native.doubles(arena, h), (long) h.length / 2, Native.doubles(arena, std),
                (long) std.length, out, n, variance, n, scratch, scratchLen, factor);
            return new Deconvolution(Native.read(out), factor.get(ValueLayout.JAVA_DOUBLE, 0),
                Native.read(variance));
        }
    }

    /**
     * Converts the variances of a complex value to standard uncertainties of its amplitude
     * and phase.
     *
     * @param value the complex value
     * @param variance the variances of its parts, in squared units
     * @return the standard uncertainties; the phase is in radians
     * @throws XprecFftException when the value is zero within its uncertainty
     */
    public static PolarUncertainty amplitudePhaseUncertainty(final ComplexDouble value,
                                                             final Variance variance) {
        try (Arena arena = Arena.ofConfined()) {
            final MemorySegment out = Native.out(arena, 2);
            Native.call(arena, "amplitude_phase_uncertainty", "CVP", Native.cx(arena, value),
                Native.doubles(arena, variance.re(), variance.im(), variance.cov()), out);
            return new PolarUncertainty(out.get(ValueLayout.JAVA_DOUBLE, 0),
                out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }
}
