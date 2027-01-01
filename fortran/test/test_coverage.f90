!> Given the C header capi/include/ricemath_hx.h, when each function of it is looked up in
!> src/ricemath_hx.f90, then it is a public procedure there or it is in the short list of
!> functions with another Fortran name; a missing function is named and the test fails.
!> Number forms listed in docs/language-coverage.md wait for their own language task,
!> and are skipped only when the plain Fortran procedure is present.
program test_coverage
  implicit none
  character(len=4096) :: dir
  character(len=1024) :: line
  character(len=64) :: name
  integer :: ios, unit, start, stop_at, missing, checked

  if (.not. is_number_form('counterflow_effectiveness_f32')) error stop 'f32 form not recognized'
  if (.not. is_number_form('counterflow_effectiveness_ratio')) error stop 'ratio form not recognized'
  if (.not. is_number_form('counterflow_effectiveness_i64')) error stop 'integer form not recognized'
  if (is_number_form('missing_procedure_ratio')) error stop 'form without a plain procedure was skipped'
  if (is_number_form('missing_procedure_i64')) error stop 'integer without a plain procedure was skipped'
  if (is_number_form('missing_procedure_f32')) error stop 'f32 without a plain procedure was skipped'
  if (is_number_form('counterflow_effectiveness_unknown')) error stop 'unknown form was skipped'
  if (is_number_form('counterflow_effectiveness')) error stop 'plain procedure was skipped'

  call get_environment_variable('RICEMATH_HT_HX_DATA', dir, status=ios)
  if (ios /= 0) error stop 'set RICEMATH_HT_HX_DATA to the tests/data folder'
  open (newunit=unit, file=trim(dir) // '/../../capi/include/ricemath_hx.h', status='old', &
      action='read', iostat=ios)
  if (ios /= 0) error stop 'cannot open the C header'
  missing = 0
  checked = 0
  do
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    start = index(line, ' rm_hx_')
    if (start == 0 .or. line(1:1) == '/' .or. index(line, '(') == 0) cycle
    stop_at = index(line, '(')
    name = line(start + 7:stop_at - 1)
    if (is_number_form(trim(name))) cycle
    ! Other Fortran names: error_kind and error_kind_name are the kind and kind_name
    ! members of hx_error; version is hx_version.
    if (name == 'error_kind' .or. name == 'error_kind_name' .or. name == 'version') cycle
    checked = checked + 1
    if (.not. is_public(trim(name))) then
      missing = missing + 1
      print '(a, a)', 'not in the Fortran module: ', trim(name)
    end if
  end do
  close (unit)
  print '(a, i0, a, i0, a)', 'checked ', checked, ' functions, ', missing, ' missing'
  if (checked < 40) error stop 'too few functions in the header'
  if (missing /= 0) error stop 'a function of the C header is not in the Fortran module'

contains

  logical function is_number_form(wanted)
    character(len=*), intent(in) :: wanted
    integer :: n, suffix
    n = len_trim(wanted)
    suffix = 0
    is_number_form = .false.
    if (n > 4) then
      if (wanted(n - 3:n) == '_f32' .or. wanted(n - 3:n) == '_i64') suffix = 4
    end if
    if (n > 6) then
      if (wanted(n - 5:n) == '_ratio') suffix = 6
    end if
    if (suffix == 0) return
    ! The forms of this language come with its own task. Never hide a missing plain procedure.
    is_number_form = is_public(wanted(:n - suffix))
  end function is_number_form

  logical function is_public(wanted)
    character(len=*), intent(in) :: wanted
    character(len=1024) :: text
    integer :: u, status
    is_public = .false.
    open (newunit=u, file='src/ricemath_hx.f90', status='old', action='read', iostat=status)
    if (status /= 0) error stop 'cannot open src/ricemath_hx.f90 (run from the package folder)'
    do
      read (u, '(a)', iostat=status) text
      if (status /= 0) exit
      if (trim(text) == '  public :: ' // wanted) then
        is_public = .true.
        exit
      end if
    end do
    close (u)
  end function is_public

end program test_coverage
