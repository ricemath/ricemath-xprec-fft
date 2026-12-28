<?php

declare(strict_types=1);

namespace RiceMath\XprecFft;

/** Loads the C library with FFI and holds the one FFI object. */
final class Native
{
    public const ENVIRONMENT = 'RICEMATH_XPREC_FFT_LIB';
    private const BASE = 'ricemath_xprec_fft_capi';

    private static ?\FFI $ffi = null;

    /** Return the file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => self::BASE . '.dll',
            'Darwin' => 'lib' . self::BASE . '.dylib',
            default => 'lib' . self::BASE . '.so',
        };
    }

    /**
     * Return the places to try, in order: the environment variable, the folder php/lib/,
     * then the file name alone, which the system searches.
     *
     * @return list<string>
     */
    public static function candidates(): array
    {
        $list = [];
        $environment = getenv(self::ENVIRONMENT);
        if (is_string($environment) && $environment !== '') {
            $list[] = $environment;
        }
        $list[] = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . self::fileName();
        $list[] = self::fileName();
        return $list;
    }

    /**
     * Open the first library that loads.
     *
     * @param list<string> $candidates
     */
    public static function open(array $candidates): \FFI
    {
        if (!extension_loaded('ffi')) {
            throw new XprecFftException(ErrorKind::Load, 'ffi', 'the PHP extension ffi is not loaded');
        }
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw new XprecFftException(ErrorKind::Load, 'declarations', 'declarations.h cannot be read');
        }
        $tried = [];
        foreach ($candidates as $candidate) {
            try {
                return \FFI::cdef($declarations, $candidate);
            } catch (\FFI\Exception $error) {
                $tried[] = $candidate . ' (' . $error->getMessage() . ')';
            }
        }
        throw new XprecFftException(
            ErrorKind::Load,
            self::ENVIRONMENT,
            'cannot load the C library ' . self::fileName() . '; tried: ' . implode('; ', $tried)
                . '. Set ' . self::ENVIRONMENT . ' to the path of the file.',
        );
    }

    /** Return the FFI object; load the library at the first call. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::open(self::candidates());
    }

    /** Call `rm_xprecfft_<name>` with the arguments and the error detail; throw on an error. */
    public static function call(string $name, mixed ...$arguments): void
    {
        $ffi = self::ffi();
        $detail = $ffi->new('rm_xprecfft_detail');
        $arguments[] = \FFI::addr($detail);
        $status = $ffi->{'rm_xprecfft_' . $name}(...$arguments);
        if ($status !== 0) {
            $kind = $detail->kind === 0 ? $status : $detail->kind;
            throw new XprecFftException(
                ErrorKind::fromCode($kind),
                self::text($detail->name, 32),
                self::text($detail->reason, 128),
            );
        }
    }

    private static function text(\FFI\CData $bytes, int $size): string
    {
        $text = '';
        for ($i = 0; $i < $size && $bytes[$i] !== 0; $i++) {
            $text .= chr($bytes[$i]);
        }
        return $text;
    }

    /** Make an array of `$count` doubles (at least one), set from `$values` when given. */
    public static function doubles(int $count, ?array $values = null): \FFI\CData
    {
        $buffer = self::ffi()->new('double[' . max(1, $count) . ']');
        if ($values !== null) {
            $i = 0;
            foreach ($values as $value) {
                $buffer[$i++] = (float) $value;
            }
        }
        return $buffer;
    }

    /** View a buffer of doubles as a pointer to a C type. */
    public static function pointer(string $type, \FFI\CData $buffer): \FFI\CData
    {
        return self::ffi()->cast($type . ' *', \FFI::addr($buffer));
    }

    /**
     * Read doubles from a buffer.
     *
     * @return list<float>
     */
    public static function read(\FFI\CData $buffer, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; $i++) {
            $out[] = $buffer[$i];
        }
        return $out;
    }

    /** Make a C struct `rm_xprecfft_double` from a DoubleDouble. */
    public static function dd(DoubleDouble $value): \FFI\CData
    {
        $struct = self::ffi()->new('rm_xprecfft_double');
        $struct->hi = $value->hi;
        $struct->lo = $value->lo;
        return $struct;
    }
}
