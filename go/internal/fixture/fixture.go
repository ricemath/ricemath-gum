// Package fixture reads the shared tab-separated oracle fixtures.
package fixture

import (
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
)

// Table holds the header and rows of a fixture file.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read reads a tab-separated table, skipping lines that start with #.
func Read(path string) (*Table, error) {
	//nolint:gosec // Fixture paths are supplied by tests, not external users.
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	table := &Table{}
	for _, text := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		text = strings.TrimSuffix(text, "\r")
		if strings.HasPrefix(text, "#") {
			continue
		}
		fields := strings.Split(text, "\t")
		if table.Columns == nil {
			if text == "" {
				return nil, fmt.Errorf("fixture has no header")
			}
			table.Columns = fields
		} else {
			if len(fields) != len(table.Columns) {
				return nil, fmt.Errorf("fixture row has %d fields, want %d", len(fields), len(table.Columns))
			}
			table.Rows = append(table.Rows, fields)
		}
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture has no header")
	}
	return table, nil
}

// Col returns the column index, or -1 when name is absent.
func (t *Table) Col(name string) int { return slices.Index(t.Columns, name) }

// Float parses a number; a dash denotes an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, false, fmt.Errorf("fixture number %q: %w", field, err)
	}
	return v, true, nil
}

// Floats parses a separated list; a dash denotes an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	parts := strings.Split(field, sep)
	values := make([]float64, len(parts))
	for i, part := range parts {
		value, ok, err := Float(part)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, fmt.Errorf("missing number inside fixture list")
		}
		values[i] = value
	}
	return values, nil
}
