// Copyright (c) 2026 Kevin J. Rice
using System;
using System.Collections.Generic;
using System.Globalization;

namespace RiceMath.HtHx;

/// <summary>One output of an uncertain call. To read Value, StdDev or Gradient of an unavailable output throws <see cref="HtHxException"/>; <see cref="IsAvailable"/> tests it.</summary>
public sealed record UncertainResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly IReadOnlyList<double> gradient;

    internal UncertainResult(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string? reason)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = Array.AsReadOnly(gradient);
        Warnings = warnings;
        Reason = reason;
    }

    /// <summary>Gets the value. It has the same bits as the plain result.</summary>
    public double Value => Require(value);

    /// <summary>Gets the standard deviation of the value.</summary>
    public double StdDev => Require(stdDev);

    /// <summary>Gets the derivative of this output with respect to each real input, in the order of the plain call.</summary>
    public IReadOnlyList<double> Gradient
    {
        get
        {
            Require(0.0);
            return gradient;
        }
    }

    /// <summary>Gets the warnings of the call, for example near_limit. The list is empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets the reason that the output is unavailable, or null.</summary>
    public string? Reason { get; }

    /// <summary>Gets a value that tells if the output has a value.</summary>
    public bool IsAvailable => Reason is null;

    /// <summary>Shows the value, the standard deviation and the warnings.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        string tail = Warnings.Count == 0 ? string.Empty : " [" + string.Join("; ", Warnings) + "]";
        if (Reason is not null)
        {
            return "unavailable (" + Reason + ")" + tail;
        }

        return value.ToString("R", CultureInfo.InvariantCulture) + " +/- " + stdDev.ToString("R", CultureInfo.InvariantCulture) + tail;
    }

    private double Require(double x)
    {
        if (Reason is not null)
        {
            throw new HtHxException(ErrorKind.Unavailable, -1, string.Empty, Reason, "Unavailable: " + Reason);
        }

        return x;
    }
}
