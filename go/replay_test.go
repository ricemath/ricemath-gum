package gum

import (
	"errors"
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-gum-rust/go/internal/fixture"
)

type (
	replayReport struct {
		rows, errorRows, xRows int
		worst                  float64
	}
	replayTesting interface {
		Helper()
		Errorf(string, ...any)
		Fatalf(string, ...any)
	}
)

func convert[T Float](a []float64) []T {
	out := make([]T, len(a))
	for i, x := range a {
		out[i] = fromF64[T](x)
	}
	return out
}

func number(t replayTesting, s string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(s)
	if err != nil || !ok {
		t.Fatalf("number %q: %v", s, err)
	}
	return v
}

func integer(t replayTesting, s string) int {
	t.Helper()
	if s == "-" {
		return 0
	}
	v, err := strconv.Atoi(s)
	if err != nil {
		t.Fatalf("integer %q: %v", s, err)
	}
	return v
}

func arguments[T Float](t replayTesting, s string) []T {
	t.Helper()
	a, err := fixture.Floats(s, ",")
	if err != nil {
		t.Fatalf("arguments: %v", err)
	}
	return convert[T](a)
}

func errorMatches(want string, err error) bool {
	var input *InvalidInputError
	switch {
	case strings.HasPrefix(want, "InvalidInput:"):
		return errors.As(err, &input) && input.Name == strings.TrimPrefix(want, "InvalidInput:")
	case want == "NoValue":
		return errors.Is(err, ErrNoValue)
	case want == "NoConvergence":
		return errors.Is(err, ErrNoConvergence)
	default:
		return false
	}
}

func checkReplayValue[T Float](t replayTesting, row map[string]string, y T, err error, r *replayReport) []string {
	t.Helper()
	if row["error"] != "-" {
		r.errorRows++
		if !errorMatches(row["error"], err) {
			return []string{fmt.Sprintf("expected %s, got %v", row["error"], err)}
		}
		return nil
	}
	o := number(t, row["o"])
	if err != nil {
		return []string{fmt.Sprintf("expected %g, got %v", o, err)}
	}
	v := float64(y)
	if math.IsInf(o, 0) {
		if math.Float64bits(v) != math.Float64bits(o) {
			return []string{fmt.Sprintf("infinite oracle %g, got %g", o, v)}
		}
		return nil
	}
	unit := number(t, row["scale"])
	switch row["unit"] {
	case "eps":
		unit *= float64(epsilon[T]())
	case "abs":
	default:
		t.Fatalf("bad unit %s", row["unit"])
	}
	bound := number(t, row["k"]) * unit
	if row["unit"] == "eps" && unit > 0 {
		r.worst = math.Max(r.worst, math.Abs(v-o)/unit)
	}
	var failures []string
	exact := bound <= 0 && math.Float64bits(v) == math.Float64bits(o)
	if !exact && !(math.Abs(v-o) <= bound) {
		failures = append(failures, fmt.Sprintf("route O got %g oracle %g bound %g", v, o, bound))
	}
	if row["x"] != "-" {
		r.xRows++
		x := number(t, row["x"])
		if !(math.Abs(v-x) <= bound+math.Abs(x-o)) {
			failures = append(failures, fmt.Sprintf("route X got %g x %g", v, x))
		}
	}
	return failures
}

// replay applies the Rust O/X bounds unchanged, collects all failures, and rejects
// missing functions. Callbacks accept the variant, first-slice length, and arguments.
func replay[T Float](t replayTesting, function string, f func(string, int, []T) (T, error)) replayReport {
	t.Helper()
	name := "values.tsv"
	if is32[T]() {
		name = "values_f32.tsv"
	}
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		t.Fatalf("fixture: %v", err)
	}
	var report replayReport
	var failures []string
	for _, fields := range table.Rows {
		if fields[table.Col("function")] != function {
			continue
		}
		report.rows++
		row := make(map[string]string, len(fields))
		for i, k := range table.Columns {
			row[k] = fields[i]
		}
		y, err := f(row["variant"], integer(t, row["n"]), arguments[T](t, row["args"]))
		for _, why := range checkReplayValue(t, row, y, err, &report) {
			failures = append(failures, fmt.Sprintf("%s %s %s args=%s: %s", name, function, row["variant"], row["args"], why))
		}
	}
	if report.rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %s", strings.Join(failures, "\n"))
	}
	return report
}

func replayTwoSlices[T Float](t replayTesting, name string, f func([]T, []T) (T, error)) replayReport {
	t.Helper()
	return replay(t, name, func(_ string, n int, a []T) (T, error) { return f(a[:n], a[n:]) })
}

func replayThreeSlices[T Float](t replayTesting, name string, f func([]T, []T, []T) (T, error)) replayReport {
	t.Helper()
	return replay(t, name, func(_ string, n int, a []T) (T, error) { end := min(2*n, len(a)); return f(a[:n], a[n:end], a[end:]) })
}

func replayUnary[T Float](t replayTesting, name string, f func(T) (T, error)) replayReport {
	t.Helper()
	return replay(t, name, func(_ string, _ int, a []T) (T, error) { return f(a[0]) })
}

func replayBinary[T Float](t replayTesting, name string, f func(T, T) (T, error)) replayReport {
	t.Helper()
	return replay(t, name, func(_ string, _ int, a []T) (T, error) { return f(a[0], a[1]) })
}

func replayMultivariate[T Float](t *testing.T) {
	t.Helper()
	name := "multivariate.tsv"
	if is32[T]() {
		name = "multivariate_f32.tsv"
	}
	data, err := os.ReadFile("../tests/data/" + name)
	if err != nil {
		t.Fatal(err)
	}
	var r replayReport
	var failures []string
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		r.rows++
		fields := strings.Split(line, "\t")
		n := integer(t, fields[1])
		parts := strings.SplitN(fields[2], ",", 3)
		entry, m := integer(t, parts[0]), integer(t, parts[1])
		a := arguments[T](t, parts[2])
		out := make([]T, m*m)
		if fields[0] == "output_covariance" {
			err = OutputCovariance(a[:n], m, a[n:], out)
		} else {
			err = OutputCorrelation(a, m, out)
		}
		want := fields[3]
		if want != "-" && want != "NoValue" {
			want = "InvalidInput:" + want
		}
		row := map[string]string{"error": want, "o": fields[4], "scale": fields[5], "k": fields[6], "x": "-", "unit": "eps"}
		var y T
		if err == nil {
			y = out[entry]
		}
		failures = append(failures, checkReplayValue(t, row, y, err, &r)...)
		if want != "-" || err != nil {
			continue
		}
		r.xRows++
		failures = append(failures, multivariateChecks(t, fields, out, entry, m)...)

	}
	if r.rows != 26 || r.errorRows != 8 {
		t.Errorf("counts: %+v", r)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %s", strings.Join(failures, "\n"))
	}
	t.Logf("%s: %+v", name, r)
}

type splitMix64 struct{ state uint64 }

func (g *splitMix64) next() uint64 {
	g.state += 0x9E3779B97F4A7C15
	z := g.state
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

func modelValue[S Scalar[S]](variant string, x []S) S {
	var k S
	name := strings.Split(variant, "/")[0]
	arity := map[string]int{"linear": 3, "product": 3, "power": 3, "decay": 3, "trig": 2, "log_ratio": 3, "gauge": 5, "product2": 2, "first": 1, "square": 1}
	if len(x) != arity[name] {
		return k.From(math.NaN())
	}
	switch strings.Split(variant, "/")[0] {
	case "linear":
		return x[0].Add(k.From(2).Mul(x[1])).Sub(k.From(3).Mul(x[2]))
	case "product":
		return x[0].Mul(x[1]).Div(x[2])
	case "power":
		return x[0].Powi(2).Mul(x[1].Sqrt()).Div(x[2].Powi(3))
	case "decay":
		return x[0].Mul(x[1].Mul(x[2]).Neg().Exp())
	case "trig":
		return x[0].Mul(x[1].Sin()).Add(x[0].Mul(x[1]).Cos())
	case "log_ratio":
		return x[2].Mul(x[0].Div(x[1]).Ln())
	case "gauge":
		return x[0].Mul(k.From(1).Add(x[1].Mul(x[2]))).Add(x[3]).Div(k.From(1).Add(x[4].Mul(x[2])))
	case "product2":
		return x[0].Mul(x[1])
	case "first":
		return x[0]
	case "square":
		return x[0].Mul(x[0])
	default:
		panic("not a model: " + variant)
	}
}

func symmetryFailures[T Float](out []T, m int) []string {
	for i := range m {
		for j := range m {
			if math.Float64bits(float64(out[i*m+j])) != math.Float64bits(float64(out[j*m+i])) {
				return []string{"asymmetric output"}
			}
		}
	}
	return nil
}

func multivariateChecks[T Float](t replayTesting, fields []string, out []T, entry, m int) []string {
	t.Helper()
	failures := symmetryFailures(out, m)
	x, scale := number(t, fields[7]), number(t, fields[5])
	if !(math.Abs(float64(out[entry])-x) <= 1e-6*scale) {
		failures = append(failures, "route X: "+strings.Join(fields, "\t"))
	}
	return failures
}
