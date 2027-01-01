// Copyright (c) 2026 Kevin J. Rice
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;
using RiceMath.HtHx;

namespace RiceMath.HtHx.Tests;

/// <summary>A console test program: it returns a non-zero exit code when a check fails.</summary>
public static class Program
{
    private static readonly string[] Names =
    {
        "crossflow_cmax_mixed_effectiveness", "crossflow_cmin_mixed_effectiveness",
        "crossflow_both_mixed_effectiveness", "crossflow_cmax_mixed_ntu", "crossflow_cmin_mixed_ntu",
        "crossflow_both_mixed_peak", "crossflow_both_mixed_ntu", "crossflow_unmixed_effectiveness",
        "crossflow_unmixed_effectiveness_approx", "crossflow_unmixed_ntu", "counterflow_ntu",
        "parallel_flow_ntu", "phase_change_ntu", "shell_tube_correction_factor", "shell_tube_max_p",
        "correction_factor", "log_mean_temperature_difference", "counterflow_lmtd",
        "parallel_flow_lmtd", "p_and_r", "mean_temperature_difference", "ua_from_temperatures",
        "shell_tube_effectiveness", "shell_tube_ntu", "series_counterflow_effectiveness",
        "series_counterflow_unit_effectiveness", "series_parallel_effectiveness",
        "series_parallel_unit_effectiveness", "counterflow_effectiveness",
        "parallel_flow_effectiveness", "phase_change_effectiveness", "counterflow_temperatures_at",
        "parallel_flow_temperatures_at", "effectiveness", "rate", "ntu", "size_ua",
    };

    private static readonly Dictionary<string, string> NotMethods = new Dictionary<string, string>
    {
        ["rm_hx_error_kind"] = "because the package turns the status of a call into an `ErrorKind` for you",
        ["rm_hx_error_kind_name"] = "because the package turns the status of a call into an `ErrorKind` for you",
    };

    private static int failures;

    public static int Main(string[] args)
    {
        if (args.Length == 1 && args[0] == "loader-probe")
        {
            return LoaderProbe();
        }

        Run("coverage", Coverage);
        Run("errors", Errors);
        Run("threads", Threads);
        Run("loader", Loader);
        Run("replay", Replay);
        Run("uncertain", UncertainTests.Run);
        Console.WriteLine(failures == 0 ? "all C# tests passed" : failures + " C# test group(s) failed");
        return failures == 0 ? 0 : 1;
    }

    private static string Env(string name, string fallback)
    {
        string? value = Environment.GetEnvironmentVariable(name);
        return string.IsNullOrEmpty(value) ? fallback : value;
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
            Console.WriteLine("ok " + name);
        }
        catch (Exception error)
        {
            failures++;
            Console.WriteLine("FAIL " + name + ": " + error.Message);
        }
    }

    private static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Pascal(string snake)
    {
        return string.Concat(snake.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w.Substring(1)));
    }

    // Given each function of the header, then it has a C# method or a named reason in the README.
    private static void Coverage()
    {
        string header = File.ReadAllText(Env("RICEMATH_HT_HX_HEADER", "capi/include/ricemath_hx.h"));
        string readme = File.ReadAllText(Env("RICEMATH_HT_HX_README", "csharp/README.md"));
        List<string> declared = Regex.Matches(header, @"^(?:int32_t|const char \*)\s*(rm_hx_\w+)\(", RegexOptions.Multiline)
            .Select(m => m.Groups[1].Value).Distinct().ToList();
        Check(declared.Count > 70, "the header lists too few functions: " + declared.Count);
        MethodInfo[] methods = typeof(Hthx).GetMethods(BindingFlags.Public | BindingFlags.Static);
        foreach (string function in declared)
        {
            if (function == "rm_hx_version")
            {
                Check(methods.Any(m => m.Name == "Version"), "no method Version");
                continue;
            }

            if (NotMethods.TryGetValue(function, out string? reason))
            {
                Check(readme.Contains(function, StringComparison.Ordinal) && readme.Contains(reason, StringComparison.Ordinal),
                    "the README does not name the reason for " + function);
                continue;
            }

            // The forms of this language come with its own task.
            if ((function.EndsWith("_ratio", StringComparison.Ordinal) || function.EndsWith("_i64", StringComparison.Ordinal)) &&
                declared.Contains(Regex.Replace(function, "_(ratio|i64)$", "")))
            {
                continue;
            }

            bool single = function.EndsWith("_f32", StringComparison.Ordinal);
            string core = function.Substring(6, function.Length - 6 - (single ? 4 : 0));
            Check(methods.Any(m => m.Name == Pascal(core) && m.GetParameters().Any(p => p.ParameterType == typeof(float)) == single),
                "no C# method for " + function);
        }
    }

    // Given input that the library rejects, then an exception names the kind and its fields and the process goes on.
    private static void Errors()
    {
        HtHxException error = Expect(() => Hthx.CounterflowEffectiveness(-1.0, 1.0));
        Check(error.Kind == ErrorKind.InvalidInput, "kind " + error.Kind);
        Check(error.Field == "ntu" && error.InputPosition == 0, "field " + error.Field + " position " + error.InputPosition);
        Check(error.Reason.Length > 0 && error.Message.Contains("ntu", StringComparison.Ordinal), "message " + error.Message);
        HtHxException single = Expect(() => Hthx.CounterflowEffectiveness(1.0f, 2.0f));
        Check(single.InputPosition == 1 && single.Field == "cr", "f32 field " + single.Field);
        Check(Hthx.Version().Length > 0, "empty version");
        Check(Math.Abs(Hthx.CounterflowEffectiveness(1.0, 1.0) - 0.5) < 1e-15, "counterflow at NTU 1 and Cr 1");
        Rating rating = Hthx.Rate(Arrangement.Counterflow, 1, 400.0, 300.0, 10.0, 20.0, 15.0);
        Check(rating.Duty > 690.7 && rating.Duty < 690.8, "duty " + rating.Duty);
    }

    private static HtHxException Expect(Action call)
    {
        try
        {
            call();
        }
        catch (HtHxException error)
        {
            return error;
        }

        throw new InvalidOperationException("no exception");
    }

    // Given 4 threads, then each gets the same result as a single call.
    private static void Threads()
    {
        double expected = Hthx.CounterflowEffectiveness(2.5, 0.5);
        double[] seen = new double[4];
        int bad = 0;
        Thread[] threads = Enumerable.Range(0, 4).Select(i => new Thread(() =>
        {
            for (int n = 0; n < 2000; n++)
            {
                seen[i] = Hthx.CounterflowEffectiveness(2.5, 0.5);
                if (seen[i] != expected)
                {
                    Interlocked.Increment(ref bad);
                }
            }
        })).ToArray();
        foreach (Thread thread in threads)
        {
            thread.Start();
        }

        foreach (Thread thread in threads)
        {
            thread.Join();
        }

        Check(bad == 0, bad + " calls differ between threads");
    }

    private static int LoaderProbe()
    {
        try
        {
            Hthx.Version();
            return 0;
        }
        catch (HtHxException error)
        {
            Console.Error.WriteLine(error.Kind + ": " + error.Message);
            return error.Kind == ErrorKind.LibraryNotFound ? 3 : 4;
        }
    }

    // Given a missing library file, then the message names the variable and the expected file.
    private static void Loader()
    {
        string? self = Environment.ProcessPath;
        Check(self != null, "no process path");
        ProcessStartInfo start = new ProcessStartInfo(self!)
        {
            RedirectStandardError = true,
            UseShellExecute = false,
        };
        if (string.Equals(Path.GetFileNameWithoutExtension(self), "dotnet", StringComparison.OrdinalIgnoreCase))
        {
            start.ArgumentList.Add(typeof(Program).Assembly.Location);
        }

        start.ArgumentList.Add("loader-probe");
        start.Environment["RICEMATH_HT_HX_LIB"] = "/nonexistent/ricemath_missing_file";
        using Process process = Process.Start(start)!;
        string text = process.StandardError.ReadToEnd();
        process.WaitForExit();
        Check(process.ExitCode == 3, "exit code " + process.ExitCode + ": " + text);
        Check(text.Contains("RICEMATH_HT_HX_LIB", StringComparison.Ordinal) && text.Contains("ricemath_ht_hx_capi", StringComparison.Ordinal),
            "message does not name the variable and the file: " + text);
    }

    private static string Bits(double value)
    {
        return BitConverter.DoubleToInt64Bits(value).ToString("x16", CultureInfo.InvariantCulture);
    }

    private static string Render(object result)
    {
        switch (result)
        {
            case double d:
                return Bits(d);
            case float f:
                return Bits(f);
            default:
                return string.Join(",", result.GetType().GetProperties().Select(p => Render(p.GetValue(result)!)));
        }
    }

    private static string[] Replay(string[] row)
    {
        int function = int.Parse(row[2], CultureInfo.InvariantCulture);
        bool single = row[1] == "f32";
        string[] given = row[4] == "-" ? Array.Empty<string>() : row[4].Split(',');
        string name = Pascal(Names[function]);
        MethodInfo method = typeof(Hthx).GetMethods(BindingFlags.Public | BindingFlags.Static).Single(m =>
            m.Name == name && m.GetParameters().Length == given.Length && m.GetParameters().All(p => p.ParameterType != typeof(Measured)) &&
            m.GetParameters().Any(p => p.ParameterType == typeof(float)) == single);
        ParameterInfo[] types = method.GetParameters();
        object[] args = new object[given.Length];
        for (int i = 0; i < given.Length; i++)
        {
            double value = BitConverter.Int64BitsToDouble((long)ulong.Parse(given[i], NumberStyles.HexNumber, CultureInfo.InvariantCulture));
            Type type = types[i].ParameterType;
            if (type == typeof(Arrangement))
            {
                args[i] = (Arrangement)(int)value;
            }
            else if (type == typeof(uint))
            {
                args[i] = (uint)value;
            }
            else if (type == typeof(float))
            {
                args[i] = (float)value;
            }
            else
            {
                args[i] = value;
            }
        }

        try
        {
            return new[] { "0", "-", Render(method.Invoke(null, args)!) };
        }
        catch (TargetInvocationException wrapped) when (wrapped.InnerException is HtHxException error)
        {
            int status = (int)error.Kind + (256 * (error.InputPosition + 1));
            return new[] { status.ToString(CultureInfo.InvariantCulture), error.Field.Length == 0 ? "-" : error.Field, "-" };
        }
    }

    // Given the results of the repository fixtures, then each call agrees bit for bit.
    private static void Replay()
    {
        string path = Env("RICEMATH_HT_HX_RESULTS", "target/csharp/fixture_results.tsv");
        int rows = 0;
        int end = -1;
        int differences = 0;
        HashSet<string> seen = new HashSet<string>();
        foreach (string line in File.ReadAllLines(path))
        {
            if (line.StartsWith("END ", StringComparison.Ordinal))
            {
                end = int.Parse(line.Substring(4), CultureInfo.InvariantCulture);
                continue;
            }

            string[] row = line.Split('\t');
            rows++;
            if (int.Parse(row[2], CultureInfo.InvariantCulture) >= Names.Length)
            {
                continue; // numbers 37 and above are the F factor functions, not in this replay
            }

            seen.Add(row[1] + ":" + row[2]);
            string[] got = Replay(row);
            if (got[0] != row[6] || got[1] != row[7] || got[2] != row[5])
            {
                differences++;
                if (differences <= 10)
                {
                    Console.WriteLine("difference at " + row[3] + " " + Names[int.Parse(row[2], CultureInfo.InvariantCulture)] +
                        ": got " + string.Join(" ", got) + " want " + row[6] + " " + row[7] + " " + row[5]);
                }
            }
        }

        Check(differences == 0, differences + " of " + rows + " rows differ");
        Check(rows == end, "row count " + rows + " differs from END " + end);
        Check(seen.Count == 2 * Names.Length, "a function has no row in both precisions: " + seen.Count);
    }
}
