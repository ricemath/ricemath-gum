# PLAN: ricemath-gum

Status 2026-12-01: all rows of release 0.1 are done. Release 0.1 is ready for the owner to publish.
Nothing is published; `publish = false` remains in place. Plan source: the owner's `ricemathplan` directory (domains/
stat-statistics-mc.md row STAT-6, the same crate as domains/meas-uncertainty-units.md row MEAS-4;
08-owner-decisions.md; 14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Scope of release 0.1

Measurement uncertainty by the GUM (JCGM 100) and its Monte Carlo supplement (JCGM 101), for `f32` and
`f64`:

- The law of propagation of uncertainty of first order: uncorrelated inputs, inputs with a correlation
  matrix, inputs with a covariance matrix (seed, module `combine`).
- The sensitivity coefficients of a measurement model: exact first derivatives by dual numbers (`dual`).
- The partial derivatives of a model up to the third order in two inputs by jets (`jet`), and the law of
  propagation with the second-order terms for uncorrelated normal inputs (`second_order`).
- The effective degrees of freedom by the Welch-Satterthwaite formula, and the degrees of freedom of a
  Type B evaluation from the relative uncertainty of its standard uncertainty (`welch`).
- The standard normal and the t distribution functions and their quantiles, for any real number of degrees
  of freedom (`normal`, `student_t`).
- The coverage factor from the t distribution (normal for infinite degrees of freedom), the expanded
  uncertainty, and the coverage probability of a factor (`coverage`).
- A complete uncertainty budget of a model in one call (`budget`).
- The propagation of distributions by the Monte Carlo method: samples of the normal, rectangular,
  triangular, arcsine and t distributions from a random source of the caller (`sampling`); the estimate,
  the standard uncertainty, the probabilistically symmetric and the shortest coverage interval of the
  model values (`summary`); a fixed number of trials and the adaptive procedure (`monte_carlo`).

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate; dependency `libm` only, no dev-dependency; lint
standard v1 from the first commit.

Decisions of the seed (2026-12-01; the owner can change each one):

1. Derivatives by dual numbers, not by the complex step. The plan row allows both. Dual numbers give the
   exact derivative of the evaluated expression with no step size and no complex type; the complex step
   needs a complex `Scalar` and fails for `abs` and branches. Route X of the fixtures uses the complex
   step in numpy, so the two methods are compared.
2. The second-order terms use the formula for uncorrelated inputs with normal (symmetric) distributions:
   `u_c^2 = sum c_i^2 u_i^2 + sum_i sum_j (f_ij^2 / 2 + c_i f_ijj) u_i^2 u_j^2`. No second-order terms for
   correlated inputs (the GUM gives none).
3. Monte Carlo without allocation: the caller gives the buffers (`x` for one trial, `values` for all
   values) and the random source (trait `RandomSource`, 64 bits each call). The plan row lets the seed
   decide; a caller buffer keeps the crate `no_std` and lets a caller on a small target choose the size.
   The adaptive procedure returns `NoConvergence` when the buffer is full.
4. Monte Carlo with independent inputs only in 0.1. Correlated inputs (a multivariate normal by a
   Cholesky factor) are a later row.
5. The adaptive procedure: batches of `m = 10^4 c` trials, `c` the smallest integer with
   `m (1 - p) >= 100`; stop when twice the standard deviation of the batch means of the estimate, the
   standard uncertainty and the two ends of the symmetric interval is at most the numerical tolerance
   `delta = 10^l / 2` of the requested significant digits (`l` from the standard uncertainty of all values
   so far). The final summary is over all values. The exact text of JCGM 101 was not read: this is the
   procedure as this crate states it (`src/monte_carlo.rs`).
6. The Welch-Satterthwaite formula needs independent inputs: `uncertainty_budget` with a correlation
   matrix and a finite value in `nu` gives `InvalidInput` with the name `nu`.
7. `type_b_degrees_of_freedom(0)` is `+inf` (an exactly known standard uncertainty).
8. The t functions take any real `nu > 0`; an infinite `nu` is an error there; `coverage` sends an
   infinite `nu` to the normal functions.
9. The random samples have one stated method each (Box-Muller, inverse distribution functions,
   Marsaglia-Tsang gamma for the t distribution), so a run is the same bits on every platform and the
   fixtures replay single samples.

Relation to `ricemath-uncertain` (plan row MEAS-1): that crate is a scalar type `Uncertain<T>` that
carries first-order uncertainty and correlation through arithmetic, so any generic ricemath function
propagates uncertainty automatically. This crate is the GUM procedure at the model level: a model and the
input estimates go in, and the complete budget comes out (sensitivity coefficients, combined uncertainty
with correlations, second-order terms, effective degrees of freedom, coverage factor, expanded
uncertainty) and the JCGM 101 Monte Carlo result. The two crates do not depend on each other (design
point G1). They meet in the caller: a model written for this crate's `Model` trait is generic over
`Scalar`, and a later adapter (not in 0.1) can make `Uncertain<T>` a `Scalar` there.

Later, not in 0.1: Monte Carlo with correlated inputs; more input distributions (curvilinear trapezoid,
exponential, multivariate t); the validation of the GUM result by Monte Carlo (the JCGM 101 comparison
with its tolerance); multivariate models (JCGM 102); the worked examples of the JCGM documents (not read
in the seed session); the complex step as a second derivative method; an adapter to `ricemath-uncertain`;
the Python package, calculator pages, other languages, the platform matrix of the owner
decision of 2026-11-28 (a row of its own after 0.1).

## Design points

| # | Point |
|---|---|
| G1 | Dependency `libm` only. No other ricemath crate, also not `ricemath-uncertain` (an owner rule for the whole catalog: a private git dependency cannot be fetched by the offline gate). |
| G2 | A sealed trait `Float` (`src/float.rs`), implemented for `f32` and `f64` only, with the constants `ZERO`, `ONE`, `TWO`, `HALF`, `PI`, `NAN`, `INFINITY`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS` and the operations `from_f64`, `to_f64`, `from_u32`, `abs`, `min`, `max`, `floor`, `sqrt`, `exp`, `exp_m1`, `ln`, `ln_1p`, `sin`, `cos`, `powi`, `powf`, `erf`, `erfc`, `ln_gamma`, `is_nan`, `is_finite`. All of them except `min`, `max`, the flags and the conversions go through `libm`. |
| G3 | Units: the crate is unit-neutral. An uncertainty has the unit of its quantity; a sensitivity coefficient has the unit of the output divided by the unit of the input; a correlation coefficient has no unit; a covariance has the product of the units. |
| G4 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`, `NoConvergence { reason }`. Inputs are checked first, in the order of the arguments; the name is the name of the argument (a field name for a distribution). `NoValue`: valid inputs with no finite value (a negative variance, an overflow, a model value that is not finite). `NoConvergence`: an iteration or a Monte Carlo buffer that ends without the result. Helpers in `src/error.rs`: `invalid`, `check_not_empty`, `check_len`, `check_all_finite`, `check_all_non_negative`, `value`. |
| G5 | Models: trait `Scalar<T>` (`constant`, `value`, `sqrt`, `exp`, `ln`, `sin`, `cos`, `powi`, and the operators), implemented for `T` itself, for `Dual<T>` and for `Jet<T>`; trait `Model<T>` with `fn eval<S: Scalar<T>>(&self, x: &[S]) -> S`. A caller writes a model once and every method evaluates it in its own number type. |
| G6 | Stable forms of the law of propagation: each term is divided by the largest term before it is squared (no overflow or underflow of the squares); the quadratic form sums `w_i w_j e_ij` over `j >= i` (doubled when `j > i`); a negative sum `s` with `|s| <= n^2 EPSILON sum |g_ij|` is rounding and gives 0, a larger negative sum gives `NoValue` (a matrix that is not positive semi-definite). The checks of a correlation matrix: length `n^2`, finite, diagonal exactly 1, entries in `[-1, 1]`, symmetric bit for bit. |
| G7 | Derivatives: dual numbers (first order) and jets (truncated Taylor polynomials in two directions to the third order, 10 coefficients). The value part of each dual operation is the operation of `T`, so a model in dual numbers has the same value bits as in `T`; a jet quotient is a product with the reciprocal, so the value of a model in jets agrees with `T` within a few eps. Work slices come from the caller (`work: &mut [Dual<T>]`). |
| G8 | Monte Carlo (decisions 3 to 5 and 9): `RandomSource`, `Distribution<T>` (`#[non_exhaustive]`), `uniform_open` (exact, in `(0, 1)`), `sample`, `McSummary<T>`, `mc_summary` (sorts the caller's slice in place, compensated sums), `McResult<T>`, `monte_carlo_fixed`, `monte_carlo_adaptive`. |
| G9 | Accuracy. Each fixture row holds its bound. Unit `eps`: `|y - o| <= k eps scale`, `scale = |o| + sum |a do/da|` over the arguments (the rounding of the inputs; for a quantile `|o| + p / f(o) + |nu do/dnu|`). `k`: for `combine` and `welch` the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`), at least 16; not measured: 64 (`normal_cdf`, `model_value`, `sensitivity_coefficients`, `sample`), 128 (`mixed_derivatives`, `second_order_standard_uncertainty`), 256 (quantiles, t, coverage, budget), 16 (the mean and `u` of `mc_summary`); scale 0 (exact) for the sorted interval ends and `uniform_open`. Unit `abs` (Monte Carlo): `|y - o| <= k scale` with the standard error of the field over `sqrt(M)` and `k = 6` (fixed), or the numerical tolerance `delta` and `k = 4` (adaptive). The textbook forms fail the bounds in the hard rows (`tests/replay_guard.rs`). |
| G10 | Fixtures: one file pair `tests/fixtures/values.tsv` and `values_f32.tsv` for all functions, columns `function variant n args error unit o o_dec scale k x`; `n` is the length of the first slice argument, `args` all numbers in the order of the signature, comma-separated. The `variant` column of each function is defined in its stub doc. Two keys are for the test helpers only: `model_value` (the models of `tests/common/models.rs`) and `splitmix64` (the random source of `tests/common/rng.rs`). |
| G11 | One public module per row, declared in the seed. A stub holds only its doc (row, signatures, spec name, method). Only the `combine` functions and the traits are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. |
| G12 | Test helpers in `tests/common/`: `mod.rs` (the fixture reader and `replay`), `models.rs` (ten test models, `TestModel`), `rng.rs` (`SplitMix64`). A test file starts with `//!` and `#![cfg(test)]` (then the test-only lint settings of `tools/lint/clippy.toml` apply to the whole file) and includes `mod common;` and, when it needs them, `#[path = "common/models.rs"] mod models;` and `#[path = "common/rng.rs"] mod rng;`. A test file that uses `sampling` implements `RandomSource` for `SplitMix64`. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are written from the
mathematics (`PROVENANCE.md`). The specs cite JCGM 100 and JCGM 101 (free from the BIPM) with `read: none`
and the locator `missing`. No code of another uncertainty or statistics library was read or copied.

| Route | What | Where |
|---|---|---|
| O | mpmath at 60 digits: the closed forms, `mpmath.betainc` and `erfc` for the distributions, sympy 1.14.0 exact derivatives of the models, the sampling methods in exact arithmetic on the same uniform values, the analytic output distributions of the Monte Carlo cases | `tools/oracle/formulas.py`, `models.py`, `sampling.py`; the `o` column |
| S | An independent calculation: exact rational arithmetic (`fractions`) for the law of propagation and Welch-Satterthwaite, quadrature of the densities (normal for `z >= -10`; t for `nu` in 1, 3, 10, 100 and `|t| <= 6`), the inverse error function and the closed forms of the t quantile for `nu = 1, 2`, `mpmath.diff` for the derivatives. The generator stops when O and S differ by more than 1e-40 relative (largest difference: 1.5e-53) | the generator only |
| X | numpy float64 of the textbook forms (`combine`, `welch`), scipy 1.16.3 `scipy.stats` (normal, t, coverage), the numpy complex-step derivative (`sensitivity_coefficients`), the exact moments of normal inputs (`second_order`), the float64 mirror of the sampling method (`sample`). A coarse check: an `x` farther than 1e-6 scale from `o` is dropped (31 rows in f64, 26 in f32) | the `x` column |
| P | Properties, as each spec lists them (order of the inputs, scale, identity correlation, full correlation, round trips, symmetry, the support of a sample, determinism of a seed) | `tests/common/`, the test files |

Route X uses the system Python of the seed machine (numpy 2.3.5, scipy 1.16.3), not the oracle
environment `ricemath-oracles`: no package there has an independent GUM or JCGM 101 function, and scipy is
in both.

Hard cases in the fixtures: terms near the square root and the fourth root of the largest value of the
type (the textbook sums overflow); terms of very different size; a full positive and a full negative
correlation (the sum cancels to 0); a covariance matrix that is not positive semi-definite; degrees of
freedom from 0.5 to 1e7 and infinite; t values to 1e8 and probabilities to 1e-10 (deep tails); models with
a zero coefficient, a logarithm, a quotient and a trigonometric term; the gamma sampler near its
rejection limit (rows where a float decision differs from the exact decision are not written); ties in the
shortest interval.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, `tests/common/` or `tools/`. The tolerances of the
stub functions are set before the code exists. If a row cannot meet a tolerance with a correct method, the
author does not change the fixture and writes in the commit message: the function, the fixture rows
(variant, arguments), the largest measured error in units of the fixture bound, and the method used. The
owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `combine`, oracle, fixtures, stubs, specs, lint standard v1, gate | - |
| WELCH-SATTERTHWAITE | `welch`: 2 functions | - |
| NORMAL-DISTRIBUTION | `normal`: 2 functions | - |
| STUDENT-T-DISTRIBUTION | `student_t`: 2 functions | - |
| DUAL-SENSITIVITY | `dual`: `Dual<T>` and 1 function | - |
| JET-DERIVATIVES | `jet`: `Jet<T>`, `Derivatives<T>` and 1 function | - |
| SAMPLING | `sampling`: `RandomSource`, `Distribution<T>` and 2 functions | - |
| MC-SUMMARY | `summary`: `McSummary<T>` and 1 function | - |
| COVERAGE-FACTOR | `coverage`: 3 functions | NORMAL-DISTRIBUTION, STUDENT-T-DISTRIBUTION |
| SECOND-ORDER | `second_order`: 1 function | JET-DERIVATIVES |
| UNCERTAINTY-BUDGET | `budget`: `Budget<T>` and 1 function | DUAL-SENSITIVITY, WELCH-SATTERTHWAITE, COVERAGE-FACTOR |
| MONTE-CARLO | `monte_carlo`: `McResult<T>` and 2 functions | SAMPLING, MC-SUMMARY |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for 17 functions in f64 and f32 (not the 4 that differentiate a model), error details, generated header, C smoke test, fixture replay through C, input checks and thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| GUM-WASM-1 to -5 | WebAssembly `wasm/`: crate and numbered ABI, remaining calls, JavaScript wrapper, gate step with types check and fixture replay, docs/wasm.md with example | C-LIBRARY-1 to -7 |

| GUM-PYTHON-1 to -4 | Python ctypes package, fixture replay with equal bits, thread test, docs/python.md with checked example (not published, no wheel) | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec file and creates its own test file, so the
seven rows without a dependency run in parallel without conflicts.

## Not measured or not done in the seed

- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests prove
  that the oracle values of `combine` meet them and that broken values fail (`tests/replay_guard.rs`).
  The factors 64, 128 and 256 of the iterative and derivative functions are not measured by a mirror.
- The Monte Carlo rows were checked with a float64 run of the stated methods in the seed session (every row
  passed; the largest error was 0.41 of its bound); that run is not in the repository.
- No comparison with the worked examples of JCGM 100 or JCGM 101 (not read, nothing downloaded).
- The no_std build for `thumbv7em-none-eabihf` is a gate step; `cargo test --no-default-features` runs the
  no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
