package gum

import (
	"math"
	"testing"
)

func normalReplay[T Float](t *testing.T, cdfRows, quantileRows, xCdf, xQuantile int) {
	t.Helper()
	for _, c := range []struct {
		name            string
		f               func(T) (T, error)
		rows, errors, x int
	}{
		{"normal_cdf", NormalCdf[T], cdfRows, 1, xCdf},
		{"normal_quantile", NormalQuantile[T], quantileRows, 5, xQuantile},
	} {
		r := replay(t, c.name, func(_ string, _ int, a []T) (T, error) { return c.f(a[0]) })
		t.Logf("%s %T: %+v", c.name, T(0), r)
		if r.rows != c.rows || r.errorRows != c.errors || r.xRows != c.x {
			t.Errorf("counts: %+v", r)
		}
	}
}

func TestNormalCdfNormalQuantileReplay(t *testing.T) {
	normalReplay[float64](t, 24, 31, 21, 26)
	normalReplay[float32](t, 22, 28, 19, 23)
}

func normalProperties[T Float](t *testing.T, last int, tol float64, zs []float64) {
	t.Helper()
	y, err := NormalCdf(T(0))
	if err != nil {
		t.Fatal(err)
	}
	bitsEq(t, y, T(0.5))
	y, err = NormalQuantile(T(0.5))
	if err != nil {
		t.Fatal(err)
	}
	bitsEq(t, y, T(0))
	for _, z := range []T{0.1, 1, 3, 6} {
		a, e1 := NormalCdf(z)
		b, e2 := NormalCdf(-z)
		if e1 != nil || e2 != nil {
			t.Fatal(e1, e2)
		}
		closeTo(t, float64(a+b), 1, float64(4*epsilon[T]()))
	}
	for k := 2; k <= last; k++ {
		p := T(math.Ldexp(1, -k))
		a, e1 := NormalQuantile(1 - p)
		b, e2 := NormalQuantile(p)
		if e1 != nil || e2 != nil {
			t.Fatal(e1, e2)
		}
		bitsEq(t, a, -b)
	}
	for _, c := range []struct{ z, w float64 }{{math.Inf(-1), 0}, {math.Inf(1), 1}} {
		y, err = NormalCdf(T(c.z))
		if err != nil {
			t.Fatal(err)
		}
		bitsEq(t, y, T(c.w))
	}
	_, err = NormalCdf(T(math.NaN()))
	wantInvalid(t, err, "z")
	for _, p := range []float64{0, 1, -1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err = NormalQuantile(T(p))
		wantInvalid(t, err, "p")
	}
	for _, z := range zs {
		p, e1 := NormalCdf(T(z))
		back, e2 := NormalQuantile(p)
		if e1 != nil || e2 != nil {
			t.Fatal(e1, e2)
		}
		closeTo(t, float64(back), z, tol*math.Abs(z))
	}
}

func normalMonotonic[T Float](t *testing.T) {
	t.Helper()
	prevCDF, prevQuantile := T(0), T(math.Inf(-1))
	for i := 1; i < 100; i++ {
		c, e1 := NormalCdf(T(i)/5 - 10)
		q, e2 := NormalQuantile(T(i) / 100)
		if e1 != nil || e2 != nil || c < prevCDF || q <= prevQuantile {
			t.Fatalf("monotonic at %d: %v %v", i, e1, e2)
		}
		prevCDF, prevQuantile = c, q
	}
}

func TestNormalCdfNormalQuantileProperties(t *testing.T) {
	normalProperties[float64](t, 40, 1e-12, []float64{-30, -8, -2, -0.5})
	normalProperties[float32](t, 20, 1e-5, []float64{-8, -2, -0.5})
	normalMonotonic[float64](t)
	normalMonotonic[float32](t)
	y, err := NormalCdf(-37.0)
	if err != nil || y <= 0 {
		t.Fatalf("deep tail: %g %v", y, err)
	}
}
