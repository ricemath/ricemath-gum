# Methods of src/welch.rs

Each function checks its inputs first and then does the steps below. `T` is `f32` or `f64`.

## effective_degrees_of_freedom

Calculates the effective degrees of freedom `nu_eff` of the combined standard uncertainty of independent inputs.
Equation: `nu_eff = (sum_i t_i^2)^2 / sum_i (t_i^4 / nu_i)` with `t_i = |c_i| u_i`. `c_i` is the sensitivity (output
unit per input unit), `u_i` the standard uncertainty in the input unit, `nu_i` the dimensionless degrees of freedom
(`> 0` or `+inf`). A term with `nu_i = +inf` adds 0 to the denominator.
Steps of the code:
1. Check `c` is not empty and finite, `u` has the length of `c` and is finite and `>= 0`, `nu` has that length and
   each value is `> 0` (`+inf` allowed; NaN and negative values are rejected).
2. `m = max_i t_i`. `m` above the largest value of the type, or `m = 0`: `NoValue`.
3. For each `i` in order: `w = t_i / m`, `q = w * w`, `s = s + q`; when `nu_i` is finite, `d = d + (q * q) / nu_i`.
4. `d = 0` (every `nu_i` infinite): `+inf`. Otherwise `(s * s) / d`; an overflow gives `NoValue`.
The scaled form equals the equation above because the factor `m^4` cancels in the ratio. It avoids overflow of
`t_i^4`. Errors: `InvalidInput` (names `c`, `u`, `nu`), `NoValue`.

Source: JCGM 100:2008, G.4.1, eq. (G.2b), p. 73 (read directly). JCGM 100 was read directly. The Welch and Satterthwaite papers remain unread; their individual references retain missing locators. Equivalent scaled form of eq. (G.2b): dividing each |c_i| u_i by its maximum cancels the fourth power of that maximum from numerator and denominator.

## type_b_degrees_of_freedom

Calculates `nu = 1 / (2 r^2)` for the relative uncertainty `r = Delta u / u` of a standard uncertainty `u` (`r` is
dimensionless). Steps: check `r` is finite and `>= 0` (else `InvalidInput`, name `relative_uncertainty`); `r = 0`
gives `+inf` (an exactly known `u`); otherwise `1 / (2 * (r * r))`; a result above the largest value of the type
gives `NoValue`.

Source: JCGM 100:2008, G.4.2, eq. (G.3), p. 74; G.4.3, p. 74 (read directly). Equation (G.3) is an approximate assignment based on the judged relative uncertainty of the standard uncertainty, not an exact statistical identity. The code evaluates 1/(2 r^2) directly, with infinity at r = 0. Equation (G.3) presents the relation as an approximation; G.4.3 gives the infinite-degrees-of-freedom limit.

## type_b_rectangular

Calculates `u = a / sqrt(3)` for the half-width `a >= 0` (the unit of the quantity). Derivation: the uniform density
on `[-a, a]` is `1/(2a)`, so `Var(X) = (1/(2a)) * integral from -a to a of x^2 dx = a^2/3` and `u = sqrt(Var(X))`.
Steps: check `a` finite and `>= 0` (`InvalidInput`, name `half_width`); `a / sqrt(3)`. `a = 0` gives 0.

Source: JCGM 100:2008, 4.3.7, eq. (7), p. 13 (read directly). The variance is derived in the method section from the density; the work is not needed for the result.

## type_b_triangular

Calculates `u = a / sqrt(6)` for the symmetric triangular density on `[-a, a]`. Derivation: the density is
`(a - |x|)/a^2`, so `Var(X) = 2 * integral from 0 to a of x^2 (a - x)/a^2 dx`. Here
`integral from 0 to a of x^2 (a - x) dx = a^4/3 - a^4/4 = a^4/12`, giving `Var(X) = 2 a^4 / (12 a^2) = a^2/6`. Steps: check
`half_width`; `a / sqrt(6)`. Error: `InvalidInput`.

Source: JCGM 100:2008, 4.3.9, eq. (9b), p. 14 (read directly). The variance is derived in the method section from the density; the work is not needed for the result.

## type_b_arcsine

Calculates `u = a / sqrt(2)` for the arcsine density `1/(pi sqrt(a^2 - x^2))` on `(-a, a)`. Derivation: with
`x = a sin(theta)`, `theta` uniform on `(-pi/2, pi/2)`, `Var(X) = a^2 * mean of sin^2(theta) = a^2/2`. Steps: check
`half_width`; `a / sqrt(2)`. Error: `InvalidInput`.

Source: JCGM 100:2008, H.1.3.4, unnumbered equation for u(Delta), p. 82 (read directly). H.1.3.4 gives a numerical amplitude divided by sqrt(2); the code applies that relation to any nonnegative half-width. The general variance is derived in the method section.

## type_b_trapezoidal

Calculates `u = a sqrt((1 + beta^2)/6)` for the symmetric trapezoidal density with half-base `a` and half-top
`beta a`, `beta` dimensionless in `[0, 1]`. Derivation: the trapezoid is the sum of two independent uniform variables
with half-widths `a (1 + beta)/2` and `a (1 - beta)/2`. Variances add: `(a^2/12) ((1 + beta)^2 + (1 - beta)^2) =
a^2 (1 + beta^2)/6`. Checks: `beta = 0` gives `a^2/6` (triangular), `beta = 1` gives `a^2/3` (rectangular).
Steps: check `half_width`, then `beta` finite in `[0, 1]`; `a * sqrt((1 + beta*beta)/6)`. Errors: `InvalidInput`
(names `half_width`, `beta`).

Source: JCGM 100:2008, 4.3.9, eq. (9a) and note 2, p. 14 (read directly). The variance is derived in the method section from the density; the work is not needed for the result.

## type_b_curvilinear_trapezoidal

Calculates `u = a sqrt(1/3 + (d/a)^2/9)` for a rectangular density whose half-width `A` is uniform on
`[a - d, a + d]`, `0 <= d <= a`. Derivation: given `A`, `Var(X | A) = A^2/3`. `E[A^2] = a^2 + d^2/3` for `A` uniform on
`[a - d, a + d]`. So `Var(X) = a^2/3 + d^2/9`. Steps: check `half_width`, then `d` finite in `[0, a]`; `a = 0` gives 0;
otherwise `r = d/a` and `a * sqrt(1/3 + r*r/9)`. The scaled form avoids squaring large or tiny widths.
Errors: `InvalidInput` (names `half_width`, `d`).

JCGM 100 does not provide the variance a^2/3 + d^2/9 for a uniformly uncertain rectangular half-width. The fixed trapezoid and its convolution in 4.3.9, p. 14 are a different model. The required mixture variance is derived in the method section.

For positive subnormal input degrees of freedom, reciprocal denominator terms can
overflow although the effective degrees of freedom remain representable. In that
case only, multiply every denominator term by the smallest finite input degree
of freedom and restore that factor after division. For a single nonzero term,
this returns its input degree of freedom, including the smallest subnormal.
Ordinary finite-denominator evaluation retains its existing operation order.
