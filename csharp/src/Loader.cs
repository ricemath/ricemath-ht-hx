// Copyright (c) 2026 Kevin J. Rice
using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.HtHx;

/// <summary>Finds the native library: the environment variable, then the package, then the system search.</summary>
internal static class Loader
{
    internal const string Variable = "RICEMATH_HT_HX_LIB";

    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return "ricemath_ht_hx_capi.dll";
        }

        return OperatingSystem.IsMacOS() ? "libricemath_ht_hx_capi.dylib" : "libricemath_ht_hx_capi.so";
    }

    internal static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Library)
        {
            return IntPtr.Zero;
        }

        string file = FileName();
        string? given = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(given))
        {
            if (NativeLibrary.TryLoad(given, out IntPtr handle))
            {
                return handle;
            }

            throw HtHxException.NotFound($"The file named by the environment variable {Variable} cannot be loaded: {given}. The expected file name is {file}.");
        }

        foreach (string candidate in PackagePaths(file))
        {
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out IntPtr found))
            {
                return found;
            }
        }

        if (NativeLibrary.TryLoad(file, assembly, path, out IntPtr system))
        {
            return system;
        }

        throw HtHxException.NotFound($"The native library {file} was not found. Set the environment variable {Variable} to the full path of {file}.");
    }

    private static string[] PackagePaths(string file)
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant();
        string root = AppContext.BaseDirectory;
        return new[]
        {
            Path.Combine(root, "runtimes", os + "-" + arch, "native", file),
            Path.Combine(root, file),
        };
    }
}
