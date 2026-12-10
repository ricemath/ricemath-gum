# Changelog

All notable changes to this module are in this file. The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Each release is the git tag `go/v<version>`, for example `go/v0.1.1`.

## [0.1.1]

First Go release. It holds all 43 functions of the Rust crate, as listed in the API table of [docs/go.md](https://github.com/ricemath/ricemath-gum/blob/HEAD/docs/go.md):

- GUM propagation: combined standard uncertainty (uncorrelated, correlated, covariance), output covariance and correlation, sensitivity coefficients, mixed derivatives, second-order uncertainty.
- Distributions and coverage: normal, Student t, trapezoidal, arcsine, coverage regions.
- Type A and Type B evaluation, effective degrees of freedom.
- Sampling and Monte Carlo: fixed, correlated and adaptive runs, summary and validation.
- Uncertainty budget and contribution shares.
