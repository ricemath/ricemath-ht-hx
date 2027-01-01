// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx;

import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Given each function of the header, then it has a Java method or a named reason in the page. */
public final class CoverageTest {
    private static final Map<String, String> EXCEPTIONS =
            Map.of(
                    "rm_hx_error_kind", "the status is decoded into ErrorKind",
                    "rm_hx_error_kind_name", "the name is the ErrorKind constant");

    private CoverageTest() {}

    public static void main(String[] arguments) throws Exception {
        String header = Files.readString(Path.of(System.getProperty("hx.header")));
        String page = Files.readString(Path.of(System.getProperty("hx.readme")));
        Matcher matcher =
                Pattern.compile("^(?:int32_t|const char \\*) (rm_hx_\\w+)\\(", Pattern.MULTILINE)
                        .matcher(header);
        List<String> missing = new ArrayList<>();
        int count = 0;
        while (matcher.find()) {
            count++;
            String name = matcher.group(1);
            // Number forms of this language come with their own task.
            if ((name.endsWith("_ratio") || name.endsWith("_i64"))
                    && header.contains(" " + name.replaceFirst("_(ratio|i64)$", "") + "(")) {
                continue;
            }
            boolean single = name.endsWith("_f32");
            String base = name.substring(6, name.length() - (single ? 4 : 0));
            if (name.equals("rm_hx_version")) {
                base = "version";
            }
            String java = ReplayTest.camel(base);
            boolean found = false;
            for (Method method : Hthx.class.getMethods()) {
                boolean hasFloat = false;
                for (Class<?> type : method.getParameterTypes()) {
                    hasFloat |= type == float.class;
                }
                found |= method.getName().equals(java) && (hasFloat == single);
            }
            if (found) {
                continue;
            }
            if (EXCEPTIONS.containsKey(name) && page.contains(name)) {
                continue;
            }
            missing.add(name);
        }
        if (count < 70) {
            throw new AssertionError("the header scan found only " + count + " functions");
        }
        if (!missing.isEmpty()) {
            throw new AssertionError("no Java method and no named reason in java/README.md: " + missing);
        }
        System.out.println("CoverageTest: " + count + " functions covered");
    }
}
