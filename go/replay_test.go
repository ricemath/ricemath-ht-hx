package hthx

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-ht-hx-rust/go/internal/fixture"
)

func num(s string) float64 {
	v, e := strconv.ParseFloat(s, 64)
	if e != nil {
		panic(e)
	}
	return v
}

func opt(s string) (float64, bool) {
	if s == "-" {
		return 0, false
	}
	return num(s), true
}
func within(e, b float64) bool { return e <= b }
func eps[T Float]() float64    { return float64(epsilon[T]()) }
func near[T Float](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Abs(float64(b)))
}

func finish(t replaySink, file string, failures []string) {
	t.Helper()
	if len(failures) > 0 {
		t.Errorf("failed rows: %s: %d\n%s", file, len(failures), strings.Join(failures, "\n"))
	}
}

func passes(v string) uint32 {
	n, e := strconv.ParseUint(v, 10, 32)
	if e != nil {
		panic(e)
	}
	return uint32(n)
}

func arrangement(v string) Arrangement {
	tag := strings.Split(v, "/")[0]
	if n, ok := strings.CutPrefix(tag, "shell_tube_"); ok {
		return ShellTube(passes(n))
	}
	m := map[string]Arrangement{"counterflow": Counterflow(), "parallel_flow": ParallelFlow(), "crossflow_unmixed": CrossflowUnmixed(), "crossflow_cmax_mixed": CrossflowCmaxMixed(), "crossflow_cmin_mixed": CrossflowCminMixed(), "crossflow_both_mixed": CrossflowBothMixed()}
	a, ok := m[tag]
	if !ok {
		panic("not an arrangement: " + tag)
	}
	return a
}

func field[T Float](v string, r Rating[T]) T {
	_, s, _ := strings.Cut(v, "/")
	switch s {
	case "duty":
		return r.Duty
	case "t_hot_out":
		return r.THotOut
	case "t_cold_out":
		return r.TColdOut
	}
	panic("not a rating field: " + v)
}

func args[T Float](table *fixture.Table, r []string) []T {
	var a []T
	for _, c := range []string{"a1", "a2", "a3", "a4", "a5"} {
		if v, ok := opt(r[table.Col(c)]); ok {
			a = append(a, T(v))
		}
	}
	return a
}

type (
	replayReport struct {
		Rows, ErrorRows, XRows, MonoSteps int
		Worst                             float64
	}
	replaySink interface {
		Helper()
		Errorf(string, ...any)
		Logf(string, ...any)
	}
)

func replay[T Float](t replaySink, name string, f func(string, []T) (T, error)) replayReport {
	file := "values.tsv"
	if is32[T]() {
		file = "values_f32.tsv"
	}
	return replayFile(t, "../tests/fixtures/"+file, name, f)
}

func replay2[T Float](t replaySink, name string, f func(T, T) (T, error)) replayReport {
	return replay(t, name, func(_ string, a []T) (T, error) { return f(a[0], a[1]) })
}

// replayFile applies Rust's O, X and P bounds without rounding the oracle to T.
func replayFile[T Float](t replaySink, file, name string, f func(string, []T) (T, error)) replayReport {
	t.Helper()
	table, err := fixture.Read(file)
	if err != nil {
		panic(err)
	}
	report := replayReport{}
	failures := []string{}
	last := map[[2]string][2]float64{}
	for _, r := range table.Rows {
		get := func(c string) string { return r[table.Col(c)] }
		if get("function") != name {
			continue
		}
		report.Rows++
		a := args[T](table, r)
		at := fmt.Sprintf("%s %s variant=%s args=%v", file, name, get("variant"), a)
		got, e := f(get("variant"), a)
		checkReplayRow(get, at, got, e, &report, &failures, last)
	}
	if report.Rows == 0 {
		failures = append(failures, "no rows of "+name)
	}
	finish(t, file, failures)
	t.Logf("%s %s: %+v", file, name, report)
	return report
}

// checkReplayRow checks error kind/name, then O, X, and monotonic P bounds.
func checkReplayRow[T Float](get func(string) string, at string, got T, e error, report *replayReport, failures *[]string, last map[[2]string][2]float64) {
	if want := get("error"); want != "-" {
		report.ErrorRows++
		ok := errors.Is(e, ErrNoValue)
		if n, has := strings.CutPrefix(want, "InvalidInput:"); has {
			var invalid *InvalidInputError
			ok = errors.As(e, &invalid) && invalid.Name == n
		}
		if !ok {
			*failures = append(*failures, fmt.Sprintf("%s: expected %s, got %v, %v", at, want, got, e))
		}
		return
	}
	if e != nil {
		*failures = append(*failures, fmt.Sprintf("%s: unexpected error %v", at, e))
		return
	}
	o := num(get("o"))
	y := float64(got)
	unit := eps[T]() * num(get("scale"))
	bound := num(get("k")) * unit
	if unit > 0 {
		report.Worst = math.Max(report.Worst, math.Abs(y-o)/unit)
	}
	if !within(math.Abs(y-o), bound) {
		*failures = append(*failures, fmt.Sprintf("%s: route O: got %g oracle %g bound %g", at, y, o, bound))
	}
	if x, ok := opt(get("x")); ok {
		report.XRows++
		if !within(math.Abs(y-x), bound+math.Abs(x-o)) {
			*failures = append(*failures, at+": route X")
		}
	}
	if get("mono") == "up" {
		key := [2]string{get("variant"), get("a2")}
		if p, ok := last[key]; ok {
			report.MonoSteps++
			if !within(p[0]-y, 2*math.Max(bound, p[1])) {
				*failures = append(*failures, at+": route P: not rising")
			}
		}
		last[key] = [2]float64{y, bound}
	}
}

// A recording sink proves failure aggregation without failing the enclosing test.
type replayCapture struct{ messages []string }

func (*replayCapture) Helper() {}
func (s *replayCapture) Errorf(f string, a ...any) {
	s.messages = append(s.messages, fmt.Sprintf(f, a...))
}
func (*replayCapture) Logf(string, ...any) {}
func TestReplayRejectsWrongValues(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		s := &replayCapture{}
		replay2(s, "crossflow_cmax_mixed_effectiveness", func(n, c float64) (float64, error) {
			v, e := CrossflowCmaxMixedEffectiveness(n, c)
			return v * factor, e
		})
		if len(s.messages) != 1 || !strings.HasPrefix(s.messages[0], "failed rows") {
			t.Fatal(s.messages)
		}
	}
	s := &replayCapture{}
	replay2(s, "missing_function", CrossflowCmaxMixedEffectiveness[float64])
	if len(s.messages) != 1 {
		t.Fatal(s.messages)
	}
}

func TestReplayHelpers(t *testing.T) {
	if within(math.NaN(), 1) || within(1, 0) || !within(0, 0) {
		t.Fatal("NaN or zero-scale bound")
	}
	if !math.IsNaN(num("nan")) || !math.IsInf(num("inf"), 1) || !math.IsInf(num("-inf"), -1) {
		t.Fatal("special values")
	}
	for _, tag := range []string{"counterflow", "parallel_flow", "crossflow_unmixed", "crossflow_cmax_mixed", "crossflow_cmin_mixed", "crossflow_both_mixed"} {
		if arrangement(tag+"/duty") != arrangement(tag) {
			t.Fatal(tag)
		}
	}
	if arrangement("shell_tube_4/duty") != ShellTube(4) {
		t.Fatal("shell pass count")
	}
	rating := Rating[float64]{Duty: 1, THotOut: 2, TColdOut: 3}
	for i, name := range []string{"duty", "t_hot_out", "t_cold_out"} {
		if field("counterflow/"+name, rating) != float64(i+1) {
			t.Fatal(name)
		}
	}
}
