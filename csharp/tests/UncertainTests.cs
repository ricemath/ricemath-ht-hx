// Copyright (c) 2026 Kevin J. Rice
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;

namespace RiceMath.HtHx.Tests;

/// <summary>Tests of the uncertain overloads: plain calls, bits, the reference table, warnings, unavailable outputs and the README example.</summary>
public static class UncertainTests
{
    private static string Env(string name, string fallback)
    {
        string? value = Environment.GetEnvironmentVariable(name);
        return string.IsNullOrEmpty(value) ? fallback : value;
    }

    private static void Need(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Camel(string snake)
    {
        return string.Concat(snake.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w.Substring(1)));
    }

    private static long Bits(double x)
    {
        return BitConverter.DoubleToInt64Bits(x);
    }

    private static bool Close(double got, double want)
    {
        return Math.Abs(got - want) <= 1e-9 * Math.Max(Math.Abs(want), 1e-12);
    }

    private static double[] Numbers(IEnumerable<string> cells)
    {
        return cells.SelectMany(c => c.Split(',')).Where(c => c.Length > 0).Select(c => double.Parse(c, CultureInfo.InvariantCulture)).ToArray();
    }

    /// <summary>Runs every check of this file.</summary>
    public static void Run()
    {
        PlainCallsCompile();
        Reference();
        Behaviour();
        Correlation();
        ReadmeExample();
    }

    // Given plain calls with double and float arguments, when they compile without a cast, then no overload is ambiguous and the bits agree.
    private static void PlainCallsCompile()
    {
        double d = Hthx.CounterflowEffectiveness(0.5, 0.5);
        float f = Hthx.CounterflowEffectiveness(0.5f, 0.5f);
        double series = Hthx.SeriesCounterflowEffectiveness(0.3, 0.5, 2);
        float passes = Hthx.ShellTubeEffectiveness(0.5f, 0.5f, 2);
        Temperatures at = Hthx.CounterflowTemperaturesAt(100.0, 20.0, 2.0, 3.0, 4.0, 0.4);
        Rating rating = Hthx.Rate(Arrangement.Counterflow, 1, 100.0, 20.0, 2.0, 3.0, 4.0);
        Need(d > 0 && f > 0 && series > 0 && passes > 0 && at.Hot > 0 && rating.Duty > 0, "plain calls");
        UncertainResult m = Hthx.CounterflowEffectiveness(Measured.Exact(0.5), Measured.Exact(0.5));
        Need(Bits(m.Value) == Bits(d), "the bits of the value differ from the plain call");
        Need(m.StdDev == 0.0 && m.Warnings.Count == 0 && m.IsAvailable, "exact inputs");
    }

    private static object[] Arguments(MethodInfo method, string variant, double[] x, double sd, bool measured)
    {
        ParameterInfo[] types = method.GetParameters();
        object[] args = new object[types.Length];
        int k = 0;
        for (int i = 0; i < types.Length; i++)
        {
            Type type = types[i].ParameterType;
            if (type == typeof(Measured))
            {
                args[i] = new Measured(x[k++], sd);
            }
            else if (type == typeof(double))
            {
                args[i] = x[k++];
            }
            else if (type == typeof(Arrangement))
            {
                args[i] = variant switch { "counterflow" => Arrangement.Counterflow, "crossflow_unmixed" => Arrangement.CrossflowUnmixed, "shell2" => Arrangement.ShellTube, _ => throw new InvalidOperationException(variant) };
            }
            else
            {
                args[i] = variant == "shell2" ? 2u : variant == "counterflow" || variant == "crossflow_unmixed" ? 1u : uint.Parse(variant, CultureInfo.InvariantCulture);
            }
        }

        Need(k == x.Length, "argument count " + method.Name + " measured " + measured);
        return args;
    }

    private static double[] PlainValues(object result)
    {
        if (result is double one)
        {
            return new[] { one };
        }

        return result.GetType().GetProperties().Select(p => (double)p.GetValue(result)!).ToArray();
    }

    // Given the reference table, when the overloads run, then Value, StdDev and Gradient agree with it.
    private static void Reference()
    {
        MethodInfo[] all = typeof(Hthx).GetMethods(BindingFlags.Public | BindingFlags.Static);
        int rows = 0;
        foreach (string line in File.ReadAllLines(Env("RICEMATH_HT_HX_REFERENCE", "tests/data/uncertain_reference.tsv")))
        {
            if (line.Length == 0)
            {
                continue;
            }

            string[] field = line.Split('\t');
            string key = field[0];
            string variant = "-";
            string output = "-";
            double[] x;
            double[] want;
            if (key.StartsWith("p3:", StringComparison.Ordinal))
            {
                string[] part = key.Substring(3).Split(':');
                key = part[0];
                variant = part[1];
                output = part[2];
                x = Numbers(field.Skip(1).Take(1));
                want = Numbers(field.Skip(2));
            }
            else if (key == "phase_change_ntu")
            {
                x = Numbers(field.Skip(1).Take(1));
                want = Numbers(field.Skip(3).Take(1));
            }
            else
            {
                x = Numbers(field.Skip(1).Take(2));
                want = Numbers(field.Skip(3));
            }

            string name = Camel(key);
            MethodInfo over = all.Single(m => m.Name == name && m.GetParameters().Any(p => p.ParameterType == typeof(Measured)) && m.GetParameters().Count(p => p.ParameterType == typeof(Measured)) == x.Length);
            MethodInfo plain = all.Single(m => m.Name == name && m.GetParameters().All(p => p.ParameterType != typeof(Measured) && p.ParameterType != typeof(float)) && m.GetParameters().Count(p => p.ParameterType == typeof(double)) == x.Length);
            double[] plainOut = PlainValues(plain.Invoke(null, Arguments(plain, variant, x, 0.0, false))!);
            int index = output switch { "-" or "duty" or "hot" => 0, "t_hot_out" or "cold" => 1, "t_cold_out" => 2, _ => throw new InvalidOperationException(output) };
            UncertainResult Pick(double sd)
            {
                object result = over.Invoke(null, Arguments(over, variant, x, sd, true))!;
                return result is IReadOnlyList<UncertainResult> list ? list[index] : (UncertainResult)result;
            }

            UncertainResult exact = Pick(0.0);
            Need(Bits(exact.Value) == Bits(plainOut[index]), "bits of " + line);
            Need(exact.StdDev == 0.0, "exact inputs " + line);
            double[] g = exact.Gradient.ToArray();
            Need(g.Length == x.Length, "gradient length of " + line);
            double sum = 0.0;
            for (int i = 0; i < g.Length; i++)
            {
                double w = want[want.Length - x.Length + i];
                Need(Close(g[i], w), "gradient " + i + " of " + line + ": " + g[i]);
                sum += g[i] * g[i] * 0.01 * 0.01;
            }

            UncertainResult noisy = Pick(0.01);
            Need(noisy.IsAvailable && noisy.Warnings.All(w => w.StartsWith("near_limit", StringComparison.Ordinal)), "warnings of " + line);
            Need(Close(noisy.StdDev, Math.Sqrt(sum)) || noisy.Warnings.Count > 0, "StdDev of " + line + ": " + noisy.StdDev + " vs " + Math.Sqrt(sum));
            rows++;
        }

        Need(rows > 100, "rows " + rows);
    }

    private static T Expect<T>(Func<T> call)
        where T : class
    {
        try
        {
            call();
        }
        catch (HtHxException error)
        {
            return (T)(object)error;
        }

        throw new InvalidOperationException("no exception");
    }

    private static void Behaviour()
    {
        // Given a std_dev that is negative, infinite or NaN, then the error names std_dev.
        foreach (double bad in new[] { -1.0, double.PositiveInfinity, double.NaN })
        {
            HtHxException error = Expect<HtHxException>(() => { _ = new Measured(1.0, bad); return string.Empty; });
            Need(error.Kind == ErrorKind.InvalidInput && error.Field == "std_dev" && error.Message.Contains("std_dev", StringComparison.Ordinal), "std_dev error " + error.Message);
        }

        // Given an input outside its range, then the error is the one of the plain call.
        HtHxException range = Expect<HtHxException>(() => { _ = Hthx.CounterflowEffectiveness(new Measured(-1.0, 0.1), new Measured(0.5, 0.0)); return string.Empty; });
        Need(range.Kind == ErrorKind.InvalidInput && range.Field == "ntu", "range error " + range.Message);

        // Given a point near a limit or a corner, then the result is complete and the warning names the input.
        UncertainResult corner = Hthx.CounterflowEffectiveness(new Measured(2.0, 0.01), new Measured(0.995, 0.01));
        Need(corner.IsAvailable && corner.Warnings.Count == 1 && corner.Warnings[0].Contains("near_limit", StringComparison.Ordinal) && corner.Warnings[0].Contains("cr", StringComparison.Ordinal), "corner " + corner);
        Need(corner.ToString().Contains("near_limit", StringComparison.Ordinal), "ToString shows the warning");
        UncertainResult edge = Hthx.CounterflowEffectiveness(new Measured(0.01, 0.01), new Measured(0.5, 0.01));
        Need(edge.IsAvailable && edge.Warnings[0].Contains("ntu", StringComparison.Ordinal), "limit " + edge);

        // Given a jump on one output of a method with two outputs, then that output is unavailable and the other is normal.
        IReadOnlyList<UncertainResult> peak = Hthx.CrossflowBothMixedPeak(new Measured(1e-160, 1e-162));
        Need(!peak[0].IsAvailable && !string.IsNullOrEmpty(peak[0].Reason), "ntu output " + peak[0]);
        HtHxException read = Expect<HtHxException>(() => peak[0].Value);
        Need(read.Kind == ErrorKind.Unavailable && read.Message.Contains(peak[0].Reason!, StringComparison.Ordinal), "reason " + read.Message);
        Need(peak[0].ToString().StartsWith("unavailable", StringComparison.Ordinal), "ToString of an unavailable output");
        Need(peak[1].IsAvailable && peak[1].Value > 0.99 && peak[1].StdDev >= 0.0, "effectiveness output " + peak[1]);
    }

    // Given correlated inputs, then the variance is the sum of g[i] g[j] u[i] u[j] r[i][j].
    private static void Correlation()
    {
        double[] value = { 2.0, 0.5 };
        double[] sd = { 0.05, 0.02 };
        double[] identity = { 1, 0, 0, 1 };
        double[] linked = { 1, 0.8, 0.8, 1 };
        UncertainResult none = Uncertain.Propagate("rm_hx_counterflow_effectiveness_propagate", value, sd, ReadOnlySpan<double>.Empty, 1)[0];
        UncertainResult same = Uncertain.Propagate("rm_hx_counterflow_effectiveness_propagate", value, sd, identity, 1)[0];
        UncertainResult both = Uncertain.Propagate("rm_hx_counterflow_effectiveness_propagate", value, sd, linked, 1)[0];
        Need(Bits(none.StdDev) == Bits(same.StdDev), "identity matrix");
        double[] g = both.Gradient.ToArray();
        double variance = (g[0] * g[0] * sd[0] * sd[0]) + (g[1] * g[1] * sd[1] * sd[1]) + (2 * g[0] * g[1] * sd[0] * sd[1] * 0.8);
        Need(Close(both.StdDev, Math.Sqrt(variance)), "linked inputs " + both.StdDev);
        Need(Bits(both.Value) == Bits(Hthx.CounterflowEffectiveness(2.0, 0.5)), "value of the lower level");
        HtHxException shape = Expect<HtHxException>(() => Uncertain.Propagate("rm_hx_counterflow_effectiveness_propagate", value, sd, new double[] { 1, 0, 0 }, 1));
        Need(shape.Field == "corr", "matrix shape");
    }

    // Given csharp/README.md, when the example runs, then its output is equal to the page.
    private static void ReadmeExample()
    {
        string readme = File.ReadAllText(Env("RICEMATH_HT_HX_README", "csharp/README.md")).Replace("\r\n", "\n", StringComparison.Ordinal);
        int at = readme.IndexOf("## Numbers with an uncertainty", StringComparison.Ordinal);
        Need(at >= 0, "the README has no section on uncertainty");
        string section = readme.Substring(at);
        Need(section.Contains("Plain calls do not change", StringComparison.Ordinal), "the README does not say that plain calls do not change");
        string code = Block(section, "```csharp");
        string expected = Block(section, "```text");
        string source = File.ReadAllText(Env("RICEMATH_HT_HX_EXAMPLE_SOURCE", "csharp/tests/ReadmeExample.cs"));
        foreach (string row in code.Split('\n').Select(l => l.Trim()).Where(l => l.Length > 0))
        {
            Need(source.Contains(row, StringComparison.Ordinal), "the example source lacks the README line: " + row);
        }

        StringWriter writer = new StringWriter { NewLine = "\n" };
        TextWriter saved = Console.Out;
        Console.SetOut(writer);
        try
        {
            ReadmeExample_Run.Run();
        }
        finally
        {
            Console.SetOut(saved);
        }

        Need(writer.ToString().TrimEnd('\n') == expected.TrimEnd('\n'), "the example prints:\n" + writer + "\nthe page shows:\n" + expected);
    }

    private static string Block(string text, string fence)
    {
        int start = text.IndexOf(fence + "\n", StringComparison.Ordinal);
        Need(start >= 0, "no block " + fence);
        start += fence.Length + 1;
        int end = text.IndexOf("\n```", start, StringComparison.Ordinal);
        return text.Substring(start, end - start);
    }
}
