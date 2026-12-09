// Package gum provides measurement uncertainty by the GUM and its Monte Carlo
// supplement. It ports the Rust crate ricemath-gum in this repository.
// The package is unit-neutral: uncertainty has the unit of its quantity;
// sensitivity has the output unit divided by the input unit, correlation has
// no unit, and covariance has the product of the two quantities' units.
package gum

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.1"

// Float is the floating-point type used by the public API.
type Float interface{ ~float32 | ~float64 }
