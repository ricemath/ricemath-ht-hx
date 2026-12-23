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
#ifdef __cplusplus
}
#endif
#endif
