!> Given the rows of tests/data/shell_f_h.tsv and shell_j_x.tsv, when each row runs through the shell
!> functions F, J, X and J2, then the value is within the bound of the row; given an invalid input,
!> then the caller gets a named error and the value is unchanged.
program test_shell
  use, intrinsic :: iso_c_binding, only: c_double, c_float
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_hx
  implicit none
  character(len=4096) :: dir
  integer :: ios, failures, rows, rows_s
  real(c_double) :: value, nan
  real(c_float) :: value_s
  type(hx_error) :: err

  call get_environment_variable('RICEMATH_HT_HX_DATA', dir, status=ios)
  if (ios /= 0) error stop 'set RICEMATH_HT_HX_DATA to the tests/data folder'
  failures = 0
  rows = 0
  rows_s = 0
  call replay(trim(dir) // '/shell_f_h.tsv')
  call replay(trim(dir) // '/shell_j_x.tsv')
  print '(a, i0, a, i0, a, i0, a)', 'replayed ', rows, ' f64 rows and ', rows_s, ' f32 rows, ', &
      failures, ' differences'
  if (rows < 300 .or. rows_s < 50) error stop 'too few rows'

  nan = ieee_value(nan, ieee_quiet_nan)
  value = -7
  call shell_f_p(-1.0_c_double, 1.0_c_double, value, err)
  call check(err%kind == hx_invalid_input .and. err%field == 'ntu1', 'shell_f_p: negative ntu1')
  call check(abs(value + 7) <= 0, 'shell_f_p: value unchanged')
  call shell_f_ntu1(1.5_c_double, 1.0_c_double, value, err)
  call check(err%kind == hx_invalid_input .and. err%field == 'p', 'shell_f_ntu1: p above 1')
  call shell_f_correction_factor(0.1_c_double, -1.0_c_double, value, err)
  call check(err%kind == hx_invalid_input .and. err%field == 'r', 'shell_f_correction_factor: negative r')
  call shell_j_p(nan, 1.0_c_double, value, err)
  call check(err%kind == hx_invalid_input .and. err%field == 'ntu1', 'shell_j_p: NaN ntu1')
  call shell_j_ntu1(-0.5_c_double, 1.0_c_double, value, err)
  call check(err%kind == hx_invalid_input .and. err%field == 'p', 'shell_j_ntu1: negative p')
  call shell_j_correction_factor(0.1_c_double, nan, value, err)
  call check(err%kind == hx_invalid_input .and. err%field == 'r', 'shell_j_correction_factor: NaN r')
  call shell_x_p(-1.0_c_double, 1.0_c_double, value, err)
  call check(err%kind == hx_invalid_input, 'shell_x_p: negative ntu1')
  call shell_x_ntu1(0.6_c_double, 2.0_c_double, value, err)
  call check(err%kind == hx_no_value, 'shell_x_ntu1: no value')
  call shell_x_correction_factor(-0.1_c_double, 1.0_c_double, value, err)
  call check(err%kind == hx_invalid_input .and. err%field == 'p', 'shell_x_correction_factor: negative p')
  call shell_j2_p(-1.0_c_double, 1.0_c_double, value, err)
  call check(err%kind == hx_invalid_input .and. err%field == 'ntu1', 'shell_j2_p: negative ntu1')
  call shell_j2_ntu1(-0.5_c_double, 1.0_c_double, value, err)
  call check(err%kind == hx_invalid_input .and. err%field == 'p', 'shell_j2_ntu1: negative p')
  call shell_j2_correction_factor(0.1_c_double, -1.0_c_double, value, err)
  call check(err%kind == hx_invalid_input .and. err%field == 'r', 'shell_j2_correction_factor: negative r')
  value_s = -7
  call shell_f_p(-1.0_c_float, 1.0_c_float, value_s, err)
  call check(err%kind == hx_invalid_input .and. abs(value_s + 7) <= 0, 'shell_f_p single: negative ntu1')
  if (failures /= 0) error stop 'a shell function fails'

contains

  !> The tab-separated field `number` of `text`.
  function part(text, number) result(field)
    character(len=*), intent(in) :: text
    integer, intent(in) :: number
    character(len=:), allocatable :: field
    integer :: start, i, stop_at
    start = 1
    do i = 1, number - 1
      start = start + scan(text(start:), achar(9))
    end do
    stop_at = scan(text(start:), achar(9))
    if (stop_at == 0) then
      field = trim(text(start:))
    else
      field = text(start:start + stop_at - 2)
    end if
  end function part

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(a, a)', 'failed: ', what
    end if
  end subroutine check

  !> One row: function, a1, a2, expected value, bound factor k.
  subroutine replay(path)
    character(len=*), intent(in) :: path
    character(len=4096) :: line
    character(len=:), allocatable :: name, field
    real(c_double) :: a1, a2, o, k, got, got_s_d
    real(c_float) :: got_s
    type(hx_error) :: e
    logical :: known
    integer :: unit, ios

    open (newunit=unit, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 'cannot open the reference file'
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      name = part(line, 1)
      field = part(line, 2)
      read (field, *) a1
      field = part(line, 3)
      read (field, *) a2
      field = part(line, 4)
      read (field, *) o
      field = part(line, 5)
      read (field, *) k
      known = .true.
      got = -7
      got_s = -7
      select case (name)
      case ('shell_f_p')
        call shell_f_p(a1, a2, got, e)
        call shell_f_p(real(a1, c_float), real(a2, c_float), got_s, err)
      case ('shell_f_ntu1')
        call shell_f_ntu1(a1, a2, got, e)
      case ('shell_f_correction_factor')
        call shell_f_correction_factor(a1, a2, got, e)
      case ('shell_j_p')
        call shell_j_p(a1, a2, got, e)
      case ('shell_j_ntu1')
        call shell_j_ntu1(a1, a2, got, e)
      case ('shell_j_correction_factor')
        call shell_j_correction_factor(a1, a2, got, e)
      case ('shell_x_p')
        call shell_x_p(a1, a2, got, e)
      case ('shell_x_ntu1')
        call shell_x_ntu1(a1, a2, got, e)
      case ('shell_x_correction_factor')
        call shell_x_correction_factor(a1, a2, got, e)
      case ('shell_j2_p')
        call shell_j2_p(a1, a2, got, e)
      case ('shell_j2_ntu1')
        call shell_j2_ntu1(a1, a2, got, e)
      case ('shell_j2_correction_factor')
        call shell_j2_correction_factor(a1, a2, got, e)
      case default
        known = .false.
      end select
      if (.not. known) then
        failures = failures + 1
        print '(a, a)', 'unknown function: ', name
        cycle
      end if
      rows = rows + 1
      if (.not. e%ok()) then
        failures = failures + 1
        print '(a, a)', 'error: ', trim(line)
      else if (abs(got - o) > k * epsilon(1.0_c_double) * abs(o)) then
        failures = failures + 1
        print '(a, a)', 'difference: ', trim(line)
      end if
      if (name == 'shell_f_p') then
        got_s_d = real(got_s, c_double)
        rows_s = rows_s + 1
        if (.not. err%ok() .or. abs(got_s_d - o) > 1.0e-3_c_double * max(abs(o), 1.0e-6_c_double)) then
          failures = failures + 1
          print '(a, a)', 'single difference: ', trim(line)
        end if
      end if
    end do
    close (unit)
  end subroutine replay

end program test_shell
