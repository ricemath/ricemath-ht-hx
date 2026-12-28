<?php

declare(strict_types=1);

// Given the page, when it is read, then it is finished and names each method.
require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
check(!str_contains($page, 'package: in preparation'), 'the page says in preparation');
check(str_contains($page, '## Release notes'), 'no Release notes');
$methods = (new ReflectionClass(RiceMath\HtHx\Hthx::class))->getMethods(ReflectionMethod::IS_STATIC);
check($methods !== [], 'no method');
$missing = [];
foreach ($methods as $method) {
    if (!str_contains($page, '`' . $method->getName() . '`')) {
        $missing[] = $method->getName();
    }
}
check($missing === [], 'the page does not name: ' . implode(', ', $missing));
echo 'page: ', count($methods), " methods are in the table\n";
