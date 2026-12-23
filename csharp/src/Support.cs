using System;
using System.IO;
using System.Reflection;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;
using System.Runtime.CompilerServices;
using System.Text;

namespace RiceMath.Gum;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An input is not valid.</summary>
    InvalidInput = 1,

    /// <summary>The inputs are valid, but the result does not exist.</summary>
    NoValue = 2,

    /// <summary>An iteration did not converge.</summary>
    NoConvergence = 3,

    /// <summary>A required pointer was null.</summary>
    NullPointer = 4,

    /// <summary>The library caught a panic.</summary>
    Panic = 5,

    /// <summary>An error that this version does not know.</summary>
    UnknownError = 6,
}

/// <summary>The error of a call that the C library rejects.</summary>
public sealed class GumException : Exception
{
    internal GumException(ErrorKind kind, int? position, string field, string reason, ulong? expected, ulong? found, ulong? index, double? expectedValue, double? foundValue)
        : base(Describe(kind, position, field, reason))
    {
        Kind = kind;
        Position = position;
        Field = field;
        Reason = reason;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>The kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The zero-based position of the argument, or null when the library gives none.</summary>
    public int? Position { get; }

    /// <summary>The name of the input, or an empty text.</summary>
    public string Field { get; }

    /// <summary>The reason, or an empty text.</summary>
    public string Reason { get; }

    /// <summary>The expected count, or null.</summary>
    public ulong? Expected { get; }

    /// <summary>The count that the call gave, or null.</summary>
    public ulong? Found { get; }

    /// <summary>The index of the element, or null.</summary>
    public ulong? Index { get; }

    /// <summary>The expected value, or null.</summary>
    public double? ExpectedValue { get; }

    /// <summary>The value that the call gave, or null.</summary>
    public double? FoundValue { get; }

    private static string Describe(ErrorKind kind, int? position, string field, string reason)
    {
        StringBuilder text = new(kind.ToString());
        if (field.Length > 0)
        {
            text.Append(": ").Append(field);
        }

        if (reason.Length > 0)
        {
            text.Append(": ").Append(reason);
        }

        if (position is int p)
        {
            text.Append(" (argument ").Append(p).Append(')');
        }

        return text.ToString();
    }
}

/// <summary>A normal, rectangular, triangular, arcsine or Student t input of a Monte Carlo run.</summary>
/// <param name="A">The first parameter of the kind.</param>
/// <param name="B">The second parameter of the kind.</param>
/// <param name="C">The third parameter of the kind, or ignored.</param>
/// <param name="Kind">The tag: 0 normal, 1 rectangular, 2 triangular, 3 arcsine, 4 Student t.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Distribution(double A, double B, double C, int Kind)
{
    /// <summary>A normal distribution.</summary>
    public static Distribution Normal(double mean, double standardDeviation) => new(mean, standardDeviation, 0, 0);

    /// <summary>A rectangular distribution.</summary>
    public static Distribution Rectangular(double lower, double upper) => new(lower, upper, 0, 1);

    /// <summary>A triangular distribution.</summary>
    public static Distribution Triangular(double lower, double mode, double upper) => new(lower, mode, upper, 2);

    /// <summary>An arcsine distribution.</summary>
    public static Distribution Arcsine(double lower, double upper) => new(lower, upper, 0, 3);

    /// <summary>A Student t distribution.</summary>
    public static Distribution StudentT(double mean, double scale, double degreesOfFreedom) => new(mean, scale, degreesOfFreedom, 4);
}

/// <summary>The single precision form of <see cref="Distribution"/>.</summary>
/// <param name="A">The first parameter of the kind.</param>
/// <param name="B">The second parameter of the kind.</param>
/// <param name="C">The third parameter of the kind, or ignored.</param>
/// <param name="Kind">The tag: 0 normal, 1 rectangular, 2 triangular, 3 arcsine, 4 Student t.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct DistributionF32(float A, float B, float C, int Kind)
{
    /// <summary>A normal distribution.</summary>
    public static DistributionF32 Normal(float mean, float standardDeviation) => new(mean, standardDeviation, 0, 0);

    /// <summary>A rectangular distribution.</summary>
    public static DistributionF32 Rectangular(float lower, float upper) => new(lower, upper, 0, 1);

    /// <summary>A triangular distribution.</summary>
    public static DistributionF32 Triangular(float lower, float mode, float upper) => new(lower, mode, upper, 2);

    /// <summary>An arcsine distribution.</summary>
    public static DistributionF32 Arcsine(float lower, float upper) => new(lower, upper, 0, 3);

    /// <summary>A Student t distribution.</summary>
    public static DistributionF32 StudentT(float mean, float scale, float degreesOfFreedom) => new(mean, scale, degreesOfFreedom, 4);
}

/// <summary>The summary of Monte Carlo values.</summary>
/// <param name="Mean">The mean.</param>
/// <param name="StandardUncertainty">The standard deviation.</param>
/// <param name="SymmetricLow">The low end of the probabilistically symmetric interval.</param>
/// <param name="SymmetricHigh">The high end of the probabilistically symmetric interval.</param>
/// <param name="ShortestLow">The low end of the shortest interval.</param>
/// <param name="ShortestHigh">The high end of the shortest interval.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct McSummary(double Mean, double StandardUncertainty, double SymmetricLow, double SymmetricHigh, double ShortestLow, double ShortestHigh);

/// <summary>The single precision form of <see cref="McSummary"/>.</summary>
/// <param name="Mean">The mean.</param>
/// <param name="StandardUncertainty">The standard deviation.</param>
/// <param name="SymmetricLow">The low end of the probabilistically symmetric interval.</param>
/// <param name="SymmetricHigh">The high end of the probabilistically symmetric interval.</param>
/// <param name="ShortestLow">The low end of the shortest interval.</param>
/// <param name="ShortestHigh">The high end of the shortest interval.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct McSummaryF32(float Mean, float StandardUncertainty, float SymmetricLow, float SymmetricHigh, float ShortestLow, float ShortestHigh);

/// <summary>The result of an adaptive Monte Carlo run.</summary>
/// <param name="Summary">The summary.</param>
/// <param name="Trials">The number of trials.</param>
/// <param name="Batches">The number of batches.</param>
/// <param name="NumericalTolerance">The numerical tolerance that was reached.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct McResult(McSummary Summary, ulong Trials, ulong Batches, double NumericalTolerance);

/// <summary>The single precision form of <see cref="McResult"/>.</summary>
/// <param name="Summary">The summary.</param>
/// <param name="Trials">The number of trials.</param>
/// <param name="Batches">The number of batches.</param>
/// <param name="NumericalTolerance">The numerical tolerance that was reached.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct McResultF32(McSummaryF32 Summary, ulong Trials, ulong Batches, float NumericalTolerance);

/// <summary>A model: the input values in, the result out.</summary>
/// <param name="x">The input values.</param>
public delegate double Model(ReadOnlySpan<double> x);

/// <summary>The single precision form of <see cref="Model"/>.</summary>
/// <param name="x">The input values.</param>
public delegate float ModelF32(ReadOnlySpan<float> x);

/// <summary>A model on dual or jet numbers: the coefficients in, the value out, the derivatives in <paramref name="derivatives"/>.</summary>
/// <param name="x">The coefficients of each input: 2 for a dual number, 10 for a jet.</param>
/// <param name="derivatives">The derivative coefficients to write: 1 for a dual number, 9 for a jet.</param>
public delegate double TaylorModel(ReadOnlySpan<double> x, Span<double> derivatives);

/// <summary>The single precision form of <see cref="TaylorModel"/>.</summary>
/// <param name="x">The coefficients of each input: 2 for a dual number, 10 for a jet.</param>
/// <param name="derivatives">The derivative coefficients to write: 1 for a dual number, 9 for a jet.</param>
public delegate float TaylorModelF32(ReadOnlySpan<float> x, Span<float> derivatives);

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NativeDetail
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

internal sealed class CallState
{
    public Func<ulong>? Rng;
    public Model? Model;
    public ModelF32? ModelF32;
    public TaylorModel? Taylor;
    public TaylorModelF32? TaylorF32;
    public int Stride;
    public ExceptionDispatchInfo? Error;
}

internal static unsafe class Errors
{
    internal static nuint Count(int value, string name)
    {
        if (value < 0)
        {
            throw new GumException(ErrorKind.InvalidInput, null, name, "must not be negative", null, null, null, null, null);
        }

        return (nuint)value;
    }

    internal static void Check(int status, in NativeDetail detail, CallState? state)
    {
        state?.Error?.Throw();
        if (status == 0)
        {
            return;
        }

        int code = status & 255;
        ErrorKind kind = code is >= 1 and <= 6 ? (ErrorKind)code : ErrorKind.UnknownError;
        int pos = (status >> 8) - 1;
        uint set = detail.Set;
        fixed (byte* field = detail.Field)
        fixed (byte* reason = detail.Reason)
        {
            throw new GumException(
                kind,
                pos >= 0 ? pos : null,
                Text(field, 32),
                Text(reason, 128),
                (set & 1) != 0 ? detail.Expected : null,
                (set & 2) != 0 ? detail.Found : null,
                (set & 4) != 0 ? detail.Index : null,
                (set & 8) != 0 ? detail.ExpectedValue : null,
                (set & 16) != 0 ? detail.FoundValue : null);
        }
    }

    private static string Text(byte* p, int max)
    {
        int n = 0;
        while (n < max && p[n] != 0)
        {
            n++;
        }

        return Encoding.UTF8.GetString(p, n);
    }
}

internal static unsafe class Callbacks
{
    private static CallState State(void* ctx) => (CallState)GCHandle.FromIntPtr((IntPtr)ctx).Target!;

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static ulong Rng(void* ctx)
    {
        CallState s = State(ctx);
        if (s.Error != null)
        {
            return 0;
        }

        try
        {
            return s.Rng!();
        }
        catch (Exception e)
        {
            s.Error = ExceptionDispatchInfo.Capture(e);
            return 0;
        }
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static double Model(double* x, nuint n, void* ctx)
    {
        CallState s = State(ctx);
        if (s.Error != null)
        {
            return double.NaN;
        }

        try
        {
            return s.Model!(new ReadOnlySpan<double>(x, (int)n));
        }
        catch (Exception e)
        {
            s.Error = ExceptionDispatchInfo.Capture(e);
            return double.NaN;
        }
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static float ModelF32(float* x, nuint n, void* ctx)
    {
        CallState s = State(ctx);
        if (s.Error != null)
        {
            return float.NaN;
        }

        try
        {
            return s.ModelF32!(new ReadOnlySpan<float>(x, (int)n));
        }
        catch (Exception e)
        {
            s.Error = ExceptionDispatchInfo.Capture(e);
            return float.NaN;
        }
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static double Taylor(double* x, nuint n, void* ctx, double* output)
    {
        CallState s = State(ctx);
        if (s.Error != null)
        {
            return double.NaN;
        }

        try
        {
            int outLength = s.Stride == 2 ? 1 : 9;
            return s.Taylor!(new ReadOnlySpan<double>(x, (int)n * s.Stride), new Span<double>(output, outLength));
        }
        catch (Exception e)
        {
            s.Error = ExceptionDispatchInfo.Capture(e);
            return double.NaN;
        }
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static float TaylorF32(float* x, nuint n, void* ctx, float* output)
    {
        CallState s = State(ctx);
        if (s.Error != null)
        {
            return float.NaN;
        }

        try
        {
            int outLength = s.Stride == 2 ? 1 : 9;
            return s.TaylorF32!(new ReadOnlySpan<float>(x, (int)n * s.Stride), new Span<float>(output, outLength));
        }
        catch (Exception e)
        {
            s.Error = ExceptionDispatchInfo.Capture(e);
            return float.NaN;
        }
    }
}

internal static class NativeLoader
{
    internal const string LibraryName = "ricemath_gum_capi";
    internal const string EnvironmentVariable = "RICEMATH_GUM_LIB";

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_gum_capi.dll" :
        OperatingSystem.IsMacOS() ? "libricemath_gum_capi.dylib" : "libricemath_gum_capi.so";

    internal static void Install()
    {
        NativeLibrary.SetDllImportResolver(typeof(NativeLoader).Assembly, Resolve);
    }

    private static string Rid()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return os + "-" + arch;
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != LibraryName)
        {
            return IntPtr.Zero;
        }

        string? path = Environment.GetEnvironmentVariable(EnvironmentVariable);
        if (!string.IsNullOrEmpty(path))
        {
            if (NativeLibrary.TryLoad(path, out IntPtr fromVariable))
            {
                return fromVariable;
            }

            throw Missing("the file named by " + EnvironmentVariable + " (" + path + ") did not load");
        }

        string baseDirectory = AppContext.BaseDirectory;
        foreach (string candidate in new[]
        {
            Path.Combine(baseDirectory, "runtimes", Rid(), "native", FileName),
            Path.Combine(baseDirectory, FileName),
        })
        {
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out IntPtr packaged))
            {
                return packaged;
            }
        }

        if (NativeLibrary.TryLoad(LibraryName, assembly, searchPath, out IntPtr system))
        {
            return system;
        }

        throw Missing("no library was found");
    }

    private static DllNotFoundException Missing(string why)
    {
        return new DllNotFoundException(
            "The C library of RiceMath.Gum did not load: " + why + ". Set the environment variable " + EnvironmentVariable +
            " to the path of the file " + FileName + " (build it with: cargo build --release -p ricemath-gum-capi), or put that file next to the program.");
    }
}
