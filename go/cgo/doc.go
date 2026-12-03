// Package gumcgo calls Rust through the optional C library for float64 and
// float32 (F32 suffix) propagation, distributions, coverage, sampling, and Monte
// Carlo summaries. It uses the types of package gum; pure Go gum is the default.
// Build with cgo and target/release/libricemath_gum_capi.a available.
// Callbacks run synchronously; panics are recovered and re-raised after C returns.
// A model panic returns NaN to Rust. A random callback returns zero after panic
// (its integer ABI has no NaN); subsequent calls skip user code until C returns.
// The C boundary supports at most 64 Monte Carlo inputs.
//
// Only gum provides SensitivityCoefficients, MixedDerivatives,
// SecondOrderStandardUncertainty, UncertaintyBudget, OutputCovariance,
// OutputCorrelation, UncertaintyContributions, ContributionShares,
// RelativeUncertaintyPowerModel, TypeBRectangular, TypeBTriangular, TypeBArcsine,
// TypeBTrapezoidal, TypeBCurvilinearTrapezoidal, CoverageFactorTrapezoidal,
// CoverageProbabilityTrapezoidal, CoverageFactorArcsine, CoverageRegionProbability,
// CoverageRegionFactor, TypeAEvaluation, TypeACovarianceOfMeans,
// TypeACorrelation, NewGumValidation, McMultivariateSummary,
// McCoverageRegionFactor, and MonteCarloFixedCorrelated.
package gumcgo
