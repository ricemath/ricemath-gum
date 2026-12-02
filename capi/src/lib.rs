//! Tests of the C boundary.
#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;

    macro_rules! fixture {
        ($test:ident, $test32:ident, $core:path, $c:ident, $c32:ident, ($($a:expr),*), ($($b:expr),*)) => {
            fixture!(@one $test, f64, $core, $c, ($($a),*));
            fixture!(@one $test32, f32, $core, $c32, ($($b),*));
        };
        (@one $test:ident, $ty:ty, $core:path, $c:ident, ($($a:expr),*)) => {
            #[test]
            fn $test() {
                use $core as function;
                let expected = function::<$ty>($($a),*).unwrap();
                let mut out: $ty = -123.0;
                // SAFETY: arguments are live arrays or values, and out is writable.
                let status = unsafe { $c($($a),*, &mut out) };
                assert_eq!(status, RM_GUM_OK);
                assert_eq!(out.to_bits(), expected.to_bits());
            }
        };
        (@slice $test:ident, $test32:ident, $core:path, $c:ident, $c32:ident, ($($a:expr),*), ($($b:expr),*)) => {
            fixture!(@slice_one $test, f64, $core, $c, ($($a),*));
            fixture!(@slice_one $test32, f32, $core, $c32, ($($b),*));
        };
        (@slice_one $test:ident, $ty:ty, $core:path, $c:ident, ($($a:expr),*)) => {
            #[test]
            fn $test() {
                use $core as function;
                let expected = function::<$ty>($(&$a),*).unwrap();
                let mut out: $ty = -123.0;
                // SAFETY: the arrays are readable for their lengths and out is writable.
                let status = unsafe { $c($($a.as_ptr(), $a.len()),*, &mut out) };
                assert_eq!(status, RM_GUM_OK);
                assert_eq!(out.to_bits(), expected.to_bits());
            }
        };
    }
    fixture!(normal_cdf, normal_cdf_f32, ricemath_gum::normal::normal_cdf, rm_gum_normal_cdf, rm_gum_normal_cdf_f32, (-37.5), (-10.0));
    fixture!(normal_quantile, normal_quantile_f32, ricemath_gum::normal::normal_quantile, rm_gum_normal_quantile, rm_gum_normal_quantile_f32, (1e-300), (1.0000000031710769e-30));
    fixture!(student_t_cdf, student_t_cdf_f32, ricemath_gum::student_t::student_t_cdf, rm_gum_student_t_cdf, rm_gum_student_t_cdf_f32, (-100000000.0, 0.5), (-100000000.0, 0.5));
    fixture!(student_t_quantile, student_t_quantile_f32, ricemath_gum::student_t::student_t_quantile, rm_gum_student_t_quantile, rm_gum_student_t_quantile_f32, (1e-10, 0.5), (1.000000013351432e-10, 0.5));
    fixture!(coverage_factor, coverage_factor_f32, ricemath_gum::coverage::coverage_factor, rm_gum_coverage_factor, rm_gum_coverage_factor_f32, (0.5, 1.0), (0.5, 1.0));
    fixture!(expanded_uncertainty, expanded_uncertainty_f32, ricemath_gum::coverage::expanded_uncertainty, rm_gum_expanded_uncertainty, rm_gum_expanded_uncertainty_f32, (0.0, 0.95, 2.0), (0.0, 0.949999988079071, 2.0));
    fixture!(coverage_probability, coverage_probability_f32, ricemath_gum::coverage::coverage_probability, rm_gum_coverage_probability, rm_gum_coverage_probability_f32, (0.0, 1.0), (0.0, 1.0));
    fixture!(type_b_degrees_of_freedom, type_b_degrees_of_freedom_f32, ricemath_gum::welch::type_b_degrees_of_freedom, rm_gum_type_b_degrees_of_freedom, rm_gum_type_b_degrees_of_freedom_f32, (0.5), (0.5));
    fixture!(@slice effective_degrees_of_freedom, effective_degrees_of_freedom_f32, ricemath_gum::welch::effective_degrees_of_freedom, rm_gum_effective_degrees_of_freedom, rm_gum_effective_degrees_of_freedom_f32, ([1.0396036015931702], [3.8247319403238245], [50.0]), ([1.039603590965271], [3.8247318267822266], [50.0]));
    fixture!(@slice combined_standard_uncertainty, combined_standard_uncertainty_f32, ricemath_gum::combine::combined_standard_uncertainty, rm_gum_combined_standard_uncertainty, rm_gum_combined_standard_uncertainty_f32, ([-0.002173083131720221], [0.008765454478991595]), ([-0.002173083135858178], [0.008765454404056072]));
    fixture!(@slice combined_standard_uncertainty_correlated, combined_standard_uncertainty_correlated_f32, ricemath_gum::combine::combined_standard_uncertainty_correlated, rm_gum_combined_standard_uncertainty_correlated, rm_gum_combined_standard_uncertainty_correlated_f32, ([-0.11063790312305338], [0.0019507082519401692], [1.0]), ([-0.11063790321350098], [0.0019507082179188728], [1.0]));
    fixture!(@slice combined_standard_uncertainty_covariance, combined_standard_uncertainty_covariance_f32, ricemath_gum::combine::combined_standard_uncertainty_covariance, rm_gum_combined_standard_uncertainty_covariance, rm_gum_combined_standard_uncertainty_covariance_f32, ([-0.018203144528501282], [0.16339077404284894]), ([-0.018203144893050194], [0.16339077055454254]));
    macro_rules! checks {
        ($module:ident, $ty:ty, $cdf:ident, $quantile:ident, $t:ident, $expanded:ident, $combined:ident, $uniform:ident) => {
            mod $module {
                use super::*;
                #[test]
                fn boundary_rules() {
                    let mut out: $ty = -123.0;
                    // SAFETY: out points to a live writable float.
                    assert_eq!(unsafe { $cdf(0.0, &mut out) }, 0);
                    assert_eq!(out.to_bits(), (0.5 as $ty).to_bits());
                    // SAFETY: out points to a live writable float.
                    assert_eq!(unsafe { $quantile(0.5, &mut out) }, 0);
                    assert_eq!(out.to_bits(), ricemath_gum::normal_quantile::<$ty>(0.5).unwrap().to_bits());
                    out = -123.0;
                    // SAFETY: out points to a live writable float.
                    assert_eq!(unsafe { $quantile(1.5, &mut out) }, 257);
                    // SAFETY: out points to a live writable float.
                    assert_eq!(unsafe { $t(0.0, 0.0, &mut out) }, 513);
                    // SAFETY: out points to a live writable float.
                    assert_eq!(unsafe { $expanded(-1.0, 0.95, 2.0, &mut out) }, 257);
                    let c: [$ty; 2] = [1.0, 2.0];
                    let u: [$ty; 1] = [0.1];
                    // SAFETY: arrays are readable for the supplied lengths; out is writable.
                    assert_eq!(unsafe { $combined(c.as_ptr(), 2, u.as_ptr(), 1, &mut out) }, 769);
                    // SAFETY: the empty slice has a non-null pointer; out is writable.
                    assert_eq!(unsafe { $combined(c.as_ptr(), 0, u.as_ptr(), 1, &mut out) }, 257);
                    // SAFETY: null is rejected before dereferencing; other pointers are live.
                    assert_eq!(unsafe { $combined(c.as_ptr(), 2, core::ptr::null(), 0, &mut out) }, 772);
                    // SAFETY: null out is rejected before dereferencing; arrays are live.
                    assert_eq!(unsafe { $combined(c.as_ptr(), 2, u.as_ptr(), 1, core::ptr::null_mut()) }, 1284);
                    assert_eq!(out.to_bits(), (-123.0 as $ty).to_bits());
                    // SAFETY: out points to a live writable float.
                    assert_eq!(unsafe { $uniform(0, &mut out) }, 0);
                    assert_eq!(out.to_bits(), ricemath_gum::sampling::uniform_open::<$ty>(0).to_bits());
                }
            }
        };
    }
    checks!(double, f64, rm_gum_normal_cdf, rm_gum_normal_quantile, rm_gum_student_t_cdf, rm_gum_expanded_uncertainty, rm_gum_combined_standard_uncertainty, rm_gum_uniform_open);
    checks!(single, f32, rm_gum_normal_cdf_f32, rm_gum_normal_quantile_f32, rm_gum_student_t_cdf_f32, rm_gum_expanded_uncertainty_f32, rm_gum_combined_standard_uncertainty_f32, rm_gum_uniform_open_f32);

    #[test]
    fn status_and_static_strings() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["z"]), 2);
        assert_eq!(error_code(&Error::InvalidInput { name: "zz", reason: "r" }, &["z"]), 1);
        assert_eq!(rm_gum_error_kind(769), 1);
        for (code, name) in [(0, c"ok"), (1, c"invalid_input"), (2, c"no_value"), (3, c"no_convergence"), (4, c"null_pointer"), (5, c"panic"), (6, c"unknown_error"), (99, c"unknown")] {
            // SAFETY: each returned string is static and NUL-terminated.
            assert_eq!(unsafe { CStr::from_ptr(rm_gum_error_kind_name(code)) }, name);
        }
        // SAFETY: the returned version is static and NUL-terminated.
        assert_eq!(unsafe { CStr::from_ptr(rm_gum_version()) }.to_str().unwrap(), ricemath_gum::VERSION);
    }
}
