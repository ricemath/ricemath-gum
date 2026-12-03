package gum

import (
	"math"
	"strconv"
	"strings"
	"testing"
)

func jetModel[T Float](name string) Model[Jet[T]] {
	return ModelFunc[Jet[T]](func(x []Jet[T]) Jet[T] { return modelValue(name, x) })
}

func (d Derivatives[T]) field(name string) T {
	return map[string]T{
		"value": d.Value, "d_i": d.DI, "d_j": d.DJ, "d_ii": d.DIi, "d_ij": d.DIj,
		"d_jj": d.DJj, "d_iii": d.DIii, "d_iij": d.DIij, "d_ijj": d.DIjj, "d_jjj": d.DJjj,
	}[name]
}

func replayMixed[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "mixed_derivatives", func(v string, _ int, a []T) (T, error) {
		p := strings.Split(v, "/")
		i, _ := strconv.Atoi(p[1][1:])
		j, _ := strconv.Atoi(p[2][1:])
		d, err := MixedDerivatives(jetModel[T](p[0]), a, i, j, make([]Jet[T], len(a)))
		return d.field(p[3]), err
	})
	t.Logf("mixed_derivatives %T: %+v", T(0), r)
	if r.rows != 344 || r.errorRows != 4 {
		t.Errorf("counts: %+v", r)
	}
}

func TestJetReplayMixedDerivativesBothTypes(t *testing.T) {
	replayMixed[float64](t)
	replayMixed[float32](t)
}

func jetProperties[T Float](t *testing.T) {
	t.Helper()
	work := make([]Jet[T], 5)
	d, err := MixedDerivatives(jetModel[T]("product2"), []T{2, 3}, 0, 1, work[:2])
	if err != nil {
		t.Fatal(err)
	}
	for _, p := range []struct{ got, want T }{
		{d.DI, 3},
		{d.DJ, 2},
		{d.DIj, 1},
		{d.DIi, 0},
		{d.DJj, 0},
		{d.DIii, 0},
		{d.DIij, 0},
		{d.DIjj, 0},
		{d.DJjj, 0},
	} {
		bitsEq(t, p.got, p.want)
	}
	d, err = MixedDerivatives(jetModel[T]("square"), []T{1.5}, 0, 0, work[:1])
	if err != nil {
		t.Fatal(err)
	}
	bitsEq(t, d.DI, 3)
	bitsEq(t, d.DIi, 2)
	bitsEq(t, d.DIii, 0)
	a, b := Jet[T]{}.Constant(1), Jet[T]{}.Constant(1)
	a.Coefficients[1], b.Coefficients[2] = 1, 1
	for k, w := range []T{1, 1, 1, 0, 1, 0, 0, 0, 0, 0} {
		bitsEq(t, a.Mul(b).Coefficients[k], w)
	}
	for _, c := range []struct {
		x       []T
		i, j, n int
		name    string
	}{{[]T{2}, 1, 0, 1, "i"}, {nil, 0, 0, 0, "x"}, {[]T{2, 3}, 0, 2, 2, "j"}, {[]T{2, 3}, 0, 1, 1, "work"}} {
		_, err := MixedDerivatives(jetModel[T]("product2"), c.x, c.i, c.j, work[:c.n])
		wantInvalid(t, err, c.name)
	}
	z := Jet[T]{}.Constant(0)
	z.Coefficients[1] = 1
	for n := range int32(4) {
		for q, idx := range []int{0, 1, 3, 6} {
			want := T(0)
			if int(n) == q {
				want = 1
			}
			bitsEq(t, z.Powi(n).Coefficients[idx], want)
		}
	}
}

func TestJetAlgebraAndModelProperties(t *testing.T) {
	jetProperties[float64](t)
	jetProperties[float32](t)
}

func replayModelValue[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "model_value", func(v string, _ int, x []T) (T, error) {
		d, err := MixedDerivatives(jetModel[T](v), x, 0, 0, make([]Jet[T], len(x)))
		if err != nil {
			return 0, err
		}
		want := modelValue[Plain[T]](v, plainAll(x)).V
		if math.Abs(float64(d.Value-want)) > 8*float64(epsilon[T]())*math.Abs(float64(want)) {
			t.Errorf("%s: value %g want %g", v, d.Value, want)
		}
		var p, m []float64
		for _, e := range x {
			p, m = append(p, float64(e)), append(m, float64(e))
		}
		h := 1e-5 * math.Max(math.Abs(p[0]), 1)
		p[0] += h
		m[0] -= h
		est := (modelValue[Plain[float64]](v, plainAll(p)).V - modelValue[Plain[float64]](v, plainAll(m)).V) / (2 * h)
		if math.Abs(float64(d.DI)-est) > 1e-3*(1+math.Abs(est)) {
			t.Errorf("%s: d_i %g estimate %g", v, d.DI, est)
		}
		return d.Value, nil
	})
	t.Logf("model_value %T: %+v", T(0), r)
	if r.rows != 29 || r.errorRows != 0 {
		t.Errorf("counts: %+v", r)
	}
}

func TestJetModelValueReplay(t *testing.T) {
	replayModelValue[float64](t)
	replayModelValue[float32](t)
}

func TestMixedDerivativesPartialsAreSymmetric(t *testing.T) {
	x, work := []float64{100, 0.5, 2}, make([]Jet[float64], 3)
	a, e1 := MixedDerivatives(jetModel[float64]("decay"), x, 1, 2, work)
	b, e2 := MixedDerivatives(jetModel[float64]("decay"), x, 2, 1, work)
	if e1 != nil || e2 != nil {
		t.Fatal(e1, e2)
	}
	closeTo(t, a.DIij, b.DIjj, 1e-12*math.Abs(a.DIij))
	closeTo(t, a.DIj, b.DIj, 1e-12*math.Abs(a.DIj))
}
