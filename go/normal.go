package gum

import "math"

// NormalCdf returns Phi(z) = erfc(-z/sqrt(2))/2, a dimensionless probability.
// Infinities give 0 or 1; NaN gives InvalidInputError named z.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/normal/fn.normal_cdf.html
// Citation: Source: the normal distribution, as the statistics textbooks give it; locator: missing; read: none. The citations of the spec are in `spec/normal.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func NormalCdf[T Float](z T) (T, error) {
	if isNaN(z) {
		return 0, invalid("z", "must not be NaN")
	}
	return value(T(0.5) * erfc(T(-z*fromF64[T](math.Sqrt2/2))))
}

// NormalQuantile solves Phi(x) = p in the smaller tail with bracketed Newton steps.
// Input and output are dimensionless. Nonfinite p or p outside (0,1) gives
// InvalidInputError named p; exhausting 100 steps gives NoConvergenceError.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/normal/fn.normal_quantile.html
// Citation: Source: the normal distribution, as the statistics textbooks give it; locator: missing; read: none. The citations of the spec are in `spec/normal.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func NormalQuantile[T Float](p T) (T, error) {
	if !isFinite(p) || p <= 0 || p >= 1 {
		return 0, invalid("p", "must be finite and strictly between 0 and 1")
	}
	if math.Float64bits(float64(p)) == math.Float64bits(0.5) {
		return value(T(0))
	}
	upper := p > T(0.5)
	q := p
	if upper {
		q = 1 - p
	}
	logQ := ln(q)
	lo := -sqrt(T(-2 * logQ))
	hi := T(0)
	x := T(lo * 0.5)
	inverseSqrtTwoPi := T(1) / sqrt(T(2*fromF64[T](math.Pi)))
	tolerance := 4 * epsilon[T]()
	for range 100 {
		cdf, err := NormalCdf(x)
		if err != nil {
			return 0, err
		}
		residual := ln(cdf) - logQ
		if residual < 0 {
			lo = x
		} else {
			hi = x
		}
		density := T(exp(T(T(-0.5*x)*x)) * inverseSqrtTwoPi)
		step := T(residual * T(cdf/density))
		if isFinite(step) && abs(step) <= T(tolerance*abs(x)) {
			return value(normalTail(x, upper))
		}
		newton := x - step
		next := newton
		if !isFinite(newton) || newton <= lo || newton >= hi {
			next = lo + T(T(hi-lo)*0.5)
		}
		if abs(next-x) <= T(tolerance*abs(x)) {
			return value(normalTail(next, upper))
		}
		x = next
	}
	return 0, &NoConvergenceError{Reason: "normal quantile did not converge in 100 steps"}
}

func normalTail[T Float](x T, upper bool) T {
	if upper {
		return -x
	}
	return x
}
