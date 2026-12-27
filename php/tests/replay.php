<?php

declare(strict_types=1);

// Given the fixture results of the repository, when each call is repeated, then every bit agrees.
require __DIR__ . '/bootstrap.php';

use RiceMath\HtHx\Arrangement;
use RiceMath\HtHx\HtHxException;
use RiceMath\HtHx\Hthx;

const NAMES = [
    'crossflow_cmax_mixed_effectiveness', 'crossflow_cmin_mixed_effectiveness',
    'crossflow_both_mixed_effectiveness', 'crossflow_cmax_mixed_ntu', 'crossflow_cmin_mixed_ntu',
    'crossflow_both_mixed_peak', 'crossflow_both_mixed_ntu', 'crossflow_unmixed_effectiveness',
    'crossflow_unmixed_effectiveness_approx', 'crossflow_unmixed_ntu', 'counterflow_ntu',
    'parallel_flow_ntu', 'phase_change_ntu', 'shell_tube_correction_factor', 'shell_tube_max_p',
    'correction_factor', 'log_mean_temperature_difference', 'counterflow_lmtd',
    'parallel_flow_lmtd', 'p_and_r', 'mean_temperature_difference', 'ua_from_temperatures',
    'shell_tube_effectiveness', 'shell_tube_ntu', 'series_counterflow_effectiveness',
    'series_counterflow_unit_effectiveness', 'series_parallel_effectiveness',
    'series_parallel_unit_effectiveness', 'counterflow_effectiveness',
    'parallel_flow_effectiveness', 'phase_change_effectiveness', 'counterflow_temperatures_at',
    'parallel_flow_temperatures_at', 'effectiveness', 'rate', 'ntu', 'size_ua',
];

function camel(string $snake): string
{
    return lcfirst(str_replace('_', '', ucwords($snake, '_')));
}

function bits(float $value): string
{
    return bin2hex(pack('E', $value));
}

function render(mixed $result): string
{
    if (is_float($result)) {
        return bits($result);
    }
    if (is_array($result)) {
        return implode(',', array_map('render', $result));
    }
    $parts = [];
    foreach (get_object_vars($result) as $part) {
        $parts[] = render($part);
    }
    return implode(',', $parts);
}

/** @return array{string, string, string} status, field and rendered result */
function replay(array $row): array
{
    $single = $row[1] === 'f32';
    $given = $row[4] === '-' ? [] : explode(',', $row[4]);
    $base = camel(NAMES[(int) $row[2]]);
    $method = new ReflectionMethod(Hthx::class, $single ? $base . 'F32' : $base);
    $params = $method->getParameters();
    check(count($params) === count($given), "arity of $base");
    $args = [];
    foreach ($given as $i => $hex) {
        $value = unpack('E', (string) hex2bin(str_pad($hex, 16, '0', STR_PAD_LEFT)))[1];
        $type = (string) $params[$i]->getType();
        $args[] = match ($type) {
            Arrangement::class => Arrangement::from((int) $value),
            'int' => (int) $value,
            default => $value,
        };
    }
    try {
        return ['0', '-', render($method->invoke(null, ...$args))];
    } catch (HtHxException $error) {
        $status = $error->kind->value + 256 * ($error->inputPosition + 1);
        return [(string) $status, $error->field === '' ? '-' : $error->field, '-'];
    }
}

$path = $argv[1] ?? '';
check(is_file($path), 'the first argument must name fixture_results.tsv');
$rows = 0;
$end = -1;
$differences = 0;
$seen = [];
foreach (file($path, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if (str_starts_with($line, 'END ')) {
        $end = (int) substr($line, 4);
        continue;
    }
    $row = explode("\t", $line);
    $rows++;
    if ((int) $row[2] >= count(NAMES)) {
        continue; // the F factor functions have no replay in this test
    }
    $seen[$row[1] . ':' . $row[2]] = true;
    $got = replay($row);
    if ($got[0] !== $row[6] || $got[1] !== $row[7] || $got[2] !== $row[5]) {
        $differences++;
        if ($differences <= 10) {
            echo 'difference at ', $row[3], ' ', NAMES[(int) $row[2]], ': got ', implode(' ', $got),
                ' want ', $row[6], ' ', $row[7], ' ', $row[5], "\n";
        }
    }
}
check($differences === 0, "$differences of $rows rows differ");
check($rows === $end, "row count $rows differs from END $end");
check(count($seen) === 2 * count(NAMES), 'a function has no row in both precisions');
$replayed = [];
foreach (NAMES as $name) {
    $replayed[camel($name)] = true;
}
$without = [];
foreach ((new ReflectionClass(Hthx::class))->getMethods(ReflectionMethod::IS_STATIC) as $method) {
    $base = preg_replace('/F32$/', '', $method->getName());
    if (!isset($replayed[$base]) || str_ends_with($method->getName(), 'U')) {
        $without[] = $method->getName();
    }
}
echo 'replay: ', $rows, " rows agree\n";
echo 'replay: no fixture data for these methods (the data covers the plain calls only; the ',
    'uncertain, propagate and F factor forms are tested in errors.php): ', count($without), " methods\n";
