<?php

declare(strict_types=1);

// Checks php/README.md: no "in preparation" mark, the example output, one table line for each function.
// Argument 1: the file with the output of the example that the gate ran.

require __DIR__ . '/support.php';

$page = (string) file_get_contents(root() . '/php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says: in preparation');
check(preg_match('/```php\n(.*?)```/s', $page) === 1, 'the page has no PHP example');
check(preg_match('/\nOutput:\n\n```text\n(.*?)```/s', $page, $out) === 1, 'the page has no output of the example');
check(isset($argv[1]) && is_file($argv[1]), 'give the file with the output of the example');
check((string) file_get_contents($argv[1]) === $out[1], 'the output of the example differs from the page');
foreach (['Maven Central', 'Packagist', 'NuGet', 'composer require ricemath/'] as $banned) {
    check(!str_contains($page, $banned . ' is') && !str_contains($page, 'composer require ricemath/'), "the page must not say: $banned");
}
preg_match_all('/int32_t\s+rm_xprecfft_(\w+)\s*\(/', (string) file_get_contents(root() . '/capi/include/ricemath_xprec_fft.h'), $found);
check(count($found[1]) > 0, 'no function found in the C header');
$rows = [];
foreach (explode("\n", $page) as $line) {
    if (str_starts_with($line, '|')) {
        $rows[] = $line;
    }
}
foreach ($found[1] as $name) {
    $php = match ($name) {
        'new' => 'create',
        'from' => 'fromDouble',
        default => lcfirst(str_replace('_', '', ucwords($name, '_'))),
    };
    $seen = false;
    foreach ($rows as $row) {
        $seen = $seen || str_contains($row, '`' . $php . '`');
    }
    check($seen, "the table of the page has no line for $php");
}
foreach (['## Release notes', '## Install', '## Errors'] as $heading) {
    check(str_contains($page, $heading), "the page has no heading $heading");
}
echo "page PASS\n";
