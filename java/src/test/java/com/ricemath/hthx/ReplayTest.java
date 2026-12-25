// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.RecordComponent;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/** Given the results of the repository fixtures, when each call is repeated, then every bit agrees. */
public final class ReplayTest {
    private static final String[] NAMES = {
        "crossflow_cmax_mixed_effectiveness", "crossflow_cmin_mixed_effectiveness",
        "crossflow_both_mixed_effectiveness", "crossflow_cmax_mixed_ntu", "crossflow_cmin_mixed_ntu",
        "crossflow_both_mixed_peak", "crossflow_both_mixed_ntu", "crossflow_unmixed_effectiveness",
        "crossflow_unmixed_effectiveness_approx", "crossflow_unmixed_ntu", "counterflow_ntu",
        "parallel_flow_ntu", "phase_change_ntu", "shell_tube_correction_factor", "shell_tube_max_p",
        "correction_factor", "log_mean_temperature_difference", "counterflow_lmtd",
        "parallel_flow_lmtd", "p_and_r", "mean_temperature_difference", "ua_from_temperatures",
        "shell_tube_effectiveness", "shell_tube_ntu", "series_counterflow_effectiveness",
        "series_counterflow_unit_effectiveness", "series_parallel_effectiveness",
        "series_parallel_unit_effectiveness", "counterflow_effectiveness",
        "parallel_flow_effectiveness", "phase_change_effectiveness", "counterflow_temperatures_at",
        "parallel_flow_temperatures_at", "effectiveness", "rate", "ntu", "size_ua"
    };

    private ReplayTest() {}

    static String camel(String snake) {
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

    private static String bits(double value) {
        return String.format("%016x", Double.doubleToRawLongBits(value));
    }

    private static Method find(String name, int count, boolean single) {
        for (Method method : Hthx.class.getMethods()) {
            if (!method.getName().equals(name) || method.getParameterCount() != count) {
                continue;
            }
            boolean hasFloat = false;
            boolean measured = false;
            for (Class<?> type : method.getParameterTypes()) {
                hasFloat |= type == float.class;
                measured |= type == Measured.class;
            }
            if (!measured && hasFloat == single) {
                return method;
            }
        }
        throw new IllegalStateException("no Java method " + name + " with " + count + " arguments");
    }

    private static String render(Object result) throws ReflectiveOperationException {
        List<String> parts = new ArrayList<>();
        if (result instanceof Double value) {
            parts.add(bits(value));
        } else if (result instanceof Float value) {
            parts.add(bits(value));
        } else if (result instanceof double[] values) {
            for (double value : values) {
                parts.add(bits(value));
            }
        } else if (result instanceof float[] values) {
            for (float value : values) {
                parts.add(bits(value));
            }
        } else {
            for (RecordComponent part : result.getClass().getRecordComponents()) {
                parts.add(render(part.getAccessor().invoke(result)));
            }
        }
        return String.join(",", parts);
    }

    private static String[] replay(String[] row) throws ReflectiveOperationException {
        int function = Integer.parseInt(row[2]);
        boolean single = row[1].equals("f32");
        String[] given = row[4].equals("-") ? new String[0] : row[4].split(",");
        Method method = find(camel(NAMES[function]), given.length, single);
        Class<?>[] types = method.getParameterTypes();
        Object[] args = new Object[given.length];
        for (int i = 0; i < given.length; i++) {
            double value = Double.longBitsToDouble(Long.parseUnsignedLong(given[i], 16));
            if (types[i] == Arrangement.class) {
                args[i] = Arrangement.fromCode((int) value);
            } else if (types[i] == int.class) {
                args[i] = (int) value;
            } else if (types[i] == float.class) {
                args[i] = (float) value;
            } else {
                args[i] = value;
            }
        }
        try {
            return new String[] {"0", "-", render(method.invoke(null, args))};
        } catch (InvocationTargetException wrapped) {
            if (wrapped.getCause() instanceof HtHxException error) {
                int status = error.kind().code() + 256 * (error.inputPosition() + 1);
                String field = error.field().isEmpty() ? "-" : error.field();
                return new String[] {Integer.toString(status), field, "-"};
            }
            throw wrapped;
        }
    }

    public static void main(String[] arguments) throws Exception {
        String path = System.getProperty("hx.results");
        if (path == null) {
            throw new AssertionError("the system property hx.results must name fixture_results.tsv");
        }
        int rows = 0;
        int end = -1;
        int differences = 0;
        Set<String> seen = new HashSet<>();
        for (String line : Files.readAllLines(Path.of(path))) {
            if (line.startsWith("END ")) {
                end = Integer.parseInt(line.substring(4));
                continue;
            }
            String[] row = line.split("\t", -1);
            rows++;
            if (Integer.parseInt(row[2]) >= NAMES.length) {
                continue; // numbers 37 and above are the F factor functions; the Java tests cover them
            }
            seen.add(row[1] + ":" + row[2]);
            String[] got = replay(row);
            if (!got[0].equals(row[6]) || !got[1].equals(row[7]) || !got[2].equals(row[5])) {
                differences++;
                if (differences <= 10) {
                    System.out.println("difference at " + row[3] + " " + NAMES[Integer.parseInt(row[2])]
                            + ": got " + String.join(" ", got) + " want " + row[6] + " " + row[7]
                            + " " + row[5]);
                }
            }
        }
        if (differences != 0) {
            throw new AssertionError(differences + " of " + rows + " rows differ");
        }
        if (rows != end) {
            throw new AssertionError("row count " + rows + " differs from END " + end);
        }
        if (seen.size() != 2 * NAMES.length) {
            throw new AssertionError("a function has no row in both precisions: " + seen.size());
        }
        System.out.println("ReplayTest: " + rows + " rows agree");
    }
}
