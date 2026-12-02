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

func must[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}
func num(s string) float64 { return must(strconv.ParseFloat(s, 64)) }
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
	n, err := strconv.ParseUint(v, 10, 32)
	if err != nil {
		panic(err)
	}
	return uint32(n)
}

func lookup[T any](m map[string]T, key string) T {
	v, ok := m[key]
	if !ok {
		panic("unknown fixture key: " + key)
	}
	return v
}

func arrangement(v string) Arrangement {
	tag, _, _ := strings.Cut(v, "/")
	if n, ok := strings.CutPrefix(tag, "shell_tube_"); ok {
		return ShellTube(passes(n))
	}
	return lookup(map[string]Arrangement{"counterflow": Counterflow(), "parallel_flow": ParallelFlow(), "crossflow_unmixed": CrossflowUnmixed(), "crossflow_cmax_mixed": CrossflowCmaxMixed(), "crossflow_cmin_mixed": CrossflowCminMixed(), "crossflow_both_mixed": CrossflowBothMixed()}, tag)
}

func field[T Float](v string, r Rating[T]) T {
	_, key, _ := strings.Cut(v, "/")
	return lookup(map[string]T{"duty": r.Duty, "t_hot_out": r.THotOut, "t_cold_out": r.TColdOut}, key)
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
	table := must(fixture.Read(file))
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
		record(failures, ok, fmt.Sprintf("%s: expected %s, got %v, %v", at, want, got, e))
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
	record(failures, within(math.Abs(y-o), bound), at+fmt.Sprintf(": route O: got %g oracle %g bound %g", y, o, bound))
	if x, ok := opt(get("x")); ok {
		report.XRows++
		record(failures, within(math.Abs(y-x), bound+math.Abs(x-o)), at+": route X")
	}
	if get("mono") == "up" {
		key := [2]string{get("variant"), get("a2")}
		if p, ok := last[key]; ok {
			report.MonoSteps++
			record(failures, within(p[0]-y, 2*math.Max(bound, p[1])), at+": route P: not rising")
		}
		last[key] = [2]float64{y, bound}
	}
}

// A recording sink proves failure aggregation without failing the enclosing test.
type replayCapture struct {
	*testing.T
	messages []string
}

func (s *replayCapture) Errorf(f string, a ...any) {
	s.messages = append(s.messages, fmt.Sprintf(f, a...))
}

func TestReplayRejectsWrongValues(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		s := &replayCapture{T: t}
		replay2(s, "crossflow_cmax_mixed_effectiveness", func(n, c float64) (float64, error) {
			v, e := CrossflowCmaxMixedEffectiveness(n, c)
			return v * factor, e
		})
		require(t, len(s.messages) == 1 && strings.HasPrefix(s.messages[0], "failed rows"), s.messages)
	}
	s := &replayCapture{T: t}
	replay2(s, "missing_function", CrossflowCmaxMixedEffectiveness[float64])
	require(t, len(s.messages) == 1, s.messages)
}

// require reports property failures at the caller while keeping shared tests compact.
func require(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}

func record(failures *[]string, ok bool, message string) {
	if !ok {
		*failures = append(*failures, message)
	}
}

func TestReplayHelpers(t *testing.T) {
	require(t, arrangement("shell_tube_4/duty") == ShellTube(4) && arrangement("counterflow") == Counterflow(), "arrangement")
	require(t, field("counterflow/duty", Rating[float64]{Duty: 1}) == 1, "rating field")
	require(t, !within(math.NaN(), 1) && within(0, 0), "bounds")
}
