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

    /** Return exp(-2 pi i k / n)'s unit: the point `k` of the `n` points of the unit circle. */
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

    /** @return array{\FFI\CData, int} the scratch buffer as a complex pointer, and its length */
    private static function scratch(int $elements): array
    {
        $buffer = Native::doubles($elements * self::COMPLEX);
        return [$buffer, Native::pointer('rm_xprecfft_complex', $buffer)];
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
        [$keep, $scratch] = self::scratch(self::fftScratchLen($n));
        $scratchLen = intdiv(count_scratch($keep), self::COMPLEX);
        $in = Native::doubles(count($x), $x);
        $out = Native::doubles(count($x));
        $inPointer = Native::pointer('rm_xprecfft_complex', $in);
        $outPointer = Native::pointer('rm_xprecfft_complex', $out);
        if ($std === null) {
            Native::call('fft', $inPointer, $n, $direction, $outPointer, $n, $scratch, $scratchLen);
            return new Uncertain(Native::read($out, count($x)), []);
        }
        self::multiple($std, 2, 'std_dev');
        $stdBuffer = Native::doubles(count($std), $std);
        $variance = Native::doubles(3 * $n);
        Native::call(
            'fft_u',
            $inPointer,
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
}
