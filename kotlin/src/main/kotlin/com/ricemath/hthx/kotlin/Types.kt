// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources and the C headers.
// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx.kotlin

typealias Arrangement = com.ricemath.hthx.Arrangement
typealias ErrorKind = com.ricemath.hthx.ErrorKind
typealias HtHxException = com.ricemath.hthx.HtHxException
typealias UncertainResult = com.ricemath.hthx.UncertainResult

/**
 * A number with a standard deviation.
 *
 * @property value the value
 * @property stdDev the standard deviation: finite and not negative (0 for an exact number)
 */
data class Measured(val value: Double, val stdDev: Double = 0.0) {
    /** Returns the Java form of this number. */
    fun toJava(): com.ricemath.hthx.Measured = com.ricemath.hthx.Measured(value, stdDev)
}

/** Heat duty and the two outlet temperatures (double precision). */
data class Rating(val duty: Double, val tHotOut: Double, val tColdOut: Double)

/** Heat duty and the two outlet temperatures (single precision). */
data class RatingF32(val duty: Float, val tHotOut: Float, val tColdOut: Float)

/** The peak NTU and the effectiveness there (double precision). */
data class Peak(val ntu: Double, val effectiveness: Double)

/** The peak NTU and the effectiveness there (single precision). */
data class PeakF32(val ntu: Float, val effectiveness: Float)

/** P and R of a set of temperatures (double precision). */
data class PAndR(val p: Double, val r: Double)

/** P and R of a set of temperatures (single precision). */
data class PAndRF32(val p: Float, val r: Float)

/** The hot and cold temperatures at a position (double precision). */
data class Temperatures(val hot: Double, val cold: Double)

/** The hot and cold temperatures at a position (single precision). */
data class TemperaturesF32(val hot: Float, val cold: Float)
