<?php

declare(strict_types=1);

// Load the classes of the package when Composer is not in use.
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\HtHx\\';
    if (str_starts_with($class, $prefix)) {
        $file = __DIR__ . '/' . substr($class, strlen($prefix)) . '.php';
        if (is_file($file)) {
            require $file;
        }
    }
});
