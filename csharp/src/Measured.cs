// Copyright (c) 2026 Kevin J. Rice
namespace RiceMath.HtHx;

/// <summary>A measured number: a value and its standard deviation. A standard deviation of 0 is an exact input.</summary>
/// <param name="Value">The value.</param>
/// <param name="StdDev">The standard deviation: finite and not negative, with the unit of the value (for a temperature it is a difference).</param>
public readonly record struct Measured(double Value, double StdDev)
{
    private readonly double stdDev = Check(StdDev);

    /// <summary>Gets the standard deviation. A value that is negative, infinite or NaN throws <see cref="HtHxException"/>.</summary>
    public double StdDev
    {
        get => stdDev;
        init => stdDev = Check(value);
    }

    /// <summary>Makes a number with no uncertainty.</summary>
    /// <param name="x">The value.</param>
    /// <returns>The number with a standard deviation of 0.</returns>
    public static Measured Exact(double x)
    {
        return new Measured(x, 0.0);
    }

    private static double Check(double value)
    {
        if (double.IsNaN(value) || double.IsInfinity(value) || value < 0.0)
        {
            throw new HtHxException(ErrorKind.InvalidInput, -1, "std_dev", "std_dev must be finite and not negative", "InvalidInput: std_dev must be finite and not negative");
        }

        return value;
    }
}
