<?php

declare(strict_types=1);

namespace RiceMath\XprecFft;

/** A number of about 32 decimal digits: the sum of `hi` and `lo`. */
final readonly class DoubleDouble
{
    public function __construct(public float $hi, public float $lo = 0.0)
    {
    }
}
