// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx;

import java.nio.file.Path;

/** Jar loading and diagnostics for a platform absent from the jar. */
public final class LoaderTest {
    private static final String ABSENT = "absent-platform";

    private LoaderTest() {}

    public static void main(String[] arguments) throws Exception {
        if (arguments.length == 1 && ABSENT.equals(arguments[0])) {
            checkAbsentPlatform();
            return;
        }
        // Given a jar on this platform, when called without overrides, then its library loads.
        if (System.getProperty(Native.PROPERTY) != null
                || System.getenv(Native.ENVIRONMENT) != null) {
            throw new AssertionError("loader test must have no override");
        }
        checkAliases();
        // Given an absent platform, when opened, then the diagnostic names it and the property.
        // This check runs in a Java process of its own: loading the library here first would
        // let a later open by its SONAME (the short name) find it for any platform.
        Process child = new ProcessBuilder(
                        Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                        "--enable-native-access=ALL-UNNAMED",
                        "-cp", System.getProperty("java.class.path"),
                        LoaderTest.class.getName(), ABSENT)
                .inheritIO()
                .start();
        if (child.waitFor() != 0) {
            throw new AssertionError("missing platform check failed in its own process");
        }
        if (Hthx.counterflowEffectiveness(1.0, 1.0) != 0.5) {
            throw new AssertionError("jar library returned a wrong result");
        }
        System.out.println("LoaderTest: passed");
    }

    private static void checkAliases() {
        String os = System.getProperty("os.name");
        String arch = System.getProperty("os.arch");
        try {
            String[][] aliases = {
                {"Linux", "amd64", "linux-x86_64"},
                {"Linux", "aarch64", "linux-aarch64"},
                {"Mac OS X", "x86_64", "macos-x86_64"},
                {"Darwin", "arm64", "macos-aarch64"},
                {"Windows 11", "amd64", "windows-x86_64"},
                {"Windows 11", "aarch64", "windows-aarch64"}
            };
            for (String[] alias : aliases) {
                System.setProperty("os.name", alias[0]);
                System.setProperty("os.arch", alias[1]);
                if (!Native.platform().equals(alias[2])) {
                    throw new AssertionError("platform alias: " + Native.platform());
                }
            }
        } finally {
            System.setProperty("os.name", os);
            System.setProperty("os.arch", arch);
        }
    }

    // Runs in its own JVM: the first use of Native sets up the library for the absent platform.
    private static void checkAbsentPlatform() {
        System.setProperty("os.name", "AbsentOS");
        System.setProperty("os.arch", "absentarch");
        try {
            Native.open(null, null);
            throw new AssertionError("missing platform was accepted");
        } catch (HtHxException error) {
            verifyAbsent(error);
        } catch (ExceptionInInitializerError error) {
            if (!(error.getCause() instanceof HtHxException cause)) {
                throw error;
            }
            verifyAbsent(cause);
        }
        System.out.println("LoaderTest: absent platform rejected");
    }

    private static void verifyAbsent(HtHxException error) {
        if (error.kind() != ErrorKind.LIBRARY_NOT_FOUND
                || !error.getMessage().contains("absentos-absentarch")
                || !error.getMessage().contains(Native.PROPERTY)) {
            throw new AssertionError(error.getMessage());
        }
    }
}
