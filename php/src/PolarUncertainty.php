<?php

declare(strict_types=1);

namespace RiceMath\XprecFft;

/** The standard deviation of an amplitude (unit of the value) and of a phase (radians). */
final readonly class PolarUncertainty
{
    public function __construct(public float $amplitude, public float $phase)
    {
    }
}
