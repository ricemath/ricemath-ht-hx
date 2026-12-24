!> Given measured inputs, when the same-name calls run, then the plain procedure is chosen for plain
!> arguments, the uncertain one for measured arguments, and notes and errors are as in the C library.
program test_uncertain
  use, intrinsic :: iso_c_binding, only: c_double
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan, ieee_positive_inf
  use ricemath_hx_uncertain
  implicit none
  integer :: failures
  failures = 0
  call plain_and_uncertain()
  call near_limit_note()
  call bad_inputs()
  call correlation()
  call other_shapes()
  print '(a, i0, a)', 'uncertain tests: ', failures, ' failures'
  if (failures /= 0) error stop 'uncertain tests failed'

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (ok) return
    failures = failures + 1
    print '(a)', 'FAIL: ' // what
  end subroutine expect

  subroutine plain_and_uncertain()
    real(c_double) :: plain
    type(hx_uncertain) :: res
    type(hx_error) :: err
    call counterflow_effectiveness(2.0_c_double, 0.5_c_double, plain, err)
    call expect(err%ok(), 'plain call')
    call counterflow_effectiveness(hx_measured(2.0_c_double, 0.0_c_double), &
        hx_measured(0.5_c_double, 0.0_c_double), res, err)
    call expect(err%ok(), 'uncertain call')
    call expect(transfer(plain, 1_8) == transfer(res%value, 1_8), 'same bits as the plain call')
    call expect(abs(res%std_dev) <= 0.0_c_double, 'exact inputs give std_dev 0')
    call expect(size(res%gradient) == 2, 'gradient has one entry per input')
    call expect(res%note == 0 .and. len(hx_note_text(res)) == 0, 'no note')
  end subroutine plain_and_uncertain

  subroutine near_limit_note()
    type(hx_uncertain) :: res
    type(hx_error) :: err
    call counterflow_effectiveness(hx_measured(0.1_c_double, 0.1_c_double), &
        hx_measured(0.5_c_double, 0.01_c_double), res, err)
    call expect(err%ok(), 'near_limit still succeeds')
    call expect(res%note /= 0, 'near_limit sets the note')
    call expect(index(hx_note_text(res), 'near_limit') > 0, 'note says near_limit')
    call expect(index(hx_note_text(res), 'ntu') > 0, 'note names the input')
    call expect(res%std_dev > 0.0_c_double, 'full result is returned')
  end subroutine near_limit_note

  subroutine bad_inputs()
    type(hx_uncertain) :: res
    type(hx_error) :: err
    real(c_double) :: bad(3)
    integer :: k
    bad = [-0.1_c_double, ieee_value(1.0_c_double, ieee_quiet_nan), ieee_value(1.0_c_double, ieee_positive_inf)]
    do k = 1, 3
      call counterflow_effectiveness(hx_measured(2.0_c_double, bad(k)), &
          hx_measured(0.5_c_double, 0.0_c_double), res, err)
      call expect(.not. err%ok(), 'bad std_dev is an error')
      call expect(trim(err%field) == 'std_dev', 'error names std_dev')
    end do
    call counterflow_effectiveness(hx_measured(2.0_c_double, 0.1_c_double), &
        hx_measured(-0.5_c_double, 0.0_c_double), res, err)
    call expect(.not. err%ok(), 'nominal outside the range is an error')
  end subroutine bad_inputs

  subroutine correlation()
    type(hx_uncertain) :: free, linked, ident
    type(hx_error) :: err
    real(c_double) :: lk(2, 2), id(2, 2), u(2), var
    type(hx_measured) :: a, b
    a = hx_measured(2.0_c_double, 0.1_c_double)
    b = hx_measured(0.5_c_double, 0.05_c_double)
    u = [a%std_dev, b%std_dev]
    id = reshape([1.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double], [2, 2])
    lk = reshape([1.0_c_double, 0.6_c_double, 0.6_c_double, 1.0_c_double], [2, 2])
    call counterflow_effectiveness(a, b, free, err)
    call counterflow_effectiveness(a, b, ident, err, id)
    call counterflow_effectiveness(a, b, linked, err, lk)
    call expect(err%ok(), 'linked call')
    call expect(transfer(free%std_dev, 1_8) == transfer(ident%std_dev, 1_8), 'identity is the default')
    var = sum([(free%gradient(1) * u(1)) ** 2, (free%gradient(2) * u(2)) ** 2]) &
        + 2.0_c_double * free%gradient(1) * free%gradient(2) * u(1) * u(2) * 0.6_c_double
    call expect(abs(linked%std_dev ** 2 - var) <= 1.0e-12_c_double * var, 'variance with the matrix')
    call counterflow_effectiveness(a, b, linked, err, reshape([1.0_c_double], [1, 1]))
    call expect(.not. err%ok() .and. trim(err%field) == 'corr', 'wrong matrix shape is an error')
  end subroutine correlation

  subroutine other_shapes()
    type(hx_uncertain) :: one, two(2)
    type(hx_error) :: err
    call correction_factor(hx_arrangement_shell_tube, 1, hx_measured(0.3_c_double, 0.01_c_double), &
        hx_measured(0.5_c_double, 0.01_c_double), one, err)
    call expect(err%ok(), 'arrangement call')
    call series_counterflow_effectiveness(hx_measured(0.5_c_double, 0.01_c_double), &
        hx_measured(0.5_c_double, 0.01_c_double), 2, one, err)
    call expect(err%ok(), 'call with a unit count')
    call crossflow_both_mixed_peak(hx_measured(0.5_c_double, 0.01_c_double), two, err)
    call expect(err%ok() .and. size(two(2)%gradient) == 1, 'two outputs')
    call counterflow_effectiveness(hx_measured(2.0_c_double, 0.01_c_double), &
        hx_measured(1.0_c_double, 0.01_c_double), one, err)
    call expect(err%ok() .or. trim(err%reason) /= '', 'seam call returns a result or a reason')
  end subroutine other_shapes

end program test_uncertain
