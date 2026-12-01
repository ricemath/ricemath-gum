//! The t distribution (Student): the distribution function and the quantile, for any finite
//! number of degrees of freedom `nu > 0` (not only integers).
//!
//! Status: planned. Row `STUDENT-T-DISTRIBUTION` writes this module and its test file
//! `tests/student_t.rs`, and sets `status: implemented` in `spec/student_t.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn student_t_cdf<T: Float>(t: T, nu: T) -> Result<T, Error>
//! pub fn student_t_quantile<T: Float>(p: T, nu: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`; arguments `(t, nu)` and
//! `(p, nu)`; variant `-` or a case name. `nu` runs from 0.5 to `1e7`, `t` from `-1e8` to
//! `1e3`, `p` from `1e-10` to `0.9999`.
//!
//! Inputs: `t` not NaN (name `"t"`; `-inf` gives 0, `+inf` gives 1); `p` finite in `(0, 1)`
//! (`"p"`); `nu` finite and greater than 0 (`"nu"`; an infinite `nu` is the normal
//! distribution, which `crate::coverage` handles, so it is an error here).
//!
//! Method of the distribution function (write each private helper in this module):
//!
//! 1. `t = 0`: 1/2. For `t != 0` the lower tail of `|t|` is `F(-|t|) = I_x(a, 1/2) / 2` with
//!    `a = nu / 2` and `x = nu / (nu + t^2)`; `F(t) = 1 - F(-t)` for `t > 0`.
//! 2. The regularized incomplete beta `I_x(a, b)`: when `x < (a + 1) / (a + b + 2)` use the
//!    continued fraction of `I_x(a, b)` directly, else `1 - I_(1-x)(b, a)` with
//!    `1 - x = t^2 / (nu + t^2)` computed directly (not as `1 - x`). The continued fraction
//!    (the usual one of the incomplete beta, evaluated by the modified Lentz method, at most
//!    1000 terms, stop when a factor is within `EPSILON` of 1; `Error::NoConvergence` after
//!    that) is multiplied by `exp(a ln x + b ln(1 - x) - ln B(a, b)) / a`. Write `ln x` and
//!    `ln(1 - x)` with `ln_1p` where the argument is near 1: `ln x = -ln_1p(t^2 / nu)` and
//!    `ln(1 - x) = -ln_1p(nu / t^2)`.
//! 3. `ln B(a, 1/2) = ln_gamma(a) + ln_gamma(1/2) - ln_gamma(a + 1/2)` cancels for a large
//!    `a`. For `a >= 16` use `ln B(a, 1/2) = ln(sqrt(pi)) - (ln(a) / 2 + L(a))` with the
//!    asymptotic series below, summed from the smallest term. These six terms were checked
//!    against mpmath at 60 digits in the seed session: the rest is below `1e-16` of `L` for
//!    `a >= 16`. For `a < 16` use `ln_gamma`. The fixture rows at `nu = 1e3, 1e5, 1e7` fail
//!    without the series.
//!
//! ```text
//! L(a) = ln(Gamma(a + 1/2) / Gamma(a)) - ln(a) / 2
//!      = -1/(8 a) + 1/(192 a^3) - 1/(640 a^5) + 17/(14336 a^7) - 31/(18432 a^9)
//!        + 691/(180224 a^11)
//! ```
//!
//! Method of the quantile: `p = 1/2` gives 0. Work in the smaller tail `q = min(p, 1 - p)`:
//! find `t < 0` with `F(t) = q`, return `t` or `-t`. Bracket: start at `t = -1` and multiply
//! by 4 until `F(t) <= q` (a bracket end above the largest value of the type gives
//! `Error::NoValue`: the quantile overflows, for example `nu = 0.5`, `p = 1e-10` in f32). Then
//! safeguarded Newton steps on `ln F(t) - ln q` (derivative `f(t) / F(t)`, `f` the density
//! `exp(-ln B(a, 1/2) - ln(nu) / 2 - (nu + 1) / 2 ln_1p(t^2 / nu))`), a bisection step when a
//! Newton step leaves the bracket; stop when a step is at most `4 EPSILON |t|`; at most 200
//! steps (`Error::NoConvergence`).
//!
//! Tolerances (fixture header): `256 eps scale` with `scale = |F| + |t f(t)| + |nu dF/dnu|`
//! for the distribution function and `|t| + p / f(t) + |nu dt/dnu|` for the quantile (the
//! rounding of the arguments).
