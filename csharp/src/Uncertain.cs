// Copyright (c) 2026 Kevin J. Rice
using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Runtime.InteropServices;

namespace RiceMath.HtHx;

/// <summary>The lower level of the uncertain calls: it calls the C functions that end in _propagate.</summary>
public static unsafe class Uncertain
{
    private static readonly ConcurrentDictionary<string, IntPtr> Symbols = new ConcurrentDictionary<string, IntPtr>();
    private static readonly Lazy<IntPtr> Handle = new Lazy<IntPtr>(() => Loader.Resolve(Native.Library, typeof(Native).Assembly, null));

    /// <summary>Propagates the standard deviations through one C function.</summary>
    /// <param name="function">The C function, for example rm_hx_counterflow_ntu_propagate.</param>
    /// <param name="value">The real inputs in the order of the plain call.</param>
    /// <param name="stdDev">The standard deviations, one for each input.</param>
    /// <param name="corr">The correlation matrix, row by row (inputs by inputs), or empty for the identity.</param>
    /// <param name="outputs">The count of outputs of the function.</param>
    /// <param name="arrangement">The arrangement code of a function that takes an arrangement, or null.</param>
    /// <param name="shellPasses">The shell passes or units of a function that takes them, or null.</param>
    /// <returns>One result for each output.</returns>
    public static IReadOnlyList<UncertainResult> Propagate(string function, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, int outputs, int? arrangement = null, uint? shellPasses = null)
    {
        return Run(function, arrangement, shellPasses, null, value, stdDev, corr, outputs);
    }

    internal static UncertainResult RunOne(string function, int? arrangement, uint? shellPasses, string[] names, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        return Run(function, arrangement, shellPasses, names, value, stdDev, corr, 1)[0];
    }

    internal static IReadOnlyList<UncertainResult> Run(string function, int? arrangement, uint? shellPasses, string[]? names, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, int outputs)
    {
        int n = value.Length;
        if (stdDev.Length != n)
        {
            throw Bad("std_dev", "length differs from the values", n, stdDev.Length);
        }

        if (corr.Length != 0 && corr.Length != n * n)
        {
            throw Bad("corr", "the matrix needs one row and one column for each input", (long)n * n, corr.Length);
        }

        IntPtr entry = Symbols.GetOrAdd(function, key => NativeLibrary.GetExport(Handle.Value, key));
        double[] outValue = new double[outputs];
        double[] outStd = new double[outputs];
        int[] outNote = new int[outputs];
        double[] outGrad = new double[outputs * n];
        ErrorDetail detail = default;
        int status;
        fixed (double* v = value)
        fixed (double* s = stdDev)
        fixed (double* c = corr)
        fixed (double* ov = outValue)
        fixed (double* os = outStd)
        fixed (int* on = outNote)
        fixed (double* og = outGrad)
        {
            double* cp = corr.Length == 0 ? null : c;
            if (arrangement is int a)
            {
                status = ((delegate* unmanaged[Cdecl]<int, uint, double*, double*, double*, double*, double*, int*, double*, ErrorDetail*, int>)entry)(a, shellPasses.GetValueOrDefault(), v, s, cp, ov, os, on, og, &detail);
            }
            else if (shellPasses is uint count)
            {
                status = ((delegate* unmanaged[Cdecl]<double*, double*, double*, uint, double*, double*, int*, double*, ErrorDetail*, int>)entry)(v, s, cp, count, ov, os, on, og, &detail);
            }
            else
            {
                status = ((delegate* unmanaged[Cdecl]<double*, double*, double*, double*, double*, int*, double*, ErrorDetail*, int>)entry)(v, s, cp, ov, os, on, og, &detail);
            }
        }

        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        List<UncertainResult> results = new List<UncertainResult>(outputs);
        for (int o = 0; o < outputs; o++)
        {
            int note = outNote[o];
            int kind = note & 255;
            int position = (note >> 8) - 1;
            List<string> warnings = new List<string>();
            string? reason = null;
            if (kind == 1)
            {
                string who = position >= 0 ? (names is not null && position < names.Length ? names[position] : "input " + position) : string.Empty;
                warnings.Add("near_limit: " + (who.Length == 0 ? "an output" : "input " + who) + " is within 2 std_dev of a limit or seam");
            }
            else if (kind == 2)
            {
                reason = NoteText(note);
            }

            double[] grad = new double[n];
            Array.Copy(outGrad, o * n, grad, 0, n);
            results.Add(new UncertainResult(outValue[o], outStd[o], grad, warnings, reason));
        }

        return results;
    }

    private static string NoteText(int note)
    {
        IntPtr entry = Symbols.GetOrAdd("rm_ht_hx_note_text", key => NativeLibrary.GetExport(Handle.Value, key));
        IntPtr text = ((delegate* unmanaged[Cdecl]<int, IntPtr>)entry)(note);
        return Marshal.PtrToStringUTF8(text) ?? "unavailable";
    }

    private static HtHxException Bad(string field, string reason, long expected, long found)
    {
        return new HtHxException(ErrorKind.InvalidInput, -1, field, reason, "InvalidInput: " + field + ": " + reason + " (expected " + expected + ", found " + found + ")");
    }
}
