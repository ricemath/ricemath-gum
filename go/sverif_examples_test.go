package gum_test

import (
	"errors"
	"fmt"
	"math"

	gum "ricemath.com/gum"
)

// exampleResult makes the example stop at the first unsuccessful call.
func exampleResult[T any](value T, err error) T {
	if err != nil {
		panic(err)
	}
	return value
}

type exampleSource struct{ word uint64 }

func (s *exampleSource) NextU64() uint64 {
	s.word ^= 1 << 62
	return s.word
}

// numericalTail demonstrates the remaining audited numerical exports.
func numericalTail[T gum.Float](one, two, values []T, p T, plain gum.ModelFunc[gum.Plain[T]], rng *exampleSource) bool {
	exampleResult(gum.CoverageFactorTrapezoidal(p, T(0)))
	exampleResult(gum.CoverageProbabilityTrapezoidal(T(1), T(0)))
	exampleResult(gum.CoverageFactorArcsine(p))
	exampleResult(gum.CoverageRegionProbability(T(1), 1))
	exampleResult(gum.CoverageRegionFactor(p, 1))
	exampleResult(gum.MonteCarloFixedCorrelated(plain, one, one, rng, p, make([]T, 3), make([]T, 6)))
	typeA := exampleResult(gum.TypeAEvaluation(values))
	exampleResult(gum.TypeACovarianceOfMeans(values, values))
	correlation := exampleResult(gum.TypeACorrelation(values, values))
	validation := exampleResult(gum.NewGumValidation(T(0), T(1), T(-1), T(1), T(1), 1))
	estimate, covariance := make([]T, 1), make([]T, 1)
	if err := gum.McMultivariateSummary(values, 1, estimate, covariance); err != nil {
		panic(err)
	}
	exampleResult(gum.McCoverageRegionFactor(values, 1, estimate, covariance, p, make([]T, 7)))
	exampleResult(gum.TypeBRectangular(T(1)))
	exampleResult(gum.TypeBTriangular(T(1)))
	exampleResult(gum.TypeBArcsine(T(1)))
	exampleResult(gum.TypeBTrapezoidal(T(1), T(0)))
	exampleResult(gum.TypeBCurvilinearTrapezoidal(T(1), T(0)))
	return typeA.DegreesOfFreedom == 5 && correlation > T(0.99) && validation.Passed
}

// numericalExamples demonstrates every audited numerical export with caller-owned buffers.
func numericalExamples[T gum.Float]() bool {
	one, two, nu := []T{1}, []T{2}, []T{10}
	c, matrix := make([]T, 1), make([]T, 1)
	values := []T{-2, -1, 0, 1, 2, 3}
	p := T(0.5)
	plain := gum.ModelFunc[gum.Plain[T]](func(x []gum.Plain[T]) gum.Plain[T] { return x[0] })
	dual := gum.ModelFunc[gum.Dual[T]](func(x []gum.Dual[T]) gum.Dual[T] { return x[0] })
	jet := gum.ModelFunc[gum.Jet[T]](func(x []gum.Jet[T]) gum.Jet[T] { return x[0] })
	rng := &exampleSource{word: 1 << 63}
	distributions := []gum.Distribution[T]{gum.NewRectangular(T(0), T(2))}
	exampleResult(gum.NormalCdf(T(0)))
	exampleResult(gum.NormalQuantile(p))
	exampleResult(gum.StudentTCdf(T(0), T(10)))
	exampleResult(gum.StudentTQuantile(p, T(10)))
	exampleResult(gum.CoverageFactor(p, T(10)))
	exampleResult(gum.ExpandedUncertainty(T(1), p, T(10)))
	exampleResult(gum.CoverageProbability(T(1), T(10)))
	exampleResult(gum.TypeBDegreesOfFreedom(T(1)))
	combined := exampleResult(gum.CombinedStandardUncertainty(one, two))
	exampleResult(gum.CombinedStandardUncertaintyCorrelated(one, two, one))
	exampleResult(gum.CombinedStandardUncertaintyCovariance(one, one))
	exampleResult(gum.EffectiveDegreesOfFreedom(one, two, nu))
	uniform := gum.UniformOpen[T](1 << 63)
	exampleResult(gum.Sample(distributions[0], rng))
	summary := exampleResult(gum.NewMcSummary(append([]T{}, values...), p))
	fixed := exampleResult(gum.MonteCarloFixed(plain, distributions, rng, p, make([]T, 1), make([]T, 6)))
	adaptive := exampleResult(gum.MonteCarloAdaptive(plain, distributions, rng, p, 1, make([]T, 1), make([]T, 20000)))
	y := exampleResult(gum.SensitivityCoefficients(dual, one, make([]gum.Dual[T], 1), c))
	derivatives := exampleResult(gum.MixedDerivatives(jet, one, 0, 0, make([]gum.Jet[T], 1)))
	exampleResult(gum.SecondOrderStandardUncertainty(jet, one, two, make([]gum.Jet[T], 1)))
	budget := exampleResult(gum.UncertaintyBudget(dual, one, two, nu, nil, p, make([]gum.Dual[T], 1), c))
	exampleResult(gum.UncertaintyContributions(one, two, c))
	exampleResult(gum.ContributionShares(one, two, c))
	exampleResult(gum.RelativeUncertaintyPowerModel(one, one, two))
	if err := gum.OutputCovariance(one, 1, one, matrix); err != nil {
		panic(err)
	}
	if err := gum.OutputCorrelation(matrix, 1, c); err != nil {
		panic(err)
	}
	tailOK := numericalTail(one, two, values, p, plain, rng)
	return combined == 2 && uniform > 0 && uniform < 1 && summary.StandardUncertainty > 0 &&
		fixed.StandardUncertainty > 0 && adaptive.Trials == 20000 && adaptive.Batches == 2 &&
		y == 1 && derivatives.DI == 1 && budget.Y == 1 && tailOK
}

func Example_sverifNumerical() {
	fmt.Println(numericalExamples[float64](), numericalExamples[float32]())
	// Output: true true
}

// scalarExamples covers every method of Scalar through Plain, Dual and Jet.
func scalarExamples[S gum.Scalar[S]](value S) bool {
	a := value.Constant(1)
	b := value.From(2)
	sum := a.Add(b).Sub(a)
	product := sum.Mul(b).Div(b)
	neg := product.Neg().Neg()
	root := neg.Powi(2).Sqrt()
	e := a.Exp().Ln()
	trig := a.Constant(0).Sin().Add(a.Constant(0).Cos())
	return math.Abs(root.Value()-2) < 0.001 && math.Abs(e.Value()-1) < 0.001 && trig.Value() == 1
}

func helperExamples[T gum.Float]() bool {
	d := gum.Dual[T]{V: 1, Derivative: 1}
	j := gum.Jet[T]{}
	j.Coefficients[0] = 1
	p := gum.Plain[T]{V: 1}
	model := gum.ModelFunc[gum.Plain[T]](func(x []gum.Plain[T]) gum.Plain[T] { return x[0] })
	var contract gum.Model[gum.Plain[T]] = model
	rng := &exampleSource{}
	var source gum.RandomSource = rng
	source.NextU64()
	distributions := []gum.Distribution[T]{
		gum.NewNormal(T(1), T(0)), gum.NewRectangular(T(0), T(2)),
		gum.NewTriangular(T(0), T(1), T(2)), gum.NewArcsine(T(0), T(2)), gum.NewStudentT(T(1), T(0), T(10)),
	}
	for _, distribution := range distributions {
		exampleResult(gum.Sample(distribution, source))
	}
	bad := &gum.InvalidInputError{Name: "p", Reason: "outside domain"}
	missing := &gum.NoValueError{Reason: "not finite"}
	exhausted := &gum.NoConvergenceError{Reason: "capacity"}
	return scalarExamples(d) && scalarExamples(j) && scalarExamples(p) &&
		contract.Eval([]gum.Plain[T]{p}).Value() == 1 && model.EvalFloat([]float64{1}) == 1 &&
		errors.Is(bad, gum.ErrInvalidInput) && errors.Is(missing, gum.ErrNoValue) &&
		errors.Is(exhausted, gum.ErrNoConvergence) && bad.Error() != "" && missing.Error() != "" && exhausted.Error() != "" &&
		gum.Version != "" && distributions[0].Kind == gum.DistributionNormal &&
		distributions[1].Kind == gum.DistributionRectangular && distributions[2].Kind == gum.DistributionTriangular &&
		distributions[3].Kind == gum.DistributionArcsine && distributions[4].Kind == gum.DistributionStudentT
}

func Example_sverifHelpers() {
	fmt.Println(helperExamples[float64](), helperExamples[float32]())
	// Output: true true
}
