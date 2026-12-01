//! The effective degrees of freedom of the combined standard uncertainty (the
//! Welch-Satterthwaite formula), and the degrees of freedom of a Type B evaluation from the
//! relative uncertainty of its standard uncertainty.
//!
//! Status: planned. Row `WELCH-SATTERTHWAITE` writes this module and its test file
//! `tests/welch.rs`, and sets `status: implemented` in `spec/welch.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn effective_degrees_of_freedom<T: Float>(c: &[T], u: &[T], nu: &[T]) -> Result<T, Error>
//! pub fn type_b_degrees_of_freedom<T: Float>(relative_uncertainty: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. Variant `-` or a case name; column `n` is the number of inputs; the arguments are
//! `c` (n values), then `u` (n values), then `nu` (the rest).
//!
//! `effective_degrees_of_freedom`: inputs, in this order: `c` not empty and finite (name
//! `"c"`), `u` of length `n`, finite and at least 0 (`"u"`), `nu` of length `n`, each value
//! greater than 0 or `+inf` (an exact input), not NaN (`"nu"`). Use the checks of
//! `crate::error` (`check_not_empty`, `check_all_finite`, `check_len`,
//! `check_all_non_negative`). Method (keep the operation order: the tolerance factors of the
//! fixture rows were measured for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! t_i = |c_i| u_i;  m = max_i t_i;  m == 0: Error::NoValue (the combined uncertainty is 0)
//! s = 0, d = 0;  for each i in order: w = t_i / m;  q = w * w;  s = s + q;
//!                                      if nu_i is finite: d = d + (q * q) / nu_i
//! d == 0: +inf (every contribution has infinite degrees of freedom)
//! else:   (s * s) / d, through crate::error::value (NoValue above the largest value)
//! ```
//!
//! The textbook form `u_c^4 / sum (c_i u_i)^4 / nu_i` overflows for a term near the fourth
//! root of the largest value of the type; the scaled form does not.
//!
//! `type_b_degrees_of_freedom(r)`: `nu = 1 / (2 r^2)` for the relative uncertainty
//! `r = Delta u / u` of a standard uncertainty `u`. `r` must be finite and at least 0 (name
//! `"relative_uncertainty"`); `r = 0` gives `+inf` (an exactly known `u`); a result above the
//! largest value of the type gives `Error::NoValue`. Method: `ONE / (TWO * (r * r))`.
