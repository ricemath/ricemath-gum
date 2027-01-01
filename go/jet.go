package gum

// jetS and jetT hold the powers of s and t of the 10 coefficients of a Jet.
var (
	jetS = [10]int{0, 1, 0, 2, 1, 0, 3, 2, 1, 0}
	jetT = [10]int{0, 0, 1, 0, 1, 2, 0, 1, 2, 3}
)

// jetFactor is a! b! of each coefficient.
var jetFactor = [10]uint32{1, 1, 1, 2, 1, 2, 6, 2, 2, 6}

func jetIndex(s, t int) int {
	for k := range jetS {
		if jetS[k] == s && jetT[k] == t {
			return k
		}
	}
	return -1
}

// Jet is a third-order Taylor polynomial in two directions s and t. The
// Coefficients are those of 1, s, t, s², st, t², s³, s²t, st², t³, each the
// partial derivative divided by a! b!. Jet implements Scalar.
// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type Jet[T Float] struct{ Coefficients [10]T }

// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Jet[T]) product(b Jet[T]) Jet[T] {
	var out Jet[T]
	for i, left := range a.Coefficients {
		for k, right := range b.Coefficients {
			if m := jetIndex(jetS[i]+jetS[k], jetT[i]+jetT[k]); m >= 0 {
				out.Coefficients[m] += left * right
			}
		}
	}
	return out
}

// compose returns g(a0) + g'(a0) D + g”(a0) D²/2 + g”'(a0) D³/6 for the
// arguments g(a0), g'(a0), g”(a0)/2 and g”'(a0)/6.
// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Jet[T]) compose(v, first, second, third T) Jet[T] {
	a.Coefficients[0] = 0
	square := a.product(a)
	cube := square.product(a)
	out := Jet[T]{}
	out.Coefficients[0] = v
	for k := 1; k < 10; k++ {
		out.Coefficients[k] = first*a.Coefficients[k] + second*square.Coefficients[k] + third*cube.Coefficients[k]
	}
	return out
}

// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Jet[T]) reciprocal() Jet[T] {
	r := 1 / a.Coefficients[0]
	return a.compose(r, -r*r, r*r*r, -r*r*r*r)
}

// Add returns a+b by coefficient, in the shared unit.
// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Jet[T]) Add(b Jet[T]) Jet[T] {
	for k := range a.Coefficients {
		a.Coefficients[k] += b.Coefficients[k]
	}
	return a
}

// Sub returns a-b by coefficient, in the shared unit.
// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Jet[T]) Sub(b Jet[T]) Jet[T] {
	for k := range a.Coefficients {
		a.Coefficients[k] -= b.Coefficients[k]
	}
	return a
}

// Mul returns the product of the polynomials truncated after order 3, in the product unit.
// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Jet[T]) Mul(b Jet[T]) Jet[T] { return a.product(b) }

// Div returns a * (1/b), in the quotient unit. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Jet[T]) Div(b Jet[T]) Jet[T] { return a.product(b.reciprocal()) }

// Neg returns -a by coefficient, in the same unit.
// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Jet[T]) Neg() Jet[T] {
	for k := range a.Coefficients {
		a.Coefficients[k] = -a.Coefficients[k]
	}
	return a
}

// From returns the constant jet v, in the chosen unit.
// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Jet[T]) From(v float64) Jet[T] { return a.Constant(v) }

// Constant returns the jet with only the first coefficient v, in the chosen unit.
// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Jet[T]) Constant(v float64) Jet[T] {
	var out Jet[T]
	out.Coefficients[0] = fromF64[T](v)
	return out
}

// Value returns the first coefficient as float64, in the unit of the expression.
// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Jet[T]) Value() float64 { return float64(a.Coefficients[0]) }

// Sqrt returns sqrt(a) as a jet, in the square-root unit. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Jet[T]) Sqrt() Jet[T] {
	x := a.Coefficients[0]
	v := sqrt(x)
	first := 0.5 / v
	second := -first / (4 * x)
	return a.compose(v, first, second, -second/(2*x))
}

// Exp returns exp(a) as a jet, dimensionless. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Jet[T]) Exp() Jet[T] {
	v := exp(a.Coefficients[0])
	return a.compose(v, v, v*0.5, v/6)
}

// Ln returns ln(a) as a jet, dimensionless. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Jet[T]) Ln() Jet[T] {
	x := a.Coefficients[0]
	r := 1 / x
	return a.compose(ln(x), r, -r*r*0.5, r*r*r/3)
}

// Sin returns sin(a) as a jet, dimensionless. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Jet[T]) Sin() Jet[T] {
	x := a.Coefficients[0]
	return a.compose(sin(x), cos(x), -sin(x)*0.5, -cos(x)/6)
}

// Cos returns cos(a) as a jet, dimensionless. Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Jet[T]) Cos() Jet[T] {
	x := a.Coefficients[0]
	return a.compose(cos(x), -sin(x), -cos(x)*0.5, sin(x)/6)
}

// Powi returns a^n as a jet, in the unit raised to n; n = 0 gives the constant 1.
// Domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (a Jet[T]) Powi(n int32) Jet[T] {
	if n == 0 {
		return a.Constant(1)
	}
	x := a.Coefficients[0]
	k := fromF64[T](float64(n))
	derivative := func(order int32) T {
		if n >= 0 && n < order {
			return 0
		}
		factor := T(1)
		for j := range order {
			factor *= k - T(j)
		}
		return factor * powf(x, fromF64[T](float64(n)-float64(order)))
	}
	return a.compose(powi(x, n), derivative(1), derivative(2)*0.5, derivative(3)/6)
}

// Derivatives is a model value and its partial derivatives through order three
// in inputs i and j. Each derivative has the output unit divided by the units
// of the inputs differentiated.
// SVERIF contract (generated):
// Contract: jet.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: jet.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type Derivatives[T Float] struct {
	Value, DI, DJ, DIi, DIj, DJj, DIii, DIij, DIjj, DJjj T
}

// MixedDerivatives evaluates the model once in jets and returns its value and
// partial derivatives through order three in inputs i and j (i = j is allowed).
//
// Errors: *InvalidInputError for empty or non-finite x (name "x"), i or j not
// below len(x) (names "i", "j"), then work of a length other than len(x)
// (name "work"). *NoValueError when a field is not finite.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/jet/fn.mixed_derivatives.html
// Citation: Source: truncated Taylor series arithmetic, as the numerical-analysis textbooks give it; locator: missing; read: none. The citations of the spec are in `spec/jet.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func MixedDerivatives[T Float](model Model[Jet[T]], x []T, i, j int, work []Jet[T]) (Derivatives[T], error) {
	var zero Derivatives[T]
	if err := checkNotEmpty("x", x); err != nil {
		return zero, err
	}
	if err := checkAllFinite("x", x); err != nil {
		return zero, err
	}
	if i < 0 || i >= len(x) {
		return zero, invalid("i", "must be less than the input length")
	}
	if j < 0 || j >= len(x) {
		return zero, invalid("j", "must be less than the input length")
	}
	if err := checkLen("work", work, len(x)); err != nil {
		return zero, err
	}
	for k, v := range x {
		work[k] = Jet[T]{}
		work[k].Coefficients[0] = v
		if k == i {
			work[k].Coefficients[1] = 1
		}
		if k == j {
			work[k].Coefficients[2] = 1
		}
	}
	c := model.Eval(work).Coefficients
	for k := range c {
		c[k] *= fromU32[T](jetFactor[k])
		if !isFinite(c[k]) {
			return zero, &NoValueError{Reason: "a derivative field is not finite"}
		}
	}
	return Derivatives[T]{c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[8], c[9]}, nil
}
