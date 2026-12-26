package gum

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"
)

func cvNums(t *testing.T, s, sep string) []float64 {
	t.Helper()
	if s == "-" {
		return nil
	}
	var out []float64
	for _, f := range strings.Split(s, sep) {
		v, err := strconv.ParseFloat(f, 64)
		if err != nil {
			t.Fatalf("number %q: %v", f, err)
		}
		out = append(out, v)
	}
	return out
}

func cvErrorMatches(want string, err error) bool {
	var in *InvalidInputError
	switch {
	case strings.HasPrefix(want, "InvalidInput:"):
		return errors.As(err, &in) && in.Name == strings.TrimPrefix(want, "InvalidInput:")
	case want == "NoValue":
		return errors.Is(err, ErrNoValue)
	}
	return false
}

func cvRun(name string, a []float64) (values []float64, text string, err error) {
	one := func(v float64, err error) ([]float64, string, error) { return []float64{v}, "", err }
	two := func(x, y float64, err error) ([]float64, string, error) { return []float64{x, y}, "", err }
	switch name {
	case "conformity_probability":
		return one(ConformityProbability(a[0], a[1], a[2], a[3], a[4]))
	case "nonconformance_probability":
		return one(NonconformanceProbability(a[0], a[1], a[2], a[3], a[4]))
	case "acceptance_limits":
		x, y, err := AcceptanceLimits(a[0], a[1], a[2], a[3])
		return two(x, y, err)
	case "guard_band_simple":
		return one(GuardBandSimple(a[0], a[1]))
	case "acceptance_limits_guarded":
		x, y, err := AcceptanceLimitsGuarded(a[0], a[1], a[2])
		return two(x, y, err)
	case "decision":
		rule := DecisionRule[float64]{Kind: DecisionRuleKind(a[4]), Value: a[5]}
		r, err := ConformityDecision(a[0], a[1], a[2], a[3], rule)
		letter := "R"
		if r.Decision == Accept {
			letter = "A"
		}
		return []float64{r.Probability}, letter, err
	case "measurement_capability_index":
		return one(MeasurementCapabilityIndex(a[0], a[1], a[2]))
	case "test_uncertainty_ratio":
		return one(TestUncertaintyRatio(a[0], a[1], a[2]))
	case "consumer_risk":
		return one(ConsumerRisk(a[0], a[1], a[2], a[3], a[4], a[5], a[6]))
	case "producer_risk":
		return one(ProducerRisk(a[0], a[1], a[2], a[3], a[4], a[5], a[6]))
	}
	panic("unknown function " + name)
}

func TestConformityReplay(t *testing.T) {
	data := string(repoFile(t, "tests/data/conformity.tsv"))
	values, errs := 0, 0
	for _, line := range strings.Split(strings.TrimSpace(data), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		got, letter, err := cvRun(f[0], cvNums(t, f[1], " "))
		if f[2] != "-" {
			errs++
			want := f[2]
			if want != "NoValue" {
				want = "InvalidInput:" + want
			}
			if !cvErrorMatches(want, err) {
				t.Errorf("%s: got %v", line, err)
			}
			continue
		}
		values++
		if err != nil {
			t.Errorf("%s: %v", line, err)
			continue
		}
		outs := strings.Split(f[3], ",")
		if letter != "" {
			if outs[0] != letter {
				t.Errorf("%s: decision %s", line, letter)
			}
			outs = outs[1:]
		}
		tol := cvNums(t, f[6], ",")[0]
		want := cvNums(t, strings.Join(outs, ","), ",")
		if len(want) != len(got) {
			t.Errorf("%s: %d outputs", line, len(got))
			continue
		}
		for i, w := range want {
			bound := tol
			if f[5] == "rel" {
				bound = tol * math.Abs(w)
			}
			if math.Float64bits(got[i]) != math.Float64bits(w) && !(math.Abs(got[i]-w) <= bound) {
				t.Errorf("%s: got %g", line, got[i])
			}
		}
	}
	if values < 60 || errs < 20 {
		t.Fatalf("rows %d %d", values, errs)
	}
}

func cvCompare(name, variant string, p, q []float64, i int) ([]float64, error) {
	v := func(x float64, err error) ([]float64, error) { return []float64{x}, err }
	e := func(x Equivalence[float64], err error) ([]float64, error) {
		return []float64{x.D, x.U, x.Expanded}, err
	}
	c := func(x Consensus[float64], err error) ([]float64, error) {
		return []float64{x.Mean, x.U, x.Tau2}, err
	}
	switch name {
	case "en_number":
		return v(EnNumber(p[0], p[1], p[2], p[3]))
	case "zeta_score":
		return v(ZetaScore(p[0], p[1], p[2], p[3]))
	case "z_score":
		return v(ZScore(p[0], p[1], p[2]))
	case "z_prime_score":
		return v(ZPrimeScore(p[0], p[1], p[2], p[3]))
	case "degree_of_equivalence":
		return e(DegreeOfEquivalence(p[0], p[1], p[2], p[3], p[4]))
	case "pairwise_degree_of_equivalence":
		return e(PairwiseDegreeOfEquivalence(p[0], p[1], p[2], p[3]))
	case "degree_of_equivalence_to_weighted_mean":
		return e(DegreeOfEquivalenceToWeightedMean(p, q, i))
	case "score_class":
		kind := map[string]ScoreKind{"En": ScoreEn, "Zeta": ScoreZeta, "Z": ScoreZ}[variant]
		if variant == "ZPrime" {
			kind = ScoreZPrime
		}
		k, err := ClassifyScore(p[0], kind)
		return []float64{float64(k)}, err
	case "consistency_chi_square":
		chi, dof, pv, err := ConsistencyChiSquare(p, q)
		return []float64{chi, float64(dof), pv}, err
	case "consensus_dersimonian_laird":
		return c(ConsensusDerSimonianLaird(p, q))
	case "consensus_mandel_paule":
		return c(ConsensusMandelPaule(p, q))
	}
	panic("unknown function " + name)
}

func TestComparisonReplay(t *testing.T) {
	data := string(repoFile(t, "tests/data/comparison.tsv"))
	ok, errs := 0, 0
	for _, line := range strings.Split(strings.TrimSpace(data), "\n") {
		if strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function\t") {
			continue
		}
		f := strings.Split(line, "\t")
		idx, convErr := strconv.Atoi(f[4])
		if convErr != nil {
			t.Fatalf("bad index %q: %v", f[4], convErr)
		}
		got, err := cvCompare(f[0], f[1], cvNums(t, f[2], ","), cvNums(t, f[3], ","), idx)
		if f[5] != "-" {
			errs++
			if !cvErrorMatches(f[5], err) {
				t.Errorf("%s: got %v", line, err)
			}
			continue
		}
		ok++
		want := cvNums(t, f[6], ",")
		if err != nil || len(got) != len(want) {
			t.Errorf("%s: %v %v", line, got, err)
			continue
		}
		for i, w := range want {
			switch {
			case w == 0:
				if math.Abs(got[i]) > 1e-14 {
					t.Errorf("%s: got %g", line, got[i])
				}
			case f[0] == "consistency_chi_square" && got[i] < 1e-30:
				if w >= 1e-29 {
					t.Errorf("%s: got %g", line, got[i])
				}
			case math.Abs(got[i]-w) > 1e-12*math.Abs(w):
				t.Errorf("%s: got %g want %g", line, got[i], w)
			}
		}
	}
	if ok < 400 || errs < 24 {
		t.Fatalf("rows %d %d", ok, errs)
	}
}

func TestConformityComparisonInvalidInput(t *testing.T) {
	if _, err := ConformityProbability(0.0, -1, math.Inf(1), -2, 2); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("conformity: %v", err)
	}
	if _, err := EnNumber(1.0, -1, 0, 1); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("en: %v", err)
	}
	if _, _, _, err := ConsistencyChiSquare([]float64{1}, []float64{1}); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("chi: %v", err)
	}
	_ = fmt.Sprint
}

func ExampleEnNumber() {
	en, err := EnNumber(10.3, 0.2, 10.0, 0.1)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6f\n", en)
	// Output: 1.341641
}

func ExampleConformityProbability() {
	p, err := ConformityProbability(0.0, 1.0, math.Inf(1), -2.0, 2.0)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6f\n", p)
	// Output: 0.954500
}
