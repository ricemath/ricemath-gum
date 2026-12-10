// Package gum calculates measurement uncertainty by the GUM and its Monte
// Carlo supplement. It is a port of the Rust crate ricemath-gum.
//
// The package is pure Go. It uses the standard library only: it has no cgo
// and no other module.
//
// The package is unit-neutral. Uncertainty has the unit of its quantity.
// A sensitivity has the output unit divided by the input unit. A correlation
// has no unit. A covariance has the product of the units of the two
// quantities.
//
// # Types
//
// The functions are generic over the type set [Float], which holds float32
// and float64. Other types are [Dual], [Jet], [Derivatives], [McResult],
// [TypeA], [McSummary], [Budget], [Distribution] and [RandomSource]. A
// [Model] is a function of the inputs. [ModelFunc] makes a model from a Go
// function.
//
// # Errors
//
// A function that can fail returns an error as its last result. The sentinels
// are [ErrInvalidInput], [ErrNoValue] and [ErrNoConvergence]. Test the kind
// with [errors.Is]. Read the fields with [errors.As] and the types
// [InvalidInputError], [NoValueError] and [NoConvergenceError].
//
// # Examples
//
// The examples in example_test.go show the use of the functions, for example
// [CombinedStandardUncertainty]. The go test command checks their output.
package gum
