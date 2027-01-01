package gum

// Scalar is a self-typed real number for Y=f(X), including arithmetic and
// constants with zero derivatives. Values retain their physical units; products,
// quotients and powers transform units algebraically. Transcendental arguments
// are dimensionless. Domain errors propagate as NaN or infinity, without an error.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type Scalar[S any] interface {
	Add(S) S
	Sub(S) S
	Mul(S) S
	Div(S) S
	Neg() S
	From(float64) S
	Constant(float64) S
	Value() float64
	Sqrt() S
	Exp() S
	Ln() S
	Sin() S
	Cos() S
	Powi(int32) S
}

// Model evaluates Y=f(X). Input and output units follow f. Callers provide the
// required arity; domain or arity errors may return a scalar holding NaN.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type Model[S Scalar[S]] interface{ Eval([]S) S }

// Plain is a plain float scalar, with no derivatives. Its unit follows the
// represented quantity. Domain errors follow floating-point NaN/infinity rules.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type Plain[T Float] struct{ V T }

// ModelFunc adapts a generic model function f to Model. Units and domain errors
// are those of f; no additional checks or errors are introduced.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type ModelFunc[S Scalar[S]] func([]S) S

// Eval returns f(x), with f determining units and domain errors.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (f ModelFunc[S]) Eval(x []S) S { return f(x) }

// EvalFloat returns f(x) as float64. Input and output units follow f; domain
// errors propagate as NaN or infinity. Evaluation uses the selected scalar S.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (f ModelFunc[S]) EvalFloat(x []float64) float64 {
	var k S
	s := make([]S, len(x))
	for i, v := range x {
		s[i] = k.From(v)
	}
	return f.Eval(s).Value()
}

// Add returns p+q, in the shared unit. Floating-point domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (p Plain[T]) Add(q Plain[T]) Plain[T] { return Plain[T]{V: T(p.V + q.V)} }

// Sub returns p-q, in the shared unit. Floating-point domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (p Plain[T]) Sub(q Plain[T]) Plain[T] { return Plain[T]{V: T(p.V - q.V)} }

// Mul returns p*q, in the product unit. Floating-point domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (p Plain[T]) Mul(q Plain[T]) Plain[T] { return Plain[T]{V: T(p.V * q.V)} }

// Div returns p/q, in the quotient unit. Floating-point domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (p Plain[T]) Div(q Plain[T]) Plain[T] { return Plain[T]{V: T(p.V / q.V)} }

// Neg returns -p, in the same unit. Floating-point domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (p Plain[T]) Neg() Plain[T] { return Plain[T]{V: -p.V} }

// From returns v, in the chosen unit. Floating-point domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (p Plain[T]) From(v float64) Plain[T] { return Plain[T]{V: fromF64[T](v)} }

// Constant returns v with zero derivatives, in the chosen unit. Floating-point domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (p Plain[T]) Constant(v float64) Plain[T] { return Plain[T]{V: fromF64[T](v)} }

// Sqrt returns sqrt(p), in the square-root unit. Floating-point domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (p Plain[T]) Sqrt() Plain[T] { return Plain[T]{V: sqrt(p.V)} }

// Exp returns exp(p), dimensionless. Floating-point domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (p Plain[T]) Exp() Plain[T] { return Plain[T]{V: exp(p.V)} }

// Ln returns ln(p), dimensionless. Floating-point domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (p Plain[T]) Ln() Plain[T] { return Plain[T]{V: ln(p.V)} }

// Sin returns sin(p), dimensionless. Floating-point domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (p Plain[T]) Sin() Plain[T] { return Plain[T]{V: sin(p.V)} }

// Cos returns cos(p), dimensionless. Floating-point domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (p Plain[T]) Cos() Plain[T] { return Plain[T]{V: cos(p.V)} }

// Powi returns p^n, in the unit raised to n. Floating-point domain errors give NaN or infinity.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (p Plain[T]) Powi(n int32) Plain[T] { return Plain[T]{V: powi(p.V, n)} }

// Value returns the value as float64 in the same unit, preserving NaN and infinity.
// SVERIF contract (generated):
// Contract: scalar.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: scalar.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (p Plain[T]) Value() float64 { return float64(p.V) }
