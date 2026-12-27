// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx;

/** Jar loading and diagnostics for a platform absent from the jar. */
public final class LoaderTest {
    private LoaderTest() {}

    public static void main(String[] arguments) {
        // Given a jar on this platform, when called without overrides, then its library loads.
        if (System.getProperty(Native.PROPERTY) != null
                || System.getenv(Native.ENVIRONMENT) != null) {
            throw new AssertionError("loader test must have no override");
        }
        // Given an absent platform, when opened, then the diagnostic names it and the property.
        // This runs before the first call that loads the library: with a SONAME, a library already
        // loaded in the process by its short name would be accepted for the absent platform.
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
            System.setProperty("os.name", "AbsentOS");
            System.setProperty("os.arch", "absentarch");
            Native.open(null, null);
            throw new AssertionError("missing platform was accepted");
        } catch (HtHxException error) {
            if (error.kind() != ErrorKind.LIBRARY_NOT_FOUND
                    || !error.getMessage().contains("absentos-absentarch")
                    || !error.getMessage().contains(Native.PROPERTY)) {
                throw new AssertionError(error.getMessage());
            }
        } finally {
            System.setProperty("os.name", os);
            System.setProperty("os.arch", arch);
        }
        // Given a jar on this platform, when called, then the bundled library returns the right result.
        if (Hthx.counterflowEffectiveness(1.0, 1.0) != 0.5) {
            throw new AssertionError("jar library returned a wrong result");
        }
        System.out.println("LoaderTest: passed");
    }
}
