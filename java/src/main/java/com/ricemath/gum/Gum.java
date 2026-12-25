package com.ricemath.gum;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/**
 * Measurement uncertainty by the GUM and Monte Carlo methods, over the C library
 * <code>ricemath_gum_capi</code>. Each method of this class matches one function of the C header.
 * Each call has its own confined arena; no memory is kept after the call. Write double literals
 * (for example <code>1.0</code>) so that the double form is chosen.
 */
@SuppressWarnings({"checkstyle:all"})
public final class Gum {
    private Gum() {
    }

    /**
     * Returns the version text of the C library.
     *
     * @return the version
     */
    public static String version() {
        return Native.version();
    }

    /**
     * Returns the low byte of a C status code (dimensionless).
     *
     * @param code the C status code, including any argument position
     * @return the numeric error kind; zero means success
     */
    public static int errorKind(final int code) {
        return Native.call("rm_gum_error_kind", "i", code);
    }

    /**
     * Returns the C name of a status kind, including "ok" for success.
     *
     * @param code the C status code (dimensionless)
     * @return the static C error name, or "unknown" for an unrecognized kind
     */
    public static String errorKindName(final int code) {
        return Native.errorKindName(code);
    }

    /**
     * Standard normal CDF.
     *
     * @param z the input z
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double normalCdf(final double z) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_normal_cdf", "dpp", z, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Standard normal CDF.
     *
     * @param z the input z
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float normalCdf(final float z) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_normal_cdf_f32", "fpp", z, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Standard normal quantile.
     *
     * @param p the input p
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double normalQuantile(final double p) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_normal_quantile", "dpp", p, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Standard normal quantile.
     *
     * @param p the input p
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float normalQuantile(final float p) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_normal_quantile_f32", "fpp", p, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Student t CDF.
     *
     * @param t the input t
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double studentTCdf(final double t, final double nu) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_student_t_cdf", "ddpp", t, nu, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Student t CDF.
     *
     * @param t the input t
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float studentTCdf(final float t, final float nu) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_student_t_cdf_f32", "ffpp", t, nu, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Student t quantile.
     *
     * @param p the input p
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double studentTQuantile(final double p, final double nu) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_student_t_quantile", "ddpp", p, nu, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Student t quantile.
     *
     * @param p the input p
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float studentTQuantile(final float p, final float nu) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_student_t_quantile_f32", "ffpp", p, nu, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Coverage factor.
     *
     * @param p the input p
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double coverageFactor(final double p, final double nu) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_coverage_factor", "ddpp", p, nu, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Coverage factor.
     *
     * @param p the input p
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float coverageFactor(final float p, final float nu) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_coverage_factor_f32", "ffpp", p, nu, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Expanded uncertainty.
     *
     * @param uC the input u c
     * @param p the input p
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double expandedUncertainty(final double uC, final double p, final double nu) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_expanded_uncertainty", "dddpp", uC, p, nu, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Expanded uncertainty.
     *
     * @param uC the input u c
     * @param p the input p
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float expandedUncertainty(final float uC, final float p, final float nu) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_expanded_uncertainty_f32", "fffpp", uC, p, nu, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Coverage probability.
     *
     * @param k the input k
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double coverageProbability(final double k, final double nu) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_coverage_probability", "ddpp", k, nu, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Coverage probability.
     *
     * @param k the input k
     * @param nu the input nu
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float coverageProbability(final float k, final float nu) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_coverage_probability_f32", "ffpp", k, nu, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Type B degrees of freedom.
     *
     * @param relativeUncertainty the input relative uncertainty
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double typeBDegreesOfFreedom(final double relativeUncertainty) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_b_degrees_of_freedom", "dpp", relativeUncertainty, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Type B degrees of freedom.
     *
     * @param relativeUncertainty the input relative uncertainty
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float typeBDegreesOfFreedom(final float relativeUncertainty) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_b_degrees_of_freedom_f32", "fpp", relativeUncertainty, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Combined standard uncertainty.
     *
     * @param c the values
     * @param u the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double combinedStandardUncertainty(final double[] c, final double[] u) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _u = Native.in(_arena, u);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_combined_standard_uncertainty", "plplpp", _c, (long) c.length, _u, (long) u.length, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Combined standard uncertainty.
     *
     * @param c the values
     * @param u the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float combinedStandardUncertainty(final float[] c, final float[] u) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _u = Native.in(_arena, u);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_combined_standard_uncertainty_f32", "plplpp", _c, (long) c.length, _u, (long) u.length, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Combined uncertainty with correlations.
     *
     * @param c the values
     * @param u the values
     * @param r the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double combinedStandardUncertaintyCorrelated(final double[] c, final double[] u, final double[] r) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _u = Native.in(_arena, u);
            final MemorySegment _r = Native.in(_arena, r);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_combined_standard_uncertainty_correlated", "plplplpp", _c, (long) c.length, _u, (long) u.length, _r, (long) r.length, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Combined uncertainty with correlations.
     *
     * @param c the values
     * @param u the values
     * @param r the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float combinedStandardUncertaintyCorrelated(final float[] c, final float[] u, final float[] r) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _u = Native.in(_arena, u);
            final MemorySegment _r = Native.in(_arena, r);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_combined_standard_uncertainty_correlated_f32", "plplplpp", _c, (long) c.length, _u, (long) u.length, _r, (long) r.length, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Combined uncertainty with covariances.
     *
     * @param c the values
     * @param v the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double combinedStandardUncertaintyCovariance(final double[] c, final double[] v) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _v = Native.in(_arena, v);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_combined_standard_uncertainty_covariance", "plplpp", _c, (long) c.length, _v, (long) v.length, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Combined uncertainty with covariances.
     *
     * @param c the values
     * @param v the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float combinedStandardUncertaintyCovariance(final float[] c, final float[] v) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _v = Native.in(_arena, v);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_combined_standard_uncertainty_covariance_f32", "plplpp", _c, (long) c.length, _v, (long) v.length, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Effective degrees of freedom.
     *
     * @param c the values
     * @param u the values
     * @param nu the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double effectiveDegreesOfFreedom(final double[] c, final double[] u, final double[] nu) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _u = Native.in(_arena, u);
            final MemorySegment _nu = Native.in(_arena, nu);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_effective_degrees_of_freedom", "plplplpp", _c, (long) c.length, _u, (long) u.length, _nu, (long) nu.length, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Effective degrees of freedom.
     *
     * @param c the values
     * @param u the values
     * @param nu the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float effectiveDegreesOfFreedom(final float[] c, final float[] u, final float[] nu) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _u = Native.in(_arena, u);
            final MemorySegment _nu = Native.in(_arena, nu);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_effective_degrees_of_freedom_f32", "plplplpp", _c, (long) c.length, _u, (long) u.length, _nu, (long) nu.length, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Uniform value in the open unit interval.
     *
     * @param bits the random bits
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double uniformOpen(final long bits) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_uniform_open", "lpp", bits, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Uniform value in the open unit interval.
     *
     * @param bits the random bits
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float uniformOpenF32(final long bits) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_uniform_open_f32", "lpp", bits, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Summarize values, sorting them in place; buffers retain core mutations on error.
     *
     * @param values the buffer; the library writes into it and the call copies it back
     * @param p the input p
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static McSummaryValues mcSummary(final double[] values, final double p) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _out = Native.bytes(_arena, 48);
            final int _status = Native.call("rm_gum_mc_summary", "pldpp", _values, (long) values.length, p, _out, _detail);
            Native.copyBack(_values, values);
            Native.check(_status, _detail);
            return Native.summary(_out, 0);
        }
    }

    /**
     * Summarize values, sorting them in place; buffers retain core mutations on error.
     *
     * @param values the buffer; the library writes into it and the call copies it back
     * @param p the input p
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static McSummaryValuesF32 mcSummary(final float[] values, final float p) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _out = Native.bytes(_arena, 24);
            final int _status = Native.call("rm_gum_mc_summary_f32", "plfpp", _values, (long) values.length, p, _out, _detail);
            Native.copyBack(_values, values);
            Native.check(_status, _detail);
            return Native.summaryF32(_out, 0);
        }
    }

    /**
     * Draw one sample; unused distribution fields are ignored.
     *
     * @param distribution the distribution
     * @param rng the source of random bits
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double sample(final Distribution distribution, final RandomSource rng) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _distribution = Native.in(_arena, distribution);
            final Callbacks _cb = new Callbacks();
            final MemorySegment _rng = _cb.random(_arena, rng);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_sample", "ppppp", _distribution, _rng, MemorySegment.NULL, _out, _detail);
            _cb.rethrow();
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Draw one sample; unused distribution fields are ignored.
     *
     * @param distribution the distribution
     * @param rng the source of random bits
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float sample(final DistributionF32 distribution, final RandomSource rng) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _distribution = Native.in(_arena, distribution);
            final Callbacks _cb = new Callbacks();
            final MemorySegment _rng = _cb.random(_arena, rng);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_sample_f32", "ppppp", _distribution, _rng, MemorySegment.NULL, _out, _detail);
            _cb.rethrow();
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Propagate independent inputs through a C model; work buffers retain core mutations on error.
     *
     * @param model the model; it must not keep the array
     * @param inputs the input distributions
     * @param rng the source of random bits
     * @param p the input p
     * @param values the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static McSummaryValues monteCarloFixed(final Model model, final Distribution[] inputs, final RandomSource rng, final double p, final double[] values) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final Callbacks _cb = new Callbacks();
            final MemorySegment _model = _cb.model(_arena, model);
            final MemorySegment _inputs = Native.in(_arena, inputs);
            final MemorySegment _rng = _cb.random(_arena, rng);
            final double[] _xwork = new double[inputs.length];
            final MemorySegment _x = Native.in(_arena, _xwork);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _out = Native.bytes(_arena, 48);
            final int _status = Native.call("rm_gum_monte_carlo_fixed", "ppplppdplplpp", _model, MemorySegment.NULL, _inputs, (long) inputs.length, _rng, MemorySegment.NULL, p, _x, (long) _xwork.length, _values, (long) values.length, _out, _detail);
            Native.copyBack(_values, values);
            _cb.rethrow();
            Native.check(_status, _detail);
            return Native.summary(_out, 0);
        }
    }

    /**
     * Propagate independent inputs through a C model; work buffers retain core mutations on error.
     *
     * @param model the model; it must not keep the array
     * @param inputs the input distributions
     * @param rng the source of random bits
     * @param p the input p
     * @param values the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static McSummaryValuesF32 monteCarloFixed(final ModelF32 model, final DistributionF32[] inputs, final RandomSource rng, final float p, final float[] values) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final Callbacks _cb = new Callbacks();
            final MemorySegment _model = _cb.modelF32(_arena, model);
            final MemorySegment _inputs = Native.in(_arena, inputs);
            final MemorySegment _rng = _cb.random(_arena, rng);
            final float[] _xwork = new float[inputs.length];
            final MemorySegment _x = Native.in(_arena, _xwork);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _out = Native.bytes(_arena, 24);
            final int _status = Native.call("rm_gum_monte_carlo_fixed_f32", "ppplppfplplpp", _model, MemorySegment.NULL, _inputs, (long) inputs.length, _rng, MemorySegment.NULL, p, _x, (long) _xwork.length, _values, (long) values.length, _out, _detail);
            Native.copyBack(_values, values);
            _cb.rethrow();
            Native.check(_status, _detail);
            return Native.summaryF32(_out, 0);
        }
    }

    /**
     * Propagate independent inputs through a C model; work buffers retain core mutations on error.
     *
     * @param model the model; it must not keep the array
     * @param inputs the input distributions
     * @param rng the source of random bits
     * @param p the input p
     * @param significantDigits a count
     * @param values the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static McResult monteCarloAdaptive(final Model model, final Distribution[] inputs, final RandomSource rng, final double p, final int significantDigits, final double[] values) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final Callbacks _cb = new Callbacks();
            final MemorySegment _model = _cb.model(_arena, model);
            final MemorySegment _inputs = Native.in(_arena, inputs);
            final MemorySegment _rng = _cb.random(_arena, rng);
            final double[] _xwork = new double[inputs.length];
            final MemorySegment _x = Native.in(_arena, _xwork);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _out = Native.bytes(_arena, 72);
            final int _status = Native.call("rm_gum_monte_carlo_adaptive", "ppplppdiplplpp", _model, MemorySegment.NULL, _inputs, (long) inputs.length, _rng, MemorySegment.NULL, p, significantDigits, _x, (long) _xwork.length, _values, (long) values.length, _out, _detail);
            Native.copyBack(_values, values);
            _cb.rethrow();
            Native.check(_status, _detail);
            return Native.result(_out);
        }
    }

    /**
     * Propagate independent inputs through a C model; work buffers retain core mutations on error.
     *
     * @param model the model; it must not keep the array
     * @param inputs the input distributions
     * @param rng the source of random bits
     * @param p the input p
     * @param significantDigits a count
     * @param values the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static McResultF32 monteCarloAdaptive(final ModelF32 model, final DistributionF32[] inputs, final RandomSource rng, final float p, final int significantDigits, final float[] values) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final Callbacks _cb = new Callbacks();
            final MemorySegment _model = _cb.modelF32(_arena, model);
            final MemorySegment _inputs = Native.in(_arena, inputs);
            final MemorySegment _rng = _cb.random(_arena, rng);
            final float[] _xwork = new float[inputs.length];
            final MemorySegment _x = Native.in(_arena, _xwork);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _out = Native.bytes(_arena, 48);
            final int _status = Native.call("rm_gum_monte_carlo_adaptive_f32", "ppplppfiplplpp", _model, MemorySegment.NULL, _inputs, (long) inputs.length, _rng, MemorySegment.NULL, p, significantDigits, _x, (long) _xwork.length, _values, (long) values.length, _out, _detail);
            Native.copyBack(_values, values);
            _cb.rethrow();
            Native.check(_status, _detail);
            return Native.resultF32(_out);
        }
    }

    /**
     * Evaluate a dual callback for all input sensitivity coefficients.
     *
     * @param model the model on dual or jet coefficients
     * @param x the values
     * @param c the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double sensitivityCoefficients(final TaylorModel model, final double[] x, final double[] c) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final Callbacks _cb = new Callbacks();
            final MemorySegment _model = _cb.taylor(_arena, model, 1);
            final MemorySegment _x = Native.in(_arena, x);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_sensitivity_coefficients", "ppplplpp", _model, MemorySegment.NULL, _x, (long) x.length, _c, (long) c.length, _out, _detail);
            Native.copyBack(_c, c);
            _cb.rethrow();
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Evaluate a dual callback for all input sensitivity coefficients.
     *
     * @param model the model on dual or jet coefficients
     * @param x the values
     * @param c the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float sensitivityCoefficients(final TaylorModelF32 model, final float[] x, final float[] c) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final Callbacks _cb = new Callbacks();
            final MemorySegment _model = _cb.taylorF32(_arena, model, 1);
            final MemorySegment _x = Native.in(_arena, x);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_sensitivity_coefficients_f32", "ppplplpp", _model, MemorySegment.NULL, _x, (long) x.length, _c, (long) c.length, _out, _detail);
            Native.copyBack(_c, c);
            _cb.rethrow();
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Evaluate a jet callback, writing ten derivative fields in Rust field order.
     *
     * @param model the model on dual or jet coefficients
     * @param x the values
     * @param i a count or an index
     * @param j a count or an index
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double mixedDerivatives(final TaylorModel model, final double[] x, final int i, final int j) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final Callbacks _cb = new Callbacks();
            final MemorySegment _model = _cb.taylor(_arena, model, 9);
            final MemorySegment _x = Native.in(_arena, x);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_mixed_derivatives", "ppplllpp", _model, MemorySegment.NULL, _x, (long) x.length, (long) Native.size(i, "i"), (long) Native.size(j, "j"), _out, _detail);
            _cb.rethrow();
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Evaluate a jet callback, writing ten derivative fields in Rust field order.
     *
     * @param model the model on dual or jet coefficients
     * @param x the values
     * @param i a count or an index
     * @param j a count or an index
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float mixedDerivatives(final TaylorModelF32 model, final float[] x, final int i, final int j) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final Callbacks _cb = new Callbacks();
            final MemorySegment _model = _cb.taylorF32(_arena, model, 9);
            final MemorySegment _x = Native.in(_arena, x);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_mixed_derivatives_f32", "ppplllpp", _model, MemorySegment.NULL, _x, (long) x.length, (long) Native.size(i, "i"), (long) Native.size(j, "j"), _out, _detail);
            _cb.rethrow();
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Coverage factor trapezoidal.
     *
     * @param p the input p
     * @param beta the input beta
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double coverageFactorTrapezoidal(final double p, final double beta) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_coverage_factor_trapezoidal", "ddpp", p, beta, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Coverage factor trapezoidal.
     *
     * @param p the input p
     * @param beta the input beta
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float coverageFactorTrapezoidal(final float p, final float beta) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_coverage_factor_trapezoidal_f32", "ffpp", p, beta, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Coverage probability trapezoidal.
     *
     * @param k the input k
     * @param beta the input beta
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double coverageProbabilityTrapezoidal(final double k, final double beta) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_coverage_probability_trapezoidal", "ddpp", k, beta, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Coverage probability trapezoidal.
     *
     * @param k the input k
     * @param beta the input beta
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float coverageProbabilityTrapezoidal(final float k, final float beta) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_coverage_probability_trapezoidal_f32", "ffpp", k, beta, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Coverage factor arcsine.
     *
     * @param p the input p
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double coverageFactorArcsine(final double p) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_coverage_factor_arcsine", "dpp", p, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Coverage factor arcsine.
     *
     * @param p the input p
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float coverageFactorArcsine(final float p) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_coverage_factor_arcsine_f32", "fpp", p, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Type b rectangular.
     *
     * @param halfWidth the input half width
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double typeBRectangular(final double halfWidth) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_b_rectangular", "dpp", halfWidth, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Type b rectangular.
     *
     * @param halfWidth the input half width
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float typeBRectangular(final float halfWidth) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_b_rectangular_f32", "fpp", halfWidth, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Type b triangular.
     *
     * @param halfWidth the input half width
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double typeBTriangular(final double halfWidth) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_b_triangular", "dpp", halfWidth, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Type b triangular.
     *
     * @param halfWidth the input half width
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float typeBTriangular(final float halfWidth) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_b_triangular_f32", "fpp", halfWidth, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Type b arcsine.
     *
     * @param halfWidth the input half width
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double typeBArcsine(final double halfWidth) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_b_arcsine", "dpp", halfWidth, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Type b arcsine.
     *
     * @param halfWidth the input half width
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float typeBArcsine(final float halfWidth) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_b_arcsine_f32", "fpp", halfWidth, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Type b trapezoidal.
     *
     * @param halfWidth the input half width
     * @param beta the input beta
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double typeBTrapezoidal(final double halfWidth, final double beta) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_b_trapezoidal", "ddpp", halfWidth, beta, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Type b trapezoidal.
     *
     * @param halfWidth the input half width
     * @param beta the input beta
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float typeBTrapezoidal(final float halfWidth, final float beta) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_b_trapezoidal_f32", "ffpp", halfWidth, beta, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Type b curvilinear trapezoidal.
     *
     * @param halfWidth the input half width
     * @param d the input d
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double typeBCurvilinearTrapezoidal(final double halfWidth, final double d) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_b_curvilinear_trapezoidal", "ddpp", halfWidth, d, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Type b curvilinear trapezoidal.
     *
     * @param halfWidth the input half width
     * @param d the input d
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float typeBCurvilinearTrapezoidal(final float halfWidth, final float d) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_b_curvilinear_trapezoidal_f32", "ffpp", halfWidth, d, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Relative uncertainty power model.
     *
     * @param p the values
     * @param x the values
     * @param u the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double relativeUncertaintyPowerModel(final double[] p, final double[] x, final double[] u) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _p = Native.in(_arena, p);
            final MemorySegment _x = Native.in(_arena, x);
            final MemorySegment _u = Native.in(_arena, u);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_relative_uncertainty_power_model", "plplplpp", _p, (long) p.length, _x, (long) x.length, _u, (long) u.length, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Relative uncertainty power model.
     *
     * @param p the values
     * @param x the values
     * @param u the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float relativeUncertaintyPowerModel(final float[] p, final float[] x, final float[] u) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _p = Native.in(_arena, p);
            final MemorySegment _x = Native.in(_arena, x);
            final MemorySegment _u = Native.in(_arena, u);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_relative_uncertainty_power_model_f32", "plplplpp", _p, (long) p.length, _x, (long) x.length, _u, (long) u.length, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Type a covariance of means.
     *
     * @param x the values
     * @param y the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double typeACovarianceOfMeans(final double[] x, final double[] y) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _x = Native.in(_arena, x);
            final MemorySegment _y = Native.in(_arena, y);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_a_covariance_of_means", "plplpp", _x, (long) x.length, _y, (long) y.length, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Type a covariance of means.
     *
     * @param x the values
     * @param y the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float typeACovarianceOfMeans(final float[] x, final float[] y) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _x = Native.in(_arena, x);
            final MemorySegment _y = Native.in(_arena, y);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_a_covariance_of_means_f32", "plplpp", _x, (long) x.length, _y, (long) y.length, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Type a correlation.
     *
     * @param x the values
     * @param y the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double typeACorrelation(final double[] x, final double[] y) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _x = Native.in(_arena, x);
            final MemorySegment _y = Native.in(_arena, y);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_a_correlation", "plplpp", _x, (long) x.length, _y, (long) y.length, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Type a correlation.
     *
     * @param x the values
     * @param y the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float typeACorrelation(final float[] x, final float[] y) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _x = Native.in(_arena, x);
            final MemorySegment _y = Native.in(_arena, y);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_a_correlation_f32", "plplpp", _x, (long) x.length, _y, (long) y.length, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Coverage region probability; delegates to the core.
     *
     * @param k the input k
     * @param m a count
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double coverageRegionProbability(final double k, final int m) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_coverage_region_probability", "dipp", k, m, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Coverage region probability; delegates to the core.
     *
     * @param k the input k
     * @param m a count
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float coverageRegionProbability(final float k, final int m) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_coverage_region_probability_f32", "fipp", k, m, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Coverage region factor; delegates to the core.
     *
     * @param p the input p
     * @param m a count
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double coverageRegionFactor(final double p, final int m) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_coverage_region_factor", "dipp", p, m, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Coverage region factor; delegates to the core.
     *
     * @param p the input p
     * @param m a count
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float coverageRegionFactor(final float p, final int m) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_coverage_region_factor_f32", "fipp", p, m, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Uncertainty contributions; delegates to the core.
     *
     * @param c the values
     * @param u the values
     * @param contributions the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double uncertaintyContributions(final double[] c, final double[] u, final double[] contributions) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _u = Native.in(_arena, u);
            final MemorySegment _contributions = Native.in(_arena, contributions);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_uncertainty_contributions", "plplplpp", _c, (long) c.length, _u, (long) u.length, _contributions, (long) contributions.length, _out, _detail);
            Native.copyBack(_contributions, contributions);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Uncertainty contributions; delegates to the core.
     *
     * @param c the values
     * @param u the values
     * @param contributions the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float uncertaintyContributions(final float[] c, final float[] u, final float[] contributions) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _u = Native.in(_arena, u);
            final MemorySegment _contributions = Native.in(_arena, contributions);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_uncertainty_contributions_f32", "plplplpp", _c, (long) c.length, _u, (long) u.length, _contributions, (long) contributions.length, _out, _detail);
            Native.copyBack(_contributions, contributions);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Contribution shares; delegates to the core.
     *
     * @param c the values
     * @param u the values
     * @param contributions the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double contributionShares(final double[] c, final double[] u, final double[] contributions) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _u = Native.in(_arena, u);
            final MemorySegment _contributions = Native.in(_arena, contributions);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_contribution_shares", "plplplpp", _c, (long) c.length, _u, (long) u.length, _contributions, (long) contributions.length, _out, _detail);
            Native.copyBack(_contributions, contributions);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Contribution shares; delegates to the core.
     *
     * @param c the values
     * @param u the values
     * @param contributions the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float contributionShares(final float[] c, final float[] u, final float[] contributions) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _u = Native.in(_arena, u);
            final MemorySegment _contributions = Native.in(_arena, contributions);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_contribution_shares_f32", "plplplpp", _c, (long) c.length, _u, (long) u.length, _contributions, (long) contributions.length, _out, _detail);
            Native.copyBack(_contributions, contributions);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Output covariance; delegates to the core.
     *
     * @param c the values
     * @param m a count or an index
     * @param v the values
     * @param covariance the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static int outputCovariance(final double[] c, final int m, final double[] v, final double[] covariance) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _v = Native.in(_arena, v);
            final MemorySegment _covariance = Native.in(_arena, covariance);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_output_covariance", "pllplplpp", _c, (long) c.length, (long) Native.size(m, "m"), _v, (long) v.length, _covariance, (long) covariance.length, _out, _detail);
            Native.copyBack(_covariance, covariance);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /**
     * Output covariance; delegates to the core.
     *
     * @param c the values
     * @param m a count or an index
     * @param v the values
     * @param covariance the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static int outputCovariance(final float[] c, final int m, final float[] v, final float[] covariance) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _v = Native.in(_arena, v);
            final MemorySegment _covariance = Native.in(_arena, covariance);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_output_covariance_f32", "pllplplpp", _c, (long) c.length, (long) Native.size(m, "m"), _v, (long) v.length, _covariance, (long) covariance.length, _out, _detail);
            Native.copyBack(_covariance, covariance);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /**
     * Output correlation; delegates to the core.
     *
     * @param uY the values
     * @param m a count or an index
     * @param correlation the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static int outputCorrelation(final double[] uY, final int m, final double[] correlation) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _uY = Native.in(_arena, uY);
            final MemorySegment _correlation = Native.in(_arena, correlation);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_output_correlation", "pllplpp", _uY, (long) uY.length, (long) Native.size(m, "m"), _correlation, (long) correlation.length, _out, _detail);
            Native.copyBack(_correlation, correlation);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /**
     * Output correlation; delegates to the core.
     *
     * @param uY the values
     * @param m a count or an index
     * @param correlation the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static int outputCorrelation(final float[] uY, final int m, final float[] correlation) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _uY = Native.in(_arena, uY);
            final MemorySegment _correlation = Native.in(_arena, correlation);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_output_correlation_f32", "pllplpp", _uY, (long) uY.length, (long) Native.size(m, "m"), _correlation, (long) correlation.length, _out, _detail);
            Native.copyBack(_correlation, correlation);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /**
     * Type a evaluation; delegates to the core.
     *
     * @param values the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double typeAEvaluation(final double[] values) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_a_evaluation", "plpp", _values, (long) values.length, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Type a evaluation; delegates to the core.
     *
     * @param values the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float typeAEvaluation(final float[] values) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_type_a_evaluation_f32", "plpp", _values, (long) values.length, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Gum validation; delegates to the core.
     *
     * @param y the input y
     * @param uExpanded the input u expanded
     * @param low the input low
     * @param high the input high
     * @param uMc the input u mc
     * @param significantDigits a count
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double gumValidation(final double y, final double uExpanded, final double low, final double high, final double uMc, final int significantDigits) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_gum_validation", "dddddipp", y, uExpanded, low, high, uMc, significantDigits, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Gum validation; delegates to the core.
     *
     * @param y the input y
     * @param uExpanded the input u expanded
     * @param low the input low
     * @param high the input high
     * @param uMc the input u mc
     * @param significantDigits a count
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float gumValidation(final float y, final float uExpanded, final float low, final float high, final float uMc, final int significantDigits) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_gum_validation_f32", "fffffipp", y, uExpanded, low, high, uMc, significantDigits, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Mc multivariate summary; delegates to the core.
     *
     * @param values the values
     * @param m a count or an index
     * @param estimate the buffer; the library writes into it and the call copies it back
     * @param covariance the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static int mcMultivariateSummary(final double[] values, final int m, final double[] estimate, final double[] covariance) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _estimate = Native.in(_arena, estimate);
            final MemorySegment _covariance = Native.in(_arena, covariance);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_mc_multivariate_summary", "pllplplpp", _values, (long) values.length, (long) Native.size(m, "m"), _estimate, (long) estimate.length, _covariance, (long) covariance.length, _out, _detail);
            Native.copyBack(_estimate, estimate);
            Native.copyBack(_covariance, covariance);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /**
     * Mc multivariate summary; delegates to the core.
     *
     * @param values the values
     * @param m a count or an index
     * @param estimate the buffer; the library writes into it and the call copies it back
     * @param covariance the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static int mcMultivariateSummary(final float[] values, final int m, final float[] estimate, final float[] covariance) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _estimate = Native.in(_arena, estimate);
            final MemorySegment _covariance = Native.in(_arena, covariance);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_mc_multivariate_summary_f32", "pllplplpp", _values, (long) values.length, (long) Native.size(m, "m"), _estimate, (long) estimate.length, _covariance, (long) covariance.length, _out, _detail);
            Native.copyBack(_estimate, estimate);
            Native.copyBack(_covariance, covariance);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_INT, 0);
        }
    }

    /**
     * Mc coverage region factor; delegates to the core.
     *
     * @param values the values
     * @param m a count or an index
     * @param estimate the values
     * @param covariance the values
     * @param p the input p
     * @param work the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double mcCoverageRegionFactor(final double[] values, final int m, final double[] estimate, final double[] covariance, final double p, final double[] work) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _estimate = Native.in(_arena, estimate);
            final MemorySegment _covariance = Native.in(_arena, covariance);
            final MemorySegment _work = Native.in(_arena, work);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_mc_coverage_region_factor", "pllplpldplpp", _values, (long) values.length, (long) Native.size(m, "m"), _estimate, (long) estimate.length, _covariance, (long) covariance.length, p, _work, (long) work.length, _out, _detail);
            Native.copyBack(_work, work);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Mc coverage region factor; delegates to the core.
     *
     * @param values the values
     * @param m a count or an index
     * @param estimate the values
     * @param covariance the values
     * @param p the input p
     * @param work the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float mcCoverageRegionFactor(final float[] values, final int m, final float[] estimate, final float[] covariance, final float p, final float[] work) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _estimate = Native.in(_arena, estimate);
            final MemorySegment _covariance = Native.in(_arena, covariance);
            final MemorySegment _work = Native.in(_arena, work);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_mc_coverage_region_factor_f32", "pllplplfplpp", _values, (long) values.length, (long) Native.size(m, "m"), _estimate, (long) estimate.length, _covariance, (long) covariance.length, p, _work, (long) work.length, _out, _detail);
            Native.copyBack(_work, work);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Second order standard uncertainty; delegates to the core.
     *
     * @param model the model on dual or jet coefficients
     * @param x the values
     * @param u the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double secondOrderStandardUncertainty(final TaylorModel model, final double[] x, final double[] u) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final Callbacks _cb = new Callbacks();
            final MemorySegment _model = _cb.taylor(_arena, model, 9);
            final MemorySegment _x = Native.in(_arena, x);
            final MemorySegment _u = Native.in(_arena, u);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_second_order_standard_uncertainty", "ppplplpp", _model, MemorySegment.NULL, _x, (long) x.length, _u, (long) u.length, _out, _detail);
            _cb.rethrow();
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Second order standard uncertainty; delegates to the core.
     *
     * @param model the model on dual or jet coefficients
     * @param x the values
     * @param u the values
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float secondOrderStandardUncertainty(final TaylorModelF32 model, final float[] x, final float[] u) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final Callbacks _cb = new Callbacks();
            final MemorySegment _model = _cb.taylorF32(_arena, model, 9);
            final MemorySegment _x = Native.in(_arena, x);
            final MemorySegment _u = Native.in(_arena, u);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_second_order_standard_uncertainty_f32", "ppplplpp", _model, MemorySegment.NULL, _x, (long) x.length, _u, (long) u.length, _out, _detail);
            _cb.rethrow();
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Uncertainty budget; delegates to the core.
     *
     * @param model the model on dual or jet coefficients
     * @param x the values
     * @param u the values
     * @param nu the values
     * @param r the values
     * @param p the input p
     * @param c the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double uncertaintyBudget(final TaylorModel model, final double[] x, final double[] u, final double[] nu, final double[] r, final double p, final double[] c) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final Callbacks _cb = new Callbacks();
            final MemorySegment _model = _cb.taylor(_arena, model, 1);
            final MemorySegment _x = Native.in(_arena, x);
            final MemorySegment _u = Native.in(_arena, u);
            final MemorySegment _nu = Native.in(_arena, nu);
            final MemorySegment _r = Native.in(_arena, r);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_uncertainty_budget", "ppplplplpldplpp", _model, MemorySegment.NULL, _x, (long) x.length, _u, (long) u.length, _nu, (long) nu.length, _r, (long) r.length, p, _c, (long) c.length, _out, _detail);
            Native.copyBack(_c, c);
            _cb.rethrow();
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Uncertainty budget; delegates to the core.
     *
     * @param model the model on dual or jet coefficients
     * @param x the values
     * @param u the values
     * @param nu the values
     * @param r the values
     * @param p the input p
     * @param c the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float uncertaintyBudget(final TaylorModelF32 model, final float[] x, final float[] u, final float[] nu, final float[] r, final float p, final float[] c) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final Callbacks _cb = new Callbacks();
            final MemorySegment _model = _cb.taylorF32(_arena, model, 1);
            final MemorySegment _x = Native.in(_arena, x);
            final MemorySegment _u = Native.in(_arena, u);
            final MemorySegment _nu = Native.in(_arena, nu);
            final MemorySegment _r = Native.in(_arena, r);
            final MemorySegment _c = Native.in(_arena, c);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_uncertainty_budget_f32", "ppplplplplfplpp", _model, MemorySegment.NULL, _x, (long) x.length, _u, (long) u.length, _nu, (long) nu.length, _r, (long) r.length, p, _c, (long) c.length, _out, _detail);
            Native.copyBack(_c, c);
            _cb.rethrow();
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Monte carlo fixed correlated; delegates to the core.
     *
     * @param model the model; it must not keep the array
     * @param mean the values
     * @param v the values
     * @param rng the source of random bits
     * @param p the input p
     * @param work the buffer; the library writes into it and the call copies it back
     * @param values the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static McSummaryValues monteCarloFixedCorrelated(final Model model, final double[] mean, final double[] v, final RandomSource rng, final double p, final double[] work, final double[] values) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final Callbacks _cb = new Callbacks();
            final MemorySegment _model = _cb.model(_arena, model);
            final MemorySegment _mean = Native.in(_arena, mean);
            final MemorySegment _v = Native.in(_arena, v);
            final MemorySegment _rng = _cb.random(_arena, rng);
            final MemorySegment _work = Native.in(_arena, work);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _out = Native.bytes(_arena, 48);
            final int _status = Native.call("rm_gum_monte_carlo_fixed_correlated", "ppplplppdplplpp", _model, MemorySegment.NULL, _mean, (long) mean.length, _v, (long) v.length, _rng, MemorySegment.NULL, p, _work, (long) work.length, _values, (long) values.length, _out, _detail);
            Native.copyBack(_work, work);
            Native.copyBack(_values, values);
            _cb.rethrow();
            Native.check(_status, _detail);
            return Native.summary(_out, 0);
        }
    }

    /**
     * Monte carlo fixed correlated; delegates to the core.
     *
     * @param model the model; it must not keep the array
     * @param mean the values
     * @param v the values
     * @param rng the source of random bits
     * @param p the input p
     * @param work the buffer; the library writes into it and the call copies it back
     * @param values the buffer; the library writes into it and the call copies it back
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static McSummaryValuesF32 monteCarloFixedCorrelated(final ModelF32 model, final float[] mean, final float[] v, final RandomSource rng, final float p, final float[] work, final float[] values) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final Callbacks _cb = new Callbacks();
            final MemorySegment _model = _cb.modelF32(_arena, model);
            final MemorySegment _mean = Native.in(_arena, mean);
            final MemorySegment _v = Native.in(_arena, v);
            final MemorySegment _rng = _cb.random(_arena, rng);
            final MemorySegment _work = Native.in(_arena, work);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _out = Native.bytes(_arena, 24);
            final int _status = Native.call("rm_gum_monte_carlo_fixed_correlated_f32", "ppplplppfplplpp", _model, MemorySegment.NULL, _mean, (long) mean.length, _v, (long) v.length, _rng, MemorySegment.NULL, p, _work, (long) work.length, _values, (long) values.length, _out, _detail);
            Native.copyBack(_work, work);
            Native.copyBack(_values, values);
            _cb.rethrow();
            Native.check(_status, _detail);
            return Native.summaryF32(_out, 0);
        }
    }

    // conformity and comparison functions
    /** The decision rule of {@code conformityDecision}: simple acceptance, guard band (parameter w) or minimum probability (parameter p). */
    public enum Rule { SIMPLE_ACCEPTANCE, GUARD_BAND, MIN_PROBABILITY }

    /** The kind of a laboratory comparison score. */
    public enum Kind { EN, ZETA, Z, Z_PRIME }

    /** The class of a score. */
    public enum ScoreClass { SATISFACTORY, QUESTIONABLE, UNSATISFACTORY }

    /** A conformity decision with its conformity probability. */
    public record ConformityDecision(boolean accept, double probability) { }

    /** A conformity decision with its conformity probability, 32-bit form. */
    public record ConformityDecisionF32(boolean accept, float probability) { }


    /**
     * Probability that the true value is inside the tolerance.
     *
     * @param y the input y
     * @param u the input u
     * @param nu the input nu
     * @param lower the input lower
     * @param upper the input upper
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double conformityProbability(final double y, final double u, final double nu, final Double lower, final Double upper) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_conformity_probability", "dddddpp", y, u, nu, lower == null ? Double.NaN : lower, upper == null ? Double.NaN : upper, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Probability that the true value is inside the tolerance.
     *
     * @param y the input y
     * @param u the input u
     * @param nu the input nu
     * @param lower the input lower
     * @param upper the input upper
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float conformityProbability(final float y, final float u, final float nu, final Float lower, final Float upper) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 4);
            final int _status = Native.call("rm_gum_conformity_probability_f32", "fffffpp", y, u, nu, lower == null ? Float.NaN : lower, upper == null ? Float.NaN : upper, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Probability that the true value is outside the tolerance.
     *
     * @param y the input y
     * @param u the input u
     * @param nu the input nu
     * @param lower the input lower
     * @param upper the input upper
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double nonconformanceProbability(final double y, final double u, final double nu, final Double lower, final Double upper) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_nonconformance_probability", "dddddpp", y, u, nu, lower == null ? Double.NaN : lower, upper == null ? Double.NaN : upper, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Probability that the true value is outside the tolerance.
     *
     * @param y the input y
     * @param u the input u
     * @param nu the input nu
     * @param lower the input lower
     * @param upper the input upper
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float nonconformanceProbability(final float y, final float u, final float nu, final Float lower, final Float upper) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 4);
            final int _status = Native.call("rm_gum_nonconformance_probability_f32", "fffffpp", y, u, nu, lower == null ? Float.NaN : lower, upper == null ? Float.NaN : upper, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Acceptance limits for a minimum conformity probability.
     *
     * @param lower the input lower
     * @param upper the input upper
     * @param u the input u
     * @param minProbability the input minProbability
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double[] acceptanceLimits(final double lower, final double upper, final double u, final double minProbability) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 16);
            final int _status = Native.call("rm_gum_acceptance_limits", "ddddpp", lower, upper, u, minProbability, _out, _detail);
            Native.check(_status, _detail);
            return new double[] {_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), _out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1)};
        }
    }

    /**
     * Acceptance limits for a minimum conformity probability.
     *
     * @param lower the input lower
     * @param upper the input upper
     * @param u the input u
     * @param minProbability the input minProbability
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float[] acceptanceLimits(final float lower, final float upper, final float u, final float minProbability) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_acceptance_limits_f32", "ffffpp", lower, upper, u, minProbability, _out, _detail);
            Native.check(_status, _detail);
            return new float[] {_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), _out.getAtIndex(ValueLayout.JAVA_FLOAT, 1)};
        }
    }

    /**
     * Simple guard band width.
     *
     * @param expandedUncertainty the input expandedUncertainty
     * @param multiplier the input multiplier
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double guardBandSimple(final double expandedUncertainty, final double multiplier) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_guard_band_simple", "ddpp", expandedUncertainty, multiplier, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Simple guard band width.
     *
     * @param expandedUncertainty the input expandedUncertainty
     * @param multiplier the input multiplier
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float guardBandSimple(final float expandedUncertainty, final float multiplier) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 4);
            final int _status = Native.call("rm_gum_guard_band_simple_f32", "ffpp", expandedUncertainty, multiplier, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Acceptance limits from a guard band.
     *
     * @param lower the input lower
     * @param upper the input upper
     * @param w the input w
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double[] acceptanceLimitsGuarded(final double lower, final double upper, final double w) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 16);
            final int _status = Native.call("rm_gum_acceptance_limits_guarded", "dddpp", lower, upper, w, _out, _detail);
            Native.check(_status, _detail);
            return new double[] {_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), _out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1)};
        }
    }

    /**
     * Acceptance limits from a guard band.
     *
     * @param lower the input lower
     * @param upper the input upper
     * @param w the input w
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float[] acceptanceLimitsGuarded(final float lower, final float upper, final float w) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_acceptance_limits_guarded_f32", "fffpp", lower, upper, w, _out, _detail);
            Native.check(_status, _detail);
            return new float[] {_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), _out.getAtIndex(ValueLayout.JAVA_FLOAT, 1)};
        }
    }

    /**
     * Conformity decision under a decision rule.
     *
     * @param y the input y
     * @param u the input u
     * @param lower the input lower
     * @param upper the input upper
     * @param rule the input rule
     * @param parameter the input parameter
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static ConformityDecision conformityDecision(final double y, final double u, final Double lower, final Double upper, final Rule rule, final double parameter) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 4);
            final MemorySegment _prob = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_conformity_decision", "ddddidppp", y, u, lower == null ? Double.NaN : lower, upper == null ? Double.NaN : upper, rule.ordinal(), parameter, _out, _prob, _detail);
            Native.check(_status, _detail);
            return new ConformityDecision(_out.get(ValueLayout.JAVA_INT, 0) == 0, _prob.get(ValueLayout.JAVA_DOUBLE, 0));
        }
    }

    /**
     * Conformity decision under a decision rule.
     *
     * @param y the input y
     * @param u the input u
     * @param lower the input lower
     * @param upper the input upper
     * @param rule the input rule
     * @param parameter the input parameter
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static ConformityDecisionF32 conformityDecision(final float y, final float u, final Float lower, final Float upper, final Rule rule, final float parameter) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 4);
            final MemorySegment _prob = Native.bytes(_arena, 4);
            final int _status = Native.call("rm_gum_conformity_decision_f32", "ffffifppp", y, u, lower == null ? Float.NaN : lower, upper == null ? Float.NaN : upper, rule.ordinal(), parameter, _out, _prob, _detail);
            Native.check(_status, _detail);
            return new ConformityDecisionF32(_out.get(ValueLayout.JAVA_INT, 0) == 0, _prob.get(ValueLayout.JAVA_FLOAT, 0));
        }
    }

    /**
     * Measurement capability index.
     *
     * @param lower the input lower
     * @param upper the input upper
     * @param u the input u
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double measurementCapabilityIndex(final double lower, final double upper, final double u) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_measurement_capability_index", "dddpp", lower, upper, u, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Measurement capability index.
     *
     * @param lower the input lower
     * @param upper the input upper
     * @param u the input u
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float measurementCapabilityIndex(final float lower, final float upper, final float u) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 4);
            final int _status = Native.call("rm_gum_measurement_capability_index_f32", "fffpp", lower, upper, u, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Test uncertainty ratio.
     *
     * @param lower the input lower
     * @param upper the input upper
     * @param expandedUncertainty the input expandedUncertainty
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double testUncertaintyRatio(final double lower, final double upper, final double expandedUncertainty) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_test_uncertainty_ratio", "dddpp", lower, upper, expandedUncertainty, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Test uncertainty ratio.
     *
     * @param lower the input lower
     * @param upper the input upper
     * @param expandedUncertainty the input expandedUncertainty
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float testUncertaintyRatio(final float lower, final float upper, final float expandedUncertainty) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 4);
            final int _status = Native.call("rm_gum_test_uncertainty_ratio_f32", "fffpp", lower, upper, expandedUncertainty, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Consumer risk.
     *
     * @param y0 the input y0
     * @param u0 the input u0
     * @param lower the input lower
     * @param upper the input upper
     * @param aLower the input aLower
     * @param aUpper the input aUpper
     * @param uM the input uM
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double consumerRisk(final double y0, final double u0, final Double lower, final Double upper, final Double aLower, final Double aUpper, final double uM) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_consumer_risk", "dddddddpp", y0, u0, lower == null ? Double.NaN : lower, upper == null ? Double.NaN : upper, aLower == null ? Double.NaN : aLower, aUpper == null ? Double.NaN : aUpper, uM, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Consumer risk.
     *
     * @param y0 the input y0
     * @param u0 the input u0
     * @param lower the input lower
     * @param upper the input upper
     * @param aLower the input aLower
     * @param aUpper the input aUpper
     * @param uM the input uM
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float consumerRisk(final float y0, final float u0, final Float lower, final Float upper, final Float aLower, final Float aUpper, final float uM) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 4);
            final int _status = Native.call("rm_gum_consumer_risk_f32", "fffffffpp", y0, u0, lower == null ? Float.NaN : lower, upper == null ? Float.NaN : upper, aLower == null ? Float.NaN : aLower, aUpper == null ? Float.NaN : aUpper, uM, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Producer risk.
     *
     * @param y0 the input y0
     * @param u0 the input u0
     * @param lower the input lower
     * @param upper the input upper
     * @param aLower the input aLower
     * @param aUpper the input aUpper
     * @param uM the input uM
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double producerRisk(final double y0, final double u0, final Double lower, final Double upper, final Double aLower, final Double aUpper, final double uM) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_producer_risk", "dddddddpp", y0, u0, lower == null ? Double.NaN : lower, upper == null ? Double.NaN : upper, aLower == null ? Double.NaN : aLower, aUpper == null ? Double.NaN : aUpper, uM, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Producer risk.
     *
     * @param y0 the input y0
     * @param u0 the input u0
     * @param lower the input lower
     * @param upper the input upper
     * @param aLower the input aLower
     * @param aUpper the input aUpper
     * @param uM the input uM
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float producerRisk(final float y0, final float u0, final Float lower, final Float upper, final Float aLower, final Float aUpper, final float uM) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 4);
            final int _status = Native.call("rm_gum_producer_risk_f32", "fffffffpp", y0, u0, lower == null ? Float.NaN : lower, upper == null ? Float.NaN : upper, aLower == null ? Float.NaN : aLower, aUpper == null ? Float.NaN : aUpper, uM, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * En number from expanded uncertainties.
     *
     * @param x the input x
     * @param expandedUX the input expandedUX
     * @param xRef the input xRef
     * @param expandedURef the input expandedURef
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double enNumber(final double x, final double expandedUX, final double xRef, final double expandedURef) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_en_number", "ddddpp", x, expandedUX, xRef, expandedURef, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * En number from expanded uncertainties.
     *
     * @param x the input x
     * @param expandedUX the input expandedUX
     * @param xRef the input xRef
     * @param expandedURef the input expandedURef
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float enNumber(final float x, final float expandedUX, final float xRef, final float expandedURef) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 4);
            final int _status = Native.call("rm_gum_en_number_f32", "ffffpp", x, expandedUX, xRef, expandedURef, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Zeta score.
     *
     * @param x the input x
     * @param uX the input uX
     * @param xRef the input xRef
     * @param uRef the input uRef
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double zetaScore(final double x, final double uX, final double xRef, final double uRef) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_zeta_score", "ddddpp", x, uX, xRef, uRef, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Zeta score.
     *
     * @param x the input x
     * @param uX the input uX
     * @param xRef the input xRef
     * @param uRef the input uRef
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float zetaScore(final float x, final float uX, final float xRef, final float uRef) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 4);
            final int _status = Native.call("rm_gum_zeta_score_f32", "ffffpp", x, uX, xRef, uRef, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Z score.
     *
     * @param x the input x
     * @param assigned the input assigned
     * @param sigmaPt the input sigmaPt
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double zScore(final double x, final double assigned, final double sigmaPt) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_z_score", "dddpp", x, assigned, sigmaPt, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Z score.
     *
     * @param x the input x
     * @param assigned the input assigned
     * @param sigmaPt the input sigmaPt
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float zScore(final float x, final float assigned, final float sigmaPt) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 4);
            final int _status = Native.call("rm_gum_z_score_f32", "fffpp", x, assigned, sigmaPt, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Z prime score.
     *
     * @param x the input x
     * @param assigned the input assigned
     * @param sigmaPt the input sigmaPt
     * @param uAssigned the input uAssigned
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double zPrimeScore(final double x, final double assigned, final double sigmaPt, final double uAssigned) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 8);
            final int _status = Native.call("rm_gum_z_prime_score", "ddddpp", x, assigned, sigmaPt, uAssigned, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Z prime score.
     *
     * @param x the input x
     * @param assigned the input assigned
     * @param sigmaPt the input sigmaPt
     * @param uAssigned the input uAssigned
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float zPrimeScore(final float x, final float assigned, final float sigmaPt, final float uAssigned) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 4);
            final int _status = Native.call("rm_gum_z_prime_score_f32", "ffffpp", x, assigned, sigmaPt, uAssigned, _out, _detail);
            Native.check(_status, _detail);
            return _out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Class of a score.
     *
     * @param score the input score
     * @param kind the input kind
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static ScoreClass scoreClass(final double score, final Kind kind) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 4);
            final int _status = Native.call("rm_gum_score_class", "dipp", score, kind.ordinal(), _out, _detail);
            Native.check(_status, _detail);
            return ScoreClass.values()[_out.get(ValueLayout.JAVA_INT, 0)];
        }
    }

    /**
     * Class of a score.
     *
     * @param score the input score
     * @param kind the input kind
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static ScoreClass scoreClass(final float score, final Kind kind) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 4);
            final int _status = Native.call("rm_gum_score_class_f32", "fipp", score, kind.ordinal(), _out, _detail);
            Native.check(_status, _detail);
            return ScoreClass.values()[_out.get(ValueLayout.JAVA_INT, 0)];
        }
    }

    /**
     * Degree of equivalence: d, u_d and 2 u_d.
     *
     * @param x the input x
     * @param uX the input uX
     * @param xRef the input xRef
     * @param uRef the input uRef
     * @param covariance the input covariance
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double[] degreeOfEquivalence(final double x, final double uX, final double xRef, final double uRef, final double covariance) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 24);
            final int _status = Native.call("rm_gum_degree_of_equivalence", "dddddpp", x, uX, xRef, uRef, covariance, _out, _detail);
            Native.check(_status, _detail);
            return new double[] {_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), _out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1), _out.getAtIndex(ValueLayout.JAVA_DOUBLE, 2)};
        }
    }

    /**
     * Degree of equivalence: d, u_d and 2 u_d.
     *
     * @param x the input x
     * @param uX the input uX
     * @param xRef the input xRef
     * @param uRef the input uRef
     * @param covariance the input covariance
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float[] degreeOfEquivalence(final float x, final float uX, final float xRef, final float uRef, final float covariance) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 12);
            final int _status = Native.call("rm_gum_degree_of_equivalence_f32", "fffffpp", x, uX, xRef, uRef, covariance, _out, _detail);
            Native.check(_status, _detail);
            return new float[] {_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), _out.getAtIndex(ValueLayout.JAVA_FLOAT, 1), _out.getAtIndex(ValueLayout.JAVA_FLOAT, 2)};
        }
    }

    /**
     * Pairwise degree of equivalence: d, u_d and 2 u_d.
     *
     * @param xI the input xI
     * @param uI the input uI
     * @param xJ the input xJ
     * @param uJ the input uJ
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double[] pairwiseDegreeOfEquivalence(final double xI, final double uI, final double xJ, final double uJ) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 24);
            final int _status = Native.call("rm_gum_pairwise_degree_of_equivalence", "ddddpp", xI, uI, xJ, uJ, _out, _detail);
            Native.check(_status, _detail);
            return new double[] {_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), _out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1), _out.getAtIndex(ValueLayout.JAVA_DOUBLE, 2)};
        }
    }

    /**
     * Pairwise degree of equivalence: d, u_d and 2 u_d.
     *
     * @param xI the input xI
     * @param uI the input uI
     * @param xJ the input xJ
     * @param uJ the input uJ
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float[] pairwiseDegreeOfEquivalence(final float xI, final float uI, final float xJ, final float uJ) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _out = Native.bytes(_arena, 12);
            final int _status = Native.call("rm_gum_pairwise_degree_of_equivalence_f32", "ffffpp", xI, uI, xJ, uJ, _out, _detail);
            Native.check(_status, _detail);
            return new float[] {_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), _out.getAtIndex(ValueLayout.JAVA_FLOAT, 1), _out.getAtIndex(ValueLayout.JAVA_FLOAT, 2)};
        }
    }

    /**
     * Degree of equivalence to the weighted mean: d, u_d and 2 u_d.
     *
     * @param values the input values
     * @param uncertainties the input uncertainties
     * @param i the input i
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double[] degreeOfEquivalenceToWeightedMean(final double[] values, final double[] uncertainties, final long i) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _uncertainties = Native.in(_arena, uncertainties);
            final MemorySegment _out = Native.bytes(_arena, 24);
            final int _status = Native.call("rm_gum_degree_of_equivalence_to_weighted_mean", "plpllpp", _values, (long) values.length, _uncertainties, (long) uncertainties.length, i, _out, _detail);
            Native.check(_status, _detail);
            return new double[] {_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), _out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1), _out.getAtIndex(ValueLayout.JAVA_DOUBLE, 2)};
        }
    }

    /**
     * Degree of equivalence to the weighted mean: d, u_d and 2 u_d.
     *
     * @param values the input values
     * @param uncertainties the input uncertainties
     * @param i the input i
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float[] degreeOfEquivalenceToWeightedMean(final float[] values, final float[] uncertainties, final long i) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _uncertainties = Native.in(_arena, uncertainties);
            final MemorySegment _out = Native.bytes(_arena, 12);
            final int _status = Native.call("rm_gum_degree_of_equivalence_to_weighted_mean_f32", "plpllpp", _values, (long) values.length, _uncertainties, (long) uncertainties.length, i, _out, _detail);
            Native.check(_status, _detail);
            return new float[] {_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), _out.getAtIndex(ValueLayout.JAVA_FLOAT, 1), _out.getAtIndex(ValueLayout.JAVA_FLOAT, 2)};
        }
    }

    /**
     * Consistency chi square: chi square, degrees of freedom and p.
     *
     * @param values the input values
     * @param uncertainties the input uncertainties
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double[] consistencyChiSquare(final double[] values, final double[] uncertainties) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _uncertainties = Native.in(_arena, uncertainties);
            final MemorySegment _out = Native.bytes(_arena, 24);
            final int _status = Native.call("rm_gum_consistency_chi_square", "plplpp", _values, (long) values.length, _uncertainties, (long) uncertainties.length, _out, _detail);
            Native.check(_status, _detail);
            return new double[] {_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), _out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1), _out.getAtIndex(ValueLayout.JAVA_DOUBLE, 2)};
        }
    }

    /**
     * Consistency chi square: chi square, degrees of freedom and p.
     *
     * @param values the input values
     * @param uncertainties the input uncertainties
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float[] consistencyChiSquare(final float[] values, final float[] uncertainties) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _uncertainties = Native.in(_arena, uncertainties);
            final MemorySegment _out = Native.bytes(_arena, 12);
            final int _status = Native.call("rm_gum_consistency_chi_square_f32", "plplpp", _values, (long) values.length, _uncertainties, (long) uncertainties.length, _out, _detail);
            Native.check(_status, _detail);
            return new float[] {_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), _out.getAtIndex(ValueLayout.JAVA_FLOAT, 1), _out.getAtIndex(ValueLayout.JAVA_FLOAT, 2)};
        }
    }

    /**
     * DerSimonian-Laird consensus: mean, its uncertainty and tau squared.
     *
     * @param values the input values
     * @param uncertainties the input uncertainties
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double[] consensusDersimonianLaird(final double[] values, final double[] uncertainties) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _uncertainties = Native.in(_arena, uncertainties);
            final MemorySegment _out = Native.bytes(_arena, 24);
            final int _status = Native.call("rm_gum_consensus_dersimonian_laird", "plplpp", _values, (long) values.length, _uncertainties, (long) uncertainties.length, _out, _detail);
            Native.check(_status, _detail);
            return new double[] {_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), _out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1), _out.getAtIndex(ValueLayout.JAVA_DOUBLE, 2)};
        }
    }

    /**
     * DerSimonian-Laird consensus: mean, its uncertainty and tau squared.
     *
     * @param values the input values
     * @param uncertainties the input uncertainties
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float[] consensusDersimonianLaird(final float[] values, final float[] uncertainties) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _uncertainties = Native.in(_arena, uncertainties);
            final MemorySegment _out = Native.bytes(_arena, 12);
            final int _status = Native.call("rm_gum_consensus_dersimonian_laird_f32", "plplpp", _values, (long) values.length, _uncertainties, (long) uncertainties.length, _out, _detail);
            Native.check(_status, _detail);
            return new float[] {_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), _out.getAtIndex(ValueLayout.JAVA_FLOAT, 1), _out.getAtIndex(ValueLayout.JAVA_FLOAT, 2)};
        }
    }

    /**
     * Mandel-Paule consensus: mean, its uncertainty and tau squared.
     *
     * @param values the input values
     * @param uncertainties the input uncertainties
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static double[] consensusMandelPaule(final double[] values, final double[] uncertainties) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _uncertainties = Native.in(_arena, uncertainties);
            final MemorySegment _out = Native.bytes(_arena, 24);
            final int _status = Native.call("rm_gum_consensus_mandel_paule", "plplpp", _values, (long) values.length, _uncertainties, (long) uncertainties.length, _out, _detail);
            Native.check(_status, _detail);
            return new double[] {_out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), _out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1), _out.getAtIndex(ValueLayout.JAVA_DOUBLE, 2)};
        }
    }

    /**
     * Mandel-Paule consensus: mean, its uncertainty and tau squared.
     *
     * @param values the input values
     * @param uncertainties the input uncertainties
     * @return the result
     * @throws GumException when the library rejects the input
     */
    public static float[] consensusMandelPaule(final float[] values, final float[] uncertainties) {
        try (Arena _arena = Arena.ofConfined()) {
            final MemorySegment _detail = Native.detail(_arena);
            final MemorySegment _values = Native.in(_arena, values);
            final MemorySegment _uncertainties = Native.in(_arena, uncertainties);
            final MemorySegment _out = Native.bytes(_arena, 12);
            final int _status = Native.call("rm_gum_consensus_mandel_paule_f32", "plplpp", _values, (long) values.length, _uncertainties, (long) uncertainties.length, _out, _detail);
            Native.check(_status, _detail);
            return new float[] {_out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), _out.getAtIndex(ValueLayout.JAVA_FLOAT, 1), _out.getAtIndex(ValueLayout.JAVA_FLOAT, 2)};
        }
    }
}
