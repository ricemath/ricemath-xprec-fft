<?php

declare(strict_types=1);

// Checks the order of the loader and the text of its error.

require __DIR__ . '/support.php';

use RiceMath\XprecFft\ErrorKind;
use RiceMath\XprecFft\Native;
use RiceMath\XprecFft\XprecFftException;

$saved = getenv(Native::ENVIRONMENT);
putenv(Native::ENVIRONMENT . '=/nonexistent/first.so');
$list = Native::candidates();
check($list[0] === '/nonexistent/first.so', 'the environment variable comes first');
check(str_ends_with($list[1], 'php' . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . Native::fileName()), 'php/lib/ comes second');
check($list[2] === Native::fileName(), 'the system search comes last');
check(count($list) === 3, 'three places');
putenv(Native::ENVIRONMENT);
check(count(Native::candidates()) === 2, 'without the variable, two places');

try {
    Native::open(['/nonexistent/first.so', '/nonexistent/second.so']);
    check(false, 'no error for a missing library');
} catch (XprecFftException $error) {
    check($error->kind === ErrorKind::Load, 'kind Load');
    check(str_contains($error->reason, '/nonexistent/first.so'), 'the error names the first place');
    check(str_contains($error->reason, '/nonexistent/second.so'), 'the error names the second place');
    check(str_contains($error->reason, Native::ENVIRONMENT), 'the error names the variable');
}
if ($saved !== false) {
    putenv(Native::ENVIRONMENT . '=' . $saved);
}
// The library of this run loads from the first place.
check(Native::ffi() instanceof FFI, 'the library loads');
echo "loader PASS\n";
