<?php

declare(strict_types=1);

// Common start of the test programs: report every message as a failure.
error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    throw new ErrorException($message, 0, $level, $file, $line);
});
require dirname(__DIR__) . '/src/autoload.php';

/** Stop the program with exit code 1 when a condition is false. */
function check(bool $condition, string $message): void
{
    if (!$condition) {
        fwrite(STDERR, "FAIL: $message\n");
        exit(1);
    }
}

/** Return the names of the C functions that the headers declare. */
function header_functions(): array
{
    $names = [];
    foreach (glob(dirname(__DIR__, 2) . '/capi/include/*.h') ?: [] as $file) {
        foreach (file($file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
            if (preg_match('/^(?:int32_t|const char \*)\s*(rm_\w+)\(/', $line, $match) === 1) {
                $names[$match[1]] = true;
            }
        }
    }
    return array_keys($names);
}
