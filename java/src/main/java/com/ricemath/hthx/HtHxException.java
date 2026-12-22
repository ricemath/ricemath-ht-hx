// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx;

import java.util.OptionalDouble;
import java.util.OptionalLong;

/** Thrown when the library rejects an input or cannot be loaded. */
public final class HtHxException extends RuntimeException {
    /** The serial version. */
    private static final long serialVersionUID = 1L;

    /** The kind of the error. */
    private final ErrorKind kind;
    /** The position of the input at fault, or -1. */
    private final int inputPosition;
    /** The name of the input at fault. */
    private final String field;
    /** The reason of the library. */
    private final String reason;
    /** Expected, found and index, or -1 for none. */
    private final long[] counts;
    /** Expected value and found value, or NaN for none. */
    private final double[] values;

    HtHxException(
            ErrorKind kind,
            int inputPosition,
            String field,
            String reason,
            long[] counts,
            double[] values) {
        super(describe(kind, inputPosition, field, reason, counts, values));
        this.kind = kind;
        this.inputPosition = inputPosition;
        this.field = field;
        this.reason = reason;
        this.counts = counts;
        this.values = values;
    }

    HtHxException(ErrorKind kind, String message) {
        this(kind, -1, "", message, new long[] {-1, -1, -1}, new double[] {Double.NaN, Double.NaN});
    }

    private static String describe(
            ErrorKind kind,
            int position,
            String field,
            String reason,
            long[] counts,
            double[] values) {
        StringBuilder text = new StringBuilder(kind.name());
        if (!field.isEmpty()) {
            text.append(" in input ").append(field);
        }
        if (position >= 0) {
            text.append(" (position ").append(position).append(')');
        }
        if (!reason.isEmpty()) {
            text.append(": ").append(reason);
        }
        if (counts[0] >= 0) {
            text.append("; expected ").append(counts[0]);
        }
        if (counts[1] >= 0) {
            text.append("; found ").append(counts[1]);
        }
        if (counts[2] >= 0) {
            text.append("; index ").append(counts[2]);
        }
        if (!Double.isNaN(values[0])) {
            text.append("; expected value ").append(values[0]);
        }
        if (!Double.isNaN(values[1])) {
            text.append("; found value ").append(values[1]);
        }
        return text.toString();
    }

    /**
     * Returns the kind of the error.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Returns the zero-based position of the input that the library names.
     *
     * @return the position, or -1 when no input is named
     */
    public int inputPosition() {
        return inputPosition;
    }

    /**
     * Returns the name of the input that the library names.
     *
     * @return the name, or an empty text
     */
    public String field() {
        return field;
    }

    /**
     * Returns the reason that the library gives.
     *
     * @return the reason, or an empty text
     */
    public String reason() {
        return reason;
    }

    /**
     * Returns the expected count of the detail.
     *
     * @return the count, or empty when the library gives none
     */
    public OptionalLong expected() {
        return counts[0] >= 0 ? OptionalLong.of(counts[0]) : OptionalLong.empty();
    }

    /**
     * Returns the found count of the detail.
     *
     * @return the count, or empty when the library gives none
     */
    public OptionalLong found() {
        return counts[1] >= 0 ? OptionalLong.of(counts[1]) : OptionalLong.empty();
    }

    /**
     * Returns the index of the detail.
     *
     * @return the index, or empty when the library gives none
     */
    public OptionalLong index() {
        return counts[2] >= 0 ? OptionalLong.of(counts[2]) : OptionalLong.empty();
    }

    /**
     * Returns the expected value of the detail.
     *
     * @return the value, or empty when the library gives none
     */
    public OptionalDouble expectedValue() {
        return Double.isNaN(values[0]) ? OptionalDouble.empty() : OptionalDouble.of(values[0]);
    }

    /**
     * Returns the found value of the detail.
     *
     * @return the value, or empty when the library gives none
     */
    public OptionalDouble foundValue() {
        return Double.isNaN(values[1]) ? OptionalDouble.empty() : OptionalDouble.of(values[1]);
    }
}
