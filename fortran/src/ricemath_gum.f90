! Fortran binding of the C library (capi/include/ricemath_gum.h), through iso_c_binding.
! Written by fortran/tools/gen_binding.py: do not edit by hand.
! Each C function has a generic name gum_<name>. The kind of the real arguments picks the
! 64-bit function or the 32-bit function (C name ending in _f32).
! A function returns a status: 0 is success; gum_error_kind reads the kind of a failure.
module ricemath_gum
  use, intrinsic :: iso_c_binding
  implicit none
  public
  integer(c_int32_t), parameter :: RM_GUM_OK = 0_c_int32_t
  integer(c_int32_t), parameter :: RM_GUM_INVALID_INPUT = 1_c_int32_t
  integer(c_int32_t), parameter :: RM_GUM_NO_VALUE = 2_c_int32_t
  integer(c_int32_t), parameter :: RM_GUM_NO_CONVERGENCE = 3_c_int32_t
  integer(c_int32_t), parameter :: RM_GUM_NULL_POINTER = 4_c_int32_t
  integer(c_int32_t), parameter :: RM_GUM_PANIC = 5_c_int32_t
  integer(c_int32_t), parameter :: RM_GUM_UNKNOWN_ERROR = 6_c_int32_t
  integer(c_int32_t), parameter :: RM_GUM_DIST_NORMAL = 0_c_int32_t
  integer(c_int32_t), parameter :: RM_GUM_DIST_RECTANGULAR = 1_c_int32_t
  integer(c_int32_t), parameter :: RM_GUM_DIST_TRIANGULAR = 2_c_int32_t
  integer(c_int32_t), parameter :: RM_GUM_DIST_ARCSINE = 3_c_int32_t
  integer(c_int32_t), parameter :: RM_GUM_DIST_STUDENT_T = 4_c_int32_t
  integer(c_int32_t), parameter :: RM_GUM_MAX_INPUTS = 64_c_int32_t

  type, bind(c) :: rm_gum_error_detail
    integer(c_int32_t) :: code
    integer(c_int32_t) :: set
    integer(c_int64_t) :: expected
    integer(c_int64_t) :: found
    integer(c_int64_t) :: index
    real(c_double) :: expected_value
    real(c_double) :: found_value
    character(kind=c_char) :: field(32)
    character(kind=c_char) :: reason(128)
  end type rm_gum_error_detail
  type, bind(c) :: rm_gum_distribution
    real(c_double) :: a, b, c
    integer(c_int32_t) :: kind
  end type rm_gum_distribution
  type, bind(c) :: rm_gum_mc_summary_values
    real(c_double) :: mean, standard_uncertainty, symmetric_low, symmetric_high
    real(c_double) :: shortest_low, shortest_high
  end type rm_gum_mc_summary_values
  type, bind(c) :: rm_gum_mc_result
    type(rm_gum_mc_summary_values) :: summary
    integer(c_int64_t) :: trials, batches
    real(c_double) :: numerical_tolerance
  end type rm_gum_mc_result
  type, bind(c) :: rm_gum_distribution_f32
    real(c_float) :: a, b, c
    integer(c_int32_t) :: kind
  end type rm_gum_distribution_f32
  type, bind(c) :: rm_gum_mc_summary_values_f32
    real(c_float) :: mean, standard_uncertainty, symmetric_low, symmetric_high
    real(c_float) :: shortest_low, shortest_high
  end type rm_gum_mc_summary_values_f32
  type, bind(c) :: rm_gum_mc_result_f32
    type(rm_gum_mc_summary_values_f32) :: summary
    integer(c_int64_t) :: trials, batches
    real(c_float) :: numerical_tolerance
  end type rm_gum_mc_result_f32

  interface
    function rm_gum_error_kind(code) bind(c, name="rm_gum_error_kind") result(kind)
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: kind
    end function rm_gum_error_kind
    function rm_gum_error_kind_name(code) bind(c, name="rm_gum_error_kind_name") result(p)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: p
    end function rm_gum_error_kind_name
    function rm_gum_version() bind(c, name="rm_gum_version") result(p)
      import :: c_ptr
      type(c_ptr) :: p
    end function rm_gum_version
  end interface
  interface gum_normal_cdf
    function c_normal_cdf( &
      z, out, detail) &
      bind(c, name="rm_gum_normal_cdf") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: z
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_normal_cdf
    function c_normal_cdf_f32( &
      z, out, detail) &
      bind(c, name="rm_gum_normal_cdf_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: z
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_normal_cdf_f32
  end interface gum_normal_cdf
  interface gum_normal_quantile
    function c_normal_quantile( &
      p, out, detail) &
      bind(c, name="rm_gum_normal_quantile") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_normal_quantile
    function c_normal_quantile_f32( &
      p, out, detail) &
      bind(c, name="rm_gum_normal_quantile_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_normal_quantile_f32
  end interface gum_normal_quantile
  interface gum_student_t_cdf
    function c_student_t_cdf( &
      t, nu, out, detail) &
      bind(c, name="rm_gum_student_t_cdf") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: t
      real(c_double), value :: nu
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_student_t_cdf
    function c_student_t_cdf_f32( &
      t, nu, out, detail) &
      bind(c, name="rm_gum_student_t_cdf_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: t
      real(c_float), value :: nu
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_student_t_cdf_f32
  end interface gum_student_t_cdf
  interface gum_student_t_quantile
    function c_student_t_quantile( &
      p, nu, out, detail) &
      bind(c, name="rm_gum_student_t_quantile") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: p
      real(c_double), value :: nu
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_student_t_quantile
    function c_student_t_quantile_f32( &
      p, nu, out, detail) &
      bind(c, name="rm_gum_student_t_quantile_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: p
      real(c_float), value :: nu
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_student_t_quantile_f32
  end interface gum_student_t_quantile
  interface gum_coverage_factor
    function c_coverage_factor( &
      p, nu, out, detail) &
      bind(c, name="rm_gum_coverage_factor") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: p
      real(c_double), value :: nu
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_coverage_factor
    function c_coverage_factor_f32( &
      p, nu, out, detail) &
      bind(c, name="rm_gum_coverage_factor_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: p
      real(c_float), value :: nu
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_coverage_factor_f32
  end interface gum_coverage_factor
  interface gum_expanded_uncertainty
    function c_expanded_uncertainty( &
      u_c, p, nu, out, detail) &
      bind(c, name="rm_gum_expanded_uncertainty") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: u_c
      real(c_double), value :: p
      real(c_double), value :: nu
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_expanded_uncertainty
    function c_expanded_uncertainty_f32( &
      u_c, p, nu, out, detail) &
      bind(c, name="rm_gum_expanded_uncertainty_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: u_c
      real(c_float), value :: p
      real(c_float), value :: nu
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_expanded_uncertainty_f32
  end interface gum_expanded_uncertainty
  interface gum_coverage_probability
    function c_coverage_probability( &
      k, nu, out, detail) &
      bind(c, name="rm_gum_coverage_probability") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: k
      real(c_double), value :: nu
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_coverage_probability
    function c_coverage_probability_f32( &
      k, nu, out, detail) &
      bind(c, name="rm_gum_coverage_probability_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: k
      real(c_float), value :: nu
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_coverage_probability_f32
  end interface gum_coverage_probability
  interface gum_type_b_degrees_of_freedom
    function c_type_b_degrees_of_freedom( &
      relative_uncertainty, out, detail) &
      bind(c, name="rm_gum_type_b_degrees_of_freedom") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: relative_uncertainty
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_b_degrees_of_freedom
    function c_type_b_degrees_of_freedom_f32( &
      relative_uncertainty, out, detail) &
      bind(c, name="rm_gum_type_b_degrees_of_freedom_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: relative_uncertainty
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_b_degrees_of_freedom_f32
  end interface gum_type_b_degrees_of_freedom
  interface gum_combined_standard_uncertainty
    function c_combined_standard_uncertainty( &
      c, c_len, u, u_len, out, detail) &
      bind(c, name="rm_gum_combined_standard_uncertainty") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_double), intent(in) :: u(*)
      integer(c_size_t), value :: u_len
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_combined_standard_uncertainty
    function c_combined_standard_uncertainty_f32( &
      c, c_len, u, u_len, out, detail) &
      bind(c, name="rm_gum_combined_standard_uncertainty_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_float), intent(in) :: u(*)
      integer(c_size_t), value :: u_len
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_combined_standard_uncertainty_f32
  end interface gum_combined_standard_uncertainty
  interface gum_combined_standard_uncertainty_correlated
    function c_combined_standard_uncertainty_correlated( &
      c, c_len, u, u_len, r, r_len, &
      out, detail) &
      bind(c, name="rm_gum_combined_standard_uncertainty_correlated") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_double), intent(in) :: u(*)
      integer(c_size_t), value :: u_len
      real(c_double), intent(in) :: r(*)
      integer(c_size_t), value :: r_len
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_combined_standard_uncertainty_correlated
    function c_combined_standard_uncertainty_correlated_f32( &
      c, c_len, u, u_len, r, r_len, &
      out, detail) &
      bind(c, name="rm_gum_combined_standard_uncertainty_correlated_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_float), intent(in) :: u(*)
      integer(c_size_t), value :: u_len
      real(c_float), intent(in) :: r(*)
      integer(c_size_t), value :: r_len
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_combined_standard_uncertainty_correlated_f32
  end interface gum_combined_standard_uncertainty_correlated
  interface gum_combined_standard_uncertainty_covariance
    function c_combined_standard_uncertainty_covariance( &
      c, c_len, v, v_len, out, detail) &
      bind(c, name="rm_gum_combined_standard_uncertainty_covariance") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_double), intent(in) :: v(*)
      integer(c_size_t), value :: v_len
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_combined_standard_uncertainty_covariance
    function c_combined_standard_uncertainty_covariance_f32( &
      c, c_len, v, v_len, out, detail) &
      bind(c, name="rm_gum_combined_standard_uncertainty_covariance_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_float), intent(in) :: v(*)
      integer(c_size_t), value :: v_len
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_combined_standard_uncertainty_covariance_f32
  end interface gum_combined_standard_uncertainty_covariance
  interface gum_effective_degrees_of_freedom
    function c_effective_degrees_of_freedom( &
      c, c_len, u, u_len, nu, nu_len, &
      out, detail) &
      bind(c, name="rm_gum_effective_degrees_of_freedom") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_double), intent(in) :: u(*)
      integer(c_size_t), value :: u_len
      real(c_double), intent(in) :: nu(*)
      integer(c_size_t), value :: nu_len
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_effective_degrees_of_freedom
    function c_effective_degrees_of_freedom_f32( &
      c, c_len, u, u_len, nu, nu_len, &
      out, detail) &
      bind(c, name="rm_gum_effective_degrees_of_freedom_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_float), intent(in) :: u(*)
      integer(c_size_t), value :: u_len
      real(c_float), intent(in) :: nu(*)
      integer(c_size_t), value :: nu_len
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_effective_degrees_of_freedom_f32
  end interface gum_effective_degrees_of_freedom
  interface gum_uniform_open
    function c_uniform_open( &
      bits, out, detail) &
      bind(c, name="rm_gum_uniform_open") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      integer(c_int64_t), value :: bits
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_uniform_open
    function c_uniform_open_f32( &
      bits, out, detail) &
      bind(c, name="rm_gum_uniform_open_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      integer(c_int64_t), value :: bits
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_uniform_open_f32
  end interface gum_uniform_open
  interface gum_mc_summary
    function c_mc_summary( &
      values, values_len, p, out, detail) &
      bind(c, name="rm_gum_mc_summary") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      import :: rm_gum_mc_summary_values
      real(c_double), intent(inout) :: values(*)
      integer(c_size_t), value :: values_len
      real(c_double), value :: p
      type(rm_gum_mc_summary_values), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_mc_summary
    function c_mc_summary_f32( &
      values, values_len, p, out, detail) &
      bind(c, name="rm_gum_mc_summary_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      import :: rm_gum_mc_summary_values_f32
      real(c_float), intent(inout) :: values(*)
      integer(c_size_t), value :: values_len
      real(c_float), value :: p
      type(rm_gum_mc_summary_values_f32), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_mc_summary_f32
  end interface gum_mc_summary
  interface gum_sample
    function c_sample( &
      distribution, rng, rng_ctx, out, detail) &
      bind(c, name="rm_gum_sample") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_distribution
      import :: rm_gum_error_detail
      type(rm_gum_distribution), intent(in) :: distribution
      type(c_funptr), value :: rng
      type(c_ptr), value :: rng_ctx
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_sample
    function c_sample_f32( &
      distribution, rng, rng_ctx, out, detail) &
      bind(c, name="rm_gum_sample_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_distribution_f32
      import :: rm_gum_error_detail
      type(rm_gum_distribution_f32), intent(in) :: distribution
      type(c_funptr), value :: rng
      type(c_ptr), value :: rng_ctx
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_sample_f32
  end interface gum_sample
  interface gum_monte_carlo_fixed
    function c_monte_carlo_fixed( &
      model, model_ctx, inputs, inputs_len, rng, rng_ctx, &
      p, x, x_len, values, values_len, out, &
      detail) &
      bind(c, name="rm_gum_monte_carlo_fixed") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_distribution
      import :: rm_gum_error_detail
      import :: rm_gum_mc_summary_values
      type(c_funptr), value :: model
      type(c_ptr), value :: model_ctx
      type(rm_gum_distribution), intent(in) :: inputs(*)
      integer(c_size_t), value :: inputs_len
      type(c_funptr), value :: rng
      type(c_ptr), value :: rng_ctx
      real(c_double), value :: p
      real(c_double), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(inout) :: values(*)
      integer(c_size_t), value :: values_len
      type(rm_gum_mc_summary_values), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_monte_carlo_fixed
    function c_monte_carlo_fixed_f32( &
      model, model_ctx, inputs, inputs_len, rng, rng_ctx, &
      p, x, x_len, values, values_len, out, &
      detail) &
      bind(c, name="rm_gum_monte_carlo_fixed_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_distribution_f32
      import :: rm_gum_error_detail
      import :: rm_gum_mc_summary_values_f32
      type(c_funptr), value :: model
      type(c_ptr), value :: model_ctx
      type(rm_gum_distribution_f32), intent(in) :: inputs(*)
      integer(c_size_t), value :: inputs_len
      type(c_funptr), value :: rng
      type(c_ptr), value :: rng_ctx
      real(c_float), value :: p
      real(c_float), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(inout) :: values(*)
      integer(c_size_t), value :: values_len
      type(rm_gum_mc_summary_values_f32), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_monte_carlo_fixed_f32
  end interface gum_monte_carlo_fixed
  interface gum_monte_carlo_adaptive
    function c_monte_carlo_adaptive( &
      model, model_ctx, inputs, inputs_len, rng, rng_ctx, &
      p, significant_digits, x, x_len, values, values_len, &
      out, detail) &
      bind(c, name="rm_gum_monte_carlo_adaptive") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_distribution
      import :: rm_gum_error_detail
      import :: rm_gum_mc_result
      type(c_funptr), value :: model
      type(c_ptr), value :: model_ctx
      type(rm_gum_distribution), intent(in) :: inputs(*)
      integer(c_size_t), value :: inputs_len
      type(c_funptr), value :: rng
      type(c_ptr), value :: rng_ctx
      real(c_double), value :: p
      integer(c_int32_t), value :: significant_digits
      real(c_double), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(inout) :: values(*)
      integer(c_size_t), value :: values_len
      type(rm_gum_mc_result), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_monte_carlo_adaptive
    function c_monte_carlo_adaptive_f32( &
      model, model_ctx, inputs, inputs_len, rng, rng_ctx, &
      p, significant_digits, x, x_len, values, values_len, &
      out, detail) &
      bind(c, name="rm_gum_monte_carlo_adaptive_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_distribution_f32
      import :: rm_gum_error_detail
      import :: rm_gum_mc_result_f32
      type(c_funptr), value :: model
      type(c_ptr), value :: model_ctx
      type(rm_gum_distribution_f32), intent(in) :: inputs(*)
      integer(c_size_t), value :: inputs_len
      type(c_funptr), value :: rng
      type(c_ptr), value :: rng_ctx
      real(c_float), value :: p
      integer(c_int32_t), value :: significant_digits
      real(c_float), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(inout) :: values(*)
      integer(c_size_t), value :: values_len
      type(rm_gum_mc_result_f32), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_monte_carlo_adaptive_f32
  end interface gum_monte_carlo_adaptive
  interface gum_sensitivity_coefficients
    function c_sensitivity_coefficients( &
      model, model_ctx, x, x_len, c, c_len, &
      out, detail) &
      bind(c, name="rm_gum_sensitivity_coefficients") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      type(c_funptr), value :: model
      type(c_ptr), value :: model_ctx
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(inout) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_sensitivity_coefficients
    function c_sensitivity_coefficients_f32( &
      model, model_ctx, x, x_len, c, c_len, &
      out, detail) &
      bind(c, name="rm_gum_sensitivity_coefficients_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      type(c_funptr), value :: model
      type(c_ptr), value :: model_ctx
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(inout) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_sensitivity_coefficients_f32
  end interface gum_sensitivity_coefficients
  interface gum_mixed_derivatives
    function c_mixed_derivatives( &
      model, model_ctx, x, x_len, i, j, &
      out, detail) &
      bind(c, name="rm_gum_mixed_derivatives") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      type(c_funptr), value :: model
      type(c_ptr), value :: model_ctx
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), value :: i
      integer(c_size_t), value :: j
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_mixed_derivatives
    function c_mixed_derivatives_f32( &
      model, model_ctx, x, x_len, i, j, &
      out, detail) &
      bind(c, name="rm_gum_mixed_derivatives_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      type(c_funptr), value :: model
      type(c_ptr), value :: model_ctx
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      integer(c_size_t), value :: i
      integer(c_size_t), value :: j
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_mixed_derivatives_f32
  end interface gum_mixed_derivatives
  interface gum_coverage_factor_trapezoidal
    function c_coverage_factor_trapezoidal( &
      p, beta, out, detail) &
      bind(c, name="rm_gum_coverage_factor_trapezoidal") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: p
      real(c_double), value :: beta
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_coverage_factor_trapezoidal
    function c_coverage_factor_trapezoidal_f32( &
      p, beta, out, detail) &
      bind(c, name="rm_gum_coverage_factor_trapezoidal_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: p
      real(c_float), value :: beta
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_coverage_factor_trapezoidal_f32
  end interface gum_coverage_factor_trapezoidal
  interface gum_coverage_probability_trapezoidal
    function c_coverage_probability_trapezoidal( &
      k, beta, out, detail) &
      bind(c, name="rm_gum_coverage_probability_trapezoidal") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: k
      real(c_double), value :: beta
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_coverage_probability_trapezoidal
    function c_coverage_probability_trapezoidal_f32( &
      k, beta, out, detail) &
      bind(c, name="rm_gum_coverage_probability_trapezoidal_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: k
      real(c_float), value :: beta
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_coverage_probability_trapezoidal_f32
  end interface gum_coverage_probability_trapezoidal
  interface gum_coverage_factor_arcsine
    function c_coverage_factor_arcsine( &
      p, out, detail) &
      bind(c, name="rm_gum_coverage_factor_arcsine") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_coverage_factor_arcsine
    function c_coverage_factor_arcsine_f32( &
      p, out, detail) &
      bind(c, name="rm_gum_coverage_factor_arcsine_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_coverage_factor_arcsine_f32
  end interface gum_coverage_factor_arcsine
  interface gum_type_b_rectangular
    function c_type_b_rectangular( &
      half_width, out, detail) &
      bind(c, name="rm_gum_type_b_rectangular") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: half_width
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_b_rectangular
    function c_type_b_rectangular_f32( &
      half_width, out, detail) &
      bind(c, name="rm_gum_type_b_rectangular_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: half_width
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_b_rectangular_f32
  end interface gum_type_b_rectangular
  interface gum_type_b_triangular
    function c_type_b_triangular( &
      half_width, out, detail) &
      bind(c, name="rm_gum_type_b_triangular") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: half_width
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_b_triangular
    function c_type_b_triangular_f32( &
      half_width, out, detail) &
      bind(c, name="rm_gum_type_b_triangular_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: half_width
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_b_triangular_f32
  end interface gum_type_b_triangular
  interface gum_type_b_arcsine
    function c_type_b_arcsine( &
      half_width, out, detail) &
      bind(c, name="rm_gum_type_b_arcsine") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: half_width
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_b_arcsine
    function c_type_b_arcsine_f32( &
      half_width, out, detail) &
      bind(c, name="rm_gum_type_b_arcsine_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: half_width
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_b_arcsine_f32
  end interface gum_type_b_arcsine
  interface gum_type_b_trapezoidal
    function c_type_b_trapezoidal( &
      half_width, beta, out, detail) &
      bind(c, name="rm_gum_type_b_trapezoidal") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: half_width
      real(c_double), value :: beta
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_b_trapezoidal
    function c_type_b_trapezoidal_f32( &
      half_width, beta, out, detail) &
      bind(c, name="rm_gum_type_b_trapezoidal_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: half_width
      real(c_float), value :: beta
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_b_trapezoidal_f32
  end interface gum_type_b_trapezoidal
  interface gum_type_b_curvilinear_trapezoidal
    function c_type_b_curvilinear_trapezoidal( &
      half_width, d, out, detail) &
      bind(c, name="rm_gum_type_b_curvilinear_trapezoidal") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: half_width
      real(c_double), value :: d
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_b_curvilinear_trapezoidal
    function c_type_b_curvilinear_trapezoidal_f32( &
      half_width, d, out, detail) &
      bind(c, name="rm_gum_type_b_curvilinear_trapezoidal_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: half_width
      real(c_float), value :: d
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_b_curvilinear_trapezoidal_f32
  end interface gum_type_b_curvilinear_trapezoidal
  interface gum_relative_uncertainty_power_model
    function c_relative_uncertainty_power_model( &
      p, p_len, x, x_len, u, u_len, &
      out, detail) &
      bind(c, name="rm_gum_relative_uncertainty_power_model") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: p(*)
      integer(c_size_t), value :: p_len
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: u(*)
      integer(c_size_t), value :: u_len
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_relative_uncertainty_power_model
    function c_relative_uncertainty_power_model_f32( &
      p, p_len, x, x_len, u, u_len, &
      out, detail) &
      bind(c, name="rm_gum_relative_uncertainty_power_model_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: p(*)
      integer(c_size_t), value :: p_len
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: u(*)
      integer(c_size_t), value :: u_len
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_relative_uncertainty_power_model_f32
  end interface gum_relative_uncertainty_power_model
  interface gum_type_a_covariance_of_means
    function c_type_a_covariance_of_means( &
      x, x_len, y, y_len, out, detail) &
      bind(c, name="rm_gum_type_a_covariance_of_means") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_a_covariance_of_means
    function c_type_a_covariance_of_means_f32( &
      x, x_len, y, y_len, out, detail) &
      bind(c, name="rm_gum_type_a_covariance_of_means_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_a_covariance_of_means_f32
  end interface gum_type_a_covariance_of_means
  interface gum_type_a_correlation
    function c_type_a_correlation( &
      x, x_len, y, y_len, out, detail) &
      bind(c, name="rm_gum_type_a_correlation") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_a_correlation
    function c_type_a_correlation_f32( &
      x, x_len, y, y_len, out, detail) &
      bind(c, name="rm_gum_type_a_correlation_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_a_correlation_f32
  end interface gum_type_a_correlation
  interface gum_coverage_region_probability
    function c_coverage_region_probability( &
      k, m, out, detail) &
      bind(c, name="rm_gum_coverage_region_probability") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: k
      integer(c_int32_t), value :: m
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_coverage_region_probability
    function c_coverage_region_probability_f32( &
      k, m, out, detail) &
      bind(c, name="rm_gum_coverage_region_probability_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: k
      integer(c_int32_t), value :: m
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_coverage_region_probability_f32
  end interface gum_coverage_region_probability
  interface gum_coverage_region_factor
    function c_coverage_region_factor( &
      p, m, out, detail) &
      bind(c, name="rm_gum_coverage_region_factor") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: p
      integer(c_int32_t), value :: m
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_coverage_region_factor
    function c_coverage_region_factor_f32( &
      p, m, out, detail) &
      bind(c, name="rm_gum_coverage_region_factor_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: p
      integer(c_int32_t), value :: m
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_coverage_region_factor_f32
  end interface gum_coverage_region_factor
  interface gum_uncertainty_contributions
    function c_uncertainty_contributions( &
      c, c_len, u, u_len, contributions, contributions_len, &
      out, detail) &
      bind(c, name="rm_gum_uncertainty_contributions") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_double), intent(in) :: u(*)
      integer(c_size_t), value :: u_len
      real(c_double), intent(inout) :: contributions(*)
      integer(c_size_t), value :: contributions_len
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_uncertainty_contributions
    function c_uncertainty_contributions_f32( &
      c, c_len, u, u_len, contributions, contributions_len, &
      out, detail) &
      bind(c, name="rm_gum_uncertainty_contributions_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_float), intent(in) :: u(*)
      integer(c_size_t), value :: u_len
      real(c_float), intent(inout) :: contributions(*)
      integer(c_size_t), value :: contributions_len
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_uncertainty_contributions_f32
  end interface gum_uncertainty_contributions
  interface gum_contribution_shares
    function c_contribution_shares( &
      c, c_len, u, u_len, contributions, contributions_len, &
      out, detail) &
      bind(c, name="rm_gum_contribution_shares") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_double), intent(in) :: u(*)
      integer(c_size_t), value :: u_len
      real(c_double), intent(inout) :: contributions(*)
      integer(c_size_t), value :: contributions_len
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_contribution_shares
    function c_contribution_shares_f32( &
      c, c_len, u, u_len, contributions, contributions_len, &
      out, detail) &
      bind(c, name="rm_gum_contribution_shares_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_float), intent(in) :: u(*)
      integer(c_size_t), value :: u_len
      real(c_float), intent(inout) :: contributions(*)
      integer(c_size_t), value :: contributions_len
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_contribution_shares_f32
  end interface gum_contribution_shares
  interface gum_output_covariance
    function c_output_covariance( &
      c, c_len, m, v, v_len, covariance, &
      covariance_len, out, detail) &
      bind(c, name="rm_gum_output_covariance") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      integer(c_size_t), value :: m
      real(c_double), intent(in) :: v(*)
      integer(c_size_t), value :: v_len
      real(c_double), intent(inout) :: covariance(*)
      integer(c_size_t), value :: covariance_len
      integer(c_int32_t), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_output_covariance
    function c_output_covariance_f32( &
      c, c_len, m, v, v_len, covariance, &
      covariance_len, out, detail) &
      bind(c, name="rm_gum_output_covariance_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      integer(c_size_t), value :: m
      real(c_float), intent(in) :: v(*)
      integer(c_size_t), value :: v_len
      real(c_float), intent(inout) :: covariance(*)
      integer(c_size_t), value :: covariance_len
      integer(c_int32_t), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_output_covariance_f32
  end interface gum_output_covariance
  interface gum_output_correlation
    function c_output_correlation( &
      u_y, u_y_len, m, correlation, correlation_len, out, &
      detail) &
      bind(c, name="rm_gum_output_correlation") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: u_y(*)
      integer(c_size_t), value :: u_y_len
      integer(c_size_t), value :: m
      real(c_double), intent(inout) :: correlation(*)
      integer(c_size_t), value :: correlation_len
      integer(c_int32_t), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_output_correlation
    function c_output_correlation_f32( &
      u_y, u_y_len, m, correlation, correlation_len, out, &
      detail) &
      bind(c, name="rm_gum_output_correlation_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: u_y(*)
      integer(c_size_t), value :: u_y_len
      integer(c_size_t), value :: m
      real(c_float), intent(inout) :: correlation(*)
      integer(c_size_t), value :: correlation_len
      integer(c_int32_t), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_output_correlation_f32
  end interface gum_output_correlation
  interface gum_type_a_evaluation
    function c_type_a_evaluation( &
      values, values_len, out, detail) &
      bind(c, name="rm_gum_type_a_evaluation") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_a_evaluation
    function c_type_a_evaluation_f32( &
      values, values_len, out, detail) &
      bind(c, name="rm_gum_type_a_evaluation_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_type_a_evaluation_f32
  end interface gum_type_a_evaluation
  interface gum_gum_validation
    function c_gum_validation( &
      y, u_expanded, low, high, u_mc, significant_digits, &
      out, detail) &
      bind(c, name="rm_gum_gum_validation") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: y
      real(c_double), value :: u_expanded
      real(c_double), value :: low
      real(c_double), value :: high
      real(c_double), value :: u_mc
      integer(c_int32_t), value :: significant_digits
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_gum_validation
    function c_gum_validation_f32( &
      y, u_expanded, low, high, u_mc, significant_digits, &
      out, detail) &
      bind(c, name="rm_gum_gum_validation_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: y
      real(c_float), value :: u_expanded
      real(c_float), value :: low
      real(c_float), value :: high
      real(c_float), value :: u_mc
      integer(c_int32_t), value :: significant_digits
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_gum_validation_f32
  end interface gum_gum_validation
  interface gum_mc_multivariate_summary
    function c_mc_multivariate_summary( &
      values, values_len, m, estimate, estimate_len, covariance, &
      covariance_len, out, detail) &
      bind(c, name="rm_gum_mc_multivariate_summary") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      integer(c_size_t), value :: m
      real(c_double), intent(inout) :: estimate(*)
      integer(c_size_t), value :: estimate_len
      real(c_double), intent(inout) :: covariance(*)
      integer(c_size_t), value :: covariance_len
      integer(c_int32_t), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_mc_multivariate_summary
    function c_mc_multivariate_summary_f32( &
      values, values_len, m, estimate, estimate_len, covariance, &
      covariance_len, out, detail) &
      bind(c, name="rm_gum_mc_multivariate_summary_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      integer(c_size_t), value :: m
      real(c_float), intent(inout) :: estimate(*)
      integer(c_size_t), value :: estimate_len
      real(c_float), intent(inout) :: covariance(*)
      integer(c_size_t), value :: covariance_len
      integer(c_int32_t), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_mc_multivariate_summary_f32
  end interface gum_mc_multivariate_summary
  interface gum_mc_coverage_region_factor
    function c_mc_coverage_region_factor( &
      values, values_len, m, estimate, estimate_len, covariance, &
      covariance_len, p, work, work_len, out, detail) &
      bind(c, name="rm_gum_mc_coverage_region_factor") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      integer(c_size_t), value :: m
      real(c_double), intent(in) :: estimate(*)
      integer(c_size_t), value :: estimate_len
      real(c_double), intent(in) :: covariance(*)
      integer(c_size_t), value :: covariance_len
      real(c_double), value :: p
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_mc_coverage_region_factor
    function c_mc_coverage_region_factor_f32( &
      values, values_len, m, estimate, estimate_len, covariance, &
      covariance_len, p, work, work_len, out, detail) &
      bind(c, name="rm_gum_mc_coverage_region_factor_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      integer(c_size_t), value :: m
      real(c_float), intent(in) :: estimate(*)
      integer(c_size_t), value :: estimate_len
      real(c_float), intent(in) :: covariance(*)
      integer(c_size_t), value :: covariance_len
      real(c_float), value :: p
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_mc_coverage_region_factor_f32
  end interface gum_mc_coverage_region_factor
  interface gum_second_order_standard_uncertainty
    function c_second_order_standard_uncertainty( &
      model, model_ctx, x, x_len, u, u_len, &
      out, detail) &
      bind(c, name="rm_gum_second_order_standard_uncertainty") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      type(c_funptr), value :: model
      type(c_ptr), value :: model_ctx
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: u(*)
      integer(c_size_t), value :: u_len
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_second_order_standard_uncertainty
    function c_second_order_standard_uncertainty_f32( &
      model, model_ctx, x, x_len, u, u_len, &
      out, detail) &
      bind(c, name="rm_gum_second_order_standard_uncertainty_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      type(c_funptr), value :: model
      type(c_ptr), value :: model_ctx
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: u(*)
      integer(c_size_t), value :: u_len
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_second_order_standard_uncertainty_f32
  end interface gum_second_order_standard_uncertainty
  interface gum_uncertainty_budget
    function c_uncertainty_budget( &
      model, model_ctx, x, x_len, u, u_len, &
      nu, nu_len, r, r_len, p, c, &
      c_len, out, detail) &
      bind(c, name="rm_gum_uncertainty_budget") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      type(c_funptr), value :: model
      type(c_ptr), value :: model_ctx
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: u(*)
      integer(c_size_t), value :: u_len
      real(c_double), intent(in) :: nu(*)
      integer(c_size_t), value :: nu_len
      real(c_double), intent(in) :: r(*)
      integer(c_size_t), value :: r_len
      real(c_double), value :: p
      real(c_double), intent(inout) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_uncertainty_budget
    function c_uncertainty_budget_f32( &
      model, model_ctx, x, x_len, u, u_len, &
      nu, nu_len, r, r_len, p, c, &
      c_len, out, detail) &
      bind(c, name="rm_gum_uncertainty_budget_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      type(c_funptr), value :: model
      type(c_ptr), value :: model_ctx
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: u(*)
      integer(c_size_t), value :: u_len
      real(c_float), intent(in) :: nu(*)
      integer(c_size_t), value :: nu_len
      real(c_float), intent(in) :: r(*)
      integer(c_size_t), value :: r_len
      real(c_float), value :: p
      real(c_float), intent(inout) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_uncertainty_budget_f32
  end interface gum_uncertainty_budget
  interface gum_monte_carlo_fixed_correlated
    function c_monte_carlo_fixed_correlated( &
      model, model_ctx, mean, mean_len, v, v_len, &
      rng, rng_ctx, p, work, work_len, values, &
      values_len, out, detail) &
      bind(c, name="rm_gum_monte_carlo_fixed_correlated") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      import :: rm_gum_mc_summary_values
      type(c_funptr), value :: model
      type(c_ptr), value :: model_ctx
      real(c_double), intent(in) :: mean(*)
      integer(c_size_t), value :: mean_len
      real(c_double), intent(in) :: v(*)
      integer(c_size_t), value :: v_len
      type(c_funptr), value :: rng
      type(c_ptr), value :: rng_ctx
      real(c_double), value :: p
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: values(*)
      integer(c_size_t), value :: values_len
      type(rm_gum_mc_summary_values), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_monte_carlo_fixed_correlated
    function c_monte_carlo_fixed_correlated_f32( &
      model, model_ctx, mean, mean_len, v, v_len, &
      rng, rng_ctx, p, work, work_len, values, &
      values_len, out, detail) &
      bind(c, name="rm_gum_monte_carlo_fixed_correlated_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      import :: rm_gum_mc_summary_values_f32
      type(c_funptr), value :: model
      type(c_ptr), value :: model_ctx
      real(c_float), intent(in) :: mean(*)
      integer(c_size_t), value :: mean_len
      real(c_float), intent(in) :: v(*)
      integer(c_size_t), value :: v_len
      type(c_funptr), value :: rng
      type(c_ptr), value :: rng_ctx
      real(c_float), value :: p
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: values(*)
      integer(c_size_t), value :: values_len
      type(rm_gum_mc_summary_values_f32), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_monte_carlo_fixed_correlated_f32
  end interface gum_monte_carlo_fixed_correlated
  interface gum_conformity_probability
    function c_conformity_probability( &
      y, u, nu, lower, upper, out, &
      detail) &
      bind(c, name="rm_gum_conformity_probability") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: y
      real(c_double), value :: u
      real(c_double), value :: nu
      real(c_double), value :: lower
      real(c_double), value :: upper
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_conformity_probability
    function c_conformity_probability_f32( &
      y, u, nu, lower, upper, out, &
      detail) &
      bind(c, name="rm_gum_conformity_probability_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: y
      real(c_float), value :: u
      real(c_float), value :: nu
      real(c_float), value :: lower
      real(c_float), value :: upper
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_conformity_probability_f32
  end interface gum_conformity_probability
  interface gum_nonconformance_probability
    function c_nonconformance_probability( &
      y, u, nu, lower, upper, out, &
      detail) &
      bind(c, name="rm_gum_nonconformance_probability") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: y
      real(c_double), value :: u
      real(c_double), value :: nu
      real(c_double), value :: lower
      real(c_double), value :: upper
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_nonconformance_probability
    function c_nonconformance_probability_f32( &
      y, u, nu, lower, upper, out, &
      detail) &
      bind(c, name="rm_gum_nonconformance_probability_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: y
      real(c_float), value :: u
      real(c_float), value :: nu
      real(c_float), value :: lower
      real(c_float), value :: upper
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_nonconformance_probability_f32
  end interface gum_nonconformance_probability
  interface gum_acceptance_limits
    function c_acceptance_limits( &
      lower, upper, u, min_probability, out, detail) &
      bind(c, name="rm_gum_acceptance_limits") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: lower
      real(c_double), value :: upper
      real(c_double), value :: u
      real(c_double), value :: min_probability
      real(c_double), intent(inout) :: out(*)
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_acceptance_limits
    function c_acceptance_limits_f32( &
      lower, upper, u, min_probability, out, detail) &
      bind(c, name="rm_gum_acceptance_limits_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: lower
      real(c_float), value :: upper
      real(c_float), value :: u
      real(c_float), value :: min_probability
      real(c_float), intent(inout) :: out(*)
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_acceptance_limits_f32
  end interface gum_acceptance_limits
  interface gum_guard_band_simple
    function c_guard_band_simple( &
      expanded_uncertainty, multiplier, out, detail) &
      bind(c, name="rm_gum_guard_band_simple") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: expanded_uncertainty
      real(c_double), value :: multiplier
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_guard_band_simple
    function c_guard_band_simple_f32( &
      expanded_uncertainty, multiplier, out, detail) &
      bind(c, name="rm_gum_guard_band_simple_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: expanded_uncertainty
      real(c_float), value :: multiplier
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_guard_band_simple_f32
  end interface gum_guard_band_simple
  interface gum_acceptance_limits_guarded
    function c_acceptance_limits_guarded( &
      lower, upper, w, out, detail) &
      bind(c, name="rm_gum_acceptance_limits_guarded") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: lower
      real(c_double), value :: upper
      real(c_double), value :: w
      real(c_double), intent(inout) :: out(*)
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_acceptance_limits_guarded
    function c_acceptance_limits_guarded_f32( &
      lower, upper, w, out, detail) &
      bind(c, name="rm_gum_acceptance_limits_guarded_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: lower
      real(c_float), value :: upper
      real(c_float), value :: w
      real(c_float), intent(inout) :: out(*)
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_acceptance_limits_guarded_f32
  end interface gum_acceptance_limits_guarded
  interface gum_conformity_decision
    function c_conformity_decision( &
      y, u, lower, upper, rule, parameter, &
      out_decision, out_probability, detail) &
      bind(c, name="rm_gum_conformity_decision") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: y
      real(c_double), value :: u
      real(c_double), value :: lower
      real(c_double), value :: upper
      integer(c_int32_t), value :: rule
      real(c_double), value :: parameter
      integer(c_int32_t), intent(out) :: out_decision
      real(c_double), intent(out) :: out_probability
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_conformity_decision
    function c_conformity_decision_f32( &
      y, u, lower, upper, rule, parameter, &
      out_decision, out_probability, detail) &
      bind(c, name="rm_gum_conformity_decision_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: y
      real(c_float), value :: u
      real(c_float), value :: lower
      real(c_float), value :: upper
      integer(c_int32_t), value :: rule
      real(c_float), value :: parameter
      integer(c_int32_t), intent(out) :: out_decision
      real(c_float), intent(out) :: out_probability
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_conformity_decision_f32
  end interface gum_conformity_decision
  interface gum_measurement_capability_index
    function c_measurement_capability_index( &
      lower, upper, u, out, detail) &
      bind(c, name="rm_gum_measurement_capability_index") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: lower
      real(c_double), value :: upper
      real(c_double), value :: u
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_measurement_capability_index
    function c_measurement_capability_index_f32( &
      lower, upper, u, out, detail) &
      bind(c, name="rm_gum_measurement_capability_index_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: lower
      real(c_float), value :: upper
      real(c_float), value :: u
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_measurement_capability_index_f32
  end interface gum_measurement_capability_index
  interface gum_test_uncertainty_ratio
    function c_test_uncertainty_ratio( &
      lower, upper, expanded_uncertainty, out, detail) &
      bind(c, name="rm_gum_test_uncertainty_ratio") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: lower
      real(c_double), value :: upper
      real(c_double), value :: expanded_uncertainty
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_test_uncertainty_ratio
    function c_test_uncertainty_ratio_f32( &
      lower, upper, expanded_uncertainty, out, detail) &
      bind(c, name="rm_gum_test_uncertainty_ratio_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: lower
      real(c_float), value :: upper
      real(c_float), value :: expanded_uncertainty
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_test_uncertainty_ratio_f32
  end interface gum_test_uncertainty_ratio
  interface gum_consumer_risk
    function c_consumer_risk( &
      y0, u0, lower, upper, a_lower, a_upper, &
      u_m, out, detail) &
      bind(c, name="rm_gum_consumer_risk") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: y0
      real(c_double), value :: u0
      real(c_double), value :: lower
      real(c_double), value :: upper
      real(c_double), value :: a_lower
      real(c_double), value :: a_upper
      real(c_double), value :: u_m
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_consumer_risk
    function c_consumer_risk_f32( &
      y0, u0, lower, upper, a_lower, a_upper, &
      u_m, out, detail) &
      bind(c, name="rm_gum_consumer_risk_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: y0
      real(c_float), value :: u0
      real(c_float), value :: lower
      real(c_float), value :: upper
      real(c_float), value :: a_lower
      real(c_float), value :: a_upper
      real(c_float), value :: u_m
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_consumer_risk_f32
  end interface gum_consumer_risk
  interface gum_producer_risk
    function c_producer_risk( &
      y0, u0, lower, upper, a_lower, a_upper, &
      u_m, out, detail) &
      bind(c, name="rm_gum_producer_risk") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: y0
      real(c_double), value :: u0
      real(c_double), value :: lower
      real(c_double), value :: upper
      real(c_double), value :: a_lower
      real(c_double), value :: a_upper
      real(c_double), value :: u_m
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_producer_risk
    function c_producer_risk_f32( &
      y0, u0, lower, upper, a_lower, a_upper, &
      u_m, out, detail) &
      bind(c, name="rm_gum_producer_risk_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: y0
      real(c_float), value :: u0
      real(c_float), value :: lower
      real(c_float), value :: upper
      real(c_float), value :: a_lower
      real(c_float), value :: a_upper
      real(c_float), value :: u_m
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_producer_risk_f32
  end interface gum_producer_risk
  interface gum_en_number
    function c_en_number( &
      x, expanded_u_x, x_ref, expanded_u_ref, out, detail) &
      bind(c, name="rm_gum_en_number") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: x
      real(c_double), value :: expanded_u_x
      real(c_double), value :: x_ref
      real(c_double), value :: expanded_u_ref
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_en_number
    function c_en_number_f32( &
      x, expanded_u_x, x_ref, expanded_u_ref, out, detail) &
      bind(c, name="rm_gum_en_number_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: x
      real(c_float), value :: expanded_u_x
      real(c_float), value :: x_ref
      real(c_float), value :: expanded_u_ref
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_en_number_f32
  end interface gum_en_number
  interface gum_zeta_score
    function c_zeta_score( &
      x, u_x, x_ref, u_ref, out, detail) &
      bind(c, name="rm_gum_zeta_score") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: x
      real(c_double), value :: u_x
      real(c_double), value :: x_ref
      real(c_double), value :: u_ref
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_zeta_score
    function c_zeta_score_f32( &
      x, u_x, x_ref, u_ref, out, detail) &
      bind(c, name="rm_gum_zeta_score_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: x
      real(c_float), value :: u_x
      real(c_float), value :: x_ref
      real(c_float), value :: u_ref
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_zeta_score_f32
  end interface gum_zeta_score
  interface gum_z_score
    function c_z_score( &
      x, assigned, sigma_pt, out, detail) &
      bind(c, name="rm_gum_z_score") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: x
      real(c_double), value :: assigned
      real(c_double), value :: sigma_pt
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_z_score
    function c_z_score_f32( &
      x, assigned, sigma_pt, out, detail) &
      bind(c, name="rm_gum_z_score_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: x
      real(c_float), value :: assigned
      real(c_float), value :: sigma_pt
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_z_score_f32
  end interface gum_z_score
  interface gum_z_prime_score
    function c_z_prime_score( &
      x, assigned, sigma_pt, u_assigned, out, detail) &
      bind(c, name="rm_gum_z_prime_score") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: x
      real(c_double), value :: assigned
      real(c_double), value :: sigma_pt
      real(c_double), value :: u_assigned
      real(c_double), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_z_prime_score
    function c_z_prime_score_f32( &
      x, assigned, sigma_pt, u_assigned, out, detail) &
      bind(c, name="rm_gum_z_prime_score_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: x
      real(c_float), value :: assigned
      real(c_float), value :: sigma_pt
      real(c_float), value :: u_assigned
      real(c_float), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_z_prime_score_f32
  end interface gum_z_prime_score
  interface gum_score_class
    function c_score_class( &
      score, kind, out, detail) &
      bind(c, name="rm_gum_score_class") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: score
      integer(c_int32_t), value :: kind
      integer(c_int32_t), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_score_class
    function c_score_class_f32( &
      score, kind, out, detail) &
      bind(c, name="rm_gum_score_class_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: score
      integer(c_int32_t), value :: kind
      integer(c_int32_t), intent(out) :: out
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_score_class_f32
  end interface gum_score_class
  interface gum_degree_of_equivalence
    function c_degree_of_equivalence( &
      x, u_x, x_ref, u_ref, covariance, out, &
      detail) &
      bind(c, name="rm_gum_degree_of_equivalence") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: x
      real(c_double), value :: u_x
      real(c_double), value :: x_ref
      real(c_double), value :: u_ref
      real(c_double), value :: covariance
      real(c_double), intent(inout) :: out(*)
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_degree_of_equivalence
    function c_degree_of_equivalence_f32( &
      x, u_x, x_ref, u_ref, covariance, out, &
      detail) &
      bind(c, name="rm_gum_degree_of_equivalence_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: x
      real(c_float), value :: u_x
      real(c_float), value :: x_ref
      real(c_float), value :: u_ref
      real(c_float), value :: covariance
      real(c_float), intent(inout) :: out(*)
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_degree_of_equivalence_f32
  end interface gum_degree_of_equivalence
  interface gum_pairwise_degree_of_equivalence
    function c_pairwise_degree_of_equivalence( &
      x_i, u_i, x_j, u_j, out, detail) &
      bind(c, name="rm_gum_pairwise_degree_of_equivalence") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), value :: x_i
      real(c_double), value :: u_i
      real(c_double), value :: x_j
      real(c_double), value :: u_j
      real(c_double), intent(inout) :: out(*)
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_pairwise_degree_of_equivalence
    function c_pairwise_degree_of_equivalence_f32( &
      x_i, u_i, x_j, u_j, out, detail) &
      bind(c, name="rm_gum_pairwise_degree_of_equivalence_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), value :: x_i
      real(c_float), value :: u_i
      real(c_float), value :: x_j
      real(c_float), value :: u_j
      real(c_float), intent(inout) :: out(*)
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_pairwise_degree_of_equivalence_f32
  end interface gum_pairwise_degree_of_equivalence
  interface gum_degree_of_equivalence_to_weighted_mean
    function c_degree_of_equivalence_to_weighted_mean( &
      values, values_len, uncertainties, uncertainties_len, i, out, &
      detail) &
      bind(c, name="rm_gum_degree_of_equivalence_to_weighted_mean") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      real(c_double), intent(in) :: uncertainties(*)
      integer(c_size_t), value :: uncertainties_len
      integer(c_size_t), value :: i
      real(c_double), intent(inout) :: out(*)
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_degree_of_equivalence_to_weighted_mean
    function c_degree_of_equivalence_to_weighted_mean_f32( &
      values, values_len, uncertainties, uncertainties_len, i, out, &
      detail) &
      bind(c, name="rm_gum_degree_of_equivalence_to_weighted_mean_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      real(c_float), intent(in) :: uncertainties(*)
      integer(c_size_t), value :: uncertainties_len
      integer(c_size_t), value :: i
      real(c_float), intent(inout) :: out(*)
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_degree_of_equivalence_to_weighted_mean_f32
  end interface gum_degree_of_equivalence_to_weighted_mean
  interface gum_consistency_chi_square
    function c_consistency_chi_square( &
      values, values_len, uncertainties, uncertainties_len, out, detail) &
      bind(c, name="rm_gum_consistency_chi_square") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      real(c_double), intent(in) :: uncertainties(*)
      integer(c_size_t), value :: uncertainties_len
      real(c_double), intent(inout) :: out(*)
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_consistency_chi_square
    function c_consistency_chi_square_f32( &
      values, values_len, uncertainties, uncertainties_len, out, detail) &
      bind(c, name="rm_gum_consistency_chi_square_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      real(c_float), intent(in) :: uncertainties(*)
      integer(c_size_t), value :: uncertainties_len
      real(c_float), intent(inout) :: out(*)
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_consistency_chi_square_f32
  end interface gum_consistency_chi_square
  interface gum_consensus_dersimonian_laird
    function c_consensus_dersimonian_laird( &
      values, values_len, uncertainties, uncertainties_len, out, detail) &
      bind(c, name="rm_gum_consensus_dersimonian_laird") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      real(c_double), intent(in) :: uncertainties(*)
      integer(c_size_t), value :: uncertainties_len
      real(c_double), intent(inout) :: out(*)
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_consensus_dersimonian_laird
    function c_consensus_dersimonian_laird_f32( &
      values, values_len, uncertainties, uncertainties_len, out, detail) &
      bind(c, name="rm_gum_consensus_dersimonian_laird_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      real(c_float), intent(in) :: uncertainties(*)
      integer(c_size_t), value :: uncertainties_len
      real(c_float), intent(inout) :: out(*)
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_consensus_dersimonian_laird_f32
  end interface gum_consensus_dersimonian_laird
  interface gum_consensus_mandel_paule
    function c_consensus_mandel_paule( &
      values, values_len, uncertainties, uncertainties_len, out, detail) &
      bind(c, name="rm_gum_consensus_mandel_paule") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_double), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      real(c_double), intent(in) :: uncertainties(*)
      integer(c_size_t), value :: uncertainties_len
      real(c_double), intent(inout) :: out(*)
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_consensus_mandel_paule
    function c_consensus_mandel_paule_f32( &
      values, values_len, uncertainties, uncertainties_len, out, detail) &
      bind(c, name="rm_gum_consensus_mandel_paule_f32") result(status)
      import :: c_int32_t, c_int64_t, c_size_t, c_double, c_float, c_funptr, c_ptr
      import :: rm_gum_error_detail
      real(c_float), intent(in) :: values(*)
      integer(c_size_t), value :: values_len
      real(c_float), intent(in) :: uncertainties(*)
      integer(c_size_t), value :: uncertainties_len
      real(c_float), intent(inout) :: out(*)
      type(rm_gum_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_consensus_mandel_paule_f32
  end interface gum_consensus_mandel_paule

contains

  ! Copy a C string that ends in a zero byte into a Fortran string.
  function gum_cstring(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: a(:)
    integer :: n
    if (.not. c_associated(p)) then
      s = ''
      return
    end if
    call c_f_pointer(p, a, [4096])
    n = 0
    do while (n < 4096)
      if (a(n + 1) == c_null_char) exit
      n = n + 1
    end do
    s = gum_detail_text(a(1:n))
  end function gum_cstring

  ! The version of the C library.
  function gum_version() result(s)
    character(len=:), allocatable :: s
    s = gum_cstring(rm_gum_version())
  end function gum_version

  ! The kind of a status code (see the RM_GUM_ constants); 0 is success.
  function gum_error_kind(code) result(kind)
    integer(c_int32_t), intent(in) :: code
    integer(c_int32_t) :: kind
    kind = rm_gum_error_kind(code)
  end function gum_error_kind

  ! The name of the kind of a status code, for example invalid_input.
  function gum_error_kind_name(code) result(s)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: s
    s = gum_cstring(rm_gum_error_kind_name(code))
  end function gum_error_kind_name

  ! A text field of the error detail (the field or reason) as a Fortran string.
  function gum_detail_text(chars) result(s)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: s
    integer :: n, i
    n = 0
    do while (n < size(chars))
      if (chars(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    do i = 1, n
      s(i:i) = chars(i)
    end do
  end function gum_detail_text

end module ricemath_gum

