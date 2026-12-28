// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_gum.h.

import CRiceMathGum

extension Gum {
    /// Calls `rm_gum_normal_cdf`; throws `GumError` on a rejected input.
    public static func normalCdf(z: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_normal_cdf(z, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_normal_cdf_f32`; throws `GumError` on a rejected input.
    public static func normalCdf(z: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_normal_cdf_f32(z, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_normal_quantile`; throws `GumError` on a rejected input.
    public static func normalQuantile(p: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_normal_quantile(p, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_normal_quantile_f32`; throws `GumError` on a rejected input.
    public static func normalQuantile(p: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_normal_quantile_f32(p, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_student_t_cdf`; throws `GumError` on a rejected input.
    public static func studentTCdf(t: Double, nu: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_student_t_cdf(t, nu, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_student_t_cdf_f32`; throws `GumError` on a rejected input.
    public static func studentTCdf(t: Float, nu: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_student_t_cdf_f32(t, nu, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_student_t_quantile`; throws `GumError` on a rejected input.
    public static func studentTQuantile(p: Double, nu: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_student_t_quantile(p, nu, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_student_t_quantile_f32`; throws `GumError` on a rejected input.
    public static func studentTQuantile(p: Float, nu: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_student_t_quantile_f32(p, nu, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_coverage_factor`; throws `GumError` on a rejected input.
    public static func coverageFactor(p: Double, nu: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_coverage_factor(p, nu, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_coverage_factor_f32`; throws `GumError` on a rejected input.
    public static func coverageFactor(p: Float, nu: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_coverage_factor_f32(p, nu, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_expanded_uncertainty`; throws `GumError` on a rejected input.
    public static func expandedUncertainty(uC: Double, p: Double, nu: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_expanded_uncertainty(uC, p, nu, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_expanded_uncertainty_f32`; throws `GumError` on a rejected input.
    public static func expandedUncertainty(uC: Float, p: Float, nu: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_expanded_uncertainty_f32(uC, p, nu, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_coverage_probability`; throws `GumError` on a rejected input.
    public static func coverageProbability(k: Double, nu: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_coverage_probability(k, nu, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_coverage_probability_f32`; throws `GumError` on a rejected input.
    public static func coverageProbability(k: Float, nu: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_coverage_probability_f32(k, nu, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_b_degrees_of_freedom`; throws `GumError` on a rejected input.
    public static func typeBDegreesOfFreedom(relativeUncertainty: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_type_b_degrees_of_freedom(relativeUncertainty, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_b_degrees_of_freedom_f32`; throws `GumError` on a rejected input.
    public static func typeBDegreesOfFreedom(relativeUncertainty: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_type_b_degrees_of_freedom_f32(relativeUncertainty, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_combined_standard_uncertainty`; throws `GumError` on a rejected input.
    public static func combinedStandardUncertainty(c: [Double], u: [Double]) throws -> Double {
        let cLen = c.count
        let uLen = u.count
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_combined_standard_uncertainty(c, cLen, u, uLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_combined_standard_uncertainty_f32`; throws `GumError` on a rejected input.
    public static func combinedStandardUncertainty(c: [Float], u: [Float]) throws -> Float {
        let cLen = c.count
        let uLen = u.count
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_combined_standard_uncertainty_f32(c, cLen, u, uLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_combined_standard_uncertainty_correlated`; throws `GumError` on a rejected input.
    public static func combinedStandardUncertaintyCorrelated(c: [Double], u: [Double], r: [Double]) throws -> Double {
        let cLen = c.count
        let uLen = u.count
        let rLen = r.count
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_combined_standard_uncertainty_correlated(c, cLen, u, uLen, r, rLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_combined_standard_uncertainty_correlated_f32`; throws `GumError` on a rejected input.
    public static func combinedStandardUncertaintyCorrelated(c: [Float], u: [Float], r: [Float]) throws -> Float {
        let cLen = c.count
        let uLen = u.count
        let rLen = r.count
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_combined_standard_uncertainty_correlated_f32(c, cLen, u, uLen, r, rLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_combined_standard_uncertainty_covariance`; throws `GumError` on a rejected input.
    public static func combinedStandardUncertaintyCovariance(c: [Double], v: [Double]) throws -> Double {
        let cLen = c.count
        let vLen = v.count
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_combined_standard_uncertainty_covariance(c, cLen, v, vLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_combined_standard_uncertainty_covariance_f32`; throws `GumError` on a rejected input.
    public static func combinedStandardUncertaintyCovariance(c: [Float], v: [Float]) throws -> Float {
        let cLen = c.count
        let vLen = v.count
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_combined_standard_uncertainty_covariance_f32(c, cLen, v, vLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_effective_degrees_of_freedom`; throws `GumError` on a rejected input.
    public static func effectiveDegreesOfFreedom(c: [Double], u: [Double], nu: [Double]) throws -> Double {
        let cLen = c.count
        let uLen = u.count
        let nuLen = nu.count
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_effective_degrees_of_freedom(c, cLen, u, uLen, nu, nuLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_effective_degrees_of_freedom_f32`; throws `GumError` on a rejected input.
    public static func effectiveDegreesOfFreedom(c: [Float], u: [Float], nu: [Float]) throws -> Float {
        let cLen = c.count
        let uLen = u.count
        let nuLen = nu.count
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_effective_degrees_of_freedom_f32(c, cLen, u, uLen, nu, nuLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_uniform_open`; throws `GumError` on a rejected input.
    public static func uniformOpen(bits: UInt64) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_uniform_open(bits, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_uniform_open_f32`; throws `GumError` on a rejected input.
    public static func uniformOpenFloat(bits: UInt64) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_uniform_open_f32(bits, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_mc_summary`; throws `GumError` on a rejected input.
    public static func mcSummary(values: inout [Double], p: Double) throws -> McSummaryValues {
        let valuesLen = values.count
        var detail = rm_gum_error_detail()
        var out = rm_gum_mc_summary_values()
        let status = rm_gum_mc_summary(&values, valuesLen, p, &out, &detail)
        try check(status, detail)
        return McSummaryValues(out)
    }

    /// Calls `rm_gum_mc_summary_f32`; throws `GumError` on a rejected input.
    public static func mcSummary(values: inout [Float], p: Float) throws -> McSummaryValuesFloat {
        let valuesLen = values.count
        var detail = rm_gum_error_detail()
        var out = rm_gum_mc_summary_values_f32()
        let status = rm_gum_mc_summary_f32(&values, valuesLen, p, &out, &detail)
        try check(status, detail)
        return McSummaryValuesFloat(out)
    }

    /// Calls `rm_gum_coverage_factor_trapezoidal`; throws `GumError` on a rejected input.
    public static func coverageFactorTrapezoidal(p: Double, beta: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_coverage_factor_trapezoidal(p, beta, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_coverage_factor_trapezoidal_f32`; throws `GumError` on a rejected input.
    public static func coverageFactorTrapezoidal(p: Float, beta: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_coverage_factor_trapezoidal_f32(p, beta, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_coverage_probability_trapezoidal`; throws `GumError` on a rejected input.
    public static func coverageProbabilityTrapezoidal(k: Double, beta: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_coverage_probability_trapezoidal(k, beta, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_coverage_probability_trapezoidal_f32`; throws `GumError` on a rejected input.
    public static func coverageProbabilityTrapezoidal(k: Float, beta: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_coverage_probability_trapezoidal_f32(k, beta, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_coverage_factor_arcsine`; throws `GumError` on a rejected input.
    public static func coverageFactorArcsine(p: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_coverage_factor_arcsine(p, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_coverage_factor_arcsine_f32`; throws `GumError` on a rejected input.
    public static func coverageFactorArcsine(p: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_coverage_factor_arcsine_f32(p, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_b_rectangular`; throws `GumError` on a rejected input.
    public static func typeBRectangular(halfWidth: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_type_b_rectangular(halfWidth, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_b_rectangular_f32`; throws `GumError` on a rejected input.
    public static func typeBRectangular(halfWidth: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_type_b_rectangular_f32(halfWidth, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_b_triangular`; throws `GumError` on a rejected input.
    public static func typeBTriangular(halfWidth: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_type_b_triangular(halfWidth, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_b_triangular_f32`; throws `GumError` on a rejected input.
    public static func typeBTriangular(halfWidth: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_type_b_triangular_f32(halfWidth, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_b_arcsine`; throws `GumError` on a rejected input.
    public static func typeBArcsine(halfWidth: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_type_b_arcsine(halfWidth, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_b_arcsine_f32`; throws `GumError` on a rejected input.
    public static func typeBArcsine(halfWidth: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_type_b_arcsine_f32(halfWidth, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_b_trapezoidal`; throws `GumError` on a rejected input.
    public static func typeBTrapezoidal(halfWidth: Double, beta: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_type_b_trapezoidal(halfWidth, beta, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_b_trapezoidal_f32`; throws `GumError` on a rejected input.
    public static func typeBTrapezoidal(halfWidth: Float, beta: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_type_b_trapezoidal_f32(halfWidth, beta, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_b_curvilinear_trapezoidal`; throws `GumError` on a rejected input.
    public static func typeBCurvilinearTrapezoidal(halfWidth: Double, d: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_type_b_curvilinear_trapezoidal(halfWidth, d, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_b_curvilinear_trapezoidal_f32`; throws `GumError` on a rejected input.
    public static func typeBCurvilinearTrapezoidal(halfWidth: Float, d: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_type_b_curvilinear_trapezoidal_f32(halfWidth, d, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_relative_uncertainty_power_model`; throws `GumError` on a rejected input.
    public static func relativeUncertaintyPowerModel(p: [Double], x: [Double], u: [Double]) throws -> Double {
        let pLen = p.count
        let xLen = x.count
        let uLen = u.count
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_relative_uncertainty_power_model(p, pLen, x, xLen, u, uLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_relative_uncertainty_power_model_f32`; throws `GumError` on a rejected input.
    public static func relativeUncertaintyPowerModel(p: [Float], x: [Float], u: [Float]) throws -> Float {
        let pLen = p.count
        let xLen = x.count
        let uLen = u.count
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_relative_uncertainty_power_model_f32(p, pLen, x, xLen, u, uLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_a_covariance_of_means`; throws `GumError` on a rejected input.
    public static func typeACovarianceOfMeans(x: [Double], y: [Double]) throws -> Double {
        let xLen = x.count
        let yLen = y.count
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_type_a_covariance_of_means(x, xLen, y, yLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_a_covariance_of_means_f32`; throws `GumError` on a rejected input.
    public static func typeACovarianceOfMeans(x: [Float], y: [Float]) throws -> Float {
        let xLen = x.count
        let yLen = y.count
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_type_a_covariance_of_means_f32(x, xLen, y, yLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_a_correlation`; throws `GumError` on a rejected input.
    public static func typeACorrelation(x: [Double], y: [Double]) throws -> Double {
        let xLen = x.count
        let yLen = y.count
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_type_a_correlation(x, xLen, y, yLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_a_correlation_f32`; throws `GumError` on a rejected input.
    public static func typeACorrelation(x: [Float], y: [Float]) throws -> Float {
        let xLen = x.count
        let yLen = y.count
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_type_a_correlation_f32(x, xLen, y, yLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_coverage_region_probability`; throws `GumError` on a rejected input.
    public static func coverageRegionProbability(k: Double, m: UInt32) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_coverage_region_probability(k, m, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_coverage_region_probability_f32`; throws `GumError` on a rejected input.
    public static func coverageRegionProbability(k: Float, m: UInt32) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_coverage_region_probability_f32(k, m, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_coverage_region_factor`; throws `GumError` on a rejected input.
    public static func coverageRegionFactor(p: Double, m: UInt32) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_coverage_region_factor(p, m, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_coverage_region_factor_f32`; throws `GumError` on a rejected input.
    public static func coverageRegionFactor(p: Float, m: UInt32) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_coverage_region_factor_f32(p, m, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_uncertainty_contributions`; throws `GumError` on a rejected input.
    public static func uncertaintyContributions(c: [Double], u: [Double], contributions: inout [Double]) throws -> Double {
        let cLen = c.count
        let uLen = u.count
        let contributionsLen = contributions.count
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_uncertainty_contributions(c, cLen, u, uLen, &contributions, contributionsLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_uncertainty_contributions_f32`; throws `GumError` on a rejected input.
    public static func uncertaintyContributions(c: [Float], u: [Float], contributions: inout [Float]) throws -> Float {
        let cLen = c.count
        let uLen = u.count
        let contributionsLen = contributions.count
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_uncertainty_contributions_f32(c, cLen, u, uLen, &contributions, contributionsLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_contribution_shares`; throws `GumError` on a rejected input.
    public static func contributionShares(c: [Double], u: [Double], contributions: inout [Double]) throws -> Double {
        let cLen = c.count
        let uLen = u.count
        let contributionsLen = contributions.count
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_contribution_shares(c, cLen, u, uLen, &contributions, contributionsLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_contribution_shares_f32`; throws `GumError` on a rejected input.
    public static func contributionShares(c: [Float], u: [Float], contributions: inout [Float]) throws -> Float {
        let cLen = c.count
        let uLen = u.count
        let contributionsLen = contributions.count
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_contribution_shares_f32(c, cLen, u, uLen, &contributions, contributionsLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_output_covariance`; throws `GumError` on a rejected input.
    public static func outputCovariance(c: [Double], m: Int, v: [Double], covariance: inout [Double]) throws -> UInt32 {
        let cLen = c.count
        let vLen = v.count
        let covarianceLen = covariance.count
        var detail = rm_gum_error_detail()
        var out: UInt32 = 0
        let status = rm_gum_output_covariance(c, cLen, m, v, vLen, &covariance, covarianceLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_output_covariance_f32`; throws `GumError` on a rejected input.
    public static func outputCovariance(c: [Float], m: Int, v: [Float], covariance: inout [Float]) throws -> UInt32 {
        let cLen = c.count
        let vLen = v.count
        let covarianceLen = covariance.count
        var detail = rm_gum_error_detail()
        var out: UInt32 = 0
        let status = rm_gum_output_covariance_f32(c, cLen, m, v, vLen, &covariance, covarianceLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_output_correlation`; throws `GumError` on a rejected input.
    public static func outputCorrelation(uY: [Double], m: Int, correlation: inout [Double]) throws -> UInt32 {
        let uYLen = uY.count
        let correlationLen = correlation.count
        var detail = rm_gum_error_detail()
        var out: UInt32 = 0
        let status = rm_gum_output_correlation(uY, uYLen, m, &correlation, correlationLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_output_correlation_f32`; throws `GumError` on a rejected input.
    public static func outputCorrelation(uY: [Float], m: Int, correlation: inout [Float]) throws -> UInt32 {
        let uYLen = uY.count
        let correlationLen = correlation.count
        var detail = rm_gum_error_detail()
        var out: UInt32 = 0
        let status = rm_gum_output_correlation_f32(uY, uYLen, m, &correlation, correlationLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_a_evaluation`; throws `GumError` on a rejected input.
    public static func typeAEvaluation(values: [Double]) throws -> Double {
        let valuesLen = values.count
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_type_a_evaluation(values, valuesLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_type_a_evaluation_f32`; throws `GumError` on a rejected input.
    public static func typeAEvaluation(values: [Float]) throws -> Float {
        let valuesLen = values.count
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_type_a_evaluation_f32(values, valuesLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_gum_validation`; throws `GumError` on a rejected input.
    public static func gumValidation(y: Double, uExpanded: Double, low: Double, high: Double, uMc: Double, significantDigits: UInt32) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_gum_validation(y, uExpanded, low, high, uMc, significantDigits, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_gum_validation_f32`; throws `GumError` on a rejected input.
    public static func gumValidation(y: Float, uExpanded: Float, low: Float, high: Float, uMc: Float, significantDigits: UInt32) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_gum_validation_f32(y, uExpanded, low, high, uMc, significantDigits, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_mc_multivariate_summary`; throws `GumError` on a rejected input.
    public static func mcMultivariateSummary(values: [Double], m: Int, estimate: inout [Double], covariance: inout [Double]) throws -> UInt32 {
        let valuesLen = values.count
        let estimateLen = estimate.count
        let covarianceLen = covariance.count
        var detail = rm_gum_error_detail()
        var out: UInt32 = 0
        let status = rm_gum_mc_multivariate_summary(values, valuesLen, m, &estimate, estimateLen, &covariance, covarianceLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_mc_multivariate_summary_f32`; throws `GumError` on a rejected input.
    public static func mcMultivariateSummary(values: [Float], m: Int, estimate: inout [Float], covariance: inout [Float]) throws -> UInt32 {
        let valuesLen = values.count
        let estimateLen = estimate.count
        let covarianceLen = covariance.count
        var detail = rm_gum_error_detail()
        var out: UInt32 = 0
        let status = rm_gum_mc_multivariate_summary_f32(values, valuesLen, m, &estimate, estimateLen, &covariance, covarianceLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_mc_coverage_region_factor`; throws `GumError` on a rejected input.
    public static func mcCoverageRegionFactor(values: [Double], m: Int, estimate: [Double], covariance: [Double], p: Double, work: inout [Double]) throws -> Double {
        let valuesLen = values.count
        let estimateLen = estimate.count
        let covarianceLen = covariance.count
        let workLen = work.count
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_mc_coverage_region_factor(values, valuesLen, m, estimate, estimateLen, covariance, covarianceLen, p, &work, workLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_mc_coverage_region_factor_f32`; throws `GumError` on a rejected input.
    public static func mcCoverageRegionFactor(values: [Float], m: Int, estimate: [Float], covariance: [Float], p: Float, work: inout [Float]) throws -> Float {
        let valuesLen = values.count
        let estimateLen = estimate.count
        let covarianceLen = covariance.count
        let workLen = work.count
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_mc_coverage_region_factor_f32(values, valuesLen, m, estimate, estimateLen, covariance, covarianceLen, p, &work, workLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_conformity_probability`; throws `GumError` on a rejected input.
    public static func conformityProbability(y: Double, u: Double, nu: Double, lower: Double, upper: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_conformity_probability(y, u, nu, lower, upper, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_conformity_probability_f32`; throws `GumError` on a rejected input.
    public static func conformityProbability(y: Float, u: Float, nu: Float, lower: Float, upper: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_conformity_probability_f32(y, u, nu, lower, upper, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_nonconformance_probability`; throws `GumError` on a rejected input.
    public static func nonconformanceProbability(y: Double, u: Double, nu: Double, lower: Double, upper: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_nonconformance_probability(y, u, nu, lower, upper, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_nonconformance_probability_f32`; throws `GumError` on a rejected input.
    public static func nonconformanceProbability(y: Float, u: Float, nu: Float, lower: Float, upper: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_nonconformance_probability_f32(y, u, nu, lower, upper, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_acceptance_limits`; throws `GumError` on a rejected input.
    public static func acceptanceLimits(lower: Double, upper: Double, u: Double, minProbability: Double) throws -> [Double] {
        var detail = rm_gum_error_detail()
        var out = [Double](repeating: 0.0, count: 2)
        let status = rm_gum_acceptance_limits(lower, upper, u, minProbability, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_acceptance_limits_f32`; throws `GumError` on a rejected input.
    public static func acceptanceLimits(lower: Float, upper: Float, u: Float, minProbability: Float) throws -> [Float] {
        var detail = rm_gum_error_detail()
        var out = [Float](repeating: 0, count: 2)
        let status = rm_gum_acceptance_limits_f32(lower, upper, u, minProbability, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_guard_band_simple`; throws `GumError` on a rejected input.
    public static func guardBandSimple(expandedUncertainty: Double, multiplier: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_guard_band_simple(expandedUncertainty, multiplier, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_guard_band_simple_f32`; throws `GumError` on a rejected input.
    public static func guardBandSimple(expandedUncertainty: Float, multiplier: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_guard_band_simple_f32(expandedUncertainty, multiplier, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_acceptance_limits_guarded`; throws `GumError` on a rejected input.
    public static func acceptanceLimitsGuarded(lower: Double, upper: Double, w: Double) throws -> [Double] {
        var detail = rm_gum_error_detail()
        var out = [Double](repeating: 0.0, count: 2)
        let status = rm_gum_acceptance_limits_guarded(lower, upper, w, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_acceptance_limits_guarded_f32`; throws `GumError` on a rejected input.
    public static func acceptanceLimitsGuarded(lower: Float, upper: Float, w: Float) throws -> [Float] {
        var detail = rm_gum_error_detail()
        var out = [Float](repeating: 0, count: 2)
        let status = rm_gum_acceptance_limits_guarded_f32(lower, upper, w, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_conformity_decision`; throws `GumError` on a rejected input.
    public static func conformityDecision(y: Double, u: Double, lower: Double, upper: Double, rule: Rule, parameter: Double) throws -> (accept: Bool, probability: Double) {
        var detail = rm_gum_error_detail()
        var outDecision: Int32 = 0
        var outProbability: Double = 0
        let status = rm_gum_conformity_decision(y, u, lower, upper, rule.rawValue, parameter, &outDecision, &outProbability, &detail)
        try check(status, detail)
        return (accept: outDecision == 0, probability: outProbability)
    }

    /// Calls `rm_gum_conformity_decision_f32`; throws `GumError` on a rejected input.
    public static func conformityDecision(y: Float, u: Float, lower: Float, upper: Float, rule: Rule, parameter: Float) throws -> (accept: Bool, probability: Float) {
        var detail = rm_gum_error_detail()
        var outDecision: Int32 = 0
        var outProbability: Float = 0
        let status = rm_gum_conformity_decision_f32(y, u, lower, upper, rule.rawValue, parameter, &outDecision, &outProbability, &detail)
        try check(status, detail)
        return (accept: outDecision == 0, probability: outProbability)
    }

    /// Calls `rm_gum_measurement_capability_index`; throws `GumError` on a rejected input.
    public static func measurementCapabilityIndex(lower: Double, upper: Double, u: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_measurement_capability_index(lower, upper, u, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_measurement_capability_index_f32`; throws `GumError` on a rejected input.
    public static func measurementCapabilityIndex(lower: Float, upper: Float, u: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_measurement_capability_index_f32(lower, upper, u, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_test_uncertainty_ratio`; throws `GumError` on a rejected input.
    public static func testUncertaintyRatio(lower: Double, upper: Double, expandedUncertainty: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_test_uncertainty_ratio(lower, upper, expandedUncertainty, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_test_uncertainty_ratio_f32`; throws `GumError` on a rejected input.
    public static func testUncertaintyRatio(lower: Float, upper: Float, expandedUncertainty: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_test_uncertainty_ratio_f32(lower, upper, expandedUncertainty, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_consumer_risk`; throws `GumError` on a rejected input.
    public static func consumerRisk(y0: Double, u0: Double, lower: Double, upper: Double, aLower: Double, aUpper: Double, uM: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_consumer_risk(y0, u0, lower, upper, aLower, aUpper, uM, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_consumer_risk_f32`; throws `GumError` on a rejected input.
    public static func consumerRisk(y0: Float, u0: Float, lower: Float, upper: Float, aLower: Float, aUpper: Float, uM: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_consumer_risk_f32(y0, u0, lower, upper, aLower, aUpper, uM, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_producer_risk`; throws `GumError` on a rejected input.
    public static func producerRisk(y0: Double, u0: Double, lower: Double, upper: Double, aLower: Double, aUpper: Double, uM: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_producer_risk(y0, u0, lower, upper, aLower, aUpper, uM, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_producer_risk_f32`; throws `GumError` on a rejected input.
    public static func producerRisk(y0: Float, u0: Float, lower: Float, upper: Float, aLower: Float, aUpper: Float, uM: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_producer_risk_f32(y0, u0, lower, upper, aLower, aUpper, uM, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_en_number`; throws `GumError` on a rejected input.
    public static func enNumber(x: Double, expandedUX: Double, xRef: Double, expandedURef: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_en_number(x, expandedUX, xRef, expandedURef, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_en_number_f32`; throws `GumError` on a rejected input.
    public static func enNumber(x: Float, expandedUX: Float, xRef: Float, expandedURef: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_en_number_f32(x, expandedUX, xRef, expandedURef, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_zeta_score`; throws `GumError` on a rejected input.
    public static func zetaScore(x: Double, uX: Double, xRef: Double, uRef: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_zeta_score(x, uX, xRef, uRef, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_zeta_score_f32`; throws `GumError` on a rejected input.
    public static func zetaScore(x: Float, uX: Float, xRef: Float, uRef: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_zeta_score_f32(x, uX, xRef, uRef, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_z_score`; throws `GumError` on a rejected input.
    public static func zScore(x: Double, assigned: Double, sigmaPt: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_z_score(x, assigned, sigmaPt, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_z_score_f32`; throws `GumError` on a rejected input.
    public static func zScore(x: Float, assigned: Float, sigmaPt: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_z_score_f32(x, assigned, sigmaPt, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_z_prime_score`; throws `GumError` on a rejected input.
    public static func zPrimeScore(x: Double, assigned: Double, sigmaPt: Double, uAssigned: Double) throws -> Double {
        var detail = rm_gum_error_detail()
        var out: Double = 0
        let status = rm_gum_z_prime_score(x, assigned, sigmaPt, uAssigned, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_z_prime_score_f32`; throws `GumError` on a rejected input.
    public static func zPrimeScore(x: Float, assigned: Float, sigmaPt: Float, uAssigned: Float) throws -> Float {
        var detail = rm_gum_error_detail()
        var out: Float = 0
        let status = rm_gum_z_prime_score_f32(x, assigned, sigmaPt, uAssigned, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_score_class`; throws `GumError` on a rejected input.
    public static func scoreClass(score: Double, kind: ScoreKind) throws -> ScoreClass {
        var detail = rm_gum_error_detail()
        var out: Int32 = 0
        let status = rm_gum_score_class(score, kind.rawValue, &out, &detail)
        try check(status, detail)
        return ScoreClass(rawValue: out) ?? .unsatisfactory
    }

    /// Calls `rm_gum_score_class_f32`; throws `GumError` on a rejected input.
    public static func scoreClass(score: Float, kind: ScoreKind) throws -> ScoreClass {
        var detail = rm_gum_error_detail()
        var out: Int32 = 0
        let status = rm_gum_score_class_f32(score, kind.rawValue, &out, &detail)
        try check(status, detail)
        return ScoreClass(rawValue: out) ?? .unsatisfactory
    }

    /// Calls `rm_gum_degree_of_equivalence`; throws `GumError` on a rejected input.
    public static func degreeOfEquivalence(x: Double, uX: Double, xRef: Double, uRef: Double, covariance: Double) throws -> [Double] {
        var detail = rm_gum_error_detail()
        var out = [Double](repeating: 0.0, count: 3)
        let status = rm_gum_degree_of_equivalence(x, uX, xRef, uRef, covariance, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_degree_of_equivalence_f32`; throws `GumError` on a rejected input.
    public static func degreeOfEquivalence(x: Float, uX: Float, xRef: Float, uRef: Float, covariance: Float) throws -> [Float] {
        var detail = rm_gum_error_detail()
        var out = [Float](repeating: 0, count: 3)
        let status = rm_gum_degree_of_equivalence_f32(x, uX, xRef, uRef, covariance, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_pairwise_degree_of_equivalence`; throws `GumError` on a rejected input.
    public static func pairwiseDegreeOfEquivalence(xI: Double, uI: Double, xJ: Double, uJ: Double) throws -> [Double] {
        var detail = rm_gum_error_detail()
        var out = [Double](repeating: 0.0, count: 3)
        let status = rm_gum_pairwise_degree_of_equivalence(xI, uI, xJ, uJ, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_pairwise_degree_of_equivalence_f32`; throws `GumError` on a rejected input.
    public static func pairwiseDegreeOfEquivalence(xI: Float, uI: Float, xJ: Float, uJ: Float) throws -> [Float] {
        var detail = rm_gum_error_detail()
        var out = [Float](repeating: 0, count: 3)
        let status = rm_gum_pairwise_degree_of_equivalence_f32(xI, uI, xJ, uJ, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_degree_of_equivalence_to_weighted_mean`; throws `GumError` on a rejected input.
    public static func degreeOfEquivalenceToWeightedMean(values: [Double], uncertainties: [Double], i: Int) throws -> [Double] {
        let valuesLen = values.count
        let uncertaintiesLen = uncertainties.count
        var detail = rm_gum_error_detail()
        var out = [Double](repeating: 0.0, count: 3)
        let status = rm_gum_degree_of_equivalence_to_weighted_mean(values, valuesLen, uncertainties, uncertaintiesLen, i, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_degree_of_equivalence_to_weighted_mean_f32`; throws `GumError` on a rejected input.
    public static func degreeOfEquivalenceToWeightedMean(values: [Float], uncertainties: [Float], i: Int) throws -> [Float] {
        let valuesLen = values.count
        let uncertaintiesLen = uncertainties.count
        var detail = rm_gum_error_detail()
        var out = [Float](repeating: 0, count: 3)
        let status = rm_gum_degree_of_equivalence_to_weighted_mean_f32(values, valuesLen, uncertainties, uncertaintiesLen, i, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_consistency_chi_square`; throws `GumError` on a rejected input.
    public static func consistencyChiSquare(values: [Double], uncertainties: [Double]) throws -> [Double] {
        let valuesLen = values.count
        let uncertaintiesLen = uncertainties.count
        var detail = rm_gum_error_detail()
        var out = [Double](repeating: 0.0, count: 3)
        let status = rm_gum_consistency_chi_square(values, valuesLen, uncertainties, uncertaintiesLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_consistency_chi_square_f32`; throws `GumError` on a rejected input.
    public static func consistencyChiSquare(values: [Float], uncertainties: [Float]) throws -> [Float] {
        let valuesLen = values.count
        let uncertaintiesLen = uncertainties.count
        var detail = rm_gum_error_detail()
        var out = [Float](repeating: 0, count: 3)
        let status = rm_gum_consistency_chi_square_f32(values, valuesLen, uncertainties, uncertaintiesLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_consensus_dersimonian_laird`; throws `GumError` on a rejected input.
    public static func consensusDersimonianLaird(values: [Double], uncertainties: [Double]) throws -> [Double] {
        let valuesLen = values.count
        let uncertaintiesLen = uncertainties.count
        var detail = rm_gum_error_detail()
        var out = [Double](repeating: 0.0, count: 3)
        let status = rm_gum_consensus_dersimonian_laird(values, valuesLen, uncertainties, uncertaintiesLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_consensus_dersimonian_laird_f32`; throws `GumError` on a rejected input.
    public static func consensusDersimonianLaird(values: [Float], uncertainties: [Float]) throws -> [Float] {
        let valuesLen = values.count
        let uncertaintiesLen = uncertainties.count
        var detail = rm_gum_error_detail()
        var out = [Float](repeating: 0, count: 3)
        let status = rm_gum_consensus_dersimonian_laird_f32(values, valuesLen, uncertainties, uncertaintiesLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_consensus_mandel_paule`; throws `GumError` on a rejected input.
    public static func consensusMandelPaule(values: [Double], uncertainties: [Double]) throws -> [Double] {
        let valuesLen = values.count
        let uncertaintiesLen = uncertainties.count
        var detail = rm_gum_error_detail()
        var out = [Double](repeating: 0.0, count: 3)
        let status = rm_gum_consensus_mandel_paule(values, valuesLen, uncertainties, uncertaintiesLen, &out, &detail)
        try check(status, detail)
        return out
    }

    /// Calls `rm_gum_consensus_mandel_paule_f32`; throws `GumError` on a rejected input.
    public static func consensusMandelPaule(values: [Float], uncertainties: [Float]) throws -> [Float] {
        let valuesLen = values.count
        let uncertaintiesLen = uncertainties.count
        var detail = rm_gum_error_detail()
        var out = [Float](repeating: 0, count: 3)
        let status = rm_gum_consensus_mandel_paule_f32(values, valuesLen, uncertainties, uncertaintiesLen, &out, &detail)
        try check(status, detail)
        return out
    }
}
