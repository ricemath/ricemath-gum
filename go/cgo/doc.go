// Package gumcgo calls Rust through the optional C library for float64 and float32
// (F32 suffix) propagation, distributions, coverage, sampling, and Monte Carlo.
// It uses gum types; pure Go gum is the default. Build with cgo and the static
// library target/release/libricemath_gum_capi.a. Monte Carlo supports 64 inputs;
// writable buffers must be disjoint from other arguments, as in the C API.
// Callbacks run synchronously; panics are recovered and re-raised after C returns.
// Model panics return NaN. Random panics return zero (the integer ABI has no NaN)
// and skip subsequent user calls until C returns.
//
// Only gum provides SensitivityCoefficients, MixedDerivatives, SecondOrderStandardUncertainty,
// UncertaintyBudget, OutputCovariance, OutputCorrelation, UncertaintyContributions, ContributionShares,
// RelativeUncertaintyPowerModel, TypeBRectangular, TypeBTriangular, TypeBArcsine, TypeBTrapezoidal,
// TypeBCurvilinearTrapezoidal, CoverageFactorTrapezoidal, CoverageProbabilityTrapezoidal, CoverageFactorArcsine,
// CoverageRegionProbability, CoverageRegionFactor, TypeAEvaluation, TypeACovarianceOfMeans, TypeACorrelation,
// NewGumValidation, McMultivariateSummary, McCoverageRegionFactor, and MonteCarloFixedCorrelated.
package gumcgo
