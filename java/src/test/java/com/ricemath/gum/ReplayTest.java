package com.ricemath.gum;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * Replays the rows of tests/fixtures/values.tsv and values_f32.tsv for the functions that take
 * numbers and slices, at the bounds of the other bindings. Run from the repository root.
 */
public final class ReplayTest {
    private ReplayTest() {
    }

    /** A call on the arguments of a row, in double or single precision. */
    private interface Call {
        double run(String variant, int n, double[] a, boolean single);
    }

    private static double num(final String s) {
        return switch (s.toLowerCase(java.util.Locale.ROOT)) {
            case "nan" -> Double.NaN;
            case "inf", "+inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(s);
        };
    }

    private static double[] numbers(final String s) {
        if (s.equals("-") || s.isEmpty()) {
            return new double[0];
        }
        final String[] parts = s.split(",");
        final double[] out = new double[parts.length];
        for (int i = 0; i < parts.length; i++) {
            out[i] = num(parts[i]);
        }
        return out;
    }

    private static float[] floats(final double[] a, final int from, final int to) {
        final float[] out = new float[to - from];
        for (int i = from; i < to; i++) {
            out[i - from] = (float) a[i];
        }
        return out;
    }

    private static double[] part(final double[] a, final int from, final int to) {
        return Arrays.copyOfRange(a, from, Math.min(to, a.length));
    }

    private static Map<String, Call> calls() {
        final Map<String, Call> m = new HashMap<>();
        m.put("normal_cdf", (v, n, a, s) -> s ? Gum.normalCdf((float) a[0]) : Gum.normalCdf(a[0]));
        m.put("normal_quantile", (v, n, a, s) -> s ? Gum.normalQuantile((float) a[0]) : Gum.normalQuantile(a[0]));
        m.put("student_t_cdf", (v, n, a, s) -> s ? Gum.studentTCdf((float) a[0], (float) a[1]) : Gum.studentTCdf(a[0], a[1]));
        m.put("student_t_quantile", (v, n, a, s) -> s ? Gum.studentTQuantile((float) a[0], (float) a[1]) : Gum.studentTQuantile(a[0], a[1]));
        m.put("coverage_factor", (v, n, a, s) -> s ? Gum.coverageFactor((float) a[0], (float) a[1]) : Gum.coverageFactor(a[0], a[1]));
        m.put("coverage_probability", (v, n, a, s) -> s ? Gum.coverageProbability((float) a[0], (float) a[1]) : Gum.coverageProbability(a[0], a[1]));
        m.put("expanded_uncertainty", (v, n, a, s) -> s
                ? Gum.expandedUncertainty((float) a[0], (float) a[1], (float) a[2])
                : Gum.expandedUncertainty(a[0], a[1], a[2]));
        m.put("type_b_degrees_of_freedom", (v, n, a, s) -> s
                ? Gum.typeBDegreesOfFreedom((float) a[0]) : Gum.typeBDegreesOfFreedom(a[0]));
        m.put("uniform_open", (v, n, a, s) -> {
            final long bits = Long.parseUnsignedLong(v.substring(1));
            return s ? Gum.uniformOpenF32(bits) : Gum.uniformOpen(bits);
        });
        m.put("combined_standard_uncertainty", (v, n, a, s) -> s
                ? Gum.combinedStandardUncertainty(floats(a, 0, n), floats(a, n, a.length))
                : Gum.combinedStandardUncertainty(part(a, 0, n), part(a, n, a.length)));
        m.put("combined_standard_uncertainty_covariance", (v, n, a, s) -> s
                ? Gum.combinedStandardUncertaintyCovariance(floats(a, 0, n), floats(a, n, a.length))
                : Gum.combinedStandardUncertaintyCovariance(part(a, 0, n), part(a, n, a.length)));
        m.put("combined_standard_uncertainty_correlated", (v, n, a, s) -> {
            final int e = Math.min(2 * n, a.length);
            return s ? Gum.combinedStandardUncertaintyCorrelated(floats(a, 0, n), floats(a, n, e), floats(a, e, a.length))
                    : Gum.combinedStandardUncertaintyCorrelated(part(a, 0, n), part(a, n, e), part(a, e, a.length));
        });
        m.put("effective_degrees_of_freedom", (v, n, a, s) -> {
            final int e = Math.min(2 * n, a.length);
            return s ? Gum.effectiveDegreesOfFreedom(floats(a, 0, n), floats(a, n, e), floats(a, e, a.length))
                    : Gum.effectiveDegreesOfFreedom(part(a, 0, n), part(a, n, e), part(a, e, a.length));
        });
        return m;
    }

    private static String errorOf(final String want, final GumException e) {
        if (want.startsWith("InvalidInput:")) {
            if (e.kind() != ErrorKind.INVALID_INPUT || !e.field().equals(want.substring("InvalidInput:".length()))) {
                return "expected " + want + ", got " + e.kind() + " " + e.field();
            }
            return null;
        }
        final ErrorKind kind = want.equals("NoValue") ? ErrorKind.NO_VALUE : ErrorKind.NO_CONVERGENCE;
        return e.kind() == kind ? null : "expected " + want + ", got " + e.kind();
    }

    private static int replay(final Path file, final boolean single, final Map<String, Call> calls,
            final List<String> failures) throws IOException {
        final double eps = single ? Math.scalb(1.0, -23) : Math.scalb(1.0, -52);
        final Map<String, Integer> col = new HashMap<>();
        int rows = 0;
        final Map<String, Integer> perFunction = new HashMap<>();
        for (String line : Files.readAllLines(file)) {
            if (line.startsWith("#") || line.isEmpty()) {
                continue;
            }
            final String[] f = line.split("\t", -1);
            if (col.isEmpty()) {
                for (int i = 0; i < f.length; i++) {
                    col.put(f[i], i);
                }
                continue;
            }
            final Call call = calls.get(f[col.get("function")]);
            if (call == null) {
                continue;
            }
            rows++;
            perFunction.merge(f[col.get("function")], 1, Integer::sum);
            final String id = file.getFileName() + " " + f[0] + " " + f[1] + " args=" + f[col.get("args")];
            final String n = f[col.get("n")];
            final String want = f[col.get("error")];
            double y = Double.NaN;
            String error = null;
            try {
                y = call.run(f[col.get("variant")], n.equals("-") ? 0 : Integer.parseInt(n),
                        numbers(f[col.get("args")]), single);
            } catch (GumException e) {
                error = want.equals("-") ? "unexpected " + e.getMessage() : errorOf(want, e);
                if (error == null) {
                    continue;
                }
            }
            if (error == null && !want.equals("-")) {
                error = "expected " + want + ", got " + y;
            }
            if (error != null) {
                failures.add(id + ": " + error);
                continue;
            }
            final double o = num(f[col.get("o")]);
            if (Double.isInfinite(o)) {
                if (y != o) {
                    failures.add(id + ": infinite oracle " + o + ", got " + y);
                }
                continue;
            }
            final double unit = num(f[col.get("scale")]) * (f[col.get("unit")].equals("eps") ? eps : 1.0);
            final double bound = num(f[col.get("k")]) * unit;
            final boolean exact = bound <= 0 && Double.doubleToLongBits(y) == Double.doubleToLongBits(o);
            if (!exact && !(Math.abs(y - o) <= bound)) {
                failures.add(id + ": got " + y + " oracle " + o + " bound " + bound);
            }
            final String xs = f[col.get("x")];
            if (!xs.equals("-")) {
                final double x = num(xs);
                if (!(Math.abs(y - x) <= bound + Math.abs(x - o))) {
                    failures.add(id + ": route X got " + y + " x " + x);
                }
            }
        }
        for (String name : calls.keySet()) {
            if (!perFunction.containsKey(name)) {
                failures.add(file.getFileName() + ": no rows of " + name);
            }
        }
        return rows;
    }

    /**
     * Runs the test.
     *
     * @param args none
     * @throws IOException when a fixture cannot be read
     */
    public static void main(final String[] args) throws IOException {
        final List<String> failures = new ArrayList<>();
        final Map<String, Call> calls = calls();
        final int a = replay(Path.of("tests/fixtures/values.tsv"), false, calls, failures);
        final int b = replay(Path.of("tests/fixtures/values_f32.tsv"), true, calls, failures);
        if (!failures.isEmpty()) {
            failures.stream().limit(40).forEach(System.err::println);
            System.err.println(failures.size() + " rows failed");
            System.exit(1);
        }
        System.out.println("ReplayTest ok: " + a + " f64 rows, " + b + " f32 rows");
    }
}
