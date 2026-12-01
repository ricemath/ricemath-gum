//! The coverage factor `k_p` for a coverage probability `p` and `nu` degrees of freedom (the
//! t quantile at `(1 + p) / 2`; the normal quantile for `nu = +inf`), the expanded uncertainty
//! `U = k_p u_c`, and the coverage probability of a given `k`.
//!
//! Status: planned. Row `COVERAGE-FACTOR` writes this module and its test file
//! `tests/coverage.rs`, and sets `status: implemented` in `spec/coverage.yaml`. Nothing else is
//! in this file yet. It calls `crate::normal` and `crate::student_t` (rows
//! `NORMAL-DISTRIBUTION` and `STUDENT-T-DISTRIBUTION`).
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn coverage_factor<T: Float>(p: T, nu: T) -> Result<T, Error>
//! pub fn expanded_uncertainty<T: Float>(u_c: T, p: T, nu: T) -> Result<T, Error>
//! pub fn coverage_probability<T: Float>(k: T, nu: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`; arguments in the order of
//! the signature; variant `-` or a case name.
//!
//! Inputs, in the order of the arguments: `u_c` finite and at least 0 (`"u_c"`); `p` finite in
//! `(0, 1)` (`"p"`); `k` not NaN and at least 0 (`"k"`; `+inf` gives 1); `nu` greater than 0,
//! `+inf` allowed, not NaN (`"nu"`).
//!
//! Method: `q = (ONE - p) * HALF` (the upper tail; exact for `p >= 1/2`);
//! `coverage_factor = -normal_quantile(q)` for `nu = +inf`, else `-student_t_quantile(q, nu)`
//! (the quantile of the small tail is accurate; `quantile((1 + p) / 2)` is not, because
//! `(1 + p) / 2` rounds). `expanded_uncertainty = coverage_factor(p, nu) * u_c`.
//! `coverage_probability(k, nu) = 1 - 2 F(-k)` with `F` the normal or t distribution function
//! (`ONE - TWO * F(-k)`). The errors of the called functions pass through unchanged, except
//! that their argument names are this function's names (`"p"` and `"nu"`).
