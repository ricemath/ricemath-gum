<?php
declare(strict_types=1);

namespace RiceMath\Gum;

/** The distribution of one input of a Monte Carlo call. */
final readonly class Distribution
{
    private function __construct(
        public int $kind,
        public float $a,
        public float $b,
        public float $c,
    ) {
    }

    public static function normal(float $mean, float $standardDeviation): self
    {
        return new self(0, $mean, $standardDeviation, 0.0);
    }

    public static function rectangular(float $lower, float $upper): self
    {
        return new self(1, $lower, $upper, 0.0);
    }

    public static function triangular(float $lower, float $mode, float $upper): self
    {
        return new self(2, $lower, $mode, $upper);
    }

    public static function arcsine(float $lower, float $upper): self
    {
        return new self(3, $lower, $upper, 0.0);
    }

    public static function studentT(float $mean, float $scale, float $degreesOfFreedom): self
    {
        return new self(4, $mean, $scale, $degreesOfFreedom);
    }
}
