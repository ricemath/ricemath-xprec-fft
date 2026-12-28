<?php

declare(strict_types=1);

// Checks the errors, the unit, the scratch lengths and repeated calls.

require __DIR__ . '/support.php';

use RiceMath\XprecFft\ComplexDouble;
use RiceMath\XprecFft\DoubleDouble;
use RiceMath\XprecFft\ErrorKind;
use RiceMath\XprecFft\Variance;
use RiceMath\XprecFft\XprecFft;
use RiceMath\XprecFft\XprecFftException;

function expect(callable $call, ErrorKind $kind, string $name): void
{
    try {
        $call();
    } catch (XprecFftException $error) {
        check($error->kind === $kind, "kind {$error->kind->name} for $name");
        check($error->argument === $name, "name {$error->argument}, wanted $name");
        check($error->reason !== '', "reason for $name");
        return;
    }
    check(false, "no error for $name");
}

$invalid = ErrorKind::InvalidInput;
expect(static fn () => XprecFft::unit(1, 0), $invalid, 'n');
expect(static fn () => XprecFft::sqrt(new DoubleDouble(-1.0, 0.0)), $invalid, 'self');
expect(static fn () => XprecFft::fft([]), $invalid, 'x');
expect(static fn () => XprecFft::fft([1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 0), $invalid, 'direction');
expect(static fn () => XprecFft::fft([1.0, 0.0, 0.0]), ErrorKind::Length, 'x');
expect(static fn () => XprecFft::fft([NAN, 0.0, 0.0, 0.0]), $invalid, 'x');
expect(static fn () => XprecFft::fftU([1.0, 0.0, 0.0, 0.0], [-1.0, 0.0]), $invalid, 'std_dev');
expect(static fn () => XprecFft::convolveU([1.0, 0.0], [1.0, 0.0], [-1.0], [0.0]), $invalid, 'std_dev_a');
expect(static fn () => XprecFft::convolveU([1.0, 0.0], [1.0, 0.0], [0.0], [-1.0]), $invalid, 'std_dev_b');
expect(static fn () => XprecFft::unit(-1, 4), ErrorKind::Overflow, 'k');
expect(
    static fn () => XprecFft::amplitudePhaseUncertainty(
        new ComplexDouble(new DoubleDouble(0.0), new DoubleDouble(0.0)),
        new Variance(1.0, 1.0, 0.0),
    ),
    $invalid,
    'value',
);

// The process still works after the errors.
$quarter = XprecFft::unit(1, 4);
check(abs($quarter->im->hi - 1.0) < 1e-30, 'unit(1, 4) = i');
check(XprecFft::fftScratchLen(8) > 0, 'fftScratchLen');
check(XprecFft::convolveScratchLen(4, 3) > 0, 'convolveScratchLen');
check(XprecFft::cztScratchLen(4, 5) > 0, 'cztScratchLen');
check(XprecFft::deconvolveScratchLen(4) > 0, 'deconvolveScratchLen');
check(XprecFft::isFinite(XprecFft::create(1.0, 1e-20)), 'isFinite');
check(XprecFft::hi(XprecFft::fromDouble(2.5)) === 2.5, 'hi');
check(XprecFft::lo(XprecFft::neg(XprecFft::create(1.0, 1e-20))) === -1e-20, 'lo');
$polar = XprecFft::amplitudePhaseUncertainty(
    new ComplexDouble(new DoubleDouble(3.0), new DoubleDouble(4.0)),
    new Variance(0.01, 0.01, 0.0),
);
check(abs($polar->amplitude - 0.1) < 1e-12, 'amplitude uncertainty');
check(abs($polar->phase - 0.02) < 1e-12, 'phase uncertainty');

// irfft undoes rfft: 8 real samples give 5 bins, and 8 samples again.
$real = realSamples(8, 1);
$back = XprecFft::irfft(XprecFft::rfft($real), 8);
for ($i = 0; $i < 16; $i++) {
    check(abs($back[$i] - $real[$i]) < 1e-12, "irfft sample $i");
}

// PHP has no threads in the CLI: repeated calls give the same bits.
$x = complexSamples(12);
$want = bits(XprecFft::fft($x));
for ($i = 0; $i < 200; $i++) {
    check(bits(XprecFft::fft($x)) === $want, 'repeated result differs');
}
echo "errors PASS\n";
echo "errors NOTE: no thread test: the PHP CLI has no threads\n";
