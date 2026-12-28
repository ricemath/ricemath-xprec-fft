import CRiceMathXprecFft

/// Fourier transforms, convolution, chirp transforms and circular deconvolution with about
/// 32 digits. Every function throws `XprecFftError` for a rejected input.
///
/// An array of complex samples has 4 numbers for each sample: `re.hi, re.lo, im.hi, im.lo`.
/// An array of real samples has 2 numbers for each sample: `hi, lo`.
public enum XprecFft {
    // MARK: Scalars

    private static func make(_ body: (UnsafeMutablePointer<CDouble>, CDetail) -> Int32) throws -> DoubleDouble {
        let arena = Arena()
        let out = arena.output(1, zeroDouble)
        try invoke { body(out, $0) }
        return DoubleDouble(hi: out.pointee.hi, lo: out.pointee.lo)
    }

    private static func c(_ value: DoubleDouble) -> CDouble {
        CDouble(hi: value.hi, lo: value.lo)
    }

    /// Makes a number from the two parts `hi` and `lo`.
    public static func create(hi: Double, lo: Double = 0.0) throws -> DoubleDouble {
        try make { rm_xprecfft_new(hi, lo, $0, $1) }
    }

    /// Makes a number from one `Double`.
    public static func fromDouble(_ value: Double) throws -> DoubleDouble {
        try make { rm_xprecfft_from(value, $0, $1) }
    }

    /// Returns the high part of `value`.
    public static func hi(_ value: DoubleDouble) throws -> Double {
        var out = 0.0
        try invoke { rm_xprecfft_hi(c(value), &out, $0) }
        return out
    }

    /// Returns the low part of `value`.
    public static func lo(_ value: DoubleDouble) throws -> Double {
        var out = 0.0
        try invoke { rm_xprecfft_lo(c(value), &out, $0) }
        return out
    }

    /// Returns true when `value` is finite.
    public static func isFinite(_ value: DoubleDouble) throws -> Bool {
        var out: Int32 = 0
        try invoke { rm_xprecfft_is_finite(c(value), &out, $0) }
        return out != 0
    }

    /// Returns `a + b`.
    public static func add(_ a: DoubleDouble, _ b: DoubleDouble) throws -> DoubleDouble {
        try make { rm_xprecfft_add(c(a), c(b), $0, $1) }
    }

    /// Returns `a - b`.
    public static func sub(_ a: DoubleDouble, _ b: DoubleDouble) throws -> DoubleDouble {
        try make { rm_xprecfft_sub(c(a), c(b), $0, $1) }
    }

    /// Returns `a * b`.
    public static func mul(_ a: DoubleDouble, _ b: DoubleDouble) throws -> DoubleDouble {
        try make { rm_xprecfft_mul(c(a), c(b), $0, $1) }
    }

    /// Returns `a / b`.
    public static func div(_ a: DoubleDouble, _ b: DoubleDouble) throws -> DoubleDouble {
        try make { rm_xprecfft_div(c(a), c(b), $0, $1) }
    }

    /// Returns minus `value`.
    public static func neg(_ value: DoubleDouble) throws -> DoubleDouble {
        try make { rm_xprecfft_neg(c(value), $0, $1) }
    }

    /// Returns the square root of `value`.
    public static func sqrt(_ value: DoubleDouble) throws -> DoubleDouble {
        try make { rm_xprecfft_sqrt(c(value), $0, $1) }
    }

    /// Returns the root of unity `exp(2 pi i k / n)`.
    public static func unit(k: Int, n: Int) throws -> ComplexDouble {
        try requireUnsigned(k, "k")
        try requireUnsigned(n, "n")
        var out = zeroComplex
        try invoke { rm_xprecfft_unit(UInt64(k), UInt64(n), &out, $0) }
        return ComplexDouble(
            re: DoubleDouble(hi: out.re.hi, lo: out.re.lo),
            im: DoubleDouble(hi: out.im.hi, lo: out.im.lo))
    }

    // MARK: Scratch lengths

    private static func count(_ n: Int, _ m: Int?, _ call: (Int, Int, UnsafeMutablePointer<Int>, CDetail) -> Int32) throws -> Int {
        try requireUnsigned(n, "n")
        try requireUnsigned(m ?? 0, "count")
        var out = 0
        try invoke { call(n, m ?? 0, &out, $0) }
        return out
    }

    /// Returns the scratch length (a count of complex numbers) for `n` samples.
    public static func fftScratchLen(_ n: Int) throws -> Int {
        try count(n, nil) { n, _, out, d in rm_xprecfft_fft_scratch_len(n, out, d) }
    }

    /// Returns the scratch length for a convolution of `n` and `m` samples.
    public static func convolveScratchLen(_ n: Int, _ m: Int) throws -> Int {
        try count(n, m) { n, m, out, d in rm_xprecfft_convolve_scratch_len(n, m, out, d) }
    }

    /// Returns the scratch length for a chirp transform of `n` samples with `count` results.
    public static func cztScratchLen(_ n: Int, count: Int) throws -> Int {
        try Self.count(n, count) { n, m, out, d in rm_xprecfft_czt_scratch_len(n, m, out, d) }
    }

    /// Returns the scratch length for a deconvolution of `n` samples.
    public static func deconvolveScratchLen(_ n: Int) throws -> Int {
        try count(n, nil) { n, _, out, d in rm_xprecfft_deconvolve_scratch_len(n, out, d) }
    }

    // MARK: Transforms

    /// Fourier transform of complex samples. `direction` is -1 (forward) or 1 (inverse).
    public static func fft(_ x: [Double], direction: Int = -1) throws -> [Double] {
        try fftCall(x, direction, nil).values
    }

    /// Fourier transform with the standard deviations `stdDev` (`re`, `im` for each sample, or one pair for all).
    public static func fftU(_ x: [Double], stdDev: [Double], direction: Int = -1) throws -> Uncertain {
        try fftCall(x, direction, stdDev)
    }

    private static func fftCall(_ x: [Double], _ direction: Int, _ std: [Double]?) throws -> Uncertain {
        try requireMultiple(x, 4, "x")
        let n = x.count / 4
        let arena = Arena()
        let scratchLen = try fftScratchLen(n)
        let scratch = arena.output(scratchLen, zeroComplex)
        let input = arena.input(toComplexes(x), zeroComplex)
        let out = arena.output(n, zeroComplex)
        guard let std else {
            try invoke { rm_xprecfft_fft(input, n, Int32(truncatingIfNeeded: direction), out, n, scratch, scratchLen, $0) }
            return Uncertain(values: fromComplexes(arena.read(out, n)), variances: [])
        }
        try requireMultiple(std, 2, "std_dev")
        let sd = arena.input(toStdDevs(std), zeroStdDev)
        let variance = arena.output(n, zeroVariance)
        try invoke {
            rm_xprecfft_fft_u(input, n, Int32(truncatingIfNeeded: direction), sd, std.count / 2,
                              out, n, variance, n, scratch, scratchLen, $0)
        }
        return Uncertain(values: fromComplexes(arena.read(out, n)),
                         variances: fromVariances(arena.read(variance, n)))
    }

    /// Fourier transform of real samples. It returns `n / 2 + 1` complex values.
    public static func rfft(_ x: [Double]) throws -> [Double] {
        try rfftCall(x, nil).values
    }

    /// Real Fourier transform with one standard deviation for each sample, or one for all.
    public static func rfftU(_ x: [Double], stdDev: [Double]) throws -> Uncertain {
        try rfftCall(x, stdDev)
    }

    private static func rfftCall(_ x: [Double], _ std: [Double]?) throws -> Uncertain {
        try requireMultiple(x, 2, "x")
        let n = x.count / 2
        let bins = n / 2 + 1
        let arena = Arena()
        let scratchLen = try fftScratchLen(n)
        let scratch = arena.output(scratchLen, zeroComplex)
        let input = arena.input(toDoubleDoubles(x), zeroDouble)
        let out = arena.output(bins, zeroComplex)
        guard let std else {
            try invoke { rm_xprecfft_rfft(input, n, out, bins, scratch, scratchLen, $0) }
            return Uncertain(values: fromComplexes(arena.read(out, bins)), variances: [])
        }
        let sd = arena.input(std.map { rm_xprecfft_std_dev(re: $0, im: 0) }, zeroStdDev)
        let variance = arena.output(bins, zeroVariance)
        try invoke {
            rm_xprecfft_rfft_u(input, n, sd, std.count, out, bins, variance, bins, scratch, scratchLen, $0)
        }
        return Uncertain(values: fromComplexes(arena.read(out, bins)),
                         variances: fromVariances(arena.read(variance, bins)))
    }

    /// Inverse of `rfft`: turns a half spectrum into `n` real samples.
    public static func irfft(_ x: [Double], n: Int) throws -> [Double] {
        try requireMultiple(x, 4, "x")
        try requireUnsigned(n, "n")
        let arena = Arena()
        let scratchLen = try fftScratchLen(n)
        let scratch = arena.output(scratchLen, zeroComplex)
        let input = arena.input(toComplexes(x), zeroComplex)
        let out = arena.output(n, zeroDouble)
        try invoke { rm_xprecfft_irfft(input, x.count / 4, out, n, scratch, scratchLen, $0) }
        return fromDoubleDoubles(arena.read(out, n))
    }

    /// Convolution of two real lists. The result has `na + nb - 1` values.
    public static func convolve(_ a: [Double], _ b: [Double]) throws -> [Double] {
        try convolveCall(a, b, nil, nil).values
    }

    /// Convolution with the standard deviations of `a` and of `b` (one value for each sample, or one for all).
    public static func convolveU(_ a: [Double], _ b: [Double], stdDevA: [Double], stdDevB: [Double]) throws -> Uncertain {
        try convolveCall(a, b, stdDevA, stdDevB)
    }

    private static func convolveCall(_ a: [Double], _ b: [Double], _ sa: [Double]?, _ sb: [Double]?) throws -> Uncertain {
        try requireMultiple(a, 2, "a")
        try requireMultiple(b, 2, "b")
        let na = a.count / 2
        let nb = b.count / 2
        let total = max(0, na + nb - 1)
        let arena = Arena()
        let scratchLen = try convolveScratchLen(na, nb)
        let scratch = arena.output(scratchLen, zeroComplex)
        let pa = arena.input(toDoubleDoubles(a), zeroDouble)
        let pb = arena.input(toDoubleDoubles(b), zeroDouble)
        let out = arena.output(total, zeroDouble)
        guard let sa, let sb else {
            try invoke { rm_xprecfft_convolve(pa, na, pb, nb, out, total, scratch, scratchLen, $0) }
            return Uncertain(values: fromDoubleDoubles(arena.read(out, total)), variances: [])
        }
        let qa = arena.input(sa, 0.0)
        let qb = arena.input(sb, 0.0)
        let variance = arena.output(total, 0.0)
        try invoke {
            rm_xprecfft_convolve_u(pa, na, pb, nb, qa, sa.count, qb, sb.count, out, total,
                                   variance, total, scratch, scratchLen, $0)
        }
        return Uncertain(values: fromDoubleDoubles(arena.read(out, total)),
                         variances: arena.read(variance, total))
    }

    /// Chirp transform: `count` values of the transform at `start + k * step`.
    public static func czt(_ x: [Double], start: Double, step: Double, count: Int) throws -> [Double] {
        try cztCall(x, start, step, count, nil).values
    }

    /// Chirp transform with the standard deviations `stdDev` (`re`, `im` for each sample, or one pair for all).
    public static func cztU(_ x: [Double], start: Double, step: Double, count: Int, stdDev: [Double]) throws -> Uncertain {
        try cztCall(x, start, step, count, stdDev)
    }

    private static func cztCall(_ x: [Double], _ start: Double, _ step: Double, _ count: Int, _ std: [Double]?) throws -> Uncertain {
        try requireMultiple(x, 4, "x")
        try requireUnsigned(count, "count")
        let n = x.count / 4
        let arena = Arena()
        let scratchLen = try cztScratchLen(n, count: count)
        let scratch = arena.output(scratchLen, zeroComplex)
        let input = arena.input(toComplexes(x), zeroComplex)
        let out = arena.output(count, zeroComplex)
        guard let std else {
            try invoke { rm_xprecfft_czt(input, n, start, step, out, count, scratch, scratchLen, $0) }
            return Uncertain(values: fromComplexes(arena.read(out, count)), variances: [])
        }
        try requireMultiple(std, 2, "std_dev")
        let sd = arena.input(toStdDevs(std), zeroStdDev)
        let variance = arena.output(count, zeroVariance)
        try invoke {
            rm_xprecfft_czt_u(input, n, start, step, sd, std.count / 2, out, count, variance, count,
                              scratch, scratchLen, $0)
        }
        return Uncertain(values: fromComplexes(arena.read(out, count)),
                         variances: fromVariances(arena.read(variance, count)))
    }

    /// Circular deconvolution of `y` by the kernel `h`.
    public static func deconvolve(_ y: [Double], _ h: [Double]) throws -> Deconvolution {
        try deconvolveCall(y, h, nil)
    }

    /// Circular deconvolution with one standard deviation for each sample of `y`, or one for all.
    public static func deconvolveU(_ y: [Double], _ h: [Double], stdDev: [Double]) throws -> Deconvolution {
        try deconvolveCall(y, h, stdDev)
    }

    private static func deconvolveCall(_ y: [Double], _ h: [Double], _ std: [Double]?) throws -> Deconvolution {
        try requireMultiple(y, 2, "y")
        try requireMultiple(h, 2, "h")
        let n = y.count / 2
        let arena = Arena()
        let scratchLen = try deconvolveScratchLen(n)
        let scratch = arena.output(scratchLen, zeroComplex)
        let py = arena.input(toDoubleDoubles(y), zeroDouble)
        let ph = arena.input(toDoubleDoubles(h), zeroDouble)
        let out = arena.output(n, zeroDouble)
        let factor = arena.output(1, 0.0)
        guard let std else {
            try invoke { rm_xprecfft_deconvolve(py, n, ph, h.count / 2, out, n, scratch, scratchLen, factor, $0) }
            return Deconvolution(values: fromDoubleDoubles(arena.read(out, n)), factor: factor.pointee, variances: [])
        }
        let sd = arena.input(std, 0.0)
        let variance = arena.output(n, 0.0)
        try invoke {
            rm_xprecfft_deconvolve_u(py, n, ph, h.count / 2, sd, std.count, out, n, variance, n,
                                     scratch, scratchLen, factor, $0)
        }
        return Deconvolution(values: fromDoubleDoubles(arena.read(out, n)), factor: factor.pointee,
                             variances: arena.read(variance, n))
    }

    /// Turns a complex value and its variance into the standard deviation of the amplitude and of the phase.
    public static func amplitudePhaseUncertainty(_ value: ComplexDouble, _ variance: Variance) throws -> PolarUncertainty {
        var out = rm_xprecfft_polar_uncertainty(amplitude: 0, phase: 0)
        let v = CComplex(re: c(value.re), im: c(value.im))
        let w = rm_xprecfft_variance(re: variance.re, im: variance.im, cov: variance.cov)
        try invoke { rm_xprecfft_amplitude_phase_uncertainty(v, w, &out, $0) }
        return PolarUncertainty(amplitude: out.amplitude, phase: out.phase)
    }

    // MARK: Float forms

    /// `Float` form of `fft`: the samples go in as `Double` and the result is rounded to `Float`.
    @_disfavoredOverload
    public static func fft(_ x: [Float], direction: Int = -1) throws -> [Float] {
        try fft(x.map(Double.init), direction: direction).map(Float.init)
    }

    /// `Float` form of `rfft`.
    @_disfavoredOverload
    public static func rfft(_ x: [Float]) throws -> [Float] {
        try rfft(x.map(Double.init)).map(Float.init)
    }

    /// `Float` form of `irfft`.
    @_disfavoredOverload
    public static func irfft(_ x: [Float], n: Int) throws -> [Float] {
        try irfft(x.map(Double.init), n: n).map(Float.init)
    }

    /// `Float` form of `convolve`.
    @_disfavoredOverload
    public static func convolve(_ a: [Float], _ b: [Float]) throws -> [Float] {
        try convolve(a.map(Double.init), b.map(Double.init)).map(Float.init)
    }

    /// `Float` form of `czt`.
    @_disfavoredOverload
    public static func czt(_ x: [Float], start: Double, step: Double, count: Int) throws -> [Float] {
        try czt(x.map(Double.init), start: start, step: step, count: count).map(Float.init)
    }
}
