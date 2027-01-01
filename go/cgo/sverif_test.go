//go:build cgo && ricemath_capi

package hthxcgo

import (
	"bufio"
	"bytes"
	"encoding/json"
	"errors"
	"io/fs"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strconv"
	"strings"
	"testing"

	hthx "ricemath.com/ht-hx"
)

type sverifRow struct {
	Args   []float64   `json:"args"`
	O      []float64   `json:"o"`
	O32    []float64   `json:"o32"`
	Bounds [][]float64 `json:"bounds"`
}
type sverifGroup struct {
	Name string      `json:"name"`
	Rows []sverifRow `json:"rows"`
}

// Reflection here adapts public argument and result shapes; it computes no expected value.
func sverifCall(fn any, raw []float64) ([]float64, error) {
	f := reflect.ValueOf(fn)
	in := make([]reflect.Value, f.Type().NumIn())
	at := 0
	for i := range in {
		typ := f.Type().In(i)
		if typ == reflect.TypeFor[hthx.Arrangement]() {
			a := []hthx.Arrangement{hthx.Counterflow(), hthx.ParallelFlow(), hthx.ShellTube(uint32(raw[at+1])), hthx.CrossflowUnmixed(), hthx.CrossflowCmaxMixed(), hthx.CrossflowCminMixed(), hthx.CrossflowBothMixed()}[int(raw[at])]
			in[i] = reflect.ValueOf(a)
			at += 2
		} else {
			in[i] = reflect.ValueOf(raw[at]).Convert(typ)
			at++
		}
	}
	out := f.Call(in)
	if !out[1].IsNil() {
		err, ok := out[1].Interface().(error)
		if !ok {
			panic("result is not an error")
		}
		return nil, err
	}
	v := out[0]
	if v.Kind() != reflect.Struct && v.Kind() != reflect.Array && v.Kind() != reflect.Slice {
		return []float64{v.Float()}, nil
	}
	result := make([]float64, 0)
	if v.Kind() == reflect.Struct {
		for i := 0; i < v.NumField(); i++ {
			result = append(result, v.Field(i).Float())
		}
	} else {
		for i := 0; i < v.Len(); i++ {
			result = append(result, v.Index(i).Float())
		}
	}
	return result, nil
}

func sverifGroups(t *testing.T) []sverifGroup {
	t.Helper()
	data, err := os.ReadFile("../../tests/sverif/generated/binding_points.jsonl")
	if err != nil {
		t.Fatal(err)
	}
	lines := strings.Split(strings.TrimSpace(string(data)), "\n")
	groups := make([]sverifGroup, 0, len(lines)-1)
	for _, line := range lines[1:] {
		var group sverifGroup
		if err := json.Unmarshal([]byte(line), &group); err != nil {
			t.Fatal(err)
		}
		groups = append(groups, group)
	}
	if len(groups) != 37 {
		t.Fatalf("got %d functions", len(groups))
	}
	return groups
}

// Given 100 independent points per function, both implementations meet the oracle bound.
func TestSverifFreshPoints(t *testing.T) {
	funcs64, funcs32 := sverifFunctions[float64](), sverifFunctions[float32]()
	for _, group := range sverifGroups(t) {
		if len(group.Rows) != 100 {
			t.Fatalf("%s: %d points", group.Name, len(group.Rows))
		}
		for index, row := range group.Rows {
			for precision := 0; precision < 2; precision++ {
				pure, native := funcs64[group.Name][0], funcs64[group.Name][1]
				want := row.O
				if precision == 1 {
					pure, native, want = funcs32[group.Name][0], funcs32[group.Name][2], row.O32
				}
				for _, fn := range []any{pure, native} {
					got, err := sverifCall(fn, row.Args)
					if err != nil || len(got) != len(want) {
						t.Fatalf("%s:%d precision %d: %v %v", group.Name, index, precision, got, err)
					}
					for i, y := range got {
						if !(math.Abs(y-want[i]) <= row.Bounds[precision][i]) {
							t.Fatalf("%s:%d precision %d: got %.17g want %.17g bound %g", group.Name, index, precision, y, want[i], row.Bounds[precision][i])
						}
					}
				}
			}
		}
	}
}

// Given the C transport records, cgo returns exactly the same bits and error detail.
func TestSverifCrossSurface(t *testing.T) {
	path := os.Getenv("RICEMATH_SVERIF_CALLS")
	if path == "" {
		TestSverifFreshPoints(t)
		return
	}
	data, err := fs.ReadFile(os.DirFS(filepath.Dir(path)), filepath.Base(path))
	if err != nil {
		t.Fatal(err)
	}
	groups, funcs := sverifGroups(t), sverifFunctions[float64]()
	scan := bufio.NewScanner(bytes.NewReader(data))
	count := 0
	for scan.Scan() {
		line := scan.Text()
		if strings.HasPrefix(line, "END ") {
			end, err := strconv.Atoi(strings.TrimPrefix(line, "END "))
			if err != nil || end != count {
				t.Fatal("wrong END", line, count)
			}
			continue
		}
		cells := strings.Split(line, "\t")
		if len(cells) != 8 {
			t.Fatal("bad record")
		}
		sverifRecord(t, cells, groups, funcs)
		count++
	}
	if err := scan.Err(); err != nil {
		t.Fatal(err)
	}
	if count != 7500 {
		t.Fatal("wrong call count", count)
	}
}

func sverifRecord(t *testing.T, cells []string, groups []sverifGroup, funcs map[string][3]any) {
	t.Helper()
	index, err := strconv.Atoi(cells[2])
	if err != nil {
		t.Fatal(err)
	}
	args := make([]float64, 0, strings.Count(cells[4], ",")+1)
	for _, hex := range strings.Split(cells[4], ",") {
		b, err := strconv.ParseUint(hex, 16, 64)
		if err != nil {
			t.Fatal(err)
		}
		args = append(args, math.Float64frombits(b))
	}
	precision := 1
	if cells[1] == "f32" {
		precision = 2
	}
	got, err := sverifCall(funcs[groups[index].Name][precision], args)
	status, field := 0, "-"
	var invalid *hthx.InvalidInputError
	var noValue *hthx.NoValueError
	if errors.As(err, &invalid) {
		status, field = 1, invalid.Name
	} else if errors.As(err, &noValue) {
		status = 2
	} else if err != nil {
		t.Fatal(err)
	}
	wantStatus, err := strconv.Atoi(cells[6])
	if err != nil {
		t.Fatal(err)
	}
	if status != wantStatus%256 || field != cells[7] {
		t.Fatal(cells[3], status, field, cells[6:])
	}
	if status == 0 {
		bits := make([]string, 0, len(got))
		for _, value := range got {
			bits = append(bits, strconv.FormatUint(math.Float64bits(value), 16))
		}
		want := make([]string, 0, strings.Count(cells[5], ",")+1)
		for _, value := range strings.Split(cells[5], ",") {
			want = append(want, strings.TrimLeft(value, "0"))
		}
		if strings.Join(bits, ",") != strings.Join(want, ",") {
			t.Fatal(cells[3], bits, want)
		}
	}
}
