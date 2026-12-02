package gum

import "errors"

// ErrInvalidInput identifies an input outside its domain or with the wrong shape.
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue identifies valid inputs for which no finite result exists.
var ErrNoValue = errors.New("no value")

// ErrNoConvergence identifies an iteration that exhausted its limit.
var ErrNoConvergence = errors.New("no convergence")

// InvalidInputError describes an invalid argument.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError describes why valid inputs have no finite result.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }

// NoConvergenceError describes which iteration exhausted its limit.
type NoConvergenceError struct{ Reason string }

func (e *NoConvergenceError) Error() string { return "no convergence: " + e.Reason }

// Is reports whether target is ErrNoConvergence.
func (e *NoConvergenceError) Is(target error) bool { return target == ErrNoConvergence }
