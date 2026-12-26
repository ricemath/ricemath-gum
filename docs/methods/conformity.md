# Methods of src/conformity.rs

Each function checks its inputs first and then does the steps below. `T` is `f32` or `f64`.

## conformity_probability

Calculates the probability that the true value is inside the tolerance interval `[lower, upper]`.
Starting equation: the value of the measurand is `y + u T`, with `T` Student t distributed with `nu`
degrees of freedom (normal for `nu = +inf`), `F` its distribution function. Then
`P = P(lower <= y + u T <= upper) = F((upper - y)/u) - F((lower - y)/u)`. `y`, `lower`, `upper`, `u` have one unit;
`u` is a standard uncertainty, `nu > 0` or `+inf`; `lower` may be `-inf` and `upper` `+inf`. The code takes the
difference in the tail that is nearer to the interval (with `F(-x) = 1 - F(x)`), so that a small probability keeps
its relative accuracy. Errors: `InvalidInput` (bad argument names), `NoValue`. JCGM 106:2012 was not read (see-also).

## nonconformance_probability

Calculates `1 - P`, the probability that the true value is outside the tolerance. From the derivation of
`conformity_probability` and `1 - F(x) = F(-x)`: `1 - P = F((lower - y)/u) + F(-(upper - y)/u)`. The code adds
the two tails and never subtracts from 1, so small values keep their relative accuracy. Arguments and errors
as `conformity_probability`.

## acceptance_limits

Calculates the interval `(A_L, A_U)` of measured values `y` whose conformity probability is at least `min_probability`
(normal distribution, standard uncertainty `u`, `min_probability` in `(0, 1)`). One-sided upper tolerance:
`P = Phi((upper - y)/u) >= p` gives `y <= upper - z u`, `z = normal_quantile(p)`, so `A_U = upper - z u`; one-sided lower:
`A_L = lower + z u`. Two-sided: `P(y)` rises to its maximum at the midpoint and falls on both sides, so the end above the
midpoint is found by bisection on `P(y) = p`, and the other end is its mirror image about the midpoint. A `min_probability`
below 0.5 gives limits beyond the tolerance. Errors: `InvalidInput`, `NoValue`, `NoConvergence`.

## guard_band_simple

Calculates the guard band width `w = multiplier * expanded_uncertainty` (one multiplication in `T`).
`expanded_uncertainty` is finite and at least 0, `multiplier` is finite and has no unit; a negative multiplier gives a
relaxed acceptance. This is a definition of the width.

## acceptance_limits_guarded

Calculates the acceptance limits `(lower + w, upper - w)` for a guard band `w` (one addition for each limit; an
infinite limit stays infinite). `w` is finite, in the unit of the measurand; a negative `w` widens the interval. This is
the definition of a guarded acceptance interval. Errors: `InvalidInput`; `NoValue` when the limits cross.

## decision

Decides accept or reject for a measured value `y` by a rule, and gives the conformity probability (normal distribution,
as `conformity_probability`). `SimpleAcceptance`: accept when `lower <= y <= upper`; `GuardBand(w)`: accept when
`lower + w <= y <= upper - w`; `MinProbability(p)`: accept when the probability is at least `p` (`p` in `(0, 1)`).
These are the definitions of the three rules. Errors as `conformity_probability`, and `InvalidInput` for `p`.

## measurement_capability_index

Calculates `(upper - lower) / (4 u)` with finite limits and a standard uncertainty `u` in the same unit; two operations
in `T`; no unit. This is a definition in common use; no source was read for it.

## test_uncertainty_ratio

Calculates `(upper - lower) / (2 U)` with an expanded uncertainty `U` in the unit of the limits; two operations in `T`;
no unit. This is a definition in common use; no source was read for it.
