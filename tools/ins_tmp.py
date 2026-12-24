p = 'go/README.md'
s = open(p).read()
sec = '''### `CrossflowBothMixedPeakU`

**In plain words:** Same as `crossflow_both_mixed_peak`, and it also gives the uncertainty of the result.

- **Call:** `func CrossflowBothMixedPeakU[T Float](cr Measured[T]) ([2]Result[T], error)`.
- **Inputs:** One `Measured` (value and standard deviation) for `cr`.
- **Result:** One `Result` for the NTU and one for the effectiveness at the peak. An output with no finite derivative has an `ErrUnavailable` error in its `Err` and the other output stays normal.
- **Errors:** A standard deviation that is negative, infinite or NaN (`ErrBadStdDev`), or the error of the plain call.
- **Method:** Propagates the exact derivatives with the input standard deviation.

### `CrossflowBothMixedPeakPropagate`

**In plain words:** Same as `crossflow_both_mixed_peak_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

- **Call:** `func CrossflowBothMixedPeakPropagate[T Float](values, stdDevs []T, corr [][]T) ([2]Result[T], error)`.
- **Inputs:** Slices of value and standard deviation, and a correlation matrix (`nil` is the identity).
- **Result:** The two results of `CrossflowBothMixedPeakU` and the gradient of each.
- **Errors:** A bad standard deviation or correlation matrix (`ErrBadStdDev`, `ErrBadCorrelation`), or the error of the plain call.
- **Method:** Propagates the exact derivatives with the correlation matrix; the NTU uses the implicit derivative of the root search.

'''
k = s.index('### `SeriesCounterflowEffectiveness`')
s = s[:k] + sec + s[k:]
idx = '- [`CrossflowBothMixedPeak`](#crossflowbothmixedpeak)\n'
s = s.replace(idx, idx + '- [`CrossflowBothMixedPeakU`](#crossflowbothmixedpeaku)\n- [`CrossflowBothMixedPeakPropagate`](#crossflowbothmixedpeakpropagate)\n', 1)
open(p, 'w').write(s)
