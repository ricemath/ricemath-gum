//go:build cgo && ricemath_capi

package gumcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_gum_capi.a -ldl -lpthread -lm
#include "ricemath_gum.h"
extern uint64_t goGumRandom(void *);
extern double goGumModel(double *, size_t, void *);
extern float goGumModelF32(float *, size_t, void *);
static inline rm_gum_random_fn random_callback(void) { return goGumRandom; }
static inline double model_bridge(const double *x, size_t n, void *ctx) { return goGumModel((double *)x,n,ctx); }
static inline rm_gum_model_fn model_callback(void) { return model_bridge; }
static inline float model_bridge_f32(const float *x, size_t n, void *ctx) { return goGumModelF32((float *)x,n,ctx); }
static inline rm_gum_model_fn_f32 model_callback_f32(void) { return model_bridge_f32; }
#define SCALAR(NAME, TYPE, SUFFIX) \
static inline int32_t NAME(int op, TYPE a, TYPE b, TYPE c, const TYPE *x, size_t xn, const TYPE *y, size_t yn, const TYPE *z, size_t zn, TYPE *out, rm_gum_error_detail *d) { \
 switch(op) { case 0: return rm_gum_normal_cdf##SUFFIX(a,out,d); \
 case 1: return rm_gum_normal_quantile##SUFFIX(a,out,d); \
 case 2: return rm_gum_type_b_degrees_of_freedom##SUFFIX(a,out,d); \
 case 3: return rm_gum_student_t_cdf##SUFFIX(a,b,out,d); \
 case 4: return rm_gum_student_t_quantile##SUFFIX(a,b,out,d); \
 case 5: return rm_gum_coverage_factor##SUFFIX(a,b,out,d); \
 case 6: return rm_gum_coverage_probability##SUFFIX(a,b,out,d); \
 case 7: return rm_gum_expanded_uncertainty##SUFFIX(a,b,c,out,d); \
 case 8: return rm_gum_combined_standard_uncertainty##SUFFIX(x,xn,y,yn,out,d); \
 case 9: return rm_gum_combined_standard_uncertainty_correlated##SUFFIX(x,xn,y,yn,z,zn,out,d); \
 case 10: return rm_gum_combined_standard_uncertainty_covariance##SUFFIX(x,xn,y,yn,out,d); \
 case 11: return rm_gum_effective_degrees_of_freedom##SUFFIX(x,xn,y,yn,z,zn,out,d); \
 default: return RM_GUM_UNKNOWN_ERROR; } }
SCALAR(scalar, double, )
SCALAR(scalarF32, float, _f32)
#undef SCALAR
static inline double uniform(uint64_t bits) { double out; rm_gum_error_detail d; rm_gum_uniform_open(bits,&out,&d); return out; }
static inline float uniformF32(uint64_t bits) { float out; rm_gum_error_detail d; rm_gum_uniform_open_f32(bits,&out,&d); return out; }
*/
import "C"

import (
	"fmt"
	"unsafe"

	gum "ricemath.com/gum"
)

func status(code C.int32_t, d *C.rm_gum_error_detail) error {
	reason := C.GoString(&d.reason[0])
	switch code & 255 {
	case C.RM_GUM_OK:
		return nil
	case C.RM_GUM_INVALID_INPUT:
		return &gum.InvalidInputError{Name: C.GoString(&d.field[0]), Reason: reason}
	case C.RM_GUM_NO_VALUE:
		return &gum.NoValueError{Reason: reason}
	case C.RM_GUM_NO_CONVERGENCE:
		return &gum.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("cgo status %s (%d): %s", C.GoString(C.rm_gum_error_kind_name(code)), int32(code), reason)
	}
}

// pointer supplies a nonnull pointer even for an empty C slice.
func pointer[T any](v []T) unsafe.Pointer {
	if len(v) == 0 {
		return unsafe.Pointer(new(T))
	}
	return unsafe.Pointer(&v[0])
}

func scalar[T gum.Float](f func(unsafe.Pointer, *C.rm_gum_error_detail) C.int32_t) (T, error) {
	var out T
	var d C.rm_gum_error_detail
	code := f(unsafe.Pointer(&out), &d)
	return out, status(code, &d)
}

func parameters[T gum.Float](d gum.Distribution[T]) (first, second, third T) {
	switch d.Kind {
	case gum.DistributionNormal:
		return d.Mean, d.StandardDeviation, 0
	case gum.DistributionStudentT:
		return d.Mean, d.Scale, d.DegreesOfFreedom
	case gum.DistributionRectangular, gum.DistributionArcsine:
		return d.Lower, d.Upper, 0
	case gum.DistributionTriangular:
		return d.Lower, d.Mode, d.Upper
	}
	return 0, 0, 0
}

// NormalCdf calls the Rust normal_cdf function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/normal/fn.normal_cdf.html
// Citation: Source: the normal distribution, as the statistics textbooks give it; locator: missing; read: none. The citations of the spec are in `spec/normal.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func NormalCdf(z float64) (float64, error) { return numeric(0, z, 0, 0) }

// NormalQuantile calls the Rust normal_quantile function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/normal/fn.normal_quantile.html
// Citation: Source: the normal distribution, as the statistics textbooks give it; locator: missing; read: none. The citations of the spec are in `spec/normal.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func NormalQuantile(p float64) (float64, error) { return numeric(1, p, 0, 0) }

// StudentTCdf calls the Rust student_t_cdf function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/student_t/fn.student_t_cdf.html
// Citation: Source: the t distribution and the regularized incomplete beta function, as the references give them; locator: missing; read: none. The citations of the spec are in `spec/student_t.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func StudentTCdf(t, nu float64) (float64, error) { return numeric(3, t, nu, 0) }

// StudentTQuantile calls the Rust student_t_quantile function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/student_t/fn.student_t_quantile.html
// Citation: Source: the t distribution and the regularized incomplete beta function, as the references give them; locator: missing; read: none. The citations of the spec are in `spec/student_t.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func StudentTQuantile(p, nu float64) (float64, error) { return numeric(4, p, nu, 0) }

// CoverageFactor calls the Rust coverage_factor function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_factor.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func CoverageFactor(p, nu float64) (float64, error) { return numeric(5, p, nu, 0) }

// ExpandedUncertainty calls the Rust expanded_uncertainty function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.expanded_uncertainty.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func ExpandedUncertainty(uC, p, nu float64) (float64, error) { return numeric(7, uC, p, nu) }

// CoverageProbability calls the Rust coverage_probability function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_probability.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func CoverageProbability(k, nu float64) (float64, error) { return numeric(6, k, nu, 0) }

// TypeBDegreesOfFreedom calls the Rust type_b_degrees_of_freedom function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.type_b_degrees_of_freedom.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/welch.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func TypeBDegreesOfFreedom(relativeUncertainty float64) (float64, error) {
	return numeric(2, relativeUncertainty, 0, 0)
}

// CombinedStandardUncertainty calls the Rust combined_standard_uncertainty function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/combine/fn.combined_standard_uncertainty.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/combine.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func CombinedStandardUncertainty(c, u []float64) (float64, error) {
	return numeric(8, float64(0), 0, 0, c, u)
}

// CombinedStandardUncertaintyCorrelated calls the Rust combined_standard_uncertainty_correlated function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/combine/fn.combined_standard_uncertainty_correlated.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/combine.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func CombinedStandardUncertaintyCorrelated(c, u, r []float64) (float64, error) {
	return numeric(9, float64(0), 0, 0, c, u, r)
}

// CombinedStandardUncertaintyCovariance calls the Rust combined_standard_uncertainty_covariance function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/combine/fn.combined_standard_uncertainty_covariance.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/combine.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func CombinedStandardUncertaintyCovariance(c, v []float64) (float64, error) {
	return numeric(10, float64(0), 0, 0, c, v)
}

// EffectiveDegreesOfFreedom calls the Rust effective_degrees_of_freedom function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.effective_degrees_of_freedom.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/welch.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func EffectiveDegreesOfFreedom(c, u, nu []float64) (float64, error) {
	return numeric(11, float64(0), 0, 0, c, u, nu)
}

// UniformOpen calls the Rust uniform_open function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/sampling/fn.uniform_open.html
// Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/sampling.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func UniformOpen(bits uint64) float64 { return float64(C.uniform(C.uint64_t(bits))) }

func distributions(inputs []gum.Distribution[float64]) []C.rm_gum_distribution {
	out := make([]C.rm_gum_distribution, len(inputs))
	for i, d := range inputs {
		a, b, c := parameters(d)
		out[i] = C.rm_gum_distribution{a: C.double(a), b: C.double(b), c: C.double(c), kind: C.int32_t(d.Kind)}
	}
	return out
}

func summary(s C.rm_gum_mc_summary_values) gum.McSummary[float64] {
	return gum.McSummary[float64]{Mean: float64(s.mean), StandardUncertainty: float64(s.standard_uncertainty), SymmetricLow: float64(s.symmetric_low), SymmetricHigh: float64(s.symmetric_high), ShortestLow: float64(s.shortest_low), ShortestHigh: float64(s.shortest_high)}
}

// NewMcSummary summarizes values through Rust, sorting them in place.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/summary/fn.mc_summary.html
// Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/summary.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func NewMcSummary(values []float64, p float64) (gum.McSummary[float64], error) {
	var out C.rm_gum_mc_summary_values
	var d C.rm_gum_error_detail
	code := C.rm_gum_mc_summary((*C.double)(pointer(values)), C.size_t(len(values)), C.double(p), &out, &d)
	return summary(out), status(code, &d)
}

// Sample draws one Rust sample using the caller's random source.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/sampling/fn.sample.html
// Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/sampling.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func Sample(distribution gum.Distribution[float64], rng gum.RandomSource) (float64, error) {
	ctx, finish := callback(rng, nil)
	defer finish()
	ds := distributions([]gum.Distribution[float64]{distribution})
	return scalar[float64](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_sample(&ds[0], C.random_callback(), ctx, (*C.double)(o), d)
	})
}

// MonteCarloFixed propagates independent inputs through Rust with caller-owned buffers.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/monte_carlo/fn.monte_carlo_fixed.html
// Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/monte_carlo.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func MonteCarloFixed(model gum.Model[gum.Plain[float64]], inputs []gum.Distribution[float64], rng gum.RandomSource, p float64, x, values []float64) (gum.McSummary[float64], error) {
	ctx, finish := callback(rng, model)
	defer finish()
	ds := distributions(inputs)
	var out C.rm_gum_mc_summary_values
	var d C.rm_gum_error_detail
	code := C.rm_gum_monte_carlo_fixed(C.model_callback(), ctx, (*C.rm_gum_distribution)(pointer(ds)), C.size_t(len(ds)), C.random_callback(), ctx, C.double(p), (*C.double)(pointer(x)), C.size_t(len(x)), (*C.double)(pointer(values)), C.size_t(len(values)), &out, &d)
	return summary(out), status(code, &d)
}

// MonteCarloAdaptive propagates independent inputs through Rust with caller-owned buffers.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/monte_carlo/fn.monte_carlo_adaptive.html
// Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/monte_carlo.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func MonteCarloAdaptive(model gum.Model[gum.Plain[float64]], inputs []gum.Distribution[float64], rng gum.RandomSource, p float64, significantDigits uint32, x, values []float64) (gum.McResult[float64], error) {
	ctx, finish := callback(rng, model)
	defer finish()
	ds := distributions(inputs)
	var out C.rm_gum_mc_result
	var d C.rm_gum_error_detail
	code := C.rm_gum_monte_carlo_adaptive(C.model_callback(), ctx, (*C.rm_gum_distribution)(pointer(ds)), C.size_t(len(ds)), C.random_callback(), ctx, C.double(p), C.uint32_t(significantDigits), (*C.double)(pointer(x)), C.size_t(len(x)), (*C.double)(pointer(values)), C.size_t(len(values)), &out, &d)
	return gum.McResult[float64]{Summary: summary(out.summary), Trials: int(out.trials), Batches: int(out.batches), NumericalTolerance: float64(out.numerical_tolerance)}, status(code, &d)
}

// NormalCdfF32 calls the Rust normal_cdf function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/normal/fn.normal_cdf.html
// Citation: Source: the normal distribution, as the statistics textbooks give it; locator: missing; read: none. The citations of the spec are in `spec/normal.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func NormalCdfF32(z float32) (float32, error) { return numeric(0, z, 0, 0) }

// NormalQuantileF32 calls the Rust normal_quantile function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/normal/fn.normal_quantile.html
// Citation: Source: the normal distribution, as the statistics textbooks give it; locator: missing; read: none. The citations of the spec are in `spec/normal.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func NormalQuantileF32(p float32) (float32, error) { return numeric(1, p, 0, 0) }

// StudentTCdfF32 calls the Rust student_t_cdf function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/student_t/fn.student_t_cdf.html
// Citation: Source: the t distribution and the regularized incomplete beta function, as the references give them; locator: missing; read: none. The citations of the spec are in `spec/student_t.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func StudentTCdfF32(t, nu float32) (float32, error) { return numeric(3, t, nu, 0) }

// StudentTQuantileF32 calls the Rust student_t_quantile function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/student_t/fn.student_t_quantile.html
// Citation: Source: the t distribution and the regularized incomplete beta function, as the references give them; locator: missing; read: none. The citations of the spec are in `spec/student_t.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func StudentTQuantileF32(p, nu float32) (float32, error) { return numeric(4, p, nu, 0) }

// CoverageFactorF32 calls the Rust coverage_factor function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_factor.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func CoverageFactorF32(p, nu float32) (float32, error) { return numeric(5, p, nu, 0) }

// ExpandedUncertaintyF32 calls the Rust expanded_uncertainty function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.expanded_uncertainty.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func ExpandedUncertaintyF32(uC, p, nu float32) (float32, error) { return numeric(7, uC, p, nu) }

// CoverageProbabilityF32 calls the Rust coverage_probability function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_probability.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func CoverageProbabilityF32(k, nu float32) (float32, error) { return numeric(6, k, nu, 0) }

// TypeBDegreesOfFreedomF32 calls the Rust type_b_degrees_of_freedom function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.type_b_degrees_of_freedom.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/welch.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func TypeBDegreesOfFreedomF32(relativeUncertainty float32) (float32, error) {
	return numeric(2, relativeUncertainty, 0, 0)
}

// CombinedStandardUncertaintyF32 calls the Rust combined_standard_uncertainty function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/combine/fn.combined_standard_uncertainty.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/combine.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func CombinedStandardUncertaintyF32(c, u []float32) (float32, error) {
	return numeric(8, float32(0), 0, 0, c, u)
}

// CombinedStandardUncertaintyCorrelatedF32 calls the Rust combined_standard_uncertainty_correlated function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/combine/fn.combined_standard_uncertainty_correlated.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/combine.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func CombinedStandardUncertaintyCorrelatedF32(c, u, r []float32) (float32, error) {
	return numeric(9, float32(0), 0, 0, c, u, r)
}

// CombinedStandardUncertaintyCovarianceF32 calls the Rust combined_standard_uncertainty_covariance function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/combine/fn.combined_standard_uncertainty_covariance.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/combine.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func CombinedStandardUncertaintyCovarianceF32(c, v []float32) (float32, error) {
	return numeric(10, float32(0), 0, 0, c, v)
}

// EffectiveDegreesOfFreedomF32 calls the Rust effective_degrees_of_freedom function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.effective_degrees_of_freedom.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/welch.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func EffectiveDegreesOfFreedomF32(c, u, nu []float32) (float32, error) {
	return numeric(11, float32(0), 0, 0, c, u, nu)
}

// UniformOpenF32 calls the Rust uniform_open function.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/sampling/fn.uniform_open.html
// Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/sampling.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func UniformOpenF32(bits uint64) float32 { return float32(C.uniformF32(C.uint64_t(bits))) }

func distributionsF32(inputs []gum.Distribution[float32]) []C.rm_gum_distribution_f32 {
	out := make([]C.rm_gum_distribution_f32, len(inputs))
	for i, d := range inputs {
		a, b, c := parameters(d)
		out[i] = C.rm_gum_distribution_f32{a: C.float(a), b: C.float(b), c: C.float(c), kind: C.int32_t(d.Kind)}
	}
	return out
}

func summaryF32(s C.rm_gum_mc_summary_values_f32) gum.McSummary[float32] {
	return gum.McSummary[float32]{Mean: float32(s.mean), StandardUncertainty: float32(s.standard_uncertainty), SymmetricLow: float32(s.symmetric_low), SymmetricHigh: float32(s.symmetric_high), ShortestLow: float32(s.shortest_low), ShortestHigh: float32(s.shortest_high)}
}

// NewMcSummaryF32 summarizes values through Rust, sorting them in place.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/summary/fn.mc_summary.html
// Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/summary.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func NewMcSummaryF32(values []float32, p float32) (gum.McSummary[float32], error) {
	var out C.rm_gum_mc_summary_values_f32
	var d C.rm_gum_error_detail
	code := C.rm_gum_mc_summary_f32((*C.float)(pointer(values)), C.size_t(len(values)), C.float(p), &out, &d)
	return summaryF32(out), status(code, &d)
}

// SampleF32 draws one Rust sample using the caller's random source.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/sampling/fn.sample.html
// Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/sampling.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func SampleF32(distribution gum.Distribution[float32], rng gum.RandomSource) (float32, error) {
	ctx, finish := callback(rng, nil)
	defer finish()
	ds := distributionsF32([]gum.Distribution[float32]{distribution})
	return scalar[float32](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_sample_f32(&ds[0], C.random_callback(), ctx, (*C.float)(o), d)
	})
}

// MonteCarloFixedF32 propagates independent inputs through Rust with caller-owned buffers.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/monte_carlo/fn.monte_carlo_fixed.html
// Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/monte_carlo.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func MonteCarloFixedF32(model gum.Model[gum.Plain[float32]], inputs []gum.Distribution[float32], rng gum.RandomSource, p float32, x, values []float32) (gum.McSummary[float32], error) {
	ctx, finish := callback(rng, model)
	defer finish()
	ds := distributionsF32(inputs)
	var out C.rm_gum_mc_summary_values_f32
	var d C.rm_gum_error_detail
	code := C.rm_gum_monte_carlo_fixed_f32(C.model_callback_f32(), ctx, (*C.rm_gum_distribution_f32)(pointer(ds)), C.size_t(len(ds)), C.random_callback(), ctx, C.float(p), (*C.float)(pointer(x)), C.size_t(len(x)), (*C.float)(pointer(values)), C.size_t(len(values)), &out, &d)
	return summaryF32(out), status(code, &d)
}

// MonteCarloAdaptiveF32 propagates independent inputs through Rust with caller-owned buffers.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/monte_carlo/fn.monte_carlo_adaptive.html
// Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/monte_carlo.yaml`.
// Precision: core C f64, or core C f32 for F32 entry points.
// Example: cgo/gumcgo_test.go TestFixtureAgreementF64/F32 and TestCallbackPanics; caller buffers and callbacks.
func MonteCarloAdaptiveF32(model gum.Model[gum.Plain[float32]], inputs []gum.Distribution[float32], rng gum.RandomSource, p float32, significantDigits uint32, x, values []float32) (gum.McResult[float32], error) {
	ctx, finish := callback(rng, model)
	defer finish()
	ds := distributionsF32(inputs)
	var out C.rm_gum_mc_result_f32
	var d C.rm_gum_error_detail
	code := C.rm_gum_monte_carlo_adaptive_f32(C.model_callback_f32(), ctx, (*C.rm_gum_distribution_f32)(pointer(ds)), C.size_t(len(ds)), C.random_callback(), ctx, C.float(p), C.uint32_t(significantDigits), (*C.float)(pointer(x)), C.size_t(len(x)), (*C.float)(pointer(values)), C.size_t(len(values)), &out, &d)
	return gum.McResult[float32]{Summary: summaryF32(out.summary), Trials: int(out.trials), Batches: int(out.batches), NumericalTolerance: float32(out.numerical_tolerance)}, status(code, &d)
}

func numeric[T gum.Float](op int, a, b, c T, inputs ...[]T) (T, error) {
	var v [3][]T
	copy(v[:], inputs)
	return scalar[T](func(out unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		if unsafe.Sizeof(a) == 4 {
			return C.scalarF32(C.int(op), C.float(a), C.float(b), C.float(c), (*C.float)(pointer(v[0])), C.size_t(len(v[0])), (*C.float)(pointer(v[1])), C.size_t(len(v[1])), (*C.float)(pointer(v[2])), C.size_t(len(v[2])), (*C.float)(out), d)
		}
		return C.scalar(C.int(op), C.double(a), C.double(b), C.double(c), (*C.double)(pointer(v[0])), C.size_t(len(v[0])), (*C.double)(pointer(v[1])), C.size_t(len(v[1])), (*C.double)(pointer(v[2])), C.size_t(len(v[2])), (*C.double)(out), d)
	})
}
