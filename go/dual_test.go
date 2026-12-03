package gum

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func bitsEq[T Float](t *testing.T, got, want T) {
	t.Helper()
	if math.Float64bits(float64(got)) != math.Float64bits(float64(want)) {
		t.Errorf("got %g want %g", got, want)
	}
}

func dualModel[T Float](name string) Model[Dual[T]] {
	return ModelFunc[Dual[T]](func(x []Dual[T]) Dual[T] { return modelValue(name, x) })
}

func replaySensitivity[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "sensitivity_coefficients", func(v string, _ int, a []T) (T, error) {
		work, c := make([]Dual[T], len(a)), make([]T, len(a))
		y, err := SensitivityCoefficients(dualModel[T](v), a, work, c)
		if err != nil {
			return 0, err
		}
		field := v[strings.LastIndex(v, "/")+1:]
		if field == "y" {
			bitsEq(t, y, modelValue[Plain[T]](v, plainAll(a)).V)
			return y, nil
		}
		i, perr := strconv.Atoi(field[1:])
		if perr != nil {
			t.Fatalf("field %s", field)
		}
		return c[i], nil
	})
	t.Logf("sensitivity_coefficients %T: %+v", T(0), r)
	if r.rows != 109 || r.errorRows != 3 {
		t.Errorf("counts: %+v", r)
	}
}

func plainAll[T Float](a []T) []Plain[T] {
	out := make([]Plain[T], len(a))
	for i, v := range a {
		out[i] = Plain[T]{V: v}
	}
	return out
}

func TestDualReplaySensitivityCoefficientsF64(t *testing.T) { replaySensitivity[float64](t) }
func TestDualReplaySensitivityCoefficientsF32(t *testing.T) { replaySensitivity[float32](t) }

func dualProperties[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		model string
		x, c  []T
	}{{"linear", []T{1, 2, 3}, []T{1, 2, -3}}, {"product2", []T{2, -3}, []T{-3, 2}}} {
		work, got := make([]Dual[T], len(c.x)), make([]T, len(c.x))
		y, err := SensitivityCoefficients(dualModel[T](c.model), c.x, work, got)
		if err != nil {
			t.Fatal(err)
		}
		bitsEq(t, y, modelValue[Plain[T]](c.model, plainAll(c.x)).V)
		for i := range got {
			bitsEq(t, got[i], c.c[i])
		}
	}
	a, b := Dual[T]{V: 2, Derivative: 1}, Dual[T]{V: 3}
	rec := Dual[T]{V: 1}.Div(a)
	for _, p := range []struct{ got, want T }{
		{a.Mul(b).V, 6},
		{a.Mul(b).Derivative, 3},
		{rec.V, 0.5},
		{rec.Derivative, -0.25},
		{a.Add(b).Derivative, 1},
		{a.Sub(b).Derivative, 1},
		{a.Neg().Derivative, -1},
		{T(a.Value()), 2},
		{a.Powi(0).V, 1},
		{a.Powi(0).Derivative, 0},
		{a.Powi(-2).Derivative, -0.25},
		{Dual[T]{V: 1, Derivative: 1}.Powi(math.MinInt32).Derivative, T(math.MinInt32)},
	} {
		bitsEq(t, p.got, p.want)
	}
	g := splitMix64{state: 42}
	for range 32 {
		x, y := T(g.next()%64)/8, T(g.next()%64)/4
		l, r := Dual[T]{V: x, Derivative: 2}, Dual[T]{V: y, Derivative: -3}
		bitsEq(t, l.Add(r).V, x+y)
		bitsEq(t, l.Add(r).Derivative, -1)
		bitsEq(t, l.Mul(r).Derivative, 2*y-3*x)
	}
}

func TestDualAlgebraAndSensitivityCoefficients(t *testing.T) {
	dualProperties[float64](t)
	dualProperties[float32](t)
}

func wantInvalid(t *testing.T, err error, name string) {
	t.Helper()
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != name {
		t.Errorf("want InvalidInput %s, got %v", name, err)
	}
}

func dualErrors[T Float](t *testing.T) {
	t.Helper()
	first, work, c := dualModel[T]("first"), make([]Dual[T], 1), make([]T, 1)
	inf := T(math.Inf(1))
	for _, x := range [][]T{nil, {T(math.NaN())}, {inf}, {-inf}} {
		_, err := SensitivityCoefficients(first, x, nil, nil)
		wantInvalid(t, err, "x")
	}
	for _, n := range []int{0, 2} {
		_, err := SensitivityCoefficients(first, []T{1}, make([]Dual[T], n), nil)
		wantInvalid(t, err, "work")
		_, err = SensitivityCoefficients(first, []T{1}, work, make([]T, n))
		wantInvalid(t, err, "c")
	}
	max := fromF64[T](math.MaxFloat64)
	if is32[T]() {
		max = fromF64[T](math.MaxFloat32)
	}
	root := ModelFunc[Dual[T]](func(x []Dual[T]) Dual[T] { return x[0].Sqrt() })
	if _, err := SensitivityCoefficients(dualModel[T]("square"), []T{max}, work, c); !errors.Is(err, ErrNoValue) {
		t.Errorf("square: %v", err)
	}
	if _, err := SensitivityCoefficients(root, []T{0}, work, c); !errors.Is(err, ErrNoValue) {
		t.Errorf("root: %v", err)
	}
}

func TestDualErrorsAndSensitivityCoefficientsValidationOrder(t *testing.T) {
	dualErrors[float64](t)
	dualErrors[float32](t)
}
