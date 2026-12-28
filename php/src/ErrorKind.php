<?php

declare(strict_types=1);

namespace RiceMath\HtHx;

/** Kind of an error; the value is the kind number of the C library. */
enum ErrorKind: int
{
    case INVALID_INPUT = 1;
    case NO_VALUE = 2;
    case NO_CONVERGENCE = 3;
    case NULL_POINTER = 4;
    case PANIC = 5;
    case UNKNOWN_ERROR = 6;
    case LIBRARY_NOT_FOUND = -1;

    /** Return the kind for a number of the C library; unknown numbers give UNKNOWN_ERROR. */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code) ?? self::UNKNOWN_ERROR;
    }
}
