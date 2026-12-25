!> Given the rows of tests/data/both_mixed_f.tsv and both_mixed_f_f32.tsv, when each row runs through
!> crossflow_both_mixed_correction_factor, then the value is within the bound or the named error is raised.
program test_f_factor
  use, intrinsic :: iso_c_binding, only: c_double, c_float
  use ricemath_hx
  implicit none
  character(len=4096) :: dir
  integer :: ios, failures, rows_d, rows_s

  call get_environment_variable('RICEMATH_HT_HX_DATA', dir, status=ios)
  if (ios /= 0) error stop 'set RICEMATH_HT_HX_DATA to the tests/data folder'
  failures = 0
  rows_d = 0
  rows_s = 0
  call replay(trim(dir) // '/both_mixed_f.tsv', .false., rows_d)
  call replay(trim(dir) // '/both_mixed_f_f32.tsv', .true., rows_s)
  print '(a, i0, a, i0, a, i0, a)', 'replayed ', rows_d, ' f64 rows and ', rows_s, ' f32 rows, ', &
      failures, ' differences'
  if (rows_d < 20 .or. rows_s < 20) error stop 'too few rows'
  if (failures /= 0) error stop 'results differ from the reference'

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

  subroutine replay(path, single, rows)
    character(len=*), intent(in) :: path
    logical, intent(in) :: single
    integer, intent(inout) :: rows
    character(len=4096) :: line
    character(len=:), allocatable :: error_text, field
    real(c_double) :: p, r, o, got_d, eps
    real(c_float) :: got_s
    type(hx_error) :: err
    integer :: unit, ios

    open (newunit=unit, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 'cannot open the reference file'
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      field = part(line, 3)
      read (field, *) p
      field = part(line, 4)
      read (field, *) r
      error_text = part(line, 5)
      got_d = -7
      got_s = -7
      if (single) then
        eps = 2.0_c_double**(-23)
        call crossflow_both_mixed_correction_factor(real(p, c_float), real(r, c_float), got_s, err)
        got_d = real(got_s, c_double)
      else
        eps = 2.0_c_double**(-52)
        call crossflow_both_mixed_correction_factor(p, r, got_d, err)
      end if
      if (error_text == '-') then
        field = part(line, 6)
        read (field, *) o
        if (.not. err%ok()) then
          call fail(line)
        else if (abs(got_d - o) > 4096.0_c_double * eps * o .or. got_d > 1.0_c_double + 4.0_c_double * eps) then
          call fail(line)
        end if
      else if (error_text == 'NoValue') then
        if (err%kind /= hx_no_value) call fail(line)
      else
        if (err%kind /= hx_invalid_input .or. err%field /= error_text(14:)) call fail(line)
      end if
      if (.not. err%ok() .and. abs(got_d + 7) > 0) call fail(line)
      rows = rows + 1
    end do
    close (unit)
  end subroutine replay

  subroutine fail(line)
    character(len=*), intent(in) :: line
    failures = failures + 1
    print '(a, a)', 'difference: ', trim(line)
  end subroutine fail

end program test_f_factor
