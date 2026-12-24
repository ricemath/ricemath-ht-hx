#include <stdio.h>
#include "ricemath_ht_hx_uncertain.h"

int main(void) {
  rm_measured ntu = {2.0, 0.05};
  rm_measured cr = {0.5, 0.01};
  rm_measured_out e;
  double plain = 0.0;
  rm_hx_error_detail detail;
  int32_t status = rm_hx_counterflow_effectiveness(2.0, 0.5, &plain, &detail);
  if (status != 0) {
    return 1;
  }
  status = rm_ht_hx_counterflow_effectiveness_u(ntu, cr, &e, &detail);
  if (status != 0) {
    return 1;
  }
  if (e.note != RM_HT_HX_NOTE_NONE) {
    printf("note: %s\n", rm_ht_hx_note_text(e.note));
  }
  printf("plain %.6f, measured %.6f +/- %.6f\n", plain, e.value, e.std_dev);
  return e.value == plain ? 0 : 1;
}
