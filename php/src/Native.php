<?php
declare(strict_types=1);

namespace RiceMath\Gum;

use FFI\CData;

/** Loads the C library and moves data between PHP and C. */
final class Native
{
    private static ?\FFI $ffi = null;

    /** The file name of the C library on this system. */
    public static function libraryName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_gum_capi.dylib',
            'Windows' => 'ricemath_gum_capi.dll',
            default => 'libricemath_gum_capi.so',
        };
    }

    /** Forget the loaded library (the next call loads it again). */
    public static function reset(): void
    {
        self::$ffi = null;
    }

    /** Return the FFI object; load the library at the first call. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load();
    }

    private static function load(): \FFI
    {
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $name = self::libraryName();
        $tried = [];
        $env = getenv('RICEMATH_GUM_LIB');
        $places = [];
        if ($env !== false && $env !== '') {
            $places[] = ['RICEMATH_GUM_LIB=' . $env, $env];
        } else {
            $tried[] = 'RICEMATH_GUM_LIB (not set)';
        }
        $local = dirname(__DIR__) . '/lib/' . $name;
        $places[] = ['php/lib: ' . $local, $local];
        $places[] = ['system search: ' . $name, $name];
        foreach ($places as [$label, $path]) {
            if (str_contains($path, '/') && !is_file($path)) {
                $tried[] = $label . ' (no such file)';
                continue;
            }
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\Throwable $e) {
                $tried[] = $label . ' (' . $e->getMessage() . ')';
            }
        }
        throw GumException::notFound($tried);
    }

    /** Make a C array of the type with the values; an empty list gets one unused slot. */
    public static function buffer(\FFI $ffi, string $type, array $values): CData
    {
        $n = count($values);
        $buffer = $ffi->new($type . '[' . max(1, $n) . ']');
        $i = 0;
        foreach ($values as $value) {
            $buffer[$i++] = $value;
        }
        return $buffer;
    }

    /** Copy a C array back into a PHP list. */
    public static function copyBack(CData $buffer, array &$values): void
    {
        $n = count($values);
        $values = [];
        for ($i = 0; $i < $n; $i++) {
            $values[] = $buffer[$i];
        }
    }

    /** Make a C array of distributions. */
    public static function distributions(\FFI $ffi, string $type, array $list): CData
    {
        $buffer = $ffi->new($type . '[' . max(1, count($list)) . ']');
        foreach (array_values($list) as $i => $d) {
            $buffer[$i]->kind = $d->kind;
            $buffer[$i]->a = $d->a;
            $buffer[$i]->b = $d->b;
            $buffer[$i]->c = $d->c;
        }
        return $buffer;
    }

    /** Return NAN for a limit that is absent. */
    public static function absent(?float $value): float
    {
        return $value ?? NAN;
    }

    /** Return the first n values of a C array as a PHP list. */
    public static function list(CData $buffer, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; $i++) {
            $out[] = (float) $buffer[$i];
        }
        return $out;
    }

    /** Throw the exception of a status that is not 0. */
    public static function check(int $status, CData $detail): void
    {
        if ($status !== 0) {
            throw GumException::fromDetail($status, $detail);
        }
    }

    /** Wrap a model `fn(array $x): float` as a C callback. */
    public static function model(callable $fn): \Closure
    {
        return static fn (CData $x, int $n, mixed $ctx): float => (float) $fn(self::list($x, $n));
    }

    /** Wrap a derivative model `fn(array $x, CData $coefficients): float` as a C callback. */
    public static function taylor(callable $fn): \Closure
    {
        return static fn (CData $x, int $n, mixed $ctx, CData $out): float
            => (float) $fn(self::list($x, $n), $out);
    }

    /** Wrap a random source `fn(): int` (64 random bits) as a C callback. */
    public static function random(callable $fn): \Closure
    {
        return static fn (mixed $ctx): int => (int) $fn();
    }
}
