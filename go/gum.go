package gum

// Version is the version of the Rust crate ported by this package.
// SVERIF contract (generated):
// Contract: gum.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: gum.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
const Version = "0.1.2"

// Float is the floating-point type used by the public API.
// SVERIF contract (generated):
// Contract: gum.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: gum.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type Float interface{ ~float32 | ~float64 }
