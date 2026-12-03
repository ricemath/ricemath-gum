package gum

// Scalar is a self-typed real number for Y=f(X), including arithmetic and
// constants with zero derivatives. Values retain their physical units; products,
// quotients and powers transform units algebraically. Transcendental arguments
// are dimensionless. Domain errors propagate as NaN or infinity, without an error.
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
type Model[S Scalar[S]] interface { Eval([]S) S }

// Plain is a plain float scalar, with no derivatives. Its unit follows the
// represented quantity. Domain errors follow floating-point NaN/infinity rules.
type Plain[T Float] T

// ModelFunc adapts a generic model function f to Model. Units and domain errors
// are those of f; no additional checks or errors are introduced.
type ModelFunc[S Scalar[S]] func([]S) S

// Eval returns f(x), with f determining units and domain errors.
func (f ModelFunc[S]) Eval(x []S) S { return f(x) }

// EvalFloat returns f(x) as float64. Input and output units follow f; domain
// errors propagate as NaN or infinity. Evaluation uses the selected scalar S.
func (f ModelFunc[S]) EvalFloat(x []float64) float64 {
 var k S
 s:=make([]S,len(x))
 for i,v:=range x { s[i]=k.From(v) }
 return f.Eval(s).Value()
}
