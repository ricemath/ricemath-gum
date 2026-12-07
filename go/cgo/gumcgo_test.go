//go:build cgo

package gumcgo

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"sync"
	"testing"

	gum "github.com/ricemath/ricemath-gum-rust/go"
	"github.com/ricemath/ricemath-gum-rust/go/internal/fixture"
)

type api[T gum.Float] struct {
	unary    map[string]func(T) (T, error)
	binary   map[string]func(T, T) (T, error)
	two      map[string]func([]T, []T) (T, error)
	three    map[string]func([]T, []T, []T) (T, error)
	expanded func(T, T, T) (T, error)
	uniform  func(uint64) T
	sample   func(gum.Distribution[T], gum.RandomSource) (T, error)
	summary  func([]T, T) (gum.McSummary[T], error)
	fixed    func(gum.Model[gum.Plain[T]], []gum.Distribution[T], gum.RandomSource, T, []T, []T) (gum.McSummary[T], error)
	adaptive func(gum.Model[gum.Plain[T]], []gum.Distribution[T], gum.RandomSource, T, uint32, []T, []T) (gum.McResult[T], error)
}

func native64() api[float64] {
	return api[float64]{
		unary:    map[string]func(float64) (float64, error){"normal_cdf": NormalCdf, "normal_quantile": NormalQuantile, "type_b_degrees_of_freedom": TypeBDegreesOfFreedom},
		binary:   map[string]func(float64, float64) (float64, error){"student_t_cdf": StudentTCdf, "student_t_quantile": StudentTQuantile, "coverage_factor": CoverageFactor, "coverage_probability": CoverageProbability},
		two:      map[string]func([]float64, []float64) (float64, error){"combined_standard_uncertainty": CombinedStandardUncertainty, "combined_standard_uncertainty_covariance": CombinedStandardUncertaintyCovariance},
		three:    map[string]func([]float64, []float64, []float64) (float64, error){"combined_standard_uncertainty_correlated": CombinedStandardUncertaintyCorrelated, "effective_degrees_of_freedom": EffectiveDegreesOfFreedom},
		expanded: ExpandedUncertainty, uniform: UniformOpen, sample: Sample, summary: NewMcSummary, fixed: MonteCarloFixed, adaptive: MonteCarloAdaptive,
	}
}

func native32() api[float32] {
	return api[float32]{
		unary:    map[string]func(float32) (float32, error){"normal_cdf": NormalCdfF32, "normal_quantile": NormalQuantileF32, "type_b_degrees_of_freedom": TypeBDegreesOfFreedomF32},
		binary:   map[string]func(float32, float32) (float32, error){"student_t_cdf": StudentTCdfF32, "student_t_quantile": StudentTQuantileF32, "coverage_factor": CoverageFactorF32, "coverage_probability": CoverageProbabilityF32},
		two:      map[string]func([]float32, []float32) (float32, error){"combined_standard_uncertainty": CombinedStandardUncertaintyF32, "combined_standard_uncertainty_covariance": CombinedStandardUncertaintyCovarianceF32},
		three:    map[string]func([]float32, []float32, []float32) (float32, error){"combined_standard_uncertainty_correlated": CombinedStandardUncertaintyCorrelatedF32, "effective_degrees_of_freedom": EffectiveDegreesOfFreedomF32},
		expanded: ExpandedUncertaintyF32, uniform: UniformOpenF32, sample: SampleF32, summary: NewMcSummaryF32, fixed: MonteCarloFixedF32, adaptive: MonteCarloAdaptiveF32,
	}
}

func pure[T gum.Float]() api[T] {
	return api[T]{
		unary:    map[string]func(T) (T, error){"normal_cdf": gum.NormalCdf[T], "normal_quantile": gum.NormalQuantile[T], "type_b_degrees_of_freedom": gum.TypeBDegreesOfFreedom[T]},
		binary:   map[string]func(T, T) (T, error){"student_t_cdf": gum.StudentTCdf[T], "student_t_quantile": gum.StudentTQuantile[T], "coverage_factor": gum.CoverageFactor[T], "coverage_probability": gum.CoverageProbability[T]},
		two:      map[string]func([]T, []T) (T, error){"combined_standard_uncertainty": gum.CombinedStandardUncertainty[T], "combined_standard_uncertainty_covariance": gum.CombinedStandardUncertaintyCovariance[T]},
		three:    map[string]func([]T, []T, []T) (T, error){"combined_standard_uncertainty_correlated": gum.CombinedStandardUncertaintyCorrelated[T], "effective_degrees_of_freedom": gum.EffectiveDegreesOfFreedom[T]},
		expanded: gum.ExpandedUncertainty[T], uniform: gum.UniformOpen[T], sample: gum.Sample[T], summary: gum.NewMcSummary[T], fixed: gum.MonteCarloFixed[T], adaptive: gum.MonteCarloAdaptive[T],
	}
}

type source struct{ state uint64 }

func (s *source) NextU64() uint64 {
	s.state += 0x9e3779b97f4a7c15
	z := s.state
	z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9
	z = (z ^ (z >> 27)) * 0x94d049bb133111eb
	return z ^ (z >> 31)
}

func num(s string) float64 { return parsed(strconv.ParseFloat(s, 64)) }

func integer(s string) int {
	if s == "-" {
		return 0
	}
	return parsed(strconv.Atoi(s))
}

func word(s string) uint64 { return parsed(strconv.ParseUint(s, 10, 64)) }

func dist[T gum.Float](name string, a []T) gum.Distribution[T] {
	switch name {
	case "normal":
		return gum.NewNormal(a[0], a[1])
	case "rectangular":
		return gum.NewRectangular(a[0], a[1])
	case "triangular":
		return gum.NewTriangular(a[0], a[1], a[2])
	case "arcsine":
		return gum.NewArcsine(a[0], a[1])
	case "student_t":
		return gum.NewStudentT(a[0], a[1], a[2])
	}
	panic(name)
}

func field[T gum.Float](s gum.McSummary[T], f string) T {
	return map[string]T{"mean": s.Mean, "u": s.StandardUncertainty, "sym_low": s.SymmetricLow, "sym_high": s.SymmetricHigh, "short_low": s.ShortestLow, "short_high": s.ShortestHigh}[f]
}

func model[T gum.Float](v string) gum.ModelFunc[gum.Plain[T]] {
	return func(x []gum.Plain[T]) gum.Plain[T] {
		switch strings.Split(v, "/")[0] {
		case "first":
			return x[0]
		case "square":
			return x[0].Mul(x[0])
		case "product2":
			return x[0].Mul(x[1])
		case "linear":
			return x[0].Add(gum.Plain[T]{V: 2}.Mul(x[1])).Sub(gum.Plain[T]{V: 3}.Mul(x[2]))
		}
		panic(v)
	}
}

func evaluate[T gum.Float](t testing.TB, api api[T], r map[string]string) (T, error) {
	t.Helper()
	raw, e := fixture.Floats(r["args"], ",")
	if e != nil {
		t.Fatal(e)
	}
	a := make([]T, len(raw))
	for i, v := range raw {
		a[i] = T(v)
	}
	name, v, n := r["function"], r["variant"], integer(r["n"])
	if f := api.unary[name]; f != nil {
		return f(a[0])
	}
	if f := api.binary[name]; f != nil {
		return f(a[0], a[1])
	}
	if f := api.two[name]; f != nil {
		return f(a[:n], a[n:])
	}
	if f := api.three[name]; f != nil {
		end := min(2*n, len(a))
		return f(a[:n], a[n:end], a[end:])
	}
	switch name {
	case "expanded_uncertainty":
		return api.expanded(a[0], a[1], a[2])
	case "uniform_open":
		return api.uniform(word(v[1:])), nil
	case "sample":
		p := strings.Split(v, "/")
		rng := source{word(p[2][1:])}
		var y T
		for i := 0; i <= integer(p[3][1:]); i++ {
			y, e = api.sample(dist(p[0], a), &rng)
			if e != nil {
				break
			}
		}
		return y, e
	case "mc_summary":
		return summaryRow(t, api, v, n, a)
	case "monte_carlo_fixed", "monte_carlo_adaptive":
		return mcRow(t, api, name, v, n, a)
	}
	panic(name)
}

func kind(err error) string {
	var bad *gum.InvalidInputError
	switch {
	case err == nil:
		return "-"
	case errors.As(err, &bad):
		return "InvalidInput:" + bad.Name
	case errors.Is(err, gum.ErrNoValue):
		return "NoValue"
	case errors.Is(err, gum.ErrNoConvergence):
		return "NoConvergence"
	}
	return fmt.Sprint(err)
}

func rows(t testing.TB, file string) []map[string]string {
	t.Helper()
	table, e := fixture.Read("../../tests/fixtures/" + file)
	if e != nil {
		t.Fatal(e)
	}
	out := make([]map[string]string, 0, len(table.Rows))
	for _, fields := range table.Rows {
		r := make(map[string]string, len(fields))
		for i, k := range table.Columns {
			r[k] = fields[i]
		}
		out = append(out, r)
	}
	return out
}

func agreement[T gum.Float](t *testing.T, native api[T], file string, eps float64) {
	t.Helper()
	counts := map[string]int{}
	equal, total := 0, 0
	for _, r := range rows(t, file) {
		name := r["function"]
		if native.unary[name] == nil && native.binary[name] == nil && native.two[name] == nil && native.three[name] == nil && !special(name) {
			continue
		}
		counts[name]++
		y, e := evaluate(t, native, r)
		z, f := evaluate(t, pure[T](), r)
		if kind(e) != r["error"] || kind(f) != r["error"] {
			t.Errorf("%s %s: cgo %v Go %v want %s", name, r["variant"], e, f, r["error"])
			continue
		}
		if e != nil {
			continue
		}
		total++
		if math.Float64bits(float64(y)) == math.Float64bits(float64(z)) {
			equal++
		}
		o := num(r["o"])
		bound := num(r["k"]) * num(r["scale"])
		if r["unit"] == "eps" {
			bound *= eps
		}
		for _, value := range []T{y, z} {
			v := float64(value)
			if math.Float64bits(v) != math.Float64bits(o) && !(math.Abs(v-o) <= bound) {
				t.Errorf("%s %s: got %g oracle %g bound %g", name, r["variant"], v, o, bound)
			}
		}
		if math.Float64bits(float64(y)) != math.Float64bits(float64(z)) && !(math.Abs(float64(y)-float64(z)) <= 2*bound) {
			t.Errorf("agreement %s %s", name, r["variant"])
		}
	}
	if len(counts) != 17 {
		t.Errorf("covered %d functions, want 17", len(counts))
	}
	t.Logf("%s equal bits %d/%d value rows", file, equal, total)
}

func TestFixtureAgreementF64(t *testing.T) { agreement(t, native64(), "values.tsv", 0x1p-52) }
func TestFixtureAgreementF32(t *testing.T) { agreement(t, native32(), "values_f32.tsv", 0x1p-23) }

func TestConcurrentCallDetails(t *testing.T) {
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 20 {
				a := []float64{float64(i + 1)}
				y, e := CombinedStandardUncertainty(a, []float64{2})
				if e != nil || math.Abs(y-2*a[0]) > 0 {
					t.Errorf("own value %g %v", y, e)
				}
				name := []string{"mean", "standard_deviation"}[i%2]
				distribution := gum.NewNormal(0.0, -float64(i+1))
				if i%2 == 0 {
					distribution.Mean = math.NaN()
				}
				_, e = Sample(distribution, &source{})
				var bad *gum.InvalidInputError
				if !errors.As(e, &bad) || bad.Name != name {
					t.Errorf("own error: %v", e)
				}
			}
		}()
	}
	wg.Wait()
}

func benchmark(b *testing.B, name string, a api[float64]) {
	b.Helper()
	for _, r := range rows(b, "values.tsv") {
		if r["function"] != name || r["error"] != "-" {
			continue
		}
		args := parsed(fixture.Floats(r["args"], ","))
		n := integer(r["n"])
		call := func() error { _, e := a.two[name](args[:n], args[n:]); return e }
		if name == "monte_carlo_fixed" {
			parts := strings.Split(r["variant"], "/")
			inputs := make([]gum.Distribution[float64], 0, n)
			offset := 0
			for _, d := range strings.Split(parts[1], ".") {
				inputs = append(inputs, dist(d, args[offset:]))
				offset += 2
				if d == "triangular" || d == "student_t" {
					offset++
				}
			}
			seed := word(parts[2][1:])
			values := make([]float64, integer(parts[3][1:]))
			x := make([]float64, n)
			m := model[float64](r["variant"])
			call = func() error {
				rng := source{seed}
				_, e := a.fixed(m, inputs, &rng, args[len(args)-1], x, values)
				return e
			}
		}
		b.ResetTimer()
		for range b.N {
			if e := call(); e != nil {
				b.Fatal(e)
			}
		}
		return
	}
	b.Fatal("missing benchmark row")
}

func BenchmarkMonteCarloFixedGo(b *testing.B)  { benchmark(b, "monte_carlo_fixed", pure[float64]()) }
func BenchmarkMonteCarloFixedCgo(b *testing.B) { benchmark(b, "monte_carlo_fixed", native64()) }
func BenchmarkCombinedStandardUncertaintyGo(b *testing.B) {
	benchmark(b, "combined_standard_uncertainty", pure[float64]())
}

func BenchmarkCombinedStandardUncertaintyCgo(b *testing.B) {
	benchmark(b, "combined_standard_uncertainty", native64())
}

func summaryRow[T gum.Float](t testing.TB, api api[T], v string, n int, a []T) (T, error) {
	t.Helper()
	p := strings.Split(v, "/")
	values := append([]T(nil), a[:n]...)
	prob := a[n]
	if strings.HasPrefix(p[0], "g") {
		values = make([]T, integer(p[0][1:]))
		for k := range values {
			x := float64(k+1) * 0.6180339887498949
			w := x - math.Floor(x)
			values[k] = T(float64(a[1]) + float64(a[2])*((w*w)*w))
		}
		prob = a[3]
	}
	s, err := api.summary(values, prob)
	return field(s, p[1]), err
}

func mcRow[T gum.Float](t testing.TB, api api[T], name, v string, n int, a []T) (T, error) {
	t.Helper()
	var e error
	p := strings.Split(v, "/")
	inputs := make([]gum.Distribution[T], 0, n)
	offset := 0
	for _, d := range strings.Split(p[1], ".") {
		inputs = append(inputs, dist(d, a[offset:]))
		offset += 2
		if d == "triangular" || d == "student_t" {
			offset++
		}
	}
	rng := source{word(p[2][1:])}
	count := integer(p[3][1:])
	x := make([]T, n)
	prob := a[len(a)-1]
	var s gum.McSummary[T]
	if name == "monte_carlo_fixed" {
		s, e = api.fixed(model[T](v), inputs, &rng, prob, x, make([]T, count))
	} else {
		var result gum.McResult[T]
		result, e = api.adaptive(model[T](v), inputs, &rng, prob, uint32(count&0xffffffff), x, make([]T, 400000))
		s = result.Summary
	}
	return field(s, p[4]), e
}

func special(name string) bool {
	switch name {
	case "expanded_uncertainty", "uniform_open", "sample", "mc_summary", "monte_carlo_fixed", "monte_carlo_adaptive":
		return true
	}
	return false
}

type panicSource struct{ value any }

func (s panicSource) NextU64() uint64 { panic(s.value) }
func panicChecks[T gum.Float](t *testing.T, a api[T]) {
	t.Helper()
	token := new(int)
	inputs := []gum.Distribution[T]{gum.NewNormal[T](0, 1)}
	badModel := gum.ModelFunc[gum.Plain[T]](func([]gum.Plain[T]) gum.Plain[T] { panic(token) })
	for _, call := range []func(){
		func() { _, err := a.sample(inputs[0], panicSource{token}); t.Errorf("sample returned: %v", err) },
		func() {
			_, err := a.fixed(badModel, inputs, &source{}, T(0.95), make([]T, 1), make([]T, 2))
			t.Errorf("fixed returned: %v", err)
		},
		func() {
			_, err := a.adaptive(badModel, inputs, &source{}, T(0.95), 1, make([]T, 1), make([]T, 20000))
			t.Errorf("adaptive returned: %v", err)
		},
		func() {
			_, err := a.fixed(model[T]("first"), inputs, panicSource{token}, T(0.95), make([]T, 1), make([]T, 2))
			t.Errorf("fixed returned: %v", err)
		},
	} {
		func() {
			defer func() {
				if got := recover(); got != token {
					t.Errorf("panic identity: %v", got)
				}
			}()
			call()
		}()
	}
	if _, e := a.sample(inputs[0], &source{}); e != nil {
		t.Fatal(e)
	}
}
func TestCallbackPanics(t *testing.T) { panicChecks(t, native64()); panicChecks(t, native32()) }

func parsed[T any](value T, err error) T {
	if err != nil {
		panic(err)
	}
	return value
}
