! Tests of the Fortran binding.
! Arguments: the fixture file (tests/fixtures/values.tsv) and the output of the C reference
! program (fortran/tools/c_reference.c). The test replays each row of both files through the
! Fortran binding, then checks the error paths. It stops with a failure status on a fault.
program check
  use, intrinsic :: iso_c_binding
  use ricemath_gum
  implicit none
  integer, parameter :: dp = c_double
  real(dp), parameter :: eps = 2.0_dp**(-52)
  character(len=*), parameter :: tab = achar(9)
  integer :: failures = 0
  integer :: n_fixture = 0, n_reference = 0, n_error = 0
  character(len=:), allocatable :: path_fixture, path_reference

  path_fixture = argument(1)
  path_reference = argument(2)
  call replay_fixtures(path_fixture)
  call replay_reference(path_reference)
  call check_errors()
  print '(a,i0,a,i0,a,i0,a)', 'fortran binding: ', n_fixture, ' fixture rows, ', n_reference, &
    ' C reference rows, ', n_error, ' error checks'
  if (failures > 0) then
    print '(a,i0,a)', 'FAILED: ', failures, ' check(s)'
    error stop 1
  end if
  print '(a)', 'fortran binding: all checks passed'

contains

  function argument(k) result(s)
    integer, intent(in) :: k
    character(len=:), allocatable :: s
    character(len=4096) :: buf
    integer :: n
    call get_command_argument(k, buf, n)
    if (n <= 0) error stop 'usage: check <fixture file> <C reference file>'
    s = trim(buf)
  end function argument

  subroutine fail(text)
    character(len=*), intent(in) :: text
    failures = failures + 1
    if (failures <= 20) print '(a)', 'FAIL: ' // text
  end subroutine fail

  ! The k-th tab separated field of a line.
  function field(line, k) result(s)
    character(len=*), intent(in) :: line
    integer, intent(in) :: k
    character(len=:), allocatable :: s
    integer :: i, start, count
    start = 1
    count = 1
    do i = 1, len(line)
      if (line(i:i) == tab) then
        if (count == k) then
          s = line(start:i - 1)
          return
        end if
        count = count + 1
        start = i + 1
      end if
    end do
    if (count == k) then
      s = line(start:)
    else
      s = '-'
    end if
  end function field

  ! The numbers of a comma separated list; '-' is an empty list.
  subroutine numbers(text, v)
    character(len=*), intent(in) :: text
    real(dp), allocatable, intent(out) :: v(:)
    character(len=:), allocatable :: t
    integer :: i, n
    if (text == '-' .or. len_trim(text) == 0) then
      allocate (v(0))
      return
    end if
    t = text
    n = 1
    do i = 1, len(t)
      if (t(i:i) == ',') then
        n = n + 1
        t(i:i) = ' '
      end if
    end do
    allocate (v(n))
    read (t, *) v
  end subroutine numbers

  function number(text) result(x)
    character(len=*), intent(in) :: text
    real(dp) :: x
    real(dp), allocatable :: v(:)
    call numbers(text, v)
    x = v(1)
  end function number

  function same(y, o, bound) result(ok)
    real(dp), intent(in) :: y, o, bound
    logical :: ok
    if (o > huge(o)) then
      ok = y > huge(y)
    else if (o < -huge(o)) then
      ok = y < -huge(y)
    else
      ok = abs(y - o) <= bound
    end if
  end function same

  ! Call one function of the fixture file. Returns the status and the value.
  subroutine call_fixture(name, n, a, status, y, detail)
    character(len=*), intent(in) :: name
    integer, intent(in) :: n
    real(dp), intent(in) :: a(:)
    integer(c_int32_t), intent(out) :: status
    real(dp), intent(out) :: y
    type(rm_gum_error_detail), intent(inout) :: detail
    integer :: na
    y = 0.0_dp
    status = -1
    na = size(a)
    select case (name)
    case ('normal_cdf')
      status = gum_normal_cdf(a(1), y, detail)
    case ('normal_quantile')
      status = gum_normal_quantile(a(1), y, detail)
    case ('student_t_cdf')
      status = gum_student_t_cdf(a(1), a(2), y, detail)
    case ('student_t_quantile')
      status = gum_student_t_quantile(a(1), a(2), y, detail)
    case ('coverage_factor')
      status = gum_coverage_factor(a(1), a(2), y, detail)
    case ('expanded_uncertainty')
      status = gum_expanded_uncertainty(a(1), a(2), a(3), y, detail)
    case ('coverage_probability')
      status = gum_coverage_probability(a(1), a(2), y, detail)
    case ('type_b_degrees_of_freedom')
      status = gum_type_b_degrees_of_freedom(a(1), y, detail)
    case ('combined_standard_uncertainty')
      status = gum_combined_standard_uncertainty(a(1:min(n, na)), int(min(n, na), c_size_t), &
        a(min(n, na) + 1:na), int(na - min(n, na), c_size_t), y, detail)
    case ('combined_standard_uncertainty_correlated')
      status = gum_combined_standard_uncertainty_correlated(a(1:min(n, na)), int(min(n, na), c_size_t), &
        a(min(n, na) + 1:min(2 * n, na)), int(min(2 * n, na) - min(n, na), c_size_t), &
        a(min(2 * n, na) + 1:na), int(na - min(2 * n, na), c_size_t), y, detail)
    case ('combined_standard_uncertainty_covariance')
      status = gum_combined_standard_uncertainty_covariance(a(1:min(n, na)), int(min(n, na), c_size_t), &
        a(min(n, na) + 1:na), int(na - min(n, na), c_size_t), y, detail)
    case ('effective_degrees_of_freedom')
      status = gum_effective_degrees_of_freedom(a(1:min(n, na)), int(min(n, na), c_size_t), &
        a(min(n, na) + 1:min(2 * n, na)), int(min(2 * n, na) - min(n, na), c_size_t), &
        a(min(2 * n, na) + 1:na), int(na - min(2 * n, na), c_size_t), y, detail)
    end select
  end subroutine call_fixture

  subroutine replay_fixtures(path)
    character(len=*), intent(in) :: path
    character(len=:), allocatable :: line, name, want, unit_name, tmp3
    real(dp), allocatable :: a(:)
    integer :: u, ios, n
    integer(c_int32_t) :: status
    real(dp) :: y, o, scale, k
    type(rm_gum_error_detail) :: detail
    allocate (character(len=1000000) :: line)
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot open ' // path)
      return
    end if
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#') cycle
      name = field(trim(line), 1)
      if (name == 'function') cycle
      select case (name)
      case ('normal_cdf', 'normal_quantile', 'student_t_cdf', 'student_t_quantile', 'coverage_factor', &
            'expanded_uncertainty', 'coverage_probability', 'type_b_degrees_of_freedom', &
            'combined_standard_uncertainty', 'combined_standard_uncertainty_correlated', &
            'combined_standard_uncertainty_covariance', 'effective_degrees_of_freedom')
      case default
        cycle
      end select
      n = 0
      tmp3 = field(trim(line), 3)
      if (tmp3 /= "-") read (tmp3, *) n
      call numbers(field(trim(line), 4), a)
      detail%set = 0
      call call_fixture(name, n, a, status, y, detail)
      want = field(trim(line), 5)
      n_fixture = n_fixture + 1
      if (want == '-') then
        unit_name = field(trim(line), 6)
        o = number(field(trim(line), 7))
        scale = number(field(trim(line), 9))
        k = number(field(trim(line), 10))
        if (status /= 0) then
          call fail(name // ' ' // field(trim(line), 2) // ': status ' // gum_error_kind_name(status))
        else if (.not. same(y, o, k * eps * scale)) then
          call fail(name // ' ' // field(trim(line), 2) // ': value differs from the fixture')
        end if
        if (unit_name /= 'eps') call fail(name // ': unexpected unit ' // unit_name)
      else
        call check_error_row(name // ' ' // field(trim(line), 2), want, status, detail)
      end if
    end do
    close (u)
  end subroutine replay_fixtures

  subroutine check_error_row(label, want, status, detail)
    character(len=*), intent(in) :: label, want
    integer(c_int32_t), intent(in) :: status
    type(rm_gum_error_detail), intent(in) :: detail
    integer(c_int32_t) :: expected_kind
    if (want == 'NoValue') then
      expected_kind = RM_GUM_NO_VALUE
    else if (want == 'NoConvergence') then
      expected_kind = RM_GUM_NO_CONVERGENCE
    else
      expected_kind = RM_GUM_INVALID_INPUT
    end if
    if (status == 0) then
      call fail(label // ': expected ' // want // ', got success')
    else if (gum_error_kind(status) /= expected_kind) then
      call fail(label // ': expected ' // want // ', got ' // gum_error_kind_name(status))
    else if (len(want) > 13) then
      if (want(1:13) /= 'InvalidInput:') return
      if (gum_detail_text(detail%field) /= want(14:)) call fail(label // ': wrong argument name ' // &
        gum_detail_text(detail%field))
    end if
  end subroutine check_error_row

  ! A counter based random source, the same as the one in c_reference.c.
  function counter_rng(ctx) bind(c) result(r)
    type(c_ptr), value :: ctx
    integer(c_int64_t) :: r
    integer(c_int64_t), pointer :: s
    integer(c_int64_t) :: z
    call c_f_pointer(ctx, s)
    s = s + int(z'9E3779B97F4A7C15', c_int64_t)
    z = s
    z = ieor(z, shiftr(z, 30)) * int(z'BF58476D1CE4E5B9', c_int64_t)
    z = ieor(z, shiftr(z, 27)) * int(z'94D049BB133111EB', c_int64_t)
    r = ieor(z, shiftr(z, 31))
  end function counter_rng

  subroutine replay_reference(path)
    character(len=*), intent(in) :: path
    character(len=:), allocatable :: line, name, tmp
    real(dp), allocatable :: a(:), want(:)
    real(dp) :: got(6)
    integer :: u, ios, nout, n
    integer(c_int32_t) :: status, want_status
    type(rm_gum_error_detail) :: detail
    allocate (character(len=100000) :: line)
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot open ' // path)
      return
    end if
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0) cycle
      name = field(trim(line), 1)
      call numbers(field(trim(line), 2), a)
      tmp = field(trim(line), 3)
      read (tmp, *) want_status
      call numbers(field(trim(line), 4), want)
      nout = size(want)
      n = size(a)
      got = 0.0_dp
      status = -1
      detail%set = 0
      call call_reference(name, a, n, got, status, detail)
      n_reference = n_reference + 1
      if (status == -1) then
        call fail('no Fortran call for the C reference case ' // name)
      else if ((status == 0) .neqv. (want_status == 0)) then
        call fail(name // ': status differs from the C library')
      else if (status /= want_status) then
        call fail(name // ': status code differs from the C library')
      else if (status == 0) then
        if (any(got(1:nout) /= want(1:nout))) call fail(name // ': value differs from the C library')
      end if
    end do
    close (u)
  end subroutine replay_reference

  subroutine call_reference(name, a, n, got, status, d)
    character(len=*), intent(in) :: name
    real(dp), intent(in) :: a(:)
    integer, intent(in) :: n
    real(dp), intent(inout) :: got(6)
    integer(c_int32_t), intent(out) :: status
    type(rm_gum_error_detail), intent(inout) :: d
    real(dp) :: o2(2), x(8)
    real(c_float) :: f
    type(rm_gum_mc_summary_values) :: sv
    type(rm_gum_distribution) :: dist
    integer(c_int64_t), target :: seed
    integer(c_size_t) :: h
    h = int(n / 2, c_size_t)
    status = -1
    select case (name)
    case ('type_b_rectangular')
      status = gum_type_b_rectangular(a(1), got(1), d)
    case ('type_b_triangular')
      status = gum_type_b_triangular(a(1), got(1), d)
    case ('type_b_arcsine')
      status = gum_type_b_arcsine(a(1), got(1), d)
    case ('type_b_degrees_of_freedom')
      status = gum_type_b_degrees_of_freedom(a(1), got(1), d)
    case ('type_b_trapezoidal')
      status = gum_type_b_trapezoidal(a(1), a(2), got(1), d)
    case ('type_b_curvilinear_trapezoidal')
      status = gum_type_b_curvilinear_trapezoidal(a(1), a(2), got(1), d)
    case ('coverage_factor_trapezoidal')
      status = gum_coverage_factor_trapezoidal(a(1), a(2), got(1), d)
    case ('coverage_probability_trapezoidal')
      status = gum_coverage_probability_trapezoidal(a(1), a(2), got(1), d)
    case ('coverage_factor_arcsine')
      status = gum_coverage_factor_arcsine(a(1), got(1), d)
    case ('coverage_region_probability')
      status = gum_coverage_region_probability(a(1), int(a(2), c_int32_t), got(1), d)
    case ('coverage_region_factor')
      status = gum_coverage_region_factor(a(1), int(a(2), c_int32_t), got(1), d)
    case ('coverage_factor')
      status = gum_coverage_factor(a(1), a(2), got(1), d)
    case ('student_t_cdf')
      status = gum_student_t_cdf(a(1), a(2), got(1), d)
    case ('normal_cdf')
      status = gum_normal_cdf(a(1), got(1), d)
    case ('normal_quantile')
      status = gum_normal_quantile(a(1), got(1), d)
    case ('type_a_covariance_of_means')
      status = gum_type_a_covariance_of_means(a(1:h), h, a(h + 1:n), h, got(1), d)
    case ('type_a_correlation')
      status = gum_type_a_correlation(a(1:h), h, a(h + 1:n), h, got(1), d)
    case ('combined_standard_uncertainty')
      status = gum_combined_standard_uncertainty(a(1:h), h, a(h + 1:n), h, got(1), d)
    case ('relative_uncertainty_power_model')
      status = gum_relative_uncertainty_power_model(a(1:2), 2_c_size_t, a(3:4), 2_c_size_t, a(5:6), &
        2_c_size_t, got(1), d)
    case ('uncertainty_contributions')
      status = gum_uncertainty_contributions(a(1:2), 2_c_size_t, a(3:4), 2_c_size_t, o2, 2_c_size_t, got(3), d)
      got(1:2) = o2
    case ('contribution_shares')
      status = gum_contribution_shares(a(1:2), 2_c_size_t, a(3:4), 2_c_size_t, o2, 2_c_size_t, got(3), d)
      got(1:2) = o2
    case ('mc_summary')
      x(1:7) = a(1:7)
      status = gum_mc_summary(x(1:7), 7_c_size_t, a(8), sv, d)
      got = [sv%mean, sv%standard_uncertainty, sv%symmetric_low, sv%symmetric_high, sv%shortest_low, &
             sv%shortest_high]
    case ('uniform_open')
      status = gum_uniform_open(shiftl(int(a(1), c_int64_t), 11), got(1), d)
    case ('sample')
      dist = rm_gum_distribution(a(1), a(2), 0.0_dp, RM_GUM_DIST_NORMAL)
      seed = int(a(3), c_int64_t)
      status = gum_sample(dist, c_funloc(counter_rng), c_loc(seed), got(1), d)
    case ('coverage_factor_f32')
      status = gum_coverage_factor(real(a(1), c_float), real(a(2), c_float), f, d)
      got(1) = real(f, dp)
    case ('type_b_rectangular_f32')
      status = gum_type_b_rectangular(real(a(1), c_float), f, d)
      got(1) = real(f, dp)
    end select
  end subroutine call_reference

  subroutine expect_error(label, status, kind, detail, argument_name)
    character(len=*), intent(in) :: label, argument_name
    integer(c_int32_t), intent(in) :: status, kind
    type(rm_gum_error_detail), intent(in) :: detail
    n_error = n_error + 1
    if (status == 0) then
      call fail(label // ': expected an error status')
    else if (gum_error_kind(status) /= kind) then
      call fail(label // ': wrong kind ' // gum_error_kind_name(status))
    else if (len(argument_name) > 0) then
      if (gum_detail_text(detail%field) /= argument_name) call fail(label // ': wrong argument name')
    end if
  end subroutine expect_error

  subroutine check_errors()
    type(rm_gum_error_detail) :: detail
    real(dp) :: y, nan, c(2), u(3)
    real(c_float) :: f
    integer(c_int32_t) :: status
    detail%set = 0
    y = -7.0_dp
    status = gum_normal_quantile(2.0_dp, y, detail)
    call expect_error('normal_quantile(2)', status, RM_GUM_INVALID_INPUT, detail, 'p')
    if (y /= -7.0_dp) call fail('a failed call changed the output')
    nan = transfer(int(z'7FF8000000000000', c_int64_t), 1.0_dp)
    status = gum_type_b_rectangular(nan, y, detail)
    call expect_error('type_b_rectangular(nan)', status, RM_GUM_INVALID_INPUT, detail, '')
    c = [1.0_dp, 2.0_dp]
    u = [0.1_dp, 0.2_dp, 0.3_dp]
    status = gum_combined_standard_uncertainty(c, 2_c_size_t, u, 3_c_size_t, y, detail)
    call expect_error('combined_standard_uncertainty length', status, RM_GUM_INVALID_INPUT, detail, '')
    status = gum_combined_standard_uncertainty(c, 0_c_size_t, u, 0_c_size_t, y, detail)
    call expect_error('combined_standard_uncertainty empty', status, RM_GUM_INVALID_INPUT, detail, '')
    status = gum_coverage_factor(1.5_c_float, 3.0_c_float, f, detail)
    call expect_error('coverage_factor 32-bit', status, RM_GUM_INVALID_INPUT, detail, 'p')
    if (len(gum_error_kind_name(status)) == 0) call fail('error kind name is empty')
    if (len(gum_version()) == 0) call fail('version is empty')
    n_error = n_error + 2
  end subroutine check_errors

end program check
