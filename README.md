# ricemath-gum

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 04:03:28 UTC
Development branch: `dev-001`
Commits main..dev-001: 96
Commits to the 500 close: 404

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 98 | 0 | 1 | 3 |

Last 10 merged tasks:
- None recorded.

In work now:
- `GUM-SVERIF-FIX-R2-2-MONTE-CARLO-REPLAY`
- `GUM-SVERIF-FIX-R2-3-CONTRACT-EDGE-IDENTITIES`
- `GUM-SVERIF-FIX-R2-4-DOCUMENT-ROUTE-AUDIT`

Last cycle close: none recorded.
<!-- factory-progress:end -->

Compute measurement uncertainty, combined standard uncertainty and coverage intervals in Rust for engineers and scientists using the GUM (JCGM 100), Welch-Satterthwaite formula and Monte Carlo supplement (JCGM 101).

## What you can compute

Use the [guide index](docs/guide/index.md) to choose a function by question or synonym.

- [Combine standard uncertainties with correlation or covariance](docs/guide/combine-standard-uncertainties.md): first-order propagation.
- [Compute sensitivity coefficients and second-order uncertainty](docs/guide/sensitivity-coefficients-and-second-order-uncertainty.md): dual numbers and jets for independent normal inputs.
- [Compute effective degrees of freedom](docs/guide/welch-satterthwaite-degrees-of-freedom.md): Welch-Satterthwaite and Type B evaluations.
- [Compute normal and Student t probabilities and quantiles](docs/guide/normal-and-student-t-quantiles.md): standard distributions with real degrees of freedom.
- [Compute coverage factors and expanded uncertainty](docs/guide/coverage-factors-and-expanded-uncertainty.md): symmetric coverage from the t or normal distribution.
- [Compute a complete uncertainty budget](docs/guide/measurement-uncertainty-budget.md): model estimate, sensitivities, combined and expanded uncertainty.
- [Propagate input distributions with Monte Carlo](docs/guide/monte-carlo-uncertainty-propagation.md): sampling, fixed or adaptive trials, symmetric and shortest intervals.

## Install and combine standard uncertainties

Release 0.1.0 is implemented but not published to crates.io. Use a local checkout in your Cargo dependencies, replacing the path below:

```toml
[dependencies]
ricemath-gum = { path = "path/to/ricemath-gum" }
```

For a product model, supply its sensitivity coefficients and input standard uncertainties.
This example returns `Result<(), ricemath_gum::Error>`; place it in a function with that return type.

```rust
use ricemath_gum::{combined_standard_uncertainty, expanded_uncertainty};
// y = x1 * x2 at x1 = 2, x2 = 3; c = (3, 2).
let c = [3.0_f64, 2.0];
let u = [0.1, 0.2]; // Standard uncertainties in the respective input units.
let uc = combined_standard_uncertainty(&c, &u)?;
let expanded = expanded_uncertainty(uc, 0.95, f64::INFINITY)?;
assert!((uc - 0.5).abs() <= 4.0 * f64::EPSILON);
assert!(expanded > uc);
// uc and expanded have the unit of y; probability and factor have no unit.
Ok(())
```

## Find a function by quantity

This index follows the public function re-exports in [src/lib.rs](src/lib.rs).
The crate is unit-neutral. Here `Y` is the output unit and `X_i` is input `i`'s unit.
`c_i` has units `Y/X_i`; `u_i` has units `X_i`; `x_i` has units `X_i`.
Probabilities, correlation coefficients, coverage factors and degrees of freedom are dimensionless (unit 1).
Buffers use the corresponding value or derivative units.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `combined_standard_uncertainty` | Combined standard uncertainty (`Y`) | `c_i` (`Y/X_i`), `u_i` (`X_i`) | First-order propagation for independent inputs. |
| `combined_standard_uncertainty_correlated` | Combined standard uncertainty (`Y`) | `c_i` (`Y/X_i`), `u_i` (`X_i`), `r_ij` (1) | Row-major correlation matrix. |
| `combined_standard_uncertainty_covariance` | Combined standard uncertainty (`Y`) | `c_i` (`Y/X_i`), `v_ij` (`X_i X_j`) | Row-major covariance matrix. |
| `sensitivity_coefficients` | Model value (`Y`); writes `c_i` (`Y/X_i`) | Model, `x_i` (`X_i`), dual work and coefficient buffers | First derivatives by dual numbers; no step size. |
| `mixed_derivatives` | Value (`Y`), derivatives through order three (`Y` divided by the differentiated input units) | Model, `x_i` (`X_i`), indices `i`, `j` (1), jet buffer | Two differentiation directions. |
| `second_order_standard_uncertainty` | Combined standard uncertainty (`Y`) | Model, `x_i`, `u_i` (`X_i`), jet buffer | Includes second-order terms for independent normal inputs. |
| `effective_degrees_of_freedom` | Effective degrees of freedom (1) | `c_i` (`Y/X_i`), `u_i` (`X_i`), `nu_i` (1) | Welch-Satterthwaite; independent inputs. |
| `type_b_degrees_of_freedom` | Type B degrees of freedom (1) | Relative uncertainty of the standard uncertainty (1) | Zero relative uncertainty gives positive infinity. |
| `normal_cdf` | Cumulative probability (1) | Standard normal variate `z` (1) | Accepts infinite variates. |
| `normal_quantile` | Standard normal quantile (1) | Cumulative probability `p` (1) | Inverse standard normal CDF. |
| `student_t_cdf` | Cumulative probability (1) | t variate (1), `nu` (1) | Finite, positive real degrees of freedom. |
| `student_t_quantile` | t quantile (1) | Cumulative probability `p`, `nu` (1) | Finite, positive real degrees of freedom. |
| `coverage_factor` | Coverage factor `k` (1) | Coverage probability `p`, `nu` (1) | Symmetric t coverage; normal when `nu` is infinite. |
| `expanded_uncertainty` | Expanded uncertainty (`Y`) | Combined uncertainty (`Y`), `p`, `nu` (1) | Combined standard uncertainty times coverage factor. |
| `coverage_probability` | Coverage probability (1) | Coverage factor `k`, `nu` (1) | Probability within the symmetric interval. |
| `uncertainty_budget` | Estimate, combined and expanded uncertainty (`Y`); degrees of freedom and factor (1); writes `c_i` (`Y/X_i`) | Model, `x_i`, `u_i` (`X_i`), `nu_i`, optional `r_ij`, `p` (1), buffers | Correlation requires all input degrees of freedom infinite. |
| `uniform_open` | Uniform variate in `(0, 1)` (1) | Random bits (`u64`, unit 1) | Converts bits; does not supply a random source. |
| `sample` | Sample (distribution quantity unit) | Distribution location, bounds, mode, scale or standard deviation (quantity unit); degrees of freedom (1); random source | Normal, rectangular, triangular, arcsine or t; Box-Muller and Marsaglia-Tsang methods. |
| `mc_summary` | Mean, standard uncertainty and interval endpoints (`Y`) | Mutable model values (`Y`), coverage probability `p` (1) | Sorts values in place; symmetric and shortest intervals. |
| `monte_carlo_fixed` | Monte Carlo summary (all fields `Y`) | Model, independent input distributions (`X_i`), random source, `p` (1), buffers | Trial count equals the values buffer length. |
| `monte_carlo_adaptive` | Summary and numerical tolerance (`Y`), trial and batch counts (1) | As fixed trials, plus significant digits (1) | Caller buffer limits the adaptive run. |

## Handle errors and choose input types

Except for `uniform_open`, functions return `Result<_, Error>`.
The root type `Error` is a non-exhaustive enum implementing `Display` and `core::error::Error`.

- `InvalidInput { name, reason }`: NaN, prohibited infinity, an out-of-domain value or an incorrect slice length. The name identifies the argument or distribution field.
- `NoValue { reason }`: valid inputs give no representable result, a negative propagated variance or a nonfinite model value. Effective degrees of freedom also fail when all contributions are zero.
- `NoConvergence { reason }`: an iterative distribution calculation or gamma sampler reaches its limit, or adaptive Monte Carlo exhausts its buffer before stopping.

Input estimates and sensitivities must be finite. Standard uncertainties are finite and nonnegative.
Propagation slices must be nonempty and have matching lengths.
Correlation matrices are symmetric, have diagonal entries one, and entries in `[-1, 1]`.
Covariance matrices are symmetric with nonnegative diagonals. Matrices use row-major storage.
A matrix that produces negative variance can return `NoValue`; these checks do not certify every matrix as positive semidefinite.

Probability arguments are finite and strictly inside `(0, 1)`.
Student t functions require finite `nu > 0`; coverage functions accept positive infinity to select normal coverage.
A coverage factor must be nonnegative; positive infinity gives probability one.
Sampling parameters must be finite, with nonnegative scale or standard deviation, ordered bounds and an in-range triangular mode.
Monte Carlo uses independent inputs and requires enough values for the requested coverage probability.
The adaptive procedure accepts significant digits from 1 to 15.
See [spec/](spec/) and each function's rustdoc for complete argument and error rules.

The sealed `Float` trait supports `f32` and `f64`. Select a type with an input suffix such as `3.0_f64` or `3.0_f32`.
Write a model once with the root traits `Model<T>` and `Scalar<T>` for value, dual-number and jet evaluation.
All transcendental math uses `libm`. The library allocates nothing; callers supply work slices and a `RandomSource` for sampling.
Disable default features for `no_std`:

```toml
[dependencies]
ricemath-gum = { path = "path/to/ricemath-gum", default-features = false }
```

## Check accuracy and validation

[The validation report](docs/validation-report.json) records 1,718 fixture rows for `f64` and 1,701 for `f32`, including 96 expected-error rows for each type.
Route O uses mpmath at 60 digits and exact symbolic model derivatives; route S independently checks oracle calculations where stated in the specs.
Route X has 1,081 comparisons for `f64` and 1,069 for `f32`, using numpy/scipy values; route P tests properties such as symmetry, scale, round trips and seeded replay.
The report's `worst` is the largest route O error in units of each row's `eps * scale`, not a universal relative error or the allowed multiplier `k`; each fixture sets its own bound.
Monte Carlo propagation uses statistical absolute bounds; its reported zero `worst` does not mean zero error. See [PLAN.md](PLAN.md) for validation limits, including no comparison with JCGM worked examples and no speed measurement.

## C library

The C library `capi/` gives C callers 17 functions with the bits of the Rust result, excluding the four functions that differentiate a model.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
It is not published; see [docs/c-api.md](docs/c-api.md) for building, linking and an example.

## JavaScript and WebAssembly

The `wasm/` workspace member builds a WebAssembly module with all 43 numbered calls, and `wasm/js/gum.js` wraps it for Node 22 and browsers.
It is not published; see [docs/wasm.md](docs/wasm.md) for building, the rules and an example.

A pure Go port of every function is in `go/` (package `gum`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

A pure-Perl port with no runtime dependency outside the Perl core is in `perl/`; see [docs/perl.md](docs/perl.md).

- [Excel XLL](docs/excel-xll.md)
- [Excel add-in](docs/excel.md)

## Python

The Python package `python/ricemath_gum/` uses ctypes to call the C library.
It is not published and has no wheel; see [docs/python.md](docs/python.md) for setup, the API and a checked example.

- MATLAB/Octave functions over the C library: [docs/matlab.md](docs/matlab.md).
## Citations and licence

[PROVENANCE.md](PROVENANCE.md) and [spec/](spec/) record the sources and read states:

- JCGM 100:2008, *Evaluation of measurement data — Guide to the expression of uncertainty in measurement (GUM)*: propagation, budgets and coverage; `read: none`, locator `missing`.
- JCGM 101:2008, *Supplement 1 to the GUM — Propagation of distributions using a Monte Carlo method*: distributions, intervals and the crate's stated adaptive procedure; `read: none`, locator `missing`.
- Welch (1947) and Satterthwaite (1946): effective degrees of freedom; `read: none`, locator `missing`.
- Box and Muller (1958), Marsaglia and Tsang (2000): normal and gamma sampling methods; `read: none`, locator `missing`.
- Normal and t distribution formulas, including the regularized incomplete beta function: no source text read; `read: none`, locator `missing` in the corresponding specs.
- mpmath 1.3.0, sympy 1.14.0, numpy 2.3.5 and scipy 1.16.3: oracle, symbolic derivatives and comparison values. No package source code was read; value-source citations use `read: none` where recorded in the specs. See [NOTICE](NOTICE) for third-party notices.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml).
