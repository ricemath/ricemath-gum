# Methods of src/coverage.rs

Each function checks its inputs first and then does the steps below. `T` is `f32` or `f64`.

## coverage_factor_arcsine

Calculates `k = sqrt(2) sin(pi p / 2)` for a symmetric arcsine output of central probability `p` in `(0, 1)`.
Derivation: the arcsine density on `[-a, a]` is `1/(pi sqrt(a^2 - x^2))`, so `P(|X| <= x) = (2/pi) asin(x/a)` and
the variance is `a^2/2`, `u = a/sqrt(2)`. Setting the probability to `p` gives `x = a sin(pi p / 2)` and
`k = x/u = sqrt(2) sin(pi p / 2)`. Error: `InvalidInput` named `p`.

JCGM 100 does not provide the central arcsine coverage-factor formula sqrt(2) sin(pi p/2). H.1.3.4, p. 82 gives only an arcsine standard-uncertainty example. The coverage formula is derived in the method section.

## coverage_factor

Calculates the coverage factor `k = -F_nu^-1((1 - p)/2)` for the central probability `p` in `(0, 1)` and `nu > 0`
(`+inf`: normal). Derivation: the central interval `|T| <= k` holds with probability `F(k) - F(-k) = 1 - 2 F(-k) = p`, so
`F(-k) = (1 - p)/2`. The quantile is `student_t_quantile` or `normal_quantile`. Errors: `InvalidInput`, `NoConvergence`.

Source: JCGM 100:2008, G.3.2, eqs. (G.1a)-(G.1d), p. 72; G.3.4 and note, p. 73 (read directly). The code obtains the central factor from the lower-tail quantile by symmetry. It computes quantiles rather than using the tabulated values discussed in G.3.4; infinite degrees of freedom select the normal limit.

## expanded_uncertainty

Calculates `U = coverage_factor(p, nu) * u_c` with `u_c >= 0` finite, in the output unit; `U` has the same unit. This is
the definition of the expanded uncertainty. Errors as `coverage_factor`, and `NoValue` on overflow.

Source: JCGM 100:2008, 6.2.1, eq. (18), p. 23; G.3.2, eq. (G.1d), p. 72 (read directly). The product U = k u_c agrees with eq. (18). The code chooses k through computed quantiles from probability and degrees of freedom rather than taking k as a separate argument.

## coverage_probability

Calculates the central coverage probability `p(k) = 1 - 2 F_nu(-k)` for `k >= 0` and `nu > 0` (`+inf`: normal).
Derivation: `P(|T| <= k) = F(k) - F(-k)` and `F(k) = 1 - F(-k)`. `k = +inf` gives 1, `k = 0` gives 0. It is the
inverse of `coverage_factor`. Error: `InvalidInput` (`k` negative or NaN, bad `nu`).

Source: JCGM 100:2008, G.3.2, eq. (G.1a), p. 72; G.3.4 note, p. 73 (read directly). Equivalent evaluation of the symmetric central probability as 1 - 2 F(-k), using computed CDFs instead of a table.
