# Methods of src/comparison.rs

Every function here checks its inputs first (finite values, uncertainties at least 0, lists of
equal length, at least two values) and then does the steps below. `T` is `f32` or `f64`.

## en_number

Calculates the En number of a result `x` against a reference `x_ref`.
`En = (x - x_ref) / sqrt(U_x^2 + U_ref^2)`. `x`, `x_ref`, `U_x`, `U_ref` have one unit; `En` has none.
Steps: check the four arguments, form the root of the sum of the squares, divide. Errors:
`InvalidInput` for a value that is not finite or an uncertainty below 0; `NoValue` when both
uncertainties are 0 or the result overflows. Source: Eurachem 2021, 7.2.4 a) to d). Both expanded
uncertainties need the same coverage factor; the code does not check this and the caller must.

## zeta_score

`zeta = (x - x_ref) / sqrt(u_x^2 + u_ref^2)` with standard uncertainties. Same steps and errors as
`en_number`. Source: Eurachem 2021, 7.2.4 a) to d).

## z_score

`z = (x - assigned) / sigma_pt`. `sigma_pt` must be finite and greater than 0. `NoValue` when the
result overflows. Source: Eurachem 2021, 7.2.4 a) to d).

## z_prime_score

`z' = (x - assigned) / sqrt(sigma_pt^2 + u_assigned^2)`. `sigma_pt` greater than 0, `u_assigned`
at least 0. Source: Eurachem 2021, 7.2.4 a) to d).

## score_class

Closed. The function returns the withdrawn error and does nothing else (docs/WITHDRAWN.md).

## degree_of_equivalence

`d = x - x_ref`; `u_d^2 = u_x^2 + u_ref^2 - 2 cov(x, x_ref)`; `U_d = 2 u_d` (the fixed factor 2).
The covariance term is the one of the law of propagation for two inputs with the sensitivity
coefficients +1 and -1 (JCGM 100:2008, eq. 13). Steps: check, form `u_d^2`, return `NoValue` when it
is below 0, take the root, return `(d, u_d, 2 u_d)`. Source: Bich et al. 2002, eq. 3 and 4.

Source: JCGM 100:2008, 5.2.2, eq. (13), p. 21 (read directly). Coefficients +1 and -1 give the same difference variance. The additional expanded uncertainty uses a fixed coverage factor 2; eq. (13) does not specify that choice.

## pairwise_degree_of_equivalence

The degree of equivalence of two results `i` and `j` with no covariance: it calls
`degree_of_equivalence` with `cov = 0`. Source: Bich et al. 2002, section 5, step 4(c)ii.

## degree_of_equivalence_to_weighted_mean

With `w_j = 1/u_j^2`, `x_ref = sum w_j x_j / sum w_j`, `u_ref^2 = 1/sum w_j`: `d = x_i - x_ref`.
Because `x_ref` contains `x_i` with the weight `w_i u_ref^2`, `cov(x_i, x_ref) = u_ref^2`, and
`u_d^2 = u_i^2 + u_ref^2 - 2 u_ref^2 = u_i^2 - u_ref^2`. The code uses this form. Steps: check the
lists and `i < n`, form the weighted mean and `sum w_j`, form `u_i^2 - 1/sum w_j`, `NoValue` when it
is NaN or below 0, return `(d, u_d, 2 u_d)`. Source: Bich et al. 2002, eq. 1 to 5, Appendix C.

## consistency_chi_square

`chi2 = sum w_j (x_j - x_ref)^2` with `w_j = 1/u_j^2` and `x_ref` the weighted mean; `dof = n - 1`;
`p` is the upper tail of the chi-square distribution at `chi2`. Source of the statistic: Bich et al.
2002, section 5, step 3. The code computes `p` by finite sums for whole `dof`; the sums are derived here.

Derivation. Let `h = chi2/2` and `Q(a) = Gamma(a, h)/Gamma(a)` with `Gamma(a, h) = integral from h to
infinity of t^(a-1) e^(-t) dt`. The tail is `Q(dof/2)`. Integration by parts gives
`Gamma(a+1, h) = a Gamma(a, h) + h^a e^(-h)`, so `Q(a+1) = Q(a) + h^a e^(-h) / Gamma(a+1)`.
Start values: `Q(1) = e^(-h)` and `Q(1/2) = erfc(sqrt(h))`. For even `dof = 2m`:
`Q(m) = e^(-h) sum_{j=0}^{m-1} h^j/j!`. For odd `dof = 2m+1`:
`Q(m+1/2) = erfc(sqrt(h)) + e^(-h) sum_{j=1}^{m} h^(j-1/2)/Gamma(j+1/2)`.
Steps: `p = 1` when `chi2 <= 0`; each term is `exp(-h + s ln h - ln Gamma(s+1))`; the result is capped at 1.
The cost grows with `n`. Errors: `InvalidInput` for the lists, `NoValue` on overflow.

## consensus_dersimonian_laird

Random-effects model `x_j = mu + lambda_j + e_j`, `var(lambda_j) = tau^2`, `var(e_j) = u_j^2`.
`S1 = sum w_j`, `S2 = sum w_j^2`, `Q = sum w_j (x_j - x_ref)^2`,
`tau2 = max(0, (Q - (n - 1)) / (S1 - S2/S1))`; then `w*_j = 1/(u_j^2 + tau2)`,
`mean = sum w*_j x_j / sum w*_j`, `u_mean^2 = 1 / sum w*_j`. Returns `(mean, u_mean, tau2)`.
Sources: Huang et al., arXiv:2109.12526, eq. 1 and 2, p. 9; the uncertainty: Paule and Mandel 1982,
section 6, p. 381. DerSimonian and Laird 1986 was not read (see-also). `u_mean` does not contain the
uncertainty of `tau2`; it is too small for fewer than about 6 values. Errors: `InvalidInput`,
`NoValue` on overflow.

## consensus_mandel_paule

`tau2` is the root `>= 0` of `F(tau2) = sum (x_j - m)^2/(u_j^2 + tau2) - (n - 1)`, where `m` is the
weighted mean for the weights `1/(u_j^2 + tau2)`; `tau2 = 0` when `F(0) <= 0`. Steps: test `F(0)`;
start the upper bound at (max - min)^2 of the values (1 when they are equal); double it until
`F <= 0` (at most `BRACKET_STEPS` times; `NoConvergence` if none); bisect (at most `BISECTION_STEPS`
times, stop when the middle equals a bound); return the mean and `u_mean` for the middle value.
Source: Paule and Mandel 1982, eq. 1, 3, 5, 6. The paper uses Newton steps; the code uses bisection.
