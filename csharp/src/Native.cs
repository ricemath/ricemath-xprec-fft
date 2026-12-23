using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.XprecFft;

[InlineArray(32)]
internal struct NameBytes
{
    private byte _element;
}

[InlineArray(128)]
internal struct ReasonBytes
{
    private byte _element;
}

[StructLayout(LayoutKind.Sequential)]
internal struct Detail
{
    public int Kind;
    public NameBytes Name;
    public ReasonBytes Reason;
}

internal static unsafe partial class Native
{
    internal const string Library = "ricemath_xprec_fft_capi";
    internal const string Variable = "RICEMATH_XPREC_FFT_LIB";

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_xprec_fft_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_xprec_fft_capi.dylib"
        : "libricemath_xprec_fft_capi.so";

    private static readonly object Gate = new();
    private static bool registered;

    internal static void Register()
    {
        lock (Gate)
        {
            if (!registered)
            {
                NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
                registered = true;
            }
        }
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Library)
        {
            return IntPtr.Zero;
        }

        string? given = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(given))
        {
            if (NativeLibrary.TryLoad(given, out IntPtr fromVariable))
            {
                return fromVariable;
            }

            throw new DllNotFoundException(
                $"The file named by the environment variable {Variable} ('{given}') cannot be loaded. It must be the C library {FileName}.");
        }

        foreach (string candidate in PackageCandidates())
        {
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out IntPtr fromPackage))
            {
                return fromPackage;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out IntPtr fromSystem))
        {
            return fromSystem;
        }

        throw new DllNotFoundException(
            $"The C library {FileName} was not found. Set the environment variable {Variable} to the full path of {FileName}.");
    }

    private static IEnumerable<string> PackageCandidates()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture switch
        {
            Architecture.Arm64 => "arm64",
            Architecture.X64 => "x64",
            _ => RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant(),
        };
        string baseDirectory = AppContext.BaseDirectory;
        yield return Path.Combine(baseDirectory, "runtimes", $"{os}-{arch}", "native", FileName);
        yield return Path.Combine(baseDirectory, FileName);
    }

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_new")]
    internal static partial int New(double hi, double lo, DoubleDouble* output, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_from")]
    internal static partial int From(double value, DoubleDouble* output, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_hi")]
    internal static partial int Hi(DoubleDouble value, double* output, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_lo")]
    internal static partial int Lo(DoubleDouble value, double* output, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_is_finite")]
    internal static partial int IsFinite(DoubleDouble value, int* output, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_add")]
    internal static partial int Add(DoubleDouble a, DoubleDouble b, DoubleDouble* output, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_sub")]
    internal static partial int Sub(DoubleDouble a, DoubleDouble b, DoubleDouble* output, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_mul")]
    internal static partial int Mul(DoubleDouble a, DoubleDouble b, DoubleDouble* output, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_div")]
    internal static partial int Div(DoubleDouble a, DoubleDouble b, DoubleDouble* output, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_neg")]
    internal static partial int Neg(DoubleDouble value, DoubleDouble* output, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_sqrt")]
    internal static partial int Sqrt(DoubleDouble value, DoubleDouble* output, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_unit")]
    internal static partial int Unit(ulong k, ulong n, ComplexDouble* output, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_fft_scratch_len")]
    internal static partial int FftScratchLen(nuint n, nuint* output, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_convolve_scratch_len")]
    internal static partial int ConvolveScratchLen(nuint n, nuint m, nuint* output, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_czt_scratch_len")]
    internal static partial int CztScratchLen(nuint n, nuint count, nuint* output, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_deconvolve_scratch_len")]
    internal static partial int DeconvolveScratchLen(nuint n, nuint* output, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_fft")]
    internal static partial int Fft(ComplexDouble* x, nuint xLen, int direction, ComplexDouble* output, nuint outLen, ComplexDouble* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_rfft")]
    internal static partial int Rfft(DoubleDouble* x, nuint xLen, ComplexDouble* output, nuint outLen, ComplexDouble* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_irfft")]
    internal static partial int Irfft(ComplexDouble* x, nuint xLen, DoubleDouble* output, nuint outLen, ComplexDouble* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_fft_u")]
    internal static partial int FftU(ComplexDouble* x, nuint xLen, int direction, StdDev* stdDev, nuint stdDevLen, ComplexDouble* output, nuint outLen, Variance* variance, nuint varianceLen, ComplexDouble* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_rfft_u")]
    internal static partial int RfftU(DoubleDouble* x, nuint xLen, StdDev* stdDev, nuint stdDevLen, ComplexDouble* output, nuint outLen, Variance* variance, nuint varianceLen, ComplexDouble* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_convolve")]
    internal static partial int Convolve(DoubleDouble* a, nuint aLen, DoubleDouble* b, nuint bLen, DoubleDouble* output, nuint outLen, ComplexDouble* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_convolve_u")]
    internal static partial int ConvolveU(DoubleDouble* a, nuint aLen, DoubleDouble* b, nuint bLen, double* stdDevA, nuint stdDevALen, double* stdDevB, nuint stdDevBCount, DoubleDouble* output, nuint outLen, double* variance, nuint varianceLen, ComplexDouble* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_czt")]
    internal static partial int Czt(ComplexDouble* x, nuint xLen, double start, double step, ComplexDouble* output, nuint outLen, ComplexDouble* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_czt_u")]
    internal static partial int CztU(ComplexDouble* x, nuint xLen, double start, double step, StdDev* stdDev, nuint stdDevLen, ComplexDouble* output, nuint outLen, Variance* variance, nuint varianceLen, ComplexDouble* scratch, nuint scratchLen, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_deconvolve")]
    internal static partial int Deconvolve(DoubleDouble* y, nuint yLen, DoubleDouble* h, nuint hLen, DoubleDouble* output, nuint outLen, ComplexDouble* scratch, nuint scratchLen, double* factor, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_deconvolve_u")]
    internal static partial int DeconvolveU(DoubleDouble* y, nuint yLen, DoubleDouble* h, nuint hLen, double* stdDev, nuint stdDevLen, DoubleDouble* output, nuint outLen, double* variance, nuint varianceLen, ComplexDouble* scratch, nuint scratchLen, double* factor, Detail* detail);

    [LibraryImport(Library, EntryPoint = "rm_xprecfft_amplitude_phase_uncertainty")]
    internal static partial int AmplitudePhaseUncertainty(ComplexDouble value, Variance variance, PolarUncertainty* output, Detail* detail);
}
