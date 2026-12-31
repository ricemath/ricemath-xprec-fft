using System.Globalization;
using System.Text.RegularExpressions;
using RiceMath.XprecFft;

// A console test program: it ends with a non-zero exit code when a test fails.
// Run it with the C library found through RICEMATH_XPREC_FFT_LIB.
internal static class Program
{
    private static readonly List<string> Failures = [];

    private static int Main()
    {
        string root = FindRoot();
#if !PACKAGE_TEST
        if (string.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_XPREC_FFT_LIB")))
        {
            string name = OperatingSystem.IsWindows() ? "ricemath_xprec_fft_capi.dll"
                : OperatingSystem.IsMacOS() ? "libricemath_xprec_fft_capi.dylib" : "libricemath_xprec_fft_capi.so";
            Environment.SetEnvironmentVariable("RICEMATH_XPREC_FFT_LIB", Path.Combine(root, "target", "release", name));
        }
#endif

        string[] fixtureLines = File.ReadAllLines(Path.Combine(root, "tests", "fixtures", "values.tsv"));
        (string Name, Action Body)[] tests =
        [
            ("coverage of the header", () => Coverage(root)),
            ("replay of the fixtures", () => Replay(fixtureLines)),
            ("replay on 4 threads", () => Threads(fixtureLines)),
            ("uncertainty forms agree with the plain forms", Uncertainty),
            ("errors are exceptions with the C detail", Errors),
            ("loader names the variable and the file", LoaderMessage),
        ];
        foreach ((string name, Action body) in tests)
        {
            try
            {
                body();
                Console.WriteLine($"PASS {name}");
            }
            catch (Exception e)
            {
                Failures.Add(name);
                Console.WriteLine($"FAIL {name}: {e.Message}");
            }
        }

        Console.WriteLine(Failures.Count == 0 ? "ALL PASS" : $"{Failures.Count} FAILED");
        return Failures.Count == 0 ? 0 : 1;
    }

    private static string FindRoot()
    {
        DirectoryInfo? directory = new(AppContext.BaseDirectory);
        while (directory is not null && !File.Exists(Path.Combine(directory.FullName, "tests", "fixtures", "values.tsv")))
        {
            directory = directory.Parent;
        }

        return directory?.FullName ?? throw new InvalidOperationException("The repository root was not found.");
    }

    private static void Require(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    // Functions of the header with no method of the same name. Each has a reason in csharp/README.md.
    private static readonly string[] ExceptionList = ["czt_f32", "czt_ratio", "czt_i64", "deconvolve_f32"];

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(part => char.ToUpperInvariant(part[0]) + part[1..]));

    private static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_xprec_fft.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        string[] functions = Regex.Matches(header, @"int32_t rm_xprecfft_(\w+)\(").Select(m => m.Groups[1].Value).ToArray();
        Require(functions.Length == 32, $"the header has {functions.Length} functions, the test expects 32");
        HashSet<string> methods = typeof(FftLibrary).GetMethods().Select(m => m.Name).ToHashSet();
        foreach (string function in functions)
        {
            string method = Pascal(function.EndsWith("_u", StringComparison.Ordinal) ? function[..^2] : function);
            bool listed = ExceptionList.Contains(function) && readme.Contains($"`{function}`", StringComparison.Ordinal);
            Require(methods.Contains(method) || listed, $"{function} has no method {method} and no reason in the README");
            Require(
                listed || readme.Contains($"`{method}`", StringComparison.Ordinal) || readme.Contains($"`{method}(", StringComparison.Ordinal),
                $"the README does not describe {method}");
        }
    }

    private static double[] Numbers(string text) =>
        text.Length == 0 ? [] : text.Split(',').Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray();

    private static DoubleDouble[] Reals(string text)
    {
        double[] v = Numbers(text);
        return Enumerable.Range(0, v.Length / 2).Select(i => new DoubleDouble(v[2 * i], v[2 * i + 1])).ToArray();
    }

    private static ComplexDouble[] Complexes(string text)
    {
        double[] v = Numbers(text);
        return Enumerable.Range(0, v.Length / 4)
            .Select(i => new ComplexDouble(new DoubleDouble(v[4 * i], v[4 * i + 1]), new DoubleDouble(v[4 * i + 2], v[4 * i + 3])))
            .ToArray();
    }

    private static double[] Flat(IEnumerable<ComplexDouble> values) =>
        values.SelectMany(c => new[] { c.Re.Hi, c.Re.Lo, c.Im.Hi, c.Im.Lo }).ToArray();

    private static double[] Flat(IEnumerable<DoubleDouble> values) =>
        values.SelectMany(d => new[] { d.Hi, d.Lo }).ToArray();

    // The limit of the Rust tests: scale * 2^-100, on the sum of the high and the low difference.
    private static string Compare(double[] actual, string expectedText, string scaleText)
    {
        double[] expected = Numbers(expectedText);
        double limit = double.Parse(scaleText, CultureInfo.InvariantCulture) * Math.Pow(2.0, -100);
        if (actual.Length != expected.Length)
        {
            return $"length {actual.Length}, expected {expected.Length}";
        }

        for (int i = 0; i + 1 < actual.Length; i += 2)
        {
            double difference = (actual[i] - expected[i]) + (actual[i + 1] - expected[i + 1]);
            if (!(Math.Abs(difference) <= limit))
            {
                return $"item {i / 2}: difference {difference} above {limit}";
            }
        }

        return "";
    }

    private static int Replay(string[] lines)
    {
        int count = 0;
        foreach (string line in lines.Skip(2))
        {
            string[] column = line.Split('\t');
            string function = column[0];
            string[] args = column[1].Split(';');
            double[] actual;
            switch (function)
            {
                case "add" or "sub" or "mul" or "div":
                    {
                        DoubleDouble[] p = Reals(args[0]);
                        Func<DoubleDouble, DoubleDouble, DoubleDouble> op = function switch
                        {
                            "add" => FftLibrary.Add,
                            "sub" => FftLibrary.Sub,
                            "mul" => FftLibrary.Mul,
                            _ => FftLibrary.Div,
                        };
                        actual = Flat([op(p[0], p[1])]);
                        break;
                    }

                case "sqrt":
                    actual = Flat([FftLibrary.Sqrt(Reals(args[0])[0])]);
                    break;
                case "unit":
                    actual = Flat([FftLibrary.Unit(ulong.Parse(args[0], CultureInfo.InvariantCulture), ulong.Parse(args[1], CultureInfo.InvariantCulture))]);
                    break;
                case "dft":
                    {
                        ComplexDouble[] x = Complexes(args[1]);
                        bool forward = args[0] == "-1";
                        ComplexDouble[] y = FftLibrary.Fft(x, forward ? Direction.Forward : Direction.Inverse);
                        // The fixture has no factor: undo the 1 / n of the inverse.
                        DoubleDouble n = FftLibrary.From(x.Length);
                        actual = Flat(forward ? y : y.Select(c => new ComplexDouble(FftLibrary.Mul(c.Re, n), FftLibrary.Mul(c.Im, n))));
                    }

                    break;
                case "rfft":
                    actual = Flat(FftLibrary.Rfft(Reals(args[0])));
                    break;
                case "convolve":
                    actual = Flat(FftLibrary.Convolve(Reals(args[0]), Reals(args[1])));
                    break;
                case "czt":
                    actual = Flat(FftLibrary.Czt(Complexes(args[3]), double.Parse(args[0], CultureInfo.InvariantCulture), double.Parse(args[1], CultureInfo.InvariantCulture), int.Parse(args[2], CultureInfo.InvariantCulture)));
                    break;
                case "deconvolve":
                    {
                        // The fixture value holds the high parts only, and its scale is the factor.
                        Deconvolution d = FftLibrary.Deconvolve(Reals(args[0]), Reals(args[1]));
                        double scale = double.Parse(column[4], CultureInfo.InvariantCulture);
                        Require(Math.Abs((d.Factor / scale) - 1.0) < 1e-6, $"deconvolve row {count}: factor {d.Factor}, expected {scale}");
                        actual = Flat(d.Value);
                        column[3] = string.Join(",", Numbers(column[3]).SelectMany(v => new[] { v, 0.0 }).Select(v => v.ToString("R", CultureInfo.InvariantCulture)));
                        break;
                    }
                default:
                    throw new InvalidOperationException($"fixture function {function} has no replay");
            }

            string problem = Compare(actual, column[3], column[4]);
            Require(problem.Length == 0, $"{function} row {count}: {problem}");
            count++;
        }

        Require(count > 300, "too few fixture rows replayed");
        return count;
    }

    private static void Threads(string[] lines)
    {
        int[] counts = new int[4];
        Exception?[] errors = new Exception?[4];
        Thread[] threads = Enumerable.Range(0, 4).Select(i => new Thread(() =>
        {
            try
            {
                counts[i] = Replay(lines);
            }
            catch (Exception e)
            {
                errors[i] = e;
            }
        })).ToArray();
        foreach (Thread t in threads)
        {
            t.Start();
        }

        foreach (Thread t in threads)
        {
            t.Join();
        }

        foreach (Exception? e in errors)
        {
            Require(e is null, e?.Message ?? "");
        }

        Require(counts.All(c => c == counts[0]), "the threads replayed different numbers of rows");
    }

    private static void Uncertainty()
    {
        ComplexDouble[] x = Enumerable.Range(0, 12)
            .Select(i => new ComplexDouble(FftLibrary.From((i * 7 % 5) - 2), FftLibrary.From((i * 3 % 4) - 1)))
            .ToArray();
        ComplexWithVariance withVariance = FftLibrary.Fft(x, Direction.Forward, [new StdDev(0.5, 0.25)]);
        Require(Flat(withVariance.Value).SequenceEqual(Flat(FftLibrary.Fft(x, Direction.Forward))), "Fft values differ");
        Require(withVariance.Variance.All(v => v.Re > 0 && v.Im > 0), "Fft variances are not positive");

        DoubleDouble[] a = Enumerable.Range(0, 5).Select(i => FftLibrary.From(i + 1)).ToArray();
        DoubleDouble[] b = Enumerable.Range(0, 3).Select(i => FftLibrary.From(2 - i)).ToArray();
        RealWithVariance conv = FftLibrary.Convolve(a, b, [0.5], [0.25]);
        Require(Flat(conv.Value).SequenceEqual(Flat(FftLibrary.Convolve(a, b))), "Convolve values differ");
        Require(conv.Variance.Length == 7 && conv.Variance.All(v => v > 0), "Convolve variances are wrong");

        ComplexWithVariance r = FftLibrary.Rfft(a, [0.5]);
        Require(Flat(r.Value).SequenceEqual(Flat(FftLibrary.Rfft(a))), "Rfft values differ");
        ComplexWithVariance c = FftLibrary.Czt(x, 0.0, 0.125, 5, [new StdDev(0.5, 0.5)]);
        Require(Flat(c.Value).SequenceEqual(Flat(FftLibrary.Czt(x, 0.0, 0.125, 5))), "Czt values differ");
        DoubleDouble[] h = [FftLibrary.From(1), FftLibrary.From(0.5), FftLibrary.From(0.25), FftLibrary.From(0.125), FftLibrary.From(0)];
        Deconvolution d = FftLibrary.Deconvolve(a, h);
        DeconvolutionWithVariance du = FftLibrary.Deconvolve(a, h, [0.5]);
        Require(Flat(du.Value).SequenceEqual(Flat(d.Value)) && du.Factor == d.Factor, "Deconvolve values differ");

        DoubleDouble[] back = FftLibrary.Irfft(FftLibrary.Rfft(a), a.Length);
        Require(Math.Abs(back[3].Hi - 4.0) < 1e-30, "Irfft does not invert Rfft");

        PolarUncertainty polar = FftLibrary.AmplitudePhaseUncertainty(
            new ComplexDouble(FftLibrary.From(3), FftLibrary.From(4)), new Variance(0.01, 0.04, 0.0));
        double expected = Math.Sqrt(((9 * 0.01) + (16 * 0.04)) / 25);
        Require(Math.Abs(polar.Amplitude - expected) < 1e-12, $"amplitude uncertainty {polar.Amplitude}, expected {expected}");
        Require(FftLibrary.IsFinite(FftLibrary.From(1)) && FftLibrary.Hi(FftLibrary.New(1, 1e-20)) == 1 && FftLibrary.Lo(FftLibrary.New(1, 1e-20)) == 1e-20, "number parts");
        Require(FftLibrary.Hi(FftLibrary.Neg(FftLibrary.From(2))) == -2, "Neg");
        Require(FftLibrary.FftScratchLen(8) > 0 && FftLibrary.ConvolveScratchLen(3, 4) > 0 && FftLibrary.CztScratchLen(3, 4) > 0 && FftLibrary.DeconvolveScratchLen(4) > 0, "scratch lengths");
    }

    private static XprecFftException Caught(Action call, [System.Runtime.CompilerServices.CallerLineNumber] int line = 0)
    {
        try
        {
            call();
        }
        catch (XprecFftException e)
        {
            return e;
        }

        throw new InvalidOperationException($"no exception at line {line}");
    }

    private static void Errors()
    {
        XprecFftException empty = Caught(() => FftLibrary.Fft([], Direction.Forward));
        Require(empty.Kind == ErrorKind.InvalidInput && empty.Name == "x" && empty.Reason.Length > 0, $"empty x: {empty.Message}");

        ComplexDouble[] bad = [new ComplexDouble(new DoubleDouble(double.NaN, 0), default)];
        XprecFftException nan = Caught(() => FftLibrary.Fft(bad, Direction.Forward));
        Require(nan.Kind == ErrorKind.InvalidInput && nan.Name == "x", $"NaN x: {nan.Message}");

        DoubleDouble[] two = [FftLibrary.From(1), FftLibrary.From(2)];
        DoubleDouble[] three = [FftLibrary.From(1), FftLibrary.From(2), FftLibrary.From(3)];
        XprecFftException length = Caught(() => FftLibrary.Deconvolve(three, two));
        Require(length.Kind == ErrorKind.Length && length.Name == "h", $"length: {length.Message}");

        XprecFftException none = Caught(() => FftLibrary.Convolve([], two));
        Require(none.Kind == ErrorKind.InvalidInput && none.Name == "a", $"empty a: {none.Message}");

        XprecFftException sd = Caught(() => FftLibrary.Fft([new ComplexDouble(default, default)], Direction.Forward, [new StdDev(-1, 0)]));
        Require(sd.Name == "std_dev", $"std_dev: {sd.Message}");

        XprecFftException zero = Caught(() => FftLibrary.ConvolveScratchLen(0, 3));
        Require(zero.Kind == ErrorKind.InvalidInput && zero.Name == "n", $"scratch: {zero.Message}");

        // The process is still running and the library still works.
        Require(FftLibrary.Hi(FftLibrary.Add(FftLibrary.From(1), FftLibrary.From(2))) == 3, "the library works after an error");
    }

    private static void LoaderMessage()
    {
        // The loader code is in the assembly; its text must name the variable and the file.
        string? set = Environment.GetEnvironmentVariable("RICEMATH_XPREC_FFT_LIB");
#if PACKAGE_TEST
        Require(string.IsNullOrEmpty(set), "the package replay must run with no library variable");
#else
        Require(!string.IsNullOrEmpty(set) || File.Exists(Path.Combine(FindRoot(), "target", "release", "libricemath_xprec_fft_capi.so")) || OperatingSystem.IsWindows() || OperatingSystem.IsMacOS(), "no library to test with");
#endif
        Type native = typeof(FftLibrary).Assembly.GetType("RiceMath.XprecFft.Native")!;
        string file = (string)native.GetProperty("FileName", System.Reflection.BindingFlags.NonPublic | System.Reflection.BindingFlags.Static)!.GetValue(null)!;
        Require(file.Contains("ricemath_xprec_fft_capi", StringComparison.Ordinal), "file name");
    }
}
