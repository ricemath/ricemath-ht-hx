// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx;

import java.util.Arrays;
import java.util.List;
import java.util.Objects;

/**
 * One output of an uncertain call.
 *
 * <p>Reading value, stdDev or gradient of an unavailable output throws {@link HtHxException}.
 *
 * @param value the value (NaN when unavailable)
 * @param stdDev the standard deviation (NaN when unavailable)
 * @param gradient the derivative of this output with respect to each input
 * @param warnings the warnings of the call
 * @param reason the reason that the output is unavailable, or null
 */
public record UncertainResult(
        double value, double stdDev, double[] gradient, List<String> warnings, String reason) {
    /** Copies the mutable parts. */
    public UncertainResult {
        gradient = gradient.clone();
        warnings = List.copyOf(warnings);
    }

    /**
     * Tells if the output has a value.
     *
     * @return false when the output is unavailable
     */
    public boolean isAvailable() {
        return reason == null;
    }

    private void require() {
        if (reason != null) {
            throw new HtHxException(ErrorKind.UNAVAILABLE, reason);
        }
    }

    /**
     * Returns the value.
     *
     * @return the value
     */
    @Override
    public double value() {
        require();
        return value;
    }

    /**
     * Returns the standard deviation.
     *
     * @return the standard deviation
     */
    @Override
    public double stdDev() {
        require();
        return stdDev;
    }

    /**
     * Returns a copy of the gradient.
     *
     * @return the gradient
     */
    @Override
    public double[] gradient() {
        require();
        return gradient.clone();
    }

    @Override
    public String toString() {
        String tail = warnings.isEmpty() ? "" : " " + warnings;
        if (reason != null) {
            return "unavailable (" + reason + ")" + tail;
        }
        return value + " +/- " + stdDev + tail;
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof UncertainResult r
                && Double.compare(value, r.value) == 0
                && Double.compare(stdDev, r.stdDev) == 0
                && Arrays.equals(gradient, r.gradient)
                && warnings.equals(r.warnings)
                && Objects.equals(reason, r.reason);
    }

    @Override
    public int hashCode() {
        return Objects.hash(value, stdDev, Arrays.hashCode(gradient), warnings, reason);
    }
}
