<?php

declare(strict_types=1);

namespace RiceMath\HtHx;

/** A number with its standard deviation, as an input. */
final readonly class Measured
{
    public function __construct(
        public float $value,
        public float $stdDev,
    ) {
    }
}
