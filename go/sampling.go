package gum

import "math"

// RandomSource supplies uniform 64-bit words; NextU64 has no units or errors.
// SVERIF contract (generated):
// Contract: sampling.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: sampling.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type RandomSource interface {
	// NextU64 returns the next uniform word of dimensionless bits, without errors.
	NextU64() uint64
}

// DistributionKind selects a sampling formula; it is dimensionless and has no errors.
// SVERIF contract (generated):
// Contract: sampling.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: sampling.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type DistributionKind uint8

const (
	// DistributionNormal selects mean + standard_deviation Z, with Z standard normal.
	DistributionNormal DistributionKind = iota
	// DistributionRectangular selects lower + (upper-lower) U.
	DistributionRectangular
	// DistributionTriangular selects the inverse triangular CDF with the given mode.
	DistributionTriangular
	// DistributionArcsine selects mid + half sin(pi (U-1/2)).
	DistributionArcsine
	// DistributionStudentT selects mean + scale Z/sqrt(2 Gamma(nu/2)/nu).
	DistributionStudentT
)

// Distribution holds a sampling formula and its parameters, in input units except
// dimensionless DegreesOfFreedom. Sample validates fields and reports errors.
// SVERIF contract (generated):
// Contract: sampling.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: sampling.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type Distribution[T Float] struct {
	Kind                    DistributionKind
	Mean, StandardDeviation T
	Lower, Mode, Upper      T
	Scale, DegreesOfFreedom T
}

// NewNormal constructs mean + standardDeviation Z in input units.
// Sample reports nonfinite mean or negative/nonfinite standardDeviation.
// SVERIF contract (generated):
// Contract: sampling.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: sampling.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func NewNormal[T Float](mean, standardDeviation T) Distribution[T] {
	return Distribution[T]{Kind: DistributionNormal, Mean: mean, StandardDeviation: standardDeviation}
}

// NewRectangular constructs lower + (upper-lower) U in input units.
// Sample reports nonfinite bounds or upper <= lower.
// SVERIF contract (generated):
// Contract: sampling.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: sampling.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func NewRectangular[T Float](lower, upper T) Distribution[T] {
	return Distribution[T]{Kind: DistributionRectangular, Lower: lower, Upper: upper}
}

// NewTriangular constructs the inverse triangular CDF in input units.
// Sample reports nonfinite fields, mode outside the bounds, or upper <= lower.
// SVERIF contract (generated):
// Contract: sampling.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: sampling.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func NewTriangular[T Float](lower, mode, upper T) Distribution[T] {
	return Distribution[T]{Kind: DistributionTriangular, Lower: lower, Mode: mode, Upper: upper}
}

// NewArcsine constructs mid + half sin(pi (U-1/2)) in input units.
// Sample reports nonfinite bounds or upper <= lower.
// SVERIF contract (generated):
// Contract: sampling.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: sampling.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func NewArcsine[T Float](lower, upper T) Distribution[T] {
	return Distribution[T]{Kind: DistributionArcsine, Lower: lower, Upper: upper}
}

// NewStudentT constructs mean + scale Z/sqrt(2 Gamma(nu/2)/nu) in input units.
// nu is dimensionless. Sample reports nonfinite fields, scale < 0, or nu <= 0.
// SVERIF contract (generated):
// Contract: sampling.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: sampling.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
func NewStudentT[T Float](mean, scale, degreesOfFreedom T) Distribution[T] {
	return Distribution[T]{Kind: DistributionStudentT, Mean: mean, Scale: scale, DegreesOfFreedom: degreesOfFreedom}
}

// UniformOpen maps the top 52 (float64) or 23 (float32) bits to (k+1/2)/2^n.
// Every word gives an exact dimensionless result strictly in (0,1), without errors.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/sampling/fn.uniform_open.html
// Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/sampling.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func UniformOpen[T Float](bits uint64) T {
	shift, factor := uint(12), fromF64[T](0x1p-52)
	if is32[T]() {
		shift, factor = 41, fromF64[T](0x1p-23)
	}
	shifted := bits >> shift
	low, high := T(uint32(shifted&0xffffffff)), T(uint32(shifted>>32))
	return T(T(T(high*fromF64[T](0x1p32))+low)+0.5) * factor
}

func sampleNormal[T Float](rng RandomSource) T {
	u1, u2 := UniformOpen[T](rng.NextU64()), UniformOpen[T](rng.NextU64())
	r := sqrt(-T(2 * ln(u1)))
	return r * cos(T(T(2*fromF64[T](math.Pi))*u2))
}

func sampleGamma[T Float](alpha T, rng RandomSource) (T, error) {
	if alpha < 1 {
		g, err := sampleGamma(alpha+1, rng)
		if err != nil {
			return 0, err
		}
		u := UniformOpen[T](rng.NextU64())
		return g * powf(u, T(1)/alpha), nil
	}
	d := alpha - T(T(1)/3)
	c := T(1) / sqrt(T(9*d))
	for range 1000 {
		z := sampleNormal[T](rng)
		v := T(1) + T(c*z)
		if v <= 0 {
			continue
		}
		v = T(v*v) * v
		u := UniformOpen[T](rng.NextU64())
		if ln(u) < T(T(T(T(T(0.5*z)*z)+d)-T(d*v))+T(d*ln(v))) {
			return d * v, nil
		}
	}
	return 0, &NoConvergenceError{Reason: "gamma sampler exceeded 1000 rounds"}
}

func sampleBounds[T Float](lower, upper T) error {
	if err := checkAllFinite("upper", []T{upper}); err != nil {
		return err
	}
	if upper <= lower {
		return invalid("upper", "must be greater than lower")
	}
	return nil
}

func validateDistribution[T Float](d Distribution[T]) error {
	switch d.Kind {
	case DistributionNormal, DistributionStudentT:
		if err := checkAllFinite("mean", []T{d.Mean}); err != nil {
			return err
		}
		if d.Kind == DistributionNormal {
			return checkAllNonNegative("standard_deviation", []T{d.StandardDeviation})
		}
		if err := checkAllNonNegative("scale", []T{d.Scale}); err != nil {
			return err
		}
		if err := checkAllFinite("degrees_of_freedom", []T{d.DegreesOfFreedom}); err != nil {
			return err
		}
		if d.DegreesOfFreedom <= 0 {
			return invalid("degrees_of_freedom", "must be positive")
		}
	case DistributionRectangular, DistributionTriangular, DistributionArcsine:
		if err := checkAllFinite("lower", []T{d.Lower}); err != nil {
			return err
		}
		if d.Kind == DistributionTriangular {
			if err := checkAllFinite("mode", []T{d.Mode}); err != nil {
				return err
			}
			if d.Mode < d.Lower || d.Mode > d.Upper {
				return invalid("mode", "must lie between lower and upper")
			}
		}
		return sampleBounds(d.Lower, d.Upper)
	default:
		return invalid("kind", "unknown distribution kind")
	}
	return nil
}

// Sample draws using Box-Muller, inverse CDFs, or the Marsaglia-Tsang gamma method.
// Results share the distribution's input unit. InvalidInputError names the first
// invalid parameter; NoConvergenceError reports 1000 rejected gamma proposals;
// NoValueError reports a nonfinite sample. Validation consumes no random words.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/sampling/fn.sample.html
// Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/sampling.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func Sample[T Float](distribution Distribution[T], rng RandomSource) (T, error) {
	if err := validateDistribution(distribution); err != nil {
		return 0, err
	}
	d := distribution
	switch d.Kind {
	case DistributionNormal:
		return value(d.Mean + T(d.StandardDeviation*sampleNormal[T](rng)))
	case DistributionStudentT:
		z := sampleNormal[T](rng)
		g, err := sampleGamma(T(0.5*d.DegreesOfFreedom), rng)
		if err != nil {
			return 0, err
		}
		g = T(2 * g)
		t := z / sqrt(T(g/d.DegreesOfFreedom))
		return value(d.Mean + T(d.Scale*t))
	case DistributionRectangular, DistributionTriangular, DistributionArcsine:
		return value(sampleBounded(d, UniformOpen[T](rng.NextU64())))
	default:
		return 0, invalid("kind", "unknown distribution kind")
	}
}

func sampleBounded[T Float](d Distribution[T], u T) T {
	if d.Kind == DistributionRectangular {
		return d.Lower + T(T(d.Upper-d.Lower)*u)
	}
	if d.Kind == DistributionTriangular {
		fc := (d.Mode - d.Lower) / (d.Upper - d.Lower)
		if u < fc {
			return d.Lower + sqrt(T(T(u*T(d.Upper-d.Lower))*T(d.Mode-d.Lower)))
		}
		return d.Upper - sqrt(T(T(T(1-u)*T(d.Upper-d.Lower))*T(d.Upper-d.Mode)))
	}
	mid, half := T(0.5*T(d.Lower+d.Upper)), T(0.5*T(d.Upper-d.Lower))
	return mid + T(half*sin(T(fromF64[T](math.Pi)*T(u-0.5))))
}
