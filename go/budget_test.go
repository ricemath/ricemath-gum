package gum

import (
	"math"
	"os"
	"regexp"
	"strings"
	"testing"
)

func budgetReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "uncertainty_budget", func(v string, n int, a []T) (T, error) {
		parts := strings.Split(v, "/")
		var corr []T
		if parts[1] == "corr" {
			corr = a[3*n : 3*n+n*n]
		}
		model := ModelFunc[Dual[T]](func(x []Dual[T]) Dual[T] { return modelValue(v, x) })
		b, err := UncertaintyBudget(model, a[:n], a[n:2*n], a[2*n:3*n], corr, a[len(a)-1], make([]Dual[T], n), make([]T, n))
		if err == nil {
			bitsEq(t, b.ExpandedUncertainty, T(b.CoverageFactor*b.CombinedStandardUncertainty))
			k, e := CoverageFactor(a[len(a)-1], b.EffectiveDegreesOfFreedom)
			check(t, e == nil)
			bitsEq(t, b.CoverageFactor, k)
		}
		return map[string]T{"y": b.Y, "uc": b.CombinedStandardUncertainty, "nu_eff": b.EffectiveDegreesOfFreedom, "k": b.CoverageFactor, "U": b.ExpandedUncertainty}[parts[2]], err
	})
	check(t, r.rows == 34 && r.errorRows == 4)
	t.Logf("budget %T: %+v", T(0), r)
	var report replayReport
	for _, f := range summaryData[T](t, "contributions", true) {
		c, x, u := arguments[T](t, f[2]), arguments[T](t, f[3]), arguments[T](t, f[4])
		out := make([]T, integer(t, f[5]))
		var y T
		var err error
		switch f[0] {
		case "uncertainty_contributions":
			y, err = UncertaintyContributions(c, u, out)
		case "contribution_shares":
			y, err = ContributionShares(c, u, out)
		case "relative_uncertainty_power_model":
			y, err = RelativeUncertaintyPowerModel(c, x, u)
		default:
			t.Fatal(f[0])
		}
		got := []T{y}
		if f[0] != "relative_uncertainty_power_model" {
			got = append(got, out...)
		}
		summaryCheck(t, got, err, f[6], f[7], f[8], f[9], f[10], &report)
	}
	check(t, report.rows == 51)
	t.Logf("contributions %T: %+v", T(0), report)
}

func budgetProperties[T Float](t *testing.T) {
	t.Helper()
	inf := T(math.Inf(1))
	nu := []T{inf, inf, inf}
	identity := []T{1, 0, 0, 0, 1, 0, 0, 0, 1}
	p := T(0.95)
	linear := func(u, nu, r []T, p T) (Budget[T], error) {
		c := make([]T, 3)
		b, err := UncertaintyBudget(ModelFunc[Dual[T]](func(x []Dual[T]) Dual[T] { return modelValue("linear", x) }), []T{1, 2, 3}, u, nu, r, p, make([]Dual[T], 3), c)
		for i, w := range []T{1, 2, -3} {
			bitsEq(t, c[i], w)
		}
		return b, err
	}
	for _, u := range [][]T{{1, 1, 1}, {0, 0, 0}, {0.01, 5, 0}} {
		a, err := linear(u, nu, nil, p)
		check(t, err == nil)
		b, err := linear(u, nu, identity, p)
		check(t, err == nil)
		closeTo(t, float64(a.CombinedStandardUncertainty), float64(b.CombinedStandardUncertainty), 32*float64(epsilon[T]())*float64(a.CombinedStandardUncertainty))
		bitsEq(t, a.CoverageFactor, b.CoverageFactor)
	}
	_, err := linear([]T{1, 1, 1}, []T{3, 3, 3}, identity, p)
	check(t, errorMatches("InvalidInput:nu", err))
	_, err = linear([]T{0, 0, 0}, []T{3, 3, 3}, nil, p)
	check(t, errorMatches("NoValue", err))
	for _, bad := range []T{0, 1, -1, T(math.NaN())} {
		_, err = linear([]T{1, 1, 1}, nu, nil, bad)
		check(t, errorMatches("InvalidInput:p", err))
	}
	_, err = linear([]T{-1, -1, -1}, []T{0, 0, 0}, nil, 0)
	check(t, errorMatches("InvalidInput:u", err))
	c, u, out := []T{-2, 1, 3}, []T{1, 0, 2}, make([]T, 3)
	uc, err := UncertaintyContributions(c, u, out)
	check(t, err == nil)
	norm := sqrt(T(T(out[0]*out[0])+T(out[1]*out[1])) + T(out[2]*out[2]))
	closeTo(t, float64(norm), float64(uc), 3*float64(epsilon[T]()*uc))
	_, err = ContributionShares(c, u, out)
	check(t, err == nil)
	closeTo(t, float64(out[0]+out[1]+out[2]), 1, 3*float64(epsilon[T]()))
	x := []T{2, 3, 4}
	y := T(x[0]*x[1]) / x[2]
	rel, err := RelativeUncertaintyPowerModel([]T{1, 1, -1}, x, u)
	check(t, err == nil)
	uc, err = CombinedStandardUncertainty([]T{y / x[0], y / x[1], -y / x[2]}, u)
	check(t, err == nil)
	closeTo(t, float64(rel*abs(y)), float64(uc), 8*float64(epsilon[T]()*uc))
	r := replayTwoSlices(t, "combined_standard_uncertainty", CombinedStandardUncertainty[T])
	t.Logf("contribution identity dependency %T: %+v", T(0), r)
}

func TestBudgetContributionSharesRelativeUncertaintyPowerModelReplay(t *testing.T) {
	budgetReplay[float64](t)
	budgetReplay[float32](t)
}
func TestBudgetContributionSharesProperties(t *testing.T) {
	budgetProperties[float64](t)
	budgetProperties[float32](t)
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"combined_standard_uncertainty": CombinedStandardUncertainty[float64], "combined_standard_uncertainty_correlated": CombinedStandardUncertaintyCorrelated[float64], "combined_standard_uncertainty_covariance": CombinedStandardUncertaintyCovariance[float64], "output_covariance": OutputCovariance[float64], "output_correlation": OutputCorrelation[float64],
		"sensitivity_coefficients": SensitivityCoefficients[float64], "mixed_derivatives": MixedDerivatives[float64], "second_order_standard_uncertainty": SecondOrderStandardUncertainty[float64],
		"normal_cdf": NormalCdf[float64], "normal_quantile": NormalQuantile[float64], "student_t_cdf": StudentTCdf[float64], "student_t_quantile": StudentTQuantile[float64],
		"coverage_factor": CoverageFactor[float64], "expanded_uncertainty": ExpandedUncertainty[float64], "coverage_probability": CoverageProbability[float64], "coverage_factor_trapezoidal": CoverageFactorTrapezoidal[float64], "coverage_probability_trapezoidal": CoverageProbabilityTrapezoidal[float64], "coverage_factor_arcsine": CoverageFactorArcsine[float64], "coverage_region_probability": CoverageRegionProbability[float64], "coverage_region_factor": CoverageRegionFactor[float64],
		"uniform_open": UniformOpen[float64], "sample": Sample[float64], "type_a_evaluation": TypeAEvaluation[float64], "type_a_covariance_of_means": TypeACovarianceOfMeans[float64], "type_a_correlation": TypeACorrelation[float64], "mc_summary": NewMcSummary[float64], "gum_validation": NewGumValidation[float64], "mc_multivariate_summary": McMultivariateSummary[float64], "mc_coverage_region_factor": McCoverageRegionFactor[float64],
		"monte_carlo_fixed": MonteCarloFixed[float64], "monte_carlo_fixed_correlated": MonteCarloFixedCorrelated[float64], "monte_carlo_adaptive": MonteCarloAdaptive[float64],
		"effective_degrees_of_freedom": EffectiveDegreesOfFreedom[float64], "type_b_degrees_of_freedom": TypeBDegreesOfFreedom[float64], "type_b_rectangular": TypeBRectangular[float64], "type_b_triangular": TypeBTriangular[float64], "type_b_arcsine": TypeBArcsine[float64], "type_b_trapezoidal": TypeBTrapezoidal[float64], "type_b_curvilinear_trapezoidal": TypeBCurvilinearTrapezoidal[float64],
		"uncertainty_budget": UncertaintyBudget[float64], "uncertainty_contributions": UncertaintyContributions[float64], "contribution_shares": ContributionShares[float64], "relative_uncertainty_power_model": RelativeUncertaintyPowerModel[float64],
	}
	found := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"budget", "combine", "coverage", "dual", "jet", "monte_carlo", "normal", "sampling", "second_order", "student_t", "summary", "welch"} {
		data, err := os.ReadFile("../src/" + module + ".rs")
		if err != nil {
			t.Fatal(err)
		}
		for _, m := range pattern.FindAllStringSubmatch(strings.SplitN(string(data), "#[cfg(test)]", 2)[0], -1) {
			name := m[1]
			check(t, !found[name])
			found[name] = true
			if ports[name] == nil {
				t.Errorf("missing Go port: %s", name)
			}
		}
	}
	check(t, len(found) == 43 && len(ports) == 43)
	for name := range ports {
		if !found[name] {
			t.Errorf("no Rust function: %s", name)
		}
	}
}
