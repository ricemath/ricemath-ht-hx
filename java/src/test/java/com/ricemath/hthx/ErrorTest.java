// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx;

import java.util.ArrayList;
import java.util.List;

/** Errors, loader message, version and calls from four threads. */
public final class ErrorTest {
    private ErrorTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) {
            throw new AssertionError(message);
        }
    }

    public static void main(String[] arguments) throws Exception {
        // Given input that the library rejects, when called, then the exception names kind and fields.
        HtHxException error = null;
        try {
            Hthx.counterflowEffectiveness(-1.0, 0.5);
        } catch (HtHxException caught) {
            error = caught;
        }
        check(error != null, "no exception for a negative NTU");
        check(error.kind() == ErrorKind.INVALID_INPUT, "kind " + error.kind());
        check(error.inputPosition() == 0, "position " + error.inputPosition());
        check(error.field().equals("ntu"), "field " + error.field());
        check(!error.reason().isEmpty(), "empty reason");
        check(error.getMessage().contains("ntu"), "message " + error.getMessage());
        HtHxException single = null;
        try {
            Hthx.counterflowEffectiveness(0.5f, 2.0f);
        } catch (HtHxException caught) {
            single = caught;
        }
        check(single != null && single.field().equals("cr"), "f32 error names cr");
        // The process goes on after an error.
        check(Hthx.counterflowEffectiveness(1.0, 1.0) == 0.5, "value after error");
        check(!Hthx.version().isEmpty(), "version");

        // Given a missing file, when the loader opens it, then the message names property and file.
        try {
            Native.open("/no/such/dir/" + Native.fileName(), null);
            check(false, "loader accepted a missing file");
        } catch (HtHxException caught) {
            check(caught.kind() == ErrorKind.LIBRARY_NOT_FOUND, "loader kind");
            check(caught.getMessage().contains("ricemath.ht-hx.lib"), caught.getMessage());
            check(caught.getMessage().contains(Native.fileName()), caught.getMessage());
        }

        // Given 4 threads, when each calls many times, then every result is right.
        List<Thread> threads = new ArrayList<>();
        List<Throwable> failures = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            Thread thread =
                    new Thread(
                            () -> {
                                try {
                                    for (int i = 0; i < 2000; i++) {
                                        double ntu = 0.5 + i % 7;
                                        double want = Hthx.counterflowEffectiveness(ntu, 0.0);
                                        check(Math.abs(want - (1.0 - Math.exp(-ntu))) < 1e-12, "value " + ntu);
                                        try {
                                            Hthx.counterflowEffectiveness(-1.0, 0.0);
                                            check(false, "no error");
                                        } catch (HtHxException expected) {
                                            check(expected.field().equals("ntu"), "thread field");
                                        }
                                    }
                                } catch (Throwable failure) {
                                    synchronized (failures) {
                                        failures.add(failure);
                                    }
                                }
                            });
            threads.add(thread);
            thread.start();
        }
        for (Thread thread : threads) {
            thread.join();
        }
        check(failures.isEmpty(), "thread failures: " + failures);
        System.out.println("ErrorTest: passed");
    }
}
