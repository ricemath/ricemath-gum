package gum

import (
	"errors"
	"math"
	"testing"
)

func secondOrderReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "second_order_standard_uncertainty", func(v string, n int, a []T) (T, error) {
		return SecondOrderStandardUncertainty(jetModel[T](v), a[:n], a[n:], make([]Jet[T], n))
	})
	t.Logf("second_order_standard_uncertainty %T: %+v", T(0), r)
	if r.rows != 15 || r.errorRows != 3 || r.xRows != 6 {
		t.Errorf("counts: %+v", r)
	}
}

func TestSecondOrderStandardUncertaintyReplay(t *testing.T) {
	secondOrderReplay[float64](t)
	secondOrderReplay[float32](t)
}

func secondOrderProperties[T Float](t *testing.T) {
	t.Helper()
	x, u, work := []T{1, 2, 3}, []T{0.1, 0.2, 0.3}, make([]Jet[T], 3)
	got, err := SecondOrderStandardUncertainty(jetModel[T]("linear"), x, u, work)
	if err != nil {
		t.Fatal(err)
	}
	first, err := CombinedStandardUncertainty([]T{1, 2, -3}, u)
	if err != nil {
		t.Fatal(err)
	}
	closeTo(t, float64(got), float64(first), float64(16*epsilon[T]()*abs(first)))
	got, err = SecondOrderStandardUncertainty(jetModel[T]("product2"), []T{0, 0}, []T{0.5, 2}, work[:2])
	if err != nil {
		t.Fatal(err)
	}
	closeTo(t, float64(got), 1, float64(4*epsilon[T]()))
	got, err = SecondOrderStandardUncertainty(jetModel[T]("product2"), []T{2, -3}, []T{0.1, 0.4}, work[:2])
	if err != nil || got < T(math.Sqrt(9*0.01+4*0.16)) {
		t.Fatalf("second-order floor: %g %v", got, err)
	}
	_, err = SecondOrderStandardUncertainty(jetModel[T]("linear"), x, u[:2], work)
	wantInvalid(t, err, "u")
	_, err = SecondOrderStandardUncertainty(jetModel[T]("log_ratio"), []T{-1, 2, 1}, u, work)
	if !errors.Is(err, ErrNoValue) {
		t.Fatalf("log domain: %v", err)
	}
}

func TestSecondOrderStandardUncertaintyRouteP(t *testing.T) {
	secondOrderProperties[float64](t)
	secondOrderProperties[float32](t)
}

func secondOrderInvalid[T Float](t *testing.T) {
	t.Helper()
	calls := 0
	model := ModelFunc[Jet[T]](func(x []Jet[T]) Jet[T] { calls++; return x[0].Sub(x[0].Powi(3)) })
	for _, c := range []struct {
		x, u []T
		n    int
		name string
	}{
		{nil, nil, 0, "x"},
		{[]T{T(math.NaN())}, nil, 0, "x"},
		{[]T{0}, nil, 0, "u"},
		{[]T{0}, []T{-1}, 0, "u"},
		{[]T{0}, []T{T(math.Inf(1))}, 0, "u"},
		{[]T{0}, []T{1}, 0, "work"},
	} {
		_, err := SecondOrderStandardUncertainty(model, c.x, c.u, make([]Jet[T], c.n))
		wantInvalid(t, err, c.name)
	}
	if calls != 0 {
		t.Fatal("invalid input evaluated model")
	}
	_, err := SecondOrderStandardUncertainty(model, []T{0}, []T{1}, make([]Jet[T], 1))
	if !errors.Is(err, ErrNoValue) {
		t.Fatalf("negative variance: %v", err)
	}
}

func TestSecondOrderStandardUncertaintyInvalidOrderAndNegativeVariance(t *testing.T) {
	secondOrderInvalid[float64](t)
	secondOrderInvalid[float32](t)
}
