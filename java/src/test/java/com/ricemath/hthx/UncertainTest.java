// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;

/** Measured, the result record and Propagate. */
public final class UncertainTest {
    private static final String NTU = "rm_hx_counterflow_effectiveness_propagate";

    private UncertainTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) {
            throw new AssertionError(message);
        }
    }

    private static UncertainResult one(double[] v, double[] s, double[][] corr) {
        return Propagate.run(NTU, new Object[0], new Object[0], new String[] {"ntu", "cr"}, v, s, corr, 1).get(0);
    }

    public static void main(String[] arguments) {
        // Given a std_dev that is negative, infinite or NaN, when a Measured is built, then the message names std_dev.
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                check(false, "accepted " + bad);
            } catch (HtHxException error) {
                check(error.getMessage().contains("std_dev"), "message " + error.getMessage());
                check(error.kind() == ErrorKind.INVALID_INPUT, "kind");
            }
        }
        // Given Measured.exact(x), when read, then stdDev is 0 and the value has the bits of x.
        double x = 0.1 + 0.2;
        Measured exact = Measured.exact(x);
        check(exact.stdDev() == 0.0 && Double.doubleToRawLongBits(exact.value()) == Double.doubleToRawLongBits(x), "exact");

        // Given values, deviations and a matrix, when Propagate runs, then the variance is the double sum.
        double[] v = {1.0, 0.5};
        double[] s = {0.1, 0.05};
        double[][] identity = {{1, 0}, {0, 1}};
        double[][] corr = {{1, 0.3}, {0.3, 1}};
        UncertainResult plain = one(v, s, null);
        UncertainResult withIdentity = one(v, s, identity);
        check(plain.stdDev() == withIdentity.stdDev(), "identity differs from no matrix");
        double expect = Math.sqrt(Propagate.variance(plain.gradient(), s, null));
        check(Math.abs(plain.stdDev() - expect) <= 1e-12 * expect, "independent std_dev");
        UncertainResult correlated = one(v, s, corr);
        double g0 = correlated.gradient()[0];
        double g1 = correlated.gradient()[1];
        double var = g0 * g0 * s[0] * s[0] + g1 * g1 * s[1] * s[1] + 2 * g0 * g1 * s[0] * s[1] * 0.3;
        check(Math.abs(correlated.stdDev() - Math.sqrt(var)) <= 1e-12 * Math.sqrt(var), "correlated std_dev");
        check(correlated.warnings().isEmpty() && correlated.isAvailable(), "no warning expected");

        // Given all inputs exact, when Propagate runs, then every std_dev is 0.
        check(one(v, new double[] {0, 0}, null).stdDev() == 0.0, "exact inputs");

        // Given a nominal +/- 2 std_dev outside the range, then the full result, one warning and one log record.
        List<LogRecord> records = new ArrayList<>();
        Handler handler = new Handler() {
            @Override public void publish(LogRecord record) { records.add(record); }
            @Override public void flush() { }
            @Override public void close() { }
        };
        java.util.logging.Logger jul = java.util.logging.Logger.getLogger("com.ricemath.hthx.Propagate");
        jul.addHandler(handler);
        UncertainResult near = one(new double[] {0.05, 0.5}, new double[] {0.1, 0.0}, null);
        jul.removeHandler(handler);
        check(near.isAvailable() && near.stdDev() > 0.0, "near_limit result");
        check(near.warnings().size() == 1 && near.warnings().get(0).contains("near_limit")
                && near.warnings().get(0).contains("ntu"), "warning " + near.warnings());
        check(near.toString().contains("near_limit"), "toString " + near);
        check(records.size() == 1 && records.get(0).getLevel() == Level.WARNING, "log records " + records.size());

        // Given a nominal value outside the range, then the error is the one of the plain call.
        try {
            one(new double[] {-1.0, 0.5}, s, null);
            check(false, "no error");
        } catch (HtHxException error) {
            check(error.kind() == ErrorKind.INVALID_INPUT && error.field().equals("ntu"), "error " + error);
        }

        // Given a seam that is a corner (r = 1), then the result is complete with the near_limit warning.
        UncertainResult seam = Propagate.run("rm_hx_counterflow_lmtd_propagate", new Object[0], new Object[0], new String[] {"t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"},
                new double[] {100, 60, 20, 60}, new double[] {0.1, 0.1, 0.1, 0.1}, null, 1).get(0);
        check(seam.isAvailable() && seam.warnings().size() == 1, "seam " + seam);

        // Given an unavailable output, then reading it throws the binding exception with the reason.
        UncertainResult gone = new UncertainResult(Double.NaN, Double.NaN, new double[2], List.of(), "jump at r");
        check(!gone.isAvailable(), "available");
        try {
            gone.value();
            check(false, "read an unavailable value");
        } catch (HtHxException error) {
            check(error.kind() == ErrorKind.UNAVAILABLE && error.getMessage().contains("jump at r"), "reason");
        }
        System.out.println("UncertainTest ok");
    }
}
