<?php

declare(strict_types=1);

namespace RiceMath\XprecFft;

/** The result of a deconvolution: values, a factor, and the variances (empty without them). */
final readonly class Deconvolution
{
    /**
     * @param list<float> $values
     * @param list<float> $variances
     */
    public function __construct(
        public array $values,
        public float $factor,
        public array $variances = [],
    ) {
    }
}
