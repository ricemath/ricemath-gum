package gum

import "errors"

// ErrInvalidInput identifies an input outside its domain or with the wrong shape.
// SVERIF contract (generated):
// Contract: errors.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: errors.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue identifies valid inputs for which no finite result exists.
// SVERIF contract (generated):
// Contract: errors.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: errors.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
var ErrNoValue = errors.New("no value")

// ErrNoConvergence identifies an iteration that exhausted its limit.
// SVERIF contract (generated):
// Contract: errors.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: errors.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
var ErrNoConvergence = errors.New("no convergence")

// InvalidInputError describes an invalid argument.
// SVERIF contract (generated):
// Contract: errors.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: errors.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type InvalidInputError struct{ Name, Reason string }

// SVERIF contract (generated):
// Contract: errors.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: errors.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
// SVERIF contract (generated):
// Contract: errors.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: errors.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError describes why valid inputs have no finite result.
// SVERIF contract (generated):
// Contract: errors.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: errors.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type NoValueError struct{ Reason string }

// SVERIF contract (generated):
// Contract: errors.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: errors.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
// SVERIF contract (generated):
// Contract: errors.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: errors.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }

// NoConvergenceError describes which iteration exhausted its limit.
// SVERIF contract (generated):
// Contract: errors.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: errors.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type NoConvergenceError struct{ Reason string }

// SVERIF contract (generated):
// Contract: errors.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: errors.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (e *NoConvergenceError) Error() string { return "no convergence: " + e.Reason }

// Is reports whether target is ErrNoConvergence.
// SVERIF contract (generated):
// Contract: errors.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: errors.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func (e *NoConvergenceError) Is(target error) bool { return target == ErrNoConvergence }
