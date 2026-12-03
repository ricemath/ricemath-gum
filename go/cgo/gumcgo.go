//go:build cgo

package gumcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_gum_capi.a -ldl -lpthread -lm
#include "ricemath_gum.h"
extern uint64_t goGumRandom(void *);
extern double goGumModel(double *, size_t, void *);
extern float goGumModelF32(float *, size_t, void *);
*/
import "C"

import (
	"fmt"
	"runtime/cgo"
	"unsafe"

	gum "github.com/ricemath/ricemath-gum-rust/go"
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

func parameters[T gum.Float](d gum.Distribution[T]) (T, T, T) {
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
func NormalCdf(z float64) (float64, error) {
	return scalar[float64](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_normal_cdf(C.double(z), (*C.double)(o), d)
	})
}

// NormalQuantile calls the Rust normal_quantile function.
func NormalQuantile(p float64) (float64, error) {
	return scalar[float64](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_normal_quantile(C.double(p), (*C.double)(o), d)
	})
}

// StudentTCdf calls the Rust student_t_cdf function.
func StudentTCdf(t float64, nu float64) (float64, error) {
	return scalar[float64](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_student_t_cdf(C.double(t), C.double(nu), (*C.double)(o), d)
	})
}

// StudentTQuantile calls the Rust student_t_quantile function.
func StudentTQuantile(p float64, nu float64) (float64, error) {
	return scalar[float64](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_student_t_quantile(C.double(p), C.double(nu), (*C.double)(o), d)
	})
}

// CoverageFactor calls the Rust coverage_factor function.
func CoverageFactor(p float64, nu float64) (float64, error) {
	return scalar[float64](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_coverage_factor(C.double(p), C.double(nu), (*C.double)(o), d)
	})
}

// ExpandedUncertainty calls the Rust expanded_uncertainty function.
func ExpandedUncertainty(u_c float64, p float64, nu float64) (float64, error) {
	return scalar[float64](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_expanded_uncertainty(C.double(u_c), C.double(p), C.double(nu), (*C.double)(o), d)
	})
}

// CoverageProbability calls the Rust coverage_probability function.
func CoverageProbability(k float64, nu float64) (float64, error) {
	return scalar[float64](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_coverage_probability(C.double(k), C.double(nu), (*C.double)(o), d)
	})
}

// TypeBDegreesOfFreedom calls the Rust type_b_degrees_of_freedom function.
func TypeBDegreesOfFreedom(relative_uncertainty float64) (float64, error) {
	return scalar[float64](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_type_b_degrees_of_freedom(C.double(relative_uncertainty), (*C.double)(o), d)
	})
}

// CombinedStandardUncertainty calls the Rust combined_standard_uncertainty function.
func CombinedStandardUncertainty(c []float64, u []float64) (float64, error) {
	return scalar[float64](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_combined_standard_uncertainty((*C.double)(pointer(c)), C.size_t(len(c)), (*C.double)(pointer(u)), C.size_t(len(u)), (*C.double)(o), d)
	})
}

// CombinedStandardUncertaintyCorrelated calls the Rust combined_standard_uncertainty_correlated function.
func CombinedStandardUncertaintyCorrelated(c []float64, u []float64, r []float64) (float64, error) {
	return scalar[float64](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_combined_standard_uncertainty_correlated((*C.double)(pointer(c)), C.size_t(len(c)), (*C.double)(pointer(u)), C.size_t(len(u)), (*C.double)(pointer(r)), C.size_t(len(r)), (*C.double)(o), d)
	})
}

// CombinedStandardUncertaintyCovariance calls the Rust combined_standard_uncertainty_covariance function.
func CombinedStandardUncertaintyCovariance(c []float64, v []float64) (float64, error) {
	return scalar[float64](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_combined_standard_uncertainty_covariance((*C.double)(pointer(c)), C.size_t(len(c)), (*C.double)(pointer(v)), C.size_t(len(v)), (*C.double)(o), d)
	})
}

// EffectiveDegreesOfFreedom calls the Rust effective_degrees_of_freedom function.
func EffectiveDegreesOfFreedom(c []float64, u []float64, nu []float64) (float64, error) {
	return scalar[float64](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_effective_degrees_of_freedom((*C.double)(pointer(c)), C.size_t(len(c)), (*C.double)(pointer(u)), C.size_t(len(u)), (*C.double)(pointer(nu)), C.size_t(len(nu)), (*C.double)(o), d)
	})
}

// UniformOpen calls the Rust uniform_open function.
func UniformOpen(bits uint64) float64 {
	out, err := scalar[float64](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_uniform_open(C.uint64_t(bits), (*C.double)(o), d)
	})
	if err != nil {
		panic(err)
	}
	return out
}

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
func NewMcSummary(values []float64, p float64) (gum.McSummary[float64], error) {
	var out C.rm_gum_mc_summary_values
	var d C.rm_gum_error_detail
	code := C.rm_gum_mc_summary((*C.double)(pointer(values)), C.size_t(len(values)), C.double(p), &out, &d)
	return summary(out), status(code, &d)
}

// Sample draws one Rust sample using the caller's random source.
func Sample(distribution gum.Distribution[float64], rng gum.RandomSource) (float64, error) {
	state := &callbackState{rng: rng}
	h := cgo.NewHandle(state)
	defer h.Delete()
	defer state.repanic()
	ds := distributions([]gum.Distribution[float64]{distribution})
	return scalar[float64](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_sample(&ds[0], C.rm_gum_random_fn(C.goGumRandom), unsafe.Pointer(&h), (*C.double)(o), d)
	})
}

// MonteCarloFixed propagates independent inputs through Rust with caller-owned buffers.
func MonteCarloFixed(model gum.Model[gum.Plain[float64]], inputs []gum.Distribution[float64], rng gum.RandomSource, p float64, x, values []float64) (gum.McSummary[float64], error) {
	state := &callbackState{rng: rng, model: model}
	h := cgo.NewHandle(state)
	defer h.Delete()
	defer state.repanic()
	ds := distributions(inputs)
	var out C.rm_gum_mc_summary_values
	var d C.rm_gum_error_detail
	code := C.rm_gum_monte_carlo_fixed(C.rm_gum_model_fn(C.goGumModel), unsafe.Pointer(&h), (*C.rm_gum_distribution)(pointer(ds)), C.size_t(len(ds)), C.rm_gum_random_fn(C.goGumRandom), unsafe.Pointer(&h), C.double(p), (*C.double)(pointer(x)), C.size_t(len(x)), (*C.double)(pointer(values)), C.size_t(len(values)), &out, &d)
	return summary(out), status(code, &d)
}

// MonteCarloAdaptive propagates independent inputs through Rust with caller-owned buffers.
func MonteCarloAdaptive(model gum.Model[gum.Plain[float64]], inputs []gum.Distribution[float64], rng gum.RandomSource, p float64, significantDigits uint32, x, values []float64) (gum.McResult[float64], error) {
	state := &callbackState{rng: rng, model: model}
	h := cgo.NewHandle(state)
	defer h.Delete()
	defer state.repanic()
	ds := distributions(inputs)
	var out C.rm_gum_mc_result
	var d C.rm_gum_error_detail
	code := C.rm_gum_monte_carlo_adaptive(C.rm_gum_model_fn(C.goGumModel), unsafe.Pointer(&h), (*C.rm_gum_distribution)(pointer(ds)), C.size_t(len(ds)), C.rm_gum_random_fn(C.goGumRandom), unsafe.Pointer(&h), C.double(p), C.uint32_t(significantDigits), (*C.double)(pointer(x)), C.size_t(len(x)), (*C.double)(pointer(values)), C.size_t(len(values)), &out, &d)
	return gum.McResult[float64]{Summary: summary(out.summary), Trials: int(out.trials), Batches: int(out.batches), NumericalTolerance: float64(out.numerical_tolerance)}, status(code, &d)
}

// NormalCdfF32 calls the Rust normal_cdf function.
func NormalCdfF32(z float32) (float32, error) {
	return scalar[float32](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_normal_cdf_f32(C.float(z), (*C.float)(o), d)
	})
}

// NormalQuantileF32 calls the Rust normal_quantile function.
func NormalQuantileF32(p float32) (float32, error) {
	return scalar[float32](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_normal_quantile_f32(C.float(p), (*C.float)(o), d)
	})
}

// StudentTCdfF32 calls the Rust student_t_cdf function.
func StudentTCdfF32(t float32, nu float32) (float32, error) {
	return scalar[float32](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_student_t_cdf_f32(C.float(t), C.float(nu), (*C.float)(o), d)
	})
}

// StudentTQuantileF32 calls the Rust student_t_quantile function.
func StudentTQuantileF32(p float32, nu float32) (float32, error) {
	return scalar[float32](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_student_t_quantile_f32(C.float(p), C.float(nu), (*C.float)(o), d)
	})
}

// CoverageFactorF32 calls the Rust coverage_factor function.
func CoverageFactorF32(p float32, nu float32) (float32, error) {
	return scalar[float32](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_coverage_factor_f32(C.float(p), C.float(nu), (*C.float)(o), d)
	})
}

// ExpandedUncertaintyF32 calls the Rust expanded_uncertainty function.
func ExpandedUncertaintyF32(u_c float32, p float32, nu float32) (float32, error) {
	return scalar[float32](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_expanded_uncertainty_f32(C.float(u_c), C.float(p), C.float(nu), (*C.float)(o), d)
	})
}

// CoverageProbabilityF32 calls the Rust coverage_probability function.
func CoverageProbabilityF32(k float32, nu float32) (float32, error) {
	return scalar[float32](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_coverage_probability_f32(C.float(k), C.float(nu), (*C.float)(o), d)
	})
}

// TypeBDegreesOfFreedomF32 calls the Rust type_b_degrees_of_freedom function.
func TypeBDegreesOfFreedomF32(relative_uncertainty float32) (float32, error) {
	return scalar[float32](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_type_b_degrees_of_freedom_f32(C.float(relative_uncertainty), (*C.float)(o), d)
	})
}

// CombinedStandardUncertaintyF32 calls the Rust combined_standard_uncertainty function.
func CombinedStandardUncertaintyF32(c []float32, u []float32) (float32, error) {
	return scalar[float32](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_combined_standard_uncertainty_f32((*C.float)(pointer(c)), C.size_t(len(c)), (*C.float)(pointer(u)), C.size_t(len(u)), (*C.float)(o), d)
	})
}

// CombinedStandardUncertaintyCorrelatedF32 calls the Rust combined_standard_uncertainty_correlated function.
func CombinedStandardUncertaintyCorrelatedF32(c []float32, u []float32, r []float32) (float32, error) {
	return scalar[float32](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_combined_standard_uncertainty_correlated_f32((*C.float)(pointer(c)), C.size_t(len(c)), (*C.float)(pointer(u)), C.size_t(len(u)), (*C.float)(pointer(r)), C.size_t(len(r)), (*C.float)(o), d)
	})
}

// CombinedStandardUncertaintyCovarianceF32 calls the Rust combined_standard_uncertainty_covariance function.
func CombinedStandardUncertaintyCovarianceF32(c []float32, v []float32) (float32, error) {
	return scalar[float32](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_combined_standard_uncertainty_covariance_f32((*C.float)(pointer(c)), C.size_t(len(c)), (*C.float)(pointer(v)), C.size_t(len(v)), (*C.float)(o), d)
	})
}

// EffectiveDegreesOfFreedomF32 calls the Rust effective_degrees_of_freedom function.
func EffectiveDegreesOfFreedomF32(c []float32, u []float32, nu []float32) (float32, error) {
	return scalar[float32](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_effective_degrees_of_freedom_f32((*C.float)(pointer(c)), C.size_t(len(c)), (*C.float)(pointer(u)), C.size_t(len(u)), (*C.float)(pointer(nu)), C.size_t(len(nu)), (*C.float)(o), d)
	})
}

// UniformOpenF32 calls the Rust uniform_open function.
func UniformOpenF32(bits uint64) float32 {
	out, err := scalar[float32](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_uniform_open_f32(C.uint64_t(bits), (*C.float)(o), d)
	})
	if err != nil {
		panic(err)
	}
	return out
}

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
func NewMcSummaryF32(values []float32, p float32) (gum.McSummary[float32], error) {
	var out C.rm_gum_mc_summary_values_f32
	var d C.rm_gum_error_detail
	code := C.rm_gum_mc_summary_f32((*C.float)(pointer(values)), C.size_t(len(values)), C.float(p), &out, &d)
	return summaryF32(out), status(code, &d)
}

// SampleF32 draws one Rust sample using the caller's random source.
func SampleF32(distribution gum.Distribution[float32], rng gum.RandomSource) (float32, error) {
	state := &callbackState{rng: rng}
	h := cgo.NewHandle(state)
	defer h.Delete()
	defer state.repanic()
	ds := distributionsF32([]gum.Distribution[float32]{distribution})
	return scalar[float32](func(o unsafe.Pointer, d *C.rm_gum_error_detail) C.int32_t {
		return C.rm_gum_sample_f32(&ds[0], C.rm_gum_random_fn(C.goGumRandom), unsafe.Pointer(&h), (*C.float)(o), d)
	})
}

// MonteCarloFixedF32 propagates independent inputs through Rust with caller-owned buffers.
func MonteCarloFixedF32(model gum.Model[gum.Plain[float32]], inputs []gum.Distribution[float32], rng gum.RandomSource, p float32, x, values []float32) (gum.McSummary[float32], error) {
	state := &callbackState{rng: rng, model: model}
	h := cgo.NewHandle(state)
	defer h.Delete()
	defer state.repanic()
	ds := distributionsF32(inputs)
	var out C.rm_gum_mc_summary_values_f32
	var d C.rm_gum_error_detail
	code := C.rm_gum_monte_carlo_fixed_f32(C.rm_gum_model_fn_f32(C.goGumModelF32), unsafe.Pointer(&h), (*C.rm_gum_distribution_f32)(pointer(ds)), C.size_t(len(ds)), C.rm_gum_random_fn(C.goGumRandom), unsafe.Pointer(&h), C.float(p), (*C.float)(pointer(x)), C.size_t(len(x)), (*C.float)(pointer(values)), C.size_t(len(values)), &out, &d)
	return summaryF32(out), status(code, &d)
}

// MonteCarloAdaptiveF32 propagates independent inputs through Rust with caller-owned buffers.
func MonteCarloAdaptiveF32(model gum.Model[gum.Plain[float32]], inputs []gum.Distribution[float32], rng gum.RandomSource, p float32, significantDigits uint32, x, values []float32) (gum.McResult[float32], error) {
	state := &callbackState{rng: rng, model: model}
	h := cgo.NewHandle(state)
	defer h.Delete()
	defer state.repanic()
	ds := distributionsF32(inputs)
	var out C.rm_gum_mc_result_f32
	var d C.rm_gum_error_detail
	code := C.rm_gum_monte_carlo_adaptive_f32(C.rm_gum_model_fn_f32(C.goGumModelF32), unsafe.Pointer(&h), (*C.rm_gum_distribution_f32)(pointer(ds)), C.size_t(len(ds)), C.rm_gum_random_fn(C.goGumRandom), unsafe.Pointer(&h), C.float(p), C.uint32_t(significantDigits), (*C.float)(pointer(x)), C.size_t(len(x)), (*C.float)(pointer(values)), C.size_t(len(values)), &out, &d)
	return gum.McResult[float32]{Summary: summaryF32(out.summary), Trials: int(out.trials), Batches: int(out.batches), NumericalTolerance: float32(out.numerical_tolerance)}, status(code, &d)
}
