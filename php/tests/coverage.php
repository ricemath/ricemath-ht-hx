<?php

declare(strict_types=1);

// Given the C headers, when the wrapper is read, then each function has a call or a reason.
require __DIR__ . '/bootstrap.php';

$names = header_functions();
check($names !== [], 'the headers hold no function');
$source = (string) file_get_contents(dirname(__DIR__) . '/src/Hthx.php');
$reasons = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    $parts = explode("\t", $line, 2);
    check(count($parts) === 2 && $parts[1] !== '', "tsv line without a reason: $line");
    $reasons[$parts[0]] = $parts[1];
}
$missing = [];
foreach ($names as $name) {
    if (!str_contains($source, "'$name'") && !isset($reasons[$name])) {
        $missing[] = $name;
    }
}
check($missing === [], 'no PHP call and no reason for: ' . implode(', ', $missing));
foreach (array_keys($reasons) as $name) {
    check(in_array($name, $names, true), "the tsv names $name, which no header declares");
}
echo 'coverage: ', count($names), " functions, each has a call or a reason\n";
