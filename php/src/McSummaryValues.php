<?php
declare(strict_types=1);

namespace RiceMath\Gum;

use FFI\CData;

/** The summary of Monte Carlo values: the mean, its standard uncertainty and two intervals. */
final readonly class McSummaryValues
{
    public function __construct(
        public float $mean,
        public float $standardUncertainty,
        public float $symmetricLow,
        public float $symmetricHigh,
        public float $shortestLow,
        public float $shortestHigh,
    ) {
    }

    public static function fromC(CData $c): self
    {
        return new self(
            (float) $c->mean,
            (float) $c->standard_uncertainty,
            (float) $c->symmetric_low,
            (float) $c->symmetric_high,
            (float) $c->shortest_low,
            (float) $c->shortest_high,
        );
    }
}
