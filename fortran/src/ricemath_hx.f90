!> Fortran binding of the ricemath heat exchanger C library (capi/include/ricemath_hx.h).
!>
!> Each function is a subroutine: the inputs, then `value` (the result), then `err`.
!> A failed call sets `err` and leaves `value` unchanged. Nothing here stops the program.
module ricemath_hx
  use, intrinsic :: iso_c_binding, only: c_double, c_float, c_int32_t, c_int64_t, c_char, &
      c_ptr, c_size_t, c_null_char, c_f_pointer
  implicit none
  private

  integer, parameter, public :: hx_ok = 0
  integer, parameter, public :: hx_invalid_input = 1
  integer, parameter, public :: hx_no_value = 2
  integer, parameter, public :: hx_no_convergence = 3
  integer, parameter, public :: hx_null_pointer = 4
  integer, parameter, public :: hx_panic = 5
  integer, parameter, public :: hx_unknown_error = 6
  integer, parameter, public :: hx_arrangement_counterflow = 0
  integer, parameter, public :: hx_arrangement_parallel_flow = 1
  integer, parameter, public :: hx_arrangement_shell_tube = 2
  integer, parameter, public :: hx_arrangement_crossflow_unmixed = 3
  integer, parameter, public :: hx_arrangement_crossflow_cmax_mixed = 4
  integer, parameter, public :: hx_arrangement_crossflow_cmin_mixed = 5
  integer, parameter, public :: hx_arrangement_crossflow_both_mixed = 6

  !> Outlet temperatures and duty of a rated exchanger.
  type, bind(c), public :: hx_rating
    real(c_double) :: duty, t_hot_out, t_cold_out
  end type hx_rating

  type, bind(c), public :: hx_rating_f32
    real(c_float) :: duty, t_hot_out, t_cold_out
  end type hx_rating_f32

  !> Peak of the crossflow exchanger with both streams mixed.
  type, bind(c), public :: hx_peak
    real(c_double) :: ntu, effectiveness
  end type hx_peak

  type, bind(c), public :: hx_peak_f32
    real(c_float) :: ntu, effectiveness
  end type hx_peak_f32

  !> Outcome of one call. `status` is 0 on success.
  type, public :: hx_error
    integer :: status = 0 !< Full status of the C library.
    integer :: kind = 0 !< Error kind: one of hx_ok, hx_invalid_input, ...
    character(len=32) :: field = '' !< Name of the rejected input, or blank.
    character(len=128) :: reason = '' !< Why the input was rejected, or blank.
    character(len=32) :: kind_name = '' !< Name of the error kind.
  contains
    procedure :: ok => error_ok
  end type hx_error

  type, bind(c) :: c_error_detail
    integer(c_int32_t) :: code = 0, set = 0
    integer(c_int64_t) :: expected = 0, found = 0, index = 0
    real(c_double) :: expected_value = 0, found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type c_error_detail

  public :: hx_version
  public :: hx_error_from_c
  public :: crossflow_cmax_mixed_effectiveness
  public :: crossflow_cmin_mixed_effectiveness
  public :: crossflow_both_mixed_effectiveness
  public :: crossflow_cmax_mixed_ntu
  public :: crossflow_cmin_mixed_ntu
  public :: crossflow_both_mixed_peak
  public :: crossflow_both_mixed_ntu
  public :: crossflow_both_mixed_correction_factor
  public :: shell_f_p
  public :: shell_f_ntu1
  public :: shell_f_correction_factor
  public :: shell_j_p
  public :: shell_j_ntu1
  public :: shell_j_correction_factor
  public :: shell_x_p
  public :: shell_x_ntu1
  public :: shell_x_correction_factor
  public :: shell_j2_p
  public :: shell_j2_ntu1
  public :: shell_j2_correction_factor
  public :: crossflow_unmixed_effectiveness
  public :: crossflow_unmixed_effectiveness_approx
  public :: crossflow_unmixed_ntu
  public :: counterflow_ntu
  public :: parallel_flow_ntu
  public :: phase_change_ntu
  public :: shell_tube_correction_factor
  public :: shell_tube_max_p
  public :: correction_factor
  public :: log_mean_temperature_difference
  public :: counterflow_lmtd
  public :: parallel_flow_lmtd
  public :: p_and_r
  public :: mean_temperature_difference
  public :: ua_from_temperatures
  public :: shell_tube_effectiveness
  public :: shell_tube_ntu
  public :: series_counterflow_effectiveness
  public :: series_counterflow_unit_effectiveness
  public :: series_parallel_effectiveness
  public :: series_parallel_unit_effectiveness
  public :: counterflow_effectiveness
  public :: parallel_flow_effectiveness
  public :: phase_change_effectiveness
  public :: counterflow_temperatures_at
  public :: parallel_flow_temperatures_at
  public :: effectiveness
  public :: rate
  public :: ntu
  public :: size_ua

  interface crossflow_cmax_mixed_effectiveness
    module procedure crossflow_cmax_mixed_effectiveness_f64
    module procedure crossflow_cmax_mixed_effectiveness_f32
  end interface crossflow_cmax_mixed_effectiveness

  interface crossflow_cmin_mixed_effectiveness
    module procedure crossflow_cmin_mixed_effectiveness_f64
    module procedure crossflow_cmin_mixed_effectiveness_f32
  end interface crossflow_cmin_mixed_effectiveness

  interface crossflow_both_mixed_effectiveness
    module procedure crossflow_both_mixed_effectiveness_f64
    module procedure crossflow_both_mixed_effectiveness_f32
  end interface crossflow_both_mixed_effectiveness

  interface crossflow_cmax_mixed_ntu
    module procedure crossflow_cmax_mixed_ntu_f64
    module procedure crossflow_cmax_mixed_ntu_f32
  end interface crossflow_cmax_mixed_ntu

  interface crossflow_cmin_mixed_ntu
    module procedure crossflow_cmin_mixed_ntu_f64
    module procedure crossflow_cmin_mixed_ntu_f32
  end interface crossflow_cmin_mixed_ntu

  interface crossflow_both_mixed_peak
    module procedure crossflow_both_mixed_peak_f64
    module procedure crossflow_both_mixed_peak_f32
  end interface crossflow_both_mixed_peak

  interface crossflow_both_mixed_ntu
    module procedure crossflow_both_mixed_ntu_f64
    module procedure crossflow_both_mixed_ntu_f32
  end interface crossflow_both_mixed_ntu

  interface crossflow_both_mixed_correction_factor
    module procedure crossflow_both_mixed_correction_factor_f64
    module procedure crossflow_both_mixed_correction_factor_f32
  end interface crossflow_both_mixed_correction_factor

  interface shell_f_p
    module procedure shell_f_p_f64
    module procedure shell_f_p_f32
  end interface shell_f_p

  interface shell_f_ntu1
    module procedure shell_f_ntu1_f64
    module procedure shell_f_ntu1_f32
  end interface shell_f_ntu1

  interface shell_f_correction_factor
    module procedure shell_f_correction_factor_f64
    module procedure shell_f_correction_factor_f32
  end interface shell_f_correction_factor

  interface shell_j_p
    module procedure shell_j_p_f64
    module procedure shell_j_p_f32
  end interface shell_j_p

  interface shell_j_ntu1
    module procedure shell_j_ntu1_f64
    module procedure shell_j_ntu1_f32
  end interface shell_j_ntu1

  interface shell_j_correction_factor
    module procedure shell_j_correction_factor_f64
    module procedure shell_j_correction_factor_f32
  end interface shell_j_correction_factor

  interface shell_x_p
    module procedure shell_x_p_f64
    module procedure shell_x_p_f32
  end interface shell_x_p

  interface shell_x_ntu1
    module procedure shell_x_ntu1_f64
    module procedure shell_x_ntu1_f32
  end interface shell_x_ntu1

  interface shell_x_correction_factor
    module procedure shell_x_correction_factor_f64
    module procedure shell_x_correction_factor_f32
  end interface shell_x_correction_factor

  interface shell_j2_p
    module procedure shell_j2_p_f64
    module procedure shell_j2_p_f32
  end interface shell_j2_p

  interface shell_j2_ntu1
    module procedure shell_j2_ntu1_f64
    module procedure shell_j2_ntu1_f32
  end interface shell_j2_ntu1

  interface shell_j2_correction_factor
    module procedure shell_j2_correction_factor_f64
    module procedure shell_j2_correction_factor_f32
  end interface shell_j2_correction_factor

  interface crossflow_unmixed_effectiveness
    module procedure crossflow_unmixed_effectiveness_f64
    module procedure crossflow_unmixed_effectiveness_f32
  end interface crossflow_unmixed_effectiveness

  interface crossflow_unmixed_effectiveness_approx
    module procedure crossflow_unmixed_effectiveness_approx_f64
    module procedure crossflow_unmixed_effectiveness_approx_f32
  end interface crossflow_unmixed_effectiveness_approx

  interface crossflow_unmixed_ntu
    module procedure crossflow_unmixed_ntu_f64
    module procedure crossflow_unmixed_ntu_f32
  end interface crossflow_unmixed_ntu

  interface counterflow_ntu
    module procedure counterflow_ntu_f64
    module procedure counterflow_ntu_f32
  end interface counterflow_ntu

  interface parallel_flow_ntu
    module procedure parallel_flow_ntu_f64
    module procedure parallel_flow_ntu_f32
  end interface parallel_flow_ntu

  interface phase_change_ntu
    module procedure phase_change_ntu_f64
    module procedure phase_change_ntu_f32
  end interface phase_change_ntu

  interface shell_tube_correction_factor
    module procedure shell_tube_correction_factor_f64
    module procedure shell_tube_correction_factor_f32
  end interface shell_tube_correction_factor

  interface shell_tube_max_p
    module procedure shell_tube_max_p_f64
    module procedure shell_tube_max_p_f32
  end interface shell_tube_max_p

  interface correction_factor
    module procedure correction_factor_f64
    module procedure correction_factor_f32
  end interface correction_factor

  interface log_mean_temperature_difference
    module procedure log_mean_temperature_difference_f64
    module procedure log_mean_temperature_difference_f32
  end interface log_mean_temperature_difference

  interface counterflow_lmtd
    module procedure counterflow_lmtd_f64
    module procedure counterflow_lmtd_f32
  end interface counterflow_lmtd

  interface parallel_flow_lmtd
    module procedure parallel_flow_lmtd_f64
    module procedure parallel_flow_lmtd_f32
  end interface parallel_flow_lmtd

  interface p_and_r
    module procedure p_and_r_f64
    module procedure p_and_r_f32
  end interface p_and_r

  interface mean_temperature_difference
    module procedure mean_temperature_difference_f64
    module procedure mean_temperature_difference_f32
  end interface mean_temperature_difference

  interface ua_from_temperatures
    module procedure ua_from_temperatures_f64
    module procedure ua_from_temperatures_f32
  end interface ua_from_temperatures

  interface shell_tube_effectiveness
    module procedure shell_tube_effectiveness_f64
    module procedure shell_tube_effectiveness_f32
  end interface shell_tube_effectiveness

  interface shell_tube_ntu
    module procedure shell_tube_ntu_f64
    module procedure shell_tube_ntu_f32
  end interface shell_tube_ntu

  interface series_counterflow_effectiveness
    module procedure series_counterflow_effectiveness_f64
    module procedure series_counterflow_effectiveness_f32
  end interface series_counterflow_effectiveness

  interface series_counterflow_unit_effectiveness
    module procedure series_counterflow_unit_effectiveness_f64
    module procedure series_counterflow_unit_effectiveness_f32
  end interface series_counterflow_unit_effectiveness

  interface series_parallel_effectiveness
    module procedure series_parallel_effectiveness_f64
    module procedure series_parallel_effectiveness_f32
  end interface series_parallel_effectiveness

  interface series_parallel_unit_effectiveness
    module procedure series_parallel_unit_effectiveness_f64
    module procedure series_parallel_unit_effectiveness_f32
  end interface series_parallel_unit_effectiveness

  interface counterflow_effectiveness
    module procedure counterflow_effectiveness_f64
    module procedure counterflow_effectiveness_f32
  end interface counterflow_effectiveness

  interface parallel_flow_effectiveness
    module procedure parallel_flow_effectiveness_f64
    module procedure parallel_flow_effectiveness_f32
  end interface parallel_flow_effectiveness

  interface phase_change_effectiveness
    module procedure phase_change_effectiveness_f64
    module procedure phase_change_effectiveness_f32
  end interface phase_change_effectiveness

  interface counterflow_temperatures_at
    module procedure counterflow_temperatures_at_f64
    module procedure counterflow_temperatures_at_f32
  end interface counterflow_temperatures_at

  interface parallel_flow_temperatures_at
    module procedure parallel_flow_temperatures_at_f64
    module procedure parallel_flow_temperatures_at_f32
  end interface parallel_flow_temperatures_at

  interface effectiveness
    module procedure effectiveness_f64
    module procedure effectiveness_f32
  end interface effectiveness

  interface rate
    module procedure rate_f64
    module procedure rate_f32
  end interface rate

  interface ntu
    module procedure ntu_f64
    module procedure ntu_f32
  end interface ntu

  interface size_ua
    module procedure size_ua_f64
    module procedure size_ua_f32
  end interface size_ua

  interface
    function c_version() bind(c, name="rm_hx_version") result(text)
      import
      type(c_ptr) :: text
    end function c_version
    function c_kind(code) bind(c, name="rm_hx_error_kind") result(kind)
      import
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: kind
    end function c_kind
    function c_kind_name(code) bind(c, name="rm_hx_error_kind_name") result(text)
      import
      integer(c_int32_t), value :: code
      type(c_ptr) :: text
    end function c_kind_name
    pure function c_strlen(text) bind(c, name="strlen") result(length)
      import
      type(c_ptr), value :: text
      integer(c_size_t) :: length
    end function c_strlen
    function c_crossflow_cmax_mixed_effectiveness_f64(ntu, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_cmax_mixed_effectiveness") result(status)
      import
      real(c_double), value :: ntu
      real(c_double), value :: cr
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_cmax_mixed_effectiveness_f64
    function c_crossflow_cmax_mixed_effectiveness_f32(ntu, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_cmax_mixed_effectiveness_f32") result(status)
      import
      real(c_float), value :: ntu
      real(c_float), value :: cr
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_cmax_mixed_effectiveness_f32
    function c_crossflow_cmin_mixed_effectiveness_f64(ntu, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_cmin_mixed_effectiveness") result(status)
      import
      real(c_double), value :: ntu
      real(c_double), value :: cr
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_cmin_mixed_effectiveness_f64
    function c_crossflow_cmin_mixed_effectiveness_f32(ntu, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_cmin_mixed_effectiveness_f32") result(status)
      import
      real(c_float), value :: ntu
      real(c_float), value :: cr
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_cmin_mixed_effectiveness_f32
    function c_crossflow_both_mixed_effectiveness_f64(ntu, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_both_mixed_effectiveness") result(status)
      import
      real(c_double), value :: ntu
      real(c_double), value :: cr
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_both_mixed_effectiveness_f64
    function c_crossflow_both_mixed_effectiveness_f32(ntu, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_both_mixed_effectiveness_f32") result(status)
      import
      real(c_float), value :: ntu
      real(c_float), value :: cr
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_both_mixed_effectiveness_f32
    function c_crossflow_cmax_mixed_ntu_f64(effectiveness, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_cmax_mixed_ntu") result(status)
      import
      real(c_double), value :: effectiveness
      real(c_double), value :: cr
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_cmax_mixed_ntu_f64
    function c_crossflow_cmax_mixed_ntu_f32(effectiveness, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_cmax_mixed_ntu_f32") result(status)
      import
      real(c_float), value :: effectiveness
      real(c_float), value :: cr
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_cmax_mixed_ntu_f32
    function c_crossflow_cmin_mixed_ntu_f64(effectiveness, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_cmin_mixed_ntu") result(status)
      import
      real(c_double), value :: effectiveness
      real(c_double), value :: cr
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_cmin_mixed_ntu_f64
    function c_crossflow_cmin_mixed_ntu_f32(effectiveness, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_cmin_mixed_ntu_f32") result(status)
      import
      real(c_float), value :: effectiveness
      real(c_float), value :: cr
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_cmin_mixed_ntu_f32
    function c_crossflow_both_mixed_peak_f64(cr, out, detail) bind(c, &
        name="rm_hx_crossflow_both_mixed_peak") result(status)
      import
      real(c_double), value :: cr
      type(hx_peak), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_both_mixed_peak_f64
    function c_crossflow_both_mixed_peak_f32(cr, out, detail) bind(c, &
        name="rm_hx_crossflow_both_mixed_peak_f32") result(status)
      import
      real(c_float), value :: cr
      type(hx_peak_f32), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_both_mixed_peak_f32
    function c_crossflow_both_mixed_ntu_f64(effectiveness, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_both_mixed_ntu") result(status)
      import
      real(c_double), value :: effectiveness
      real(c_double), value :: cr
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_both_mixed_ntu_f64
    function c_crossflow_both_mixed_ntu_f32(effectiveness, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_both_mixed_ntu_f32") result(status)
      import
      real(c_float), value :: effectiveness
      real(c_float), value :: cr
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_both_mixed_ntu_f32
    function c_crossflow_both_mixed_correction_factor_f64(p, r, out, detail) bind(c, &
        name="rm_hx_crossflow_both_mixed_correction_factor") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_both_mixed_correction_factor_f64
    function c_crossflow_both_mixed_correction_factor_f32(p, r, out, detail) bind(c, &
        name="rm_hx_crossflow_both_mixed_correction_factor_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_both_mixed_correction_factor_f32
    function c_shell_f_p_f64(ntu1, r, out, detail) bind(c, &
        name="rm_hx_shell_f_p") result(status)
      import
      real(c_double), value :: ntu1
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_f_p_f64
    function c_shell_f_p_f32(ntu1, r, out, detail) bind(c, &
        name="rm_hx_shell_f_p_f32") result(status)
      import
      real(c_float), value :: ntu1
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_f_p_f32
    function c_shell_f_ntu1_f64(p, r, out, detail) bind(c, &
        name="rm_hx_shell_f_ntu1") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_f_ntu1_f64
    function c_shell_f_ntu1_f32(p, r, out, detail) bind(c, &
        name="rm_hx_shell_f_ntu1_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_f_ntu1_f32
    function c_shell_f_correction_factor_f64(p, r, out, detail) bind(c, &
        name="rm_hx_shell_f_correction_factor") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_f_correction_factor_f64
    function c_shell_f_correction_factor_f32(p, r, out, detail) bind(c, &
        name="rm_hx_shell_f_correction_factor_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_f_correction_factor_f32
    function c_shell_j_p_f64(ntu1, r, out, detail) bind(c, &
        name="rm_hx_shell_j_p") result(status)
      import
      real(c_double), value :: ntu1
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_j_p_f64
    function c_shell_j_p_f32(ntu1, r, out, detail) bind(c, &
        name="rm_hx_shell_j_p_f32") result(status)
      import
      real(c_float), value :: ntu1
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_j_p_f32
    function c_shell_j_ntu1_f64(p, r, out, detail) bind(c, &
        name="rm_hx_shell_j_ntu1") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_j_ntu1_f64
    function c_shell_j_ntu1_f32(p, r, out, detail) bind(c, &
        name="rm_hx_shell_j_ntu1_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_j_ntu1_f32
    function c_shell_j_correction_factor_f64(p, r, out, detail) bind(c, &
        name="rm_hx_shell_j_correction_factor") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_j_correction_factor_f64
    function c_shell_j_correction_factor_f32(p, r, out, detail) bind(c, &
        name="rm_hx_shell_j_correction_factor_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_j_correction_factor_f32
    function c_shell_x_p_f64(ntu1, r, out, detail) bind(c, &
        name="rm_hx_shell_x_p") result(status)
      import
      real(c_double), value :: ntu1
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_x_p_f64
    function c_shell_x_p_f32(ntu1, r, out, detail) bind(c, &
        name="rm_hx_shell_x_p_f32") result(status)
      import
      real(c_float), value :: ntu1
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_x_p_f32
    function c_shell_x_ntu1_f64(p, r, out, detail) bind(c, &
        name="rm_hx_shell_x_ntu1") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_x_ntu1_f64
    function c_shell_x_ntu1_f32(p, r, out, detail) bind(c, &
        name="rm_hx_shell_x_ntu1_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_x_ntu1_f32
    function c_shell_x_correction_factor_f64(p, r, out, detail) bind(c, &
        name="rm_hx_shell_x_correction_factor") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_x_correction_factor_f64
    function c_shell_x_correction_factor_f32(p, r, out, detail) bind(c, &
        name="rm_hx_shell_x_correction_factor_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_x_correction_factor_f32
    function c_shell_j2_p_f64(ntu1, r, out, detail) bind(c, &
        name="rm_hx_shell_j2_p") result(status)
      import
      real(c_double), value :: ntu1
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_j2_p_f64
    function c_shell_j2_p_f32(ntu1, r, out, detail) bind(c, &
        name="rm_hx_shell_j2_p_f32") result(status)
      import
      real(c_float), value :: ntu1
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_j2_p_f32
    function c_shell_j2_ntu1_f64(p, r, out, detail) bind(c, &
        name="rm_hx_shell_j2_ntu1") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_j2_ntu1_f64
    function c_shell_j2_ntu1_f32(p, r, out, detail) bind(c, &
        name="rm_hx_shell_j2_ntu1_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_j2_ntu1_f32
    function c_shell_j2_correction_factor_f64(p, r, out, detail) bind(c, &
        name="rm_hx_shell_j2_correction_factor") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_j2_correction_factor_f64
    function c_shell_j2_correction_factor_f32(p, r, out, detail) bind(c, &
        name="rm_hx_shell_j2_correction_factor_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_j2_correction_factor_f32
    function c_crossflow_unmixed_effectiveness_f64(ntu, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_unmixed_effectiveness") result(status)
      import
      real(c_double), value :: ntu
      real(c_double), value :: cr
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_unmixed_effectiveness_f64
    function c_crossflow_unmixed_effectiveness_f32(ntu, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_unmixed_effectiveness_f32") result(status)
      import
      real(c_float), value :: ntu
      real(c_float), value :: cr
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_unmixed_effectiveness_f32
    function c_crossflow_unmixed_effectiveness_approx_f64(ntu, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_unmixed_effectiveness_approx") result(status)
      import
      real(c_double), value :: ntu
      real(c_double), value :: cr
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_unmixed_effectiveness_approx_f64
    function c_crossflow_unmixed_effectiveness_approx_f32(ntu, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_unmixed_effectiveness_approx_f32") result(status)
      import
      real(c_float), value :: ntu
      real(c_float), value :: cr
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_unmixed_effectiveness_approx_f32
    function c_crossflow_unmixed_ntu_f64(effectiveness, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_unmixed_ntu") result(status)
      import
      real(c_double), value :: effectiveness
      real(c_double), value :: cr
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_unmixed_ntu_f64
    function c_crossflow_unmixed_ntu_f32(effectiveness, cr, out, detail) bind(c, &
        name="rm_hx_crossflow_unmixed_ntu_f32") result(status)
      import
      real(c_float), value :: effectiveness
      real(c_float), value :: cr
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_crossflow_unmixed_ntu_f32
    function c_counterflow_ntu_f64(effectiveness, cr, out, detail) bind(c, &
        name="rm_hx_counterflow_ntu") result(status)
      import
      real(c_double), value :: effectiveness
      real(c_double), value :: cr
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_counterflow_ntu_f64
    function c_counterflow_ntu_f32(effectiveness, cr, out, detail) bind(c, &
        name="rm_hx_counterflow_ntu_f32") result(status)
      import
      real(c_float), value :: effectiveness
      real(c_float), value :: cr
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_counterflow_ntu_f32
    function c_parallel_flow_ntu_f64(effectiveness, cr, out, detail) bind(c, &
        name="rm_hx_parallel_flow_ntu") result(status)
      import
      real(c_double), value :: effectiveness
      real(c_double), value :: cr
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_parallel_flow_ntu_f64
    function c_parallel_flow_ntu_f32(effectiveness, cr, out, detail) bind(c, &
        name="rm_hx_parallel_flow_ntu_f32") result(status)
      import
      real(c_float), value :: effectiveness
      real(c_float), value :: cr
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_parallel_flow_ntu_f32
    function c_phase_change_ntu_f64(effectiveness, out, detail) bind(c, &
        name="rm_hx_phase_change_ntu") result(status)
      import
      real(c_double), value :: effectiveness
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_phase_change_ntu_f64
    function c_phase_change_ntu_f32(effectiveness, out, detail) bind(c, &
        name="rm_hx_phase_change_ntu_f32") result(status)
      import
      real(c_float), value :: effectiveness
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_phase_change_ntu_f32
    function c_shell_tube_correction_factor_f64(p, r, shell_passes, out, detail) bind(c, &
        name="rm_hx_shell_tube_correction_factor") result(status)
      import
      real(c_double), value :: p
      real(c_double), value :: r
      integer(c_int32_t), value :: shell_passes
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_tube_correction_factor_f64
    function c_shell_tube_correction_factor_f32(p, r, shell_passes, out, detail) bind(c, &
        name="rm_hx_shell_tube_correction_factor_f32") result(status)
      import
      real(c_float), value :: p
      real(c_float), value :: r
      integer(c_int32_t), value :: shell_passes
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_tube_correction_factor_f32
    function c_shell_tube_max_p_f64(r, shell_passes, out, detail) bind(c, &
        name="rm_hx_shell_tube_max_p") result(status)
      import
      real(c_double), value :: r
      integer(c_int32_t), value :: shell_passes
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_tube_max_p_f64
    function c_shell_tube_max_p_f32(r, shell_passes, out, detail) bind(c, &
        name="rm_hx_shell_tube_max_p_f32") result(status)
      import
      real(c_float), value :: r
      integer(c_int32_t), value :: shell_passes
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_tube_max_p_f32
    function c_correction_factor_f64(arrangement, shell_passes, p, r, out, detail) bind(c, &
        name="rm_hx_correction_factor") result(status)
      import
      integer(c_int32_t), value :: arrangement
      integer(c_int32_t), value :: shell_passes
      real(c_double), value :: p
      real(c_double), value :: r
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_correction_factor_f64
    function c_correction_factor_f32(arrangement, shell_passes, p, r, out, detail) bind(c, &
        name="rm_hx_correction_factor_f32") result(status)
      import
      integer(c_int32_t), value :: arrangement
      integer(c_int32_t), value :: shell_passes
      real(c_float), value :: p
      real(c_float), value :: r
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_correction_factor_f32
    function c_log_mean_temperature_difference_f64(dt_a, dt_b, out, detail) bind(c, &
        name="rm_hx_log_mean_temperature_difference") result(status)
      import
      real(c_double), value :: dt_a
      real(c_double), value :: dt_b
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_log_mean_temperature_difference_f64
    function c_log_mean_temperature_difference_f32(dt_a, dt_b, out, detail) bind(c, &
        name="rm_hx_log_mean_temperature_difference_f32") result(status)
      import
      real(c_float), value :: dt_a
      real(c_float), value :: dt_b
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_log_mean_temperature_difference_f32
    function c_counterflow_lmtd_f64(t_hot_in, t_hot_out, t_cold_in, t_cold_out, out, &
        detail) bind(c, name="rm_hx_counterflow_lmtd") result(status)
      import
      real(c_double), value :: t_hot_in
      real(c_double), value :: t_hot_out
      real(c_double), value :: t_cold_in
      real(c_double), value :: t_cold_out
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_counterflow_lmtd_f64
    function c_counterflow_lmtd_f32(t_hot_in, t_hot_out, t_cold_in, t_cold_out, out, &
        detail) bind(c, name="rm_hx_counterflow_lmtd_f32") result(status)
      import
      real(c_float), value :: t_hot_in
      real(c_float), value :: t_hot_out
      real(c_float), value :: t_cold_in
      real(c_float), value :: t_cold_out
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_counterflow_lmtd_f32
    function c_parallel_flow_lmtd_f64(t_hot_in, t_hot_out, t_cold_in, t_cold_out, out, &
        detail) bind(c, name="rm_hx_parallel_flow_lmtd") result(status)
      import
      real(c_double), value :: t_hot_in
      real(c_double), value :: t_hot_out
      real(c_double), value :: t_cold_in
      real(c_double), value :: t_cold_out
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_parallel_flow_lmtd_f64
    function c_parallel_flow_lmtd_f32(t_hot_in, t_hot_out, t_cold_in, t_cold_out, out, &
        detail) bind(c, name="rm_hx_parallel_flow_lmtd_f32") result(status)
      import
      real(c_float), value :: t_hot_in
      real(c_float), value :: t_hot_out
      real(c_float), value :: t_cold_in
      real(c_float), value :: t_cold_out
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_parallel_flow_lmtd_f32
    function c_p_and_r_f64(t_in, t_out, t_other_in, t_other_out, out, detail) bind(c, &
        name="rm_hx_p_and_r") result(status)
      import
      real(c_double), value :: t_in
      real(c_double), value :: t_out
      real(c_double), value :: t_other_in
      real(c_double), value :: t_other_out
      real(c_double), intent(inout) :: out(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_p_and_r_f64
    function c_p_and_r_f32(t_in, t_out, t_other_in, t_other_out, out, detail) bind(c, &
        name="rm_hx_p_and_r_f32") result(status)
      import
      real(c_float), value :: t_in
      real(c_float), value :: t_out
      real(c_float), value :: t_other_in
      real(c_float), value :: t_other_out
      real(c_float), intent(inout) :: out(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_p_and_r_f32
    function c_mean_temperature_difference_f64(arrangement, shell_passes, t_hot_in, t_hot_out, &
        t_cold_in, t_cold_out, out, detail) bind(c, &
        name="rm_hx_mean_temperature_difference") result(status)
      import
      integer(c_int32_t), value :: arrangement
      integer(c_int32_t), value :: shell_passes
      real(c_double), value :: t_hot_in
      real(c_double), value :: t_hot_out
      real(c_double), value :: t_cold_in
      real(c_double), value :: t_cold_out
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_mean_temperature_difference_f64
    function c_mean_temperature_difference_f32(arrangement, shell_passes, t_hot_in, t_hot_out, &
        t_cold_in, t_cold_out, out, detail) bind(c, &
        name="rm_hx_mean_temperature_difference_f32") result(status)
      import
      integer(c_int32_t), value :: arrangement
      integer(c_int32_t), value :: shell_passes
      real(c_float), value :: t_hot_in
      real(c_float), value :: t_hot_out
      real(c_float), value :: t_cold_in
      real(c_float), value :: t_cold_out
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_mean_temperature_difference_f32
    function c_ua_from_temperatures_f64(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, &
        t_cold_out, duty, out, detail) bind(c, name="rm_hx_ua_from_temperatures") result(status)
      import
      integer(c_int32_t), value :: arrangement
      integer(c_int32_t), value :: shell_passes
      real(c_double), value :: t_hot_in
      real(c_double), value :: t_hot_out
      real(c_double), value :: t_cold_in
      real(c_double), value :: t_cold_out
      real(c_double), value :: duty
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_ua_from_temperatures_f64
    function c_ua_from_temperatures_f32(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, &
        t_cold_out, duty, out, detail) bind(c, name="rm_hx_ua_from_temperatures_f32") result(status)
      import
      integer(c_int32_t), value :: arrangement
      integer(c_int32_t), value :: shell_passes
      real(c_float), value :: t_hot_in
      real(c_float), value :: t_hot_out
      real(c_float), value :: t_cold_in
      real(c_float), value :: t_cold_out
      real(c_float), value :: duty
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_ua_from_temperatures_f32
    function c_shell_tube_effectiveness_f64(ntu, cr, shell_passes, out, detail) bind(c, &
        name="rm_hx_shell_tube_effectiveness") result(status)
      import
      real(c_double), value :: ntu
      real(c_double), value :: cr
      integer(c_int32_t), value :: shell_passes
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_tube_effectiveness_f64
    function c_shell_tube_effectiveness_f32(ntu, cr, shell_passes, out, detail) bind(c, &
        name="rm_hx_shell_tube_effectiveness_f32") result(status)
      import
      real(c_float), value :: ntu
      real(c_float), value :: cr
      integer(c_int32_t), value :: shell_passes
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_tube_effectiveness_f32
    function c_shell_tube_ntu_f64(effectiveness, cr, shell_passes, out, detail) bind(c, &
        name="rm_hx_shell_tube_ntu") result(status)
      import
      real(c_double), value :: effectiveness
      real(c_double), value :: cr
      integer(c_int32_t), value :: shell_passes
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_tube_ntu_f64
    function c_shell_tube_ntu_f32(effectiveness, cr, shell_passes, out, detail) bind(c, &
        name="rm_hx_shell_tube_ntu_f32") result(status)
      import
      real(c_float), value :: effectiveness
      real(c_float), value :: cr
      integer(c_int32_t), value :: shell_passes
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_shell_tube_ntu_f32
    function c_series_counterflow_effectiveness_f64(unit_effectiveness, cr, units, out, &
        detail) bind(c, name="rm_hx_series_counterflow_effectiveness") result(status)
      import
      real(c_double), value :: unit_effectiveness
      real(c_double), value :: cr
      integer(c_int32_t), value :: units
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_series_counterflow_effectiveness_f64
    function c_series_counterflow_effectiveness_f32(unit_effectiveness, cr, units, out, &
        detail) bind(c, name="rm_hx_series_counterflow_effectiveness_f32") result(status)
      import
      real(c_float), value :: unit_effectiveness
      real(c_float), value :: cr
      integer(c_int32_t), value :: units
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_series_counterflow_effectiveness_f32
    function c_series_counterflow_unit_effectiveness_f64(effectiveness, cr, units, out, &
        detail) bind(c, name="rm_hx_series_counterflow_unit_effectiveness") result(status)
      import
      real(c_double), value :: effectiveness
      real(c_double), value :: cr
      integer(c_int32_t), value :: units
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_series_counterflow_unit_effectiveness_f64
    function c_series_counterflow_unit_effectiveness_f32(effectiveness, cr, units, out, &
        detail) bind(c, name="rm_hx_series_counterflow_unit_effectiveness_f32") result(status)
      import
      real(c_float), value :: effectiveness
      real(c_float), value :: cr
      integer(c_int32_t), value :: units
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_series_counterflow_unit_effectiveness_f32
    function c_series_parallel_effectiveness_f64(unit_effectiveness, cr, units, out, &
        detail) bind(c, name="rm_hx_series_parallel_effectiveness") result(status)
      import
      real(c_double), value :: unit_effectiveness
      real(c_double), value :: cr
      integer(c_int32_t), value :: units
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_series_parallel_effectiveness_f64
    function c_series_parallel_effectiveness_f32(unit_effectiveness, cr, units, out, &
        detail) bind(c, name="rm_hx_series_parallel_effectiveness_f32") result(status)
      import
      real(c_float), value :: unit_effectiveness
      real(c_float), value :: cr
      integer(c_int32_t), value :: units
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_series_parallel_effectiveness_f32
    function c_series_parallel_unit_effectiveness_f64(effectiveness, cr, units, out, &
        detail) bind(c, name="rm_hx_series_parallel_unit_effectiveness") result(status)
      import
      real(c_double), value :: effectiveness
      real(c_double), value :: cr
      integer(c_int32_t), value :: units
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_series_parallel_unit_effectiveness_f64
    function c_series_parallel_unit_effectiveness_f32(effectiveness, cr, units, out, &
        detail) bind(c, name="rm_hx_series_parallel_unit_effectiveness_f32") result(status)
      import
      real(c_float), value :: effectiveness
      real(c_float), value :: cr
      integer(c_int32_t), value :: units
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_series_parallel_unit_effectiveness_f32
    function c_counterflow_effectiveness_f64(ntu, cr, out, detail) bind(c, &
        name="rm_hx_counterflow_effectiveness") result(status)
      import
      real(c_double), value :: ntu
      real(c_double), value :: cr
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_counterflow_effectiveness_f64
    function c_counterflow_effectiveness_f32(ntu, cr, out, detail) bind(c, &
        name="rm_hx_counterflow_effectiveness_f32") result(status)
      import
      real(c_float), value :: ntu
      real(c_float), value :: cr
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_counterflow_effectiveness_f32
    function c_parallel_flow_effectiveness_f64(ntu, cr, out, detail) bind(c, &
        name="rm_hx_parallel_flow_effectiveness") result(status)
      import
      real(c_double), value :: ntu
      real(c_double), value :: cr
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_parallel_flow_effectiveness_f64
    function c_parallel_flow_effectiveness_f32(ntu, cr, out, detail) bind(c, &
        name="rm_hx_parallel_flow_effectiveness_f32") result(status)
      import
      real(c_float), value :: ntu
      real(c_float), value :: cr
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_parallel_flow_effectiveness_f32
    function c_phase_change_effectiveness_f64(ntu, out, detail) bind(c, &
        name="rm_hx_phase_change_effectiveness") result(status)
      import
      real(c_double), value :: ntu
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_phase_change_effectiveness_f64
    function c_phase_change_effectiveness_f32(ntu, out, detail) bind(c, &
        name="rm_hx_phase_change_effectiveness_f32") result(status)
      import
      real(c_float), value :: ntu
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_phase_change_effectiveness_f32
    function c_counterflow_temperatures_at_f64(t_hot_in, t_cold_in, c_hot, c_cold, ua, z, out, &
        detail) bind(c, name="rm_hx_counterflow_temperatures_at") result(status)
      import
      real(c_double), value :: t_hot_in
      real(c_double), value :: t_cold_in
      real(c_double), value :: c_hot
      real(c_double), value :: c_cold
      real(c_double), value :: ua
      real(c_double), value :: z
      real(c_double), intent(inout) :: out(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_counterflow_temperatures_at_f64
    function c_counterflow_temperatures_at_f32(t_hot_in, t_cold_in, c_hot, c_cold, ua, z, out, &
        detail) bind(c, name="rm_hx_counterflow_temperatures_at_f32") result(status)
      import
      real(c_float), value :: t_hot_in
      real(c_float), value :: t_cold_in
      real(c_float), value :: c_hot
      real(c_float), value :: c_cold
      real(c_float), value :: ua
      real(c_float), value :: z
      real(c_float), intent(inout) :: out(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_counterflow_temperatures_at_f32
    function c_parallel_flow_temperatures_at_f64(t_hot_in, t_cold_in, c_hot, c_cold, ua, z, out, &
        detail) bind(c, name="rm_hx_parallel_flow_temperatures_at") result(status)
      import
      real(c_double), value :: t_hot_in
      real(c_double), value :: t_cold_in
      real(c_double), value :: c_hot
      real(c_double), value :: c_cold
      real(c_double), value :: ua
      real(c_double), value :: z
      real(c_double), intent(inout) :: out(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_parallel_flow_temperatures_at_f64
    function c_parallel_flow_temperatures_at_f32(t_hot_in, t_cold_in, c_hot, c_cold, ua, z, out, &
        detail) bind(c, name="rm_hx_parallel_flow_temperatures_at_f32") result(status)
      import
      real(c_float), value :: t_hot_in
      real(c_float), value :: t_cold_in
      real(c_float), value :: c_hot
      real(c_float), value :: c_cold
      real(c_float), value :: ua
      real(c_float), value :: z
      real(c_float), intent(inout) :: out(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_parallel_flow_temperatures_at_f32
    function c_effectiveness_f64(arrangement, shell_passes, ntu, cr, out, detail) bind(c, &
        name="rm_hx_effectiveness") result(status)
      import
      integer(c_int32_t), value :: arrangement
      integer(c_int32_t), value :: shell_passes
      real(c_double), value :: ntu
      real(c_double), value :: cr
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_effectiveness_f64
    function c_effectiveness_f32(arrangement, shell_passes, ntu, cr, out, detail) bind(c, &
        name="rm_hx_effectiveness_f32") result(status)
      import
      integer(c_int32_t), value :: arrangement
      integer(c_int32_t), value :: shell_passes
      real(c_float), value :: ntu
      real(c_float), value :: cr
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_effectiveness_f32
    function c_rate_f64(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua, out, &
        detail) bind(c, name="rm_hx_rate") result(status)
      import
      integer(c_int32_t), value :: arrangement
      integer(c_int32_t), value :: shell_passes
      real(c_double), value :: t_hot_in
      real(c_double), value :: t_cold_in
      real(c_double), value :: c_hot
      real(c_double), value :: c_cold
      real(c_double), value :: ua
      type(hx_rating), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_rate_f64
    function c_rate_f32(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua, out, &
        detail) bind(c, name="rm_hx_rate_f32") result(status)
      import
      integer(c_int32_t), value :: arrangement
      integer(c_int32_t), value :: shell_passes
      real(c_float), value :: t_hot_in
      real(c_float), value :: t_cold_in
      real(c_float), value :: c_hot
      real(c_float), value :: c_cold
      real(c_float), value :: ua
      type(hx_rating_f32), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_rate_f32
    function c_ntu_f64(arrangement, shell_passes, effectiveness, cr, out, detail) bind(c, &
        name="rm_hx_ntu") result(status)
      import
      integer(c_int32_t), value :: arrangement
      integer(c_int32_t), value :: shell_passes
      real(c_double), value :: effectiveness
      real(c_double), value :: cr
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_ntu_f64
    function c_ntu_f32(arrangement, shell_passes, effectiveness, cr, out, detail) bind(c, &
        name="rm_hx_ntu_f32") result(status)
      import
      integer(c_int32_t), value :: arrangement
      integer(c_int32_t), value :: shell_passes
      real(c_float), value :: effectiveness
      real(c_float), value :: cr
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_ntu_f32
    function c_size_ua_f64(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty, &
        out, detail) bind(c, name="rm_hx_size_ua") result(status)
      import
      integer(c_int32_t), value :: arrangement
      integer(c_int32_t), value :: shell_passes
      real(c_double), value :: t_hot_in
      real(c_double), value :: t_cold_in
      real(c_double), value :: c_hot
      real(c_double), value :: c_cold
      real(c_double), value :: duty
      real(c_double), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_size_ua_f64
    function c_size_ua_f32(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty, &
        out, detail) bind(c, name="rm_hx_size_ua_f32") result(status)
      import
      integer(c_int32_t), value :: arrangement
      integer(c_int32_t), value :: shell_passes
      real(c_float), value :: t_hot_in
      real(c_float), value :: t_cold_in
      real(c_float), value :: c_hot
      real(c_float), value :: c_cold
      real(c_float), value :: duty
      real(c_float), intent(inout) :: out
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: status
    end function c_size_ua_f32
  end interface

contains

  !> True when the call succeeded.
  pure logical function error_ok(self)
    class(hx_error), intent(in) :: self
    error_ok = self%status == 0
  end function error_ok

  !> Version of the C library.
  function hx_version() result(text)
    character(len=:), allocatable :: text
    text = from_c(c_version())
  end function hx_version

  function from_c(pointer) result(text)
    type(c_ptr), intent(in) :: pointer
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    integer :: i
    call c_f_pointer(pointer, chars, [c_strlen(pointer)])
    allocate (character(len=size(chars)) :: text)
    do i = 1, size(chars)
      text(i:i) = chars(i)
    end do
  end function from_c

  pure subroutine copy_text(chars, text)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=*), intent(out) :: text
    integer :: i
    text = ''
    do i = 1, min(size(chars), len(text))
      if (chars(i) == c_null_char) exit
      text(i:i) = chars(i)
    end do
  end subroutine copy_text

  subroutine set_error(status, detail, err)
    integer(c_int32_t), intent(in) :: status
    type(c_error_detail), intent(in) :: detail
    type(hx_error), intent(inout) :: err
    err%status = status
    err%kind = c_kind(status)
    err%kind_name = from_c(c_kind_name(status))
    if (status == 0) return
    call copy_text(detail%field, err%field)
    call copy_text(detail%reason, err%reason)
  end subroutine set_error

  !> Fills `err` from the status and the field and reason texts of a C error detail.
  subroutine hx_error_from_c(status, field, reason, err)
    integer(c_int32_t), intent(in) :: status
    character(kind=c_char), intent(in) :: field(:), reason(:)
    type(hx_error), intent(inout) :: err
    err%status = status
    err%kind = c_kind(status)
    err%kind_name = from_c(c_kind_name(status))
    if (status == 0) return
    call copy_text(field, err%field)
    call copy_text(reason, err%reason)
  end subroutine hx_error_from_c

  !> A negative count becomes 0, which the C library rejects; it must not wrap to a large count.
  pure integer(c_int32_t) function to_count(count)
    integer, intent(in) :: count
    to_count = int(max(count, 0), c_int32_t)
  end function to_count

  subroutine crossflow_cmax_mixed_effectiveness_f64(ntu, cr, value, err)
    real(c_double), intent(in) :: ntu
    real(c_double), intent(in) :: cr
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_cmax_mixed_effectiveness_f64(ntu, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_cmax_mixed_effectiveness_f64

  subroutine crossflow_cmax_mixed_effectiveness_f32(ntu, cr, value, err)
    real(c_float), intent(in) :: ntu
    real(c_float), intent(in) :: cr
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_cmax_mixed_effectiveness_f32(ntu, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_cmax_mixed_effectiveness_f32

  subroutine crossflow_cmin_mixed_effectiveness_f64(ntu, cr, value, err)
    real(c_double), intent(in) :: ntu
    real(c_double), intent(in) :: cr
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_cmin_mixed_effectiveness_f64(ntu, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_cmin_mixed_effectiveness_f64

  subroutine crossflow_cmin_mixed_effectiveness_f32(ntu, cr, value, err)
    real(c_float), intent(in) :: ntu
    real(c_float), intent(in) :: cr
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_cmin_mixed_effectiveness_f32(ntu, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_cmin_mixed_effectiveness_f32

  subroutine crossflow_both_mixed_effectiveness_f64(ntu, cr, value, err)
    real(c_double), intent(in) :: ntu
    real(c_double), intent(in) :: cr
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_both_mixed_effectiveness_f64(ntu, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_both_mixed_effectiveness_f64

  subroutine crossflow_both_mixed_effectiveness_f32(ntu, cr, value, err)
    real(c_float), intent(in) :: ntu
    real(c_float), intent(in) :: cr
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_both_mixed_effectiveness_f32(ntu, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_both_mixed_effectiveness_f32

  subroutine crossflow_cmax_mixed_ntu_f64(effectiveness, cr, value, err)
    real(c_double), intent(in) :: effectiveness
    real(c_double), intent(in) :: cr
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_cmax_mixed_ntu_f64(effectiveness, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_cmax_mixed_ntu_f64

  subroutine crossflow_cmax_mixed_ntu_f32(effectiveness, cr, value, err)
    real(c_float), intent(in) :: effectiveness
    real(c_float), intent(in) :: cr
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_cmax_mixed_ntu_f32(effectiveness, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_cmax_mixed_ntu_f32

  subroutine crossflow_cmin_mixed_ntu_f64(effectiveness, cr, value, err)
    real(c_double), intent(in) :: effectiveness
    real(c_double), intent(in) :: cr
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_cmin_mixed_ntu_f64(effectiveness, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_cmin_mixed_ntu_f64

  subroutine crossflow_cmin_mixed_ntu_f32(effectiveness, cr, value, err)
    real(c_float), intent(in) :: effectiveness
    real(c_float), intent(in) :: cr
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_cmin_mixed_ntu_f32(effectiveness, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_cmin_mixed_ntu_f32

  subroutine crossflow_both_mixed_peak_f64(cr, value, err)
    real(c_double), intent(in) :: cr
    type(hx_peak), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_both_mixed_peak_f64(cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_both_mixed_peak_f64

  subroutine crossflow_both_mixed_peak_f32(cr, value, err)
    real(c_float), intent(in) :: cr
    type(hx_peak_f32), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_both_mixed_peak_f32(cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_both_mixed_peak_f32

  subroutine crossflow_both_mixed_ntu_f64(effectiveness, cr, value, err)
    real(c_double), intent(in) :: effectiveness
    real(c_double), intent(in) :: cr
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_both_mixed_ntu_f64(effectiveness, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_both_mixed_ntu_f64

  subroutine crossflow_both_mixed_ntu_f32(effectiveness, cr, value, err)
    real(c_float), intent(in) :: effectiveness
    real(c_float), intent(in) :: cr
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_both_mixed_ntu_f32(effectiveness, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_both_mixed_ntu_f32

  subroutine crossflow_both_mixed_correction_factor_f64(p, r, value, err)
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: r
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_both_mixed_correction_factor_f64(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_both_mixed_correction_factor_f64

  subroutine crossflow_both_mixed_correction_factor_f32(p, r, value, err)
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: r
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_both_mixed_correction_factor_f32(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_both_mixed_correction_factor_f32

  subroutine shell_f_p_f64(ntu1, r, value, err)
    real(c_double), intent(in) :: ntu1
    real(c_double), intent(in) :: r
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_f_p_f64(ntu1, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_f_p_f64

  subroutine shell_f_p_f32(ntu1, r, value, err)
    real(c_float), intent(in) :: ntu1
    real(c_float), intent(in) :: r
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_f_p_f32(ntu1, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_f_p_f32

  subroutine shell_f_ntu1_f64(p, r, value, err)
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: r
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_f_ntu1_f64(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_f_ntu1_f64

  subroutine shell_f_ntu1_f32(p, r, value, err)
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: r
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_f_ntu1_f32(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_f_ntu1_f32

  subroutine shell_f_correction_factor_f64(p, r, value, err)
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: r
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_f_correction_factor_f64(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_f_correction_factor_f64

  subroutine shell_f_correction_factor_f32(p, r, value, err)
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: r
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_f_correction_factor_f32(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_f_correction_factor_f32

  subroutine shell_j_p_f64(ntu1, r, value, err)
    real(c_double), intent(in) :: ntu1
    real(c_double), intent(in) :: r
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_j_p_f64(ntu1, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_j_p_f64

  subroutine shell_j_p_f32(ntu1, r, value, err)
    real(c_float), intent(in) :: ntu1
    real(c_float), intent(in) :: r
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_j_p_f32(ntu1, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_j_p_f32

  subroutine shell_j_ntu1_f64(p, r, value, err)
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: r
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_j_ntu1_f64(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_j_ntu1_f64

  subroutine shell_j_ntu1_f32(p, r, value, err)
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: r
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_j_ntu1_f32(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_j_ntu1_f32

  subroutine shell_j_correction_factor_f64(p, r, value, err)
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: r
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_j_correction_factor_f64(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_j_correction_factor_f64

  subroutine shell_j_correction_factor_f32(p, r, value, err)
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: r
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_j_correction_factor_f32(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_j_correction_factor_f32

  subroutine shell_x_p_f64(ntu1, r, value, err)
    real(c_double), intent(in) :: ntu1
    real(c_double), intent(in) :: r
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_x_p_f64(ntu1, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_x_p_f64

  subroutine shell_x_p_f32(ntu1, r, value, err)
    real(c_float), intent(in) :: ntu1
    real(c_float), intent(in) :: r
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_x_p_f32(ntu1, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_x_p_f32

  subroutine shell_x_ntu1_f64(p, r, value, err)
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: r
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_x_ntu1_f64(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_x_ntu1_f64

  subroutine shell_x_ntu1_f32(p, r, value, err)
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: r
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_x_ntu1_f32(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_x_ntu1_f32

  subroutine shell_x_correction_factor_f64(p, r, value, err)
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: r
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_x_correction_factor_f64(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_x_correction_factor_f64

  subroutine shell_x_correction_factor_f32(p, r, value, err)
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: r
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_x_correction_factor_f32(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_x_correction_factor_f32

  subroutine shell_j2_p_f64(ntu1, r, value, err)
    real(c_double), intent(in) :: ntu1
    real(c_double), intent(in) :: r
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_j2_p_f64(ntu1, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_j2_p_f64

  subroutine shell_j2_p_f32(ntu1, r, value, err)
    real(c_float), intent(in) :: ntu1
    real(c_float), intent(in) :: r
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_j2_p_f32(ntu1, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_j2_p_f32

  subroutine shell_j2_ntu1_f64(p, r, value, err)
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: r
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_j2_ntu1_f64(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_j2_ntu1_f64

  subroutine shell_j2_ntu1_f32(p, r, value, err)
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: r
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_j2_ntu1_f32(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_j2_ntu1_f32

  subroutine shell_j2_correction_factor_f64(p, r, value, err)
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: r
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_j2_correction_factor_f64(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_j2_correction_factor_f64

  subroutine shell_j2_correction_factor_f32(p, r, value, err)
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: r
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_j2_correction_factor_f32(p, r, value, detail)
    call set_error(status, detail, err)
  end subroutine shell_j2_correction_factor_f32

  subroutine crossflow_unmixed_effectiveness_f64(ntu, cr, value, err)
    real(c_double), intent(in) :: ntu
    real(c_double), intent(in) :: cr
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_unmixed_effectiveness_f64(ntu, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_unmixed_effectiveness_f64

  subroutine crossflow_unmixed_effectiveness_f32(ntu, cr, value, err)
    real(c_float), intent(in) :: ntu
    real(c_float), intent(in) :: cr
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_unmixed_effectiveness_f32(ntu, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_unmixed_effectiveness_f32

  subroutine crossflow_unmixed_effectiveness_approx_f64(ntu, cr, value, err)
    real(c_double), intent(in) :: ntu
    real(c_double), intent(in) :: cr
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_unmixed_effectiveness_approx_f64(ntu, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_unmixed_effectiveness_approx_f64

  subroutine crossflow_unmixed_effectiveness_approx_f32(ntu, cr, value, err)
    real(c_float), intent(in) :: ntu
    real(c_float), intent(in) :: cr
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_unmixed_effectiveness_approx_f32(ntu, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_unmixed_effectiveness_approx_f32

  subroutine crossflow_unmixed_ntu_f64(effectiveness, cr, value, err)
    real(c_double), intent(in) :: effectiveness
    real(c_double), intent(in) :: cr
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_unmixed_ntu_f64(effectiveness, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_unmixed_ntu_f64

  subroutine crossflow_unmixed_ntu_f32(effectiveness, cr, value, err)
    real(c_float), intent(in) :: effectiveness
    real(c_float), intent(in) :: cr
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_crossflow_unmixed_ntu_f32(effectiveness, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine crossflow_unmixed_ntu_f32

  subroutine counterflow_ntu_f64(effectiveness, cr, value, err)
    real(c_double), intent(in) :: effectiveness
    real(c_double), intent(in) :: cr
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_counterflow_ntu_f64(effectiveness, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine counterflow_ntu_f64

  subroutine counterflow_ntu_f32(effectiveness, cr, value, err)
    real(c_float), intent(in) :: effectiveness
    real(c_float), intent(in) :: cr
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_counterflow_ntu_f32(effectiveness, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine counterflow_ntu_f32

  subroutine parallel_flow_ntu_f64(effectiveness, cr, value, err)
    real(c_double), intent(in) :: effectiveness
    real(c_double), intent(in) :: cr
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_parallel_flow_ntu_f64(effectiveness, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine parallel_flow_ntu_f64

  subroutine parallel_flow_ntu_f32(effectiveness, cr, value, err)
    real(c_float), intent(in) :: effectiveness
    real(c_float), intent(in) :: cr
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_parallel_flow_ntu_f32(effectiveness, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine parallel_flow_ntu_f32

  subroutine phase_change_ntu_f64(effectiveness, value, err)
    real(c_double), intent(in) :: effectiveness
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_phase_change_ntu_f64(effectiveness, value, detail)
    call set_error(status, detail, err)
  end subroutine phase_change_ntu_f64

  subroutine phase_change_ntu_f32(effectiveness, value, err)
    real(c_float), intent(in) :: effectiveness
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_phase_change_ntu_f32(effectiveness, value, detail)
    call set_error(status, detail, err)
  end subroutine phase_change_ntu_f32

  subroutine shell_tube_correction_factor_f64(p, r, shell_passes, value, err)
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: r
    integer, intent(in) :: shell_passes
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_tube_correction_factor_f64(p, r, to_count(shell_passes), value, detail)
    call set_error(status, detail, err)
  end subroutine shell_tube_correction_factor_f64

  subroutine shell_tube_correction_factor_f32(p, r, shell_passes, value, err)
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: r
    integer, intent(in) :: shell_passes
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_tube_correction_factor_f32(p, r, to_count(shell_passes), value, detail)
    call set_error(status, detail, err)
  end subroutine shell_tube_correction_factor_f32

  subroutine shell_tube_max_p_f64(r, shell_passes, value, err)
    real(c_double), intent(in) :: r
    integer, intent(in) :: shell_passes
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_tube_max_p_f64(r, to_count(shell_passes), value, detail)
    call set_error(status, detail, err)
  end subroutine shell_tube_max_p_f64

  subroutine shell_tube_max_p_f32(r, shell_passes, value, err)
    real(c_float), intent(in) :: r
    integer, intent(in) :: shell_passes
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_tube_max_p_f32(r, to_count(shell_passes), value, detail)
    call set_error(status, detail, err)
  end subroutine shell_tube_max_p_f32

  subroutine correction_factor_f64(arrangement, shell_passes, p, r, value, err)
    integer, intent(in) :: arrangement
    integer, intent(in) :: shell_passes
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: r
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_correction_factor_f64(int(arrangement, c_int32_t), to_count(shell_passes), p, r, &
        value, detail)
    call set_error(status, detail, err)
  end subroutine correction_factor_f64

  subroutine correction_factor_f32(arrangement, shell_passes, p, r, value, err)
    integer, intent(in) :: arrangement
    integer, intent(in) :: shell_passes
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: r
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_correction_factor_f32(int(arrangement, c_int32_t), to_count(shell_passes), p, r, &
        value, detail)
    call set_error(status, detail, err)
  end subroutine correction_factor_f32

  subroutine log_mean_temperature_difference_f64(dt_a, dt_b, value, err)
    real(c_double), intent(in) :: dt_a
    real(c_double), intent(in) :: dt_b
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_log_mean_temperature_difference_f64(dt_a, dt_b, value, detail)
    call set_error(status, detail, err)
  end subroutine log_mean_temperature_difference_f64

  subroutine log_mean_temperature_difference_f32(dt_a, dt_b, value, err)
    real(c_float), intent(in) :: dt_a
    real(c_float), intent(in) :: dt_b
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_log_mean_temperature_difference_f32(dt_a, dt_b, value, detail)
    call set_error(status, detail, err)
  end subroutine log_mean_temperature_difference_f32

  subroutine counterflow_lmtd_f64(t_hot_in, t_hot_out, t_cold_in, t_cold_out, value, err)
    real(c_double), intent(in) :: t_hot_in
    real(c_double), intent(in) :: t_hot_out
    real(c_double), intent(in) :: t_cold_in
    real(c_double), intent(in) :: t_cold_out
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_counterflow_lmtd_f64(t_hot_in, t_hot_out, t_cold_in, t_cold_out, value, detail)
    call set_error(status, detail, err)
  end subroutine counterflow_lmtd_f64

  subroutine counterflow_lmtd_f32(t_hot_in, t_hot_out, t_cold_in, t_cold_out, value, err)
    real(c_float), intent(in) :: t_hot_in
    real(c_float), intent(in) :: t_hot_out
    real(c_float), intent(in) :: t_cold_in
    real(c_float), intent(in) :: t_cold_out
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_counterflow_lmtd_f32(t_hot_in, t_hot_out, t_cold_in, t_cold_out, value, detail)
    call set_error(status, detail, err)
  end subroutine counterflow_lmtd_f32

  subroutine parallel_flow_lmtd_f64(t_hot_in, t_hot_out, t_cold_in, t_cold_out, value, err)
    real(c_double), intent(in) :: t_hot_in
    real(c_double), intent(in) :: t_hot_out
    real(c_double), intent(in) :: t_cold_in
    real(c_double), intent(in) :: t_cold_out
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_parallel_flow_lmtd_f64(t_hot_in, t_hot_out, t_cold_in, t_cold_out, value, detail)
    call set_error(status, detail, err)
  end subroutine parallel_flow_lmtd_f64

  subroutine parallel_flow_lmtd_f32(t_hot_in, t_hot_out, t_cold_in, t_cold_out, value, err)
    real(c_float), intent(in) :: t_hot_in
    real(c_float), intent(in) :: t_hot_out
    real(c_float), intent(in) :: t_cold_in
    real(c_float), intent(in) :: t_cold_out
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_parallel_flow_lmtd_f32(t_hot_in, t_hot_out, t_cold_in, t_cold_out, value, detail)
    call set_error(status, detail, err)
  end subroutine parallel_flow_lmtd_f32

  subroutine p_and_r_f64(t_in, t_out, t_other_in, t_other_out, value, err)
    real(c_double), intent(in) :: t_in
    real(c_double), intent(in) :: t_out
    real(c_double), intent(in) :: t_other_in
    real(c_double), intent(in) :: t_other_out
    real(c_double), intent(inout) :: value(2)
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_p_and_r_f64(t_in, t_out, t_other_in, t_other_out, value, detail)
    call set_error(status, detail, err)
  end subroutine p_and_r_f64

  subroutine p_and_r_f32(t_in, t_out, t_other_in, t_other_out, value, err)
    real(c_float), intent(in) :: t_in
    real(c_float), intent(in) :: t_out
    real(c_float), intent(in) :: t_other_in
    real(c_float), intent(in) :: t_other_out
    real(c_float), intent(inout) :: value(2)
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_p_and_r_f32(t_in, t_out, t_other_in, t_other_out, value, detail)
    call set_error(status, detail, err)
  end subroutine p_and_r_f32

  subroutine mean_temperature_difference_f64(arrangement, shell_passes, t_hot_in, t_hot_out, &
        t_cold_in, t_cold_out, value, err)
    integer, intent(in) :: arrangement
    integer, intent(in) :: shell_passes
    real(c_double), intent(in) :: t_hot_in
    real(c_double), intent(in) :: t_hot_out
    real(c_double), intent(in) :: t_cold_in
    real(c_double), intent(in) :: t_cold_out
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_mean_temperature_difference_f64(int(arrangement, c_int32_t), to_count(shell_passes), &
        t_hot_in, t_hot_out, t_cold_in, t_cold_out, value, detail)
    call set_error(status, detail, err)
  end subroutine mean_temperature_difference_f64

  subroutine mean_temperature_difference_f32(arrangement, shell_passes, t_hot_in, t_hot_out, &
        t_cold_in, t_cold_out, value, err)
    integer, intent(in) :: arrangement
    integer, intent(in) :: shell_passes
    real(c_float), intent(in) :: t_hot_in
    real(c_float), intent(in) :: t_hot_out
    real(c_float), intent(in) :: t_cold_in
    real(c_float), intent(in) :: t_cold_out
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_mean_temperature_difference_f32(int(arrangement, c_int32_t), to_count(shell_passes), &
        t_hot_in, t_hot_out, t_cold_in, t_cold_out, value, detail)
    call set_error(status, detail, err)
  end subroutine mean_temperature_difference_f32

  subroutine ua_from_temperatures_f64(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, &
        t_cold_out, duty, value, err)
    integer, intent(in) :: arrangement
    integer, intent(in) :: shell_passes
    real(c_double), intent(in) :: t_hot_in
    real(c_double), intent(in) :: t_hot_out
    real(c_double), intent(in) :: t_cold_in
    real(c_double), intent(in) :: t_cold_out
    real(c_double), intent(in) :: duty
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_ua_from_temperatures_f64(int(arrangement, c_int32_t), to_count(shell_passes), &
        t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty, value, detail)
    call set_error(status, detail, err)
  end subroutine ua_from_temperatures_f64

  subroutine ua_from_temperatures_f32(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, &
        t_cold_out, duty, value, err)
    integer, intent(in) :: arrangement
    integer, intent(in) :: shell_passes
    real(c_float), intent(in) :: t_hot_in
    real(c_float), intent(in) :: t_hot_out
    real(c_float), intent(in) :: t_cold_in
    real(c_float), intent(in) :: t_cold_out
    real(c_float), intent(in) :: duty
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_ua_from_temperatures_f32(int(arrangement, c_int32_t), to_count(shell_passes), &
        t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty, value, detail)
    call set_error(status, detail, err)
  end subroutine ua_from_temperatures_f32

  subroutine shell_tube_effectiveness_f64(ntu, cr, shell_passes, value, err)
    real(c_double), intent(in) :: ntu
    real(c_double), intent(in) :: cr
    integer, intent(in) :: shell_passes
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_tube_effectiveness_f64(ntu, cr, to_count(shell_passes), value, detail)
    call set_error(status, detail, err)
  end subroutine shell_tube_effectiveness_f64

  subroutine shell_tube_effectiveness_f32(ntu, cr, shell_passes, value, err)
    real(c_float), intent(in) :: ntu
    real(c_float), intent(in) :: cr
    integer, intent(in) :: shell_passes
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_tube_effectiveness_f32(ntu, cr, to_count(shell_passes), value, detail)
    call set_error(status, detail, err)
  end subroutine shell_tube_effectiveness_f32

  subroutine shell_tube_ntu_f64(effectiveness, cr, shell_passes, value, err)
    real(c_double), intent(in) :: effectiveness
    real(c_double), intent(in) :: cr
    integer, intent(in) :: shell_passes
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_tube_ntu_f64(effectiveness, cr, to_count(shell_passes), value, detail)
    call set_error(status, detail, err)
  end subroutine shell_tube_ntu_f64

  subroutine shell_tube_ntu_f32(effectiveness, cr, shell_passes, value, err)
    real(c_float), intent(in) :: effectiveness
    real(c_float), intent(in) :: cr
    integer, intent(in) :: shell_passes
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_shell_tube_ntu_f32(effectiveness, cr, to_count(shell_passes), value, detail)
    call set_error(status, detail, err)
  end subroutine shell_tube_ntu_f32

  subroutine series_counterflow_effectiveness_f64(unit_effectiveness, cr, units, value, err)
    real(c_double), intent(in) :: unit_effectiveness
    real(c_double), intent(in) :: cr
    integer, intent(in) :: units
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_series_counterflow_effectiveness_f64(unit_effectiveness, cr, to_count(units), value, &
        detail)
    call set_error(status, detail, err)
  end subroutine series_counterflow_effectiveness_f64

  subroutine series_counterflow_effectiveness_f32(unit_effectiveness, cr, units, value, err)
    real(c_float), intent(in) :: unit_effectiveness
    real(c_float), intent(in) :: cr
    integer, intent(in) :: units
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_series_counterflow_effectiveness_f32(unit_effectiveness, cr, to_count(units), value, &
        detail)
    call set_error(status, detail, err)
  end subroutine series_counterflow_effectiveness_f32

  subroutine series_counterflow_unit_effectiveness_f64(effectiveness, cr, units, value, err)
    real(c_double), intent(in) :: effectiveness
    real(c_double), intent(in) :: cr
    integer, intent(in) :: units
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_series_counterflow_unit_effectiveness_f64(effectiveness, cr, to_count(units), value, &
        detail)
    call set_error(status, detail, err)
  end subroutine series_counterflow_unit_effectiveness_f64

  subroutine series_counterflow_unit_effectiveness_f32(effectiveness, cr, units, value, err)
    real(c_float), intent(in) :: effectiveness
    real(c_float), intent(in) :: cr
    integer, intent(in) :: units
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_series_counterflow_unit_effectiveness_f32(effectiveness, cr, to_count(units), value, &
        detail)
    call set_error(status, detail, err)
  end subroutine series_counterflow_unit_effectiveness_f32

  subroutine series_parallel_effectiveness_f64(unit_effectiveness, cr, units, value, err)
    real(c_double), intent(in) :: unit_effectiveness
    real(c_double), intent(in) :: cr
    integer, intent(in) :: units
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_series_parallel_effectiveness_f64(unit_effectiveness, cr, to_count(units), value, &
        detail)
    call set_error(status, detail, err)
  end subroutine series_parallel_effectiveness_f64

  subroutine series_parallel_effectiveness_f32(unit_effectiveness, cr, units, value, err)
    real(c_float), intent(in) :: unit_effectiveness
    real(c_float), intent(in) :: cr
    integer, intent(in) :: units
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_series_parallel_effectiveness_f32(unit_effectiveness, cr, to_count(units), value, &
        detail)
    call set_error(status, detail, err)
  end subroutine series_parallel_effectiveness_f32

  subroutine series_parallel_unit_effectiveness_f64(effectiveness, cr, units, value, err)
    real(c_double), intent(in) :: effectiveness
    real(c_double), intent(in) :: cr
    integer, intent(in) :: units
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_series_parallel_unit_effectiveness_f64(effectiveness, cr, to_count(units), value, &
        detail)
    call set_error(status, detail, err)
  end subroutine series_parallel_unit_effectiveness_f64

  subroutine series_parallel_unit_effectiveness_f32(effectiveness, cr, units, value, err)
    real(c_float), intent(in) :: effectiveness
    real(c_float), intent(in) :: cr
    integer, intent(in) :: units
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_series_parallel_unit_effectiveness_f32(effectiveness, cr, to_count(units), value, &
        detail)
    call set_error(status, detail, err)
  end subroutine series_parallel_unit_effectiveness_f32

  subroutine counterflow_effectiveness_f64(ntu, cr, value, err)
    real(c_double), intent(in) :: ntu
    real(c_double), intent(in) :: cr
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_counterflow_effectiveness_f64(ntu, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine counterflow_effectiveness_f64

  subroutine counterflow_effectiveness_f32(ntu, cr, value, err)
    real(c_float), intent(in) :: ntu
    real(c_float), intent(in) :: cr
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_counterflow_effectiveness_f32(ntu, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine counterflow_effectiveness_f32

  subroutine parallel_flow_effectiveness_f64(ntu, cr, value, err)
    real(c_double), intent(in) :: ntu
    real(c_double), intent(in) :: cr
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_parallel_flow_effectiveness_f64(ntu, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine parallel_flow_effectiveness_f64

  subroutine parallel_flow_effectiveness_f32(ntu, cr, value, err)
    real(c_float), intent(in) :: ntu
    real(c_float), intent(in) :: cr
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_parallel_flow_effectiveness_f32(ntu, cr, value, detail)
    call set_error(status, detail, err)
  end subroutine parallel_flow_effectiveness_f32

  subroutine phase_change_effectiveness_f64(ntu, value, err)
    real(c_double), intent(in) :: ntu
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_phase_change_effectiveness_f64(ntu, value, detail)
    call set_error(status, detail, err)
  end subroutine phase_change_effectiveness_f64

  subroutine phase_change_effectiveness_f32(ntu, value, err)
    real(c_float), intent(in) :: ntu
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_phase_change_effectiveness_f32(ntu, value, detail)
    call set_error(status, detail, err)
  end subroutine phase_change_effectiveness_f32

  subroutine counterflow_temperatures_at_f64(t_hot_in, t_cold_in, c_hot, c_cold, ua, z, value, err)
    real(c_double), intent(in) :: t_hot_in
    real(c_double), intent(in) :: t_cold_in
    real(c_double), intent(in) :: c_hot
    real(c_double), intent(in) :: c_cold
    real(c_double), intent(in) :: ua
    real(c_double), intent(in) :: z
    real(c_double), intent(inout) :: value(2)
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_counterflow_temperatures_at_f64(t_hot_in, t_cold_in, c_hot, c_cold, ua, z, value, &
        detail)
    call set_error(status, detail, err)
  end subroutine counterflow_temperatures_at_f64

  subroutine counterflow_temperatures_at_f32(t_hot_in, t_cold_in, c_hot, c_cold, ua, z, value, err)
    real(c_float), intent(in) :: t_hot_in
    real(c_float), intent(in) :: t_cold_in
    real(c_float), intent(in) :: c_hot
    real(c_float), intent(in) :: c_cold
    real(c_float), intent(in) :: ua
    real(c_float), intent(in) :: z
    real(c_float), intent(inout) :: value(2)
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_counterflow_temperatures_at_f32(t_hot_in, t_cold_in, c_hot, c_cold, ua, z, value, &
        detail)
    call set_error(status, detail, err)
  end subroutine counterflow_temperatures_at_f32

  subroutine parallel_flow_temperatures_at_f64(t_hot_in, t_cold_in, c_hot, c_cold, ua, z, value, &
        err)
    real(c_double), intent(in) :: t_hot_in
    real(c_double), intent(in) :: t_cold_in
    real(c_double), intent(in) :: c_hot
    real(c_double), intent(in) :: c_cold
    real(c_double), intent(in) :: ua
    real(c_double), intent(in) :: z
    real(c_double), intent(inout) :: value(2)
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_parallel_flow_temperatures_at_f64(t_hot_in, t_cold_in, c_hot, c_cold, ua, z, value, &
        detail)
    call set_error(status, detail, err)
  end subroutine parallel_flow_temperatures_at_f64

  subroutine parallel_flow_temperatures_at_f32(t_hot_in, t_cold_in, c_hot, c_cold, ua, z, value, &
        err)
    real(c_float), intent(in) :: t_hot_in
    real(c_float), intent(in) :: t_cold_in
    real(c_float), intent(in) :: c_hot
    real(c_float), intent(in) :: c_cold
    real(c_float), intent(in) :: ua
    real(c_float), intent(in) :: z
    real(c_float), intent(inout) :: value(2)
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_parallel_flow_temperatures_at_f32(t_hot_in, t_cold_in, c_hot, c_cold, ua, z, value, &
        detail)
    call set_error(status, detail, err)
  end subroutine parallel_flow_temperatures_at_f32

  subroutine effectiveness_f64(arrangement, shell_passes, ntu, cr, value, err)
    integer, intent(in) :: arrangement
    integer, intent(in) :: shell_passes
    real(c_double), intent(in) :: ntu
    real(c_double), intent(in) :: cr
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_effectiveness_f64(int(arrangement, c_int32_t), to_count(shell_passes), ntu, cr, &
        value, detail)
    call set_error(status, detail, err)
  end subroutine effectiveness_f64

  subroutine effectiveness_f32(arrangement, shell_passes, ntu, cr, value, err)
    integer, intent(in) :: arrangement
    integer, intent(in) :: shell_passes
    real(c_float), intent(in) :: ntu
    real(c_float), intent(in) :: cr
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_effectiveness_f32(int(arrangement, c_int32_t), to_count(shell_passes), ntu, cr, &
        value, detail)
    call set_error(status, detail, err)
  end subroutine effectiveness_f32

  subroutine rate_f64(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua, value, err)
    integer, intent(in) :: arrangement
    integer, intent(in) :: shell_passes
    real(c_double), intent(in) :: t_hot_in
    real(c_double), intent(in) :: t_cold_in
    real(c_double), intent(in) :: c_hot
    real(c_double), intent(in) :: c_cold
    real(c_double), intent(in) :: ua
    type(hx_rating), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_rate_f64(int(arrangement, c_int32_t), to_count(shell_passes), t_hot_in, t_cold_in, &
        c_hot, c_cold, ua, value, detail)
    call set_error(status, detail, err)
  end subroutine rate_f64

  subroutine rate_f32(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua, value, err)
    integer, intent(in) :: arrangement
    integer, intent(in) :: shell_passes
    real(c_float), intent(in) :: t_hot_in
    real(c_float), intent(in) :: t_cold_in
    real(c_float), intent(in) :: c_hot
    real(c_float), intent(in) :: c_cold
    real(c_float), intent(in) :: ua
    type(hx_rating_f32), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_rate_f32(int(arrangement, c_int32_t), to_count(shell_passes), t_hot_in, t_cold_in, &
        c_hot, c_cold, ua, value, detail)
    call set_error(status, detail, err)
  end subroutine rate_f32

  subroutine ntu_f64(arrangement, shell_passes, effectiveness, cr, value, err)
    integer, intent(in) :: arrangement
    integer, intent(in) :: shell_passes
    real(c_double), intent(in) :: effectiveness
    real(c_double), intent(in) :: cr
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_ntu_f64(int(arrangement, c_int32_t), to_count(shell_passes), effectiveness, cr, &
        value, detail)
    call set_error(status, detail, err)
  end subroutine ntu_f64

  subroutine ntu_f32(arrangement, shell_passes, effectiveness, cr, value, err)
    integer, intent(in) :: arrangement
    integer, intent(in) :: shell_passes
    real(c_float), intent(in) :: effectiveness
    real(c_float), intent(in) :: cr
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_ntu_f32(int(arrangement, c_int32_t), to_count(shell_passes), effectiveness, cr, &
        value, detail)
    call set_error(status, detail, err)
  end subroutine ntu_f32

  subroutine size_ua_f64(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty, &
        value, err)
    integer, intent(in) :: arrangement
    integer, intent(in) :: shell_passes
    real(c_double), intent(in) :: t_hot_in
    real(c_double), intent(in) :: t_cold_in
    real(c_double), intent(in) :: c_hot
    real(c_double), intent(in) :: c_cold
    real(c_double), intent(in) :: duty
    real(c_double), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_size_ua_f64(int(arrangement, c_int32_t), to_count(shell_passes), t_hot_in, &
        t_cold_in, c_hot, c_cold, duty, value, detail)
    call set_error(status, detail, err)
  end subroutine size_ua_f64

  subroutine size_ua_f32(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty, &
        value, err)
    integer, intent(in) :: arrangement
    integer, intent(in) :: shell_passes
    real(c_float), intent(in) :: t_hot_in
    real(c_float), intent(in) :: t_cold_in
    real(c_float), intent(in) :: c_hot
    real(c_float), intent(in) :: c_cold
    real(c_float), intent(in) :: duty
    real(c_float), intent(inout) :: value
    type(hx_error), intent(out) :: err
    type(c_error_detail) :: detail
    integer(c_int32_t) :: status
    status = c_size_ua_f32(int(arrangement, c_int32_t), to_count(shell_passes), t_hot_in, &
        t_cold_in, c_hot, c_cold, duty, value, detail)
    call set_error(status, detail, err)
  end subroutine size_ua_f32

end module ricemath_hx
