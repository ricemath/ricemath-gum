package gum

import (
	"math"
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
	want := (math.Exp(a)+math.Log(b)-math.Sin(a)*math.Cos(b))/math.Sqrt(a) + 2*math.Pow(b, 3) + a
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
