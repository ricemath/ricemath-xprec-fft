<?php

declare(strict_types=1);

namespace RiceMath\XprecFft;

/** The kind of an error. The values 1 to 5 are the codes of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case Length = 2;
    case Overflow = 3;
    case NullPointer = 4;
    case Internal = 5;
    /** The C library could not be loaded. */
    case Load = 100;

    /** Return the kind for a code of the C library; unknown codes give Internal. */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code) ?? self::Internal;
    }
}
