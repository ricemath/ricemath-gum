package gum

import (
	"math"
	"testing"
)

func welchReplay[T Float](t *testing.T) {
	t.Helper()
	r := replayThreeSlices(t, "effective_degrees_of_freedom", EffectiveDegreesOfFreedom[T])
	check(t, r.rows == 27 && r.errorRows == 7)
	t.Logf("welch %T: %+v", T(0), r)
	r = replayUnary(t, "type_b_degrees_of_freedom", TypeBDegreesOfFreedom[T])
	check(t, r.rows == 14 && r.errorRows == 4)
	t.Logf("type B degrees %T: %+v", T(0), r)
	var report replayReport
	for _, f := range summaryData[T](t, "type_b", true) {
		a, b := T(number(t, f[1])), T(number(t, f[2]))
		var y T
		var err error
		switch f[0] {
		case "type_b_rectangular":
			y, err = TypeBRectangular(a)
		case "type_b_triangular":
			y, err = TypeBTriangular(a)
		case "type_b_arcsine":
			y, err = TypeBArcsine(a)
		case "type_b_trapezoidal":
			y, err = TypeBTrapezoidal(a, b)
		case "type_b_curvilinear_trapezoidal":
			y, err = TypeBCurvilinearTrapezoidal(a, b)
		default:
			t.Fatal(f[0])
		}
		summaryCheck(t, []T{y}, err, f[3], f[4], f[5], f[6], f[7], &report)
	}
	check(t, report.rows == 109)
	t.Logf("type_b %T: %+v", T(0), report)
}

func welchProperties[T Float](t *testing.T) {
	t.Helper()
	y, err := EffectiveDegreesOfFreedom([]T{2}, []T{0.5}, []T{7})
	check(t, err == nil)
	bitsEq(t, y, T(7))
	c, u, nu := []T{1, -2, 3}, []T{0.5, 1, 2}, []T{3, 8, 20}
	base, err := EffectiveDegreesOfFreedom(c, u, nu)
	check(t, err == nil && base >= 3 && base <= 31)
	for i := range c {
		c[i] *= 0x1p60
	}
	y, err = EffectiveDegreesOfFreedom(c, u, nu)
	check(t, err == nil)
	closeTo(t, float64(y), float64(base), 16*float64(epsilon[T]()*base))
	y, err = EffectiveDegreesOfFreedom(c, u, []T{T(math.Inf(1)), T(math.Inf(1)), T(math.Inf(1))})
	check(t, err == nil && math.IsInf(float64(y), 1))
	y, err = TypeBDegreesOfFreedom(T(0.5))
	check(t, err == nil)
	bitsEq(t, y, T(2))
	y, err = TypeBDegreesOfFreedom(T(0))
	check(t, err == nil && math.IsInf(float64(y), 1))
	_, err = TypeBDegreesOfFreedom(T(-0.5))
	check(t, errorMatches("InvalidInput:relative_uncertainty", err))
	large := T(1e30)
	if !is32[T]() {
		large = fromF64[T](1e100)
	}
	y, err = EffectiveDegreesOfFreedom([]T{large, large}, []T{1, 1}, []T{3, 3})
	check(t, err == nil)
	closeTo(t, float64(y), 6, 96*float64(epsilon[T]()))
	for _, a := range []T{0, 1, T(math.MaxFloat32), T(math.SmallestNonzeroFloat32 * 0x1p23)} {
		rect, _ := TypeBRectangular(a)
		tri, _ := TypeBTriangular(a)
		end, _ := TypeBTrapezoidal(a, 1)
		start, _ := TypeBTrapezoidal(a, 0)
		curved, _ := TypeBCurvilinearTrapezoidal(a, 0)
		for i, v := range []T{end, start, curved} {
			want := []T{rect, tri, rect}[i]
			closeTo(t, float64(v), float64(want), 16*float64(epsilon[T]())*float64(a))
		}
		var prev, prevC T
		for _, ratio := range []T{0, 0.1, 0.5, 1} {
			next, _ := TypeBTrapezoidal(a, ratio)
			nextC, _ := TypeBCurvilinearTrapezoidal(a, a*ratio)
			check(t, next >= prev && nextC >= prevC)
			prev, prevC = next, nextC
		}
	}
}

func TestEffectiveDegreesOfFreedomReplay(t *testing.T) {
	welchReplay[float64](t)
	welchReplay[float32](t)
}
func TestEffectiveDegreesOfFreedomProperties(t *testing.T) {
	welchProperties[float64](t)
	welchProperties[float32](t)
}
func TestEffectiveDegreesOfFreedomInputChecks(t *testing.T) {
	for _, tt := range []struct {
		c, u, nu []float64
		name     string
	}{{[]float64{math.NaN()}, nil, nil, "c"}, {[]float64{math.MaxFloat64}, []float64{-1}, []float64{0}, "u"}, {[]float64{0}, []float64{0}, []float64{math.NaN()}, "nu"}} {
		_, err := EffectiveDegreesOfFreedom(tt.c, tt.u, tt.nu)
		check(t, errorMatches("InvalidInput:"+tt.name, err))
	}
}
