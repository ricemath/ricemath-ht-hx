<?php

declare(strict_types=1);

namespace RiceMath\HtHx;

/** The one exception of the package; it has the fields of the C error detail. */
final class HtHxException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $field = '',
        public readonly int $inputPosition = -1,
        public readonly string $reason = '',
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        $text = $kind->name;
        if ($field !== '') {
            $text .= ' in input ' . $field . ' (position ' . $inputPosition . ')';
        }
        if ($reason !== '') {
            $text .= ': ' . $reason;
        }
        parent::__construct($text);
    }
}
