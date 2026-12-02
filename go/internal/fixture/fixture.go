// Package fixture reads the shared, generated tab-separated reference tables.
package fixture

import (
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"strconv"
	"strings"
)

// Table holds column names and unparsed rows, preserving their order.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and rejects rows whose width differs from the header.
func Read(path string) (*Table, error) {
	data, err := fs.ReadFile(os.DirFS(filepath.Dir(path)), filepath.Base(path))
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	table := &Table{}
	for i, line := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		line = strings.TrimSuffix(line, "\r")
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		if table.Columns == nil && line != "" {
			table.Columns = fields
			continue
		}
		if table.Columns == nil || len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture line %d: field count differs from header", i+1)
		}
		table.Rows = append(table.Rows, fields)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture has no header")
	}
	return table, nil
}

// Col returns the named column's index, or -1 if absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a scalar; a dash denotes an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list; a dash denotes an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, item := range fields {
		v, err := strconv.ParseFloat(item, 64)
		if err != nil {
			return nil, fmt.Errorf("fixture list item %d: %w", i, err)
		}
		values[i] = v
	}
	return values, nil
}
