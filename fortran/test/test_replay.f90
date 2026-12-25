!> Given the results of the C library for the cases of the repository, when each case is
!> replayed through the module, then status, input name and result bits are equal.
program test_replay
  use, intrinsic :: iso_c_binding, only: c_double, c_float, c_int64_t
  use ricemath_hx
  implicit none
  character(len=4096) :: path, line
  character(len=:), allocatable :: text
  integer :: unit, ios, rows, total, failures, key, index, status
  logical :: seen(0:73)

  call get_environment_variable('RICEMATH_HT_HX_RESULTS', path, status=ios)
  if (ios /= 0) error stop 'set RICEMATH_HT_HX_RESULTS to the results file'
  open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) error stop 'cannot open the results file'
  rows = 0
  total = -1
  failures = 0
  seen = .false.
  do
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:4) == 'END ') read (line(5:), *) total
    if (line(1:2) /= 'R' // achar(9)) cycle
    rows = rows + 1
    text = part(line, 3)
    read (text, *) index
    ! Numbers 37 and above are the F factor functions, replayed by test_f_factor.
    if (index > 36) cycle
    key = 2 * index
    if (part(line, 2) == 'f32') key = key + 1
    seen(key) = .true.
    text = part(line, 7)
    read (text, *) status
    call replay(key, part(line, 4), part(line, 5), part(line, 6), status, part(line, 8))
  end do
  close (unit)
  print '(a, i0, a, i0, a)', 'replayed ', rows, ' cases, ', failures, ' differences'
  if (rows /= total) error stop 'the results file is not complete'
  if (.not. all(seen)) error stop 'a function or precision has no case'
  if (failures /= 0) error stop 'results differ from the C library'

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

  integer function whole(x)
    real(c_double), intent(in) :: x
    if (abs(x) > real(huge(whole), c_double)) error stop 'count does not fit an integer'
    whole = int(x)
  end function whole

  subroutine replay(which, at, args, values, want, want_field)
    integer, intent(in) :: which, want
    character(len=*), intent(in) :: at, args, values, want_field
    real(c_double) :: a(8), got(3)
    real(c_double) :: one_d, pair_d(2)
    real(c_float) :: one_s, pair_s(2)
    type(hx_rating) :: rating_d
    type(hx_rating_f32) :: rating_s
    type(hx_peak) :: peak_d
    type(hx_peak_f32) :: peak_s
    type(hx_error) :: err
    integer(c_int64_t) :: bits
    character(len=:), allocatable :: field, text
    character(len=16) :: hex
    integer :: i, n, count
    logical :: same

    a = 0
    count = 0
    do i = 1, len(args), 17
      if (args == '-') exit
      count = count + 1
      read (args(i:i + 15), '(z16)') bits
      a(count) = transfer(bits, a(count))
    end do
    n = 0
    got = 0
    one_d = 0
    one_s = 0
    pair_d = 0
    pair_s = 0
    rating_d = hx_rating(0, 0, 0)
    rating_s = hx_rating_f32(0, 0, 0)
    peak_d = hx_peak(0, 0)
    peak_s = hx_peak_f32(0, 0)
    select case (which)
    case (0)
      call crossflow_cmax_mixed_effectiveness(a(1), a(2), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (1)
      call crossflow_cmax_mixed_effectiveness(real(a(1), c_float), real(a(2), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (2)
      call crossflow_cmin_mixed_effectiveness(a(1), a(2), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (3)
      call crossflow_cmin_mixed_effectiveness(real(a(1), c_float), real(a(2), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (4)
      call crossflow_both_mixed_effectiveness(a(1), a(2), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (5)
      call crossflow_both_mixed_effectiveness(real(a(1), c_float), real(a(2), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (6)
      call crossflow_cmax_mixed_ntu(a(1), a(2), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (7)
      call crossflow_cmax_mixed_ntu(real(a(1), c_float), real(a(2), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (8)
      call crossflow_cmin_mixed_ntu(a(1), a(2), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (9)
      call crossflow_cmin_mixed_ntu(real(a(1), c_float), real(a(2), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (10)
      call crossflow_both_mixed_peak(a(1), peak_d, err)
      got(1:2) = [real(peak_d%ntu, c_double), real(peak_d%effectiveness, c_double)]
      n = 2
    case (11)
      call crossflow_both_mixed_peak(real(a(1), c_float), peak_s, err)
      got(1:2) = [real(peak_s%ntu, c_double), real(peak_s%effectiveness, c_double)]
      n = 2
    case (12)
      call crossflow_both_mixed_ntu(a(1), a(2), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (13)
      call crossflow_both_mixed_ntu(real(a(1), c_float), real(a(2), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (14)
      call crossflow_unmixed_effectiveness(a(1), a(2), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (15)
      call crossflow_unmixed_effectiveness(real(a(1), c_float), real(a(2), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (16)
      call crossflow_unmixed_effectiveness_approx(a(1), a(2), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (17)
      call crossflow_unmixed_effectiveness_approx(real(a(1), c_float), real(a(2), c_float), one_s, &
          err)
      got(1) = real(one_s, c_double)
      n = 1
    case (18)
      call crossflow_unmixed_ntu(a(1), a(2), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (19)
      call crossflow_unmixed_ntu(real(a(1), c_float), real(a(2), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (20)
      call counterflow_ntu(a(1), a(2), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (21)
      call counterflow_ntu(real(a(1), c_float), real(a(2), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (22)
      call parallel_flow_ntu(a(1), a(2), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (23)
      call parallel_flow_ntu(real(a(1), c_float), real(a(2), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (24)
      call phase_change_ntu(a(1), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (25)
      call phase_change_ntu(real(a(1), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (26)
      call shell_tube_correction_factor(a(1), a(2), whole(a(3)), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (27)
      call shell_tube_correction_factor(real(a(1), c_float), real(a(2), c_float), whole(a(3)), &
          one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (28)
      call shell_tube_max_p(a(1), whole(a(2)), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (29)
      call shell_tube_max_p(real(a(1), c_float), whole(a(2)), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (30)
      call correction_factor(whole(a(1)), whole(a(2)), a(3), a(4), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (31)
      call correction_factor(whole(a(1)), whole(a(2)), real(a(3), c_float), real(a(4), c_float), &
          one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (32)
      call log_mean_temperature_difference(a(1), a(2), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (33)
      call log_mean_temperature_difference(real(a(1), c_float), real(a(2), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (34)
      call counterflow_lmtd(a(1), a(2), a(3), a(4), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (35)
      call counterflow_lmtd(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), &
          real(a(4), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (36)
      call parallel_flow_lmtd(a(1), a(2), a(3), a(4), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (37)
      call parallel_flow_lmtd(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), &
          real(a(4), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (38)
      call p_and_r(a(1), a(2), a(3), a(4), pair_d, err)
      got(1:2) = real(pair_d, c_double)
      n = 2
    case (39)
      call p_and_r(real(a(1), c_float), real(a(2), c_float), real(a(3), c_float), real(a(4), &
          c_float), pair_s, err)
      got(1:2) = real(pair_s, c_double)
      n = 2
    case (40)
      call mean_temperature_difference(whole(a(1)), whole(a(2)), a(3), a(4), a(5), a(6), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (41)
      call mean_temperature_difference(whole(a(1)), whole(a(2)), real(a(3), c_float), real(a(4), &
          c_float), real(a(5), c_float), real(a(6), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (42)
      call ua_from_temperatures(whole(a(1)), whole(a(2)), a(3), a(4), a(5), a(6), a(7), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (43)
      call ua_from_temperatures(whole(a(1)), whole(a(2)), real(a(3), c_float), real(a(4), c_float), &
          real(a(5), c_float), real(a(6), c_float), real(a(7), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (44)
      call shell_tube_effectiveness(a(1), a(2), whole(a(3)), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (45)
      call shell_tube_effectiveness(real(a(1), c_float), real(a(2), c_float), whole(a(3)), one_s, &
          err)
      got(1) = real(one_s, c_double)
      n = 1
    case (46)
      call shell_tube_ntu(a(1), a(2), whole(a(3)), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (47)
      call shell_tube_ntu(real(a(1), c_float), real(a(2), c_float), whole(a(3)), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (48)
      call series_counterflow_effectiveness(a(1), a(2), whole(a(3)), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (49)
      call series_counterflow_effectiveness(real(a(1), c_float), real(a(2), c_float), whole(a(3)), &
          one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (50)
      call series_counterflow_unit_effectiveness(a(1), a(2), whole(a(3)), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (51)
      call series_counterflow_unit_effectiveness(real(a(1), c_float), real(a(2), c_float), &
          whole(a(3)), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (52)
      call series_parallel_effectiveness(a(1), a(2), whole(a(3)), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (53)
      call series_parallel_effectiveness(real(a(1), c_float), real(a(2), c_float), whole(a(3)), &
          one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (54)
      call series_parallel_unit_effectiveness(a(1), a(2), whole(a(3)), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (55)
      call series_parallel_unit_effectiveness(real(a(1), c_float), real(a(2), c_float), &
          whole(a(3)), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (56)
      call counterflow_effectiveness(a(1), a(2), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (57)
      call counterflow_effectiveness(real(a(1), c_float), real(a(2), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (58)
      call parallel_flow_effectiveness(a(1), a(2), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (59)
      call parallel_flow_effectiveness(real(a(1), c_float), real(a(2), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (60)
      call phase_change_effectiveness(a(1), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (61)
      call phase_change_effectiveness(real(a(1), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (62)
      call counterflow_temperatures_at(a(1), a(2), a(3), a(4), a(5), a(6), pair_d, err)
      got(1:2) = real(pair_d, c_double)
      n = 2
    case (63)
      call counterflow_temperatures_at(real(a(1), c_float), real(a(2), c_float), real(a(3), &
          c_float), real(a(4), c_float), real(a(5), c_float), real(a(6), c_float), pair_s, err)
      got(1:2) = real(pair_s, c_double)
      n = 2
    case (64)
      call parallel_flow_temperatures_at(a(1), a(2), a(3), a(4), a(5), a(6), pair_d, err)
      got(1:2) = real(pair_d, c_double)
      n = 2
    case (65)
      call parallel_flow_temperatures_at(real(a(1), c_float), real(a(2), c_float), real(a(3), &
          c_float), real(a(4), c_float), real(a(5), c_float), real(a(6), c_float), pair_s, err)
      got(1:2) = real(pair_s, c_double)
      n = 2
    case (66)
      call effectiveness(whole(a(1)), whole(a(2)), a(3), a(4), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (67)
      call effectiveness(whole(a(1)), whole(a(2)), real(a(3), c_float), real(a(4), c_float), one_s, &
          err)
      got(1) = real(one_s, c_double)
      n = 1
    case (68)
      call rate(whole(a(1)), whole(a(2)), a(3), a(4), a(5), a(6), a(7), rating_d, err)
      got(1:3) = [real(rating_d%duty, c_double), real(rating_d%t_hot_out, c_double), &
          real(rating_d%t_cold_out, c_double)]
      n = 3
    case (69)
      call rate(whole(a(1)), whole(a(2)), real(a(3), c_float), real(a(4), c_float), real(a(5), &
          c_float), real(a(6), c_float), real(a(7), c_float), rating_s, err)
      got(1:3) = [real(rating_s%duty, c_double), real(rating_s%t_hot_out, c_double), &
          real(rating_s%t_cold_out, c_double)]
      n = 3
    case (70)
      call ntu(whole(a(1)), whole(a(2)), a(3), a(4), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (71)
      call ntu(whole(a(1)), whole(a(2)), real(a(3), c_float), real(a(4), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case (72)
      call size_ua(whole(a(1)), whole(a(2)), a(3), a(4), a(5), a(6), a(7), one_d, err)
      got(1) = real(one_d, c_double)
      n = 1
    case (73)
      call size_ua(whole(a(1)), whole(a(2)), real(a(3), c_float), real(a(4), c_float), real(a(5), &
          c_float), real(a(6), c_float), real(a(7), c_float), one_s, err)
      got(1) = real(one_s, c_double)
      n = 1
    case default
      error stop 'unknown function index'
    end select

    field = trim(err%field)
    if (len(field) == 0) field = '-'
    text = '-'
    if (err%ok()) then
      text = ''
      do i = 1, n
        write (hex, '(z16.16)') transfer(got(i), bits)
        if (i > 1) text = text // ','
        text = text // hex
      end do
    end if
    same = err%status == want .and. field == want_field .and. lower(text) == values
    if (.not. same) then
      failures = failures + 1
      if (failures <= 10) print *, at, ' got ', err%status, field, lower(text), ' want ', want, &
          want_field, values
    end if
  end subroutine replay

  pure function lower(text) result(out)
    character(len=*), intent(in) :: text
    character(len=len(text)) :: out
    integer :: i
    do i = 1, len(text)
      out(i:i) = text(i:i)
      if (text(i:i) >= 'A' .and. text(i:i) <= 'F') out(i:i) = achar(iachar(text(i:i)) + 32)
    end do
  end function lower
end program test_replay
