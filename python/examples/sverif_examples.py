# Copyright (c) 2026 Kevin J. Rice
"""Value-producing examples of every original ctypes call, with callbacks and buffers."""

import math
from operator import itemgetter

import pyrmathgum as g


class Words:
    """Alternate two interior uniform words so adaptive batches agree exactly."""

    def __init__(self):
        self.word = 1 << 63

    def __call__(self):
        self.word ^= 1 << 62
        return self.word


def identity(x):
    """Identity Taylor callback: return the seeded coefficients unchanged."""
    return x[0], x[1:]


def examples(suffix):
    """Execute each original call; this is API evidence, not an independent oracle."""
    rng = Words()
    rect = g.Distribution(g.DistributionKind.RECTANGULAR, 0, 2)
    values = [-2, -1, 0, 1, 2, 3]
    coefficients = [0]
    estimate, covariance = [0], [0]
    for name, args in (
        ("normal_cdf", (0,)),
        ("normal_quantile", (0.5,)),
        ("student_t_cdf", (0, 10)),
        ("student_t_quantile", (0.5, 10)),
        ("coverage_factor", (0.5, 10)),
        ("expanded_uncertainty", (1, 0.5, 10)),
        ("coverage_probability", (1, 10)),
        ("type_b_degrees_of_freedom", (1,)),
        ("combined_standard_uncertainty", ([1], [2])),
        ("combined_standard_uncertainty_correlated", ([1], [2], [1])),
        ("combined_standard_uncertainty_covariance", ([1], [1])),
        ("effective_degrees_of_freedom", ([1], [2], [10])),
        ("uniform_open", (1 << 63,)),
        ("sample", (rect, rng)),
        ("mc_summary", (values, 0.5)),
        ("monte_carlo_fixed", (itemgetter(0), [rect], rng, 0.5, [0], [0] * 6)),
        (
            "monte_carlo_adaptive",
            (itemgetter(0), [rect], rng, 0.5, 1, [0], [0] * 20000),
        ),
        ("sensitivity_coefficients", (identity, [1], coefficients)),
        ("mixed_derivatives", (identity, [1], 0, 0)),
        ("second_order_standard_uncertainty", (identity, [1], [2])),
        ("uncertainty_budget", (identity, [1], [2], [10], [], 0.5, [0], coefficients)),
        ("uncertainty_contributions", ([1], [2], coefficients)),
        ("contribution_shares", ([1], [2], coefficients)),
        ("relative_uncertainty_power_model", ([1], [1], [2])),
        ("output_covariance", ([1], 1, [1], covariance)),
        ("output_correlation", ([1], 1, coefficients)),
        ("coverage_factor_trapezoidal", (0.5, 0)),
        ("coverage_probability_trapezoidal", (1, 0)),
        ("coverage_factor_arcsine", (0.5,)),
        ("coverage_region_probability", (1, 1)),
        ("coverage_region_factor", (0.5, 1)),
        (
            "monte_carlo_fixed_correlated",
            (itemgetter(0), [1], [1], rng, 0.5, [0] * 3, [0] * 6),
        ),
        ("type_a_evaluation", (values,)),
        ("type_a_covariance_of_means", (values, values)),
        ("type_a_correlation", (values, values)),
        ("gum_validation", (0, 1, -1, 1, 1, 1)),
        ("mc_multivariate_summary", (values, 1, estimate, covariance)),
        ("mc_coverage_region_factor", (values, 1, [0.5], [3.5], 0.5, [0] * 7)),
        ("type_b_rectangular", (1,)),
        ("type_b_triangular", (1,)),
        ("type_b_arcsine", (1,)),
        ("type_b_trapezoidal", (1, 0)),
        ("type_b_curvilinear_trapezoidal", (1, 0)),
    ):
        function = getattr(g, name + suffix)
        result = function(*args)
        assert function.__doc__ and "Citation:" in function.__doc__, name
        numbers = result if isinstance(result, tuple) else (result,)
        assert all(
            math.isfinite(value) for value in numbers if isinstance(value, (int, float))
        ), name
    assert coefficients == [1]
    assert estimate == [0.5] and covariance[0] > 0
    try:
        getattr(g, "normal_quantile" + suffix)(0)
    except g.InvalidInputError as error:
        assert error.name == "p" and error.reason and error.kind == 1
        assert error.position == 0 and error.status and error.kind_name
    else:
        raise AssertionError("expected named input error")


if __name__ == "__main__":
    examples("")
    examples("_f32")
    print(
        "ctypes examples: 43 calls per precision, callbacks, output buffers and error detail"
    )
