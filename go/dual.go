package gum

// Dual is a value and its first derivative with respect to one seeded
// direction. V is in the unit of the expression; Derivative is in that unit
// per unit of the seeded input. Dual implements Scalar.
// SVERIF contract (generated):
// Contract: dual.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: dual.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type Dual[T Float] struct{ V, Derivative T }

// Add returns (a+b, a'+b'), in the shared unit. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: dual.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: dual.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Dual[T]) Add(b Dual[T]) Dual[T] {
	return Dual[T]{V: a.V + b.V, Derivative: a.Derivative + b.Derivative}
}

// Sub returns (a-b, a'-b'), in the shared unit. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: dual.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: dual.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Dual[T]) Sub(b Dual[T]) Dual[T] {
	return Dual[T]{V: a.V - b.V, Derivative: a.Derivative - b.Derivative}
}

// Mul returns (ab, a'b+ab'), in the product unit. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: dual.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: dual.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Dual[T]) Mul(b Dual[T]) Dual[T] {
	return Dual[T]{V: a.V * b.V, Derivative: a.Derivative*b.V + a.V*b.Derivative}
}

// Div returns (a/b, (a'-(a/b)b')/b), in the quotient unit. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: dual.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: dual.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Dual[T]) Div(b Dual[T]) Dual[T] {
	v := a.V / b.V
	return Dual[T]{V: v, Derivative: (a.Derivative - v*b.Derivative) / b.V}
}

// Neg returns (-a, -a'), in the same unit. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: dual.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: dual.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Dual[T]) Neg() Dual[T] { return Dual[T]{V: -a.V, Derivative: -a.Derivative} }

// From returns (v, 0), in the chosen unit. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: dual.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: dual.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Dual[T]) From(v float64) Dual[T] { return a.Constant(v) }

// Constant returns (v, 0), in the chosen unit. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: dual.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: dual.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Dual[T]) Constant(v float64) Dual[T] { return Dual[T]{V: fromF64[T](v)} }

// Value returns the value part as float64, in the unit of the expression.
// SVERIF contract (generated):
// Contract: dual.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: dual.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Dual[T]) Value() float64 { return float64(a.V) }

// Sqrt returns (sqrt(a), a'/(2 sqrt(a))), in the square-root unit. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: dual.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: dual.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Dual[T]) Sqrt() Dual[T] {
	v := sqrt(a.V)
	return Dual[T]{V: v, Derivative: a.Derivative / (2 * v)}
}

// Exp returns (exp(a), exp(a) a'), dimensionless. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: dual.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: dual.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Dual[T]) Exp() Dual[T] {
	v := exp(a.V)
	return Dual[T]{V: v, Derivative: v * a.Derivative}
}

// Ln returns (ln(a), a'/a), dimensionless. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: dual.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: dual.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Dual[T]) Ln() Dual[T] { return Dual[T]{V: ln(a.V), Derivative: a.Derivative / a.V} }

// Sin returns (sin(a), cos(a) a'), dimensionless. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: dual.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: dual.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Dual[T]) Sin() Dual[T] { return Dual[T]{V: sin(a.V), Derivative: cos(a.V) * a.Derivative} }

// Cos returns (cos(a), -sin(a) a'), dimensionless. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: dual.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: dual.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Dual[T]) Cos() Dual[T] { return Dual[T]{V: cos(a.V), Derivative: -sin(a.V) * a.Derivative} }

// Powi returns (a^n, n a^(n-1) a'), in the unit raised to n; the derivative is 0 for n = 0.
// Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: dual.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: dual.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Dual[T]) Powi(n int32) Dual[T] {
	var d T
	if n != 0 {
		d = fromF64[T](float64(n)) * powf(a.V, fromF64[T](float64(n)-1.0)) * a.Derivative
	}
	return Dual[T]{V: powi(a.V, n), Derivative: d}
}

// SensitivityCoefficients evaluates the model at x and writes the exact first
// derivatives dy/dx[i] to c, in output unit per unit of x[i]. It uses one
// evaluation per input. It returns y, in the output unit.
//
// Errors: *InvalidInputError for empty or non-finite x (name "x"), then work
// (name "work") or c (name "c") of a length other than len(x). *NoValueError
// when a value or a coefficient is not finite.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/dual/fn.sensitivity_coefficients.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/dual.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func SensitivityCoefficients[T Float](model Model[Dual[T]], x []T, work []Dual[T], c []T) (T, error) {
	if err := checkNotEmpty("x", x); err != nil {
		return 0, err
	}
	if err := checkAllFinite("x", x); err != nil {
		return 0, err
	}
	if err := checkLen("work", work, len(x)); err != nil {
		return 0, err
	}
	if err := checkLen("c", c, len(x)); err != nil {
		return 0, err
	}
	var y T
	for i := range c {
		for j, v := range x {
			work[j] = Dual[T]{V: v}
			if i == j {
				work[j].Derivative = 1
			}
		}
		r := model.Eval(work)
		var err error
		if y, err = value(r.V); err != nil {
			return 0, err
		}
		if c[i], err = value(r.Derivative); err != nil {
			return 0, err
		}
	}
	return y, nil
}
