using System.Runtime.InteropServices;

namespace RiceMath.XprecFft;

/// <summary>A number with about 32 digits: the sum of <see cref="Hi"/> and <see cref="Lo"/>.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct DoubleDouble(double Hi, double Lo);

/// <summary>A complex number with two <see cref="DoubleDouble"/> parts.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct ComplexDouble(DoubleDouble Re, DoubleDouble Im);

/// <summary>The variance of the real part, of the imaginary part, and their covariance.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Variance(double Re, double Im, double Cov);

/// <summary>The standard uncertainty of the real part and of the imaginary part.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct StdDev(double Re, double Im);

/// <summary>The uncertainty of the amplitude and of the phase of a complex number.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct PolarUncertainty(double Amplitude, double Phase);

/// <summary>The direction of a Fourier transform.</summary>
public enum Direction
{
    /// <summary>The forward transform: the exponent has the sign minus.</summary>
    Forward = -1,

    /// <summary>The inverse transform: the exponent has the sign plus, and the result has the factor 1 / n.</summary>
    Inverse = 1,
}

/// <summary>A transform with the variances of its results.</summary>
public readonly record struct ComplexWithVariance(ComplexDouble[] Value, Variance[] Variance);

/// <summary>A real result with the variance of each item.</summary>
public readonly record struct RealWithVariance(DoubleDouble[] Value, double[] Variance);

/// <summary>The result of a deconvolution and the ratio of the largest to the smallest spectral size of the filter.</summary>
public readonly record struct Deconvolution(DoubleDouble[] Value, double Factor);

/// <summary>A deconvolution with the variance of each item.</summary>
public readonly record struct DeconvolutionWithVariance(DoubleDouble[] Value, double[] Variance, double Factor);
