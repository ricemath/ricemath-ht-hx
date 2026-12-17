program rate_exchanger
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_hx
  implicit none
  type(hx_rating) :: result
  type(hx_error) :: err
  real(c_double) :: effectiveness_value

  ! Counterflow: hot inlet 100 C, cold inlet 20 C, C hot 2 W/K, C cold 3 W/K, UA 4 W/K.
  call rate(hx_arrangement_counterflow, 1, 100.0_c_double, 20.0_c_double, 2.0_c_double, &
            3.0_c_double, 4.0_c_double, result, err)
  if (.not. err%ok()) then
    print '(2a)', 'error: ', trim(err%reason)
    stop 1
  end if
  print '(a, f0.6, a)', 'duty ', result%duty, ' W'
  print '(a, f0.6, a)', 'hot outlet ', result%t_hot_out, ' C'
  print '(a, f0.6, a)', 'cold outlet ', result%t_cold_out, ' C'

  ! A size (NTU) below zero is rejected. The program goes on.
  call counterflow_effectiveness(-1.0_c_double, 0.5_c_double, effectiveness_value, err)
  if (.not. err%ok()) then
    print '(6a)', 'error: ', trim(err%kind_name), ', input ', trim(err%field), ', ', trim(err%reason)
  end if
end program rate_exchanger
