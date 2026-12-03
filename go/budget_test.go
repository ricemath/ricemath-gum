package gum

import (
	"os"
"path/filepath"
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

func TestBudgetContributionSharesRelativeUncertaintyPowerModelReplay(t *testing.T) {
	budgetReplay[float64](t)
	budgetReplay[float32](t)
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
		data, err := os.ReadFile(filepath.Clean("../src/" + module + ".rs"))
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
