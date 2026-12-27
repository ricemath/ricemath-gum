# Methods of src/normal.rs

Each function checks its inputs first and then does the steps below. `T` is `f32` or `f64`.

## normal_cdf

Calculates `Phi(z) = erfc(-z / sqrt(2)) / 2` for any real `z` (both infinities give 0 and 1). Derivation: with
`Phi(z) = (1 + erf(z/sqrt(2)))/2` and `erfc(-x) = 1 + erf(x)`. The complementary error function keeps the lower tail
accurate. Error: `InvalidInput` for NaN.

JCGM 100 does not provide the erfc formula used by normal_cdf. C.2.14, p. 42 defines the normal density, not this numerical evaluation. The method section derives the erfc form.

## normal_quantile

Calculates the root `x` of `Phi(x) = p` for `p` in `(0, 1)`; `p = 1/2` gives 0. Steps: work in the smaller tail `q = min(p, 1-p)`;
Newton iteration on `f(x) = ln Phi(x) - ln q`, with `f'(x) = phi(x)/Phi(x)`; keep a bracket and bisect when a Newton step
leaves it. Errors: `InvalidInput` for `p`; `NoConvergence`.

JCGM 100 does not provide the bracketed log-CDF Newton algorithm used by normal_quantile. G.3.4, p. 73 discusses quantiles, not this algorithm. The implementation is described in the method section.
