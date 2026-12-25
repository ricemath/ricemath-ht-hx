// Copyright (c) 2026 Kevin J. Rice
using System;
using RiceMath.HtHx;

namespace RiceMath.HtHx.Tests;

/// <summary>The program of the uncertainty section of csharp/README.md. Each line of the page is a line of this file.</summary>
public static class ReadmeExample_Run
{
    /// <summary>Runs the example.</summary>
    public static void Run()
    {
        double plain = Hthx.CounterflowEffectiveness(2.0, 0.5);
        Console.WriteLine(plain);
        UncertainResult result = Hthx.CounterflowEffectiveness(new Measured(2.0, 0.01), Measured.Exact(0.5));
        Console.WriteLine(result);
        UncertainResult near = Hthx.CounterflowEffectiveness(new Measured(0.01, 0.01), Measured.Exact(0.5));
        Console.WriteLine(near);
        try
        {
            _ = new Measured(2.0, -1.0);
        }
        catch (HtHxException error)
        {
            Console.WriteLine(error.Message);
        }
    }
}
