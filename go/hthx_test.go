package hthx

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-ht-hx-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-ht-hx-rust/go\n\ngo 1.24\n" {
		t.Fatal("module declaration differs")
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatal("go.sum must not exist", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "ntu", Reason: "must be finite"}
	noValue := &NoValueError{Reason: "outside range"}
	noConvergence := &NoConvergenceError{Reason: "iteration limit"}
	sentinels := []error{ErrInvalidInput, ErrNoValue, ErrNoConvergence}
	for i, tc := range []struct {
		err  error
		text string
	}{
		{invalid, "invalid input ntu: must be finite"},
		{noValue, "no value: outside range"},
		{noConvergence, "no convergence: iteration limit"},
	} {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if tc.err.Error() != tc.text {
			t.Errorf("text: %s", tc.err)
		}
		for j, sentinel := range sentinels {
			if errors.Is(wrapped, sentinel) != (i == j) {
				t.Errorf("Is(%d, %d)", i, j)
			}
		}
		if errors.Is(wrapped, errors.New(tc.text)) {
			t.Fatal("matched unrelated error")
		}
	}
	var gotInvalid *InvalidInputError
	var gotValue *NoValueError
	var gotConvergence *NoConvergenceError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInput As")
	}
	if !errors.As(fmt.Errorf("wrapped: %w", noValue), &gotValue) || *gotValue != *noValue {
		t.Fatal("NoValue As")
	}
	if !errors.As(fmt.Errorf("wrapped: %w", noConvergence), &gotConvergence) || *gotConvergence != *noConvergence {
		t.Fatal("NoConvergence As")
	}
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Fields("function variant a1 a2 a3 a4 a5 error o o_dec scale k x mono")
	for _, tc := range []struct {
		name string
		rows int
	}{{"values.tsv", 3107}, {"values_f32.tsv", 3017}} {
		table, err := fixture.Read("../tests/fixtures/" + tc.name)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, columns) {
			t.Fatalf("%s: header or row count", tc.name)
		}
		for i, name := range columns {
			if table.Col(name) != i {
				t.Fatalf("column %s", name)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("absent column")
		}
	}
}

func TestFixtureReadErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	if _, err := fixture.Read(path); err == nil {
		t.Fatal("missing file accepted")
	}
	for _, text := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# comment\n"} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("malformed table accepted")
		}
	}
	if err := os.WriteFile(path, []byte("# comment\na\tb\n1\t2\n# ignored\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil || len(table.Rows) != 1 {
		t.Fatal("comment handling", err)
	}
}

func TestFixtureScalars(t *testing.T) {
	for _, field := range []string{"nan", "inf", "-inf", "1.25"} {
		v, ok, err := fixture.Float(field)
		if err != nil || !ok {
			t.Fatal(field, err)
		}
		if (field == "nan" && !math.IsNaN(v)) || (field == "inf" && !math.IsInf(v, 1)) || (field == "-inf" && !math.IsInf(v, -1)) || (field == "1.25" && v != 1.25) {
			t.Fatal(field, v)
		}
	}
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Fatal("missing scalar", err)
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("invalid scalar accepted")
	}
}

func TestFixtureLists(t *testing.T) {
	if got, err := fixture.Floats("-", ","); err != nil || len(got) != 0 {
		t.Fatal("missing list", err)
	}
	if got, err := fixture.Floats("1;2", ";"); err != nil || !reflect.DeepEqual(got, []float64{1, 2}) {
		t.Fatal("list", got, err)
	}
	for _, field := range []string{"bad", "1,-", "1,"} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatal("invalid list accepted", field)
		}
	}
}
