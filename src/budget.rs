//! The complete uncertainty budget of a measurement model by the GUM: the estimate, the
//! sensitivity coefficients, the combined standard uncertainty (uncorrelated or correlated
//! inputs), the effective degrees of freedom, the coverage factor and the expanded
//! uncertainty.
//!
//! Status: planned. Row `UNCERTAINTY-BUDGET` writes this module and its test file
//! `tests/budget.rs`, and sets `status: implemented` in `spec/budget.yaml`. Nothing else is in
//! this file yet. It calls `crate::dual`, `crate::combine`, `crate::welch` and
//! `crate::coverage` (rows `DUAL-SENSITIVITY`, `WELCH-SATTERTHWAITE`, `COVERAGE-FACTOR`).
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct Budget<T> { pub y: T, pub combined_standard_uncertainty: T,
//!     pub effective_degrees_of_freedom: T, pub coverage_factor: T, pub expanded_uncertainty: T }
//! pub fn uncertainty_budget<T: Float, M: Model<T>>(model: &M, x: &[T], u: &[T], nu: &[T], r: Option<&[T]>, p: T, work: &mut [Dual<T>], c: &mut [T]) -> Result<Budget<T>, Error>
//! ```
//!
//! Method, in this order: (1) `y` and `c` by `crate::dual::sensitivity_coefficients(model, x,
//! work, c)`; (2) the checks of `u` (`"u"`), of `nu` (`"nu"`: length `n`, each value greater
//! than 0 or `+inf`, not NaN) and of `p` (`"p"`: finite in `(0, 1)`); (3) with `r = Some(..)`
//! and a finite value in `nu`: `Error::InvalidInput` with the name `"nu"` (the
//! Welch-Satterthwaite formula needs independent inputs; this crate gives no effective degrees
//! of freedom for correlated inputs); (4) `u_c` by `combined_standard_uncertainty(c, u)` or,
//! with `r`, `combined_standard_uncertainty_correlated(c, u, r)`; (5) `nu_eff` by
//! `effective_degrees_of_freedom(c, u, nu)`, and `+inf` when every value of `nu` is `+inf`
//! (also with `r`, and also when `u_c = 0`); (6) `k = coverage_factor(p, nu_eff)`; (7)
//! `U = k u_c`. The errors of the called functions pass through unchanged.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function
//! `uncertainty_budget`, variant `<model>/<indep|corr>/<field>` with the fields `y`, `uc`,
//! `nu_eff`, `k` and `U` and the models of `tests/common/models.rs`. Arguments: `x` (column
//! `n` values), `u` (n), `nu` (n), for `corr` then `r` (n * n), and last `p`. Tolerance
//! `256 eps scale`; the scale of each field is `|o| + sum |a d o / d a|` over every argument
//! (measured through the whole chain at 60 digits).
