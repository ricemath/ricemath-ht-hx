package hthx

import (
	"errors"
	"math"
	"testing"
)

func TestShellTubeCorrectionFactorReplay(t *testing.T) {
	correctionReplay[float64](t)
	correctionReplay[float32](t)
}

func correctionReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "shell_tube_correction_factor", func(v string, a []T) (T, error) {
		return ShellTubeCorrectionFactor(a[0], a[1], passes(v))
	})
	s := replay(t, "shell_tube_max_p", func(v string, a []T) (T, error) {
		return ShellTubeMaxP(a[0], passes(v))
	})
	require(t, r.Rows == 248 && r.ErrorRows == 32 && s.Rows == 34 && s.ErrorRows == 4, r, s)
}

func TestShellTubeCorrectionFactorProperties(t *testing.T) {
	for _, n := range []uint32{1, 2, 4} {
		for _, r := range []float64{0, 0.5, 1, 2, 4} {
			require(t, must(ShellTubeCorrectionFactor(0.0, r, n)) == 1, n, r)
		}
		for _, p := range []float64{0, 0.2, 0.5, 0.9} {
			require(t, must(ShellTubeCorrectionFactor(p, 0.0, n)) == 1, n, p)
		}
		for _, r := range []float64{0.5, 1, 2} {
			limit := must(ShellTubeMaxP(r, n))
			prev := math.Inf(1)
			for _, frac := range []float64{0.1, 0.4, 0.7, 0.95} {
				got := must(ShellTubeCorrectionFactor(frac*limit, r, n))
				require(t, got > 0 && got < prev, n, r, frac, got)
				prev = got
			}
			_, err := ShellTubeCorrectionFactor(1.001*limit, r, n)
			require(t, errorKey(err) == "NoValue", n, r, err)
		}
	}
	for _, n := range []uint32{1, 2} {
		for _, pr := range [][2]float64{{0.3, 0.5}, {0.2, 2}, {0.4, 1.5}} {
			p, r := pr[0], pr[1]
			a := must(ShellTubeCorrectionFactor(p, r, n))
			b := must(ShellTubeCorrectionFactor(p*r, 1/r, n))
			require(t, near(a, b, 1e-12/eps[float64]()), p, r, a, b)
		}
	}
	at := must(ShellTubeCorrectionFactor(0.4, 1.0, 1))
	below := must(ShellTubeCorrectionFactor(0.4, 1-1e-9, 1))
	above := must(ShellTubeCorrectionFactor(0.4, 1+1e-9, 1))
	require(t, abs(below-at) < 1e-8 && abs(above-at) < 1e-8 && abs(below-above) < 1e-8, below, at, above)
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

func TestCorrectionFactorDispatch(t *testing.T) {
	for _, a := range []Arrangement{Counterflow(), ParallelFlow(), ShellTube(2), CrossflowUnmixed(), CrossflowCmaxMixed(), CrossflowCminMixed()} {
		require(t, must(CorrectionFactor(a, 0.0, 0.5)) == 1, a)
		f := must(CorrectionFactor(a, 0.2, 0.5))
		other := must(CorrectionFactor(a, 0.1, 2.0))
		require(t, f > 0 && f <= 1 && near(f, other, 64), a, f, other)
	}
	_, err := CorrectionFactor(CrossflowBothMixed(), 0.0, 0.0)
	require(t, errorKey(err) == "InvalidInput:arrangement", err)
	require(t, must(CorrectionFactor(Counterflow(), 1.0, 2.0)) == 1, "counterflow limit")
}
