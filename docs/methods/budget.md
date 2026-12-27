# Methods of src/budget.rs

Each function checks its inputs first and then does the steps below. `T` is `f32` or `f64`.

## uncertainty_budget

Calculates the whole GUM budget in one call. Inputs: estimates `x`, standard uncertainties `u`, degrees of
freedom `nu` (positive or `+inf`), probability `p` in `(0, 1)`, optionally a row-major correlation matrix `r`
(then every `nu` must be `+inf`). Steps, in this order: `sensitivity_coefficients` (writes `c`, gives the
estimate `y`); `combined_standard_uncertainty` (or the correlated form when `r` is given); `effective_degrees_of_freedom`
(`+inf` for exact inputs); `coverage_factor(p, nu_eff)` (normal when all `nu` are `+inf`, also when
`u_c = 0`); `U = k u_c`. The factor is computed in f64 and rounded once to `T`. Errors: `InvalidInput`
(`x`, `work`, `c`, `u`, `nu`, `p`, `r`); `NoValue` (value not finite, negative variance, all
contributions zero with a finite `nu`); `NoConvergence` (the quantile iteration).

Source: JCGM 100:2008, G.6.4, steps 1-4, p. 76; 6.2.1, eq. (18), p. 23 (read directly). G.6.4 obtains a t-factor from Table G.2 with interpolation or integer truncation. The code evaluates the quantile at the supplied real degrees of freedom, uses dual-number sensitivities, and permits correlated inputs only with infinite degrees of freedom. Its underlying propagation and expanded-uncertainty formulas agree.

## uncertainty_contributions

Writes the contribution `out[i] = |c[i]| u[i]` of each independent input and returns the combined
standard uncertainty `sqrt(sum out[i]^2)` of `combined_standard_uncertainty`. The contribution is the
definition of the term of input i in the law of propagation. Errors: `InvalidInput` (empty or not finite
`c`, bad `u`, then wrong `out` length); `NoValue` (a term or the result not finite).

Source: JCGM 100:2008, 5.1.3, eqs. (11a)-(11b), p. 19; Table H.1, p. 82 (read directly). Equation (11b) defines signed c_i u(x_i); the code returns magnitudes |c_i| u_i, as in Table H.1. Their squared variance contributions agree.

## contribution_shares

Writes the share of each input in the variance. With `a_i = |c_i| u_i` and `m = max a_i`, the combined
variance is `u_c^2 = sum a_j^2` (law of propagation, independent inputs); the share of input i is
`a_i^2 / sum a_j^2`. Dividing numerator and denominator by `m^2` gives `(a_i/m)^2 / sum (a_j/m)^2`, which
the code forms so that no square overflows. The shares add to 1. Returns the combined standard uncertainty.
Errors: as `uncertainty_contributions`, and `NoValue` when the combined uncertainty is 0.

Source: JCGM 100:2008, 5.1.3, eq. (11a), p. 19 (read directly). The document supplies the variance components in eq. (11a), not the normalized shares. The division by their sum is derived in the method section. The code normalizes the eq. (11a) squared components and divides out the largest magnitude before squaring. This is a derived ratio, not an additional formula stated in the document.

## relative_uncertainty_power_model

Calculates the relative combined uncertainty of `Y = k prod X_i^p_i` for independent inputs.
Derivation: `dY/dX_i = p_i Y / X_i`, so with the law of propagation `u_c^2 = sum (dY/dX_i)^2 u_i^2` and
division by `Y^2`: `(u_c/Y)^2 = sum (p_i u_i / x_i)^2`. The constant `k` cancels. The code scales the terms
before squaring; the result is 0 when all terms are 0. Errors: `InvalidInput` (empty or not finite `p`, wrong
length, not finite or zero `x`, bad `u`); `NoValue` (a term or the result not finite).

Source: JCGM 100:2008, 5.1.6, eq. (12), p. 20 (read directly). Equivalent square root of eq. (12), with absolute values and a largest-term scale to avoid squaring large terms.
