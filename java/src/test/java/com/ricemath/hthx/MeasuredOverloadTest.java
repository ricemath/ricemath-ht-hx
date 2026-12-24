// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx;

import java.lang.reflect.Method;
import java.lang.reflect.RecordComponent;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** The Measured overloads of Hthx: plain calls, bits of the value, the reference rows, the edge cases. */
public final class MeasuredOverloadTest {
    private MeasuredOverloadTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) {
            throw new AssertionError(message);
        }
    }

    private static boolean close(double got, double want) {
        return Math.abs(got - want) <= 1e-9 * Math.max(Math.abs(want), 1e-300);
    }

    private static Method find(String name, Class<?> real, int reals) {
        for (Method method : Hthx.class.getMethods()) {
            int count = 0;
            for (Class<?> type : method.getParameterTypes()) {
                count += type == real ? 1 : 0;
            }
            if (method.getName().equals(name) && count == reals) {
                return method;
            }
        }
        throw new AssertionError("no method " + name + " with " + reals + " " + real);
    }

    /** Builds the arguments: the exact ones from the variant, then the real ones. */
    private static Object[] arguments(Method method, String variant, double[] x, double std) throws Exception {
        List<Object> list = new ArrayList<>();
        int next = 0;
        for (Class<?> type : method.getParameterTypes()) {
            if (type == Arrangement.class) {
                list.add(variant.equals("shell2") ? Arrangement.SHELL_TUBE
                        : variant.equals("crossflow_unmixed") ? Arrangement.CROSSFLOW_UNMIXED : Arrangement.COUNTERFLOW);
            } else if (type == int.class) {
                list.add(variant.matches("[0-9]+") ? Integer.parseInt(variant) : variant.equals("shell2") ? 2 : 1);
            } else if (type == Measured.class) {
                list.add(new Measured(x[next], std));
                next++;
            } else {
                list.add(x[next++]);
            }
        }
        return list.toArray();
    }

    private static double[] plainValues(Object plain) throws Exception {
        if (plain instanceof Double d) {
            return new double[] {d};
        }
        if (plain instanceof double[] a) {
            return a;
        }
        List<Double> out = new ArrayList<>();
        for (RecordComponent part : plain.getClass().getRecordComponents()) {
            out.add((Double) part.getAccessor().invoke(plain));
        }
        return out.stream().mapToDouble(Double::doubleValue).toArray();
    }

    private static String camel(String snake) {
        StringBuilder text = new StringBuilder();
        boolean up = false;
        for (char c : snake.toCharArray()) {
            if (c == '_') {
                up = true;
            } else {
                text.append(up ? Character.toUpperCase(c) : c);
                up = false;
            }
        }
        return text.toString();
    }

    private static double[] numbers(String text) {
        String[] part = text.split(",");
        double[] out = new double[part.length];
        for (int i = 0; i < part.length; i++) {
            out[i] = Double.parseDouble(part[i]);
        }
        return out;
    }

    public static void main(String[] arguments) throws Exception {
        // Given plain calls with double and float arguments, when they compile, then no overload is ambiguous (no cast).
        double d = Hthx.counterflowEffectiveness(0.5, 0.5);
        float f = Hthx.counterflowEffectiveness(0.5f, 0.5f);
        double series = Hthx.seriesCounterflowEffectiveness(0.3, 0.5, 2);
        float passes = Hthx.shellTubeEffectiveness(0.5f, 0.5f, 2);
        double[] at = Hthx.counterflowTemperaturesAt(100.0, 20.0, 2.0, 3.0, 4.0, 0.4);
        Rating rating = Hthx.rate(Arrangement.COUNTERFLOW, 1, 100.0, 20.0, 2.0, 3.0, 4.0);
        check(d > 0 && f > 0 && series > 0 && passes > 0 && at.length == 2 && rating.duty() > 0, "plain calls");
        // Given the same nominal inputs, when the overload runs, then the value has the bits of the plain result.
        UncertainResult m = Hthx.counterflowEffectiveness(Measured.exact(0.5), Measured.exact(0.5));
        check(Double.doubleToRawLongBits(m.value()) == Double.doubleToRawLongBits(d), "bits");

        // Given the reference rows, when the overloads run, then value (plain bits), stdDev and gradient agree.
        int rows = 0;
        for (String line : Files.readAllLines(Path.of(System.getProperty("hx.reference")))) {
            if (line.isEmpty()) {
                continue;
            }
            String[] field = line.split("\t");
            String key = field[0];
            String variant = "-";
            String output = "-";
            double[] x;
            double[] want;
            if (key.startsWith("p3:")) {
                String[] part = key.substring(3).split(":");
                key = part[0];
                variant = part[1];
                output = part[2];
                x = numbers(field[1]);
                want = numbers(String.join(",", java.util.Arrays.copyOfRange(field, 2, field.length)));
            } else if (key.equals("phase_change_ntu")) {
                x = new double[] {Double.parseDouble(field[1])};
                want = new double[] {Double.parseDouble(field[3])};
            } else {
                x = new double[] {Double.parseDouble(field[1]), Double.parseDouble(field[2])};
                want = new double[] {Double.parseDouble(field[3]), Double.parseDouble(field[4])};
            }
            String name = camel(key);
            Method over = find(name, Measured.class, x.length);
            Method plain = find(name, double.class, x.length);
            Object result = over.invoke(null, arguments(over, variant, x, 0.0));
            double[] plainOut = plainValues(plain.invoke(null, arguments(plain, variant, x, 0.0)));
            int index = switch (output) {
                case "-", "duty", "hot" -> 0;
                case "t_hot_out", "cold" -> 1;
                case "t_cold_out" -> 2;
                default -> throw new AssertionError(output);
            };
            UncertainResult one = result instanceof List<?> list ? (UncertainResult) list.get(index) : (UncertainResult) result;
            check(Double.doubleToRawLongBits(one.value()) == Double.doubleToRawLongBits(plainOut[index]), "bits of " + line);
            check(one.stdDev() == 0.0, "exact inputs " + line);
            double[] g = one.gradient();
            check(g.length == want.length, "gradient length of " + line);
            for (int i = 0; i < g.length; i++) {
                check(close(g[i], want[i]), "gradient " + i + " of " + line + ": " + g[i]);
            }
            // With a std_dev of 1 % of each input, stdDev is the root of the sum of (g u)^2.
            double sum = 0;
            for (int i = 0; i < g.length; i++) {
                sum += g[i] * g[i] * 0.01 * 0.01;
            }
            Object noisy = over.invoke(null, arguments(over, variant, x, 0.01));
            UncertainResult two = noisy instanceof List<?> list ? (UncertainResult) list.get(index) : (UncertainResult) noisy;
            check(two.warnings().stream().allMatch(w -> w.startsWith("near_limit")) && two.isAvailable(), "warnings of " + line);
            check(close(two.stdDev(), Math.sqrt(sum)), "stdDev of " + line + ": " + two.stdDev() + " vs " + Math.sqrt(sum));
            rows++;
        }
        check(rows > 100, "rows " + rows);

        // Given a point where the C function gives an error, then the exception names the reason and the input.
        try {
            Hthx.counterflowEffectiveness(new Measured(-1.0, 0.1), new Measured(0.5, 0.0));
            check(false, "no error");
        } catch (HtHxException error) {
            check(error.kind() == ErrorKind.INVALID_INPUT && error.getMessage().contains("ntu"), "error " + error);
        }
        try {
            Hthx.shellTubeEffectiveness(new Measured(0.5, 0.0), new Measured(0.5, 0.0), 0);
            check(false, "no error for zero passes");
        } catch (HtHxException error) {
            check(!error.getMessage().isEmpty(), "message");
        }

        // Given a point near a corner or an input limit, then the result is complete with near_limit naming the input.
        UncertainResult corner = Hthx.counterflowEffectiveness(new Measured(2.0, 0.01), new Measured(0.995, 0.01));
        check(corner.isAvailable() && corner.warnings().size() == 1 && corner.warnings().get(0).contains("near_limit")
                && corner.warnings().get(0).contains("cr"), "corner " + corner);
        UncertainResult lmtd = Hthx.logMeanTemperatureDifference(new Measured(40.0, 0.1), new Measured(40.0, 0.1));
        check(lmtd.isAvailable() && lmtd.warnings().get(0).contains("near_limit"), "lmtd seam " + lmtd);
        UncertainResult edge = Hthx.counterflowEffectiveness(new Measured(0.01, 0.01), new Measured(0.5, 0.01));
        check(edge.isAvailable() && edge.warnings().get(0).contains("ntu"), "limit " + edge);

        // Given a JUMP on one output of a method with several outputs, then that output is unavailable and the others are normal.
        // The NTU of the peak has no finite derivative at a very small cr; the effectiveness does.
        List<UncertainResult> peak = Hthx.crossflowBothMixedPeak(new Measured(1e-160, 1e-162));
        check(!peak.get(0).isAvailable() && peak.get(0).reason() != null && !peak.get(0).reason().isEmpty(), "ntu output " + peak.get(0));
        try {
            peak.get(0).value();
            check(false, "read an unavailable output");
        } catch (HtHxException error) {
            check(error.kind() == ErrorKind.UNAVAILABLE && error.getMessage().contains(peak.get(0).reason()), "reason " + error);
        }
        check(peak.get(1).isAvailable() && peak.get(1).value() > 0.99 && peak.get(1).stdDev() >= 0.0, "effectiveness output " + peak.get(1));
        System.out.println("MeasuredOverloadTest ok, rows " + rows);
    }
}
