<?php

declare(strict_types=1);

namespace RiceMath\XprecFft;

/** The variance of a complex value: of the real part, of the imaginary part, and their covariance. */
final readonly class Variance
{
    public function __construct(public float $re, public float $im, public float $cov)
    {
    }
}
