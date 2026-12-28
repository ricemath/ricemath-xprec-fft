<?php

declare(strict_types=1);

namespace RiceMath\XprecFft;

/**
 * The values of a result and their variances, as flat lists of floats.
 * A variance is in the squared unit of the value; a standard deviation is its square root.
 */
final readonly class Uncertain
{
    /**
     * @param list<float> $values
     * @param list<float> $variances
     */
    public function __construct(public array $values, public array $variances)
    {
    }
}
