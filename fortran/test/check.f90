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
  integer :: n_fixture = 0, n_reference = 0, n_error = 0, n_conformity = 0, n_comparison = 0
  character(len=:), allocatable :: path_fixture, path_reference

  path_fixture = argument(1)
  path_reference = argument(2)
  call replay_fixtures(path_fixture)
  call replay_reference(path_reference)
  call check_errors()
  call replay_conformity(argument(3))
  call replay_comparison(argument(4))
  call check_new_errors()
  print '(a,i0,a,i0,a,i0,a,i0,a)', 'fortran binding: ', n_fixture, ' fixture rows, ', n_reference, &
    ' C reference rows, ', n_error, ' error checks, ', n_conformity + n_comparison, ' conformity and comparison rows'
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

  ! Call one conformity function of tests/data/conformity.tsv; the decision gives 0 or 1 first.
  subroutine call_conformity(name, a, got, status, d)
    character(len=*), intent(in) :: name
    real(dp), intent(in) :: a(:)
    real(dp), intent(out) :: got(3)
    integer(c_int32_t), intent(out) :: status
    type(rm_gum_error_detail), intent(inout) :: d
    integer(c_int32_t) :: dec
    got = 0.0_dp
    status = -1
    select case (name)
    case ('conformity_probability')
      status = gum_conformity_probability(a(1), a(2), a(3), a(4), a(5), got(1), d)
    case ('nonconformance_probability')
      status = gum_nonconformance_probability(a(1), a(2), a(3), a(4), a(5), got(1), d)
    case ('acceptance_limits')
      status = gum_acceptance_limits(a(1), a(2), a(3), a(4), got, d)
    case ('acceptance_limits_guarded')
      status = gum_acceptance_limits_guarded(a(1), a(2), a(3), got, d)
    case ('guard_band_simple')
      status = gum_guard_band_simple(a(1), a(2), got(1), d)
    case ('decision')
      status = gum_conformity_decision(a(1), a(2), a(3), a(4), int(a(5), c_int32_t), a(6), dec, got(2), d)
      got(1) = real(dec, dp)
    case ('measurement_capability_index')
      status = gum_measurement_capability_index(a(1), a(2), a(3), got(1), d)
    case ('test_uncertainty_ratio')
      status = gum_test_uncertainty_ratio(a(1), a(2), a(3), got(1), d)
    case ('consumer_risk')
      status = gum_consumer_risk(a(1), a(2), a(3), a(4), a(5), a(6), a(7), got(1), d)
    case ('producer_risk')
      status = gum_producer_risk(a(1), a(2), a(3), a(4), a(5), a(6), a(7), got(1), d)
    end select
  end subroutine call_conformity

  ! Replace the spaces of a list by commas.
  function commas(text) result(t)
    character(len=*), intent(in) :: text
    character(len=:), allocatable :: t
    integer :: i
    t = text
    do i = 1, len(t)
      if (t(i:i) == ' ') t(i:i) = ','
    end do
  end function commas

  subroutine replay_conformity(path)
    character(len=*), intent(in) :: path
    character(len=:), allocatable :: line, name, want
    real(dp), allocatable :: a(:), w(:)
    real(dp) :: got(3), bound, padded(8)
    integer :: u, ios, k, m
    integer(c_int32_t) :: status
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
      if (line(1:1) == '#') cycle
      name = field(trim(line), 1)
      call numbers(commas(field(trim(line), 2)), a)
      padded = 0.0_dp
      padded(1:min(size(a), 8)) = a(1:min(size(a), 8))
      detail%set = 0
      call call_conformity(name, padded, got, status, detail)
      if (field(trim(line), 3) /= '-') then
        n_error = n_error + 1
        if (status == 0) call fail('conformity error row succeeded: ' // name)
        cycle
      end if
      n_conformity = n_conformity + 1
      if (status /= 0) then
        call fail('conformity status: ' // name // ' ' // gum_detail_text(detail%field) // ' ' // gum_detail_text(detail%reason))
        cycle
      end if
      want = field(trim(line), 4)
      if (name == 'decision') then
        if (want(1:1) == 'A') then
          if (got(1) /= 0.0_dp) call fail('decision verdict: ' // trim(line))
        else
          if (got(1) /= 1.0_dp) call fail('decision verdict: ' // trim(line))
        end if
        k = index(want, ',')
        call numbers(want(k + 1:), w)
        m = 2
      else
        call numbers(want, w)
        m = 1
      end if
      do k = 1, size(w)
        bound = number(field(trim(line), 7))
        if (field(trim(line), 6) == 'rel') bound = bound * abs(w(k))
        if (.not. same(got(m + k - 1), w(k), bound)) call fail('conformity value: ' // trim(line))
      end do
    end do
    close (u)
  end subroutine replay_conformity

  subroutine replay_comparison(path)
    character(len=*), intent(in) :: path
    character(len=:), allocatable :: line, name
    real(dp), allocatable :: p(:), q(:), w(:)
    real(dp) :: got(3), x
    integer :: u, ios, k, ncheck
    integer(c_int32_t) :: status, cls, kind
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
      if (line(1:1) == '#') cycle
      name = field(trim(line), 1)
      if (name == 'function') cycle
      call numbers(field(trim(line), 3), p)
      call numbers(field(trim(line), 4), q)
      k = int(number(field(trim(line), 5)))
      detail%set = 0
      got = 0.0_dp
      ncheck = 1
      status = -1
      select case (name)
      case ('en_number')
        status = gum_en_number(p(1), p(2), p(3), p(4), got(1), detail)
      case ('zeta_score')
        status = gum_zeta_score(p(1), p(2), p(3), p(4), got(1), detail)
      case ('z_score')
        status = gum_z_score(p(1), p(2), p(3), got(1), detail)
      case ('z_prime_score')
        status = gum_z_prime_score(p(1), p(2), p(3), p(4), got(1), detail)
      case ('score_class')
        kind = score_kind(field(trim(line), 2))
        status = gum_score_class(p(1), kind, cls, detail)
        got(1) = real(cls, dp)
      case ('degree_of_equivalence')
        status = gum_degree_of_equivalence(p(1), p(2), p(3), p(4), p(5), got, detail)
        ncheck = 3
      case ('pairwise_degree_of_equivalence')
        status = gum_pairwise_degree_of_equivalence(p(1), p(2), p(3), p(4), got, detail)
        ncheck = 3
      case ('degree_of_equivalence_to_weighted_mean')
        status = gum_degree_of_equivalence_to_weighted_mean(p, size(p, kind=c_size_t), q, &
          size(q, kind=c_size_t), int(k, c_size_t), got, detail)
        ncheck = 3
      case ('consistency_chi_square')
        status = gum_consistency_chi_square(p, size(p, kind=c_size_t), q, size(q, kind=c_size_t), got, detail)
        ncheck = 3
      case ('consensus_dersimonian_laird')
        status = gum_consensus_dersimonian_laird(p, size(p, kind=c_size_t), q, size(q, kind=c_size_t), got, detail)
        ncheck = 3
      case ('consensus_mandel_paule')
        status = gum_consensus_mandel_paule(p, size(p, kind=c_size_t), q, size(q, kind=c_size_t), got, detail)
        ncheck = 3
      end select
      if (field(trim(line), 6) /= '-') then
        n_error = n_error + 1
        if (status == 0) call fail('comparison error row succeeded: ' // name)
        cycle
      end if
      n_comparison = n_comparison + 1
      if (status /= 0) then
        call fail('comparison status: ' // name)
        cycle
      end if
      call numbers(field(trim(line), 7), w)
      do k = 1, ncheck
        x = 1.0e-12_dp * abs(w(k))
        if (w(k) == 0.0_dp) x = 1.0e-14_dp
        if (name == 'consistency_chi_square' .and. got(k) < 1.0e-30_dp) x = 1.0e-29_dp
        if (.not. same(got(k), w(k), x)) call fail('comparison value: ' // trim(line))
      end do
    end do
    close (u)
  end subroutine replay_comparison

  function score_kind(text) result(k)
    character(len=*), intent(in) :: text
    integer(c_int32_t) :: k
    select case (text)
    case ('En')
      k = 0
    case ('zeta', 'Zeta')
      k = 1
    case ('z', 'Z')
      k = 2
    case default
      k = 3
    end select
  end function score_kind

  ! One invalid input for the new functions, and one 32-bit call.
  subroutine check_new_errors()
    type(rm_gum_error_detail) :: detail
    real(dp) :: y, o(2)
    real(c_float) :: f
    integer(c_int32_t) :: status, d
    detail%set = 0
    status = gum_guard_band_simple(-1.0_dp, 1.0_dp, y, detail)
    call expect_error('guard_band_simple(-1)', status, RM_GUM_INVALID_INPUT, detail, '')
    status = gum_conformity_decision(0.0_dp, 0.5_dp, -2.0_dp, 2.0_dp, 9_c_int32_t, 0.0_dp, d, y, detail)
    call expect_error('conformity_decision rule', status, RM_GUM_INVALID_INPUT, detail, 'rule')
    status = gum_score_class(1.0_dp, 7_c_int32_t, d, detail)
    call expect_error('score_class kind', status, RM_GUM_INVALID_INPUT, detail, 'kind')
    status = gum_acceptance_limits(-2.0_dp, 2.0_dp, 0.5_dp, 0.95_dp, o, detail)
    if (status /= 0) call fail('acceptance_limits')
    status = gum_en_number(1.0_c_float, 2.0_c_float, 0.0_c_float, 2.0_c_float, f, detail)
    if (status /= 0 .or. abs(f - 0.3535534_c_float) > 1.0e-5_c_float) call fail('en_number 32-bit')
  end subroutine check_new_errors

end program check
