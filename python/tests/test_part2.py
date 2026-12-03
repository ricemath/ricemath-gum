# Copyright (c) 2026 Kevin J. Rice
"""Given C built by the gate, compare both precisions with Rust core results.

Hex words below were recorded from one run of Rust through the C library, using
struct.pack('<f', v) for f32 and struct.pack('<d', v) for f64.
"""

from __future__ import annotations

import copy
import struct

import pytest
import ricemath_gum as g


def identity(x: list[float]) -> float:
    """Evaluate the first input for a plain Monte Carlo callback."""
    return x[0]


def dual(x: list[float]) -> tuple[float, list[float]]:
    """Evaluate the first dual input, preserving its derivative."""
    return x[0], [x[1]]


def rng() -> int:
    """Supply a repeatable random word to each trial."""
    return 0x2000000000000000


def cases(n: int) -> dict[str, tuple]:
    """Return two distinct valid inputs for every function, with fresh writable lists."""
    s = float(n + 1)
    values = [3 * s, s, 2 * s, 4 * s]
    inputs = [g.Distribution(g.DistributionKind.RECTANGULAR, s, 3 * s)]
    return {
        "type_a_evaluation": (values,),
        "type_a_covariance_of_means": (values, [s, 2 * s, 4 * s, 3 * s]),
        "type_a_correlation": (values, [s, 2 * s, 4 * s, 3 * s]),
        "mc_summary": (values, 0.5),
        "gum_validation": (s, s, 0.0, 2 * s, 0.2 * s, 2),
        "mc_multivariate_summary": (values, 1, [0.0], [0.0]),
        "mc_coverage_region_factor": (values, 1, [2 * s], [s * s], 0.5, [0.0] * 5),
        "monte_carlo_fixed": (identity, inputs, rng, 0.5, [0.0], [0.0] * 4),
        "monte_carlo_fixed_correlated": (identity, [s], [s * s], rng, 0.5, [0.0] * 3, [0.0] * 4),
        "monte_carlo_adaptive": (identity, inputs, rng, 0.5, 1, [0.0], [0.0] * 20000),
        "effective_degrees_of_freedom": ([s, 2 * s], [0.1, 0.2], [5.0, 10.0]),
        "type_b_degrees_of_freedom": (0.1 * s,),
        "type_b_rectangular": (s,),
        "type_b_triangular": (s,),
        "type_b_arcsine": (s,),
        "type_b_trapezoidal": (s, 0.5),
        "type_b_curvilinear_trapezoidal": (s, 0.2 * s),
        "uncertainty_budget": (dual, [s], [0.1 * s], [10.0], [], 0.95, [0.0], [0.0]),
        "uncertainty_contributions": ([s, -2 * s], [0.1, 0.2], [0.0, 0.0]),
        "contribution_shares": ([s, -2 * s], [0.1, 0.2], [0.0, 0.0]),
        "relative_uncertainty_power_model": ([s, -2 * s], [2.0, 3.0], [0.1, 0.2]),
    }


# name -> two (f64, f32) bit strings; includes results and public output buffers.
EXPECTED = {
    "type_a_evaluation": [
        (
            "4004000000000000 3ff4a7e9cb8a3491 3fe4a7e9cb8a3491 4008000000000000",
            "40200000 3fa53f4e 3f253f4e 40400000",
        ),
        (
            "4014000000000000 4004a7e9cb8a3491 3ff4a7e9cb8a3491 4008000000000000",
            "40a00000 40253f4e 3fa53f4e 40400000",
        ),
    ],
    "type_a_covariance_of_means": [("0", "0"), ("0", "0")],
    "type_a_correlation": [("0", "0"), ("0", "0")],
    "mc_summary": [
        (
            "4004000000000000 3ff4a7e9cb8a3491 3ff0000000000000 4008000000000000 "
            "3ff0000000000000 4008000000000000 3ff0000000000000 4000000000000000 "
            "4008000000000000 4010000000000000",
            "40200000 3fa53f4e 3f800000 40400000 3f800000 40400000 3f800000 40000000 40400000 "
            "40800000",
        ),
        (
            "4014000000000000 4004a7e9cb8a3491 4000000000000000 4018000000000000 "
            "4000000000000000 4018000000000000 4000000000000000 4010000000000000 "
            "4018000000000000 4020000000000000",
            "40a00000 40253f4e 40000000 40c00000 40000000 40c00000 40000000 40800000 40c00000 "
            "41000000",
        ),
    ],
    "gum_validation": [
        ("0 0 3f747ae147ae147b 3ff0000000000000", "0 0 3ba3d70a 3f800000"),
        ("0 0 3f747ae147ae147b 3ff0000000000000", "0 0 3ba3d70a 3f800000"),
    ],
    "mc_multivariate_summary": [
        ("0 4004000000000000 3ffaaaaaaaaaaaab", "0 40200000 3fd55555"),
        ("0 4014000000000000 401aaaaaaaaaaaab", "0 40a00000 40d55555"),
    ],
    "mc_coverage_region_factor": [
        ("3ff0000000000000", "3f800000"),
        ("3ff0000000000000", "3f800000"),
    ],
    "monte_carlo_fixed": [
        (
            "3ff4000000000001 0 3ff4000000000001 3ff4000000000001 3ff4000000000001 "
            "3ff4000000000001",
            "3fa00001 0 3fa00001 3fa00001 3fa00001 3fa00001",
        ),
        (
            "4004000000000001 0 4004000000000001 4004000000000001 4004000000000001 "
            "4004000000000001",
            "40200001 0 40200001 40200001 40200001 40200001",
        ),
    ],
    "monte_carlo_fixed_correlated": [
        (
            "40038945646f3a58 0 40038945646f3a58 40038945646f3a58 40038945646f3a58 "
            "40038945646f3a58",
            "401c4a28 0 401c4a28 401c4a28 401c4a28 401c4a28",
        ),
        (
            "40138945646f3a58 0 40138945646f3a58 40138945646f3a58 40138945646f3a58 "
            "40138945646f3a58",
            "409c4a28 0 409c4a28 409c4a28 409c4a28 409c4a28",
        ),
    ],
    "monte_carlo_adaptive": [
        (
            "3ff4000000000001 0 3ff4000000000001 3ff4000000000001 3ff4000000000001 "
            "3ff4000000000001 20000 2 0",
            "3fa00001 0 3fa00001 3fa00001 3fa00001 3fa00001 20000 2 0",
        ),
        (
            "4004000000000001 0 4004000000000001 4004000000000001 4004000000000001 "
            "4004000000000001 20000 2 0",
            "40200001 0 40200001 40200001 40200001 40200001 20000 2 0",
        ),
    ],
    "effective_degrees_of_freedom": [
        ("402667319cc6731a", "4133398c"),
        ("402667319cc6731a", "4133398c"),
    ],
    "type_b_degrees_of_freedom": [
        ("4048ffffffffffff", "4247ffff"),
        ("4028ffffffffffff", "4147ffff"),
    ],
    "type_b_rectangular": [("3fe279a74590331d", "3f13cd3a"), ("3ff279a74590331d", "3f93cd3a")],
    "type_b_triangular": [("3fda20bd700c2c3f", "3ed105eb"), ("3fea20bd700c2c3f", "3f5105eb")],
    "type_b_arcsine": [("3fe6a09e667f3bcc", "3f3504f3"), ("3ff6a09e667f3bcc", "3fb504f3")],
    "type_b_trapezoidal": [("3fdd363d1848dcbf", "3ee9b1e9"), ("3fed363d1848dcbf", "3f69b1e9")],
    "type_b_curvilinear_trapezoidal": [
        ("3fe299147c26b991", "3f14c8a4"),
        ("3ff299147c26b991", "3f94c8a4"),
    ],
    "uncertainty_budget": [
        (
            "3ff0000000000000 3fb999999999999a 4024000000000000 4001d33a7661d304 "
            "3fcc852a5702eb3a 3ff0000000000000",
            "3f800000 3dcccccd 41200000 400e99d3 3e642952 3f800000",
        ),
        (
            "4000000000000000 3fc999999999999a 4024000000000000 4001d33a7661d304 "
            "3fdc852a5702eb3a 3ff0000000000000",
            "40000000 3e4ccccd 41200000 400e99d3 3ee42952 3f800000",
        ),
    ],
    "uncertainty_contributions": [
        ("3fda634bd77fe1a5 3fb999999999999a 3fd999999999999a", "3ed31a5f 3dcccccd 3ecccccd"),
        ("3fea634bd77fe1a5 3fc999999999999a 3fe999999999999a", "3f531a5f 3e4ccccd 3f4ccccd"),
    ],
    "contribution_shares": [
        ("3fda634bd77fe1a5 3fae1e1e1e1e1e1e 3fee1e1e1e1e1e1e", "3ed31a5f 3d70f0f1 3f70f0f1"),
        ("3fea634bd77fe1a5 3fae1e1e1e1e1e1e 3fee1e1e1e1e1e1e", "3f531a5f 3d70f0f1 3f70f0f1"),
    ],
    "relative_uncertainty_power_model": [
        ("3fc23a2a4d867c6a", "3e11d153"),
        ("3fd23a2a4d867c6a", "3e91d153"),
    ],
}


def words(name: str, args: tuple, suffix: str) -> str:
    """Call the binding and pack the result and the small public output buffers."""
    args = copy.deepcopy(args)
    result = getattr(g, name + suffix)(*args)
    out = list(result) if isinstance(result, tuple) else [result]
    if name == "mc_multivariate_summary":
        out += args[-2] + args[-1]
    elif name in ("uncertainty_contributions", "contribution_shares", "uncertainty_budget"):
        out += args[-1]
    elif name == "mc_summary":
        out += args[0]
    return " ".join(
        f"{int.from_bytes(struct.pack('<f' if suffix else '<d', v), 'little'):x}"
        if isinstance(v, float)
        else str(v)
        for v in out
    )


@pytest.mark.parametrize("name", cases(0))
@pytest.mark.parametrize("n", [0, 1])
def test_core_bits(name: str, n: int) -> None:
    """Given valid inputs, when either twin runs, then all result words match Rust."""
    found = tuple(words(name, cases(n)[name], suffix) for suffix in ("", "_f32"))
    if found != EXPECTED[name][n]:
        pytest.fail(f"{name}: {found}")


@pytest.mark.parametrize(
    ("name", "args", "want"),
    [
        ("type_a_evaluation", ([1.0],), (257, "values", 0, "at least two observations required")),
        (
            "monte_carlo_fixed",
            (identity, [], rng, 0.5, [], [0.0] * 4),
            (769, "inputs", 2, "must hold at least one value"),
        ),
        (
            "type_b_rectangular",
            (-1.0,),
            (257, "half_width", 0, "each value must be finite and at least 0"),
        ),
        ("uncertainty_contributions", ([1.0], [], [0.0]), (769, "u", 2, "has the wrong length")),
    ],
)
def test_errors(name: str, args: tuple, want: tuple) -> None:
    """Given invalid inputs, when called, then the class and C call details agree."""
    for suffix in ("", "_f32"):
        with pytest.raises(g.InvalidInputError) as caught:
            getattr(g, name + suffix)(*args)
        e = caught.value
        if (e.status, e.name, e.position, e.reason) != want:
            pytest.fail(str((e.status, e.name, e.position, e.reason)))
