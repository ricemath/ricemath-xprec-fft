<?php

declare(strict_types=1);

// Replays tests/fixtures/values.tsv and the uncertainty cases, as java/src/test/java/ReplayTest.java does.

require __DIR__ . '/support.php';

use RiceMath\XprecFft\DoubleDouble;
use RiceMath\XprecFft\XprecFft;

/** Check a double-double against the fixture at the limit scale * 2^-100, as the other bindings do. */
function near(DoubleDouble $value, float $hi, float $lo, string $scale, string $label): void
{
    $gap = abs(($value->hi - $hi) + ($value->lo - $lo));
    $limit = (float) $scale * 2.0 ** -100;
    check($gap <= $limit, "fixture $label: gap $gap, limit $limit");
}

function scalars(): void
{
    $checked = 0;
    foreach (fixtures() as $row) {
        $name = $row[0];
        if ($name === 'unit') {
            [$k, $n] = explode(';', $row[1]);
            $u = XprecFft::unit((int) $k, (int) $n);
            $want = nums($row[3]);
            near($u->re, $want[0], $want[1], $row[4], $row[1]);
            near($u->im, $want[2], $want[3], $row[4], $row[1]);
            $checked++;
            continue;
        }
        if (!in_array($name, ['add', 'sub', 'mul', 'div', 'sqrt'], true)) {
            continue;
        }
        $p = nums($row[1]);
        $a = new DoubleDouble($p[0], $p[1]);
        $b = $name === 'sqrt' ? null : new DoubleDouble($p[2], $p[3]);
        $value = match ($name) {
            'add' => XprecFft::add($a, $b),
            'sub' => XprecFft::sub($a, $b),
            'mul' => XprecFft::mul($a, $b),
            'div' => XprecFft::div($a, $b),
            'sqrt' => XprecFft::sqrt($a),
        };
        $want = nums($row[3]);
        near($value, $want[0], $want[1], $row[4], $row[1]);
        $checked++;
    }
    check($checked >= 470, "scalar fixtures checked: $checked");
}

function transforms(array $reference): int
{
    $counter = [];
    $total = 0;
    foreach (fixtures() as $row) {
        $name = $row[0];
        $a = explode(';', $row[1]);
        switch ($name) {
            case 'dft':
                $got = XprecFft::fft(nums($a[1]), (int) $a[0]);
                break;
            case 'rfft':
                $got = XprecFft::rfft(nums($a[0]));
                break;
            case 'convolve':
                $got = XprecFft::convolve(nums($a[0]), nums($a[1]));
                break;
            case 'czt':
                $got = XprecFft::czt(nums($a[3]), (float) $a[0], (float) $a[1], (int) $a[2]);
                break;
            case 'deconvolve':
                $d = XprecFft::deconvolve(nums($a[0]), nums($a[1]));
                $got = [...$d->values, $d->factor];
                break;
            default:
                continue 2;
        }
        $index = $counter[$name] ?? 0;
        $counter[$name] = $index + 1;
        check(bits($got) === ($reference["$name#$index"] ?? null), "fixture $name $index");
        $total++;
    }
    check($total >= 40, "transform fixtures replayed: $total");
    return $total;
}

function uncertainty(array $reference): void
{
    foreach ([[6, 0], [5, 0], [4, 1]] as [$n, $one]) {
        $x = complexSamples($n);
        $std = $one === 1 ? [0.125, 0.25] : array_fill(0, 2 * $n, 0.0);
        for ($i = 0; $one === 0 && $i < $n; $i++) {
            $std[2 * $i] = sd($i);
            $std[2 * $i + 1] = sd($i + 3);
        }
        foreach ([0, 1] as $d) {
            $direction = $d === 0 ? -1 : 1;
            $u = XprecFft::fftU($x, $std, $direction);
            check(bits([...$u->values, ...$u->variances]) === $reference['fft_u#' . ($n * 10 + $d)], "fft_u $n $d");
            check(bits($u->values) === bits(XprecFft::fft($x, $direction)), 'fft_u values');
        }
        $stdReal = $one === 1 ? [0.125] : array_map(sd(...), range(0, $n - 1));
        $r = XprecFft::rfftU(realSamples($n, 2), $stdReal);
        check(bits([...$r->values, ...$r->variances]) === $reference["rfft_u#$n"], "rfft_u $n");
        $z = XprecFft::cztU($x, 0.125, 0.0625, 7, $std);
        check(bits([...$z->values, ...$z->variances]) === $reference["czt_u#$n"], "czt_u $n");
        $zero = XprecFft::fftU($x, [0.0, 0.0]);
        foreach ($zero->variances as $v) {
            check($v === 0.0, 'zero uncertainty gives zero variance');
        }
    }
    $cv = XprecFft::convolveU(realSamples(5, 3), realSamples(3, 4), array_map(sd(...), range(0, 4)), [0.0625]);
    $cw = floats($reference['convolve_u#0']);
    check(bits($cv->values) === bits(array_slice($cw, 0, 14)), 'convolve_u values');
    check(bits($cv->variances) === bits(array_slice($cw, 14)), 'convolve_u variances');
    $h = [4.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    $dc = XprecFft::deconvolveU(realSamples(6, 5), $h, array_map(sd(...), range(0, 5)));
    $dw = floats($reference['deconvolve_u#0']);
    check(bits($dc->values) === bits(array_slice($dw, 0, 12)), 'deconvolve_u values');
    check(bits($dc->variances) === bits(array_slice($dw, 12, 6)), 'deconvolve_u variances');
    check(bits([$dc->factor]) === bits(array_slice($dw, 18)), 'deconvolve_u factor');
}

$reference = reference();
$count = transforms($reference);
scalars();
uncertainty($reference);
echo "replay PASS ($count transform fixtures, double form)\n";
echo "replay NOTE: no float form: a PHP float is a double, and the data has only the double form\n";
// The irfft call has no replay data: its result is checked against rfft in errors.php.
echo "replay NOTE: irfft has no replay data; errors.php checks that irfft undoes rfft\n";
