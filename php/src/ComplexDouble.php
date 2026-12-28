<?php

declare(strict_types=1);

namespace RiceMath\XprecFft;

/** A complex number with a real part and an imaginary part. */
final readonly class ComplexDouble
{
    public function __construct(public DoubleDouble $re, public DoubleDouble $im)
    {
    }
}
