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
        if (Hthx.counterflowEffectiveness(1.0, 1.0) != 0.5) {
            throw new AssertionError("jar library returned a wrong result");
        }
        // Given an absent platform, when opened, then the diagnostic names it and the property.
        String os = System.getProperty("os.name");
        String arch = System.getProperty("os.arch");
        try {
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
        System.out.println("LoaderTest: passed");
    }
}
