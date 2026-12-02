package hthx

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-ht-hx-rust/go/internal/fixture"
)

// Given the Rust variants, construction preserves their tags and shell counts.
func TestArrangementTypes(t *testing.T) {
	variants := []Arrangement{Counterflow(), ParallelFlow(), ShellTube(2), CrossflowUnmixed(), CrossflowCmaxMixed(), CrossflowCminMixed(), CrossflowBothMixed()}
	seen := make(map[ArrangementKind]bool)
	for i, a := range variants {
		if seen[a.Kind] || int(a.Kind) != i {
			t.Fatalf("variant %d: %+v", i, a)
		}
		seen[a.Kind] = true
	}
	if variants[2] != ShellTube(2) || ShellTube(2) == ShellTube(3) || ShellTube(0).ShellPasses != 0 {
		t.Fatal("shell count not preserved")
	}
}

// Given rating fields, copying and comparing preserve the Rust value semantics.
func TestRatingTypes(t *testing.T) {
	r := Rating[float64]{Duty: 1, THotOut: 2, TColdOut: 3}
	copyOfR := r
	if r != copyOfR || r.Duty+r.THotOut != r.TColdOut {
		t.Fatal(r)
	}
	s := Rating[float32]{Duty: 1, THotOut: 2, TColdOut: 3}
	if s.Duty+s.THotOut != s.TColdOut {
		t.Fatal(s)
	}
}

type named32 float32

func TestArrangementFloatHelpers(t *testing.T) {
	if !is32[float32]() || !is32[named32]() || is32[float64]() || epsilon[float32]() != 0x1p-23 || epsilon[float64]() != 0x1p-52 {
		t.Fatal("precision")
	}
	v := 0.1
	if fromF64[float32](v) != float32(v) || toF64(float32(0.5)) != 0.5 {
		t.Fatal("conversion")
	}
	if sqrt(float64(4)) != 2 || sqrt(float32(9)) != 3 || exp(float32(0)) != 1 || ln(float64(1)) != 0 || expM1(float64(0)) != 0 || ln1p(float64(0)) != 0 {
		t.Fatal("wrappers")
	}
	if math.Signbit(abs(math.Copysign(0, -1))) || abs(float32(-2.5)) != 2.5 {
		t.Fatal("abs")
	}
}

func TestArrangementFloatSelection(t *testing.T) {
	nan := math.NaN()
	if fmin(nan, 2) != 2 || fmax(nan, 2) != 2 || !isNaN(fmin(2, nan)) || !isNaN(fmax(2, nan)) {
		t.Fatal("NaN selection")
	}
	z := math.Copysign(0, -1)
	if !math.Signbit(fmin(0, z)) || !math.Signbit(fmax(0, z)) || fmin(1.0, 2.0) != 1 || fmax(1.0, 2.0) != 2 {
		t.Fatal("comparison selection")
	}
	if isFinite(nan) || isFinite(math.Inf(1)) || !isFinite(float32(0)) {
		t.Fatal("finite")
	}
	if ln1p(float32(0x1p-30)) != 0x1p-30 || expM1(float32(0x1p-30)) != 0x1p-30 {
		t.Fatal("small arguments")
	}
}

func TestArrangementChecks(t *testing.T) {
	checks := []struct {
		name, reason string
		check        func(float64) error
		zero         bool
	}{
		{"ntu", "must be finite and at least 0", checkNtu[float64], true},
		{"cr", "must be finite, at least 0 and at most 1", checkCapacityRatio[float64], true},
		{"effectiveness", "must be finite, at least 0 and at most 1", checkEffectiveness[float64], true},
		{"temperature", "must be finite", func(v float64) error { return checkFinite("temperature", v) }, true},
		{"ua", "must be finite and at least 0", func(v float64) error { return checkNonNegative("ua", v) }, true},
		{"c_hot", "must be finite and greater than 0", func(v float64) error { return checkPositive("c_hot", v) }, false},
	}
	for _, c := range checks {
		if c.check(1) != nil || (c.check(0) == nil) != c.zero {
			t.Fatal(c.name)
		}
		for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			var e *InvalidInputError
			if err := c.check(bad); !errors.As(err, &e) || e.Name != c.name || e.Reason != c.reason {
				t.Fatalf("%s: %v", c.name, err)
			}
		}
	}
	for _, err := range []error{checkNtu(-1.0), checkCapacityRatio(1.0 + epsilon[float64]()), checkEffectiveness(-0.5), checkPositive("c_hot", 0.0), checkShellPasses(0)} {
		if !errors.Is(err, ErrInvalidInput) {
			t.Fatal(err)
		}
	}
	if checkNtu(float32(math.Copysign(0, -1))) != nil || checkShellPasses(1) != nil || checkPositive("c_hot", float32(1e-30)) != nil {
		t.Fatal("valid edge")
	}
	if v, err := value(0.5); err != nil || v != 0.5 {
		t.Fatal(v, err)
	}
	if _, err := value(math.Inf(1)); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	if _, err := value(float32(math.NaN())); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	if !errors.Is(aboveLargest(), ErrNoValue) {
		t.Fatal("largest")
	}
}

// Given generated phase-change rows, Expm1 and NTU checks meet routes O and X.
func TestArrangementFloatReplay(t *testing.T) {
	replayArrangementFloat[float64](t, "values.tsv")
	replayArrangementFloat[float32](t, "values_f32.tsv")
}

func replayArrangementFloat[T Float](t *testing.T, file string) {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	previous := T(-1)
	for _, row := range table.Rows {
		if row[table.Col("function")] != "phase_change_effectiveness" {
			continue
		}
		count++
		scalar := func(name string) float64 {
			v, ok, parseErr := fixture.Float(row[table.Col(name)])
			if parseErr != nil || !ok {
				t.Fatalf("%s: %s: %v", file, name, parseErr)
			}
			return v
		}
		ntu := T(scalar("a1"))
		err = checkNtu(ntu)
		if row[table.Col("error")] != "-" {
			var invalid *InvalidInputError
			if !errors.As(err, &invalid) || invalid.Name != "ntu" {
				t.Fatal("NTU error", err)
			}
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		got := -expM1(-ntu)
		oracle := scalar("o")
		bound := scalar("k") * float64(epsilon[T]()) * scalar("scale")
		if math.Abs(float64(got)-oracle) > bound {
			t.Fatalf("%s NTU %v: %v != %v", file, ntu, got, oracle)
		}
		if x, ok, parseErr := fixture.Float(row[table.Col("x")]); parseErr != nil || (ok && math.Abs(float64(got)-x) > bound+math.Abs(x-oracle)) {
			t.Fatal("route X", parseErr)
		}
		if got < 0 || got > 1 || got < previous {
			t.Fatal("route P", got)
		}
		previous = got
	}
	if count == 0 {
		t.Fatal("empty replay")
	}
	t.Logf("%s: %d phase-change helper rows replayed (O, X, P)", file, count)
}
