// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx;

/**
 * Heat duty and the two outlet temperatures, single precision.
 *
 * @param duty the heat moved, in capacity-rate times temperature units
 * @param tHotOut the outlet temperature of the hot stream
 * @param tColdOut the outlet temperature of the cold stream
 */
public record RatingF32(float duty, float tHotOut, float tColdOut) {}
