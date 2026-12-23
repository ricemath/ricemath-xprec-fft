using System.Runtime.InteropServices;

namespace RiceMath.XprecFft;

/// <summary>The functions of the library. Each method calls one function of the C library.</summary>
public static unsafe class FftLibrary
{
    // An empty span pins to a null pointer. The C library then names the real problem (an empty
    // argument), so an empty span gets a valid address that is never read.
    private static readonly nint Spare = (nint)NativeMemory.AllocZeroed(64);

    static FftLibrary() => Native.Register();

    private static T* P<T>(T* pointer)
        where T : unmanaged => pointer == null ? (T*)Spare : pointer;

    private static void Check(int status, in Detail detail)
    {
        if (status != 0)
        {
            throw XprecFftException.FromNative(status, in detail);
        }
    }

    private static int Size(nuint value) => checked((int)value);

    private static nuint Len(int length)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(length);
        return (nuint)length;
    }

    /// <summary>Make a number from its high and low part.</summary>
    public static DoubleDouble New(double hi, double lo)
    {
        DoubleDouble result;
        Detail detail = default;
        Check(Native.New(hi, lo, &result, &detail), in detail);
        return result;
    }

    /// <summary>Make a number from one <c>double</c>.</summary>
    public static DoubleDouble From(double value)
    {
        DoubleDouble result;
        Detail detail = default;
        Check(Native.From(value, &result, &detail), in detail);
        return result;
    }

    /// <summary>The high part of a number.</summary>
    public static double Hi(DoubleDouble value)
    {
        double result;
        Detail detail = default;
        Check(Native.Hi(value, &result, &detail), in detail);
        return result;
    }

    /// <summary>The low part of a number.</summary>
    public static double Lo(DoubleDouble value)
    {
        double result;
        Detail detail = default;
        Check(Native.Lo(value, &result, &detail), in detail);
        return result;
    }

    /// <summary>True when both parts are finite.</summary>
    public static bool IsFinite(DoubleDouble value)
    {
        int result;
        Detail detail = default;
        Check(Native.IsFinite(value, &result, &detail), in detail);
        return result != 0;
    }

    /// <summary>The sum <c>a + b</c>.</summary>
    public static DoubleDouble Add(DoubleDouble a, DoubleDouble b)
    {
        DoubleDouble result;
        Detail detail = default;
        Check(Native.Add(a, b, &result, &detail), in detail);
        return result;
    }

    /// <summary>The difference <c>a - b</c>.</summary>
    public static DoubleDouble Sub(DoubleDouble a, DoubleDouble b)
    {
        DoubleDouble result;
        Detail detail = default;
        Check(Native.Sub(a, b, &result, &detail), in detail);
        return result;
    }

    /// <summary>The product <c>a * b</c>.</summary>
    public static DoubleDouble Mul(DoubleDouble a, DoubleDouble b)
    {
        DoubleDouble result;
        Detail detail = default;
        Check(Native.Mul(a, b, &result, &detail), in detail);
        return result;
    }

    /// <summary>The quotient <c>a / b</c>.</summary>
    public static DoubleDouble Div(DoubleDouble a, DoubleDouble b)
    {
        DoubleDouble result;
        Detail detail = default;
        Check(Native.Div(a, b, &result, &detail), in detail);
        return result;
    }

    /// <summary>The negative of a number.</summary>
    public static DoubleDouble Neg(DoubleDouble value)
    {
        DoubleDouble result;
        Detail detail = default;
        Check(Native.Neg(value, &result, &detail), in detail);
        return result;
    }

    /// <summary>The square root of a number that is not negative.</summary>
    public static DoubleDouble Sqrt(DoubleDouble value)
    {
        DoubleDouble result;
        Detail detail = default;
        Check(Native.Sqrt(value, &result, &detail), in detail);
        return result;
    }

    /// <summary>The root of unity <c>e^(-2 pi i k / n)</c>.</summary>
    public static ComplexDouble Unit(ulong k, ulong n)
    {
        ComplexDouble result;
        Detail detail = default;
        Check(Native.Unit(k, n, &result, &detail), in detail);
        return result;
    }

    /// <summary>The scratch length that <see cref="Fft(ReadOnlySpan{ComplexDouble}, Direction)"/> needs for <paramref name="n"/> samples.</summary>
    public static int FftScratchLen(int n)
    {
        nuint result;
        Detail detail = default;
        Check(Native.FftScratchLen(Len(n), &result, &detail), in detail);
        return Size(result);
    }

    /// <summary>The scratch length that <see cref="Convolve(ReadOnlySpan{DoubleDouble}, ReadOnlySpan{DoubleDouble})"/> needs.</summary>
    public static int ConvolveScratchLen(int n, int m)
    {
        nuint result;
        Detail detail = default;
        Check(Native.ConvolveScratchLen(Len(n), Len(m), &result, &detail), in detail);
        return Size(result);
    }

    /// <summary>The scratch length that <see cref="Czt(ReadOnlySpan{ComplexDouble}, double, double, int)"/> needs.</summary>
    public static int CztScratchLen(int n, int count)
    {
        nuint result;
        Detail detail = default;
        Check(Native.CztScratchLen(Len(n), Len(count), &result, &detail), in detail);
        return Size(result);
    }

    /// <summary>The scratch length that <see cref="Deconvolve(ReadOnlySpan{DoubleDouble}, ReadOnlySpan{DoubleDouble})"/> needs.</summary>
    public static int DeconvolveScratchLen(int n)
    {
        nuint result;
        Detail detail = default;
        Check(Native.DeconvolveScratchLen(Len(n), &result, &detail), in detail);
        return Size(result);
    }

    // The scratch of an empty input is empty: the C library then rejects the input itself.
    private static ComplexDouble[] Scratch(int n) => new ComplexDouble[n == 0 ? 0 : FftScratchLen(n)];

    /// <summary>The discrete Fourier transform of <paramref name="x"/>.</summary>
    public static ComplexDouble[] Fft(ReadOnlySpan<ComplexDouble> x, Direction direction)
    {
        ComplexDouble[] output = new ComplexDouble[x.Length];
        ComplexDouble[] scratch = Scratch(x.Length);
        Detail detail = default;
        fixed (ComplexDouble* px = x, po = output, ps = scratch)
        {
            Check(
                Native.Fft(P(px), Len(x.Length), (int)direction, P(po), Len(output.Length), P(ps), Len(scratch.Length), &detail),
                in detail);
        }

        return output;
    }

    /// <summary>The discrete Fourier transform of <paramref name="x"/> with the variances of the results.</summary>
    /// <param name="x">The samples.</param>
    /// <param name="direction">The direction.</param>
    /// <param name="stdDev">One standard uncertainty for each sample, or one for all samples.</param>
    public static ComplexWithVariance Fft(ReadOnlySpan<ComplexDouble> x, Direction direction, ReadOnlySpan<StdDev> stdDev)
    {
        ComplexDouble[] output = new ComplexDouble[x.Length];
        Variance[] variance = new Variance[x.Length];
        ComplexDouble[] scratch = Scratch(x.Length);
        Detail detail = default;
        fixed (ComplexDouble* px = x, po = output, ps = scratch)
        fixed (StdDev* pd = stdDev)
        fixed (Variance* pv = variance)
        {
            Check(
                Native.FftU(P(px), Len(x.Length), (int)direction, P(pd), Len(stdDev.Length), P(po), Len(output.Length), P(pv), Len(variance.Length), P(ps), Len(scratch.Length), &detail),
                in detail);
        }

        return new ComplexWithVariance(output, variance);
    }

    /// <summary>The outputs 0 to n / 2 of the forward transform of real samples.</summary>
    public static ComplexDouble[] Rfft(ReadOnlySpan<DoubleDouble> x)
    {
        ComplexDouble[] output = new ComplexDouble[x.Length / 2 + 1];
        ComplexDouble[] scratch = Scratch(x.Length);
        Detail detail = default;
        fixed (DoubleDouble* px = x)
        fixed (ComplexDouble* po = output, ps = scratch)
        {
            Check(
                Native.Rfft(P(px), Len(x.Length), P(po), Len(output.Length), P(ps), Len(scratch.Length), &detail),
                in detail);
        }

        return output;
    }

    /// <summary>The same as <see cref="Rfft(ReadOnlySpan{DoubleDouble})"/>, with the variances of the results.</summary>
    /// <param name="x">The real samples.</param>
    /// <param name="stdDev">One standard uncertainty for each sample, or one for all samples.</param>
    public static ComplexWithVariance Rfft(ReadOnlySpan<DoubleDouble> x, ReadOnlySpan<double> stdDev)
    {
        StdDev[] pairs = new StdDev[stdDev.Length];
        for (int i = 0; i < pairs.Length; i++)
        {
            pairs[i] = new StdDev(stdDev[i], 0.0);
        }

        ComplexDouble[] output = new ComplexDouble[x.Length / 2 + 1];
        Variance[] variance = new Variance[output.Length];
        ComplexDouble[] scratch = Scratch(x.Length);
        Detail detail = default;
        fixed (DoubleDouble* px = x)
        fixed (StdDev* pd = pairs)
        fixed (ComplexDouble* po = output, ps = scratch)
        fixed (Variance* pv = variance)
        {
            Check(
                Native.RfftU(P(px), Len(x.Length), P(pd), Len(pairs.Length), P(po), Len(output.Length), P(pv), Len(variance.Length), P(ps), Len(scratch.Length), &detail),
                in detail);
        }

        return new ComplexWithVariance(output, variance);
    }

    /// <summary>The inverse of <see cref="Rfft(ReadOnlySpan{DoubleDouble})"/>: <paramref name="n"/> real samples from n / 2 + 1 complex values.</summary>
    public static DoubleDouble[] Irfft(ReadOnlySpan<ComplexDouble> x, int n)
    {
        DoubleDouble[] output = new DoubleDouble[Size(Len(n))];
        ComplexDouble[] scratch = Scratch(n);
        Detail detail = default;
        fixed (ComplexDouble* px = x, ps = scratch)
        fixed (DoubleDouble* po = output)
        {
            Check(
                Native.Irfft(P(px), Len(x.Length), P(po), Len(output.Length), P(ps), Len(scratch.Length), &detail),
                in detail);
        }

        return output;
    }

    private static int ConvolveLength(int a, int b) => a == 0 || b == 0 ? 0 : a + b - 1;

    private static ComplexDouble[] ConvolveScratch(int a, int b) =>
        new ComplexDouble[a == 0 || b == 0 ? 0 : ConvolveScratchLen(a, b)];

    /// <summary>The linear convolution of <paramref name="a"/> and <paramref name="b"/>.</summary>
    public static DoubleDouble[] Convolve(ReadOnlySpan<DoubleDouble> a, ReadOnlySpan<DoubleDouble> b)
    {
        DoubleDouble[] output = new DoubleDouble[ConvolveLength(a.Length, b.Length)];
        ComplexDouble[] scratch = ConvolveScratch(a.Length, b.Length);
        Detail detail = default;
        fixed (DoubleDouble* pa = a, pb = b, po = output)
        fixed (ComplexDouble* ps = scratch)
        {
            Check(
                Native.Convolve(P(pa), Len(a.Length), P(pb), Len(b.Length), P(po), Len(output.Length), P(ps), Len(scratch.Length), &detail),
                in detail);
        }

        return output;
    }

    /// <summary>The linear convolution with the variance of each result.</summary>
    /// <param name="a">The first list.</param>
    /// <param name="b">The second list.</param>
    /// <param name="stdDevA">One standard uncertainty for each item of <paramref name="a"/>, or one for all.</param>
    /// <param name="stdDevB">One standard uncertainty for each item of <paramref name="b"/>, or one for all.</param>
    public static RealWithVariance Convolve(
        ReadOnlySpan<DoubleDouble> a,
        ReadOnlySpan<DoubleDouble> b,
        ReadOnlySpan<double> stdDevA,
        ReadOnlySpan<double> stdDevB)
    {
        DoubleDouble[] output = new DoubleDouble[ConvolveLength(a.Length, b.Length)];
        double[] variance = new double[output.Length];
        ComplexDouble[] scratch = ConvolveScratch(a.Length, b.Length);
        Detail detail = default;
        fixed (DoubleDouble* pa = a, pb = b, po = output)
        fixed (double* psa = stdDevA, psb = stdDevB, pv = variance)
        fixed (ComplexDouble* ps = scratch)
        {
            Check(
                Native.ConvolveU(P(pa), Len(a.Length), P(pb), Len(b.Length), P(psa), Len(stdDevA.Length), P(psb), Len(stdDevB.Length), P(po), Len(output.Length), P(pv), Len(variance.Length), P(ps), Len(scratch.Length), &detail),
                in detail);
        }

        return new RealWithVariance(output, variance);
    }

    private static ComplexDouble[] CztScratch(int n, int count) =>
        new ComplexDouble[n == 0 || count == 0 ? 0 : CztScratchLen(n, count)];

    /// <summary>The chirp z-transform: <paramref name="count"/> outputs at the frequencies <c>start + k * step</c> (cycles per sample).</summary>
    public static ComplexDouble[] Czt(ReadOnlySpan<ComplexDouble> x, double start, double step, int count)
    {
        ComplexDouble[] output = new ComplexDouble[Size(Len(count))];
        ComplexDouble[] scratch = CztScratch(x.Length, count);
        Detail detail = default;
        fixed (ComplexDouble* px = x, po = output, ps = scratch)
        {
            Check(
                Native.Czt(P(px), Len(x.Length), start, step, P(po), Len(output.Length), P(ps), Len(scratch.Length), &detail),
                in detail);
        }

        return output;
    }

    /// <summary>The chirp z-transform with the variances of the results.</summary>
    /// <param name="x">The samples.</param>
    /// <param name="start">The first frequency, in cycles per sample.</param>
    /// <param name="step">The spacing of the frequencies, in cycles per sample.</param>
    /// <param name="count">The number of outputs.</param>
    /// <param name="stdDev">One standard uncertainty for each sample, or one for all samples.</param>
    public static ComplexWithVariance Czt(ReadOnlySpan<ComplexDouble> x, double start, double step, int count, ReadOnlySpan<StdDev> stdDev)
    {
        ComplexDouble[] output = new ComplexDouble[Size(Len(count))];
        Variance[] variance = new Variance[output.Length];
        ComplexDouble[] scratch = CztScratch(x.Length, count);
        Detail detail = default;
        fixed (ComplexDouble* px = x, po = output, ps = scratch)
        fixed (StdDev* pd = stdDev)
        fixed (Variance* pv = variance)
        {
            Check(
                Native.CztU(P(px), Len(x.Length), start, step, P(pd), Len(stdDev.Length), P(po), Len(output.Length), P(pv), Len(variance.Length), P(ps), Len(scratch.Length), &detail),
                in detail);
        }

        return new ComplexWithVariance(output, variance);
    }

    private static ComplexDouble[] DeconvolveScratch(int n) =>
        new ComplexDouble[n == 0 ? 0 : DeconvolveScratchLen(n)];

    /// <summary>The list <c>x</c> with <c>y[k] = sum over i of h[(k - i) mod n] * x[i]</c>.</summary>
    public static Deconvolution Deconvolve(ReadOnlySpan<DoubleDouble> y, ReadOnlySpan<DoubleDouble> h)
    {
        DoubleDouble[] output = new DoubleDouble[y.Length];
        ComplexDouble[] scratch = DeconvolveScratch(y.Length);
        double factor;
        Detail detail = default;
        fixed (DoubleDouble* py = y, ph = h, po = output)
        fixed (ComplexDouble* ps = scratch)
        {
            Check(
                Native.Deconvolve(P(py), Len(y.Length), P(ph), Len(h.Length), P(po), Len(output.Length), P(ps), Len(scratch.Length), &factor, &detail),
                in detail);
        }

        return new Deconvolution(output, factor);
    }

    /// <summary>The deconvolution with the variance of each result.</summary>
    /// <param name="y">The smeared data.</param>
    /// <param name="h">The filter, with the length of <paramref name="y"/>.</param>
    /// <param name="stdDev">One standard uncertainty for each item of <paramref name="y"/>, or one for all.</param>
    public static DeconvolutionWithVariance Deconvolve(ReadOnlySpan<DoubleDouble> y, ReadOnlySpan<DoubleDouble> h, ReadOnlySpan<double> stdDev)
    {
        DoubleDouble[] output = new DoubleDouble[y.Length];
        double[] variance = new double[y.Length];
        ComplexDouble[] scratch = DeconvolveScratch(y.Length);
        double factor;
        Detail detail = default;
        fixed (DoubleDouble* py = y, ph = h, po = output)
        fixed (double* pd = stdDev, pv = variance)
        fixed (ComplexDouble* ps = scratch)
        {
            Check(
                Native.DeconvolveU(P(py), Len(y.Length), P(ph), Len(h.Length), P(pd), Len(stdDev.Length), P(po), Len(output.Length), P(pv), Len(variance.Length), P(ps), Len(scratch.Length), &factor, &detail),
                in detail);
        }

        return new DeconvolutionWithVariance(output, variance, factor);
    }

    /// <summary>The uncertainty of the amplitude and the phase of a complex number with the given variances.</summary>
    public static PolarUncertainty AmplitudePhaseUncertainty(ComplexDouble value, Variance variance)
    {
        PolarUncertainty result;
        Detail detail = default;
        Check(Native.AmplitudePhaseUncertainty(value, variance, &result, &detail), in detail);
        return result;
    }
}
