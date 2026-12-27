<?php

declare(strict_types=1);

namespace RiceMath\HtHx;

/** Flow arrangement of a heat exchanger; the value is the code of the C library. */
enum Arrangement: int
{
    case Counterflow = 0;
    case ParallelFlow = 1;
    case ShellTube = 2;
    case CrossflowUnmixed = 3;
    case CrossflowCmaxMixed = 4;
    case CrossflowCminMixed = 5;
    case CrossflowBothMixed = 6;
}
