package com.ricemath.gum;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Replays tests/data/conformity.tsv and tests/data/comparison.tsv and tests one invalid input. Run from the repository root. */
public final class ConformityTest {
    private ConformityTest() {
    }

    private static double num(final String v) {
        return switch (v) {
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            case "nan" -> Double.NaN;
            default -> Double.parseDouble(v);
        };
    }

    private static double[] nums(final String text) {
        if (text.equals("-")) {
            return new double[0];
        }
        final String[] parts = text.replace(' ', ',').split(",");
        final double[] r = new double[parts.length];
        for (int i = 0; i < r.length; i++) {
            r[i] = num(parts[i]);
        }
        return r;
    }

    private static Double limit(final double v) {
        return Double.isInfinite(v) ? null : v;
    }

    private static double[] conformity(final String name, final double[] a) {
        return switch (name) {
            case "conformity_probability" -> new double[] {Gum.conformityProbability(a[0], a[1], a[2], limit(a[3]), limit(a[4]))};
            case "nonconformance_probability" -> new double[] {Gum.nonconformanceProbability(a[0], a[1], a[2], limit(a[3]), limit(a[4]))};
            case "acceptance_limits" -> Gum.acceptanceLimits(a[0], a[1], a[2], a[3]);
            case "acceptance_limits_guarded" -> Gum.acceptanceLimitsGuarded(a[0], a[1], a[2]);
            case "guard_band_simple" -> new double[] {Gum.guardBandSimple(a[0], a[1])};
            case "decision" -> {
                final Gum.ConformityDecision d = Gum.conformityDecision(a[0], a[1], limit(a[2]), limit(a[3]), Gum.Rule.values()[(int) a[4]], a[5]);
                yield new double[] {d.accept() ? 0.0 : 1.0, d.probability()};
            }
            case "measurement_capability_index" -> new double[] {Gum.measurementCapabilityIndex(a[0], a[1], a[2])};
            case "test_uncertainty_ratio" -> new double[] {Gum.testUncertaintyRatio(a[0], a[1], a[2])};
            case "consumer_risk" -> new double[] {Gum.consumerRisk(a[0], a[1], limit(a[2]), limit(a[3]), limit(a[4]), limit(a[5]), a[6])};
            case "producer_risk" -> new double[] {Gum.producerRisk(a[0], a[1], limit(a[2]), limit(a[3]), limit(a[4]), limit(a[5]), a[6])};
            default -> throw new IllegalStateException(name);
        };
    }

    private static double[] comparison(final String name, final String variant, final double[] p, final double[] q, final int i) {
        return switch (name) {
            case "en_number" -> new double[] {Gum.enNumber(p[0], p[1], p[2], p[3])};
            case "zeta_score" -> new double[] {Gum.zetaScore(p[0], p[1], p[2], p[3])};
            case "z_score" -> new double[] {Gum.zScore(p[0], p[1], p[2])};
            case "z_prime_score" -> new double[] {Gum.zPrimeScore(p[0], p[1], p[2], p[3])};
            case "score_class" -> {
                final Gum.Kind kind = switch (variant) {
                    case "En" -> Gum.Kind.EN;
                    case "Zeta", "zeta" -> Gum.Kind.ZETA;
                    case "Z", "z" -> Gum.Kind.Z;
                    default -> Gum.Kind.Z_PRIME;
                };
                yield new double[] {Gum.scoreClass(p[0], kind).ordinal()};
            }
            case "degree_of_equivalence" -> Gum.degreeOfEquivalence(p[0], p[1], p[2], p[3], p[4]);
            case "pairwise_degree_of_equivalence" -> Gum.pairwiseDegreeOfEquivalence(p[0], p[1], p[2], p[3]);
            case "degree_of_equivalence_to_weighted_mean" -> Gum.degreeOfEquivalenceToWeightedMean(p, q, i);
            case "consistency_chi_square" -> Gum.consistencyChiSquare(p, q);
            case "consensus_dersimonian_laird" -> Gum.consensusDersimonianLaird(p, q);
            case "consensus_mandel_paule" -> Gum.consensusMandelPaule(p, q);
            default -> throw new IllegalStateException(name);
        };
    }

    private static boolean close(final double got, final double want, final double bound) {
        return got == want || Math.abs(got - want) <= bound;
    }

    private static boolean rejected(final java.util.function.Supplier<double[]> call) {
        try {
            call.get();
            return false;
        } catch (GumException e) {
            return true;
        }
    }

    /**
     * Runs the test.
     *
     * @param args none
     * @throws IOException when a reference file cannot be read
     */
    public static void main(final String[] args) throws IOException {
        final List<String> failures = new ArrayList<>();
        int values = 0;
        int errors = 0;
        for (final String line : Files.readAllLines(Path.of("tests/data/conformity.tsv"))) {
            if (line.startsWith("#")) {
                continue;
            }
            final String[] f = line.split("\t");
            final double[] a = nums(f[1]);
            if (!f[2].equals("-")) {
                errors++;
                if (!rejected(() -> conformity(f[0], a))) {
                    failures.add("error row succeeded: " + line);
                }
                continue;
            }
            values++;
            final double[] got = conformity(f[0], a);
            final String[] want = f[3].split(",");
            final int skip = f[0].equals("decision") ? 1 : 0;
            if (skip == 1 && got[0] != (want[0].equals("A") ? 0.0 : 1.0)) {
                failures.add("decision verdict: " + line);
            }
            final double tol = Double.parseDouble(f[6]);
            for (int k = skip; k < want.length; k++) {
                final double w = num(want[k]);
                final double bound = f[5].equals("rel") ? tol * Math.abs(w) : tol;
                if (!close(got[k], w, bound)) {
                    failures.add("value: " + line);
                }
            }
        }
        final List<String> rows = Files.readAllLines(Path.of("tests/data/comparison.tsv"));
        for (final String line : rows) {
            if (line.startsWith("#") || line.startsWith("function")) {
                continue;
            }
            final String[] f = line.split("\t");
            final double[] p = nums(f[2]);
            final double[] q = nums(f[3]);
            final int i = Integer.parseInt(f[4]);
            if (!f[5].equals("-")) {
                errors++;
                if (!rejected(() -> comparison(f[0], f[1], p, q, i))) {
                    failures.add("error row succeeded: " + line);
                }
                continue;
            }
            values++;
            final double[] got = comparison(f[0], f[1], p, q, i);
            final double[] want = nums(f[6]);
            for (int k = 0; k < want.length; k++) {
                double bound = want[k] == 0.0 ? 1e-14 : 1e-12 * Math.abs(want[k]);
                if (f[0].equals("consistency_chi_square") && got[k] < 1e-30) {
                    bound = 1e-29;
                }
                if (!close(got[k], want[k], bound)) {
                    failures.add("value: " + line);
                }
            }
        }
        if (values < 600 || errors < 40) {
            failures.add("row counts " + values + " " + errors);
        }
        if (Gum.conformityProbability(0.0, 1.0, Double.POSITIVE_INFINITY, null, 2.0)
                != Gum.conformityProbability(0.0, 1.0, Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY, 2.0)) {
            failures.add("absent limit");
        }
        if (Math.abs(Gum.enNumber(1.0f, 2.0f, 0.0f, 2.0f) - 0.3535534f) > 1e-5f) {
            failures.add("float form");
        }
        if (!rejected(() -> new double[] {Gum.guardBandSimple(-1.0, 1.0)})) {
            failures.add("negative uncertainty accepted");
        }
        if (!failures.isEmpty()) {
            failures.stream().limit(40).forEach(System.err::println);
            System.err.println(failures.size() + " failures");
            System.exit(1);
        }
        System.out.println("ConformityTest ok: " + values + " rows, " + errors + " error rows");
    }
}
