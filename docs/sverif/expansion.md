# Expansion plan after release 0.1 (row GUM-SVERIF-3-EXPAND)

This document writes no code. It scopes functions to add after release 0.1, so that a later row can start
without more research. Inputs: `PLAN.md` (scope of 0.1 and the list "Later, not in 0.1"), `spec/` (21 files,
all `implemented`), the `pub use` lines of `src/lib.rs`, and `PROVENANCE.md`.

SKIPPED: download of upstream sources. The run has no network and none was tried. No source text was read
beyond the repository. Each source below is cited with `read: none`, as in `spec/`. No GPL or LGPL code,
Numerical Recipes or Boost was read.

Note on the base: `PLAN.md` lists some items as later that `spec/` now shows as implemented (correlated
Monte Carlo, multivariate models, the GUM validation, the curvilinear trapezoid). They are not candidates.

Oracle route: O = mpmath or sympy at 60 digits; X = an independent library (numpy 2.3.5, scipy 1.16.3);
P = properties. Size = rows of size m. A Rust function with spec, oracle and fixtures is 1 row (2 if it
needs a new generator). The bindings (C, wasm, Go pure, Go cgo, ctypes, pyo3) add 1 row per function when
batched with the other functions of the same release (estimate). Licence of JCGM documents: free from the
BIPM, cite and do not copy text.

## Candidates

| # | Kind | Name and Rust sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `standard_uncertainty_from_expanded(big_u, p, nu) -> T` | A calibration certificate gives U, not u (frequent use; GUM 7.2.7) | JCGM 100 (free); formula is the inverse of `expanded_uncertainty` | O, X | 1 + 1 | none |
| 2 | Convenience | `type_a_pooled_evaluation(groups: &[&[T]], n_new) -> TypeA<T>` | One pooled s from many short series (GUM 4.2.4) | JCGM 100 (free) | O, X | 1 + 1 | none |
| 3 | Convenience | `TypeAAccumulator::{new, push, evaluate}` | Stream readings with no slice (frequent use; Welford 1962) | paper (cite) | O, X | 1 + 1 | none |
| 4 | Convenience | `uncertainty_budget_batch(model, rows, ..., out)` | Many operating points in one call (batch form of `uncertainty_budget`) | own design; no upstream | O | 1 + 1 | owner decision on the caller buffer layout |
| 5 | Convenience | `coverage_factor_percent(percent, nu)` and `k` from a stated percent | Certificates state "95 %" (the other normalisation) | JCGM 100 (free) | O, X | 1 | none; low value, wraps `coverage_factor` |
| 6 | Sibling | `sample_exponential(mean, rng)`, a `Distribution` variant | PLAN.md: "exponential"; reason then: not needed for 0.1; still holds (use is rare, cost is small) | JCGM 101 Table 1 (free) | O, X | 1 + 1 | none |
| 7 | Sibling | `sample_multivariate_t(mean, scale, nu, rng, out)` | PLAN.md: "multivariate t"; reason: needs a Cholesky and a chi-square sampler; still holds | JCGM 102 and 101 (free) | O, X | 2 + 1 | Cholesky helper (exists in `mc_correlated`, check); gamma sampler |
| 8 | Sibling | `sensitivity_coefficients_complex_step` | PLAN.md: "complex step as a second derivative method"; reason: needs a complex `Scalar`; still holds, and it fails for `abs` | Squire and Trapp (1998) paper (cite) | X | 2 + 1 | complex `Scalar` type; lint check for `no_std` |
| 9 | Sibling | The worked examples of JCGM 100 Annex H and JCGM 101 section 9 as tests | PLAN.md: "worked examples ... not read in the seed session"; still holds, they are the best check of a user | JCGM 100, 101 (free); the numbers are data with their own terms | O, P | 2 | owner check of data terms; every input must come from a generator, never typed |
| 10 | Sibling | Adapter `Uncertain<T>` as a `Scalar` | PLAN.md: "adapter to ricemath-uncertain"; reason: rule G1 (no other ricemath crate); still holds | the owner's own crate | P | 2 | another crate; the owner must change G1 or the adapter lives in the other crate |
| 11 | Adjacent | `conformity_probability(y, u, nu, lower, upper) -> T` | Pass or fail of a part against a tolerance (JCGM 106) | JCGM 106:2012 (free) | O, X | 1 + 1 | none; owner: this crate (STAT-6) |
| 12 | Adjacent | `guard_band_limits(lower, upper, u, risk) -> (T, T)` | Acceptance limits for a given risk (JCGM 106) | JCGM 106:2012 (free) | O, X | 1 + 1 | needs 11 (`normal_quantile`); owner: this crate |
| 13 | Adjacent | `en_number(x, u_x, x_ref, u_ref) -> T` | Interlaboratory comparison score (ISO 13528 and ISO/IEC 17043) | standards (paid; formula is textbook; owner check to cite) | O, X | 1 | none; owner: this crate or a proficiency-testing crate |
| 14 | Adjacent | `calibration_line_prediction(x, y, x0) -> (T, T)` with uncertainty | Least-squares line and the uncertainty of a prediction (GUM H.3) | JCGM 100 (free) | O, X | 3 + 1 | regression crate should own it (catalog crate: regression, name to check) |
| 15 | Adjacent | `consensus_mean_birge(values, u) -> (T, T, T)` | Combine results of several labs; Birge ratio | Birge (1932) paper; DerSimonian and Laird (1986) paper | O, X | 2 + 1 | meta-analysis or statistics crate should own it |
| 16 | Adjacent | `allan_variance(phase, tau)` | Stability of clocks and sensors, a next topic of measurement users | NIST SP 1065 (public domain, US government); not read | O, X | 2 + 1 | time and frequency crate should own it |

## Ranked list of the drafts (best use for size first)

The six drafts are in `docs/sverif/proposed/`. Each line says what must be decided before work starts.

1. `standard_uncertainty_from_expanded.yaml` (candidate 1): decide whether a stated `k` is a second function or an overload (a `k: T` form is `U / k`, with no call); decide the error name for `big_u`.
2. `type_a_pooled.yaml` (candidate 2): decide the input form of the groups (`&[&[T]]` needs no allocation, but a flat slice with lengths may suit the C binding) and whether `n_new` may be 0.
3. `conformity_probability.yaml` (candidate 11): decide the owner of the topic (this crate, STAT-6) and the stated use of the result (a probability, not a decision rule); a decision rule is candidate 12.
4. `en_number.yaml` (candidate 13): decide whether the crate cites the paid standards or only the formula, and whether the owner is this crate or a proficiency-testing crate.
5. `type_a_accumulator.yaml` (candidate 3): decide if a struct with state is allowed in the public API (the crate has none now) and how the C and wasm bindings hold it.
6. `sample_exponential.yaml` (candidate 6): decide whether `Distribution` (`#[non_exhaustive]`) gets a variant, which changes `sample`, or a separate function is added.

Not drafted, in order of use: 9 (worked examples; the owner must check the data terms first), 4, 12, 8, 7, 5,
10 (needs an owner decision on rule G1), then 14 to 16 (another crate should own them; ask the owner before
any work here).
