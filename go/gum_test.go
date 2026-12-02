package gum

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-gum-rust/go/internal/fixture"
)

func TestModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	check(t, !(err != nil))
	check(t, !(!strings.Contains(string(data), "version = \""+Version+"\"")))
	data, err = os.ReadFile("go.mod")
	check(t, !(err != nil))
	check(t, !(string(data) != "module github.com/ricemath/ricemath-gum-rust/go\n\ngo 1.24\n"))
	check(t, !(_, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist)))
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "p", Reason: "outside domain"}
	noValue := &NoValueError{Reason: "overflow"}
	noConvergence := &NoConvergenceError{Reason: "trial limit"}
	cases := []struct { err, sentinel error; text string }{
		{invalid, ErrInvalidInput, "invalid input p: outside domain"},
		{noValue, ErrNoValue, "no value: overflow"},
		{noConvergence, ErrNoConvergence, "no convergence: trial limit"},
	}
	for _, tc := range cases {
		t.Run(tc.text, func(t *testing.T) {
			wrapped := fmt.Errorf("context: %w", tc.err)
			check(t, !(tc.err.Error() != tc.text))
			for _, sentinel := range []error{ErrInvalidInput, ErrNoValue, ErrNoConvergence} {
				check(t, !(errors.Is(wrapped, sentinel) != (sentinel == tc.sentinel)))
			}
			check(t, !(errors.Is(wrapped, errors.New("unrelated"))))
		})
	}
	var gotInvalid *InvalidInputError
	var gotNoValue *NoValueError
	var gotNoConvergence *NoConvergenceError
	check(t, !(!errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || *gotInvalid != *invalid))
	check(t, !(!errors.As(fmt.Errorf("wrapped: %w", noValue), &gotNoValue) || *gotNoValue != *noValue))
	check(t, !(!errors.As(fmt.Errorf("wrapped: %w", noConvergence), &gotNoConvergence) || *gotNoConvergence != *noConvergence))
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Split("function\tvariant\tn\targs\terror\tunit\to\to_dec\tscale\tk\tx", "\t")
	for name, count := range map[string]int{"values.tsv": 1795, "values_f32.tsv": 1778} {
		t.Run(name, func(t *testing.T) {
			table, err := fixture.Read("../tests/fixtures/"+name)
			check(t, !(err != nil))
			check(t, !(len(table.Rows) != count || !reflect.DeepEqual(table.Columns, columns)))
			for i, column := range columns {
				check(t, !(table.Col(column) != i))
			}
			check(t, !(table.Col("absent") != -1))
		})
	}
}

func TestFixtureReadErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	check(t, !(_, err := fixture.Read(path); err == nil))
	for _, text := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# comment\n"} {
		check(t, !(err := os.WriteFile(path, []byte(text), 0o600); err != nil))
		check(t, !(_, err := fixture.Read(path); err == nil))
	}
	check(t, !(err := os.WriteFile(path, []byte("# comment\r\na\tb\r\n1\t\r\n"), 0o600); err != nil))
	table, err := fixture.Read(path)
	check(t, !(err != nil || len(table.Rows) != 1 || table.Rows[0][1] != ""))
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		switch field {
		case "-":
			check(t, !(ok || err != nil))
		case "nan":
			check(t, !(!ok || err != nil || !math.IsNaN(v)))
		case "inf", "-inf":
			sign := 1
			if field == "-inf" { sign = -1 }
			check(t, !(!ok || err != nil || !math.IsInf(v, sign)))
		case "1.25":
			check(t, !(!ok || err != nil || math.Float64bits(v) != math.Float64bits(1.25)))
		case "bad":
			check(t, !(err == nil))
		}
	}
	values, err := fixture.Floats("1.25;inf;nan", ";")
	check(t, !(err != nil || len(values) != 3 || math.Float64bits(values[0]) != math.Float64bits(1.25) || !math.IsInf(values[1], 1) || !math.IsNaN(values[2])))
	values, err = fixture.Floats("-", ",")
	check(t, !(err != nil || len(values) != 0))
	for _, field := range []string{"1,bad", "1,-", ""} {
		check(t, !(_, err := fixture.Floats(field, ","); err == nil))
	}
}

func check(t *testing.T, ok bool) {
	t.Helper()
	if !ok { t.Fatal("condition failed") }
}
