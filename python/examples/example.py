#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""First-order propagation and Monte Carlo, matching the C example output."""

import sys

import ricemath_gum as g


class SplitMix:
    """Produce SplitMix64 words from a call-local seed."""

    def __init__(self, seed: int) -> None:
        """Initialize the caller's random state."""
        self.seed = seed

    def __call__(self) -> int:
        """Return the next random word."""
        mask = (1 << 64) - 1
        seed = (self.seed + 0x9E3779B97F4A7C15) & mask
        self.seed = seed
        z = ((seed ^ (seed >> 30)) * 0xBF58476D1CE4E5B9) & mask
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & mask
        return z ^ (z >> 31)


def product(x: list[float]) -> float:
    """Multiply the two input quantities."""
    return x[0] * x[1]


def main() -> None:
    """Print the same values and error fields as capi/examples/example.c."""
    c, u, nu = [1.0, 2.0, -1.0], [0.1, 0.2, 0.3], [9.0, 4.0, 50.0]
    uc = g.combined_standard_uncertainty(c, u)
    degrees = g.effective_degrees_of_freedom(c, u, nu)
    factor = g.coverage_factor(0.95, degrees)
    expanded = g.expanded_uncertainty(uc, 0.95, degrees)
    for name, value in (
        ("combined_standard_uncertainty", uc),
        ("effective_degrees_of_freedom", degrees),
        ("coverage_factor", factor),
        ("expanded_uncertainty", expanded),
    ):
        sys.stdout.write(f"{name}: {value:.15g}\n")
    inputs = [
        g.Distribution(g.DistributionKind.NORMAL, 10, 0.2),
        g.Distribution(g.DistributionKind.RECTANGULAR, 1, 3),
    ]
    summary = g.monte_carlo_fixed(
        product,
        inputs,
        SplitMix(1),
        0.95,
        [0.0] * 2,
        [0.0] * 20000,
    )
    sys.stdout.write(
        "monte_carlo_fixed: " + " ".join(f"{value:.15g}" for value in summary[:4]) + "\n",
    )
    sys.stdout.write(f"coverage_factor_f32: {g.coverage_factor_f32(0.95, 10):.6g}\n")
    try:
        g.normal_quantile(1.5)
    except g.InvalidInputError as error:
        sys.stdout.write(
            f"normal_quantile: {error.status} {error.kind} {error.kind_name} "
            f"{error.position} {error.name}\n",
        )


if __name__ == "__main__":
    main()
