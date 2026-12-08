# pyrmathgum

`pyrmathgum` calculates measurement uncertainty in Python.
It gives combined standard uncertainty, effective degrees of freedom, coverage factors, expanded uncertainty and Monte Carlo summaries.
It is for engineers and scientists who make uncertainty budgets.
It uses the GUM (JCGM 100), the Welch-Satterthwaite formula and the Monte Carlo method of GUM Supplement 1 (JCGM 101).

## Install

```sh
pip install pyrmathgum
```

- Python versions: 3.11 and later. One `cp311-abi3` wheel for each platform serves all these versions.
- Wheel platforms: Linux x86_64 and aarch64 (manylinux and musllinux), macOS x86_64 and arm64, and Windows x64.
- The wheel has no runtime dependency. It holds the compiled module and the C library of the Rust core.

Read the [install guide](https://github.com/ricemath/ricemath-gum/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-gum/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-gum/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathgum as g

u_c = g.combined_standard_uncertainty([1.0, 2.0], [0.3, 0.2])
k = g.coverage_factor(0.95, 10.0)
print(f"u_c = {u_c:.6f}")
print(f"k = {k:.6f}")
print(f"U = {g.expanded_uncertainty(u_c, 0.95, 10.0):.6f}")
try:
    g.normal_quantile(1.5)
except g.InvalidInputError as error:
    print(type(error).__name__, error.kind_name, error.name)
```

Output:

```text
u_c = 0.500000
k = 2.228139
U = 1.114069
InvalidInputError invalid_input p
```

## What you can calculate

Each function uses `float` (f64). Each function also has an `_f32` twin. The twin calculates in f32 and gives a Python `float`.

- Distributions: `normal_cdf`, `normal_quantile`, `student_t_cdf`, `student_t_quantile`.
- Coverage: `coverage_factor`, `coverage_probability`, `expanded_uncertainty`, `coverage_factor_trapezoidal`, `coverage_probability_trapezoidal`, `coverage_factor_arcsine`, `coverage_region_probability`, `coverage_region_factor`.
- Combined uncertainty: `combined_standard_uncertainty`, `combined_standard_uncertainty_correlated`, `combined_standard_uncertainty_covariance`, `output_covariance`, `output_correlation`.
- Derivatives of a model: `sensitivity_coefficients`, `mixed_derivatives`, `second_order_standard_uncertainty`.
- Type A evaluation: `type_a_evaluation`, `type_a_covariance_of_means`, `type_a_correlation`.
- Type B evaluation: `type_b_rectangular`, `type_b_triangular`, `type_b_arcsine`, `type_b_trapezoidal`, `type_b_curvilinear_trapezoidal`, `type_b_degrees_of_freedom`.
- Degrees of freedom: `effective_degrees_of_freedom` (Welch-Satterthwaite).
- Budgets: `uncertainty_budget`, `uncertainty_contributions`, `contribution_shares`, `relative_uncertainty_power_model`.
- Monte Carlo: `uniform_open`, `sample`, `monte_carlo_fixed`, `monte_carlo_fixed_correlated`, `monte_carlo_adaptive`, `mc_summary`, `mc_multivariate_summary`, `mc_coverage_region_factor`, `gum_validation`.
- Input distributions: `Distribution` (frozen dataclass: `kind`, `a`, `b`, `c`) and `DistributionKind` (`NORMAL`, `RECTANGULAR`, `TRIANGULAR`, `ARCSINE`, `STUDENT_T`).

The [Python document](https://github.com/ricemath/ricemath-gum/blob/main/docs/python.md) gives the arguments, the tuple field orders and the writable lists.

## Errors and number types

A call that fails raises an exception. It does not return a status.

- `GumError`: the base class of all failures from the core.
- `InvalidInputError`: an argument is not valid. It is also a `ValueError`.
- `NoValueError`: no result can be shown as a number. It is also an `ArithmeticError`.
- `NoConvergenceError`: an iteration or workspace limit is reached. It is also an `ArithmeticError`.
- `NullPointerError`: a required pointer is missing. It is also a `ValueError`.
- `PanicError`: the C boundary caught a Rust panic. It is also an `ArithmeticError`.
- `UnknownError`: an unknown failure. It is also an `ArithmeticError`.
- `LibraryNotFoundError`: the shared library file is missing at import. It is an `OSError`.

Each `GumError` has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
The optional fields `expected`, `found`, `index`, `expected_value` and `found_value` are `None` when they are not set.

Functions without a suffix use f64. Functions with the `_f32` suffix change numeric inputs to f32. They give their results as Python `float` values.
Give a fresh mutable `list` for each argument that a function writes.

## Accuracy

The Python package calls the same Rust code as the Rust crate, so it gives the same bits.
A replay test compares every reference result bit for bit, also f32 results widened to f64.
The [validation report](https://github.com/ricemath/ricemath-gum/blob/main/docs/validation-report.json) records 1,718 fixture rows for `f64` and 1,701 for `f32`, with 96 expected-error rows for each type.
Monte Carlo propagation uses statistical absolute bounds.

## Rust core

The package calls the Rust crate [`ricemath-gum`](https://crates.io/crates/ricemath-gum).
The core does the validation and all the calculations.

## Licence

`MIT OR Apache-2.0`.
