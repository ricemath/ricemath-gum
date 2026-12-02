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
	if err != nil { t.Fatal(err) }
	if !strings.Contains(string(data), "version = \""+Version+"\"") { t.Fatal("Version differs from Cargo.toml") }
	data, err = os.ReadFile("go.mod")
	if err != nil { t.Fatal(err) }
	if string(data) != "module github.com/ricemath/ricemath-gum-rust/go\n\ngo 1.24\n" { t.Fatal("unexpected module definition") }
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) { t.Fatalf("go.sum: %v", err) }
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
			if tc.err.Error() != tc.text { t.Fatal(tc.err.Error()) }
			for _, sentinel := range []error{ErrInvalidInput, ErrNoValue, ErrNoConvergence} {
				if errors.Is(wrapped, sentinel) != (sentinel == tc.sentinel) { t.Fatalf("sentinel %v", sentinel) }
			}
			if errors.Is(wrapped, errors.New("unrelated")) { t.Fatal("matched unrelated error") }
		})
	}
	var gotInvalid *InvalidInputError
	var gotNoValue *NoValueError
	var gotNoConvergence *NoConvergenceError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || *gotInvalid != *invalid { t.Fatal("InvalidInput fields") }
	if !errors.As(fmt.Errorf("wrapped: %w", noValue), &gotNoValue) || *gotNoValue != *noValue { t.Fatal("NoValue fields") }
	if !errors.As(fmt.Errorf("wrapped: %w", noConvergence), &gotNoConvergence) || *gotNoConvergence != *noConvergence { t.Fatal("NoConvergence fields") }
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Split("function\tvariant\tn\targs\terror\tunit\to\to_dec\tscale\tk\tx", "\t")
	for name, count := range map[string]int{"values.tsv": 1795, "values_f32.tsv": 1778} {
		t.Run(name, func(t *testing.T) {
			table, err := fixture.Read("../tests/fixtures/"+name)
			if err != nil { t.Fatal(err) }
			if len(table.Rows) != count || !reflect.DeepEqual(table.Columns, columns) { t.Fatalf("rows=%d columns=%v", len(table.Rows), table.Columns) }
			for i, column := range columns {
				if table.Col(column) != i { t.Fatal(column) }
			}
			if table.Col("absent") != -1 { t.Fatal("missing column") }
		})
	}
}

func TestFixtureReadErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	if _, err := fixture.Read(path); err == nil { t.Fatal("accepted absent file") }
	for _, text := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# comment\n"} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil { t.Fatal(err) }
		if _, err := fixture.Read(path); err == nil { t.Fatalf("accepted %q", text) }
	}
	if err := os.WriteFile(path, []byte("# comment\r\na\tb\r\n1\t\r\n"), 0o600); err != nil { t.Fatal(err) }
	table, err := fixture.Read(path)
	if err != nil || len(table.Rows) != 1 || table.Rows[0][1] != "" { t.Fatalf("trailing empty field: %v, %v", table, err) }
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		switch field {
		case "-":
			if ok || err != nil { t.Fatal("missing value") }
		case "nan":
			if !ok || err != nil || !math.IsNaN(v) { t.Fatal("nan") }
		case "inf", "-inf":
			sign := 1
			if field == "-inf" { sign = -1 }
			if !ok || err != nil || !math.IsInf(v, sign) { t.Fatal(field) }
		case "1.25":
			if !ok || err != nil || math.Float64bits(v) != math.Float64bits(1.25) { t.Fatal("finite value") }
		case "bad":
			if err == nil { t.Fatal("invalid number") }
		}
	}
	values, err := fixture.Floats("1.25;inf;nan", ";")
	if err != nil || len(values) != 3 || math.Float64bits(values[0]) != math.Float64bits(1.25) || !math.IsInf(values[1], 1) || !math.IsNaN(values[2]) { t.Fatalf("list: %v, %v", values, err) }
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 { t.Fatal("missing list") }
	for _, field := range []string{"1,bad", "1,-", ""} {
		if _, err := fixture.Floats(field, ","); err == nil { t.Fatalf("accepted %q", field) }
	}
}
