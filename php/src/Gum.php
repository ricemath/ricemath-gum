<?php
// DO NOT EDIT. Made by tools/gen_php.py from capi/include/ricemath_gum.h.
declare(strict_types=1);

namespace RiceMath\Gum;

/** One static method for each function of the C library. */
final class Gum
{
    /** Return the version text of the C library. */
    public static function version(): string
    {
        return Native::ffi()->rm_gum_version();
    }

    /** Return the error kind (0 to 6) of a status code. */
    public static function errorKind(int $code): int
    {
        return Native::ffi()->rm_gum_error_kind($code);
    }

    /** Return the name of the error kind of a status code. */
    public static function errorKindName(int $code): string
    {
        return Native::ffi()->rm_gum_error_kind_name($code);
    }

    /** Call rm_gum_normal_cdf. Standard normal CDF. */
    public static function normalCdf(float $z): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_normal_cdf($z, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_normal_cdf_f32.  */
    public static function normalCdfF32(float $z): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_normal_cdf_f32($z, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_normal_quantile. Standard normal quantile. */
    public static function normalQuantile(float $p): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_normal_quantile($p, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_normal_quantile_f32.  */
    public static function normalQuantileF32(float $p): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_normal_quantile_f32($p, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_student_t_cdf. Student t CDF. */
    public static function studentTCdf(float $t, float $nu): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_student_t_cdf($t, $nu, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_student_t_cdf_f32.  */
    public static function studentTCdfF32(float $t, float $nu): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_student_t_cdf_f32($t, $nu, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_student_t_quantile. Student t quantile. */
    public static function studentTQuantile(float $p, float $nu): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_student_t_quantile($p, $nu, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_student_t_quantile_f32.  */
    public static function studentTQuantileF32(float $p, float $nu): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_student_t_quantile_f32($p, $nu, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_coverage_factor. Coverage factor. */
    public static function coverageFactor(float $p, float $nu): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_coverage_factor($p, $nu, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_coverage_factor_f32.  */
    public static function coverageFactorF32(float $p, float $nu): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_coverage_factor_f32($p, $nu, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_expanded_uncertainty. Expanded uncertainty. */
    public static function expandedUncertainty(float $uC, float $p, float $nu): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_expanded_uncertainty($uC, $p, $nu, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_expanded_uncertainty_f32.  */
    public static function expandedUncertaintyF32(float $uC, float $p, float $nu): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_expanded_uncertainty_f32($uC, $p, $nu, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_coverage_probability. Coverage probability. */
    public static function coverageProbability(float $k, float $nu): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_coverage_probability($k, $nu, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_coverage_probability_f32.  */
    public static function coverageProbabilityF32(float $k, float $nu): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_coverage_probability_f32($k, $nu, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_b_degrees_of_freedom. Type B degrees of freedom. */
    public static function typeBDegreesOfFreedom(float $relativeUncertainty): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_b_degrees_of_freedom($relativeUncertainty, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_b_degrees_of_freedom_f32.  */
    public static function typeBDegreesOfFreedomF32(float $relativeUncertainty): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_b_degrees_of_freedom_f32($relativeUncertainty, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_combined_standard_uncertainty. Combined standard uncertainty. */
    public static function combinedStandardUncertainty(array $c, array $u): float
    {
        $ffi = Native::ffi();
        $c_c = Native::buffer($ffi, 'double', $c);
        $u_c = Native::buffer($ffi, 'double', $u);
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_combined_standard_uncertainty($c_c, count($c), $u_c, count($u), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_combined_standard_uncertainty_f32.  */
    public static function combinedStandardUncertaintyF32(array $c, array $u): float
    {
        $ffi = Native::ffi();
        $c_c = Native::buffer($ffi, 'float', $c);
        $u_c = Native::buffer($ffi, 'float', $u);
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_combined_standard_uncertainty_f32($c_c, count($c), $u_c, count($u), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_combined_standard_uncertainty_correlated. Combined uncertainty with correlations. */
    public static function combinedStandardUncertaintyCorrelated(array $c, array $u, array $r): float
    {
        $ffi = Native::ffi();
        $c_c = Native::buffer($ffi, 'double', $c);
        $u_c = Native::buffer($ffi, 'double', $u);
        $r_c = Native::buffer($ffi, 'double', $r);
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_combined_standard_uncertainty_correlated($c_c, count($c), $u_c, count($u), $r_c, count($r), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_combined_standard_uncertainty_correlated_f32.  */
    public static function combinedStandardUncertaintyCorrelatedF32(array $c, array $u, array $r): float
    {
        $ffi = Native::ffi();
        $c_c = Native::buffer($ffi, 'float', $c);
        $u_c = Native::buffer($ffi, 'float', $u);
        $r_c = Native::buffer($ffi, 'float', $r);
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_combined_standard_uncertainty_correlated_f32($c_c, count($c), $u_c, count($u), $r_c, count($r), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_combined_standard_uncertainty_covariance. Combined uncertainty with covariances. */
    public static function combinedStandardUncertaintyCovariance(array $c, array $v): float
    {
        $ffi = Native::ffi();
        $c_c = Native::buffer($ffi, 'double', $c);
        $v_c = Native::buffer($ffi, 'double', $v);
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_combined_standard_uncertainty_covariance($c_c, count($c), $v_c, count($v), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_combined_standard_uncertainty_covariance_f32.  */
    public static function combinedStandardUncertaintyCovarianceF32(array $c, array $v): float
    {
        $ffi = Native::ffi();
        $c_c = Native::buffer($ffi, 'float', $c);
        $v_c = Native::buffer($ffi, 'float', $v);
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_combined_standard_uncertainty_covariance_f32($c_c, count($c), $v_c, count($v), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_effective_degrees_of_freedom. Effective degrees of freedom. */
    public static function effectiveDegreesOfFreedom(array $c, array $u, array $nu): float
    {
        $ffi = Native::ffi();
        $c_c = Native::buffer($ffi, 'double', $c);
        $u_c = Native::buffer($ffi, 'double', $u);
        $nu_c = Native::buffer($ffi, 'double', $nu);
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_effective_degrees_of_freedom($c_c, count($c), $u_c, count($u), $nu_c, count($nu), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_effective_degrees_of_freedom_f32.  */
    public static function effectiveDegreesOfFreedomF32(array $c, array $u, array $nu): float
    {
        $ffi = Native::ffi();
        $c_c = Native::buffer($ffi, 'float', $c);
        $u_c = Native::buffer($ffi, 'float', $u);
        $nu_c = Native::buffer($ffi, 'float', $nu);
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_effective_degrees_of_freedom_f32($c_c, count($c), $u_c, count($u), $nu_c, count($nu), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_uniform_open. Uniform value in the open unit interval. */
    public static function uniformOpen(int $bits): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_uniform_open($bits, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_uniform_open_f32.  */
    public static function uniformOpenF32(int $bits): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_uniform_open_f32($bits, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_mc_summary. Summarize values, sorting them in place; buffers retain core mutations on error. */
    public static function mcSummary(array &$values, float $p): McSummaryValues
    {
        $ffi = Native::ffi();
        $values_c = Native::buffer($ffi, 'double', $values);
        $out = $ffi->new('rm_gum_mc_summary_values[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_mc_summary($values_c, count($values), $p, $out, $detail);
        Native::copyBack($values_c, $values);
        Native::check($status, $detail);
        return McSummaryValues::fromC($out[0]);
    }

    /** Call rm_gum_mc_summary_f32.  */
    public static function mcSummaryF32(array &$values, float $p): McSummaryValues
    {
        $ffi = Native::ffi();
        $values_c = Native::buffer($ffi, 'float', $values);
        $out = $ffi->new('rm_gum_mc_summary_values_f32[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_mc_summary_f32($values_c, count($values), $p, $out, $detail);
        Native::copyBack($values_c, $values);
        Native::check($status, $detail);
        return McSummaryValues::fromC($out[0]);
    }

    /** Call rm_gum_sample. Draw one sample; unused distribution fields are ignored. */
    public static function sample(Distribution $distribution, callable $rng): float
    {
        $ffi = Native::ffi();
        $distribution_c = Native::distributions($ffi, 'rm_gum_distribution', [$distribution]);
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_sample($distribution_c, Native::random($rng), null, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_sample_f32.  */
    public static function sampleF32(Distribution $distribution, callable $rng): float
    {
        $ffi = Native::ffi();
        $distribution_c = Native::distributions($ffi, 'rm_gum_distribution_f32', [$distribution]);
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_sample_f32($distribution_c, Native::random($rng), null, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_monte_carlo_fixed. Propagate independent inputs through a C model; work buffers retain core mutations on error. */
    public static function monteCarloFixed(callable $model, array $inputs, callable $rng, float $p, array &$x, array &$values): McSummaryValues
    {
        $ffi = Native::ffi();
        $inputs_c = Native::distributions($ffi, 'rm_gum_distribution', $inputs);
        $x_c = Native::buffer($ffi, 'double', $x);
        $values_c = Native::buffer($ffi, 'double', $values);
        $out = $ffi->new('rm_gum_mc_summary_values[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_monte_carlo_fixed(Native::model($model), null, $inputs_c, count($inputs), Native::random($rng), null, $p, $x_c, count($x), $values_c, count($values), $out, $detail);
        Native::copyBack($x_c, $x);
        Native::copyBack($values_c, $values);
        Native::check($status, $detail);
        return McSummaryValues::fromC($out[0]);
    }

    /** Call rm_gum_monte_carlo_fixed_f32.  */
    public static function monteCarloFixedF32(callable $model, array $inputs, callable $rng, float $p, array &$x, array &$values): McSummaryValues
    {
        $ffi = Native::ffi();
        $inputs_c = Native::distributions($ffi, 'rm_gum_distribution_f32', $inputs);
        $x_c = Native::buffer($ffi, 'float', $x);
        $values_c = Native::buffer($ffi, 'float', $values);
        $out = $ffi->new('rm_gum_mc_summary_values_f32[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_monte_carlo_fixed_f32(Native::model($model), null, $inputs_c, count($inputs), Native::random($rng), null, $p, $x_c, count($x), $values_c, count($values), $out, $detail);
        Native::copyBack($x_c, $x);
        Native::copyBack($values_c, $values);
        Native::check($status, $detail);
        return McSummaryValues::fromC($out[0]);
    }

    /** Call rm_gum_monte_carlo_adaptive. Propagate independent inputs through a C model; work buffers retain core mutations on error. */
    public static function monteCarloAdaptive(callable $model, array $inputs, callable $rng, float $p, int $significantDigits, array &$x, array &$values): McResult
    {
        $ffi = Native::ffi();
        $inputs_c = Native::distributions($ffi, 'rm_gum_distribution', $inputs);
        $x_c = Native::buffer($ffi, 'double', $x);
        $values_c = Native::buffer($ffi, 'double', $values);
        $out = $ffi->new('rm_gum_mc_result[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_monte_carlo_adaptive(Native::model($model), null, $inputs_c, count($inputs), Native::random($rng), null, $p, $significantDigits, $x_c, count($x), $values_c, count($values), $out, $detail);
        Native::copyBack($x_c, $x);
        Native::copyBack($values_c, $values);
        Native::check($status, $detail);
        return McResult::fromC($out[0]);
    }

    /** Call rm_gum_monte_carlo_adaptive_f32.  */
    public static function monteCarloAdaptiveF32(callable $model, array $inputs, callable $rng, float $p, int $significantDigits, array &$x, array &$values): McResult
    {
        $ffi = Native::ffi();
        $inputs_c = Native::distributions($ffi, 'rm_gum_distribution_f32', $inputs);
        $x_c = Native::buffer($ffi, 'float', $x);
        $values_c = Native::buffer($ffi, 'float', $values);
        $out = $ffi->new('rm_gum_mc_result_f32[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_monte_carlo_adaptive_f32(Native::model($model), null, $inputs_c, count($inputs), Native::random($rng), null, $p, $significantDigits, $x_c, count($x), $values_c, count($values), $out, $detail);
        Native::copyBack($x_c, $x);
        Native::copyBack($values_c, $values);
        Native::check($status, $detail);
        return McResult::fromC($out[0]);
    }

    /** Call rm_gum_sensitivity_coefficients. Evaluate a dual callback for all input sensitivity coefficients. */
    public static function sensitivityCoefficients(callable $model, array $x, array &$c): float
    {
        $ffi = Native::ffi();
        $x_c = Native::buffer($ffi, 'double', $x);
        $c_c = Native::buffer($ffi, 'double', $c);
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_sensitivity_coefficients(Native::taylor($model), null, $x_c, count($x), $c_c, count($c), $out, $detail);
        Native::copyBack($c_c, $c);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_sensitivity_coefficients_f32.  */
    public static function sensitivityCoefficientsF32(callable $model, array $x, array &$c): float
    {
        $ffi = Native::ffi();
        $x_c = Native::buffer($ffi, 'float', $x);
        $c_c = Native::buffer($ffi, 'float', $c);
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_sensitivity_coefficients_f32(Native::taylor($model), null, $x_c, count($x), $c_c, count($c), $out, $detail);
        Native::copyBack($c_c, $c);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_mixed_derivatives. Evaluate a jet callback, writing ten derivative fields in Rust field order. */
    public static function mixedDerivatives(callable $model, array $x, int $i, int $j): float
    {
        $ffi = Native::ffi();
        $x_c = Native::buffer($ffi, 'double', $x);
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_mixed_derivatives(Native::taylor($model), null, $x_c, count($x), $i, $j, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_mixed_derivatives_f32.  */
    public static function mixedDerivativesF32(callable $model, array $x, int $i, int $j): float
    {
        $ffi = Native::ffi();
        $x_c = Native::buffer($ffi, 'float', $x);
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_mixed_derivatives_f32(Native::taylor($model), null, $x_c, count($x), $i, $j, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_coverage_factor_trapezoidal. Coverage factor trapezoidal. */
    public static function coverageFactorTrapezoidal(float $p, float $beta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_coverage_factor_trapezoidal($p, $beta, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_coverage_factor_trapezoidal_f32.  */
    public static function coverageFactorTrapezoidalF32(float $p, float $beta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_coverage_factor_trapezoidal_f32($p, $beta, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_coverage_probability_trapezoidal. Coverage probability trapezoidal. */
    public static function coverageProbabilityTrapezoidal(float $k, float $beta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_coverage_probability_trapezoidal($k, $beta, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_coverage_probability_trapezoidal_f32.  */
    public static function coverageProbabilityTrapezoidalF32(float $k, float $beta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_coverage_probability_trapezoidal_f32($k, $beta, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_coverage_factor_arcsine. Coverage factor arcsine. */
    public static function coverageFactorArcsine(float $p): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_coverage_factor_arcsine($p, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_coverage_factor_arcsine_f32.  */
    public static function coverageFactorArcsineF32(float $p): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_coverage_factor_arcsine_f32($p, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_b_rectangular. Type b rectangular. */
    public static function typeBRectangular(float $halfWidth): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_b_rectangular($halfWidth, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_b_rectangular_f32.  */
    public static function typeBRectangularF32(float $halfWidth): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_b_rectangular_f32($halfWidth, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_b_triangular. Type b triangular. */
    public static function typeBTriangular(float $halfWidth): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_b_triangular($halfWidth, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_b_triangular_f32.  */
    public static function typeBTriangularF32(float $halfWidth): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_b_triangular_f32($halfWidth, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_b_arcsine. Type b arcsine. */
    public static function typeBArcsine(float $halfWidth): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_b_arcsine($halfWidth, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_b_arcsine_f32.  */
    public static function typeBArcsineF32(float $halfWidth): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_b_arcsine_f32($halfWidth, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_b_trapezoidal. Type b trapezoidal. */
    public static function typeBTrapezoidal(float $halfWidth, float $beta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_b_trapezoidal($halfWidth, $beta, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_b_trapezoidal_f32.  */
    public static function typeBTrapezoidalF32(float $halfWidth, float $beta): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_b_trapezoidal_f32($halfWidth, $beta, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_b_curvilinear_trapezoidal. Type b curvilinear trapezoidal. */
    public static function typeBCurvilinearTrapezoidal(float $halfWidth, float $d): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_b_curvilinear_trapezoidal($halfWidth, $d, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_b_curvilinear_trapezoidal_f32.  */
    public static function typeBCurvilinearTrapezoidalF32(float $halfWidth, float $d): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_b_curvilinear_trapezoidal_f32($halfWidth, $d, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_relative_uncertainty_power_model. Relative uncertainty power model. */
    public static function relativeUncertaintyPowerModel(array $p, array $x, array $u): float
    {
        $ffi = Native::ffi();
        $p_c = Native::buffer($ffi, 'double', $p);
        $x_c = Native::buffer($ffi, 'double', $x);
        $u_c = Native::buffer($ffi, 'double', $u);
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_relative_uncertainty_power_model($p_c, count($p), $x_c, count($x), $u_c, count($u), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_relative_uncertainty_power_model_f32.  */
    public static function relativeUncertaintyPowerModelF32(array $p, array $x, array $u): float
    {
        $ffi = Native::ffi();
        $p_c = Native::buffer($ffi, 'float', $p);
        $x_c = Native::buffer($ffi, 'float', $x);
        $u_c = Native::buffer($ffi, 'float', $u);
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_relative_uncertainty_power_model_f32($p_c, count($p), $x_c, count($x), $u_c, count($u), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_a_covariance_of_means. Type a covariance of means. */
    public static function typeACovarianceOfMeans(array $x, array $y): float
    {
        $ffi = Native::ffi();
        $x_c = Native::buffer($ffi, 'double', $x);
        $y_c = Native::buffer($ffi, 'double', $y);
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_a_covariance_of_means($x_c, count($x), $y_c, count($y), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_a_covariance_of_means_f32.  */
    public static function typeACovarianceOfMeansF32(array $x, array $y): float
    {
        $ffi = Native::ffi();
        $x_c = Native::buffer($ffi, 'float', $x);
        $y_c = Native::buffer($ffi, 'float', $y);
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_a_covariance_of_means_f32($x_c, count($x), $y_c, count($y), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_a_correlation. Type a correlation. */
    public static function typeACorrelation(array $x, array $y): float
    {
        $ffi = Native::ffi();
        $x_c = Native::buffer($ffi, 'double', $x);
        $y_c = Native::buffer($ffi, 'double', $y);
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_a_correlation($x_c, count($x), $y_c, count($y), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_a_correlation_f32.  */
    public static function typeACorrelationF32(array $x, array $y): float
    {
        $ffi = Native::ffi();
        $x_c = Native::buffer($ffi, 'float', $x);
        $y_c = Native::buffer($ffi, 'float', $y);
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_a_correlation_f32($x_c, count($x), $y_c, count($y), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_coverage_region_probability. Coverage region probability; delegates to the core. */
    public static function coverageRegionProbability(float $k, int $m): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_coverage_region_probability($k, $m, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_coverage_region_probability_f32.  */
    public static function coverageRegionProbabilityF32(float $k, int $m): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_coverage_region_probability_f32($k, $m, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_coverage_region_factor. Coverage region factor; delegates to the core. */
    public static function coverageRegionFactor(float $p, int $m): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_coverage_region_factor($p, $m, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_coverage_region_factor_f32.  */
    public static function coverageRegionFactorF32(float $p, int $m): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_coverage_region_factor_f32($p, $m, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_uncertainty_contributions. Uncertainty contributions; delegates to the core. */
    public static function uncertaintyContributions(array $c, array $u, array &$contributions): float
    {
        $ffi = Native::ffi();
        $c_c = Native::buffer($ffi, 'double', $c);
        $u_c = Native::buffer($ffi, 'double', $u);
        $contributions_c = Native::buffer($ffi, 'double', $contributions);
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_uncertainty_contributions($c_c, count($c), $u_c, count($u), $contributions_c, count($contributions), $out, $detail);
        Native::copyBack($contributions_c, $contributions);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_uncertainty_contributions_f32.  */
    public static function uncertaintyContributionsF32(array $c, array $u, array &$contributions): float
    {
        $ffi = Native::ffi();
        $c_c = Native::buffer($ffi, 'float', $c);
        $u_c = Native::buffer($ffi, 'float', $u);
        $contributions_c = Native::buffer($ffi, 'float', $contributions);
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_uncertainty_contributions_f32($c_c, count($c), $u_c, count($u), $contributions_c, count($contributions), $out, $detail);
        Native::copyBack($contributions_c, $contributions);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_contribution_shares. Contribution shares; delegates to the core. */
    public static function contributionShares(array $c, array $u, array &$contributions): float
    {
        $ffi = Native::ffi();
        $c_c = Native::buffer($ffi, 'double', $c);
        $u_c = Native::buffer($ffi, 'double', $u);
        $contributions_c = Native::buffer($ffi, 'double', $contributions);
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_contribution_shares($c_c, count($c), $u_c, count($u), $contributions_c, count($contributions), $out, $detail);
        Native::copyBack($contributions_c, $contributions);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_contribution_shares_f32.  */
    public static function contributionSharesF32(array $c, array $u, array &$contributions): float
    {
        $ffi = Native::ffi();
        $c_c = Native::buffer($ffi, 'float', $c);
        $u_c = Native::buffer($ffi, 'float', $u);
        $contributions_c = Native::buffer($ffi, 'float', $contributions);
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_contribution_shares_f32($c_c, count($c), $u_c, count($u), $contributions_c, count($contributions), $out, $detail);
        Native::copyBack($contributions_c, $contributions);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_output_covariance. Output covariance; delegates to the core. */
    public static function outputCovariance(array $c, int $m, array $v, array &$covariance): int
    {
        $ffi = Native::ffi();
        $c_c = Native::buffer($ffi, 'double', $c);
        $v_c = Native::buffer($ffi, 'double', $v);
        $covariance_c = Native::buffer($ffi, 'double', $covariance);
        $out = $ffi->new('uint32_t[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_output_covariance($c_c, count($c), $m, $v_c, count($v), $covariance_c, count($covariance), $out, $detail);
        Native::copyBack($covariance_c, $covariance);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_output_covariance_f32.  */
    public static function outputCovarianceF32(array $c, int $m, array $v, array &$covariance): int
    {
        $ffi = Native::ffi();
        $c_c = Native::buffer($ffi, 'float', $c);
        $v_c = Native::buffer($ffi, 'float', $v);
        $covariance_c = Native::buffer($ffi, 'float', $covariance);
        $out = $ffi->new('uint32_t[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_output_covariance_f32($c_c, count($c), $m, $v_c, count($v), $covariance_c, count($covariance), $out, $detail);
        Native::copyBack($covariance_c, $covariance);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_output_correlation. Output correlation; delegates to the core. */
    public static function outputCorrelation(array $uY, int $m, array &$correlation): int
    {
        $ffi = Native::ffi();
        $uY_c = Native::buffer($ffi, 'double', $uY);
        $correlation_c = Native::buffer($ffi, 'double', $correlation);
        $out = $ffi->new('uint32_t[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_output_correlation($uY_c, count($uY), $m, $correlation_c, count($correlation), $out, $detail);
        Native::copyBack($correlation_c, $correlation);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_output_correlation_f32.  */
    public static function outputCorrelationF32(array $uY, int $m, array &$correlation): int
    {
        $ffi = Native::ffi();
        $uY_c = Native::buffer($ffi, 'float', $uY);
        $correlation_c = Native::buffer($ffi, 'float', $correlation);
        $out = $ffi->new('uint32_t[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_output_correlation_f32($uY_c, count($uY), $m, $correlation_c, count($correlation), $out, $detail);
        Native::copyBack($correlation_c, $correlation);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_a_evaluation. Type a evaluation; delegates to the core. */
    public static function typeAEvaluation(array $values): float
    {
        $ffi = Native::ffi();
        $values_c = Native::buffer($ffi, 'double', $values);
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_a_evaluation($values_c, count($values), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_type_a_evaluation_f32.  */
    public static function typeAEvaluationF32(array $values): float
    {
        $ffi = Native::ffi();
        $values_c = Native::buffer($ffi, 'float', $values);
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_type_a_evaluation_f32($values_c, count($values), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_gum_validation. Gum validation; delegates to the core. */
    public static function gumValidation(float $y, float $uExpanded, float $low, float $high, float $uMc, int $significantDigits): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_gum_validation($y, $uExpanded, $low, $high, $uMc, $significantDigits, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_gum_validation_f32.  */
    public static function gumValidationF32(float $y, float $uExpanded, float $low, float $high, float $uMc, int $significantDigits): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_gum_validation_f32($y, $uExpanded, $low, $high, $uMc, $significantDigits, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_mc_multivariate_summary. Mc multivariate summary; delegates to the core. */
    public static function mcMultivariateSummary(array $values, int $m, array &$estimate, array &$covariance): int
    {
        $ffi = Native::ffi();
        $values_c = Native::buffer($ffi, 'double', $values);
        $estimate_c = Native::buffer($ffi, 'double', $estimate);
        $covariance_c = Native::buffer($ffi, 'double', $covariance);
        $out = $ffi->new('uint32_t[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_mc_multivariate_summary($values_c, count($values), $m, $estimate_c, count($estimate), $covariance_c, count($covariance), $out, $detail);
        Native::copyBack($estimate_c, $estimate);
        Native::copyBack($covariance_c, $covariance);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_mc_multivariate_summary_f32.  */
    public static function mcMultivariateSummaryF32(array $values, int $m, array &$estimate, array &$covariance): int
    {
        $ffi = Native::ffi();
        $values_c = Native::buffer($ffi, 'float', $values);
        $estimate_c = Native::buffer($ffi, 'float', $estimate);
        $covariance_c = Native::buffer($ffi, 'float', $covariance);
        $out = $ffi->new('uint32_t[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_mc_multivariate_summary_f32($values_c, count($values), $m, $estimate_c, count($estimate), $covariance_c, count($covariance), $out, $detail);
        Native::copyBack($estimate_c, $estimate);
        Native::copyBack($covariance_c, $covariance);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_mc_coverage_region_factor. Mc coverage region factor; delegates to the core. */
    public static function mcCoverageRegionFactor(array $values, int $m, array $estimate, array $covariance, float $p, array &$work): float
    {
        $ffi = Native::ffi();
        $values_c = Native::buffer($ffi, 'double', $values);
        $estimate_c = Native::buffer($ffi, 'double', $estimate);
        $covariance_c = Native::buffer($ffi, 'double', $covariance);
        $work_c = Native::buffer($ffi, 'double', $work);
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_mc_coverage_region_factor($values_c, count($values), $m, $estimate_c, count($estimate), $covariance_c, count($covariance), $p, $work_c, count($work), $out, $detail);
        Native::copyBack($work_c, $work);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_mc_coverage_region_factor_f32.  */
    public static function mcCoverageRegionFactorF32(array $values, int $m, array $estimate, array $covariance, float $p, array &$work): float
    {
        $ffi = Native::ffi();
        $values_c = Native::buffer($ffi, 'float', $values);
        $estimate_c = Native::buffer($ffi, 'float', $estimate);
        $covariance_c = Native::buffer($ffi, 'float', $covariance);
        $work_c = Native::buffer($ffi, 'float', $work);
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_mc_coverage_region_factor_f32($values_c, count($values), $m, $estimate_c, count($estimate), $covariance_c, count($covariance), $p, $work_c, count($work), $out, $detail);
        Native::copyBack($work_c, $work);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_second_order_standard_uncertainty. Second order standard uncertainty; delegates to the core. */
    public static function secondOrderStandardUncertainty(callable $model, array $x, array $u): float
    {
        $ffi = Native::ffi();
        $x_c = Native::buffer($ffi, 'double', $x);
        $u_c = Native::buffer($ffi, 'double', $u);
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_second_order_standard_uncertainty(Native::taylor($model), null, $x_c, count($x), $u_c, count($u), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_second_order_standard_uncertainty_f32.  */
    public static function secondOrderStandardUncertaintyF32(callable $model, array $x, array $u): float
    {
        $ffi = Native::ffi();
        $x_c = Native::buffer($ffi, 'float', $x);
        $u_c = Native::buffer($ffi, 'float', $u);
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_second_order_standard_uncertainty_f32(Native::taylor($model), null, $x_c, count($x), $u_c, count($u), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_uncertainty_budget. Uncertainty budget; delegates to the core. */
    public static function uncertaintyBudget(callable $model, array $x, array $u, array $nu, array $r, float $p, array &$c): float
    {
        $ffi = Native::ffi();
        $x_c = Native::buffer($ffi, 'double', $x);
        $u_c = Native::buffer($ffi, 'double', $u);
        $nu_c = Native::buffer($ffi, 'double', $nu);
        $r_c = Native::buffer($ffi, 'double', $r);
        $c_c = Native::buffer($ffi, 'double', $c);
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_uncertainty_budget(Native::taylor($model), null, $x_c, count($x), $u_c, count($u), $nu_c, count($nu), $r_c, count($r), $p, $c_c, count($c), $out, $detail);
        Native::copyBack($c_c, $c);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_uncertainty_budget_f32.  */
    public static function uncertaintyBudgetF32(callable $model, array $x, array $u, array $nu, array $r, float $p, array &$c): float
    {
        $ffi = Native::ffi();
        $x_c = Native::buffer($ffi, 'float', $x);
        $u_c = Native::buffer($ffi, 'float', $u);
        $nu_c = Native::buffer($ffi, 'float', $nu);
        $r_c = Native::buffer($ffi, 'float', $r);
        $c_c = Native::buffer($ffi, 'float', $c);
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_uncertainty_budget_f32(Native::taylor($model), null, $x_c, count($x), $u_c, count($u), $nu_c, count($nu), $r_c, count($r), $p, $c_c, count($c), $out, $detail);
        Native::copyBack($c_c, $c);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_monte_carlo_fixed_correlated. Monte carlo fixed correlated; delegates to the core. */
    public static function monteCarloFixedCorrelated(callable $model, array $mean, array $v, callable $rng, float $p, array &$work, array &$values): McSummaryValues
    {
        $ffi = Native::ffi();
        $mean_c = Native::buffer($ffi, 'double', $mean);
        $v_c = Native::buffer($ffi, 'double', $v);
        $work_c = Native::buffer($ffi, 'double', $work);
        $values_c = Native::buffer($ffi, 'double', $values);
        $out = $ffi->new('rm_gum_mc_summary_values[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_monte_carlo_fixed_correlated(Native::model($model), null, $mean_c, count($mean), $v_c, count($v), Native::random($rng), null, $p, $work_c, count($work), $values_c, count($values), $out, $detail);
        Native::copyBack($work_c, $work);
        Native::copyBack($values_c, $values);
        Native::check($status, $detail);
        return McSummaryValues::fromC($out[0]);
    }

    /** Call rm_gum_monte_carlo_fixed_correlated_f32.  */
    public static function monteCarloFixedCorrelatedF32(callable $model, array $mean, array $v, callable $rng, float $p, array &$work, array &$values): McSummaryValues
    {
        $ffi = Native::ffi();
        $mean_c = Native::buffer($ffi, 'float', $mean);
        $v_c = Native::buffer($ffi, 'float', $v);
        $work_c = Native::buffer($ffi, 'float', $work);
        $values_c = Native::buffer($ffi, 'float', $values);
        $out = $ffi->new('rm_gum_mc_summary_values_f32[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_monte_carlo_fixed_correlated_f32(Native::model($model), null, $mean_c, count($mean), $v_c, count($v), Native::random($rng), null, $p, $work_c, count($work), $values_c, count($values), $out, $detail);
        Native::copyBack($work_c, $work);
        Native::copyBack($values_c, $values);
        Native::check($status, $detail);
        return McSummaryValues::fromC($out[0]);
    }

    /** Call rm_gum_conformity_probability. Probability that the true value is inside the tolerance; NaN limit means absent. */
    public static function conformityProbability(float $y, float $u, float $nu, ?float $lower, ?float $upper): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_conformity_probability($y, $u, $nu, Native::absent($lower), Native::absent($upper), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_conformity_probability_f32.  */
    public static function conformityProbabilityF32(float $y, float $u, float $nu, ?float $lower, ?float $upper): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_conformity_probability_f32($y, $u, $nu, Native::absent($lower), Native::absent($upper), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_nonconformance_probability. Probability that the true value is outside the tolerance; NaN limit means absent. */
    public static function nonconformanceProbability(float $y, float $u, float $nu, ?float $lower, ?float $upper): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_nonconformance_probability($y, $u, $nu, Native::absent($lower), Native::absent($upper), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_nonconformance_probability_f32.  */
    public static function nonconformanceProbabilityF32(float $y, float $u, float $nu, ?float $lower, ?float $upper): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_nonconformance_probability_f32($y, $u, $nu, Native::absent($lower), Native::absent($upper), $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_acceptance_limits. Acceptance limits for a minimum conformity probability; out holds lower and upper. */
    public static function acceptanceLimits(float $lower, float $upper, float $u, float $minProbability): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[2]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_acceptance_limits($lower, $upper, $u, $minProbability, $out, $detail);
        Native::check($status, $detail);
        return Native::list($out, 2);
    }

    /** Call rm_gum_acceptance_limits_f32.  */
    public static function acceptanceLimitsF32(float $lower, float $upper, float $u, float $minProbability): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[2]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_acceptance_limits_f32($lower, $upper, $u, $minProbability, $out, $detail);
        Native::check($status, $detail);
        return Native::list($out, 2);
    }

    /** Call rm_gum_guard_band_simple. Simple guard band width. */
    public static function guardBandSimple(float $expandedUncertainty, float $multiplier): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_guard_band_simple($expandedUncertainty, $multiplier, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_guard_band_simple_f32.  */
    public static function guardBandSimpleF32(float $expandedUncertainty, float $multiplier): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_guard_band_simple_f32($expandedUncertainty, $multiplier, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_acceptance_limits_guarded. Acceptance limits from a guard band; out holds lower and upper. */
    public static function acceptanceLimitsGuarded(float $lower, float $upper, float $w): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[2]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_acceptance_limits_guarded($lower, $upper, $w, $out, $detail);
        Native::check($status, $detail);
        return Native::list($out, 2);
    }

    /** Call rm_gum_acceptance_limits_guarded_f32.  */
    public static function acceptanceLimitsGuardedF32(float $lower, float $upper, float $w): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[2]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_acceptance_limits_guarded_f32($lower, $upper, $w, $out, $detail);
        Native::check($status, $detail);
        return Native::list($out, 2);
    }

    /** Call rm_gum_conformity_decision. Conformity decision; rule 0 simple acceptance, 1 guard band (parameter w), 2 minimum probability (parameter p). Decision 0 accept, 1 reject. */
    public static function conformityDecision(float $y, float $u, ?float $lower, ?float $upper, int $rule, float $parameter): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('int32_t[1]'); $prob = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_conformity_decision($y, $u, Native::absent($lower), Native::absent($upper), $rule, $parameter, $out, $prob, $detail);
        Native::check($status, $detail);
        return ['decision' => $out[0], 'probability' => $prob[0]];
    }

    /** Call rm_gum_conformity_decision_f32.  */
    public static function conformityDecisionF32(float $y, float $u, ?float $lower, ?float $upper, int $rule, float $parameter): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('int32_t[1]'); $prob = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_conformity_decision_f32($y, $u, Native::absent($lower), Native::absent($upper), $rule, $parameter, $out, $prob, $detail);
        Native::check($status, $detail);
        return ['decision' => $out[0], 'probability' => $prob[0]];
    }

    /** Call rm_gum_measurement_capability_index. Measurement capability index. */
    public static function measurementCapabilityIndex(float $lower, float $upper, float $u): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_measurement_capability_index($lower, $upper, $u, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_measurement_capability_index_f32.  */
    public static function measurementCapabilityIndexF32(float $lower, float $upper, float $u): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_measurement_capability_index_f32($lower, $upper, $u, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_test_uncertainty_ratio. Test uncertainty ratio. */
    public static function testUncertaintyRatio(float $lower, float $upper, float $expandedUncertainty): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_test_uncertainty_ratio($lower, $upper, $expandedUncertainty, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_test_uncertainty_ratio_f32.  */
    public static function testUncertaintyRatioF32(float $lower, float $upper, float $expandedUncertainty): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_test_uncertainty_ratio_f32($lower, $upper, $expandedUncertainty, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_consumer_risk. Consumer risk; NaN limit means absent. */
    public static function consumerRisk(float $y0, float $u0, ?float $lower, ?float $upper, ?float $aLower, ?float $aUpper, float $uM): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_consumer_risk($y0, $u0, Native::absent($lower), Native::absent($upper), Native::absent($aLower), Native::absent($aUpper), $uM, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_consumer_risk_f32.  */
    public static function consumerRiskF32(float $y0, float $u0, ?float $lower, ?float $upper, ?float $aLower, ?float $aUpper, float $uM): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_consumer_risk_f32($y0, $u0, Native::absent($lower), Native::absent($upper), Native::absent($aLower), Native::absent($aUpper), $uM, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_producer_risk. Producer risk; NaN limit means absent. */
    public static function producerRisk(float $y0, float $u0, ?float $lower, ?float $upper, ?float $aLower, ?float $aUpper, float $uM): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_producer_risk($y0, $u0, Native::absent($lower), Native::absent($upper), Native::absent($aLower), Native::absent($aUpper), $uM, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_producer_risk_f32.  */
    public static function producerRiskF32(float $y0, float $u0, ?float $lower, ?float $upper, ?float $aLower, ?float $aUpper, float $uM): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_producer_risk_f32($y0, $u0, Native::absent($lower), Native::absent($upper), Native::absent($aLower), Native::absent($aUpper), $uM, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_en_number. En number from expanded uncertainties. */
    public static function enNumber(float $x, float $expandedUX, float $xRef, float $expandedURef): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_en_number($x, $expandedUX, $xRef, $expandedURef, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_en_number_f32.  */
    public static function enNumberF32(float $x, float $expandedUX, float $xRef, float $expandedURef): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_en_number_f32($x, $expandedUX, $xRef, $expandedURef, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_zeta_score. Zeta score. */
    public static function zetaScore(float $x, float $uX, float $xRef, float $uRef): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_zeta_score($x, $uX, $xRef, $uRef, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_zeta_score_f32.  */
    public static function zetaScoreF32(float $x, float $uX, float $xRef, float $uRef): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_zeta_score_f32($x, $uX, $xRef, $uRef, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_z_score. Z score. */
    public static function zScore(float $x, float $assigned, float $sigmaPt): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_z_score($x, $assigned, $sigmaPt, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_z_score_f32.  */
    public static function zScoreF32(float $x, float $assigned, float $sigmaPt): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_z_score_f32($x, $assigned, $sigmaPt, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_z_prime_score. Z prime score. */
    public static function zPrimeScore(float $x, float $assigned, float $sigmaPt, float $uAssigned): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_z_prime_score($x, $assigned, $sigmaPt, $uAssigned, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_z_prime_score_f32.  */
    public static function zPrimeScoreF32(float $x, float $assigned, float $sigmaPt, float $uAssigned): float
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[1]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_z_prime_score_f32($x, $assigned, $sigmaPt, $uAssigned, $out, $detail);
        Native::check($status, $detail);
        return $out[0];
    }

    /** Call rm_gum_degree_of_equivalence. Degree of equivalence; out holds d, `u_d` and 2 `u_d`. */
    public static function degreeOfEquivalence(float $x, float $uX, float $xRef, float $uRef, float $covariance): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_degree_of_equivalence($x, $uX, $xRef, $uRef, $covariance, $out, $detail);
        Native::check($status, $detail);
        return Native::list($out, 3);
    }

    /** Call rm_gum_degree_of_equivalence_f32.  */
    public static function degreeOfEquivalenceF32(float $x, float $uX, float $xRef, float $uRef, float $covariance): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_degree_of_equivalence_f32($x, $uX, $xRef, $uRef, $covariance, $out, $detail);
        Native::check($status, $detail);
        return Native::list($out, 3);
    }

    /** Call rm_gum_pairwise_degree_of_equivalence. Pairwise degree of equivalence; out holds d, `u_d` and 2 `u_d`. */
    public static function pairwiseDegreeOfEquivalence(float $xI, float $uI, float $xJ, float $uJ): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_pairwise_degree_of_equivalence($xI, $uI, $xJ, $uJ, $out, $detail);
        Native::check($status, $detail);
        return Native::list($out, 3);
    }

    /** Call rm_gum_pairwise_degree_of_equivalence_f32.  */
    public static function pairwiseDegreeOfEquivalenceF32(float $xI, float $uI, float $xJ, float $uJ): array
    {
        $ffi = Native::ffi();
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_pairwise_degree_of_equivalence_f32($xI, $uI, $xJ, $uJ, $out, $detail);
        Native::check($status, $detail);
        return Native::list($out, 3);
    }

    /** Call rm_gum_degree_of_equivalence_to_weighted_mean. Degree of equivalence to the weighted mean; out holds d, `u_d` and 2 `u_d`. */
    public static function degreeOfEquivalenceToWeightedMean(array $values, array $uncertainties, int $i): array
    {
        $ffi = Native::ffi();
        $values_c = Native::buffer($ffi, 'double', $values);
        $uncertainties_c = Native::buffer($ffi, 'double', $uncertainties);
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_degree_of_equivalence_to_weighted_mean($values_c, count($values), $uncertainties_c, count($uncertainties), $i, $out, $detail);
        Native::check($status, $detail);
        return Native::list($out, 3);
    }

    /** Call rm_gum_degree_of_equivalence_to_weighted_mean_f32.  */
    public static function degreeOfEquivalenceToWeightedMeanF32(array $values, array $uncertainties, int $i): array
    {
        $ffi = Native::ffi();
        $values_c = Native::buffer($ffi, 'float', $values);
        $uncertainties_c = Native::buffer($ffi, 'float', $uncertainties);
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_degree_of_equivalence_to_weighted_mean_f32($values_c, count($values), $uncertainties_c, count($uncertainties), $i, $out, $detail);
        Native::check($status, $detail);
        return Native::list($out, 3);
    }

    /** Call rm_gum_consistency_chi_square. Consistency chi square; out holds chi square, degrees of freedom and p. */
    public static function consistencyChiSquare(array $values, array $uncertainties): array
    {
        $ffi = Native::ffi();
        $values_c = Native::buffer($ffi, 'double', $values);
        $uncertainties_c = Native::buffer($ffi, 'double', $uncertainties);
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_consistency_chi_square($values_c, count($values), $uncertainties_c, count($uncertainties), $out, $detail);
        Native::check($status, $detail);
        return Native::list($out, 3);
    }

    /** Call rm_gum_consistency_chi_square_f32.  */
    public static function consistencyChiSquareF32(array $values, array $uncertainties): array
    {
        $ffi = Native::ffi();
        $values_c = Native::buffer($ffi, 'float', $values);
        $uncertainties_c = Native::buffer($ffi, 'float', $uncertainties);
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_consistency_chi_square_f32($values_c, count($values), $uncertainties_c, count($uncertainties), $out, $detail);
        Native::check($status, $detail);
        return Native::list($out, 3);
    }

    /** Call rm_gum_consensus_dersimonian_laird. DerSimonian-Laird consensus; out holds mean, its uncertainty and tau squared. */
    public static function consensusDersimonianLaird(array $values, array $uncertainties): array
    {
        $ffi = Native::ffi();
        $values_c = Native::buffer($ffi, 'double', $values);
        $uncertainties_c = Native::buffer($ffi, 'double', $uncertainties);
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_consensus_dersimonian_laird($values_c, count($values), $uncertainties_c, count($uncertainties), $out, $detail);
        Native::check($status, $detail);
        return Native::list($out, 3);
    }

    /** Call rm_gum_consensus_dersimonian_laird_f32.  */
    public static function consensusDersimonianLairdF32(array $values, array $uncertainties): array
    {
        $ffi = Native::ffi();
        $values_c = Native::buffer($ffi, 'float', $values);
        $uncertainties_c = Native::buffer($ffi, 'float', $uncertainties);
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_consensus_dersimonian_laird_f32($values_c, count($values), $uncertainties_c, count($uncertainties), $out, $detail);
        Native::check($status, $detail);
        return Native::list($out, 3);
    }

    /** Call rm_gum_consensus_mandel_paule. Mandel-Paule consensus; out holds mean, its uncertainty and tau squared. */
    public static function consensusMandelPaule(array $values, array $uncertainties): array
    {
        $ffi = Native::ffi();
        $values_c = Native::buffer($ffi, 'double', $values);
        $uncertainties_c = Native::buffer($ffi, 'double', $uncertainties);
        $out = $ffi->new('double[3]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_consensus_mandel_paule($values_c, count($values), $uncertainties_c, count($uncertainties), $out, $detail);
        Native::check($status, $detail);
        return Native::list($out, 3);
    }

    /** Call rm_gum_consensus_mandel_paule_f32.  */
    public static function consensusMandelPauleF32(array $values, array $uncertainties): array
    {
        $ffi = Native::ffi();
        $values_c = Native::buffer($ffi, 'float', $values);
        $uncertainties_c = Native::buffer($ffi, 'float', $uncertainties);
        $out = $ffi->new('float[3]');
        $detail = $ffi->new('rm_gum_error_detail[1]');
        $status = $ffi->rm_gum_consensus_mandel_paule_f32($values_c, count($values), $uncertainties_c, count($uncertainties), $out, $detail);
        Native::check($status, $detail);
        return Native::list($out, 3);
    }
}
