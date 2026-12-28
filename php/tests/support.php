<?php

declare(strict_types=1);

// Helpers that the test programs share. Not a test itself.

error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    fwrite(STDERR, "FAIL: PHP message: $message ($file:$line)\n");
    exit(1);
});

require dirname(__DIR__) . '/src/autoload.php';

function root(): string
{
    return dirname(__DIR__, 2);
}

function check(bool $condition, string $message): void
{
    if (!$condition) {
        fwrite(STDERR, "FAIL: $message\n");
        exit(1);
    }
}

/** Return the bit patterns of the floats as hex, joined by commas. */
function bits(array $values): string
{
    $out = [];
    foreach ($values as $value) {
        $out[] = bin2hex(strrev(pack('e', (float) $value)));
    }
    return implode(',', $out);
}

/** Return the floats of a hex bit list. */
function floats(string $hex): array
{
    $out = [];
    foreach (explode(',', $hex) as $part) {
        $out[] = unpack('e', strrev(hex2bin($part)))[1];
    }
    return $out;
}

/** Read the results of the Rust reference program: name, index, hex bit patterns. */
function reference(): array
{
    $path = getenv('XPRECFFT_REFERENCE') ?: root() . '/target/php/reference.txt';
    $map = [];
    foreach (file($path, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) as $line) {
        $parts = explode("\t", $line);
        $map[$parts[0] . '#' . $parts[1]] = $parts[2];
    }
    check(count($map) > 0, 'the reference data is empty: ' . $path);
    return $map;
}

/** Return the fixture rows without the two header lines. */
function fixtures(): array
{
    $lines = file(root() . '/tests/fixtures/values.tsv', FILE_IGNORE_NEW_LINES);
    $rows = [];
    foreach (array_slice($lines, 2) as $line) {
        $rows[] = explode("\t", $line);
    }
    return $rows;
}

function nums(string $text): array
{
    return array_map('floatval', explode(',', $text));
}

function sample(int $i, int $k): float
{
    return (($i * 37 + $k * 11 + 5) % 17) / 8.0 - 1.0;
}

function sd(int $i): float
{
    return (($i * 5 + 3) % 7) / 16.0;
}

function complexSamples(int $n): array
{
    $x = array_fill(0, 4 * $n, 0.0);
    for ($i = 0; $i < $n; $i++) {
        $x[4 * $i] = sample($i, 0);
        $x[4 * $i + 2] = sample($i, 1);
    }
    return $x;
}

function realSamples(int $n, int $k): array
{
    $x = array_fill(0, 2 * $n, 0.0);
    for ($i = 0; $i < $n; $i++) {
        $x[2 * $i] = sample($i, $k);
    }
    return $x;
}
