<?php

declare(strict_types=1);

// Fails when a function of the C headers has no call in the wrapper and no line in
// php/not-in-this-package.tsv. It reads the names from the headers when it runs.

require __DIR__ . '/support.php';

use RiceMath\XprecFft\XprecFft;

/** Return the C function names (without the prefix) in the header text. */
function headerNames(string $header): array
{
    preg_match_all('/int32_t\s+rm_xprecfft_(\w+)\s*\(/', $header, $found);
    return $found[1];
}

/** Return the PHP method name for a C name. */
function phpName(string $name): string
{
    return match ($name) {
        'new' => 'create',
        'from' => 'fromDouble',
        default => lcfirst(str_replace('_', '', ucwords($name, '_'))),
    };
}

/**
 * Return the names that have no method and no reason.
 *
 * @param list<string> $names
 * @param array<string, string> $reasons
 */
function missing(array $names, array $reasons): array
{
    $out = [];
    foreach ($names as $name) {
        if (!method_exists(XprecFft::class, phpName($name)) && !isset($reasons[$name])) {
            $out[] = $name;
        }
    }
    return $out;
}

/** @return array<string, string> */
function reasons(): array
{
    $out = [];
    foreach (file(root() . '/php/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) as $line) {
        $parts = explode("\t", $line, 2);
        check(count($parts) === 2 && trim($parts[1]) !== '', "bad line in not-in-this-package.tsv: $line");
        $out[$parts[0]] = $parts[1];
    }
    return $out;
}

$names = headerNames((string) file_get_contents(root() . '/capi/include/ricemath_xprec_fft.h'));
check(count($names) > 0, 'no function found in the C header');
$reasons = reasons();

// The check must fail and name a function that has neither a call nor a reason.
check(missing([...$names, 'bulk_probe'], $reasons) === ['bulk_probe'], 'the check does not find a missing function');

foreach ($reasons as $name => $reason) {
    check(in_array($name, $names, true), "not-in-this-package.tsv names a function that is not in the header: $name");
    echo "coverage NOTE: $name is not in this package: $reason\n";
}
$lost = missing($names, $reasons);
check($lost === [], 'no PHP call and no reason for: ' . implode(', ', $lost));
echo 'coverage PASS (' . count($names) . " functions in the headers)\n";
