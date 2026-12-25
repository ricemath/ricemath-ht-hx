package hthx

import (
	"errors"
	"math"
	"testing"

	"ricemath.com/ht-hx/internal/fixture"
)

func TestShellTubeCorrectionFactorReplay(t *testing.T) {
	correctionReplay[float64](t)
	correctionReplay[float32](t)
}

func correctionReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "shell_tube_correction_factor", func(v string, a []T) (T, error) { return ShellTubeCorrectionFactor(a[0], a[1], passes(v)) })
	s := replay(t, "shell_tube_max_p", func(v string, a []T) (T, error) { return ShellTubeMaxP(a[0], passes(v)) })
	require(t, r.Rows == 248 && r.ErrorRows == 32 && s.Rows == 34 && s.ErrorRows == 4, r, s)
}

func TestShellTubeCorrectionFactorProperties(t *testing.T) {
	for _, n := range []uint32{1, 2, 4} {
		for _, pr := range [][2]float64{{0, 0}, {0, 0.5}, {0, 1}, {0, 2}, {0, 4}, {0.2, 0}, {0.5, 0}, {0.9, 0}} {
			require(t, must(ShellTubeCorrectionFactor(pr[0], pr[1], n)) == 1, n, pr)
		}
		for _, r := range []float64{0.5, 1, 2} {
			limit := must(ShellTubeMaxP(r, n))
			_, err := ShellTubeCorrectionFactor(1.001*limit, r, n)
			require(t, errorKey(err) == "NoValue", n, r, err)
		}
	}
}

func TestShellTubeCorrectionFactorErrorOrder(t *testing.T) {
	for _, c := range []struct {
		p, r float64
		n    uint32
		name string
	}{
		{math.NaN(), -1, 0, "p"},
		{1.5, 0.5, 1, "p"},
		{-1, 0, 1, "p"},
		{0, math.Inf(1), 0, "r"},
		{0, -1, 0, "r"},
		{0, 0, 0, "shell_passes"},
	} {
		_, err := ShellTubeCorrectionFactor(c.p, c.r, c.n)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == c.name, c, err)
	}
	for _, c := range [][2]float64{{1, 0.5}, {0.5, 2}} {
		_, err := ShellTubeCorrectionFactor(c[0], c[1], 1)
		var noValue *NoValueError
		require(t, errors.As(err, &noValue), c, err)
	}
}

// Given tests/data/both_mixed_f*.tsv, when each row runs, then F agrees within 4096 eps and errors match.
func TestCrossflowBothMixedCorrectionFactorReplay(t *testing.T) {
	bothMixedFReplay[float64](t, "both_mixed_f.tsv")
	bothMixedFReplay[float32](t, "both_mixed_f_f32.tsv")
}

func bothMixedFReplay[T Float](t *testing.T, file string) {
	t.Helper()
	table := must(fixture.Read(repoPath(t, "tests/data/"+file)))
	rows := 0
	for _, r := range table.Rows {
		a, b := T(num(r[table.Col("p")])), T(num(r[table.Col("r")]))
		got, err := CrossflowBothMixedCorrectionFactor(a, b)
		require(t, errorKey(err) == r[table.Col("error")], r, err)
		if err == nil {
			o := num(r[table.Col("o")])
			require(t, math.Abs(float64(got)-o) <= 4096*eps[T]()*o && float64(got) <= 1+4*eps[T](), r, got)
		}
		rows++
	}
	require(t, rows >= 20, rows)
}

func TestCrossflowBothMixedCorrectionFactorErrors(t *testing.T) {
	require(t, must(CrossflowBothMixedCorrectionFactor(0.0, 0.7)) == 1)
	for _, bad := range []float64{-0.1, 1.1, math.NaN(), math.Inf(1)} {
		_, err := CrossflowBothMixedCorrectionFactor(bad, 0.5)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == "p", bad, err)
	}
	_, err := CrossflowBothMixedCorrectionFactor(0.5, -1)
	require(t, errorKey(err) == "InvalidInput:r", err)
	_, err = CrossflowBothMixedCorrectionFactor(0.9, 2)
	require(t, errors.Is(err, ErrNoValue), err)
}
