<?php
// DO NOT EDIT: written by tools/gen_php.py from the C headers.

declare(strict_types=1);

namespace RiceMath\HtHx;

/** Result of one call: ntu, effectiveness. */
final readonly class PeakU
{
    public function __construct(
        public UncertainResult $ntu,
        public UncertainResult $effectiveness,
    ) {
    }
}
