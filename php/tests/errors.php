<?php

declare(strict_types=1);

// Given a call with a bad input, when it runs, then HtHxException names the kind and the input.
require __DIR__ . '/bootstrap.php';

use RiceMath\HtHx\ErrorKind;
use RiceMath\HtHx\HtHxException;
use RiceMath\HtHx\Hthx;
use RiceMath\HtHx\Measured;

try {
    Hthx::counterflowEffectiveness(-1.0, 1.0);
    check(false, 'a negative ntu was accepted');
} catch (HtHxException $error) {
    check($error->kind === ErrorKind::INVALID_INPUT, 'kind');
    check($error->field === 'ntu' && $error->inputPosition === 0, 'field and position');
    check($error->reason !== '', 'reason');
}
try {
    Hthx::counterflowEffectivenessU(new Measured(1.0, -1.0), new Measured(1.0, 0.0));
    check(false, 'a negative std_dev was accepted');
} catch (HtHxException $error) {
    check($error->kind === ErrorKind::INVALID_INPUT && $error->field === 'std_dev', 'std_dev error');
}
try {
    Hthx::counterflowEffectivenessPropagate([1.0], [0.0], null);
    check(false, 'a short array was accepted');
} catch (HtHxException $error) {
    check($error->kind === ErrorKind::INVALID_INPUT && $error->field === 'value', 'array length');
}
$ok = Hthx::counterflowEffectiveness(1.0, 1.0);
check(abs($ok - 0.5) < 1e-15, 'the call after an error works');
$float = Hthx::counterflowEffectivenessF32(1.0, 1.0);
check(abs($float - 0.5) < 1e-6, 'the 32-bit form');
$measured = Hthx::counterflowEffectivenessU(new Measured(1.0, 0.01), new Measured(1.0, 0.0));
check($measured->stdDev > 0.0 && $measured->note === 0, 'std_dev of the uncertain form');
$both = Hthx::counterflowEffectivenessPropagate([1.0, 1.0], [0.01, 0.0], null);
check(abs($both->values[0] - 0.5) < 1e-15 && count($both->gradient[0]) === 2, 'propagate');
check(Hthx::version() !== '', 'version');
echo "errors: ok\n";
