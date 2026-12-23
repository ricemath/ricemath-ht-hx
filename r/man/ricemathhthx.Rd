\name{ricemathhthx}
\alias{ricemathhthx}
\alias{arrangement_codes}
\alias{hx_version}
\alias{crossflow_cmax_mixed_effectiveness}
\alias{crossflow_cmin_mixed_effectiveness}
\alias{crossflow_both_mixed_effectiveness}
\alias{crossflow_cmax_mixed_ntu}
\alias{crossflow_cmin_mixed_ntu}
\alias{crossflow_both_mixed_peak}
\alias{crossflow_both_mixed_ntu}
\alias{crossflow_unmixed_effectiveness}
\alias{crossflow_unmixed_effectiveness_approx}
\alias{crossflow_unmixed_ntu}
\alias{counterflow_ntu}
\alias{parallel_flow_ntu}
\alias{phase_change_ntu}
\alias{shell_tube_correction_factor}
\alias{shell_tube_max_p}
\alias{correction_factor}
\alias{log_mean_temperature_difference}
\alias{counterflow_lmtd}
\alias{parallel_flow_lmtd}
\alias{p_and_r}
\alias{mean_temperature_difference}
\alias{ua_from_temperatures}
\alias{shell_tube_effectiveness}
\alias{shell_tube_ntu}
\alias{series_counterflow_effectiveness}
\alias{series_counterflow_unit_effectiveness}
\alias{series_parallel_effectiveness}
\alias{series_parallel_unit_effectiveness}
\alias{counterflow_effectiveness}
\alias{parallel_flow_effectiveness}
\alias{phase_change_effectiveness}
\alias{counterflow_temperatures_at}
\alias{parallel_flow_temperatures_at}
\alias{effectiveness}
\alias{rate}
\alias{ntu}
\alias{size_ua}
\alias{crossflow_cmax_mixed_effectiveness_f32}
\alias{crossflow_cmin_mixed_effectiveness_f32}
\alias{crossflow_both_mixed_effectiveness_f32}
\alias{crossflow_cmax_mixed_ntu_f32}
\alias{crossflow_cmin_mixed_ntu_f32}
\alias{crossflow_both_mixed_peak_f32}
\alias{crossflow_both_mixed_ntu_f32}
\alias{crossflow_unmixed_effectiveness_f32}
\alias{crossflow_unmixed_effectiveness_approx_f32}
\alias{crossflow_unmixed_ntu_f32}
\alias{counterflow_ntu_f32}
\alias{parallel_flow_ntu_f32}
\alias{phase_change_ntu_f32}
\alias{shell_tube_correction_factor_f32}
\alias{shell_tube_max_p_f32}
\alias{correction_factor_f32}
\alias{log_mean_temperature_difference_f32}
\alias{counterflow_lmtd_f32}
\alias{parallel_flow_lmtd_f32}
\alias{p_and_r_f32}
\alias{mean_temperature_difference_f32}
\alias{ua_from_temperatures_f32}
\alias{shell_tube_effectiveness_f32}
\alias{shell_tube_ntu_f32}
\alias{series_counterflow_effectiveness_f32}
\alias{series_counterflow_unit_effectiveness_f32}
\alias{series_parallel_effectiveness_f32}
\alias{series_parallel_unit_effectiveness_f32}
\alias{counterflow_effectiveness_f32}
\alias{parallel_flow_effectiveness_f32}
\alias{phase_change_effectiveness_f32}
\alias{counterflow_temperatures_at_f32}
\alias{parallel_flow_temperatures_at_f32}
\alias{effectiveness_f32}
\alias{rate_f32}
\alias{ntu_f32}
\alias{size_ua_f32}
\alias{crossflow_both_mixed_correction_factor}
\alias{crossflow_both_mixed_correction_factor_f32}
\alias{shell_f_p}
\alias{shell_f_p_f32}
\alias{shell_f_ntu1}
\alias{shell_f_ntu1_f32}
\alias{shell_f_correction_factor}
\alias{shell_f_correction_factor_f32}
\alias{shell_j_p}
\alias{shell_j_p_f32}
\alias{shell_j_ntu1}
\alias{shell_j_ntu1_f32}
\alias{shell_j_correction_factor}
\alias{shell_j_correction_factor_f32}
\alias{shell_x_p}
\alias{shell_x_p_f32}
\alias{shell_x_ntu1}
\alias{shell_x_ntu1_f32}
\alias{shell_x_correction_factor}
\alias{shell_x_correction_factor_f32}
\alias{shell_j2_p}
\alias{shell_j2_p_f32}
\alias{shell_j2_ntu1}
\alias{shell_j2_ntu1_f32}
\alias{shell_j2_correction_factor}
\alias{shell_j2_correction_factor_f32}
\title{Heat exchanger calculations}
\description{
Calculates heat moved, device size and outlet temperatures of heat exchangers.
Each function has a double-precision form and a single-precision form with the suffix
\code{_f32}. A bad input stops with an error of class \code{ricemath_error}.
}
\usage{
crossflow_cmax_mixed_effectiveness(ntu, cr)
crossflow_cmax_mixed_effectiveness_f32(ntu, cr)
crossflow_cmin_mixed_effectiveness(ntu, cr)
crossflow_cmin_mixed_effectiveness_f32(ntu, cr)
crossflow_both_mixed_effectiveness(ntu, cr)
crossflow_both_mixed_effectiveness_f32(ntu, cr)
crossflow_cmax_mixed_ntu(effectiveness, cr)
crossflow_cmax_mixed_ntu_f32(effectiveness, cr)
crossflow_cmin_mixed_ntu(effectiveness, cr)
crossflow_cmin_mixed_ntu_f32(effectiveness, cr)
crossflow_both_mixed_peak(cr)
crossflow_both_mixed_peak_f32(cr)
crossflow_both_mixed_ntu(effectiveness, cr)
crossflow_both_mixed_ntu_f32(effectiveness, cr)
crossflow_unmixed_effectiveness(ntu, cr)
crossflow_unmixed_effectiveness_f32(ntu, cr)
crossflow_unmixed_effectiveness_approx(ntu, cr)
crossflow_unmixed_effectiveness_approx_f32(ntu, cr)
crossflow_unmixed_ntu(effectiveness, cr)
crossflow_unmixed_ntu_f32(effectiveness, cr)
counterflow_ntu(effectiveness, cr)
counterflow_ntu_f32(effectiveness, cr)
parallel_flow_ntu(effectiveness, cr)
parallel_flow_ntu_f32(effectiveness, cr)
phase_change_ntu(effectiveness)
phase_change_ntu_f32(effectiveness)
shell_tube_correction_factor(p, r, shell_passes)
shell_tube_correction_factor_f32(p, r, shell_passes)
shell_tube_max_p(r, shell_passes)
shell_tube_max_p_f32(r, shell_passes)
correction_factor(arrangement, shell_passes, p, r)
correction_factor_f32(arrangement, shell_passes, p, r)
log_mean_temperature_difference(dt_a, dt_b)
log_mean_temperature_difference_f32(dt_a, dt_b)
counterflow_lmtd(t_hot_in, t_hot_out, t_cold_in, t_cold_out)
counterflow_lmtd_f32(t_hot_in, t_hot_out, t_cold_in, t_cold_out)
parallel_flow_lmtd(t_hot_in, t_hot_out, t_cold_in, t_cold_out)
parallel_flow_lmtd_f32(t_hot_in, t_hot_out, t_cold_in, t_cold_out)
p_and_r(t_in, t_out, t_other_in, t_other_out)
p_and_r_f32(t_in, t_out, t_other_in, t_other_out)
mean_temperature_difference(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out)
mean_temperature_difference_f32(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out)
ua_from_temperatures(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty)
ua_from_temperatures_f32(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty)
shell_tube_effectiveness(ntu, cr, shell_passes)
shell_tube_effectiveness_f32(ntu, cr, shell_passes)
shell_tube_ntu(effectiveness, cr, shell_passes)
shell_tube_ntu_f32(effectiveness, cr, shell_passes)
series_counterflow_effectiveness(unit_effectiveness, cr, units)
series_counterflow_effectiveness_f32(unit_effectiveness, cr, units)
series_counterflow_unit_effectiveness(effectiveness, cr, units)
series_counterflow_unit_effectiveness_f32(effectiveness, cr, units)
series_parallel_effectiveness(unit_effectiveness, cr, units)
series_parallel_effectiveness_f32(unit_effectiveness, cr, units)
series_parallel_unit_effectiveness(effectiveness, cr, units)
series_parallel_unit_effectiveness_f32(effectiveness, cr, units)
counterflow_effectiveness(ntu, cr)
counterflow_effectiveness_f32(ntu, cr)
parallel_flow_effectiveness(ntu, cr)
parallel_flow_effectiveness_f32(ntu, cr)
phase_change_effectiveness(ntu)
phase_change_effectiveness_f32(ntu)
counterflow_temperatures_at(t_hot_in, t_cold_in, c_hot, c_cold, ua, z)
counterflow_temperatures_at_f32(t_hot_in, t_cold_in, c_hot, c_cold, ua, z)
parallel_flow_temperatures_at(t_hot_in, t_cold_in, c_hot, c_cold, ua, z)
parallel_flow_temperatures_at_f32(t_hot_in, t_cold_in, c_hot, c_cold, ua, z)
effectiveness(arrangement, shell_passes, ntu, cr)
effectiveness_f32(arrangement, shell_passes, ntu, cr)
rate(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua)
rate_f32(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua)
ntu(arrangement, shell_passes, effectiveness, cr)
ntu_f32(arrangement, shell_passes, effectiveness, cr)
size_ua(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty)
size_ua_f32(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty)
crossflow_both_mixed_correction_factor(p, r)
crossflow_both_mixed_correction_factor_f32(p, r)
shell_f_p(ntu1, r)
shell_f_p_f32(ntu1, r)
shell_f_ntu1(p, r)
shell_f_ntu1_f32(p, r)
shell_f_correction_factor(p, r)
shell_f_correction_factor_f32(p, r)
shell_j_p(ntu1, r)
shell_j_p_f32(ntu1, r)
shell_j_ntu1(p, r)
shell_j_ntu1_f32(p, r)
shell_j_correction_factor(p, r)
shell_j_correction_factor_f32(p, r)
shell_x_p(ntu1, r)
shell_x_p_f32(ntu1, r)
shell_x_ntu1(p, r)
shell_x_ntu1_f32(p, r)
shell_x_correction_factor(p, r)
shell_x_correction_factor_f32(p, r)
shell_j2_p(ntu1, r)
shell_j2_p_f32(ntu1, r)
shell_j2_ntu1(p, r)
shell_j2_ntu1_f32(p, r)
shell_j2_correction_factor(p, r)
shell_j2_correction_factor_f32(p, r)
arrangement_codes
hx_version()
}
\arguments{
\item{...}{Numbers. Use one temperature unit for all temperatures and one set of
units for capacity rates and UA. The package does not convert units. Use the codes of
\code{arrangement_codes} for \code{arrangement}.}
}
\value{A number, or a named numeric vector when the function gives several results.}
\examples{
counterflow_effectiveness(2, 0.5)
}
