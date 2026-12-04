# Changelog

## Unreleased

- Python package `python/ricemath_gum/`: ctypes bindings, equal-bit fixture replay and thread tests, checked example in docs/python.md (not published, no wheel).

- C library `capi/` (static and shared library, generated header `capi/include/ricemath_gum.h`, 17 functions in f64 and f32 with C callbacks, optional caller-owned error details, no_std static library, not published).

- WebAssembly module `wasm/` with a JavaScript wrapper `wasm/js/` (43 calls in f64 and f32, types check, fixture replay under Node, example in docs/wasm.md, not published).

## 0.1.0 (not yet published)

- Measurement models use `Float`, `Scalar` and `Model`, for `f64` and `f32`, with `libm` as the only
  dependency, no allocation, no unsafe code and `no_std` without the default `std` feature.
- First-order propagation: `combined_standard_uncertainty`,
  `combined_standard_uncertainty_correlated`, `combined_standard_uncertainty_covariance`.
- Model derivatives: `sensitivity_coefficients` by dual numbers and `mixed_derivatives` by jets;
  `second_order_standard_uncertainty` for independent normal inputs.
- Degrees of freedom: `effective_degrees_of_freedom`, `type_b_degrees_of_freedom`.
- Distributions: `normal_cdf`, `normal_quantile`, `student_t_cdf`, `student_t_quantile`.
- Coverage and budgets: `coverage_factor`, `expanded_uncertainty`, `coverage_probability`,
  `uncertainty_budget`.
- Sampling and Monte Carlo: `uniform_open`, `sample`, `mc_summary`, `monte_carlo_fixed`,
  `monte_carlo_adaptive`, using caller-provided random sources and buffers.
- All 21 functions and their public types are re-exported at the crate root.
- [Validation report](docs/validation-report.json): deterministic fixture replay for all 21 functions,
  in both float types, with route O errors, error cases and route X counts; property tests supplement
  the oracle checks. The README lists the measured agreement; the gate checks the committed report.
- Release documentation and owner checklist prepared; `publish = false` remains set.
