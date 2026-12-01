# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 from the first commit).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, and the traits
  `Scalar` and `Model` for measurement models.
- `combine`: the combined standard uncertainty of first order for uncorrelated inputs, a correlation
  matrix and a covariance matrix. Unit tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 18 functions; fixtures for all 21 functions with an mpmath oracle,
  an independent route (exact fractions, quadrature, numerical derivatives) and values of numpy and scipy;
  fixture, spec and lint checks in the gate.
