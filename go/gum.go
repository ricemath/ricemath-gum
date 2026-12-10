package gum

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.1"

// Float is the floating-point type used by the public API.
type Float interface{ ~float32 | ~float64 }
