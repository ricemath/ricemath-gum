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
		unary := func(fn func(T) (T, error)) func(T, T) (T, error) { return func(a, _ T) (T, error) { return fn(a) } }
		functions := map[string]func(T, T) (T, error){
			"type_b_rectangular": unary(TypeBRectangular[T]), "type_b_triangular": unary(TypeBTriangular[T]), "type_b_arcsine": unary(TypeBArcsine[T]),
			"type_b_trapezoidal": TypeBTrapezoidal[T], "type_b_curvilinear_trapezoidal": TypeBCurvilinearTrapezoidal[T],
		}
		y, err := functions[f[0]](a, b)
		summaryCheck(t, []T{y}, err, f[3], f[4], f[5], f[6], f[7], &report)
	}
	check(t, report.rows == 109)
	t.Logf("type_b %T: %+v", T(0), report)
}

func TestEffectiveDegreesOfFreedomReplay(t *testing.T) {
	welchReplay[float64](t)
	welchReplay[float32](t)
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

func TestEffectiveDegreesOfFreedomScaledOverflow(t *testing.T) {
	a, e := EffectiveDegreesOfFreedom([]float64{1e100, 1e100}, []float64{1, 1}, []float64{3, 3})
	check(t, e == nil)
	closeTo(t, a, 6, 96*float64(epsilon[float64]()))
	b, e := EffectiveDegreesOfFreedom([]float32{1e30, 1e30}, []float32{1, 1}, []float32{3, 3})
	check(t, e == nil)
	closeTo(t, float64(b), 6, 96*float64(epsilon[float32]()))
}

func TestSubnormalEffectiveDegrees(t *testing.T) {
	for _, nu := range []float64{math.SmallestNonzeroFloat64, math.Float64frombits(0x0010000000000000)} {
		got, err := EffectiveDegreesOfFreedom([]float64{1}, []float64{1}, []float64{nu})
		if err != nil || math.Float64bits(got) != math.Float64bits(nu) {
			t.Fatalf("nu=%g got=%g err=%v", nu, got, err)
		}
	}
	for _, nu := range []float32{math.SmallestNonzeroFloat32, math.Float32frombits(0x00800000)} {
		got, err := EffectiveDegreesOfFreedom([]float32{1}, []float32{1}, []float32{nu})
		if err != nil || math.Float32bits(got) != math.Float32bits(nu) {
			t.Fatalf("nu=%g got=%g err=%v", nu, got, err)
		}
	}
}
