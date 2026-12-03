package gum

import (
	"math"
	"testing"
)

func studentReplay[T Float](t *testing.T, rows, xRows int) {
	t.Helper()
	for _, c := range []struct {
		name          string
		f             func(T, T) (T, error)
		rows, errs, x int
	}{
		{"student_t_cdf", StudentTCdf[T], rows, 5, xRows},
		{"student_t_quantile", StudentTQuantile[T], 216, 6, 210},
	} {
		r := replayBinary(t, c.name, c.f)
		t.Logf("%s %T: %+v", c.name, T(0), r)
		check(t, r.rows == c.rows && r.errorRows == c.errs && r.xRows == c.x)
	}
}

func TestStudentTCdfStudentTQuantileReplay(t *testing.T) {
	studentReplay[float64](t, 265, 258)
	studentReplay[float32](t, 253, 246)
}

func studentProperties[T Float](t *testing.T, factor float64, last int) {
	t.Helper()
	cdf := func(x, nu float64) float64 {
		y, err := StudentTCdf(T(x), T(nu))
		check(t, err == nil)
		return float64(y)
	}
	for _, nu := range []float64{0.5, 1, 3, 1e6} {
		bitsEq(t, cdf(0, nu), 0.5)
	}
	for _, x := range []float64{-50, -1, 0.3, 2} {
		w := 0.5 + math.Atan(x)/math.Pi
		closeTo(t, cdf(x, 1), w, 1e-13*factor*math.Abs(w))
	}
	for _, x := range []float64{-3, -0.5, 0.5, 3} {
		w := 0.5 + x/(2*math.Sqrt(2+x*x))
		closeTo(t, cdf(x, 2), w, 1e-13*factor*math.Abs(w))
	}
	for _, nu := range []float64{1.5, 4, 30} {
		for _, x := range []float64{0.2, 1.5, 7} {
			closeTo(t, cdf(x, nu)+cdf(-x, nu), 1, float64(8*epsilon[T]()))
		}
	}
	for _, nu := range []T{0.7, 3, 25} {
		for _, x := range []T{-40, -3, -0.25} {
			p, err := StudentTCdf(x, nu)
			check(t, err == nil)
			back, err := StudentTQuantile(p, nu)
			check(t, err == nil)
			closeTo(t, float64(back), float64(x), 1e-11*factor*math.Abs(float64(x)))
		}
		for k := 2; k <= last; k++ {
			p := T(math.Ldexp(1, -k))
			a, e1 := StudentTQuantile(p, nu)
			b, e2 := StudentTQuantile(1-p, nu)
			check(t, e1 == nil && e2 == nil)
			bitsEq(t, -a, b)
		}
	}
	closeTo(t, cdf(1.5, 1e7), math.Erfc(-1.5/math.Sqrt2)/2, 1e-7*factor)
	_, err := StudentTCdf(T(0), T(math.Inf(1)))
	wantInvalid(t, err, "nu")
	_, err = StudentTQuantile(T(0.5), T(math.Inf(1)))
	wantInvalid(t, err, "nu")
}

func studentValidation[T Float](t *testing.T) {
	t.Helper()
	for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := StudentTCdf(T(math.Inf(1)), T(bad))
		wantInvalid(t, err, "nu")
		_, err = StudentTCdf(T(math.NaN()), T(bad))
		wantInvalid(t, err, "t")
		_, err = StudentTQuantile(T(0), T(bad))
		wantInvalid(t, err, "p")
		_, err = StudentTQuantile(T(0.5), T(bad))
		wantInvalid(t, err, "nu")
	}
	for _, c := range []struct{ x, w float64 }{{math.Inf(-1), 0}, {math.Inf(1), 1}} {
		y, err := StudentTCdf(T(c.x), T(1))
		check(t, err == nil)
		bitsEq(t, y, T(c.w))
	}
	y, err := StudentTQuantile(T(0.5), T(1))
	check(t, err == nil)
	bitsEq(t, y, T(0))
}

func TestStudentTCdfStudentTQuantileProperties(t *testing.T) {
	studentProperties[float64](t, 1, 30)
	studentProperties[float32](t, 1e6, 24)
	studentValidation[float64](t)
	studentValidation[float32](t)
}
