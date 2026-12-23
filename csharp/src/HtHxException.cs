// Copyright (c) 2026 Kevin J. Rice
using System;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.HtHx;

/// <summary>The C error detail structure of the library.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

/// <summary>The error of a call that the library rejects, or of a library that cannot be loaded.</summary>
public sealed class HtHxException : Exception
{
    private const uint HasExpected = 1;
    private const uint HasFound = 2;
    private const uint HasIndex = 4;
    private const uint HasExpectedValue = 8;
    private const uint HasFoundValue = 16;

    internal HtHxException(ErrorKind kind, int inputPosition, string field, string reason, string message)
        : base(message)
    {
        Kind = kind;
        InputPosition = inputPosition;
        Field = field;
        Reason = reason;
    }

    /// <summary>Gets the kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the place of the input at fault, counted from 0, or -1 when no input is named.</summary>
    public int InputPosition { get; }

    /// <summary>Gets the name of the input at fault, or an empty text.</summary>
    public string Field { get; }

    /// <summary>Gets a short text of the reason.</summary>
    public string Reason { get; }

    /// <summary>Gets the expected count or size, when the library gives it.</summary>
    public ulong? Expected { get; private init; }

    /// <summary>Gets the count or size found, when the library gives it.</summary>
    public ulong? Found { get; private init; }

    /// <summary>Gets the index at fault, when the library gives it.</summary>
    public ulong? Index { get; private init; }

    /// <summary>Gets the expected value, when the library gives it.</summary>
    public double? ExpectedValue { get; private init; }

    /// <summary>Gets the value found, when the library gives it.</summary>
    public double? FoundValue { get; private init; }

    internal static unsafe HtHxException FromStatus(int status, in ErrorDetail detail)
    {
        int raw = status & 255;
        ErrorKind kind = raw >= 1 && raw <= 6 ? (ErrorKind)raw : ErrorKind.UnknownError;
        int position = (status >> 8) - 1;
        string field;
        string reason;
        fixed (byte* f = detail.Field)
        fixed (byte* r = detail.Reason)
        {
            field = Text(f, 32);
            reason = Text(r, 128);
        }

        StringBuilder text = new StringBuilder(kind.ToString());
        if (position >= 0)
        {
            text.Append(" in input ").Append(field.Length > 0 ? field : "?").Append(" (position ").Append(position).Append(')');
        }

        if (reason.Length > 0)
        {
            text.Append(": ").Append(reason);
        }

        uint set = detail.Set;
        return new HtHxException(kind, position, field, reason, text.ToString())
        {
            Expected = (set & HasExpected) != 0 ? detail.Expected : null,
            Found = (set & HasFound) != 0 ? detail.Found : null,
            Index = (set & HasIndex) != 0 ? detail.Index : null,
            ExpectedValue = (set & HasExpectedValue) != 0 ? detail.ExpectedValue : null,
            FoundValue = (set & HasFoundValue) != 0 ? detail.FoundValue : null,
        };
    }

    internal static HtHxException NotFound(string message)
    {
        return new HtHxException(ErrorKind.LibraryNotFound, -1, string.Empty, message, message);
    }

    private static unsafe string Text(byte* start, int size)
    {
        int length = 0;
        while (length < size && start[length] != 0)
        {
            length++;
        }

        return Encoding.UTF8.GetString(start, length);
    }
}
