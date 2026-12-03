package gum

import (
	"math"
	"strconv"
	"strings"
	"testing"
)

func mixed[S Scalar[S]](x []S) S {
	var k S
	if len(x) != 2 {
		return k.From(math.NaN())
	}
	a, b := x[0], x[1]
	return a.Exp().Add(b.Ln()).Sub(a.Sin().Mul(b.Cos())).Div(a.Sqrt()).Add(k.From(2).Mul(b.Powi(3))).Sub(a.Neg())
}

func TestScalarPlainValuesUseTheFloatOperations(t *testing.T) {
	a, b := 0.7, 1.3
	power := 3.0
	want := (math.Exp(a)+math.Log(b)-math.Sin(a)*math.Cos(b))/math.Sqrt(a) + 2*math.Pow(b, power) + a
	got := ModelFunc[Plain[float64]](mixed[Plain[float64]]).EvalFloat([]float64{a, b})
	if math.Float64bits(got) != math.Float64bits(want) {
		t.Errorf("mixed got %g want %g", got, want)
	}
	if !isFinite(mixed([]Plain[float32]{{V: 0.5}, {V: 2}}).Value()) {
		t.Error("float32 mixed is not finite")
	}
	var p Plain[float32]
	if math.Float32bits(float32(p.Constant(3.5).Value())) != math.Float32bits(3.5) {
		t.Error("constant changed")
	}
	if !math.IsNaN(mixed([]Plain[float64]{{V: 1}}).Value()) {
		t.Error("wrong arity must give NaN")
	}
	var _ Model[Plain[float64]] = ModelFunc[Plain[float64]](mixed[Plain[float64]])
}

func TestReplayModelAndRNG(t *testing.T) {
	replayModels[float64](t)
	replayModels[float32](t)
	a, b := splitMix64{7}, splitMix64{7}
	if a.next() != b.next() {
		t.Error("not deterministic")
	}
	c := splitMix64{8}
	if a.next() == c.next() {
		t.Error("seeds did not differ")
	}
}

func replayModels[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "model_value", func(v string, _ int, a []T) (T, error) {
		x := make([]Plain[T], len(a))
		for i, v := range a {
			x[i] = Plain[T]{V: v}
		}
		return T(modelValue(v, x).Value()), nil
	})
	t.Logf("models: %+v", r)
	if r.rows != 29 || r.errorRows != 0 || r.xRows != 0 {
		t.Errorf("models: %+v", r)
	}
	r = replay(t, "splitmix64", func(v string, _ int, _ []T) (T, error) {
		parts := strings.Split(v, "/")
		seed, err := strconv.ParseUint(parts[0][1:], 10, 64)
		if err != nil {
			t.Fatal(err)
		}
		index, q := integer(t, parts[1][1:]), integer(t, parts[2][1:])
		g := splitMix64{seed}
		var output uint64
		for i := 0; i <= index; i++ {
			output = g.next()
		}
		return fromU32[T](uint32((output >> (16 * q)) & 0xFFFF)), nil
	})
	t.Logf("rng: %+v", r)
	if r.rows != 48 {
		t.Errorf("rng: %+v", r)
	}
}

func TestScalarFloatHelpers(t *testing.T) {
	testFloatHelpers[float64](t)
	testFloatHelpers[float32](t)
}

func testFloatHelpers[T Float](t *testing.T) {
	t.Helper()
	nan := fromF64[T](math.NaN())
	negzero := fromF64[T](math.Copysign(0, -1))
	if !isNaN(fmin(T(1), nan)) || !isNaN(fmax(T(1), nan)) || fmin(nan, T(1)) != 1 || fmax(nan, T(1)) != 1 {
		t.Error("NaN min/max rule")
	}
	if !math.Signbit(toF64(fmin(T(0), negzero))) || !math.Signbit(toF64(fmax(T(0), negzero))) {
		t.Error("equal values select second operand")
	}
	got := []T{floor(T(1.5)), abs(T(-2)), sqrt(T(4)), exp(T(0)), expm1(T(0)), ln(T(1)), ln1p(T(0)), sin(T(0)), cos(T(0)), powi(T(2), 3), powf(T(2), T(3)), erf(T(0)), erfc(T(0)), lnGamma(T(1))}
	want := []float64{1, 2, 2, 1, 0, 0, 0, 0, 1, 8, 8, 0, 1, 0}
	for i, v := range got {
		closeTo(t, float64(v), want[i], 0)
	}
}
