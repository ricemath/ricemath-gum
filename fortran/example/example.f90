! The area of a box, 2 m by 3 m. Each side has a standard uncertainty of 0.1 m.
program example
  use, intrinsic :: iso_c_binding
  use ricemath_gum
  implicit none
  real(c_double) :: c(2), u(2), u_c, u_expanded, y
  type(rm_gum_error_detail) :: detail
  integer(c_int32_t) :: status

  y = 2.0_c_double * 3.0_c_double
  ! How much the area changes for one unit of each side: 3 m and 2 m.
  c = [3.0_c_double, 2.0_c_double]
  u = [0.1_c_double, 0.1_c_double]
  status = gum_combined_standard_uncertainty(c, 2_c_size_t, u, 2_c_size_t, u_c, detail)
  if (status /= 0) error stop 'combined_standard_uncertainty failed'
  ! 95 % range with 50 degrees of freedom.
  status = gum_expanded_uncertainty(u_c, 0.95_c_double, 50.0_c_double, u_expanded, detail)
  if (status /= 0) error stop 'expanded_uncertainty failed'
  print '(a,f0.1,a)', 'area: ', y, ' square metres'
  print '(a,f6.4)', 'standard uncertainty: ', u_c
  print '(a,f6.4)', '95 % range: plus or minus ', u_expanded

  ! A wrong input gives an error status. The program keeps running.
  status = gum_normal_quantile(2.0_c_double, y, detail)
  if (status /= 0) then
    print '(a,a)', 'kind: ', gum_error_kind_name(status)
    print '(a,a)', 'argument: ', gum_detail_text(detail%field)
    print '(a,a)', 'reason: ', gum_detail_text(detail%reason)
  end if
end program example
