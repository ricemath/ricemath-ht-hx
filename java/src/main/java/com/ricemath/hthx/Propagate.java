// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx;

import java.lang.System.Logger;
import java.util.ArrayList;
import java.util.List;

/** The lower-level core: calls the C functions that end in _propagate. */
public final class Propagate {
    private static final Logger LOG = System.getLogger("com.ricemath.hthx.Propagate");

    private Propagate() {}

    /**
     * Propagates uncertainty through one C function.
     *
     * @param function the C function name, for example rm_hx_counterflow_ntu_propagate
     * @param lead the leading arguments that are not real (Integer), in plain order
     * @param trail the arguments that follow the matrix and are not real (Integer), or empty
     * @param names the input names for warnings, or null for "input N"
     * @param value the values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null for the identity
     * @param outputs the count of outputs
     * @return one result for each output
     */
    public static List<UncertainResult> run(
            String function,
            Object[] lead,
            Object[] trail,
            String[] names,
            double[] value,
            double[] stdDev,
            double[][] corr,
            int outputs) {
        int n = value.length;
        if (stdDev.length != n) {
            throw bad("std_dev", "length differs from the values", n, stdDev.length);
        }
        double[] flat = null;
        if (corr != null) {
            if (corr.length != n) {
                throw bad("corr", "the matrix needs one row for each input", n, corr.length);
            }
            flat = new double[n * n];
            for (int i = 0; i < n; i++) {
                if (corr[i].length != n) {
                    throw bad("corr", "the matrix is not square", n, corr[i].length);
                }
                System.arraycopy(corr[i], 0, flat, i * n, n);
            }
        }
        Native.Raw raw = Native.propagate(function, lead, trail, value, stdDev, flat, outputs);
        List<UncertainResult> results = new ArrayList<>();
        for (int o = 0; o < outputs; o++) {
            int note = raw.notes()[o];
            int kind = note & 255;
            int position = (note >> 8) - 1;
            List<String> warnings = new ArrayList<>();
            String reason = null;
            if (kind == 1) {
                String who = "";
                if (position >= 0) {
                    who = names != null && position < names.length ? names[position] : "input " + position;
                }
                String text = "near_limit: " + (who.isEmpty() ? "an output" : "input " + who) + " is within 2 std_dev of a limit or seam";
                warnings.add(text);
                LOG.log(Logger.Level.WARNING, warnings.get(0));
            } else if (kind == 2) {
                reason = raw.noteText()[o];
            }
            double[] grad = new double[n];
            System.arraycopy(raw.gradient(), o * n, grad, 0, n);
            results.add(new UncertainResult(raw.values()[o], raw.stdDevs()[o], grad, warnings, reason));
        }
        return results;
    }

    private static HtHxException bad(String field, String reason, long expected, long found) {
        return new HtHxException(
                ErrorKind.INVALID_INPUT,
                -1,
                field,
                reason,
                new long[] {expected, found, -1},
                new double[] {Double.NaN, Double.NaN});
    }

    /**
     * Returns the variance, the sum over i and j of g[i] g[j] u[i] u[j] r[i][j].
     *
     * @param gradient the gradient
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null for the identity
     * @return the variance
     */
    public static double variance(double[] gradient, double[] stdDev, double[][] corr) {
        double sum = 0.0;
        for (int i = 0; i < gradient.length; i++) {
            for (int j = 0; j < gradient.length; j++) {
                double r = corr == null ? (i == j ? 1.0 : 0.0) : corr[i][j];
                sum += gradient[i] * gradient[j] * stdDev[i] * stdDev[j] * r;
            }
        }
        return sum;
    }
}
