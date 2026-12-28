<?php

declare(strict_types=1);

namespace RiceMath\XprecFft;

/**
 * Fourier transforms, convolution, chirp transforms and deconvolution with about 32 digits.
 *
 * Arrays are flat lists of floats. A real sample is two floats (`hi`, `lo`). A complex sample is
 * four floats (`re.hi`, `re.lo`, `im.hi`, `im.lo`). All methods are static.
 */
final class XprecFft
{
    private const COMPLEX = 4;

    private function __construct()
    {
    }

    // ---- Checks ----

    private static function multiple(array $values, int $width, string $name): void
    {
        if (count($values) % $width !== 0) {
            throw new XprecFftException(ErrorKind::Length, $name, 'wrong length');
        }
    }

    private static function unsigned(int $value, string $name): void
    {
        if ($value < 0) {
            throw new XprecFftException(ErrorKind::Overflow, $name, 'value does not fit');
        }
    }

    // ---- Scalars ----

    private static function scalar(string $name, DoubleDouble ...$values): DoubleDouble
    {
        $out = Native::doubles(2);
        Native::call($name, ...[...array_map(Native::dd(...), $values), Native::pointer('rm_xprecfft_double', $out)]);
        return new DoubleDouble($out[0], $out[1]);
    }

    private static function part(string $name, DoubleDouble $value): float
    {
        $out = Native::doubles(1);
        Native::call($name, Native::dd($value), Native::pointer('double', $out));
        return $out[0];
    }

    /** Make a DoubleDouble from `hi` and `lo`. The C library normalises it. */
    public static function create(float $hi, float $lo = 0.0): DoubleDouble
    {
        $out = Native::doubles(2);
        Native::call('new', $hi, $lo, Native::pointer('rm_xprecfft_double', $out));
        return new DoubleDouble($out[0], $out[1]);
    }

    /** Make a DoubleDouble from one float. */
    public static function fromDouble(float $value): DoubleDouble
    {
        $out = Native::doubles(2);
        Native::call('from', $value, Native::pointer('rm_xprecfft_double', $out));
        return new DoubleDouble($out[0], $out[1]);
    }

    /** Return the `hi` part. */
    public static function hi(DoubleDouble $value): float
    {
        return self::part('hi', $value);
    }

    /** Return the `lo` part. */
    public static function lo(DoubleDouble $value): float
    {
        return self::part('lo', $value);
    }

    /** Return true when the value is finite. */
    public static function isFinite(DoubleDouble $value): bool
    {
        $out = Native::ffi()->new('int32_t[1]');
        Native::call('is_finite', Native::dd($value), Native::ffi()->cast('int32_t *', $out));
        return $out[0] !== 0;
    }

    /** Return a + b. */
    public static function add(DoubleDouble $a, DoubleDouble $b): DoubleDouble
    {
        return self::scalar('add', $a, $b);
    }

    /** Return a - b. */
    public static function sub(DoubleDouble $a, DoubleDouble $b): DoubleDouble
    {
        return self::scalar('sub', $a, $b);
    }

    /** Return a * b. */
    public static function mul(DoubleDouble $a, DoubleDouble $b): DoubleDouble
    {
        return self::scalar('mul', $a, $b);
    }

    /** Return a / b. */
    public static function div(DoubleDouble $a, DoubleDouble $b): DoubleDouble
    {
        return self::scalar('div', $a, $b);
    }

    /** Return -value. */
    public static function neg(DoubleDouble $value): DoubleDouble
    {
        return self::scalar('neg', $value);
    }

    /** Return the square root. A negative value is an InvalidInput error. */
    public static function sqrt(DoubleDouble $value): DoubleDouble
    {
        return self::scalar('sqrt', $value);
    }

    /** Return the point `k` of the `n` equal points of the unit circle. */
    public static function unit(int $k, int $n): ComplexDouble
    {
        self::unsigned($k, 'k');
        self::unsigned($n, 'n');
        $out = Native::doubles(self::COMPLEX);
        Native::call('unit', $k, $n, Native::pointer('rm_xprecfft_complex', $out));
        return new ComplexDouble(new DoubleDouble($out[0], $out[1]), new DoubleDouble($out[2], $out[3]));
    }

    // ---- Scratch lengths ----

    private static function count(string $name, int ...$sizes): int
    {
        foreach ($sizes as $size) {
            self::unsigned($size, 'n');
        }
        $out = Native::ffi()->new('size_t[1]');
        Native::call($name, ...[...$sizes, Native::ffi()->cast('size_t *', $out)]);
        return $out[0];
    }

    /** Return the scratch length of `fft` for `n` samples, in complex numbers. */
    public static function fftScratchLen(int $n): int
    {
        return self::count('fft_scratch_len', $n);
    }

    /** Return the scratch length of `convolve`, in complex numbers. */
    public static function convolveScratchLen(int $n, int $m): int
    {
        return self::count('convolve_scratch_len', $n, $m);
    }

    /** Return the scratch length of `czt`, in complex numbers. */
    public static function cztScratchLen(int $n, int $count): int
    {
        return self::count('czt_scratch_len', $n, $count);
    }

    /** Return the scratch length of `deconvolve`, in complex numbers. */
    public static function deconvolveScratchLen(int $n): int
    {
        return self::count('deconvolve_scratch_len', $n);
    }

    /** @return array{\FFI\CData, \FFI\CData, int} the buffer to keep, a complex pointer, the length */
    private static function scratch(int $elements): array
    {
        $buffer = Native::doubles($elements * self::COMPLEX);
        return [$buffer, Native::pointer('rm_xprecfft_complex', $buffer), $elements];
    }

    private static function cx(array $values): array
    {
        $buffer = Native::doubles(count($values), $values);
        return [$buffer, Native::pointer('rm_xprecfft_complex', $buffer)];
    }

    private static function dbl(array $values): array
    {
        $buffer = Native::doubles(count($values), $values);
        return [$buffer, Native::pointer('rm_xprecfft_double', $buffer)];
    }

    // ---- Transforms ----

    /**
     * Return the transform of complex samples. `$direction` is -1 (forward) or 1 (inverse).
     *
     * @param list<float> $x
     * @return list<float>
     */
    public static function fft(array $x, int $direction = -1): array
    {
        return self::fftCall($x, $direction, null)->values;
    }

    /**
     * Return the transform with variances. `$stdDev` has a pair (re, im) for each sample, or one pair.
     *
     * @param list<float> $x
     * @param list<float> $stdDev
     */
    public static function fftU(array $x, array $stdDev, int $direction = -1): Uncertain
    {
        return self::fftCall($x, $direction, $stdDev);
    }

    private static function fftCall(array $x, int $direction, ?array $std): Uncertain
    {
        self::multiple($x, self::COMPLEX, 'x');
        $n = intdiv(count($x), self::COMPLEX);
        [$k1, $scratch, $scratchLen] = self::scratch(self::fftScratchLen($n));
        [$k2, $in] = self::cx($x);
        $out = Native::doubles(count($x));
        $outPointer = Native::pointer('rm_xprecfft_complex', $out);
        if ($std === null) {
            Native::call('fft', $in, $n, $direction, $outPointer, $n, $scratch, $scratchLen);
            return new Uncertain(Native::read($out, count($x)), []);
        }
        self::multiple($std, 2, 'std_dev');
        $stdBuffer = Native::doubles(count($std), $std);
        $variance = Native::doubles(3 * $n);
        Native::call(
            'fft_u',
            $in,
            $n,
            $direction,
            Native::pointer('rm_xprecfft_std_dev', $stdBuffer),
            intdiv(count($std), 2),
            $outPointer,
            $n,
            Native::pointer('rm_xprecfft_variance', $variance),
            $n,
            $scratch,
            $scratchLen,
        );
        return new Uncertain(Native::read($out, count($x)), Native::read($variance, 3 * $n));
    }

    /**
     * Return the transform of real samples: `n / 2 + 1` complex values.
     *
     * @param list<float> $x
     * @return list<float>
     */
    public static function rfft(array $x): array
    {
        return self::rfftCall($x, null)->values;
    }

    /**
     * Return the transform of real samples with variances. `$stdDev` has one float for each
     * sample, or one float for all samples.
     *
     * @param list<float> $x
     * @param list<float> $stdDev
     */
    public static function rfftU(array $x, array $stdDev): Uncertain
    {
        return self::rfftCall($x, $stdDev);
    }

    private static function rfftCall(array $x, ?array $std): Uncertain
    {
        self::multiple($x, 2, 'x');
        $n = intdiv(count($x), 2);
        $bins = intdiv($n, 2) + 1;
        [$k1, $scratch, $scratchLen] = self::scratch(self::fftScratchLen($n));
        [$k2, $in] = self::dbl($x);
        $out = Native::doubles($bins * self::COMPLEX);
        $outPointer = Native::pointer('rm_xprecfft_complex', $out);
        if ($std === null) {
            Native::call('rfft', $in, $n, $outPointer, $bins, $scratch, $scratchLen);
            return new Uncertain(Native::read($out, $bins * self::COMPLEX), []);
        }
        $pairs = [];
        foreach ($std as $value) {
            array_push($pairs, $value, 0.0);
        }
        $stdBuffer = Native::doubles(count($pairs), $pairs);
        $variance = Native::doubles(3 * $bins);
        Native::call(
            'rfft_u',
            $in,
            $n,
            Native::pointer('rm_xprecfft_std_dev', $stdBuffer),
            count($std),
            $outPointer,
            $bins,
            Native::pointer('rm_xprecfft_variance', $variance),
            $bins,
            $scratch,
            $scratchLen,
        );
        return new Uncertain(Native::read($out, $bins * self::COMPLEX), Native::read($variance, 3 * $bins));
    }

    /**
     * Return `$n` real samples (two floats each) from the half spectrum of complex values.
     *
     * @param list<float> $x
     * @return list<float>
     */
    public static function irfft(array $x, int $n): array
    {
        self::multiple($x, self::COMPLEX, 'x');
        self::unsigned($n, 'n');
        [$k1, $scratch, $scratchLen] = self::scratch(self::fftScratchLen($n));
        [$k2, $in] = self::cx($x);
        $out = Native::doubles(2 * $n);
        Native::call(
            'irfft',
            $in,
            intdiv(count($x), self::COMPLEX),
            Native::pointer('rm_xprecfft_double', $out),
            $n,
            $scratch,
            $scratchLen,
        );
        return Native::read($out, 2 * $n);
    }

    /**
     * Return the linear convolution of two real lists: `na + nb - 1` values.
     *
     * @param list<float> $a
     * @param list<float> $b
     * @return list<float>
     */
    public static function convolve(array $a, array $b): array
    {
        return self::convolveCall($a, $b, null, null)->values;
    }

    /**
     * Return the convolution with variances. Each deviation list has one float for each sample,
     * or one float for all samples.
     *
     * @param list<float> $a
     * @param list<float> $b
     * @param list<float> $stdDevA
     * @param list<float> $stdDevB
     */
    public static function convolveU(array $a, array $b, array $stdDevA, array $stdDevB): Uncertain
    {
        return self::convolveCall($a, $b, $stdDevA, $stdDevB);
    }

    private static function convolveCall(array $a, array $b, ?array $sa, ?array $sb): Uncertain
    {
        self::multiple($a, 2, 'a');
        self::multiple($b, 2, 'b');
        $na = intdiv(count($a), 2);
        $nb = intdiv(count($b), 2);
        $total = max(0, $na + $nb - 1);
        [$k1, $scratch, $scratchLen] = self::scratch(self::convolveScratchLen($na, $nb));
        [$k2, $pa] = self::dbl($a);
        [$k3, $pb] = self::dbl($b);
        $out = Native::doubles(2 * $total);
        $outPointer = Native::pointer('rm_xprecfft_double', $out);
        if ($sa === null || $sb === null) {
            Native::call('convolve', $pa, $na, $pb, $nb, $outPointer, $total, $scratch, $scratchLen);
            return new Uncertain(Native::read($out, 2 * $total), []);
        }
        $bufferA = Native::doubles(count($sa), $sa);
        $bufferB = Native::doubles(count($sb), $sb);
        $variance = Native::doubles($total);
        Native::call(
            'convolve_u',
            $pa,
            $na,
            $pb,
            $nb,
            Native::pointer('double', $bufferA),
            count($sa),
            Native::pointer('double', $bufferB),
            count($sb),
            $outPointer,
            $total,
            Native::pointer('double', $variance),
            $total,
            $scratch,
            $scratchLen,
        );
        return new Uncertain(Native::read($out, 2 * $total), Native::read($variance, $total));
    }

    /**
     * Return `$count` points of the chirp transform: the sum of x[j] * w^(j * (start + i * step)).
     *
     * @param list<float> $x
     * @return list<float>
     */
    public static function czt(array $x, float $start, float $step, int $count): array
    {
        return self::cztCall($x, $start, $step, $count, null)->values;
    }

    /**
     * Return the chirp transform with variances. `$stdDev` has a pair (re, im) for each sample, or one pair.
     *
     * @param list<float> $x
     * @param list<float> $stdDev
     */
    public static function cztU(array $x, float $start, float $step, int $count, array $stdDev): Uncertain
    {
        return self::cztCall($x, $start, $step, $count, $stdDev);
    }

    private static function cztCall(array $x, float $start, float $step, int $count, ?array $std): Uncertain
    {
        self::multiple($x, self::COMPLEX, 'x');
        self::unsigned($count, 'count');
        $n = intdiv(count($x), self::COMPLEX);
        [$k1, $scratch, $scratchLen] = self::scratch(self::cztScratchLen($n, $count));
        [$k2, $in] = self::cx($x);
        $out = Native::doubles(self::COMPLEX * $count);
        $outPointer = Native::pointer('rm_xprecfft_complex', $out);
        if ($std === null) {
            Native::call('czt', $in, $n, $start, $step, $outPointer, $count, $scratch, $scratchLen);
            return new Uncertain(Native::read($out, self::COMPLEX * $count), []);
        }
        self::multiple($std, 2, 'std_dev');
        $stdBuffer = Native::doubles(count($std), $std);
        $variance = Native::doubles(3 * $count);
        Native::call(
            'czt_u',
            $in,
            $n,
            $start,
            $step,
            Native::pointer('rm_xprecfft_std_dev', $stdBuffer),
            intdiv(count($std), 2),
            $outPointer,
            $count,
            Native::pointer('rm_xprecfft_variance', $variance),
            $count,
            $scratch,
            $scratchLen,
        );
        return new Uncertain(Native::read($out, self::COMPLEX * $count), Native::read($variance, 3 * $count));
    }

    /**
     * Return y deconvolved by the kernel h (circular).
     *
     * @param list<float> $y
     * @param list<float> $h
     */
    public static function deconvolve(array $y, array $h): Deconvolution
    {
        return self::deconvolveCall($y, $h, null);
    }

    /**
     * Return y deconvolved by h, with variances. `$stdDev` has one float for each sample of y.
     *
     * @param list<float> $y
     * @param list<float> $h
     * @param list<float> $stdDev
     */
    public static function deconvolveU(array $y, array $h, array $stdDev): Deconvolution
    {
        return self::deconvolveCall($y, $h, $stdDev);
    }

    private static function deconvolveCall(array $y, array $h, ?array $std): Deconvolution
    {
        self::multiple($y, 2, 'y');
        self::multiple($h, 2, 'h');
        $n = intdiv(count($y), 2);
        $nh = intdiv(count($h), 2);
        [$k1, $scratch, $scratchLen] = self::scratch(self::deconvolveScratchLen($n));
        [$k2, $py] = self::dbl($y);
        [$k3, $ph] = self::dbl($h);
        $out = Native::doubles(2 * $n);
        $outPointer = Native::pointer('rm_xprecfft_double', $out);
        $factor = Native::doubles(1);
        $factorPointer = Native::pointer('double', $factor);
        if ($std === null) {
            Native::call('deconvolve', $py, $n, $ph, $nh, $outPointer, $n, $scratch, $scratchLen, $factorPointer);
            return new Deconvolution(Native::read($out, 2 * $n), $factor[0]);
        }
        $stdBuffer = Native::doubles(count($std), $std);
        $variance = Native::doubles($n);
        Native::call(
            'deconvolve_u',
            $py,
            $n,
            $ph,
            $nh,
            Native::pointer('double', $stdBuffer),
            count($std),
            $outPointer,
            $n,
            Native::pointer('double', $variance),
            $n,
            $scratch,
            $scratchLen,
            $factorPointer,
        );
        return new Deconvolution(Native::read($out, 2 * $n), $factor[0], Native::read($variance, $n));
    }

    /** Return the standard deviation of the amplitude and of the phase of a complex value. */
    public static function amplitudePhaseUncertainty(ComplexDouble $value, Variance $variance): PolarUncertainty
    {
        $cx = Native::doubles(self::COMPLEX, [$value->re->hi, $value->re->lo, $value->im->hi, $value->im->lo]);
        $var = Native::doubles(3, [$variance->re, $variance->im, $variance->cov]);
        $out = Native::doubles(2);
        Native::call(
            'amplitude_phase_uncertainty',
            Native::ffi()->cast('rm_xprecfft_complex *', $cx)[0],
            Native::ffi()->cast('rm_xprecfft_variance *', $var)[0],
            Native::pointer('rm_xprecfft_polar_uncertainty', $out),
        );
        return new PolarUncertainty($out[0], $out[1]);
    }
}
