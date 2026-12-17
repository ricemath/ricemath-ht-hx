!> Given an input the C library rejects, when a function is called, then the caller gets a
!> status that names the problem, the result is unchanged and the program goes on.
program test_api
  use, intrinsic :: iso_c_binding, only: c_double, c_float
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan, ieee_positive_inf
  use ricemath_hx
  implicit none
  real(c_double) :: value, nan, inf
  real(c_float) :: value_s
  type(hx_rating) :: rating
  type(hx_error) :: err
  integer :: failures

  failures = 0
  nan = ieee_value(nan, ieee_quiet_nan)
  inf = ieee_value(inf, ieee_positive_inf)

  value = -7
  call counterflow_effectiveness(-1.0_c_double, 0.5_c_double, value, err)
  call check(.not. err%ok() .and. err%kind == hx_invalid_input, 'negative ntu is rejected')
  call check(err%field == 'ntu' .and. err%status == 257, 'the input is named')
  call check(len_trim(err%reason) > 0 .and. len_trim(err%kind_name) > 0, 'there is a reason')
  call check(abs(value + 7) <= 0, 'the value is unchanged')

  call counterflow_effectiveness(nan, 0.5_c_double, value, err)
  call check(.not. err%ok(), 'NaN is rejected')
  call counterflow_effectiveness(inf, 0.5_c_double, value, err)
  call check(.not. err%ok(), 'infinity is rejected')
  call shell_tube_effectiveness(1.0_c_double, 0.5_c_double, -1, value, err)
  call check(err%kind == hx_invalid_input, 'a negative shell count is rejected')
  call shell_tube_effectiveness(1.0_c_double, 0.5_c_double, 0, value, err)
  call check(err%kind == hx_invalid_input, 'a zero shell count is rejected')
  call series_counterflow_effectiveness(0.5_c_float, 0.5_c_float, -3, value_s, err)
  call check(err%kind == hx_invalid_input, 'a negative unit count is rejected')
  call effectiveness(99, 1, 1.0_c_double, 0.5_c_double, value, err)
  call check(.not. err%ok(), 'an unknown arrangement is rejected')
  rating = hx_rating(-7, -7, -7)
  call rate(hx_arrangement_counterflow, 1, 20.0_c_double, 100.0_c_double, 2.0_c_double, &
            3.0_c_double, 4.0_c_double, rating, err)
  call check(.not. err%ok() .and. abs(rating%duty + 7) <= 0, 'swapped inlets are rejected')

  call counterflow_effectiveness(2.0_c_double, 0.5_c_double, value, err)
  call check(err%ok() .and. err%kind == hx_ok .and. len_trim(err%field) == 0, 'good call')
  call check(abs(value - 0.7745997_c_double) < 1.0e-6_c_double, 'known value')
  call check(len(hx_version()) > 0, 'the version is a text')

  if (failures /= 0) error stop 'api tests failed'
  print '(a)', 'api tests passed'

contains

  subroutine check(passed, what)
    logical, intent(in) :: passed
    character(len=*), intent(in) :: what
    if (passed) return
    failures = failures + 1
    print '(2a)', 'FAILED: ', what
  end subroutine check
end program test_api
