package gum

import "math"

// EffectiveDegreesOfFreedom returns (sum (c u)^2)^2 / sum ((c u)^4/nu), dimensionless. InvalidInputError names c, u, then nu; NoValueError reports zero or overflowing contributions/results.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.effective_degrees_of_freedom.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/welch.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func EffectiveDegreesOfFreedom[T Float](c, u, nu []T) (T, error) {
	if err := firstInputError(checkCU(c, u), checkNu(nu, len(c))); err != nil {
		return 0, err
	}
	var m, s, d T
	for i, ci := range c {
		m = fmax(m, T(abs(ci)*u[i]))
	}
	if _, err := value(m); err != nil {
		return 0, err
	}
	if m <= 0 {
		return 0, &NoValueError{Reason: "the combined uncertainty is zero"}
	}
	for i, ci := range c {
		w := T(abs(ci)*u[i]) / m
		q := T(w * w)
		s += q
		if isFinite(nu[i]) {
			d += T(q*q) / nu[i]
		}
	}
	if !isFinite(d) {
		scale := T(math.Inf(1))
		for _, ni := range nu {
			if isFinite(ni) && ni < scale {
				scale = ni
			}
		}
		d = 0
		for i, ci := range c {
			w := T(abs(ci)*u[i]) / m
			q := T(w * w)
			d = T(q*q)*T(scale/nu[i]) + d
		}
		return value(T(T(s/d)*scale) * s)
	}
	if d <= 0 {
		return T(math.Inf(1)), nil
	}
	return value(T(s*s) / d)
}

func checkNu[T Float](nu []T, n int) error {
	if err := checkLen("nu", nu, n); err != nil {
		return err
	}
	for _, v := range nu {
		if v <= 0 || isNaN(v) {
			return invalid("nu", "each value must be positive or positive infinity")
		}
	}
	return nil
}

// TypeBDegreesOfFreedom returns 1/(2 r^2), dimensionless; zero r gives infinity. InvalidInputError names relative_uncertainty; NoValueError reports overflow.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.type_b_degrees_of_freedom.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/welch.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func TypeBDegreesOfFreedom[T Float](relativeUncertainty T) (T, error) {
	if err := checkAllNonNegative("relative_uncertainty", []T{relativeUncertainty}); err != nil {
		return 0, err
	}
	if relativeUncertainty <= 0 {
		return T(math.Inf(1)), nil
	}
	return value(T(1) / T(2*T(relativeUncertainty*relativeUncertainty)))
}

// TypeBRectangular returns a/sqrt(3) in the half-width's unit. InvalidInputError names half_width for nonfinite or negative input.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.type_b_rectangular.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/type_b.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func TypeBRectangular[T Float](halfWidth T) (T, error) { return typeBWidth(halfWidth, 3) }

// TypeBTriangular returns a/sqrt(6) in the half-width's unit. InvalidInputError names half_width for nonfinite or negative input.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.type_b_triangular.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/type_b.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func TypeBTriangular[T Float](halfWidth T) (T, error) { return typeBWidth(halfWidth, 6) }

// TypeBArcsine returns a/sqrt(2) in the half-width's unit. InvalidInputError names half_width for nonfinite or negative input.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.type_b_arcsine.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/type_b.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func TypeBArcsine[T Float](halfWidth T) (T, error) { return typeBWidth(halfWidth, 2) }

func typeBWidth[T Float](halfWidth, divisor T) (T, error) {
	if err := checkAllNonNegative("half_width", []T{halfWidth}); err != nil {
		return 0, err
	}
	return halfWidth / sqrt(divisor), nil
}

// TypeBTrapezoidal returns a sqrt((1+beta^2)/6) in the half-width's unit. InvalidInputError names half_width, then beta (finite in [0,1]).
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.type_b_trapezoidal.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/type_b.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func TypeBTrapezoidal[T Float](halfWidth, beta T) (T, error) {
	if err := checkAllNonNegative("half_width", []T{halfWidth}); err != nil {
		return 0, err
	}
	if !isFinite(beta) || beta < 0 || beta > 1 {
		return 0, invalid("beta", "must be finite and in [0, 1]")
	}
	return halfWidth * sqrt(T(1+T(beta*beta))/6), nil
}

// TypeBCurvilinearTrapezoidal returns sqrt(a^2/3+d^2/9), in the widths' unit. InvalidInputError names half_width, then d (finite in [0,half_width]).
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.type_b_curvilinear_trapezoidal.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/type_b.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func TypeBCurvilinearTrapezoidal[T Float](halfWidth, d T) (T, error) {
	if err := checkAllNonNegative("half_width", []T{halfWidth}); err != nil {
		return 0, err
	}
	if !isFinite(d) || d < 0 || d > halfWidth {
		return 0, invalid("d", "must be finite and in [0, half_width]")
	}
	if halfWidth <= 0 {
		return 0, nil
	}
	r := d / halfWidth
	return halfWidth * sqrt(T(T(1)/3+T(r*r)/9)), nil
}
