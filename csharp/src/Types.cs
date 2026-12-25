// Copyright (c) 2026 Kevin J. Rice
using System.Runtime.InteropServices;

namespace RiceMath.HtHx;

/// <summary>The arrangement of the flows in a heat exchanger.</summary>
public enum Arrangement
{
    /// <summary>Counterflow.</summary>
    Counterflow = 0,

    /// <summary>Parallel flow.</summary>
    ParallelFlow = 1,

    /// <summary>Shell and tube.</summary>
    ShellTube = 2,

    /// <summary>Crossflow, both streams unmixed.</summary>
    CrossflowUnmixed = 3,

    /// <summary>Crossflow, the stream with the larger capacity rate mixed.</summary>
    CrossflowCmaxMixed = 4,

    /// <summary>Crossflow, the stream with the smaller capacity rate mixed.</summary>
    CrossflowCminMixed = 5,

    /// <summary>Crossflow, both streams mixed.</summary>
    CrossflowBothMixed = 6,
}

/// <summary>The kind of an error.</summary>
public enum ErrorKind
{
    /// <summary>An input is invalid.</summary>
    InvalidInput = 1,

    /// <summary>No finite value exists.</summary>
    NoValue = 2,

    /// <summary>The solver did not converge.</summary>
    NoConvergence = 3,

    /// <summary>An output pointer is null.</summary>
    NullPointer = 4,

    /// <summary>A core call panicked.</summary>
    Panic = 5,

    /// <summary>An unrecognized core error.</summary>
    UnknownError = 6,

    /// <summary>The native library could not be loaded.</summary>
    LibraryNotFound = 7,

    /// <summary>An output of an uncertain call is unavailable.</summary>
    Unavailable = 8,
}

/// <summary>Duty and outlet temperatures of a rated heat exchanger.</summary>
/// <param name="Duty">Heat moved, in capacity-rate times temperature units.</param>
/// <param name="THotOut">Hot outlet temperature.</param>
/// <param name="TColdOut">Cold outlet temperature.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Rating(double Duty, double THotOut, double TColdOut);

/// <summary>The 32-bit form of <see cref="Rating"/>.</summary>
/// <param name="Duty">Heat moved.</param>
/// <param name="THotOut">Hot outlet temperature.</param>
/// <param name="TColdOut">Cold outlet temperature.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct RatingF32(float Duty, float THotOut, float TColdOut);

/// <summary>Peak NTU and effectiveness of a both-mixed crossflow exchanger.</summary>
/// <param name="Ntu">NTU at the peak.</param>
/// <param name="Effectiveness">Effectiveness at the peak.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Peak(double Ntu, double Effectiveness);

/// <summary>The 32-bit form of <see cref="Peak"/>.</summary>
/// <param name="Ntu">NTU at the peak.</param>
/// <param name="Effectiveness">Effectiveness at the peak.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct PeakF32(float Ntu, float Effectiveness);

/// <summary>The P and R values of four temperatures.</summary>
/// <param name="P">P, no unit.</param>
/// <param name="R">R, no unit.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct PAndR(double P, double R);

/// <summary>The 32-bit form of <see cref="PAndR"/>.</summary>
/// <param name="P">P, no unit.</param>
/// <param name="R">R, no unit.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct PAndRF32(float P, float R);

/// <summary>The hot and cold temperatures at one position.</summary>
/// <param name="Hot">Hot stream temperature.</param>
/// <param name="Cold">Cold stream temperature.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Temperatures(double Hot, double Cold);

/// <summary>The 32-bit form of <see cref="Temperatures"/>.</summary>
/// <param name="Hot">Hot stream temperature.</param>
/// <param name="Cold">Cold stream temperature.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct TemperaturesF32(float Hot, float Cold);
