<?php
declare(strict_types=1);

namespace RiceMath\Gum;

use FFI\CData;

/** The result of an adaptive Monte Carlo run: the summary and the note on its accuracy. */
final readonly class McResult
{
    public function __construct(
        public McSummaryValues $summary,
        public int $trials,
        public int $batches,
        public float $numericalTolerance,
    ) {
    }

    public static function fromC(CData $c): self
    {
        return new self(
            McSummaryValues::fromC($c->summary),
            (int) $c->trials,
            (int) $c->batches,
            (float) $c->numerical_tolerance,
        );
    }
}
