<?php

declare(strict_types=1);

require __DIR__ . '/../src/autoload.php';

use RiceMath\HtHx\Arrangement;
use RiceMath\HtHx\HtHxException;
use RiceMath\HtHx\Hthx;

$effectiveness = Hthx::counterflowEffectiveness(1.0, 1.0);
printf("Effectiveness: %.6f\n", $effectiveness);
$rating = Hthx::rate(Arrangement::Counterflow, 1, 400.0, 300.0, 10.0, 20.0, 15.0);
printf("Duty: %.3f\n", $rating->duty);
printf("Hot outlet: %.3f\n", $rating->tHotOut);
try {
    Hthx::counterflowEffectiveness(-1.0, 1.0);
} catch (HtHxException $error) {
    echo $error->getMessage(), "\n";
}
