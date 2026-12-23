// Generated from capi/include/ricemath_gum.h. Each method calls one function of the C library.
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Gum;

internal static unsafe partial class Native
{
    private const string Lib = "ricemath_gum_capi";

    [LibraryImport(Lib, EntryPoint = "rm_gum_version")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial byte* VersionText();

    [LibraryImport(Lib, EntryPoint = "rm_gum_normal_cdf")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int NormalCdf(double z, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_normal_cdf_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int NormalCdfF32(float z, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_normal_quantile")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int NormalQuantile(double p, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_normal_quantile_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int NormalQuantileF32(float p, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_student_t_cdf")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int StudentTCdf(double t, double nu, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_student_t_cdf_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int StudentTCdfF32(float t, float nu, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_student_t_quantile")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int StudentTQuantile(double p, double nu, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_student_t_quantile_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int StudentTQuantileF32(float p, float nu, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_coverage_factor")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CoverageFactor(double p, double nu, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_coverage_factor_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CoverageFactorF32(float p, float nu, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_expanded_uncertainty")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ExpandedUncertainty(double u_c, double p, double nu, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_expanded_uncertainty_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ExpandedUncertaintyF32(float u_c, float p, float nu, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_coverage_probability")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CoverageProbability(double k, double nu, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_coverage_probability_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CoverageProbabilityF32(float k, float nu, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_b_degrees_of_freedom")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeBDegreesOfFreedom(double relative_uncertainty, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_b_degrees_of_freedom_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeBDegreesOfFreedomF32(float relative_uncertainty, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_combined_standard_uncertainty")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CombinedStandardUncertainty(double* c, nuint c_len, double* u, nuint u_len, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_combined_standard_uncertainty_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CombinedStandardUncertaintyF32(float* c, nuint c_len, float* u, nuint u_len, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_combined_standard_uncertainty_correlated")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CombinedStandardUncertaintyCorrelated(double* c, nuint c_len, double* u, nuint u_len, double* r, nuint r_len, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_combined_standard_uncertainty_correlated_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CombinedStandardUncertaintyCorrelatedF32(float* c, nuint c_len, float* u, nuint u_len, float* r, nuint r_len, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_combined_standard_uncertainty_covariance")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CombinedStandardUncertaintyCovariance(double* c, nuint c_len, double* v, nuint v_len, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_combined_standard_uncertainty_covariance_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CombinedStandardUncertaintyCovarianceF32(float* c, nuint c_len, float* v, nuint v_len, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_effective_degrees_of_freedom")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EffectiveDegreesOfFreedom(double* c, nuint c_len, double* u, nuint u_len, double* nu, nuint nu_len, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_effective_degrees_of_freedom_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int EffectiveDegreesOfFreedomF32(float* c, nuint c_len, float* u, nuint u_len, float* nu, nuint nu_len, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_uniform_open")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int UniformOpen(ulong bits, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_uniform_open_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int UniformOpenF32(ulong bits, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_mc_summary")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int McSummary(double* values, nuint values_len, double p, McSummary* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_mc_summary_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int McSummaryF32(float* values, nuint values_len, float p, McSummaryF32* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_sample")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int Sample(Distribution* distribution, void* rng, void* rng_ctx, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_sample_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int SampleF32(DistributionF32* distribution, void* rng, void* rng_ctx, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_monte_carlo_fixed")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MonteCarloFixed(void* model, void* model_ctx, Distribution* inputs, nuint inputs_len, void* rng, void* rng_ctx, double p, double* x, nuint x_len, double* values, nuint values_len, McSummary* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_monte_carlo_fixed_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MonteCarloFixedF32(void* model, void* model_ctx, DistributionF32* inputs, nuint inputs_len, void* rng, void* rng_ctx, float p, float* x, nuint x_len, float* values, nuint values_len, McSummaryF32* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_monte_carlo_adaptive")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MonteCarloAdaptive(void* model, void* model_ctx, Distribution* inputs, nuint inputs_len, void* rng, void* rng_ctx, double p, uint significant_digits, double* x, nuint x_len, double* values, nuint values_len, McResult* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_monte_carlo_adaptive_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MonteCarloAdaptiveF32(void* model, void* model_ctx, DistributionF32* inputs, nuint inputs_len, void* rng, void* rng_ctx, float p, uint significant_digits, float* x, nuint x_len, float* values, nuint values_len, McResultF32* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_sensitivity_coefficients")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int SensitivityCoefficients(void* model, void* model_ctx, double* x, nuint x_len, double* c, nuint c_len, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_sensitivity_coefficients_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int SensitivityCoefficientsF32(void* model, void* model_ctx, float* x, nuint x_len, float* c, nuint c_len, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_mixed_derivatives")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MixedDerivatives(void* model, void* model_ctx, double* x, nuint x_len, nuint i, nuint j, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_mixed_derivatives_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MixedDerivativesF32(void* model, void* model_ctx, float* x, nuint x_len, nuint i, nuint j, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_coverage_factor_trapezoidal")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CoverageFactorTrapezoidal(double p, double beta, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_coverage_factor_trapezoidal_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CoverageFactorTrapezoidalF32(float p, float beta, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_coverage_probability_trapezoidal")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CoverageProbabilityTrapezoidal(double k, double beta, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_coverage_probability_trapezoidal_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CoverageProbabilityTrapezoidalF32(float k, float beta, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_coverage_factor_arcsine")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CoverageFactorArcsine(double p, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_coverage_factor_arcsine_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CoverageFactorArcsineF32(float p, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_b_rectangular")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeBRectangular(double half_width, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_b_rectangular_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeBRectangularF32(float half_width, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_b_triangular")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeBTriangular(double half_width, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_b_triangular_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeBTriangularF32(float half_width, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_b_arcsine")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeBArcsine(double half_width, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_b_arcsine_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeBArcsineF32(float half_width, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_b_trapezoidal")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeBTrapezoidal(double half_width, double beta, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_b_trapezoidal_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeBTrapezoidalF32(float half_width, float beta, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_b_curvilinear_trapezoidal")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeBCurvilinearTrapezoidal(double half_width, double d, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_b_curvilinear_trapezoidal_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeBCurvilinearTrapezoidalF32(float half_width, float d, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_relative_uncertainty_power_model")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int RelativeUncertaintyPowerModel(double* p, nuint p_len, double* x, nuint x_len, double* u, nuint u_len, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_relative_uncertainty_power_model_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int RelativeUncertaintyPowerModelF32(float* p, nuint p_len, float* x, nuint x_len, float* u, nuint u_len, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_a_covariance_of_means")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeACovarianceOfMeans(double* x, nuint x_len, double* y, nuint y_len, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_a_covariance_of_means_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeACovarianceOfMeansF32(float* x, nuint x_len, float* y, nuint y_len, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_a_correlation")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeACorrelation(double* x, nuint x_len, double* y, nuint y_len, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_a_correlation_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeACorrelationF32(float* x, nuint x_len, float* y, nuint y_len, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_coverage_region_probability")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CoverageRegionProbability(double k, uint m, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_coverage_region_probability_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CoverageRegionProbabilityF32(float k, uint m, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_coverage_region_factor")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CoverageRegionFactor(double p, uint m, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_coverage_region_factor_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CoverageRegionFactorF32(float p, uint m, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_uncertainty_contributions")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int UncertaintyContributions(double* c, nuint c_len, double* u, nuint u_len, double* contributions, nuint contributions_len, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_uncertainty_contributions_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int UncertaintyContributionsF32(float* c, nuint c_len, float* u, nuint u_len, float* contributions, nuint contributions_len, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_contribution_shares")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ContributionShares(double* c, nuint c_len, double* u, nuint u_len, double* contributions, nuint contributions_len, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_contribution_shares_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ContributionSharesF32(float* c, nuint c_len, float* u, nuint u_len, float* contributions, nuint contributions_len, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_output_covariance")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OutputCovariance(double* c, nuint c_len, nuint m, double* v, nuint v_len, double* covariance, nuint covariance_len, uint* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_output_covariance_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OutputCovarianceF32(float* c, nuint c_len, nuint m, float* v, nuint v_len, float* covariance, nuint covariance_len, uint* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_output_correlation")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OutputCorrelation(double* u_y, nuint u_y_len, nuint m, double* correlation, nuint correlation_len, uint* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_output_correlation_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OutputCorrelationF32(float* u_y, nuint u_y_len, nuint m, float* correlation, nuint correlation_len, uint* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_a_evaluation")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeAEvaluation(double* values, nuint values_len, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_type_a_evaluation_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int TypeAEvaluationF32(float* values, nuint values_len, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_gum_validation")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int GumValidation(double y, double u_expanded, double low, double high, double u_mc, uint significant_digits, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_gum_validation_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int GumValidationF32(float y, float u_expanded, float low, float high, float u_mc, uint significant_digits, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_mc_multivariate_summary")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int McMultivariateSummary(double* values, nuint values_len, nuint m, double* estimate, nuint estimate_len, double* covariance, nuint covariance_len, uint* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_mc_multivariate_summary_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int McMultivariateSummaryF32(float* values, nuint values_len, nuint m, float* estimate, nuint estimate_len, float* covariance, nuint covariance_len, uint* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_mc_coverage_region_factor")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int McCoverageRegionFactor(double* values, nuint values_len, nuint m, double* estimate, nuint estimate_len, double* covariance, nuint covariance_len, double p, double* work, nuint work_len, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_mc_coverage_region_factor_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int McCoverageRegionFactorF32(float* values, nuint values_len, nuint m, float* estimate, nuint estimate_len, float* covariance, nuint covariance_len, float p, float* work, nuint work_len, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_second_order_standard_uncertainty")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int SecondOrderStandardUncertainty(void* model, void* model_ctx, double* x, nuint x_len, double* u, nuint u_len, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_second_order_standard_uncertainty_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int SecondOrderStandardUncertaintyF32(void* model, void* model_ctx, float* x, nuint x_len, float* u, nuint u_len, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_uncertainty_budget")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int UncertaintyBudget(void* model, void* model_ctx, double* x, nuint x_len, double* u, nuint u_len, double* nu, nuint nu_len, double* r, nuint r_len, double p, double* c, nuint c_len, double* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_uncertainty_budget_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int UncertaintyBudgetF32(void* model, void* model_ctx, float* x, nuint x_len, float* u, nuint u_len, float* nu, nuint nu_len, float* r, nuint r_len, float p, float* c, nuint c_len, float* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_monte_carlo_fixed_correlated")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MonteCarloFixedCorrelated(void* model, void* model_ctx, double* mean, nuint mean_len, double* v, nuint v_len, void* rng, void* rng_ctx, double p, double* work, nuint work_len, double* values, nuint values_len, McSummary* result, NativeDetail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_gum_monte_carlo_fixed_correlated_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int MonteCarloFixedCorrelatedF32(void* model, void* model_ctx, float* mean, nuint mean_len, float* v, nuint v_len, void* rng, void* rng_ctx, float p, float* work, nuint work_len, float* values, nuint values_len, McSummaryF32* result, NativeDetail* detail);
}
