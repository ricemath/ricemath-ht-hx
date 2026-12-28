<?php

declare(strict_types=1);

namespace RiceMath\HtHx;

/** A result with its standard deviation and its note (0: nothing to report). */
final readonly class UncertainResult
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
    ) {
    }
}
