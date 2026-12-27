# Methods of src/combine.rs

Each function checks its inputs first and then does the steps below. `T` is `f32` or `f64`.

## combined_standard_uncertainty

Calculates the combined standard uncertainty of independent inputs: `u_c = sqrt(sum_i (c_i u_i)^2)`.
`c_i` is the sensitivity coefficient (output unit per input unit), `u_i >= 0` the standard uncertainty
(input unit); `u_c` has the unit of the output. Steps: check `c` (not empty, finite) and `u` (same length,
finite, at least 0); `m = max_i |c_i| u_i`; `u_c = 0` when `m = 0`; else `u_c = m sqrt(sum_i (|c_i| u_i / m)^2)`,
summed in the order of `i`. Errors: `InvalidInput` (names `c`, `u`); `NoValue` when a term or the result
exceeds the largest finite value. Source: the law of propagation of first order of JCGM 100:2008; the locator was not read.

Source: JCGM 100:2008, 5.1.2, eq. (10), p. 19 (read directly). Equivalent numerical form: the code divides |c_i| u_i by the largest term before squaring, then restores the scale; eq. (10) writes unscaled squares.

## combined_standard_uncertainty_correlated

Calculates `u_c^2 = sum_i sum_j c_i c_j u_i u_j r_ij` with the correlation matrix `r` (row-major, `n x n`,
symmetric bit for bit, diagonal 1, entries in `[-1, 1]`). Steps: `t_i = c_i u_i`, `m = max |t_i|`, `u_c = 0`
when `m = 0`; `w_i = t_i / m`; `s` is the sum of `g_ij = (w_i w_j) r_ij` over `j >= i`, doubled for `j > i`, in
the order of `i`, then `j`; a negative `s` follows design point G6 of PLAN.md (rounding up to
`n^2 EPSILON sum |g_ij|` gives 0, larger gives `NoValue`); `u_c = m sqrt(s)`. Errors: as
`combined_standard_uncertainty`, and `InvalidInput` (name `r`) for a bad matrix.

Source: JCGM 100:2008, 5.2.2, eqs. (14)-(16), p. 21 (read directly). Equivalent scaled quadratic form of eq. (16). The code also clamps a negative variance within its floating-point rounding bound to zero; the document specifies no such numerical bound.

## combined_standard_uncertainty_covariance

Calculates `u_c^2 = sum_i sum_j c_i c_j v_ij` with the covariance matrix `v` (`v_ii = u(x_i)^2`, unit of
input i times unit of input j). Steps: `mc = max |c_i|`, `mv = max |v_ij|`, `u_c = 0` when one is 0; `s` is
the sum of `g_ij = ((c_i/mc)(c_j/mc))(v_ij/mv)` over `j >= i`, doubled for `j > i`; negative `s` as in
G6; `u_c = mc (sqrt(mv) sqrt(s))`. Errors: `InvalidInput` (names `c`, `v`: length, finite, symmetric, diagonal
at least 0); `NoValue` for a negative variance or an overflow.

Source: JCGM 100:2008, 5.2.2, eq. (13), p. 21 (read directly). Equivalent scaled quadratic form of eq. (13), using separate coefficient and covariance scales. The code also clamps a negative variance within its floating-point rounding bound to zero; the document specifies no such numerical bound.

## output_covariance

Calculates `out = c v c^T` for `m` outputs of `n` inputs: `c` is `m x n`, `v` is the `n x n` covariance of the
inputs, `out` is the `m x m` covariance of the outputs, all row-major. Steps: check `m`, `c` (rectangular,
finite), `v` and the length of `out`, in this order; scaled nested sums; diagonals follow G6; the output is
symmetric bit for bit. Errors: `InvalidInput`; `NoValue` for a negative variance beyond rounding or a
result that is not finite. Source: JCGM 102:2011; the locator was not read.

## output_correlation

Calculates the correlation `r_ij = u_ij / (u_i u_j)` of the outputs from their covariance matrix `u_y`
(`m x m`, symmetric, positive diagonal). The code divides by the larger standard uncertainty first and
sets the diagonal to exactly 1; the result is symmetric bit for bit. Errors: `InvalidInput` (zero `m`,
wrong size, not finite, not symmetric, wrong `out`); `NoValue` for a diagonal that is not positive or a
correlation that is not finite. The result is the definition of the correlation coefficient.
