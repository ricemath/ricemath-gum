package gum

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"
)

func summaryField[T Float](s McSummary[T], field string) T {
	return map[string]T{"mean": s.Mean, "u": s.StandardUncertainty, "sym_low": s.SymmetricLow, "sym_high": s.SymmetricHigh, "short_low": s.ShortestLow, "short_high": s.ShortestHigh}[field]
}

func summaryGolden[T Float](m int, a, b float64) []T {
	v := make([]T, m)
	for k := range v {
		x := float64(k+1) * 0.6180339887498949
		w := x - math.Floor(x)
		v[k] = T(a + b*((w*w)*w))
	}
	return v
}

func summaryReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "mc_summary", func(variant string, n int, a []T) (T, error) {
		parts := strings.Split(variant, "/")
		values := slices.Clone(a[:n])
		p := a[n]
		if strings.HasPrefix(parts[0], "g") {
			m := integer(t, strings.TrimPrefix(parts[0], "g"))
			values = summaryGolden[T](m, float64(a[1]), float64(a[2]))
			p = a[3]
		}
		s, err := NewMcSummary(values, p)
		return summaryField(s, parts[1]), err
	})
	check(t, r.rows == 64 && r.errorRows == 4 && r.xRows == 0)
	t.Logf("mc_summary %T: %+v", T(0), r)
}

// summaryData reads only oracle tables, never operational history.
func summaryData[T Float](t *testing.T, name string, header bool) [][]string {
	t.Helper()
	if is32[T]() {
		name += "_f32"
	}
	data, err := os.ReadFile(filepath.Clean(filepath.Join("..", "tests", "data", name+".tsv")))
	if err != nil {
		t.Fatal(err)
	}
	var rows [][]string
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		if header {
			header = false
			continue
		}
		rows = append(rows, strings.Split(line, "\t"))
	}
	return rows
}

func summaryCheck[T Float](t *testing.T, got []T, err error, want, oracle, scale, k, x string, r *replayReport) {
	t.Helper()
	r.rows++
	if want != "-" {
		if !strings.Contains(want, ":") && want != "NoValue" {
			want = "InvalidInput:" + want
		}
		if !errorMatches(want, err) {
			t.Errorf("expected %s, got %v", want, err)
		}
		r.errorRows++
		return
	}
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	o, s, reference := arguments[float64](t, oracle), arguments[float64](t, scale), arguments[float64](t, x)
	check(t, len(got) == len(o) && len(got) == len(reference) && len(got) == len(s))
	for i, v := range got {
		row := map[string]string{"error": "-", "o": strconv.FormatFloat(o[i], 'g', -1, 64), "scale": strconv.FormatFloat(s[i], 'g', -1, 64), "k": k, "x": strconv.FormatFloat(reference[i], 'g', -1, 64), "unit": "eps"}
		for _, why := range checkReplayValue(t, row, v, nil, r) {
			t.Errorf("%s: %s", oracle, why)
		}
		// These data tables require the independent X result to meet the same bound.
		closeTo(t, float64(v), reference[i], number(t, k)*float64(epsilon[T]())*s[i])
	}
}

func typeAReplay[T Float](t *testing.T) {
	t.Helper()
	var r replayReport
	for _, f := range summaryData[T](t, "type_a", true) {
		x, y := arguments[T](t, f[2]), arguments[T](t, f[3])
		original := slices.Clone(x)
		var got []T
		var err error
		switch f[0] {
		case "type_a_evaluation":
			var a TypeA[T]
			a, err = TypeAEvaluation(x)
			got = []T{a.Mean, a.StandardDeviation, a.StandardUncertainty, a.DegreesOfFreedom}
		case "type_a_covariance_of_means":
			var v T
			v, err = TypeACovarianceOfMeans(x, y)
			got = []T{v}
		case "type_a_correlation":
			var v T
			v, err = TypeACorrelation(x, y)
			got = []T{v}
		default:
			t.Fatalf("unknown function %s", f[0])
		}
		for i, v := range x {
			bitsEq(t, v, original[i])
		}
		summaryCheck(t, got, err, f[4], f[5], f[6], f[7], f[8], &r)
	}
	check(t, r.rows == 82)
	t.Logf("type_a %T: %+v", T(0), r)
}

func gumValidationReplay[T Float](t *testing.T) {
	t.Helper()
	var r replayReport
	for _, f := range summaryData[T](t, "gum_validation", false) {
		a := arguments[T](t, f[2])
		digits := strings.Split(f[2], ",")[5]
		d, err := strconv.ParseUint(digits, 10, 32)
		if err != nil {
			t.Fatal(err)
		}
		s, err := NewGumValidation(a[0], a[1], a[2], a[3], a[4], uint32(d))
		flag := T(0)
		if s.Passed {
			flag = 1
		}
		v := map[string]T{"d_low": s.DLow, "d_high": s.DHigh, "delta": s.Delta, "passed": flag}[f[1]]
		summaryCheck(t, []T{v}, err, f[3], f[4], f[5], f[6], f[7], &r)
	}
	check(t, r.rows == 72 && r.errorRows == 8)
	t.Logf("gum_validation %T: %+v", T(0), r)
}

func multivariateSummaryCase[T Float](t *testing.T, f []string) ([]T, error) {
	t.Helper()
	m := integer(t, f[1])
	y, e, c := arguments[T](t, f[2]), arguments[T](t, f[3]), arguments[T](t, f[4])
	var got []T
	if f[0] == "mc_multivariate_summary" {
		mean, cov := slices.Clone(e), slices.Clone(c)
		if err := McMultivariateSummary(y, m, mean, cov); err != nil {
			return nil, err
		}
		got = append(got, mean...)
		got = append(got, cov...)
	}
	work := make([]T, integer(t, f[6]))
	for i := range work {
		work[i] = T(math.NaN())
	}
	for _, p := range arguments[T](t, f[5]) {
		k, err := McCoverageRegionFactor(y, m, e, c, p, work)
		if err != nil {
			return nil, err
		}
		got = append(got, k)
	}
	return got, nil
}

func multivariateSummaryReplay[T Float](t *testing.T) {
	t.Helper()
	var r replayReport
	rows := summaryData[T](t, "mc_multivariate", true)
	check(t, len(rows) == 3)
	for _, columns := range rows {
		for index := range strings.Split(columns[1], "|") {
			f := slices.Clone(columns)
			for i, column := range columns {
				parts := strings.Split(column, "|")
				if index < len(parts) {
					f[i] = parts[index]
				}
			}
			got, err := multivariateSummaryCase[T](t, f)
			summaryCheck(t, got, err, f[7], f[8], f[9], f[10], f[11], &r)
		}
	}
	check(t, r.rows == 39)
	t.Logf("mc_multivariate %T: %+v", T(0), r)
}

func TestMcSummaryTypeAGumValidationMcMultivariateSummaryReplay(t *testing.T) {
	summaryReplay[float64](t)
	summaryReplay[float32](t)
	typeAReplay[float64](t)
	typeAReplay[float32](t)
	gumValidationReplay[float64](t)
	gumValidationReplay[float32](t)
	multivariateSummaryReplay[float64](t)
	multivariateSummaryReplay[float32](t)
}

func summaryProperties[T Float](t *testing.T) {
	t.Helper()
	for _, v := range [][]T{{3, -1.5, 4, 0.25, 4, -8, 1, 2.5}, summaryGolden[T](2000, 0, 1)} {
		before := slices.Clone(v)
		p := T(0.5)
		if len(v) == 2000 {
			p = T(0.95)
		}
		s, err := NewMcSummary(v, p)
		check(t, err == nil)
		slices.Sort(before)
		for i, x := range v {
			bitsEq(t, x, before[i])
		}
		check(t, s.Mean >= v[0] && s.Mean <= v[len(v)-1])
		check(t, s.ShortestHigh-s.ShortestLow <= s.SymmetricHigh-s.SymmetricLow)
	}
	v := make([]T, 50)
	for i := range v {
		v[i] = 2.5
	}
	s, err := NewMcSummary(v, T(0.95))
	check(t, err == nil)
	bitsEq(t, s.StandardUncertainty, T(0))
	for _, x := range []T{s.Mean, s.SymmetricLow, s.SymmetricHigh, s.ShortestLow, s.ShortestHigh} {
		bitsEq(t, x, T(2.5))
	}
	for _, v := range [][]T{{1, T(math.NaN()), 1}, {1, 2, 3}} {
		_, err = NewMcSummary(v, T(0.95))
		wantInvalid(t, err, "values")
	}
	a, err := TypeAEvaluation([]T{7, 7, 7, 7, 7})
	check(t, err == nil)
	bitsEq(t, a.StandardDeviation, T(0))
	bitsEq(t, a.StandardUncertainty, T(0))
	x, y := []T{3, -1, 2, 0, 1}, []T{-3, 1, -2, 0, -1}
	for i, other := range [][]T{x, y} {
		r, err := TypeACorrelation(x, other)
		check(t, err == nil && abs(r) <= 1)
		closeTo(t, float64(r), float64(1-2*i), 8*float64(epsilon[T]()))
	}
}

func gumValidationProperties[T Float](t *testing.T) {
	t.Helper()
	for d := uint32(1); d <= 6; d++ {
		r, err := NewGumValidation(T(10), T(0.5), T(9.5), T(10.5), T(0.25), d)
		check(t, err == nil && r.Passed && r.DLow <= 0 && r.DHigh <= 0)
	}
	r, err := NewGumValidation(T(0), T(0), T(0), T(0), T(0.001234), 2)
	check(t, err == nil)
	closeTo(t, float64(r.Delta), float64(T(5e-5)), 4*float64(epsilon[T]())*5e-5)
	maximum := math.MaxFloat64
	if is32[T]() {
		maximum = math.MaxFloat32
	}
	_, err = NewGumValidation(T(maximum), T(maximum), T(0), T(1), T(1), 1)
	check(t, errors.Is(err, ErrNoValue))
}

func multivariateSummaryProperties[T Float](t *testing.T) {
	t.Helper()
	y := make([]T, 40)
	for i := range y {
		y[i] = T(i)
	}
	e, c := make([]T, 1), make([]T, 1)
	check(t, McMultivariateSummary(y, 1, e, c) == nil)
	s, err := NewMcSummary(y, T(0.5))
	check(t, err == nil)
	closeTo(t, float64(e[0]), float64(s.Mean), 16*float64(epsilon[T]()*abs(s.Mean)))
	closeTo(t, float64(c[0]), float64(T(s.StandardUncertainty*s.StandardUncertainty)), 16*float64(epsilon[T]()*c[0]))
	v := make([]T, 80)
	for i, d := range y {
		v[2*i] = d
		v[2*i+1] = -d / 2
	}
	previous := T(0)
	for _, pair := range []struct {
		p float64
		q int
	}{{0.1, 4}, {0.5, 20}, {0.95, 38}, {0.999, 40}} {
		work := make([]T, 44)
		for i := range work {
			work[i] = T(math.NaN())
		}
		k, err := McCoverageRegionFactor(v, 2, []T{0, 0}, []T{2, 1, 1, 2}, T(pair.p), work)
		check(t, err == nil && k >= previous)
		bound := T(k*k) * (1 + 8*epsilon[T]())
		count := 0
		for _, d := range y {
			if T(T(T(7.0/6.0)*d)*d) <= bound {
				count++
			}
		}
		check(t, count >= pair.q)
		previous = k
	}
	r := replayTwoSlices(t, "combined_standard_uncertainty", CombinedStandardUncertainty[T])
	check(t, r.rows > 0)
	t.Logf("combined %T: %+v", T(0), r)
}

func TestMcSummaryTypeAGumValidationMcCoverageRegionFactorProperties(t *testing.T) {
	summaryProperties[float64](t)
	summaryProperties[float32](t)
	gumValidationProperties[float64](t)
	gumValidationProperties[float32](t)
	multivariateSummaryProperties[float64](t)
	multivariateSummaryProperties[float32](t)
}

func summaryValidationOrder[T Float](t *testing.T) {
	t.Helper()
	nan := T(math.NaN())
	for _, c := range []struct {
		v    []T
		name string
	}{{nil, "values"}, {[]T{nan}, "values"}, {[]T{1, nan}, "values"}} {
		_, err := TypeAEvaluation(c.v)
		var input *InvalidInputError
		check(t, errors.As(err, &input) && input.Name == c.name)
	}
	for _, f := range []func([]T, []T) (T, error){TypeACovarianceOfMeans[T], TypeACorrelation[T]} {
		_, err := f([]T{nan, 1}, nil)
		wantInvalid(t, err, "x")
		_, err = f([]T{1, 2}, nil)
		wantInvalid(t, err, "y")
		_, err = f([]T{1, 2}, []T{1, nan})
		wantInvalid(t, err, "y")
	}
	_, err := NewMcSummary([]T{nan}, nan)
	wantInvalid(t, err, "values")
	_, err = NewMcSummary([]T{}, nan)
	wantInvalid(t, err, "p")
	check(t, McMultivariateSummary([]T{1, 2}, -1, []T{}, []T{}) != nil)
	for i, name := range []string{"y", "u_expanded", "low", "high", "u_mc", "significant_digits"} {
		a := []T{0, 0, 0, 0, 1}
		digits := uint32(0)
		for j := i; j < len(a); j++ {
			a[j] = nan
		}
		_, err := NewGumValidation(a[0], a[1], a[2], a[3], a[4], digits)
		wantInvalid(t, err, name)
	}
	// Decimal carry changes the tolerance exponent; even rounding breaks midpoint ties.
	for _, c := range []struct{ u, delta float64 }{{9.5, 5}, {8.5, 0.5}, {99.5, 50}, {0.125, 0.05}} {
		r, err := NewGumValidation(T(0), T(0), T(0), T(0), T(c.u), 1)
		check(t, err == nil)
		closeTo(t, float64(r.Delta), c.delta, 4*float64(epsilon[T]())*c.delta)
	}
}

func TestNewMcSummaryTypeANewGumValidationOrder(t *testing.T) {
	summaryValidationOrder[float64](t)
	summaryValidationOrder[float32](t)
}
