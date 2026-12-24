// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx;

/** The kind of a failed call. */
public enum ErrorKind {
    /** An input is invalid. */
    INVALID_INPUT(1),
    /** No finite value exists. */
    NO_VALUE(2),
    /** The solver did not converge. */
    NO_CONVERGENCE(3),
    /** An output pointer was null. */
    NULL_POINTER(4),
    /** A core call panicked. */
    PANIC(5),
    /** The library returned an error that this binding does not know. */
    UNKNOWN_ERROR(6),
    /** An output is unavailable (a seam that is a jump). */
    UNAVAILABLE(-2),
    /** The native library could not be found or loaded. */
    LIBRARY_NOT_FOUND(-1);

    private final int code;

    ErrorKind(int code) {
        this.code = code;
    }

    int code() {
        return code;
    }

    static ErrorKind of(int code) {
        for (ErrorKind kind : values()) {
            if (kind.code == code) {
                return kind;
            }
        }
        return UNKNOWN_ERROR;
    }
}
