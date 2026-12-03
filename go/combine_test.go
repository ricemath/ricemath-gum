package gum

import (
	"fmt"
	"math"
	"strings"
	"testing"
)

func TestReplayCombinedStandardUncertainty(t *testing.T) {
	replayCombine[float64](t)
	replayCombine[float32](t)
	replayMultivariate[float64](t)
	replayMultivariate[float32](t)
}

func replayCombine[T Float](t *testing.T) {
	t.Helper()
	reports := []replayReport{
		replayTwoSlices(t, "combined_standard_uncertainty", CombinedStandardUncertainty[T]),
		replayThreeSlices(t, "combined_standard_uncertainty_correlated", CombinedStandardUncertaintyCorrelated[T]),
		replayTwoSlices(t, "combined_standard_uncertainty_covariance", CombinedStandardUncertaintyCovariance[T]),
	}
	rows, errs, xs := []int{34, 28, 25}, []int{7, 8, 6}, []int{25, 19, 19}
	if is32[T]() {
		xs = []int{27, 20, 19}
	}
	for i, r := range reports {
		t.Logf("combine %d: %+v", i, r)
		if r.rows != rows[i] || r.errorRows != errs[i] || r.xRows != xs[i] {
			t.Errorf("counts: %+v", r)
		}
	}
}

func closeTo(t *testing.T, got, want, bound float64) {
	t.Helper()
	if !(math.Abs(got-want) <= bound) {
		t.Errorf("got %g want %g bound %g", got, want, bound)
	}
}

func mustValue[T Float](t *testing.T, v T, err error) T {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func TestCombinedStandardUncertaintyOrderAndScale(t *testing.T) {
	c, u := []float64{1.5, -2, 0.25, 3}, []float64{0.1, 0.02, 4, 0.5}
	base, e := CombinedStandardUncertainty(c, u)
	mustValue(t, base, e)
	swapped, e := CombinedStandardUncertainty([]float64{3, -2, 1.5, 0.25}, []float64{0.5, 0.02, 0.1, 4})
	mustValue(t, swapped, e)
	closeTo(t, swapped, base, 4*epsilon[float64]()*base)
	for i := range c {
		c[i] *= -8
	}
	scaled, e := CombinedStandardUncertainty(c, u)
	mustValue(t, scaled, e)
	closeTo(t, scaled, 8*base, 4*epsilon[float64]()*8*base)
}

func TestCombinedStandardUncertaintyThreeFormsAgree(t *testing.T) {
	c, u := []float64{1.5, -2, 0.25, 3}, []float64{0.1, 0.02, 4, 0.5}
	eye := make([]float64, 16)
	for i := range 4 {
		eye[5*i] = 1
	}
	base, e := CombinedStandardUncertainty(c, u)
	mustValue(t, base, e)
	identity, e := CombinedStandardUncertaintyCorrelated(c, u, eye)
	mustValue(t, identity, e)
	closeTo(t, identity, base, 8*epsilon[float64]()*base)
	r := []float64{1, 0.3, -0.2, 0, 0.3, 1, 0.1, 0.4, -0.2, 0.1, 1, -0.5, 0, 0.4, -0.5, 1}
	v := make([]float64, 16)
	for i := range 4 {
		for j := range 4 {
			v[i*4+j] = u[i] * u[j] * r[i*4+j]
		}
	}
	corr, e := CombinedStandardUncertaintyCorrelated(c, u, r)
	mustValue(t, corr, e)
	cov, e := CombinedStandardUncertaintyCovariance(c, v)
	mustValue(t, cov, e)
	closeTo(t, cov, corr, 64*epsilon[float64]()*corr)
}

func TestCombinedStandardUncertaintyFullCorrelation(t *testing.T) {
	r := []float64{1, 1, 1, 1}
	lin, e := CombinedStandardUncertaintyCorrelated([]float64{2, 3}, []float64{1, 1}, r)
	mustValue(t, lin, e)
	closeTo(t, lin, 5, 4*epsilon[float64]()*5)
	zero, e := CombinedStandardUncertaintyCorrelated([]float64{1, -1}, []float64{0.5, 0.5}, r)
	mustValue(t, zero, e)
	closeTo(t, zero, 0, epsilon[float64]())
}

func TestCombinedStandardUncertaintyNoOverflowAndF32Agrees(t *testing.T) {
	big, e := CombinedStandardUncertainty([]float64{1e200, 1e200}, []float64{3, 4})
	mustValue(t, big, e)
	closeTo(t, big, 5e200, 4*epsilon[float64]()*5e200)
	big32, e := CombinedStandardUncertainty([]float32{1e30, 1e30}, []float32{3, 4})
	mustValue(t, big32, e)
	closeTo(t, float64(big32), 5e30, 1e-6*5e30)
	c, u := []float64{1.5, -2, 0.25, 3}, []float64{0.1, 0.02, 4, 0.5}
	a, e := CombinedStandardUncertainty(c, u)
	mustValue(t, a, e)
	b, e := CombinedStandardUncertainty(convert[float32](c), convert[float32](u))
	mustValue(t, b, e)
	closeTo(t, float64(b), a, 1e-6*a)
}

func TestCombinedStandardUncertaintySmallCasesAreExact(t *testing.T) {
	a, e := CombinedStandardUncertainty([]float64{3}, []float64{2})
	mustValue(t, a, e)
	closeTo(t, a, 6, 0)
	b, e := CombinedStandardUncertainty([]float32{-3}, []float32{2})
	mustValue(t, b, e)
	closeTo(t, float64(b), 6, 0)
	a, e = CombinedStandardUncertainty([]float64{0, 0}, []float64{1, 2})
	mustValue(t, a, e)
	closeTo(t, a, 0, 0)
	a, e = CombinedStandardUncertaintyCorrelated([]float64{3, 4}, []float64{1, 1}, []float64{1, 0, 0, 1})
	mustValue(t, a, e)
	closeTo(t, a, 5, 0)
	a, e = CombinedStandardUncertaintyCovariance([]float64{1, 1}, []float64{9, 0, 0, 16})
	mustValue(t, a, e)
	closeTo(t, a, 5, 0)
}

func TestCombinedStandardUncertaintyErrors(t *testing.T) {
	_, e := CombinedStandardUncertainty([]float64{}, nil)
	checkError(t, "InvalidInput:c", e)
	_, e = CombinedStandardUncertainty([]float64{1}, []float64{-1})
	checkError(t, "InvalidInput:u", e)
	_, e = CombinedStandardUncertaintyCorrelated([]float64{1, 1}, []float64{1, 1}, []float64{1, 0.5, 0.25, 1})
	checkError(t, "InvalidInput:r", e)
	_, e = CombinedStandardUncertaintyCovariance([]float64{1, -1}, []float64{1, 2, 2, 1})
	checkError(t, "NoValue", e)
	_, e = CombinedStandardUncertainty([]float64{1e300}, []float64{1e300})
	checkError(t, "NoValue", e)
	_, e = CombinedStandardUncertainty([]float64{1}, []float64{math.NaN()})
	checkError(t, "InvalidInput:u", e)
}

func checkError(t *testing.T, want string, err error) {
	t.Helper()
	if !errorMatches(want, err) {
		t.Errorf("expected %s, got %v", want, err)
	}
}

func TestOutputCovarianceProperties(t *testing.T) {
	outputProperties[float64](t)
	outputProperties[float32](t)
}

func outputProperties[T Float](t *testing.T) {
	t.Helper()
	c, v := convert[T]([]float64{1.5, -2, 0.25, 3}), convert[T]([]float64{4, -1, -1, 9})
	out := make([]T, 4)
	if err := OutputCovariance(c, 2, v, out); err != nil {
		t.Fatal(err)
	}
	for i := range 2 {
		uc, err := CombinedStandardUncertaintyCovariance(c[2*i:2*i+2], v)
		mustValue(t, uc, err)
		single := make([]T, 1)
		if err := OutputCovariance(c[2*i:2*i+2], 1, v, single); err != nil {
			t.Fatal(err)
		}
		closeTo(t, float64(single[0]), float64(T(uc*uc)), float64(T(8*epsilon[T]())*single[0]))
	}
	r := make([]T, 4)
	if err := OutputCorrelation(out, 2, r); err != nil {
		t.Fatal(err)
	}
	closeTo(t, float64(r[0]), 1, 0)
	closeTo(t, float64(r[3]), 1, 0)
	for _, x := range r {
		if abs(x) > 1 {
			t.Errorf("correlation %g", x)
		}
	}
}

func TestOutputCorrelationBoundariesAndValidationOrder(t *testing.T) {
	out := make([]float64, 4)
	for _, tc := range []struct {
		u    []float64
		m    int
		name string
	}{
		{nil, 0, "m"}, {[]float64{1}, int(^uint(0) >> 1), "u_y"}, {[]float64{1, 0, 1, 1}, 2, "u_y"}, {[]float64{math.NaN()}, 1, "u_y"}, {[]float64{1}, 1, "out"},
	} {
		checkError(t, "InvalidInput:"+tc.name, OutputCorrelation(tc.u, tc.m, out))
	}
	checkError(t, "NoValue", OutputCorrelation([]float64{-1}, 1, out[:1]))
	checkError(t, "NoValue", OutputCovariance([]float64{1, -1}, 1, []float64{1, 2, 2, 1}, out[:1]))
	checkError(t, "NoValue", OutputCovariance([]float64{math.MaxFloat64}, 1, []float64{1}, out[:1]))
	for _, tc := range []struct{ c, v []float64 }{{[]float64{1, -1}, []float64{1, 1, 1, 1}}, {[]float64{0, 0}, []float64{1, 0, 0, 1}}} {
		if err := OutputCovariance(tc.c, 1, tc.v, out[:1]); err != nil {
			t.Fatal(err)
		}
		closeTo(t, out[0], 0, 0x1p-1022)
	}
	if err := OutputCovariance([]float64{1e200}, 1, []float64{1e-200}, out[:1]); err != nil {
		t.Fatal(err)
	}
	closeTo(t, out[0], 1e200, 8*epsilon[float64]()*1e200)
	if err := OutputCorrelation([]float64{math.MaxFloat64, math.MaxFloat64, math.MaxFloat64, math.MaxFloat64}, 2, out); err != nil {
		t.Fatal(err)
	}
	closeTo(t, out[1], 1, 4*epsilon[float64]())
}

type replayCapture struct{ messages []string }

func (*replayCapture) Helper() {}
func (c *replayCapture) Errorf(format string, a ...any) {
	c.messages = append(c.messages, fmt.Sprintf(format, a...))
}
func (*replayCapture) Fatalf(format string, a ...any) { panic(fmt.Sprintf(format, a...)) }
func TestReplayRejectsWrongResults(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		c := &replayCapture{}
		replayTwoSlices(c, "combined_standard_uncertainty", func(a, b []float64) (float64, error) { v, e := CombinedStandardUncertainty(a, b); return v * factor, e })
		if len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows") {
			t.Errorf("mutation %g escaped: %v", factor, c.messages)
		}
	}
	c := &replayCapture{}
	replay(c, "missing_function", func(_ string, _ int, _ []float64) (float64, error) { return 0, nil })
	if len(c.messages) != 1 || !strings.Contains(c.messages[0], "no rows") {
		t.Error("missing function escaped")
	}
}

func TestReplayShapeAdapters(t *testing.T) {
	c := &replayCapture{}
	replayUnary(c, "absent_unary", func(x float64) (float64, error) { return x, nil })
	replayBinary(c, "absent_binary", func(x, y float64) (float64, error) { return x + y, nil })
	if len(c.messages) != 2 {
		t.Error("shape adapters must reject missing rows")
	}
}

func TestOutputCovarianceValidationOrder(t *testing.T) {
	for _, tc := range []struct {
		c      []float64
		m      int
		v, out []float64
		name   string
	}{
		{nil, 0, nil, nil, "m"},
		{nil, 1, nil, nil, "c"},
		{[]float64{math.NaN()}, 2, nil, nil, "c"},
		{[]float64{math.NaN()}, 1, nil, nil, "c"},
		{[]float64{1}, 1, nil, nil, "v"},
		{[]float64{1}, 1, []float64{1}, nil, "out"},
	} {
		checkError(t, "InvalidInput:"+tc.name, OutputCovariance(tc.c, tc.m, tc.v, tc.out))
	}
}
