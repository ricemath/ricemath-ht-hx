// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx;

/** The flow arrangement of a heat exchanger. */
public enum Arrangement {
    /** The streams travel in opposite directions. */
    COUNTERFLOW(0),
    /** The streams travel in the same direction. */
    PARALLEL_FLOW(1),
    /** Shell and tube; pass the number of shell passes too. */
    SHELL_TUBE(2),
    /** Crossflow with both streams unmixed. */
    CROSSFLOW_UNMIXED(3),
    /** Crossflow with the larger-capacity stream mixed. */
    CROSSFLOW_CMAX_MIXED(4),
    /** Crossflow with the smaller-capacity stream mixed. */
    CROSSFLOW_CMIN_MIXED(5),
    /** Crossflow with both streams mixed. */
    CROSSFLOW_BOTH_MIXED(6);

    private final int code;

    Arrangement(int code) {
        this.code = code;
    }

    int code() {
        return code;
    }

    /**
     * Returns the arrangement of a library code.
     *
     * @param code the code, 0 to 6
     * @return the arrangement
     * @throws IllegalArgumentException when the code is not 0 to 6
     */
    public static Arrangement fromCode(int code) {
        for (Arrangement item : values()) {
            if (item.code == code) {
                return item;
            }
        }
        throw new IllegalArgumentException("arrangement code must be 0 to 6, got " + code);
    }
}
