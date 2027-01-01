// Console tests of RiceMath.Gum. Run from the repository root; the exit code is not zero when a test fails.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;
using RiceMath.Gum;

namespace RiceMath.Gum.Tests;

internal static partial class Program
{
    private static readonly List<string> Failures = new();

    private static int Main()
    {
        Run("coverage", Coverage);
        Run("replay", Replay);
        Run("conformity and comparison", ConformityAndComparison);
        Run("errors", ErrorsAndCallbacks);
        Run("threads", Threads);
        Run("readme example", ReadmeExample);
        if (Failures.Count > 0)
        {
            foreach (string f in Failures.Take(40))
            {
                Console.Error.WriteLine("FAIL " + f);
            }

            Console.Error.WriteLine(Failures.Count + " failure(s)");
            return 1;
        }

        Console.WriteLine("csharp: all tests passed");
        return 0;
    }

    private static void Run(string name, Action test)
    {
        int before = Failures.Count;
        try
        {
            test();
        }
        catch (Exception e)
        {
            Failures.Add(name + ": exception " + e);
        }

        Console.WriteLine("csharp: " + name + (Failures.Count == before ? " ok" : " FAILED"));
    }

    private static void Check(bool ok, string message)
    {
        if (!ok)
        {
            Failures.Add(message);
        }
    }

    private static string RepoFile(string relative)
    {
        string? dir = Directory.GetCurrentDirectory();
        while (dir != null && !File.Exists(Path.Combine(dir, relative)))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir == null ? throw new FileNotFoundException(relative) : Path.Combine(dir, relative);
    }

    private static string Pascal(string s) => string.Concat(s.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));

    // Each function of the header has a method, or a named reason in csharp/README.md.
    private static void Coverage()
    {
        string header = File.ReadAllText(RepoFile("capi/include/ricemath_gum.h"));
        string readme = File.ReadAllText(RepoFile("csharp/README.md"));
        HashSet<string> excluded = Regex.Matches(readme, @"^- `(rm_gum_\w+)`: \S", RegexOptions.Multiline).Select(m => m.Groups[1].Value).ToHashSet();
        List<string> functions = Regex.Matches(header, @"^(?:int32_t|const char \*) ?(rm_gum_\w+)\(", RegexOptions.Multiline).Select(m => m.Groups[1].Value).ToList();
        Check(functions.Count >= 80, "header lists " + functions.Count + " functions");
        Dictionary<string, int> need = new();
        foreach (string fn in functions)
        {
            // The number forms of this language come with their own task.
            if ((fn.EndsWith("_ratio", StringComparison.Ordinal) && functions.Contains(fn[..^6])) ||
                (fn.EndsWith("_i64", StringComparison.Ordinal) && functions.Contains(fn[..^4])))
            {
                continue;
            }

            // The number forms of this language come with their own task.
            if ((fn.EndsWith("_ratio", StringComparison.Ordinal) && functions.Contains(fn[..^6])) ||
                (fn.EndsWith("_i64", StringComparison.Ordinal) && functions.Contains(fn[..^4])))
            {
                continue;
            }

            if (excluded.Contains(fn))
            {
                continue;
            }

            string s = fn["rm_gum_".Length..];
            bool f32 = s.EndsWith("_f32", StringComparison.Ordinal);
            string pas = Pascal(f32 ? s[..^4] : s);
            if (s == "uniform_open_f32")
            {
                pas = "UniformOpenF32";
            }

            need[pas] = need.GetValueOrDefault(pas) + 1;
        }

        MemberInfo[] members = typeof(Gum).GetMembers(BindingFlags.Public | BindingFlags.Static);
        foreach ((string pas, int count) in need)
        {
            int have = members.Count(m => m.Name == pas || m.Name == "get_" + pas);
            Check(have >= count, "no C# method (or too few overloads) for " + pas);
        }

        foreach (string fn in excluded)
        {
            Check(functions.Contains(fn), "README names a function that the header lacks: " + fn);
        }
    }

    private static double Num(string s) => s.ToLowerInvariant() switch
    {
        "nan" => double.NaN,
        "inf" or "+inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        _ => double.Parse(s, CultureInfo.InvariantCulture),
    };

    private static double[] Numbers(string s) => s == "-" || s.Length == 0 ? Array.Empty<double>() : s.Split(',').Select(Num).ToArray();

    private static float[] F(double[] a, int from, int to) => a[from..Math.Min(to, a.Length)].Select(v => (float)v).ToArray();

    private static double[] D(double[] a, int from, int to) => a[from..Math.Min(to, a.Length)];

    private delegate double Call(string variant, int n, double[] a, bool single);

    private static Dictionary<string, Call> Calls() => new()
    {
        ["normal_cdf"] = (v, n, a, s) => s ? Gum.NormalCdf((float)a[0]) : Gum.NormalCdf(a[0]),
        ["normal_quantile"] = (v, n, a, s) => s ? Gum.NormalQuantile((float)a[0]) : Gum.NormalQuantile(a[0]),
        ["student_t_cdf"] = (v, n, a, s) => s ? Gum.StudentTCdf((float)a[0], (float)a[1]) : Gum.StudentTCdf(a[0], a[1]),
        ["student_t_quantile"] = (v, n, a, s) => s ? Gum.StudentTQuantile((float)a[0], (float)a[1]) : Gum.StudentTQuantile(a[0], a[1]),
        ["coverage_factor"] = (v, n, a, s) => s ? Gum.CoverageFactor((float)a[0], (float)a[1]) : Gum.CoverageFactor(a[0], a[1]),
        ["coverage_probability"] = (v, n, a, s) => s ? Gum.CoverageProbability((float)a[0], (float)a[1]) : Gum.CoverageProbability(a[0], a[1]),
        ["expanded_uncertainty"] = (v, n, a, s) => s ? Gum.ExpandedUncertainty((float)a[0], (float)a[1], (float)a[2]) : Gum.ExpandedUncertainty(a[0], a[1], a[2]),
        ["type_b_degrees_of_freedom"] = (v, n, a, s) => s ? Gum.TypeBDegreesOfFreedom((float)a[0]) : Gum.TypeBDegreesOfFreedom(a[0]),
        ["uniform_open"] = (v, n, a, s) =>
        {
            ulong bits = ulong.Parse(v[1..], CultureInfo.InvariantCulture);
            return s ? Gum.UniformOpenF32(bits) : Gum.UniformOpen(bits);
        },
        ["combined_standard_uncertainty"] = (v, n, a, s) => s
            ? Gum.CombinedStandardUncertainty(F(a, 0, n), F(a, n, a.Length))
            : Gum.CombinedStandardUncertainty(D(a, 0, n), D(a, n, a.Length)),
        ["combined_standard_uncertainty_covariance"] = (v, n, a, s) => s
            ? Gum.CombinedStandardUncertaintyCovariance(F(a, 0, n), F(a, n, a.Length))
            : Gum.CombinedStandardUncertaintyCovariance(D(a, 0, n), D(a, n, a.Length)),
        ["combined_standard_uncertainty_correlated"] = (v, n, a, s) =>
        {
            int e = Math.Min(2 * n, a.Length);
            return s ? Gum.CombinedStandardUncertaintyCorrelated(F(a, 0, n), F(a, n, e), F(a, e, a.Length))
                : Gum.CombinedStandardUncertaintyCorrelated(D(a, 0, n), D(a, n, e), D(a, e, a.Length));
        },
        ["effective_degrees_of_freedom"] = (v, n, a, s) =>
        {
            int e = Math.Min(2 * n, a.Length);
            return s ? Gum.EffectiveDegreesOfFreedom(F(a, 0, n), F(a, n, e), F(a, e, a.Length))
                : Gum.EffectiveDegreesOfFreedom(D(a, 0, n), D(a, n, e), D(a, e, a.Length));
        },
    };

    private static string? ErrorOf(string want, GumException e)
    {
        if (want.StartsWith("InvalidInput:", StringComparison.Ordinal))
        {
            return e.Kind == ErrorKind.InvalidInput && e.Field == want["InvalidInput:".Length..] ? null : "expected " + want + ", got " + e.Kind + " " + e.Field;
        }

        ErrorKind kind = want == "NoValue" ? ErrorKind.NoValue : ErrorKind.NoConvergence;
        return e.Kind == kind ? null : "expected " + want + ", got " + e.Kind;
    }

    private static int ReplayFile(string path, bool single, Dictionary<string, Call> calls)
    {
        double eps = Math.ScaleB(1.0, single ? -23 : -52);
        Dictionary<string, int> col = new();
        Dictionary<string, int> perFunction = new();
        int rows = 0;
        foreach (string line in File.ReadAllLines(path))
        {
            if (line.StartsWith('#') || line.Length == 0)
            {
                continue;
            }

            string[] f = line.Split('\t');
            if (col.Count == 0)
            {
                for (int i = 0; i < f.Length; i++)
                {
                    col[f[i]] = i;
                }

                continue;
            }

            if (!calls.TryGetValue(f[col["function"]], out Call? call))
            {
                continue;
            }

            rows++;
            perFunction[f[col["function"]]] = perFunction.GetValueOrDefault(f[col["function"]]) + 1;
            string id = Path.GetFileName(path) + " " + f[0] + " " + f[1] + " args=" + f[col["args"]];
            string n = f[col["n"]];
            string want = f[col["error"]];
            double y = double.NaN;
            string? error = null;
            try
            {
                y = call(f[col["variant"]], n == "-" ? 0 : int.Parse(n, CultureInfo.InvariantCulture), Numbers(f[col["args"]]), single);
            }
            catch (GumException e)
            {
                error = want == "-" ? "unexpected " + e.Message : ErrorOf(want, e);
                if (error == null)
                {
                    continue;
                }
            }

            if (error == null && want != "-")
            {
                error = "expected " + want + ", got " + y;
            }

            if (error != null)
            {
                Failures.Add(id + ": " + error);
                continue;
            }

            double o = Num(f[col["o"]]);
            if (double.IsInfinity(o))
            {
                Check(y == o, id + ": infinite oracle " + o + ", got " + y);
                continue;
            }

            double bound = Num(f[col["k"]]) * Num(f[col["scale"]]) * (f[col["unit"]] == "eps" ? eps : 1.0);
            bool exact = bound <= 0 && BitConverter.DoubleToInt64Bits(y) == BitConverter.DoubleToInt64Bits(o);
            Check(exact || Math.Abs(y - o) <= bound, id + ": got " + y + " oracle " + o + " bound " + bound);
            string xs = f[col["x"]];
            if (xs != "-")
            {
                double x = Num(xs);
                Check(Math.Abs(y - x) <= bound + Math.Abs(x - o), id + ": route X got " + y + " x " + x);
            }
        }

        foreach (string name in calls.Keys)
        {
            Check(perFunction.ContainsKey(name), Path.GetFileName(path) + ": no rows of " + name);
        }

        return rows;
    }

    private static void Replay()
    {
        Dictionary<string, Call> calls = Calls();
        int a = ReplayFile(RepoFile("tests/fixtures/values.tsv"), false, calls);
        int b = ReplayFile(RepoFile("tests/fixtures/values_f32.tsv"), true, calls);
        Check(a > 500 && b > 500, "too few rows: " + a + ", " + b);
        Console.WriteLine("csharp: replayed " + a + " f64 rows and " + b + " f32 rows");
    }

    private static ulong SplitMix(ref ulong state)
    {
        state += 0x9E3779B97F4A7C15UL;
        ulong z = state;
        z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9UL;
        z = (z ^ (z >> 27)) * 0x94D049BB133111EBUL;
        return z ^ (z >> 31);
    }

    private static void ErrorsAndCallbacks()
    {
        GumException e = Assert<GumException>(() => Gum.NormalQuantile(2.0));
        Check(e.Kind == ErrorKind.InvalidInput && e.Field.Length > 0 && e.Reason.Length > 0 && e.Position == 0, "normal_quantile(2): " + e.Message);
        GumException empty = Assert<GumException>(() => Gum.CombinedStandardUncertainty(ReadOnlySpan<double>.Empty, ReadOnlySpan<double>.Empty));
        Check(empty.Kind == ErrorKind.InvalidInput, "empty list: " + empty.Kind);
        GumException length = Assert<GumException>(() => Gum.CombinedStandardUncertainty(new double[] { 1, 2 }, new double[] { 1 }));
        Check(length.Kind == ErrorKind.InvalidInput && length.Field == "u" && length.Position == 2, "length: " + length.Message);
        GumException negative = Assert<GumException>(() => Gum.OutputCorrelation(new double[] { 1 }, -1, new double[1]));
        Check(negative.Kind == ErrorKind.InvalidInput && negative.Field == "m", "negative count: " + negative.Message);

        // A model on dual numbers: y = x0 * x1. x holds (value, derivative) pairs.
        double[] c = new double[2];
        double value = Gum.SensitivityCoefficients(
            (x, d) =>
            {
                d[0] = (x[0] * x[3]) + (x[1] * x[2]);
                return x[0] * x[2];
            },
            new double[] { 3, 4 },
            c);
        Check(value == 12 && c[0] == 4 && c[1] == 3, "sensitivity: " + value + " " + c[0] + " " + c[1]);

        // A callback exception does not cross the C call and is thrown again here.
        InvalidOperationException boom = Assert<InvalidOperationException>(() => Gum.SensitivityCoefficients((x, d) => throw new InvalidOperationException("boom"), new double[] { 3, 4 }, new double[2]));
        Check(boom.Message == "boom", "callback exception: " + boom.Message);
        Assert<InvalidOperationException>(() => Gum.Sample(Distribution.Normal(0, 1), () => throw new InvalidOperationException("rng")));
        Assert<ArgumentNullException>(() => Gum.Sample(Distribution.Normal(0, 1), null!));

        // Monte Carlo of y = x0 + x1 with two normal inputs and a generator of the test.
        ulong state = 42;
        double[] work = new double[2];
        double[] values = new double[20000];
        McSummary s = Gum.MonteCarloFixed(x => x[0] + x[1], new[] { Distribution.Normal(1, 0.1), Distribution.Normal(2, 0.2) }, () => SplitMix(ref state), 0.95, work, values);
        Check(Math.Abs(s.Mean - 3) < 0.01 && Math.Abs(s.StandardUncertainty - Math.Sqrt(0.05)) < 0.01, "monte carlo: " + s);
        float fs = Gum.Sample(DistributionF32.Rectangular(1, 2), () => SplitMix(ref state));
        Check(fs >= 1 && fs <= 2, "f32 sample " + fs);
        Check(Gum.Version.Length > 0, "version");
    }

    private static T Assert<T>(Action a)
        where T : Exception
    {
        try
        {
            a();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("no " + typeof(T).Name);
    }

    private static void Threads()
    {
        int bad = 0;
        Thread[] threads = new Thread[4];
        for (int t = 0; t < threads.Length; t++)
        {
            int id = t;
            threads[t] = new Thread(() =>
            {
                for (int i = 0; i < 2000; i++)
                {
                    double k = id + 1;
                    if (Gum.CombinedStandardUncertainty(new[] { 3.0 * k, 4.0 * k }, new[] { 1.0, 1.0 }) != 5.0 * k)
                    {
                        Interlocked.Increment(ref bad);
                    }

                    try
                    {
                        Gum.NormalQuantile(1.5 + id);
                        Interlocked.Increment(ref bad);
                    }
                    catch (GumException e) when (e.Kind == ErrorKind.InvalidInput)
                    {
                    }
                }
            });
            threads[t].Start();
        }

        foreach (Thread t in threads)
        {
            t.Join();
        }

        Check(bad == 0, "threads: " + bad + " wrong results");
    }

    private static void ReadmeExample()
    {
        string readme = File.ReadAllText(RepoFile("csharp/README.md"));
        double u = Gum.CombinedStandardUncertainty(new[] { 3.0, 4.0 }, new[] { 1.0, 1.0 });
        Check(readme.Contains("Combined standard uncertainty: " + u.ToString(CultureInfo.InvariantCulture), StringComparison.Ordinal), "README example output differs from " + u);
        GumException e = Assert<GumException>(() => Gum.CoverageFactor(1.5, 10));
        Check(readme.Contains(e.Message, StringComparison.Ordinal), "README error output differs from: " + e.Message);
    }
}
