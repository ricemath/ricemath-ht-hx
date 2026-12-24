/* Optional uncertainty types and note text for the ricemath_ht_hx C library.
 * The plain header ricemath_hx.h is included unchanged and does not need this file.
 *
 * Frozen layouts. Each type has its own guard; a second library header that
 * defines the same types with the same guard names can be included in either order.
 *   rm_measured         { double value, std_dev; }                  16 bytes
 *   rm_measured_out     { double value, std_dev; int32_t note; }    24 bytes
 *   rm_measured_f32     { float value, std_dev; }                    8 bytes
 *   rm_measured_out_f32 { float value, std_dev; int32_t note; }     12 bytes
 *
 * Note encoding: 0 is nothing to report. Otherwise note = kind + 256 * (input
 * position + 1), with a zero-based input position. Kind 1 is near_limit. Kind 2
 * is unavailable (value and std_dev are NaN). Kind alone (no position) is a
 * seam with no named input. A call that sets a note returns status 0.
 * Callers MUST inspect note after each call that returns an rm_measured_out:
 * a status of 0 does not mean the value is free of a warning.
 * rm_ht_hx_note_text returns static text; do not free it.
 */
#ifndef RICEMATH_HT_HX_UNCERTAIN_H
#define RICEMATH_HT_HX_UNCERTAIN_H
#include <stdint.h>
#include "ricemath_hx.h"
#ifdef __cplusplus
extern "C" {
#endif
#define RM_HT_HX_NOTE_NONE 0 /* Note: nothing to report. */
#define RM_HT_HX_NOTE_NEAR_LIMIT 1 /* Note kind: near_limit. */
#define RM_HT_HX_NOTE_UNAVAILABLE 2 /* Note kind: unavailable. */
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
const char *rm_ht_hx_note_text(int32_t note);
/* Correlated propagation (lower-level _propagate calls). Real inputs are flattened in plain
 * order into value[] and std_dev[]; corr is row-major N*N or NULL (independent inputs);
 * non-real arguments keep their plain place. out_value, out_std_dev and out_note hold one
 * entry per output; out_grad (row-major, outputs by inputs) may be NULL. Nothing is written
 * unless the call returns 0. A std_dev that is negative, infinite or NaN gives an
 * invalid-input status with the detail field "std_dev". An unavailable output has NaN value
 * and std_dev and note kind 2. The f32 forms end in _propagate_f32. */
int32_t rm_hx_correction_factor_propagate(int32_t arrangement, uint32_t shell_passes, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_correction_factor_propagate_f32(int32_t arrangement, uint32_t shell_passes, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_counterflow_effectiveness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_counterflow_effectiveness_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_counterflow_lmtd_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 4 in, 1 out */
int32_t rm_hx_counterflow_lmtd_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 4 in, 1 out */
int32_t rm_hx_counterflow_ntu_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_counterflow_ntu_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_counterflow_temperatures_at_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 6 in, 2 out */
int32_t rm_hx_counterflow_temperatures_at_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 6 in, 2 out */
int32_t rm_hx_crossflow_both_mixed_correction_factor_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_both_mixed_correction_factor_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_both_mixed_effectiveness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_both_mixed_effectiveness_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_both_mixed_ntu_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_both_mixed_ntu_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_both_mixed_peak_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 1 in, 2 out */
int32_t rm_hx_crossflow_both_mixed_peak_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 1 in, 2 out */
int32_t rm_hx_crossflow_cmax_mixed_effectiveness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_cmax_mixed_effectiveness_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_cmax_mixed_ntu_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_cmax_mixed_ntu_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_cmin_mixed_effectiveness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_cmin_mixed_effectiveness_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_cmin_mixed_ntu_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_cmin_mixed_ntu_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_unmixed_effectiveness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_unmixed_effectiveness_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_unmixed_effectiveness_approx_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_unmixed_effectiveness_approx_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_unmixed_ntu_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_crossflow_unmixed_ntu_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_effectiveness_propagate(int32_t arrangement, uint32_t shell_passes, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_effectiveness_propagate_f32(int32_t arrangement, uint32_t shell_passes, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_log_mean_temperature_difference_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_log_mean_temperature_difference_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_mean_temperature_difference_propagate(int32_t arrangement, uint32_t shell_passes, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 4 in, 1 out */
int32_t rm_hx_mean_temperature_difference_propagate_f32(int32_t arrangement, uint32_t shell_passes, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 4 in, 1 out */
int32_t rm_hx_ntu_propagate(int32_t arrangement, uint32_t shell_passes, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_ntu_propagate_f32(int32_t arrangement, uint32_t shell_passes, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_p_and_r_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 4 in, 2 out */
int32_t rm_hx_p_and_r_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 4 in, 2 out */
int32_t rm_hx_parallel_flow_effectiveness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_parallel_flow_effectiveness_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_parallel_flow_lmtd_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 4 in, 1 out */
int32_t rm_hx_parallel_flow_lmtd_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 4 in, 1 out */
int32_t rm_hx_parallel_flow_ntu_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_parallel_flow_ntu_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_parallel_flow_temperatures_at_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 6 in, 2 out */
int32_t rm_hx_parallel_flow_temperatures_at_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 6 in, 2 out */
int32_t rm_hx_phase_change_effectiveness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 1 in, 1 out */
int32_t rm_hx_phase_change_effectiveness_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 1 in, 1 out */
int32_t rm_hx_phase_change_ntu_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 1 in, 1 out */
int32_t rm_hx_phase_change_ntu_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 1 in, 1 out */
int32_t rm_hx_rate_propagate(int32_t arrangement, uint32_t shell_passes, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 5 in, 3 out */
int32_t rm_hx_rate_propagate_f32(int32_t arrangement, uint32_t shell_passes, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 5 in, 3 out */
int32_t rm_hx_series_counterflow_effectiveness_propagate(const double *value, const double *std_dev, const double *corr, uint32_t count, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_series_counterflow_effectiveness_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t count, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_series_counterflow_unit_effectiveness_propagate(const double *value, const double *std_dev, const double *corr, uint32_t count, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_series_counterflow_unit_effectiveness_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t count, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_series_parallel_effectiveness_propagate(const double *value, const double *std_dev, const double *corr, uint32_t count, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_series_parallel_effectiveness_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t count, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_series_parallel_unit_effectiveness_propagate(const double *value, const double *std_dev, const double *corr, uint32_t count, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_series_parallel_unit_effectiveness_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t count, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_f_correction_factor_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_f_correction_factor_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_f_ntu1_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_f_ntu1_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_f_p_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_f_p_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_j2_correction_factor_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_j2_correction_factor_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_j2_ntu1_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_j2_ntu1_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_j2_p_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_j2_p_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_j_correction_factor_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_j_correction_factor_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_j_ntu1_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_j_ntu1_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_j_p_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_j_p_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_tube_correction_factor_propagate(const double *value, const double *std_dev, const double *corr, uint32_t count, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_tube_correction_factor_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t count, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_tube_effectiveness_propagate(const double *value, const double *std_dev, const double *corr, uint32_t count, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_tube_effectiveness_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t count, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_tube_max_p_propagate(const double *value, const double *std_dev, const double *corr, uint32_t count, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 1 in, 1 out */
int32_t rm_hx_shell_tube_max_p_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t count, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 1 in, 1 out */
int32_t rm_hx_shell_tube_ntu_propagate(const double *value, const double *std_dev, const double *corr, uint32_t count, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_tube_ntu_propagate_f32(const float *value, const float *std_dev, const float *corr, uint32_t count, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_x_correction_factor_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_x_correction_factor_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_x_ntu1_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_x_ntu1_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_x_p_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_shell_x_p_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 2 in, 1 out */
int32_t rm_hx_size_ua_propagate(int32_t arrangement, uint32_t shell_passes, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 5 in, 1 out */
int32_t rm_hx_size_ua_propagate_f32(int32_t arrangement, uint32_t shell_passes, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 5 in, 1 out */
int32_t rm_hx_ua_from_temperatures_propagate(int32_t arrangement, uint32_t shell_passes, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_hx_error_detail *detail); /* 5 in, 1 out */
int32_t rm_hx_ua_from_temperatures_propagate_f32(int32_t arrangement, uint32_t shell_passes, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_hx_error_detail *detail); /* 5 in, 1 out */
#ifndef RM_HX_RATING_U_DEFINED
#define RM_HX_RATING_U_DEFINED
typedef struct { rm_measured_out duty, t_hot_out, t_cold_out; } rm_hx_rating_u;
#endif
#ifndef RM_HX_PEAK_U_DEFINED
#define RM_HX_PEAK_U_DEFINED
typedef struct { rm_measured_out ntu, effectiveness; } rm_hx_peak_u;
#endif
#ifndef RM_HX_RATING_U_F32_DEFINED
#define RM_HX_RATING_U_F32_DEFINED
typedef struct { rm_measured_out_f32 duty, t_hot_out, t_cold_out; } rm_hx_rating_u_f32;
#endif
#ifndef RM_HX_PEAK_U_F32_DEFINED
#define RM_HX_PEAK_U_F32_DEFINED
typedef struct { rm_measured_out_f32 ntu, effectiveness; } rm_hx_peak_u_f32;
#endif
/* Measured calls (rm_ht_hx_<name>_u, and _f32_u for float). Same argument order as the plain call;
 * each real input is one rm_measured {value, std_dev}; non-real arguments keep their place;
 * out is one rm_measured_out, a result struct with one rm_measured_out per field, or an array of
 * the stated count. Inputs are independent. Nothing is written to out unless the status is 0.
 * A std_dev that is negative, infinite or NaN gives invalid input with the detail field "std_dev".
 * Inspect note after every call: status 0 can still carry near_limit or unavailable. */
int32_t rm_ht_hx_correction_factor_u(int32_t arrangement, uint32_t shell_passes, rm_measured p, rm_measured r, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_correction_factor_f32_u(int32_t arrangement, uint32_t shell_passes, rm_measured_f32 p, rm_measured_f32 r, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_counterflow_effectiveness_u(rm_measured ntu, rm_measured cr, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_counterflow_effectiveness_f32_u(rm_measured_f32 ntu, rm_measured_f32 cr, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_counterflow_lmtd_u(rm_measured t_hot_in, rm_measured t_hot_out, rm_measured t_cold_in, rm_measured t_cold_out, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_counterflow_lmtd_f32_u(rm_measured_f32 t_hot_in, rm_measured_f32 t_hot_out, rm_measured_f32 t_cold_in, rm_measured_f32 t_cold_out, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_counterflow_ntu_u(rm_measured effectiveness, rm_measured cr, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_counterflow_ntu_f32_u(rm_measured_f32 effectiveness, rm_measured_f32 cr, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_counterflow_temperatures_at_u(rm_measured t_hot_in, rm_measured t_cold_in, rm_measured c_hot, rm_measured c_cold, rm_measured ua, rm_measured z, rm_measured_out *out, rm_hx_error_detail *detail); /* 2 measured outputs, in the order of the plain out array */
int32_t rm_ht_hx_counterflow_temperatures_at_f32_u(rm_measured_f32 t_hot_in, rm_measured_f32 t_cold_in, rm_measured_f32 c_hot, rm_measured_f32 c_cold, rm_measured_f32 ua, rm_measured_f32 z, rm_measured_out_f32 *out, rm_hx_error_detail *detail); /* 2 measured outputs, in the order of the plain out array */
int32_t rm_ht_hx_crossflow_both_mixed_correction_factor_u(rm_measured p, rm_measured r, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_both_mixed_correction_factor_f32_u(rm_measured_f32 p, rm_measured_f32 r, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_both_mixed_effectiveness_u(rm_measured ntu, rm_measured cr, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_both_mixed_effectiveness_f32_u(rm_measured_f32 ntu, rm_measured_f32 cr, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_both_mixed_ntu_u(rm_measured effectiveness, rm_measured cr, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_both_mixed_ntu_f32_u(rm_measured_f32 effectiveness, rm_measured_f32 cr, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_both_mixed_peak_u(rm_measured cr, rm_hx_peak_u *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_both_mixed_peak_f32_u(rm_measured_f32 cr, rm_hx_peak_u_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_cmax_mixed_effectiveness_u(rm_measured ntu, rm_measured cr, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_cmax_mixed_effectiveness_f32_u(rm_measured_f32 ntu, rm_measured_f32 cr, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_cmax_mixed_ntu_u(rm_measured effectiveness, rm_measured cr, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_cmax_mixed_ntu_f32_u(rm_measured_f32 effectiveness, rm_measured_f32 cr, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_cmin_mixed_effectiveness_u(rm_measured ntu, rm_measured cr, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_cmin_mixed_effectiveness_f32_u(rm_measured_f32 ntu, rm_measured_f32 cr, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_cmin_mixed_ntu_u(rm_measured effectiveness, rm_measured cr, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_cmin_mixed_ntu_f32_u(rm_measured_f32 effectiveness, rm_measured_f32 cr, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_unmixed_effectiveness_u(rm_measured ntu, rm_measured cr, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_unmixed_effectiveness_f32_u(rm_measured_f32 ntu, rm_measured_f32 cr, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_unmixed_effectiveness_approx_u(rm_measured ntu, rm_measured cr, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_unmixed_effectiveness_approx_f32_u(rm_measured_f32 ntu, rm_measured_f32 cr, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_unmixed_ntu_u(rm_measured effectiveness, rm_measured cr, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_crossflow_unmixed_ntu_f32_u(rm_measured_f32 effectiveness, rm_measured_f32 cr, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_effectiveness_u(int32_t arrangement, uint32_t shell_passes, rm_measured ntu, rm_measured cr, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_effectiveness_f32_u(int32_t arrangement, uint32_t shell_passes, rm_measured_f32 ntu, rm_measured_f32 cr, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_log_mean_temperature_difference_u(rm_measured dt_a, rm_measured dt_b, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_log_mean_temperature_difference_f32_u(rm_measured_f32 dt_a, rm_measured_f32 dt_b, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_mean_temperature_difference_u(int32_t arrangement, uint32_t shell_passes, rm_measured t_hot_in, rm_measured t_hot_out, rm_measured t_cold_in, rm_measured t_cold_out, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_mean_temperature_difference_f32_u(int32_t arrangement, uint32_t shell_passes, rm_measured_f32 t_hot_in, rm_measured_f32 t_hot_out, rm_measured_f32 t_cold_in, rm_measured_f32 t_cold_out, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_ntu_u(int32_t arrangement, uint32_t shell_passes, rm_measured effectiveness, rm_measured cr, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_ntu_f32_u(int32_t arrangement, uint32_t shell_passes, rm_measured_f32 effectiveness, rm_measured_f32 cr, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_p_and_r_u(rm_measured t_in, rm_measured t_out, rm_measured t_other_in, rm_measured t_other_out, rm_measured_out *out, rm_hx_error_detail *detail); /* 2 measured outputs, in the order of the plain out array */
int32_t rm_ht_hx_p_and_r_f32_u(rm_measured_f32 t_in, rm_measured_f32 t_out, rm_measured_f32 t_other_in, rm_measured_f32 t_other_out, rm_measured_out_f32 *out, rm_hx_error_detail *detail); /* 2 measured outputs, in the order of the plain out array */
int32_t rm_ht_hx_parallel_flow_effectiveness_u(rm_measured ntu, rm_measured cr, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_parallel_flow_effectiveness_f32_u(rm_measured_f32 ntu, rm_measured_f32 cr, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_parallel_flow_lmtd_u(rm_measured t_hot_in, rm_measured t_hot_out, rm_measured t_cold_in, rm_measured t_cold_out, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_parallel_flow_lmtd_f32_u(rm_measured_f32 t_hot_in, rm_measured_f32 t_hot_out, rm_measured_f32 t_cold_in, rm_measured_f32 t_cold_out, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_parallel_flow_ntu_u(rm_measured effectiveness, rm_measured cr, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_parallel_flow_ntu_f32_u(rm_measured_f32 effectiveness, rm_measured_f32 cr, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_parallel_flow_temperatures_at_u(rm_measured t_hot_in, rm_measured t_cold_in, rm_measured c_hot, rm_measured c_cold, rm_measured ua, rm_measured z, rm_measured_out *out, rm_hx_error_detail *detail); /* 2 measured outputs, in the order of the plain out array */
int32_t rm_ht_hx_parallel_flow_temperatures_at_f32_u(rm_measured_f32 t_hot_in, rm_measured_f32 t_cold_in, rm_measured_f32 c_hot, rm_measured_f32 c_cold, rm_measured_f32 ua, rm_measured_f32 z, rm_measured_out_f32 *out, rm_hx_error_detail *detail); /* 2 measured outputs, in the order of the plain out array */
int32_t rm_ht_hx_phase_change_effectiveness_u(rm_measured ntu, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_phase_change_effectiveness_f32_u(rm_measured_f32 ntu, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_phase_change_ntu_u(rm_measured effectiveness, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_phase_change_ntu_f32_u(rm_measured_f32 effectiveness, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_rate_u(int32_t arrangement, uint32_t shell_passes, rm_measured t_hot_in, rm_measured t_cold_in, rm_measured c_hot, rm_measured c_cold, rm_measured ua, rm_hx_rating_u *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_rate_f32_u(int32_t arrangement, uint32_t shell_passes, rm_measured_f32 t_hot_in, rm_measured_f32 t_cold_in, rm_measured_f32 c_hot, rm_measured_f32 c_cold, rm_measured_f32 ua, rm_hx_rating_u_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_series_counterflow_effectiveness_u(rm_measured unit_effectiveness, rm_measured cr, uint32_t units, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_series_counterflow_effectiveness_f32_u(rm_measured_f32 unit_effectiveness, rm_measured_f32 cr, uint32_t units, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_series_counterflow_unit_effectiveness_u(rm_measured effectiveness, rm_measured cr, uint32_t units, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_series_counterflow_unit_effectiveness_f32_u(rm_measured_f32 effectiveness, rm_measured_f32 cr, uint32_t units, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_series_parallel_effectiveness_u(rm_measured unit_effectiveness, rm_measured cr, uint32_t units, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_series_parallel_effectiveness_f32_u(rm_measured_f32 unit_effectiveness, rm_measured_f32 cr, uint32_t units, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_series_parallel_unit_effectiveness_u(rm_measured effectiveness, rm_measured cr, uint32_t units, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_series_parallel_unit_effectiveness_f32_u(rm_measured_f32 effectiveness, rm_measured_f32 cr, uint32_t units, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_f_correction_factor_u(rm_measured p, rm_measured r, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_f_correction_factor_f32_u(rm_measured_f32 p, rm_measured_f32 r, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_f_ntu1_u(rm_measured p, rm_measured r, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_f_ntu1_f32_u(rm_measured_f32 p, rm_measured_f32 r, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_f_p_u(rm_measured ntu1, rm_measured r, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_f_p_f32_u(rm_measured_f32 ntu1, rm_measured_f32 r, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_j2_correction_factor_u(rm_measured p, rm_measured r, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_j2_correction_factor_f32_u(rm_measured_f32 p, rm_measured_f32 r, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_j2_ntu1_u(rm_measured p, rm_measured r, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_j2_ntu1_f32_u(rm_measured_f32 p, rm_measured_f32 r, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_j2_p_u(rm_measured ntu1, rm_measured r, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_j2_p_f32_u(rm_measured_f32 ntu1, rm_measured_f32 r, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_j_correction_factor_u(rm_measured p, rm_measured r, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_j_correction_factor_f32_u(rm_measured_f32 p, rm_measured_f32 r, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_j_ntu1_u(rm_measured p, rm_measured r, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_j_ntu1_f32_u(rm_measured_f32 p, rm_measured_f32 r, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_j_p_u(rm_measured ntu1, rm_measured r, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_j_p_f32_u(rm_measured_f32 ntu1, rm_measured_f32 r, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_tube_correction_factor_u(rm_measured p, rm_measured r, uint32_t shell_passes, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_tube_correction_factor_f32_u(rm_measured_f32 p, rm_measured_f32 r, uint32_t shell_passes, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_tube_effectiveness_u(rm_measured ntu, rm_measured cr, uint32_t shell_passes, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_tube_effectiveness_f32_u(rm_measured_f32 ntu, rm_measured_f32 cr, uint32_t shell_passes, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_tube_max_p_u(rm_measured r, uint32_t shell_passes, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_tube_max_p_f32_u(rm_measured_f32 r, uint32_t shell_passes, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_tube_ntu_u(rm_measured effectiveness, rm_measured cr, uint32_t shell_passes, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_tube_ntu_f32_u(rm_measured_f32 effectiveness, rm_measured_f32 cr, uint32_t shell_passes, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_x_correction_factor_u(rm_measured p, rm_measured r, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_x_correction_factor_f32_u(rm_measured_f32 p, rm_measured_f32 r, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_x_ntu1_u(rm_measured p, rm_measured r, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_x_ntu1_f32_u(rm_measured_f32 p, rm_measured_f32 r, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_x_p_u(rm_measured ntu1, rm_measured r, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_shell_x_p_f32_u(rm_measured_f32 ntu1, rm_measured_f32 r, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_size_ua_u(int32_t arrangement, uint32_t shell_passes, rm_measured t_hot_in, rm_measured t_cold_in, rm_measured c_hot, rm_measured c_cold, rm_measured duty, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_size_ua_f32_u(int32_t arrangement, uint32_t shell_passes, rm_measured_f32 t_hot_in, rm_measured_f32 t_cold_in, rm_measured_f32 c_hot, rm_measured_f32 c_cold, rm_measured_f32 duty, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_ua_from_temperatures_u(int32_t arrangement, uint32_t shell_passes, rm_measured t_hot_in, rm_measured t_hot_out, rm_measured t_cold_in, rm_measured t_cold_out, rm_measured duty, rm_measured_out *out, rm_hx_error_detail *detail);
int32_t rm_ht_hx_ua_from_temperatures_f32_u(int32_t arrangement, uint32_t shell_passes, rm_measured_f32 t_hot_in, rm_measured_f32 t_hot_out, rm_measured_f32 t_cold_in, rm_measured_f32 t_cold_out, rm_measured_f32 duty, rm_measured_out_f32 *out, rm_hx_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif
