package gum

import "math"

func checkCoverageP[T Float](p T) error {
	if !isFinite(p) || p <= 0 || p >= 1 {
		return invalid("p", "must be finite and strictly between 0 and 1")
	}
	return nil
}

func checkCoverageBeta[T Float](beta T) error {
	if !isFinite(beta) || beta < 0 || beta > 1 {
		return invalid("beta", "must be finite and between 0 and 1 inclusive")
	}
	return nil
}

func checkCoverageNu[T Float](nu T) error {
	if isNaN(nu) || nu <= 0 {
		return invalid("nu", "must be positive; positive infinity is allowed")
	}
	return nil
}

func checkCoverageK[T Float](k T) error {
	if isNaN(k) || k < 0 {
		return invalid("k", "must be nonnegative and not NaN")
	}
	return nil
}

func checkRegionM(m uint32) error {
	if m < 1 || m > 100 {
		return invalid("m", "must be in 1..=100")
	}
	return nil
}

// CoverageFactorTrapezoidal returns x/sqrt((1+beta²)/6) for central probability p.
// The factor and beta (top/base half-width) are dimensionless. InvalidInputError
// names p outside finite (0,1), then beta outside finite [0,1].
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_factor_trapezoidal.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage_shapes.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func CoverageFactorTrapezoidal[T Float](p, beta T) (T, error) {
	if err := checkCoverageP(p); err != nil {
		return 0, err
	}
	if err := checkCoverageBeta(beta); err != nil {
		return 0, err
	}
	b2 := T(beta * beta)
	u := sqrt(T((1 + b2) / 6))
	central := T(p * T((1+beta)*0.5))
	x := central
	if central > beta {
		tail := sqrt(T(T((1-p)*(1-beta)) * (1 + beta)))
		x = T((p + T((1-p)*b2)) / (1 + tail))
	}
	return x / u, nil
}

// CoverageProbabilityTrapezoidal integrates the symmetric unit-base trapezoid
// to x = k sqrt((1+beta²)/6). All values are dimensionless; beyond support gives 1.
// InvalidInputError names negative or NaN k, then beta outside finite [0,1].
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_probability_trapezoidal.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage_shapes.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func CoverageProbabilityTrapezoidal[T Float](k, beta T) (T, error) {
	if err := checkCoverageK(k); err != nil {
		return 0, err
	}
	if err := checkCoverageBeta(beta); err != nil {
		return 0, err
	}
	x := T(k * sqrt(T(T(1+T(beta*beta))/6)))
	if x >= 1 {
		return 1, nil
	}
	if x <= beta {
		return T(2*x) / (1 + beta), nil
	}
	return (T((x-beta)+T(x*(1-x))) + T(beta*(1-beta))) / T((1-beta)*(1+beta)), nil
}

// CoverageFactorArcsine returns sqrt(2) sin(pi p/2), a dimensionless factor.
// InvalidInputError names p when it is nonfinite or outside (0,1).
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_factor_arcsine.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage_shapes.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func CoverageFactorArcsine[T Float](p T) (T, error) {
	if err := checkCoverageP(p); err != nil {
		return 0, err
	}
	return T(sqrt(T(2)) * sin(T(p*T(T(math.Pi)*0.5)))), nil
}

// CoverageFactor returns -F_nu^-1((1-p)/2), a dimensionless central factor.
// Positive infinite nu uses the normal law. InvalidInputError checks p then nu;
// quantile NoValueError and NoConvergenceError propagate unchanged.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_factor.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func CoverageFactor[T Float](p, nu T) (T, error) {
	if err := checkCoverageP(p); err != nil {
		return 0, err
	}
	if err := checkCoverageNu(nu); err != nil {
		return 0, err
	}
	q := T((1 - p) * 0.5)
	var quantile T
	var err error
	if isFinite(nu) {
		quantile, err = StudentTQuantile(q, nu)
	} else {
		quantile, err = NormalQuantile(q)
	}
	if err != nil {
		return 0, err
	}
	return value(-quantile)
}

// ExpandedUncertainty returns U = uc CoverageFactor(p,nu), in the unit of uc.
// InvalidInputError checks finite nonnegative uc (name u_c), then p and nu.
// Quantile errors propagate; a nonfinite product gives NoValueError.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.expanded_uncertainty.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func ExpandedUncertainty[T Float](uc, p, nu T) (T, error) {
	if !isFinite(uc) || uc < 0 {
		return 0, invalid("u_c", "must be finite and nonnegative")
	}
	k, err := CoverageFactor(p, nu)
	if err != nil {
		return 0, err
	}
	return value(T(k * uc))
}

// CoverageProbability returns 1-2 F_nu(-k), a dimensionless central probability.
// Infinite nu uses the normal law. InvalidInputError checks k then nu;
// NoConvergenceError and NoValueError propagate from the distribution calculation.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_probability.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func CoverageProbability[T Float](k, nu T) (T, error) {
	if err := checkCoverageK(k); err != nil {
		return 0, err
	}
	if err := checkCoverageNu(nu); err != nil {
		return 0, err
	}
	var tail T
	var err error
	if isFinite(nu) {
		tail, err = StudentTCdf(-k, nu)
	} else {
		tail, err = NormalCdf(-k)
	}
	if err != nil {
		return 0, err
	}
	return value(1 - T(2*tail))
}

func regionTail[T Float](h T, m uint32) T {
	lnH := ln(h)
	sum := T(0)
	if m%2 == 0 {
		for j := int(m/2) - 1; j >= 0; j-- {
			jf := T(j)
			sum += exp(T(T(-h+T(jf*lnH)) - lnGamma(jf+1)))
		}
	} else {
		for j := int((m - 1) / 2); j >= 1; j-- {
			jf := T(j) - 0.5
			sum += exp(T(T(-h+T(jf*lnH)) - lnGamma(jf+1)))
		}
		sum += erfc(sqrt(h))
	}
	return sum
}

// CoverageRegionProbability returns P(chi²_m <= k²), a dimensionless probability.
// InvalidInputError checks nonnegative non-NaN k then m in 1..100.
// Infinite k gives 1; nonfinite computed results give NoValueError.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_region_probability.html
// Citation: Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the spec are in `spec/coverage_region.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func CoverageRegionProbability[T Float](k T, m uint32) (T, error) {
	if err := checkCoverageK(k); err != nil {
		return 0, err
	}
	if err := checkRegionM(m); err != nil {
		return 0, err
	}
	if k == 0 {
		return 0, nil
	}
	if !isFinite(k) {
		return 1, nil
	}
	return value(1 - regionTail(T(T(k*k)*0.5), m))
}

// CoverageRegionFactor solves P(chi²_m <= k²) = p for dimensionless k.
// InvalidInputError checks finite p in (0,1), then m in 1..100.
// NoConvergenceError denotes bracket or iteration failure; NoValueError denotes overflow.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_region_factor.html
// Citation: Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the spec are in `spec/coverage_region.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func CoverageRegionFactor[T Float](p T, m uint32) (T, error) {
	if err := checkCoverageP(p); err != nil {
		return 0, err
	}
	if err := checkRegionM(m); err != nil {
		return 0, err
	}
	q, mf, ln2 := T(1-p), T(m), ln(T(2))
	lnNorm := T(ln2*T(1-T(mf*0.5))) - lnGamma(T(mf*0.5))
	lo, hi := T(0), T(1)
	doublings := 0
	for regionTail(T(T(hi*hi)*0.5), m) > q {
		lo = hi
		hi *= 2
		doublings++
		if doublings > 200 || !isFinite(hi) {
			return 0, &NoConvergenceError{Reason: "coverage region factor bracket"}
		}
	}
	x := T((lo + hi) * 0.5)
	for step := range 200 {
		h := T(T(x*x) * 0.5)
		f := regionTail(h, m) - q
		if f > 0 {
			lo = x
		} else {
			hi = x
		}
		density := exp(T(T((lnNorm+ln2)+T((mf-1)*ln(x))) - h))
		newton := x + f/density
		next := newton
		if step%3 == 2 || newton <= lo || newton >= hi || isNaN(newton) {
			next = T((lo + hi) * 0.5)
		}
		done := abs(next-x) <= T(T(2*epsilon[T]())*next) || hi-lo <= T(epsilon[T]()*hi)
		x = next
		if done || f == 0 {
			return value(x)
		}
	}
	return 0, &NoConvergenceError{Reason: "coverage region factor iteration"}
}
