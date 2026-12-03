package gum

import (
	"math"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func coverageReplay[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		name          string
		f             func(string, int, []T) (T, error)
		rows, errs, x int
	}{
		{"coverage_factor", func(_ string, _ int, a []T) (T, error) { return CoverageFactor(a[0], a[1]) }, 127, 7, 120},
		{"expanded_uncertainty", func(_ string, _ int, a []T) (T, error) { return ExpandedUncertainty(a[0], a[1], a[2]) }, 29, 5, 24},
		{"coverage_probability", func(_ string, _ int, a []T) (T, error) { return CoverageProbability(a[0], a[1]) }, 75, 4, 70},
	} {
		r := replay(t, c.name, c.f)
		t.Logf("%s %T: %+v", c.name, T(0), r)
		check(t, r.rows == c.rows && r.errorRows == c.errs && r.xRows == c.x)
	}
}

func TestCoverageFactorExpandedUncertaintyCoverageProbabilityReplay(t *testing.T) {
	coverageReplay[float64](t)
	coverageReplay[float32](t)
}

func coverageProperties[T Float](t *testing.T, bound float64) {
	t.Helper()
	for _, p := range []T{0.9, 0.95, 0.99} {
		for _, nu := range []T{2, 10, T(math.Inf(1))} {
			k, err := CoverageFactor(p, nu)
			check(t, err == nil)
			back, err := CoverageProbability(k, nu)
			check(t, err == nil)
			closeTo(t, float64(back), float64(p), bound)
			for _, u := range []T{0, 0.37, 2500} {
				y, err := ExpandedUncertainty(u, p, nu)
				check(t, err == nil)
				bitsEq(t, y, T(k*u))
			}
		}
	}
	previous := T(math.Inf(1))
	for _, nu := range []float64{1, 2, 5, 10, 100, math.Inf(1)} {
		k, err := CoverageFactor(T(0.95), T(nu))
		check(t, err == nil && k < previous)
		previous = k
	}
	near, err := CoverageFactor(T(0.95), T(1e6))
	check(t, err == nil)
	closeTo(t, float64(near), float64(previous), 3e-6+bound)
	for _, nu := range []T{5, T(math.Inf(1))} {
		for _, c := range []struct{ k, w T }{{T(math.Inf(1)), 1}, {0, 0}} {
			y, err := CoverageProbability(c.k, nu)
			check(t, err == nil)
			bitsEq(t, y, c.w)
		}
	}
}

func coverageValidation[T Float](t *testing.T) {
	t.Helper()
	for _, bad := range []float64{0, -1, 1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := CoverageFactor(T(bad), T(0))
		wantInvalid(t, err, "p")
	}
	for _, bad := range []float64{0, -1, math.NaN(), math.Inf(-1)} {
		_, err := CoverageFactor(T(0.95), T(bad))
		wantInvalid(t, err, "nu")
		_, err = CoverageProbability(T(math.Inf(1)), T(bad))
		wantInvalid(t, err, "nu")
	}
	for _, bad := range []float64{-1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := ExpandedUncertainty(T(bad), T(0), T(0))
		wantInvalid(t, err, "u_c")
	}
	for _, bad := range []float64{-1, math.NaN(), math.Inf(-1)} {
		_, err := CoverageProbability(T(bad), T(0))
		wantInvalid(t, err, "k")
	}
	_, err := ExpandedUncertainty(T(0), T(1), T(0))
	wantInvalid(t, err, "p")
	_, err = ExpandedUncertainty(T(0), T(0.95), T(0))
	wantInvalid(t, err, "nu")
	largest := float64(math.MaxFloat64)
	if is32[T]() {
		largest = math.MaxFloat32
	}
	_, err = ExpandedUncertainty(T(largest), T(0.95), T(math.Inf(1)))
	check(t, errorMatches("NoValue", err))
}

func TestCoverageFactorExpandedUncertaintyCoverageProbabilityProperties(t *testing.T) {
	coverageProperties[float64](t, 1e-12)
	coverageProperties[float32](t, 1e-6)
	coverageValidation[float64](t)
	coverageValidation[float32](t)
}

func coverageData[T Float](t *testing.T, name string, count int) {
	t.Helper()
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	data, err := os.ReadFile(filepath.Clean("../tests/data/" + name + suffix + ".tsv"))
	check(t, err == nil)
	var r replayReport
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		a := T(number(t, f[1]))
		b := T(number(t, f[2]))
		y, err := coverageDataCall(f[0], a, b)
		want := f[3]
		if want != "-" {
			want = "InvalidInput:" + want
		}
		row := map[string]string{"error": want, "o": f[4], "x": f[5], "scale": f[6], "k": f[7], "unit": "eps"}
		r.rows++
		for _, why := range checkReplayValue(t, row, y, err, &r) {
			t.Errorf("%s %s: %s", name, line, why)
		}
	}
	t.Logf("%s %T: %+v", name, T(0), r)
	check(t, r.rows == count && r.errorRows >= 8)
	t.Logf("%s %T: %+v", name, T(0), r)
}

func coverageDataCall[T Float](name string, a, b T) (T, error) {
	switch name {
	case "coverage_region_factor":
		return CoverageRegionFactor(a, uint32(b))
	case "coverage_region_probability":
		return CoverageRegionProbability(a, uint32(b))
	case "coverage_factor_trapezoidal":
		return CoverageFactorTrapezoidal(a, b)
	case "coverage_probability_trapezoidal":
		return CoverageProbabilityTrapezoidal(a, b)
	case "coverage_factor_arcsine":
		return CoverageFactorArcsine(a)
	default:
		panic("unknown coverage fixture function: " + name)
	}
}

func TestCoverageRegionFactorCoverageRegionProbability(t *testing.T) {
	coverageData[float64](t, "coverage_region", 117)
	coverageData[float32](t, "coverage_region", 117)
	for _, p := range []float64{0.5, 0.6827, 0.95, 0.999} {
		a, err := CoverageRegionFactor(p, 1)
		check(t, err == nil)
		b, err := CoverageFactor(p, math.Inf(1))
		check(t, err == nil)
		closeTo(t, a, b, 1e-12*b)
	}
	for _, p := range []float64{0.5, 0.9, 0.99} {
		a, err := CoverageRegionFactor(p, 2)
		check(t, err == nil)
		b := math.Sqrt(-2 * math.Log(1-p))
		closeTo(t, a, b, 1e-12*b)
	}
	for _, m := range []uint32{1, 2, 3, 7, 10, 50, 100} {
		for _, p := range []float64{0.1, 0.5, 0.9, 0.99} {
			k, err := CoverageRegionFactor(p, m)
			check(t, err == nil)
			back, err := CoverageRegionProbability(k, m)
			check(t, err == nil)
			closeTo(t, back, p, 1e-10)
		}
	}
	lastRow := [4]float64{}
	for m := uint32(1); m <= 20; m++ {
		last := 0.0
		for i, p := range []float64{0.5, 0.9, 0.95, 0.99} {
			k, err := CoverageRegionFactor(p, m)
			check(t, err == nil && k > last && k > lastRow[i])
			last = k
			lastRow[i] = k
		}
	}
	for _, c := range []struct{ k, w float64 }{{0, 0}, {math.Inf(1), 1}} {
		y, err := CoverageRegionProbability(c.k, 3)
		check(t, err == nil)
		bitsEq(t, y, c.w)
	}
	_, err := CoverageRegionFactor(math.NaN(), 0)
	wantInvalid(t, err, "p")
	_, err = CoverageRegionProbability(-1.0, 0)
	wantInvalid(t, err, "k")
}

func shapeProperties[T Float](t *testing.T) {
	t.Helper()
	for _, b := range []T{0, 0.1, 0.5, 0.9, 1} {
		u := sqrt(T(T(1+T(b*b)) / 6))
		last, lastArc := T(0), T(0)
		for _, p := range []T{1e-12, 0.1, 0.5, 0.6827, 0.9, 0.99, 0.999999} {
			k, e1 := CoverageFactorTrapezoidal(p, b)
			arc, e2 := CoverageFactorArcsine(p)
			back, e3 := CoverageProbabilityTrapezoidal(k, b)
			check(t, e1 == nil && e2 == nil && e3 == nil)
			tol := 32 * epsilon[T]()
			closeTo(t, float64(back), float64(p), float64(T(tol*p)))
			check(t, k > last && arc > lastArc && k <= 1/u && arc <= sqrt(T(2)))
			if b >= 1 {
				closeTo(t, float64(k), float64(T(p*sqrt(T(3)))), float64(T(tol*k)))
			}
			last, lastArc = k, arc
		}
	}
}

func TestCoverageFactorTrapezoidalCoverageProbabilityTrapezoidalCoverageFactorArcsine(t *testing.T) {
	coverageData[float64](t, "coverage_shapes", 89)
	coverageData[float32](t, "coverage_shapes", 89)
	shapeProperties[float64](t)
	shapeProperties[float32](t)
	y, err := CoverageProbabilityTrapezoidal(math.Inf(1), 0.5)
	check(t, err == nil)
	bitsEq(t, y, 1.0)
}
