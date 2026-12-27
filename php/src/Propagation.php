<?php

declare(strict_types=1);

namespace RiceMath\HtHx;

/** Result of a Propagate call: one entry for each output; gradient has one row for each output. */
final readonly class Propagation
{
    /**
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<int> $notes
     * @param list<list<float>> $gradient
     */
    public function __construct(
        public array $values,
        public array $stdDevs,
        public array $notes,
        public array $gradient,
    ) {
    }
}
