package gum

import (
	"math"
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
