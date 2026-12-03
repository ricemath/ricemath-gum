package gum

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

type sampleSource struct{ state uint64 }

func (s *sampleSource) NextU64() uint64 {
	s.state += 0x9e3779b97f4a7c15
	z := s.state
	z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9
	z = (z ^ (z >> 27)) * 0x94d049bb133111eb
	return z ^ (z >> 31)
}

func testDistribution[T Float](name string, a []T) Distribution[T] {
	switch name {
	case "normal":
		return NewNormal(a[0], a[1])
	case "rectangular":
		return NewRectangular(a[0], a[1])
	case "triangular":
		return NewTriangular(a[0], a[1], a[2])
	case "arcsine":
		return NewArcsine(a[0], a[1])
	case "student_t":
		return NewStudentT(a[0], a[1], a[2])
	default:
		panic("unknown distribution: " + name)
	}
}

func samplingReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "uniform_open", func(v string, _ int, _ []T) (T, error) {
		bits, err := strconv.ParseUint(v[1:], 10, 64)
		if err != nil {
			t.Fatal(err)
		}
		return UniformOpen[T](bits), nil
	})
	t.Logf("uniform_open %T: %+v", T(0), r)
	if r.rows != 20 || r.errorRows != 0 || r.xRows != 0 {
		t.Errorf("counts: %+v", r)
	}
	r = replay(t, "sample", func(v string, _ int, a []T) (T, error) {
		p := strings.Split(v, "/")
		seed, err := strconv.ParseUint(p[2][1:], 10, 64)
		if err != nil {
			t.Fatal(err)
		}
		index, err := strconv.Atoi(p[3][1:])
		if err != nil {
			t.Fatal(err)
		}
		rng := sampleSource{seed}
		d := testDistribution(p[0], a)
		var last T
		for i := 0; i <= index; i++ {
			last, err = Sample(d, &rng)
			if err != nil {
				return 0, err
			}
		}
		return last, nil
	})
	t.Logf("sample %T: %+v", T(0), r)
	if r.rows != 188 || r.errorRows != 8 || r.xRows != 180 {
		t.Errorf("counts: %+v", r)
	}
}

func TestUniformOpenSampleReplay(t *testing.T) {
	samplingReplay[float64](t)
	samplingReplay[float32](t)
}

func TestUniformOpenEndpointsExact(t *testing.T) {
	bitsEq(t, UniformOpen[float64](0), 0x1p-53)
	bitsEq(t, UniformOpen[float64](math.MaxUint64), 1-0x1p-53)
	bitsEq(t, UniformOpen[float32](0), float32(0x1p-24))
	bitsEq(t, UniformOpen[float32](math.MaxUint64), float32(1-0x1p-24))
}

func samplingProperties[T Float](t *testing.T) {
	t.Helper()
	rng := sampleSource{3}
	for range 1000 {
		u := UniformOpen[T](rng.NextU64())
		if u <= 0 || u >= 1 {
			t.Fatal("uniform support")
		}
	}
	for _, c := range []struct {
		name   string
		args   []T
		lo, hi T
	}{
		{"rectangular", []T{2, 5}, 2, 5}, {"triangular", []T{-1, 0.5, 3}, -1, 3}, {"arcsine", []T{-1, 3}, -1, 3},
	} {
		d := testDistribution(c.name, c.args)
		for range 1000 {
			y, err := Sample(d, &rng)
			if err != nil || y < c.lo || y > c.hi {
				t.Fatalf("support: %g %v", y, err)
			}
		}
	}
	for _, d := range []Distribution[T]{NewNormal(T(0), T(1)), NewRectangular(T(2), T(5)), NewTriangular(T(-1), T(0.5), T(3)), NewArcsine(T(-1), T(3)), NewStudentT(T(0), T(1), T(0.5))} {
		a, b := sampleSource{42}, sampleSource{42}
		for range 1000 {
			x, e1 := Sample(d, &a)
			y, e2 := Sample(d, &b)
			if e1 != nil || e2 != nil {
				t.Fatal(e1, e2)
			}
			bitsEq(t, x, y)
		}
	}
}

func TestSampleSupportAndDeterminism(t *testing.T) {
	samplingProperties[float64](t)
	samplingProperties[float32](t)
}

func TestSampleNormalMoments(t *testing.T) {
	rng := sampleSource{3}
	d := NewNormal(0.0, 1.0)
	sum, squares := 0.0, 0.0
	for range 10000 {
		x, err := Sample(d, &rng)
		if err != nil {
			t.Fatal(err)
		}
		sum += x
		squares += x * x
	}
	mean := sum / 10000
	variance := squares/10000 - mean*mean
	if math.Abs(mean) >= 0.05 || math.Abs(variance-1) >= 0.1 {
		t.Fatalf("moments: %g %g", mean, variance)
	}
}

type rejectionSource struct{ calls uint64 }

func (r *rejectionSource) NextU64() uint64 {
	r.calls++
	if r.calls%2 == 1 {
		return 0
	}
	return 1 << 63
}

func TestSampleGammaRejectionLimit(t *testing.T) {
	rng := rejectionSource{}
	_, err := Sample(NewStudentT(0.0, 1.0, 2.0), &rng)
	if !errors.Is(err, ErrNoConvergence) || rng.calls != 2002 {
		t.Fatalf("rejection: %v %d", err, rng.calls)
	}
}

func TestDistributionSampleInvalidBounds(t *testing.T) {
	rng := sampleSource{3}
	nan := math.NaN()
	for _, c := range []struct {
		d    Distribution[float64]
		name string
	}{
		{NewRectangular(2.0, 1.0), "upper"},
		{NewNormal(nan, -1), "mean"},
		{NewNormal(0.0, -1), "standard_deviation"},
		{NewTriangular(nan, 0, 1), "lower"},
		{NewTriangular(0.0, 2, 1), "mode"},
		{NewTriangular(0.0, 0, nan), "upper"},
		{NewArcsine(0.0, 0), "upper"},
		{NewStudentT(0.0, -1, 0), "scale"},
		{NewStudentT(0.0, 1, 0), "degrees_of_freedom"},
	} {
		before := rng.state
		_, err := Sample(c.d, &rng)
		wantInvalid(t, err, c.name)
		if rng.state != before {
			t.Fatal("invalid input consumed random bits")
		}
	}
}
