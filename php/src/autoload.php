<?php

declare(strict_types=1);

// A loader for use without Composer: require this file once.
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\XprecFft\\';
    if (str_starts_with($class, $prefix)) {
        $file = __DIR__ . '/' . substr($class, strlen($prefix)) . '.php';
        if (is_file($file)) {
            require $file;
        }
    }
});
