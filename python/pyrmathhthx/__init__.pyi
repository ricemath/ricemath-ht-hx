# Copyright (c) 2026 Kevin J. Rice
import enum
from dataclasses import dataclass
from typing import Protocol, overload

__version__: str

class LibraryNotFoundError(OSError): ...

class HtHxError(Exception):
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None

class InvalidInputError(HtHxError, ValueError): ...
class NoValueError(HtHxError, ArithmeticError): ...
class NoConvergenceError(HtHxError, ArithmeticError): ...
class NullPointerError(HtHxError): ...
class PanicError(HtHxError): ...
class UnknownError(HtHxError): ...
class NearLimitWarning(UserWarning): ...

class UncertainNumber(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

@dataclass(frozen=True)
class RatingU:
    duty: UncertainNumber | None
    t_hot_out: UncertainNumber | None
    t_cold_out: UncertainNumber | None
    unavailable: dict[str, str]

class TupleU(tuple[UncertainNumber | None, ...]):
    unavailable: dict[str, str]

class Arrangement(enum.IntEnum):
    COUNTERFLOW = 0
    PARALLEL_FLOW = 1
    SHELL_TUBE = 2
    CROSSFLOW_UNMIXED = 3
    CROSSFLOW_CMAX_MIXED = 4
    CROSSFLOW_CMIN_MIXED = 5
    CROSSFLOW_BOTH_MIXED = 6

@dataclass(frozen=True)
class Rating:
    duty: float
    t_hot_out: float
    t_cold_out: float

@overload
def crossflow_cmax_mixed_effectiveness(ntu: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_cmax_mixed_effectiveness(
    ntu: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def crossflow_cmax_mixed_effectiveness_f32(ntu: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_cmax_mixed_effectiveness_f32(
    ntu: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def crossflow_cmin_mixed_effectiveness(ntu: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_cmin_mixed_effectiveness(
    ntu: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def crossflow_cmin_mixed_effectiveness_f32(ntu: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_cmin_mixed_effectiveness_f32(
    ntu: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def crossflow_both_mixed_effectiveness(ntu: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_both_mixed_effectiveness(
    ntu: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def crossflow_both_mixed_effectiveness_f32(ntu: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_both_mixed_effectiveness_f32(
    ntu: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def crossflow_cmax_mixed_ntu(effectiveness: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_cmax_mixed_ntu(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def crossflow_cmax_mixed_ntu_f32(effectiveness: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_cmax_mixed_ntu_f32(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def crossflow_cmin_mixed_ntu(effectiveness: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_cmin_mixed_ntu(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def crossflow_cmin_mixed_ntu_f32(effectiveness: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_cmin_mixed_ntu_f32(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def crossflow_unmixed_effectiveness(ntu: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_unmixed_effectiveness(
    ntu: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def crossflow_unmixed_effectiveness_f32(ntu: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_unmixed_effectiveness_f32(
    ntu: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def crossflow_unmixed_ntu(effectiveness: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_unmixed_ntu(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def crossflow_unmixed_ntu_f32(effectiveness: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_unmixed_ntu_f32(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def counterflow_ntu(effectiveness: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def counterflow_ntu(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def counterflow_ntu_f32(effectiveness: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def counterflow_ntu_f32(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def parallel_flow_ntu(effectiveness: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def parallel_flow_ntu(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def parallel_flow_ntu_f32(effectiveness: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def parallel_flow_ntu_f32(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def phase_change_ntu(effectiveness: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def phase_change_ntu(effectiveness: float | UncertainNumber) -> UncertainNumber: ...
@overload
def phase_change_ntu_f32(effectiveness: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def phase_change_ntu_f32(effectiveness: float | UncertainNumber) -> UncertainNumber: ...
@overload
def shell_tube_correction_factor(p: float, r: float, shell_passes: int) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shell_tube_correction_factor(
    p: float | UncertainNumber, r: float | UncertainNumber, shell_passes: int
) -> UncertainNumber: ...
@overload
def shell_tube_correction_factor_f32(p: float, r: float, shell_passes: int) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shell_tube_correction_factor_f32(
    p: float | UncertainNumber, r: float | UncertainNumber, shell_passes: int
) -> UncertainNumber: ...
@overload
def shell_tube_max_p(r: float, shell_passes: int) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shell_tube_max_p(r: float | UncertainNumber, shell_passes: int) -> UncertainNumber: ...
@overload
def shell_tube_max_p_f32(r: float, shell_passes: int) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shell_tube_max_p_f32(r: float | UncertainNumber, shell_passes: int) -> UncertainNumber: ...
@overload
def log_mean_temperature_difference(dt_a: float, dt_b: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def log_mean_temperature_difference(
    dt_a: float | UncertainNumber, dt_b: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def log_mean_temperature_difference_f32(dt_a: float, dt_b: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def log_mean_temperature_difference_f32(
    dt_a: float | UncertainNumber, dt_b: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def counterflow_lmtd(  # pyright: ignore[reportOverlappingOverload]
    t_hot_in: float, t_hot_out: float, t_cold_in: float, t_cold_out: float
) -> float: ...
@overload
def counterflow_lmtd(
    t_hot_in: float | UncertainNumber,
    t_hot_out: float | UncertainNumber,
    t_cold_in: float | UncertainNumber,
    t_cold_out: float | UncertainNumber,
) -> UncertainNumber: ...
@overload
def counterflow_lmtd_f32(  # pyright: ignore[reportOverlappingOverload]
    t_hot_in: float, t_hot_out: float, t_cold_in: float, t_cold_out: float
) -> float: ...
@overload
def counterflow_lmtd_f32(
    t_hot_in: float | UncertainNumber,
    t_hot_out: float | UncertainNumber,
    t_cold_in: float | UncertainNumber,
    t_cold_out: float | UncertainNumber,
) -> UncertainNumber: ...
@overload
def parallel_flow_lmtd(  # pyright: ignore[reportOverlappingOverload]
    t_hot_in: float, t_hot_out: float, t_cold_in: float, t_cold_out: float
) -> float: ...
@overload
def parallel_flow_lmtd(
    t_hot_in: float | UncertainNumber,
    t_hot_out: float | UncertainNumber,
    t_cold_in: float | UncertainNumber,
    t_cold_out: float | UncertainNumber,
) -> UncertainNumber: ...
@overload
def parallel_flow_lmtd_f32(  # pyright: ignore[reportOverlappingOverload]
    t_hot_in: float, t_hot_out: float, t_cold_in: float, t_cold_out: float
) -> float: ...
@overload
def parallel_flow_lmtd_f32(
    t_hot_in: float | UncertainNumber,
    t_hot_out: float | UncertainNumber,
    t_cold_in: float | UncertainNumber,
    t_cold_out: float | UncertainNumber,
) -> UncertainNumber: ...
@overload
def p_and_r(  # pyright: ignore[reportOverlappingOverload]
    t_in: float, t_out: float, t_other_in: float, t_other_out: float
) -> tuple[float, float]: ...
@overload
def p_and_r(
    t_in: float | UncertainNumber,
    t_out: float | UncertainNumber,
    t_other_in: float | UncertainNumber,
    t_other_out: float | UncertainNumber,
) -> TupleU: ...
@overload
def p_and_r_f32(  # pyright: ignore[reportOverlappingOverload]
    t_in: float, t_out: float, t_other_in: float, t_other_out: float
) -> tuple[float, float]: ...
@overload
def p_and_r_f32(
    t_in: float | UncertainNumber,
    t_out: float | UncertainNumber,
    t_other_in: float | UncertainNumber,
    t_other_out: float | UncertainNumber,
) -> TupleU: ...
@overload
def mean_temperature_difference(  # pyright: ignore[reportOverlappingOverload]
    a: Arrangement,
    t_hot_in: float,
    t_hot_out: float,
    t_cold_in: float,
    t_cold_out: float,
    shell_passes: int = 1,
) -> float: ...
@overload
def mean_temperature_difference(
    a: Arrangement,
    t_hot_in: float | UncertainNumber,
    t_hot_out: float | UncertainNumber,
    t_cold_in: float | UncertainNumber,
    t_cold_out: float | UncertainNumber,
    shell_passes: int = 1,
) -> UncertainNumber: ...
@overload
def mean_temperature_difference_f32(  # pyright: ignore[reportOverlappingOverload]
    a: Arrangement,
    t_hot_in: float,
    t_hot_out: float,
    t_cold_in: float,
    t_cold_out: float,
    shell_passes: int = 1,
) -> float: ...
@overload
def mean_temperature_difference_f32(
    a: Arrangement,
    t_hot_in: float | UncertainNumber,
    t_hot_out: float | UncertainNumber,
    t_cold_in: float | UncertainNumber,
    t_cold_out: float | UncertainNumber,
    shell_passes: int = 1,
) -> UncertainNumber: ...
@overload
def ua_from_temperatures(  # pyright: ignore[reportOverlappingOverload]
    a: Arrangement,
    t_hot_in: float,
    t_hot_out: float,
    t_cold_in: float,
    t_cold_out: float,
    duty: float,
    shell_passes: int = 1,
) -> float: ...
@overload
def ua_from_temperatures(
    a: Arrangement,
    t_hot_in: float | UncertainNumber,
    t_hot_out: float | UncertainNumber,
    t_cold_in: float | UncertainNumber,
    t_cold_out: float | UncertainNumber,
    duty: float | UncertainNumber,
    shell_passes: int = 1,
) -> UncertainNumber: ...
@overload
def ua_from_temperatures_f32(  # pyright: ignore[reportOverlappingOverload]
    a: Arrangement,
    t_hot_in: float,
    t_hot_out: float,
    t_cold_in: float,
    t_cold_out: float,
    duty: float,
    shell_passes: int = 1,
) -> float: ...
@overload
def ua_from_temperatures_f32(
    a: Arrangement,
    t_hot_in: float | UncertainNumber,
    t_hot_out: float | UncertainNumber,
    t_cold_in: float | UncertainNumber,
    t_cold_out: float | UncertainNumber,
    duty: float | UncertainNumber,
    shell_passes: int = 1,
) -> UncertainNumber: ...
@overload
def shell_tube_effectiveness(ntu: float, cr: float, shell_passes: int) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shell_tube_effectiveness(
    ntu: float | UncertainNumber, cr: float | UncertainNumber, shell_passes: int
) -> UncertainNumber: ...
@overload
def shell_tube_effectiveness_f32(ntu: float, cr: float, shell_passes: int) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shell_tube_effectiveness_f32(
    ntu: float | UncertainNumber, cr: float | UncertainNumber, shell_passes: int
) -> UncertainNumber: ...
@overload
def shell_tube_ntu(effectiveness: float, cr: float, shell_passes: int) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shell_tube_ntu(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber, shell_passes: int
) -> UncertainNumber: ...
@overload
def shell_tube_ntu_f32(effectiveness: float, cr: float, shell_passes: int) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def shell_tube_ntu_f32(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber, shell_passes: int
) -> UncertainNumber: ...
@overload
def series_counterflow_effectiveness(unit_effectiveness: float, cr: float, units: int) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def series_counterflow_effectiveness(
    unit_effectiveness: float | UncertainNumber, cr: float | UncertainNumber, units: int
) -> UncertainNumber: ...
@overload
def series_counterflow_effectiveness_f32(  # pyright: ignore[reportOverlappingOverload]
    unit_effectiveness: float, cr: float, units: int
) -> float: ...
@overload
def series_counterflow_effectiveness_f32(
    unit_effectiveness: float | UncertainNumber, cr: float | UncertainNumber, units: int
) -> UncertainNumber: ...
@overload
def series_counterflow_unit_effectiveness(effectiveness: float, cr: float, units: int) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def series_counterflow_unit_effectiveness(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber, units: int
) -> UncertainNumber: ...
@overload
def series_counterflow_unit_effectiveness_f32(  # pyright: ignore[reportOverlappingOverload]
    effectiveness: float, cr: float, units: int
) -> float: ...
@overload
def series_counterflow_unit_effectiveness_f32(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber, units: int
) -> UncertainNumber: ...
@overload
def series_parallel_effectiveness(unit_effectiveness: float, cr: float, units: int) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def series_parallel_effectiveness(
    unit_effectiveness: float | UncertainNumber, cr: float | UncertainNumber, units: int
) -> UncertainNumber: ...
@overload
def series_parallel_effectiveness_f32(  # pyright: ignore[reportOverlappingOverload]
    unit_effectiveness: float, cr: float, units: int
) -> float: ...
@overload
def series_parallel_effectiveness_f32(
    unit_effectiveness: float | UncertainNumber, cr: float | UncertainNumber, units: int
) -> UncertainNumber: ...
@overload
def series_parallel_unit_effectiveness(effectiveness: float, cr: float, units: int) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def series_parallel_unit_effectiveness(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber, units: int
) -> UncertainNumber: ...
@overload
def series_parallel_unit_effectiveness_f32(  # pyright: ignore[reportOverlappingOverload]
    effectiveness: float, cr: float, units: int
) -> float: ...
@overload
def series_parallel_unit_effectiveness_f32(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber, units: int
) -> UncertainNumber: ...
@overload
def counterflow_effectiveness(ntu: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def counterflow_effectiveness(
    ntu: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def counterflow_effectiveness_f32(ntu: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def counterflow_effectiveness_f32(
    ntu: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def parallel_flow_effectiveness(ntu: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def parallel_flow_effectiveness(
    ntu: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def parallel_flow_effectiveness_f32(ntu: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def parallel_flow_effectiveness_f32(
    ntu: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def phase_change_effectiveness(ntu: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def phase_change_effectiveness(ntu: float | UncertainNumber) -> UncertainNumber: ...
@overload
def phase_change_effectiveness_f32(ntu: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def phase_change_effectiveness_f32(ntu: float | UncertainNumber) -> UncertainNumber: ...
@overload
def counterflow_temperatures_at(  # pyright: ignore[reportOverlappingOverload]
    t_hot_in: float, t_cold_in: float, c_hot: float, c_cold: float, ua: float, z: float
) -> tuple[float, float]: ...
@overload
def counterflow_temperatures_at(
    t_hot_in: float | UncertainNumber,
    t_cold_in: float | UncertainNumber,
    c_hot: float | UncertainNumber,
    c_cold: float | UncertainNumber,
    ua: float | UncertainNumber,
    z: float | UncertainNumber,
) -> TupleU: ...
@overload
def counterflow_temperatures_at_f32(  # pyright: ignore[reportOverlappingOverload]
    t_hot_in: float, t_cold_in: float, c_hot: float, c_cold: float, ua: float, z: float
) -> tuple[float, float]: ...
@overload
def counterflow_temperatures_at_f32(
    t_hot_in: float | UncertainNumber,
    t_cold_in: float | UncertainNumber,
    c_hot: float | UncertainNumber,
    c_cold: float | UncertainNumber,
    ua: float | UncertainNumber,
    z: float | UncertainNumber,
) -> TupleU: ...
@overload
def parallel_flow_temperatures_at(  # pyright: ignore[reportOverlappingOverload]
    t_hot_in: float, t_cold_in: float, c_hot: float, c_cold: float, ua: float, z: float
) -> tuple[float, float]: ...
@overload
def parallel_flow_temperatures_at(
    t_hot_in: float | UncertainNumber,
    t_cold_in: float | UncertainNumber,
    c_hot: float | UncertainNumber,
    c_cold: float | UncertainNumber,
    ua: float | UncertainNumber,
    z: float | UncertainNumber,
) -> TupleU: ...
@overload
def parallel_flow_temperatures_at_f32(  # pyright: ignore[reportOverlappingOverload]
    t_hot_in: float, t_cold_in: float, c_hot: float, c_cold: float, ua: float, z: float
) -> tuple[float, float]: ...
@overload
def parallel_flow_temperatures_at_f32(
    t_hot_in: float | UncertainNumber,
    t_cold_in: float | UncertainNumber,
    c_hot: float | UncertainNumber,
    c_cold: float | UncertainNumber,
    ua: float | UncertainNumber,
    z: float | UncertainNumber,
) -> TupleU: ...
@overload
def effectiveness(  # pyright: ignore[reportOverlappingOverload]
    arrangement: Arrangement, ntu: float, cr: float, shell_passes: int = 1
) -> float: ...
@overload
def effectiveness(
    arrangement: Arrangement,
    ntu: float | UncertainNumber,
    cr: float | UncertainNumber,
    shell_passes: int = 1,
) -> UncertainNumber: ...
@overload
def effectiveness_f32(  # pyright: ignore[reportOverlappingOverload]
    arrangement: Arrangement, ntu: float, cr: float, shell_passes: int = 1
) -> float: ...
@overload
def effectiveness_f32(
    arrangement: Arrangement,
    ntu: float | UncertainNumber,
    cr: float | UncertainNumber,
    shell_passes: int = 1,
) -> UncertainNumber: ...
@overload
def rate(  # pyright: ignore[reportOverlappingOverload]
    arrangement: Arrangement,
    t_hot_in: float,
    t_cold_in: float,
    c_hot: float,
    c_cold: float,
    ua: float,
    shell_passes: int = 1,
) -> Rating: ...
@overload
def rate(
    arrangement: Arrangement,
    t_hot_in: float | UncertainNumber,
    t_cold_in: float | UncertainNumber,
    c_hot: float | UncertainNumber,
    c_cold: float | UncertainNumber,
    ua: float | UncertainNumber,
    shell_passes: int = 1,
) -> RatingU: ...
@overload
def rate_f32(  # pyright: ignore[reportOverlappingOverload]
    arrangement: Arrangement,
    t_hot_in: float,
    t_cold_in: float,
    c_hot: float,
    c_cold: float,
    ua: float,
    shell_passes: int = 1,
) -> Rating: ...
@overload
def rate_f32(
    arrangement: Arrangement,
    t_hot_in: float | UncertainNumber,
    t_cold_in: float | UncertainNumber,
    c_hot: float | UncertainNumber,
    c_cold: float | UncertainNumber,
    ua: float | UncertainNumber,
    shell_passes: int = 1,
) -> RatingU: ...
@overload
def ntu(  # pyright: ignore[reportOverlappingOverload]
    arrangement: Arrangement, effectiveness: float, cr: float, shell_passes: int = 1
) -> float: ...
@overload
def ntu(
    arrangement: Arrangement,
    effectiveness: float | UncertainNumber,
    cr: float | UncertainNumber,
    shell_passes: int = 1,
) -> UncertainNumber: ...
@overload
def ntu_f32(  # pyright: ignore[reportOverlappingOverload]
    arrangement: Arrangement, effectiveness: float, cr: float, shell_passes: int = 1
) -> float: ...
@overload
def ntu_f32(
    arrangement: Arrangement,
    effectiveness: float | UncertainNumber,
    cr: float | UncertainNumber,
    shell_passes: int = 1,
) -> UncertainNumber: ...
@overload
def size_ua(  # pyright: ignore[reportOverlappingOverload]
    arrangement: Arrangement,
    t_hot_in: float,
    t_cold_in: float,
    c_hot: float,
    c_cold: float,
    duty: float,
    shell_passes: int = 1,
) -> float: ...
@overload
def size_ua(
    arrangement: Arrangement,
    t_hot_in: float | UncertainNumber,
    t_cold_in: float | UncertainNumber,
    c_hot: float | UncertainNumber,
    c_cold: float | UncertainNumber,
    duty: float | UncertainNumber,
    shell_passes: int = 1,
) -> UncertainNumber: ...
@overload
def size_ua_f32(  # pyright: ignore[reportOverlappingOverload]
    arrangement: Arrangement,
    t_hot_in: float,
    t_cold_in: float,
    c_hot: float,
    c_cold: float,
    duty: float,
    shell_passes: int = 1,
) -> float: ...
@overload
def size_ua_f32(
    arrangement: Arrangement,
    t_hot_in: float | UncertainNumber,
    t_cold_in: float | UncertainNumber,
    c_hot: float | UncertainNumber,
    c_cold: float | UncertainNumber,
    duty: float | UncertainNumber,
    shell_passes: int = 1,
) -> UncertainNumber: ...
@overload
def crossflow_both_mixed_peak(cr: float) -> tuple[float, float]: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_both_mixed_peak(cr: float | UncertainNumber) -> TupleU: ...
@overload
def crossflow_both_mixed_peak_f32(cr: float) -> tuple[float, float]: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_both_mixed_peak_f32(cr: float | UncertainNumber) -> TupleU: ...
@overload
def crossflow_both_mixed_ntu(effectiveness: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_both_mixed_ntu(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def crossflow_both_mixed_ntu_f32(effectiveness: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_both_mixed_ntu_f32(
    effectiveness: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def crossflow_unmixed_effectiveness_approx(ntu: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_unmixed_effectiveness_approx(
    ntu: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def crossflow_unmixed_effectiveness_approx_f32(ntu: float, cr: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def crossflow_unmixed_effectiveness_approx_f32(
    ntu: float | UncertainNumber, cr: float | UncertainNumber
) -> UncertainNumber: ...
@overload
def correction_factor(  # pyright: ignore[reportOverlappingOverload]
    arrangement: Arrangement, p: float, r: float, shell_passes: int = 1
) -> float: ...
@overload
def correction_factor(
    arrangement: Arrangement,
    p: float | UncertainNumber,
    r: float | UncertainNumber,
    shell_passes: int = 1,
) -> UncertainNumber: ...
@overload
def correction_factor_f32(  # pyright: ignore[reportOverlappingOverload]
    arrangement: Arrangement, p: float, r: float, shell_passes: int = 1
) -> float: ...
@overload
def correction_factor_f32(
    arrangement: Arrangement,
    p: float | UncertainNumber,
    r: float | UncertainNumber,
    shell_passes: int = 1,
) -> UncertainNumber: ...
def crossflow_both_mixed_correction_factor(p: float, r: float) -> float: ...
def crossflow_both_mixed_correction_factor_f32(p: float, r: float) -> float: ...
def shell_f_p(ntu1: float, r: float) -> float: ...
def shell_f_p_f32(ntu1: float, r: float) -> float: ...
def shell_f_ntu1(p: float, r: float) -> float: ...
def shell_f_ntu1_f32(p: float, r: float) -> float: ...
def shell_f_correction_factor(p: float, r: float) -> float: ...
def shell_f_correction_factor_f32(p: float, r: float) -> float: ...
def shell_j_p(ntu1: float, r: float) -> float: ...
def shell_j_p_f32(ntu1: float, r: float) -> float: ...
def shell_j_ntu1(p: float, r: float) -> float: ...
def shell_j_ntu1_f32(p: float, r: float) -> float: ...
def shell_j_correction_factor(p: float, r: float) -> float: ...
def shell_j_correction_factor_f32(p: float, r: float) -> float: ...
def shell_x_p(ntu1: float, r: float) -> float: ...
def shell_x_p_f32(ntu1: float, r: float) -> float: ...
def shell_x_ntu1(p: float, r: float) -> float: ...
def shell_x_ntu1_f32(p: float, r: float) -> float: ...
def shell_x_correction_factor(p: float, r: float) -> float: ...
def shell_x_correction_factor_f32(p: float, r: float) -> float: ...
def shell_j2_p(ntu1: float, r: float) -> float: ...
def shell_j2_p_f32(ntu1: float, r: float) -> float: ...
def shell_j2_ntu1(p: float, r: float) -> float: ...
def shell_j2_ntu1_f32(p: float, r: float) -> float: ...
def shell_j2_correction_factor(p: float, r: float) -> float: ...
def shell_j2_correction_factor_f32(p: float, r: float) -> float: ...
