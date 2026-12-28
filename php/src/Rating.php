<?php
// DO NOT EDIT: written by tools/gen_php.py from the C headers.

declare(strict_types=1);

namespace RiceMath\HtHx;

/** Result of one call: duty, t_hot_out, t_cold_out. */
final readonly class Rating
{
    public function __construct(
        public float $duty,
        public float $tHotOut,
        public float $tColdOut,
    ) {
    }
}
