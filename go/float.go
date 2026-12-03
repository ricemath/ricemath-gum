package gum

import "math"

// abs and floor are exact, as in Rust libm. sqrt is correctly rounded, also
// after conversion to float32. The other math wrappers use Go algorithms rather
// than Rust libm; float32 operations run in float64 before rounding. Agreement
// with Rust is checked within the unchanged fixture tolerances, not bitwise.
func is32[T Float]() bool { return T(1+0x1p-30) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}

func isFinite[T Float](x T) bool        { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func isNaN[T Float](x T) bool           { return math.IsNaN(float64(x)) }
func fromU32[T Float](n uint32) T       { return T(n) }
func toF64[T Float](x T) float64        { return float64(x) }
func abs[T Float](x T) T                { return T(math.Abs(float64(x))) }
func floor[T Float](x T) T              { return T(math.Floor(float64(x))) }
func sqrt[T Float](x T) T               { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T                { return T(math.Exp(float64(x))) }
func expm1[T Float](x T) T              { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T                 { return T(math.Log(float64(x))) }
func ln1p[T Float](x T) T               { return T(math.Log1p(float64(x))) }
func sin[T Float](x T) T                { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T                { return T(math.Cos(float64(x))) }
func powi[T Float](x T, n int32) T      { return T(math.Pow(float64(x), float64(n))) }
func powf[T Float](x, y T) T            { return T(math.Pow(float64(x), float64(y))) }
func erf[T Float](x T) T                { return T(math.Erf(float64(x))) }
func erfc[T Float](x T) T               { return T(math.Erfc(float64(x))) }
func lnGamma[T Float](x T) T            { v, _ := math.Lgamma(float64(x)); return T(v) }
func invalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }
func checkNotEmpty[T any](name string, s []T) error {
	if len(s) == 0 {
		return invalid(name, "must hold at least one value")
	}
	return nil
}

func checkLen[T any](name string, s []T, n int) error {
	if len(s) != n {
		return invalid(name, "has the wrong length")
	}
	return nil
}

func checkAllFinite[T Float](name string, s []T) error {
	for _, x := range s {
		if !isFinite(x) {
			return invalid(name, "each value must be finite")
		}
	}
	return nil
}

func checkAllNonNegative[T Float](name string, s []T) error {
	for _, x := range s {
		if !isFinite(x) || x < 0 {
			return invalid(name, "each value must be finite and at least 0")
		}
	}
	return nil
}

func value[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return v, nil
}
