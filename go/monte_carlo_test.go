package gum

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func mcModel[T Float](variant string) ModelFunc[Plain[T]] {
	return func(x []Plain[T]) Plain[T] { return modelValue(variant, x) }
}

func monteCarloReplay[T Float](t *testing.T) {
	t.Helper()
	for _, name := range []string{"monte_carlo_fixed", "monte_carlo_adaptive"} {
		r := replay(t, name, func(v string, n int, a []T) (T, error) {
			parts := strings.Split(v, "/")
			inputs := make([]Distribution[T], 0, n)
			offset := 0
			for _, d := range strings.Split(parts[1], ".") {
				inputs = append(inputs, testDistribution(d, a[offset:]))
				offset += 2
				if d == "triangular" || d == "student_t" {
					offset++
				}
			}
			seed, err := strconv.ParseUint(parts[2][1:], 10, 64)
			if err != nil {
				t.Fatal(err)
			}
			rng := sampleSource{seed}
			count := integer(t, parts[3][1:])
			x := make([]T, n)
			p := a[len(a)-1]
			var s McSummary[T]
			if name == "monte_carlo_fixed" {
				s, err = MonteCarloFixed(mcModel[T](v), inputs, &rng, p, x, make([]T, count))
			} else {
				var result McResult[T]
				result, err = MonteCarloAdaptive(mcModel[T](v), inputs, &rng, p, uint32(count & 0xffffffff), x, make([]T, 400000))
				s = result.Summary
			}
			return summaryField(s, parts[4]), err
		})
		want, errs := 34, 2
		if name == "monte_carlo_adaptive" {
			want, errs = 15, 3
		}
		check(t, r.rows == want && r.errorRows == errs)
		t.Logf("%s %T: %+v", name, T(0), r)
	}
}

func monteCarloProperties[T Float](t *testing.T) {
	t.Helper()
	inputs := []Distribution[T]{NewRectangular[T](0, 1)}
	p := T(0.95)
	fixed := func() McSummary[T] {
		s, err := MonteCarloFixed(mcModel[T]("first"), inputs, &sampleSource{31}, p, make([]T, 1), make([]T, 1000))
		check(t, err == nil)
		return s
	}
	a, b := fixed(), fixed()
	for _, f := range []string{"mean", "u", "sym_low", "sym_high", "short_low", "short_high"} {
		bitsEq(t, summaryField(a, f), summaryField(b, f))
	}
	adaptive := func(model Model[Plain[T]], digits uint32, n int) (McResult[T], error) {
		return MonteCarloAdaptive(model, []Distribution[T]{NewNormal[T](0, 1)}, &sampleSource{21}, p, digits, make([]T, 1), make([]T, n))
	}
	r, err := adaptive(mcModel[T]("first"), 1, 400000)
	check(t, err == nil && r.Trials == r.Batches*10000 && r.Batches >= 2)
	s, err := adaptive(mcModel[T]("first"), 1, 400000)
	check(t, err == nil && r.Trials == s.Trials && r.Batches == s.Batches)
	for _, f := range []string{"mean", "u", "sym_low", "sym_high", "short_low", "short_high"} {
		bitsEq(t, summaryField(r.Summary, f), summaryField(s.Summary, f))
	}
	constant := ModelFunc[Plain[T]](func(_ []Plain[T]) Plain[T] { return Plain[T]{V: 1} })
	r, err = adaptive(constant, 2, 20000)
	check(t, err == nil && r.Batches == 2)
	bitsEq(t, r.NumericalTolerance, T(0))
	bitsEq(t, r.Summary.StandardUncertainty, T(0))
	_, err = adaptive(constant, 2, 15000)
	check(t, errors.Is(err, ErrNoConvergence))
	_, err = adaptive(constant, 0, 0)
	check(t, errorMatches("InvalidInput:significant_digits", err))
	for _, tt := range []struct {
		inputs []Distribution[T]
		x      []T
		p      T
		name   string
	}{{nil, nil, 0, "inputs"}, {inputs, nil, 0, "x"}, {inputs, make([]T, 1), T(math.NaN()), "p"}, {[]Distribution[T]{NewNormal[T](0, -1)}, make([]T, 1), p, "standard_deviation"}} {
		_, err = MonteCarloFixed(constant, tt.inputs, &sampleSource{1}, tt.p, tt.x, make([]T, 100))
		var e *InvalidInputError
		check(t, errors.As(err, &e) && e.Name == tt.name)
	}
}

func TestMonteCarloFixedAdaptiveReplay(t *testing.T) {
	monteCarloReplay[float64](t)
	monteCarloReplay[float32](t)
}

func TestMcResultMonteCarloProperties(t *testing.T) {
	monteCarloProperties[float64](t)
	monteCarloProperties[float32](t)
}

func correlatedChecks[T Float](t *testing.T) {
	t.Helper()
	model := mcModel[T]("first")
	mean := []T{2}
	covariance := []T{4}
	p := T(0.95)
	a, err := MonteCarloFixedCorrelated(model, mean, covariance, &sampleSource{9}, p, make([]T, 3), make([]T, 1000))
	check(t, err == nil)
	b, err := MonteCarloFixed(model, []Distribution[T]{NewNormal[T](2, 2)}, &sampleSource{9}, p, make([]T, 1), make([]T, 1000))
	check(t, err == nil)
	for _, f := range []string{"mean", "u", "sym_low", "sym_high", "short_low", "short_high"} {
		bitsEq(t, summaryField(a, f), summaryField(b, f))
	}
	for _, tt := range []struct {
		mean, v []T
		p       T
		work    int
		want    string
	}{
		{nil, nil, 0, 0, "InvalidInput:mean"}, {[]T{T(math.NaN())}, nil, 0, 0, "InvalidInput:mean"}, {mean, nil, 0, 0, "InvalidInput:v"}, {mean, []T{-1}, 0, 0, "InvalidInput:v"}, {mean, covariance, 0, 0, "InvalidInput:p"}, {mean, covariance, p, 2, "InvalidInput:work"}, {[]T{0, 0}, []T{1, 2, 2, 1}, p, 8, "NoValue"}, {[]T{0, 0}, []T{1, 0, T(math.Copysign(0, -1)), 1}, p, 8, "InvalidInput:v"},
	} {
		_, err = MonteCarloFixedCorrelated(model, tt.mean, tt.v, &sampleSource{1}, tt.p, make([]T, tt.work), make([]T, 100))
		check(t, errorMatches(tt.want, err))
	}
}

func TestMonteCarloFixedCorrelated(t *testing.T) {
	correlatedChecks[float64](t)
	correlatedChecks[float32](t)
}
