// Replay of the common conformity and comparison reference files, and one invalid input.
using System;
using System.Globalization;
using System.IO;
using System.Linq;
using RiceMath.Gum;

namespace RiceMath.Gum.Tests;

internal static partial class Program
{
    private static double[] Nums(string text) => text == "-"
        ? Array.Empty<double>()
        : text.Replace(' ', ',').Split(',').Select(Inf).ToArray();

    private static double Inf(string v) => v switch
    {
        "inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        _ => double.Parse(v, CultureInfo.InvariantCulture),
    };

    private static double? Limit(double v) => double.IsInfinity(v) ? null : v;

    private static double[] CallConformity(string name, double[] a)
    {
        switch (name)
        {
            case "conformity_probability": return new[] { Gum.ConformityProbability(a[0], a[1], a[2], Limit(a[3]), Limit(a[4])) };
            case "nonconformance_probability": return new[] { Gum.NonconformanceProbability(a[0], a[1], a[2], Limit(a[3]), Limit(a[4])) };
            case "acceptance_limits": var l = Gum.AcceptanceLimits(a[0], a[1], a[2], a[3]); return new[] { l.Item1, l.Item2 };
            case "acceptance_limits_guarded": var g = Gum.AcceptanceLimitsGuarded(a[0], a[1], a[2]); return new[] { g.Item1, g.Item2 };
            case "guard_band_simple": return new[] { Gum.GuardBandSimple(a[0], a[1]) };
            case "decision":
                var d = Gum.ConformityDecision(a[0], a[1], Limit(a[2]), Limit(a[3]), (Gum.ConformityRule)(int)a[4], a[5]);
                return new[] { d.Decision == Gum.Decision.Accept ? 0.0 : 1.0, d.Probability };
            case "measurement_capability_index": return new[] { Gum.MeasurementCapabilityIndex(a[0], a[1], a[2]) };
            case "test_uncertainty_ratio": return new[] { Gum.TestUncertaintyRatio(a[0], a[1], a[2]) };
            case "consumer_risk": return new[] { Gum.ConsumerRisk(a[0], a[1], Limit(a[2]), Limit(a[3]), Limit(a[4]), Limit(a[5]), a[6]) };
            case "producer_risk": return new[] { Gum.ProducerRisk(a[0], a[1], Limit(a[2]), Limit(a[3]), Limit(a[4]), Limit(a[5]), a[6]) };
            default: throw new InvalidOperationException(name);
        }
    }

    private static double[] CallComparison(string name, string variant, double[] p, double[] q, int i)
    {
        switch (name)
        {
            case "en_number": return new[] { Gum.EnNumber(p[0], p[1], p[2], p[3]) };
            case "zeta_score": return new[] { Gum.ZetaScore(p[0], p[1], p[2], p[3]) };
            case "z_score": return new[] { Gum.ZScore(p[0], p[1], p[2]) };
            case "z_prime_score": return new[] { Gum.ZPrimeScore(p[0], p[1], p[2], p[3]) };
            case "score_class":
                Gum.ScoreKind kind = variant switch { "En" => Gum.ScoreKind.En, "Zeta" or "zeta" => Gum.ScoreKind.Zeta, "Z" or "z" => Gum.ScoreKind.Z, _ => Gum.ScoreKind.ZPrime };
                return new[] { (double)(int)Gum.ScoreClass(p[0], kind) };
            case "degree_of_equivalence": return Triple(Gum.DegreeOfEquivalence(p[0], p[1], p[2], p[3], p[4]));
            case "pairwise_degree_of_equivalence": return Triple(Gum.PairwiseDegreeOfEquivalence(p[0], p[1], p[2], p[3]));
            case "degree_of_equivalence_to_weighted_mean": return Triple(Gum.DegreeOfEquivalenceToWeightedMean(p, q, i));
            case "consistency_chi_square": return Triple(Gum.ConsistencyChiSquare(p, q));
            case "consensus_dersimonian_laird": return Triple(Gum.ConsensusDersimonianLaird(p, q));
            case "consensus_mandel_paule": return Triple(Gum.ConsensusMandelPaule(p, q));
            default: throw new InvalidOperationException(name);
        }
    }

    private static double[] Triple((double, double, double) t) => new[] { t.Item1, t.Item2, t.Item3 };

    private static bool Close(double got, double want, double bound) =>
        got == want || Math.Abs(got - want) <= bound;

    private static void ConformityAndComparison()
    {
        int values = 0;
        int errors = 0;
        foreach (string line in File.ReadAllLines(RepoFile("tests/data/conformity.tsv")).Where(l => !l.StartsWith('#')))
        {
            string[] f = line.Split('\t');
            double[] a = Nums(f[1]);
            if (f[2] != "-")
            {
                errors++;
                try
                {
                    CallConformity(f[0], a);
                    Check(false, "conformity error row succeeded: " + line);
                }
                catch (GumException)
                {
                }

                continue;
            }

            values++;
            double[] got = CallConformity(f[0], a);
            string[] want = f[3].Split(',');
            int skip = 0;
            if (f[0] == "decision")
            {
                Check(got[0] == (want[0] == "A" ? 0.0 : 1.0), "decision verdict: " + line);
                skip = 1;
            }

            double tol = double.Parse(f[6], CultureInfo.InvariantCulture);
            for (int k = skip; k < want.Length; k++)
            {
                double w = Inf(want[k]);
                double bound = f[5] == "rel" ? tol * Math.Abs(w) : tol;
                Check(Close(got[k - skip + (f[0] == "decision" ? 1 : 0)], w, bound), "conformity value: " + line);
            }
        }

        foreach (string line in File.ReadAllLines(RepoFile("tests/data/comparison.tsv")).Where(l => !l.StartsWith('#')).Skip(1))
        {
            string[] f = line.Split('\t');
            double[] p = Nums(f[2]);
            double[] q = Nums(f[3]);
            int i = int.Parse(f[4], CultureInfo.InvariantCulture);
            if (f[5] != "-")
            {
                errors++;
                try
                {
                    CallComparison(f[0], f[1], p, q, i);
                    Check(false, "comparison error row succeeded: " + line);
                }
                catch (GumException)
                {
                }

                continue;
            }

            values++;
            double[] got = CallComparison(f[0], f[1], p, q, i);
            double[] want = Nums(f[6]);
            for (int k = 0; k < want.Length; k++)
            {
                double bound = want[k] == 0.0 ? 1e-14 : 1e-12 * Math.Abs(want[k]);
                if (f[0] == "consistency_chi_square" && got[k] < 1e-30)
                {
                    bound = 1e-29;
                }

                Check(Close(got[k], want[k], bound), "comparison value: " + line);
            }
        }

        Check(values > 600 && errors >= 40, "row counts " + values + " " + errors);
        Check(Math.Abs(Gum.ConformityProbability(0.0, 1.0, double.PositiveInfinity, null, 2.0) - Gum.ConformityProbability(0.0, 1.0, double.PositiveInfinity, double.NegativeInfinity, 2.0)) < 1e-15, "absent limit");
        Check(Math.Abs(Gum.EnNumber(1.0f, 2.0f, 0.0f, 2.0f) - 0.3535534f) < 1e-5f, "float overload");
        try
        {
            Gum.GuardBandSimple(-1.0, 1.0);
            Check(false, "negative uncertainty accepted");
        }
        catch (GumException e)
        {
            Check(e.Kind == ErrorKind.InvalidInput, "invalid input kind");
        }
    }
}
