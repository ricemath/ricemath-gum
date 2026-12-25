# Python

## Status

`python/pyrmathgum/` is a Python package over the C library. Its PyPI name is
`pyrmathgum`; each platform wheel holds the C library in `pyrmathgum/_lib/`. Runtime
code uses the Python standard library only. Tests use pytest; the offline gate runs them when pytest is installed.

## Why ctypes

`ctypes` calls the existing C library rather than implementing the formulas again.
The Rust core remains responsible for validation and numerical results. No Python
extension build or additional runtime package is needed. Type signatures are in
[the stub](../python/pyrmathgum/__init__.pyi).

## Install

```sh
pip install pyrmathgum
```

```python
import pyrmathgum
```

- Python versions: 3.11 and later (`requires-python = ">=3.11"`).
- Wheel platforms: Linux x86_64 and aarch64 (manylinux and musllinux), macOS x86_64
  and arm64, and Windows x64.
- The wheel has no runtime dependency.

To build the wheel from source, build the C library, copy it into the package and
run maturin from `python/`:

```sh
cargo build --release --locked -p ricemath-gum-capi
python3 tools/python/stage_lib.py
cd python
maturin build --release --locked
```

The wheel uses the compiled module: it holds the pyo3 module
`pyrmathgum._native_pyo3` and the ctypes layer (the Python files and the C library
in `pyrmathgum/_lib/`). `import pyrmathgum` takes each function that the compiled
module has from `pyrmathgum._native_pyo3`; the other functions (those with a Python
callback) come from the ctypes layer. The build backend is maturin
(`bindings = "pyo3"`, `module-name = "pyrmathgum._native_pyo3"`), and the wheel is
`cp311-abi3-<platform>`: one wheel for each platform serves every Python version
from 3.11. Before the build, `cargo build --release --locked -p ricemath-gum-capi` builds
the C library and `tools/python/stage_lib.py` (it honours `CARGO_BUILD_TARGET`)
copies it into `python/pyrmathgum/_lib/`. `tools/gate.sh`
builds the wheel with `maturin build --offline`, checks its file list, installs
it in `target/wheel-venv`, checks that `import pyrmathgum` uses
`pyrmathgum._native_pyo3` and runs `python/tests/test_replay.py` outside `python/`.
`.github/workflows/wheels.yml` builds the wheels for Linux (manylinux and
musllinux), macOS and Windows with maturin-action and keeps them as a workflow
artifact; it does not publish and uses no secret.

### Call overhead: ctypes compared with pyo3

A ctypes call converts each argument through `argtypes`, crosses the C ABI and
converts the detail struct back in Python; a pyo3 call converts the arguments in
compiled code. Measured on one Linux x86_64 machine (CPython 3.14, release
build, `timeit`, best of 5 runs of 200 000 calls):

| Call | ctypes | pyo3 | ratio |
| --- | --- | --- | --- |
| `normal_cdf(0.5)` | 8576 ns | 174 ns | 49.1 |
| `coverage_factor(0.95, 10.0)` | 32327 ns | 20332 ns | 1.6 |
| `combined_standard_uncertainty` (3 inputs) | 12615 ns | 3052 ns | 4.1 |

The core computation is the same in both; the difference is call overhead only,
and it matters most for many short calls.

## Setup

From the repository root, build the C library and expose the Python source directory:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-gum-capi
PYTHONPATH=python python3 python/examples/example.py
```

The package looks for `libricemath_gum_capi.so` on Linux,
`libricemath_gum_capi.dylib` on macOS, or `ricemath_gum_capi.dll` on Windows in
this order: the full path in `RICEMATH_GUM_LIB`, then `_lib/` next to
`_native.py` (an installed wheel), then `target/release/` of the checkout.
To use another build, set `RICEMATH_GUM_LIB` to the shared library's full path
before importing the package. `PYTHONPATH=python` is still needed to locate the
package in this checkout. A missing library raises `LibraryNotFoundError` at import.
`pyrmathgum.__version__` reports the loaded C library version.

## API

Import as `import pyrmathgum as g`. Unsuffixed functions use f64; `_f32` twins
convert numeric inputs to f32 and return those results as Python floats. Each table
row names both public functions and their corresponding C functions. Arguments
follow the Python stub: sequence lengths and native output pointers are supplied
by the binding. See [the C API](c-api.md) for input domains and matrix layouts.

| Python functions | C functions | Python result |
|---|---|---|
| `normal_cdf`, `normal_cdf_f32` | `rm_gum_normal_cdf`, `rm_gum_normal_cdf_f32` | float |
| `normal_quantile`, `normal_quantile_f32` | `rm_gum_normal_quantile`, `rm_gum_normal_quantile_f32` | float |
| `student_t_cdf`, `student_t_cdf_f32` | `rm_gum_student_t_cdf`, `rm_gum_student_t_cdf_f32` | float |
| `student_t_quantile`, `student_t_quantile_f32` | `rm_gum_student_t_quantile`, `rm_gum_student_t_quantile_f32` | float |
| `coverage_factor`, `coverage_factor_f32` | `rm_gum_coverage_factor`, `rm_gum_coverage_factor_f32` | float |
| `expanded_uncertainty`, `expanded_uncertainty_f32` | `rm_gum_expanded_uncertainty`, `rm_gum_expanded_uncertainty_f32` | float |
| `coverage_probability`, `coverage_probability_f32` | `rm_gum_coverage_probability`, `rm_gum_coverage_probability_f32` | float |
| `combined_standard_uncertainty`, `combined_standard_uncertainty_f32` | `rm_gum_combined_standard_uncertainty`, `rm_gum_combined_standard_uncertainty_f32` | float |
| `combined_standard_uncertainty_correlated`, `combined_standard_uncertainty_correlated_f32` | `rm_gum_combined_standard_uncertainty_correlated`, `rm_gum_combined_standard_uncertainty_correlated_f32` | float |
| `combined_standard_uncertainty_covariance`, `combined_standard_uncertainty_covariance_f32` | `rm_gum_combined_standard_uncertainty_covariance`, `rm_gum_combined_standard_uncertainty_covariance_f32` | float |
| `uniform_open`, `uniform_open_f32` | `rm_gum_uniform_open`, `rm_gum_uniform_open_f32` | float |
| `sample`, `sample_f32` | `rm_gum_sample`, `rm_gum_sample_f32` | float |
| `sensitivity_coefficients`, `sensitivity_coefficients_f32` | `rm_gum_sensitivity_coefficients`, `rm_gum_sensitivity_coefficients_f32` | float |
| `mixed_derivatives`, `mixed_derivatives_f32` | `rm_gum_mixed_derivatives`, `rm_gum_mixed_derivatives_f32` | tuple of 10 floats (partial derivatives) |
| `coverage_factor_trapezoidal`, `coverage_factor_trapezoidal_f32` | `rm_gum_coverage_factor_trapezoidal`, `rm_gum_coverage_factor_trapezoidal_f32` | float |
| `coverage_probability_trapezoidal`, `coverage_probability_trapezoidal_f32` | `rm_gum_coverage_probability_trapezoidal`, `rm_gum_coverage_probability_trapezoidal_f32` | float |
| `coverage_factor_arcsine`, `coverage_factor_arcsine_f32` | `rm_gum_coverage_factor_arcsine`, `rm_gum_coverage_factor_arcsine_f32` | float |
| `coverage_region_probability`, `coverage_region_probability_f32` | `rm_gum_coverage_region_probability`, `rm_gum_coverage_region_probability_f32` | float |
| `coverage_region_factor`, `coverage_region_factor_f32` | `rm_gum_coverage_region_factor`, `rm_gum_coverage_region_factor_f32` | float |
| `output_covariance`, `output_covariance_f32` | `rm_gum_output_covariance`, `rm_gum_output_covariance_f32` | int status result; writes output buffers |
| `output_correlation`, `output_correlation_f32` | `rm_gum_output_correlation`, `rm_gum_output_correlation_f32` | int status result; writes output buffers |
| `second_order_standard_uncertainty`, `second_order_standard_uncertainty_f32` | `rm_gum_second_order_standard_uncertainty`, `rm_gum_second_order_standard_uncertainty_f32` | float |
| `type_a_evaluation`, `type_a_evaluation_f32` | `rm_gum_type_a_evaluation`, `rm_gum_type_a_evaluation_f32` | tuple of 4 floats (see field order below) |
| `type_a_covariance_of_means`, `type_a_covariance_of_means_f32` | `rm_gum_type_a_covariance_of_means`, `rm_gum_type_a_covariance_of_means_f32` | float |
| `type_a_correlation`, `type_a_correlation_f32` | `rm_gum_type_a_correlation`, `rm_gum_type_a_correlation_f32` | float |
| `mc_summary`, `mc_summary_f32` | `rm_gum_mc_summary`, `rm_gum_mc_summary_f32` | tuple of 6 floats (summary) |
| `gum_validation`, `gum_validation_f32` | `rm_gum_gum_validation`, `rm_gum_gum_validation_f32` | tuple of 4 floats (see field order below) |
| `mc_multivariate_summary`, `mc_multivariate_summary_f32` | `rm_gum_mc_multivariate_summary`, `rm_gum_mc_multivariate_summary_f32` | int status result; writes output buffers |
| `mc_coverage_region_factor`, `mc_coverage_region_factor_f32` | `rm_gum_mc_coverage_region_factor`, `rm_gum_mc_coverage_region_factor_f32` | float |
| `monte_carlo_fixed`, `monte_carlo_fixed_f32` | `rm_gum_monte_carlo_fixed`, `rm_gum_monte_carlo_fixed_f32` | tuple of 6 floats (summary) |
| `monte_carlo_fixed_correlated`, `monte_carlo_fixed_correlated_f32` | `rm_gum_monte_carlo_fixed_correlated`, `rm_gum_monte_carlo_fixed_correlated_f32` | tuple of 6 floats (summary) |
| `monte_carlo_adaptive`, `monte_carlo_adaptive_f32` | `rm_gum_monte_carlo_adaptive`, `rm_gum_monte_carlo_adaptive_f32` | tuple of 9 values (adaptive summary) |
| `effective_degrees_of_freedom`, `effective_degrees_of_freedom_f32` | `rm_gum_effective_degrees_of_freedom`, `rm_gum_effective_degrees_of_freedom_f32` | float |
| `type_b_degrees_of_freedom`, `type_b_degrees_of_freedom_f32` | `rm_gum_type_b_degrees_of_freedom`, `rm_gum_type_b_degrees_of_freedom_f32` | float |
| `type_b_rectangular`, `type_b_rectangular_f32` | `rm_gum_type_b_rectangular`, `rm_gum_type_b_rectangular_f32` | float |
| `type_b_triangular`, `type_b_triangular_f32` | `rm_gum_type_b_triangular`, `rm_gum_type_b_triangular_f32` | float |
| `type_b_arcsine`, `type_b_arcsine_f32` | `rm_gum_type_b_arcsine`, `rm_gum_type_b_arcsine_f32` | float |
| `type_b_trapezoidal`, `type_b_trapezoidal_f32` | `rm_gum_type_b_trapezoidal`, `rm_gum_type_b_trapezoidal_f32` | float |
| `type_b_curvilinear_trapezoidal`, `type_b_curvilinear_trapezoidal_f32` | `rm_gum_type_b_curvilinear_trapezoidal`, `rm_gum_type_b_curvilinear_trapezoidal_f32` | float |
| `uncertainty_budget`, `uncertainty_budget_f32` | `rm_gum_uncertainty_budget`, `rm_gum_uncertainty_budget_f32` | tuple of 5 floats (budget) |
| `uncertainty_contributions`, `uncertainty_contributions_f32` | `rm_gum_uncertainty_contributions`, `rm_gum_uncertainty_contributions_f32` | float |
| `contribution_shares`, `contribution_shares_f32` | `rm_gum_contribution_shares`, `rm_gum_contribution_shares_f32` | float |
| `relative_uncertainty_power_model`, `relative_uncertainty_power_model_f32` | `rm_gum_relative_uncertainty_power_model`, `rm_gum_relative_uncertainty_power_model_f32` | float |

Tuple field order:

- `mixed_derivatives`: `value`, `d_i`, `d_j`, `d_ii`, `d_ij`, `d_jj`,
  `d_iii`, `d_iij`, `d_ijj`, `d_jjj` (partial derivatives).
- `type_a_evaluation`: mean, sample standard deviation, standard uncertainty of
  the mean, degrees of freedom.
- `gum_validation`: lower difference, upper difference, numerical tolerance,
  validity flag (represented as a float).
- `uncertainty_budget`: estimate, combined standard uncertainty, effective degrees
  of freedom, coverage factor, expanded uncertainty; also writes sensitivities to `c`.
- `mc_summary`, `monte_carlo_fixed`, `monte_carlo_fixed_correlated`: mean, standard
  uncertainty, symmetric low, symmetric high, shortest low, shortest high.
- `monte_carlo_adaptive`: the six summary values, integer trials, integer batches,
  numerical tolerance.

Use fresh mutable lists for writable arguments. `mc_summary` sorts `values` in
place. Monte Carlo functions write their trial values and work buffers.
`output_covariance` and `output_correlation` write `out`;
`mc_multivariate_summary` writes `estimate` and `covariance`.
`uncertainty_contributions` and `contribution_shares` return a scalar and write
`out`. `sensitivity_coefficients` returns the model value and writes `c`.
The `work` argument of `uncertainty_budget` is accepted for compatibility but is
not used: the C library supplies its derivative workspace.

Plain Monte Carlo models accept a list of inputs and return a float. Derivative
models accept flattened dual pairs (width 2) or jet blocks (width 10) and return
`(value, nonconstant_coefficients)`. Jet coefficients use the derivative order above, divided by factorials: the
`ii` and `jj` coefficients by 2, `iii` and `jjj` by 6, and `iij` and `ijj` by 2.
Random callbacks take no arguments and return a 64-bit unsigned integer. The
caller chooses and owns the random state; the example uses SplitMix64.

The remaining exports describe distributions and failures:

| Python name | C counterpart | Meaning |
|---|---|---|
| `Distribution` | `rm_gum_distribution`, `rm_gum_distribution_f32` | Frozen dataclass: `kind`, `a`, `b`, `c`; numeric fields default to zero. |
| `DistributionKind` | `RM_GUM_DIST_*` | IntEnum: `NORMAL`, `RECTANGULAR`, `TRIANGULAR`, `ARCSINE`, `STUDENT_T`. |
| `GumError` | Status and `rm_gum_error_detail` | Base exception for native failures. |
| `InvalidInputError` | Kind 1, `invalid_input` | Invalid argument; also a ValueError. |
| `NoValueError` | Kind 2, `no_value` | No representable result; also an ArithmeticError. |
| `NoConvergenceError` | Kind 3, `no_convergence` | Iteration or workspace limit; also an ArithmeticError. |
| `NullPointerError` | Kind 4, `null_pointer` | Missing required pointer; also a ValueError. |
| `PanicError` | Kind 5, `panic` | C boundary caught a Rust panic; also an ArithmeticError. |
| `UnknownError` | Other nonzero kinds | Unknown failure; also an ArithmeticError. |
| `LibraryNotFoundError` | None (library loading) | OSError subclass raised when the shared library file is absent. |
| `conformity_probability`, `conformity_probability_f32` | `rm_gum_conformity_probability`, `rm_gum_conformity_probability_f32` | float |
| `nonconformance_probability`, `nonconformance_probability_f32` | `rm_gum_nonconformance_probability`, `rm_gum_nonconformance_probability_f32` | float |
| `acceptance_limits`, `acceptance_limits_f32` | `rm_gum_acceptance_limits`, `rm_gum_acceptance_limits_f32` | float |
| `guard_band_simple`, `guard_band_simple_f32` | `rm_gum_guard_band_simple`, `rm_gum_guard_band_simple_f32` | float |
| `acceptance_limits_guarded`, `acceptance_limits_guarded_f32` | `rm_gum_acceptance_limits_guarded`, `rm_gum_acceptance_limits_guarded_f32` | float |
| `decision`, `decision_f32` | `rm_gum_conformity_decision`, `rm_gum_conformity_decision_f32` | float |
| `measurement_capability_index`, `measurement_capability_index_f32` | `rm_gum_measurement_capability_index`, `rm_gum_measurement_capability_index_f32` | float |
| `test_uncertainty_ratio`, `test_uncertainty_ratio_f32` | `rm_gum_test_uncertainty_ratio`, `rm_gum_test_uncertainty_ratio_f32` | float |
| `consumer_risk`, `consumer_risk_f32` | `rm_gum_consumer_risk`, `rm_gum_consumer_risk_f32` | float |
| `producer_risk`, `producer_risk_f32` | `rm_gum_producer_risk`, `rm_gum_producer_risk_f32` | float |
| `en_number`, `en_number_f32` | `rm_gum_en_number`, `rm_gum_en_number_f32` | float |
| `zeta_score`, `zeta_score_f32` | `rm_gum_zeta_score`, `rm_gum_zeta_score_f32` | float |
| `z_score`, `z_score_f32` | `rm_gum_z_score`, `rm_gum_z_score_f32` | float |
| `z_prime_score`, `z_prime_score_f32` | `rm_gum_z_prime_score`, `rm_gum_z_prime_score_f32` | float |
| `score_class`, `score_class_f32` | `rm_gum_score_class`, `rm_gum_score_class_f32` | float |
| `degree_of_equivalence`, `degree_of_equivalence_f32` | `rm_gum_degree_of_equivalence`, `rm_gum_degree_of_equivalence_f32` | float |
| `pairwise_degree_of_equivalence`, `pairwise_degree_of_equivalence_f32` | `rm_gum_pairwise_degree_of_equivalence`, `rm_gum_pairwise_degree_of_equivalence_f32` | float |
| `degree_of_equivalence_to_weighted_mean`, `degree_of_equivalence_to_weighted_mean_f32` | `rm_gum_degree_of_equivalence_to_weighted_mean`, `rm_gum_degree_of_equivalence_to_weighted_mean_f32` | float |
| `consistency_chi_square`, `consistency_chi_square_f32` | `rm_gum_consistency_chi_square`, `rm_gum_consistency_chi_square_f32` | float |
| `consensus_dersimonian_laird`, `consensus_dersimonian_laird_f32` | `rm_gum_consensus_dersimonian_laird`, `rm_gum_consensus_dersimonian_laird_f32` | float |
| `consensus_mandel_paule`, `consensus_mandel_paule_f32` | `rm_gum_consensus_mandel_paule`, `rm_gum_consensus_mandel_paule_f32` | float |

Distribution parameters `(a, b, c)` mean `(mean, standard_deviation, unused)` for
normal, `(lower, upper, unused)` for rectangular and arcsine,
`(lower, mode, upper)` for triangular, and `(location, scale, degrees_of_freedom)`
for Student t.

Every `GumError` copies its call's `status`, `kind`, `kind_name`, `name` (core input
field), `reason`, and `position` (zero-based C argument position, or `None`).
Optional fields `expected`, `found`, `index`, `expected_value`, and `found_value`
are `None` when the detail record does not mark them as set. C argument positions
include lengths and callback contexts, so they need not equal Python positions.
An unsuccessful call raises rather than returning a status. Callback exceptions
captured by the wrapper are re-raised after the native call returns.

## Threads

The C library has no stored state. Each Python call allocates its own native
detail struct and conversion buffers. `ctypes.CDLL` releases the Python lock
during native calls; Python callbacks reacquire it. Give concurrent calls
separate writable lists and random state, and synchronize any shared callback
state yourself.

[The thread test](../python/tests/test_threads.py) uses eight workers to replay
every function four times using native `R` record arguments, comparing result and buffer bits and error
class, status and name against serial calls. It selects small successful
and failing reference inputs for each function and precision. Monte Carlo uses
error records here because the successful reference runs require up to 400,000
trials. Small constant-input cases additionally check successful concurrent
Monte Carlo calls, including adaptive convergence; the separate replay test covers
all successful Monte Carlo reference rows. Budgets, absent from the numbered
reference's fixture models, also run with an identity model in both precisions.
The test must finish within 20 seconds.

## Equal bits

The binding delegates to the same Rust implementation and its `libm` math through
the C ABI. [Fixture replay](../python/tests/test_replay.py) compares every native
reference result bit for bit, including f32 results widened to f64, and checks
error status and field. This tests binding agreement with the core; the core's
oracle fixtures separately test numerical accuracy. Python callbacks must do
operations in the intended precision to reproduce core model bits; Python float
arithmetic alone does not round intermediate results to f32.

## Example

[python/examples/example.py](../python/examples/example.py) uses the same inputs,
product model, SplitMix64 seed 1, 20,000 trials and output formats as
[the C example](../capi/examples/example.c). It prints a first-order uncertainty,
coverage, a Monte Carlo summary, an f32 result and a structured error.
[The example test](../python/tests/test_example.py) runs it in a subprocess,
compares this block with its output and with the C document, and checks that the
API tables cover every export in `__all__`.

<!-- expected output of python/examples/example.py -->
```text
combined_standard_uncertainty: 0.509901951359279
effective_degrees_of_freedom: 10.284323337503
coverage_factor: 2.21981725366741
expanded_uncertainty: 1.13188914930601
monte_carlo_fixed: 19.9579258558221 5.8078261391498 10.4555324919106 29.6068260313873
coverage_factor_f32: 2.22814
normal_quantile: 257 1 invalid_input 0 p
```
