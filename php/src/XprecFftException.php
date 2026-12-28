<?php

declare(strict_types=1);

namespace RiceMath\XprecFft;

/** The one exception of this package. It has the fields of the C error detail. */
final class XprecFftException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $argument,
        public readonly string $reason,
    ) {
        parent::__construct($kind->name . ': ' . $argument . ': ' . $reason, $kind->value);
    }
}
