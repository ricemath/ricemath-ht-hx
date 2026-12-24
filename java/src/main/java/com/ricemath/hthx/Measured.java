// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx;

/**
 * A number with a standard deviation.
 *
 * @param value the value
 * @param stdDev the standard deviation: finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Checks the standard deviation. */
    public Measured {
        if (Double.isNaN(stdDev) || Double.isInfinite(stdDev) || stdDev < 0.0) {
            throw new HtHxException(
                    ErrorKind.INVALID_INPUT,
                    -1,
                    "std_dev",
                    "std_dev must be finite and not negative",
                    new long[] {-1, -1, -1},
                    new double[] {Double.NaN, Double.NaN});
        }
    }

    /**
     * Makes a number with no uncertainty.
     *
     * @param x the value
     * @return the number with a standard deviation of 0
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
